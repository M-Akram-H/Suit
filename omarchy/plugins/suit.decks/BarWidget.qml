import QtQuick
import Quickshell
import qs.Commons
import qs.Commons as Commons
import qs.Ui

// A button on the bar with the decks Suit opened lately: a click on one opens it, its
// play mark presents it. A right click on the button starts an empty deck.
BarWidget {
  id: root
  moduleName: "suit.decks"
  implicitWidth: button.implicitWidth
  implicitHeight: button.implicitHeight

  property bool popupOpen: false
  function close() { popupOpen = false }

  // Where Suit keeps the list: $XDG_DATA_HOME/suit, or ~/.local/share/suit.
  readonly property string dataHome: {
    var set = Quickshell.env("XDG_DATA_HOME") || ""
    return set.charAt(0) === "/" ? set : Quickshell.env("HOME") + "/.local/share"
  }
  readonly property var decks: {
    var read = []
    try { read = JSON.parse(recent.text || "[]") } catch (e) { read = [] }
    if (!Array.isArray(read)) return []
    return read.filter(function(deck) {
      return typeof deck === "string" && deck.charAt(0) === "/"
    }).slice(0, 8)
  }

  function nameOf(path) {
    return path.slice(path.lastIndexOf("/") + 1).replace(/\.suit\.json$|\.json$/, "")
  }

  // Arguments go as a list, so nothing in a file's name is read by a shell.
  function suit(args) {
    root.popupOpen = false
    Quickshell.execDetached(["suit"].concat(args))
  }

  Commons.Translations { id: strings; directory: Qt.resolvedUrl("i18n") }
  Commons.WatchedFile { id: recent; path: root.dataHome + "/suit/recent.json" }

  WidgetButton {
    id: button
    anchors.fill: parent
    bar: root.bar
    text: "\u{F0428}"
    tooltipText: strings.t("tooltip")
    onPressed: function(mouseButton) {
      if (mouseButton === Qt.RightButton) { root.suit(["--new"]); return }
      // The list may not have existed when the bar started.
      if (!root.popupOpen) recent.reread()
      root.popupOpen = !root.popupOpen
    }
  }

  PopupCard {
    id: popup
    anchorItem: root
    bar: root.bar
    owner: root
    open: root.popupOpen
    contentWidth: popup.fittedContentWidth(Style.space(300))
    contentHeight: popup.fittedContentHeight(column.implicitHeight)

    Column {
      id: column
      width: parent.width
      spacing: Style.space(2)

      PopupMenuRow {
        text: strings.t("new")
        onTriggered: root.suit(["--new"])
      }

      PanelSeparator { visible: root.decks.length > 0; width: parent.width }

      Repeater {
        model: root.decks

        Item {
          id: entry
          required property string modelData
          width: column.width
          height: row.height

          PopupMenuRow {
            id: row
            anchors.left: parent.left
            anchors.right: play.left
            onTriggered: root.suit([entry.modelData])

            // A long name is cut short rather than running under the play mark.
            Text {
              anchors.fill: parent
              anchors.leftMargin: Style.spacing.controlPaddingX
              anchors.rightMargin: Style.spacing.controlPaddingX
              verticalAlignment: Text.AlignVCenter
              textFormat: Text.PlainText
              elide: Text.ElideMiddle
              text: root.nameOf(entry.modelData)
              color: Commons.Color.popups.text
              font.family: Style.font.family
              font.pixelSize: Style.font.body
            }
          }

          Button {
            id: play
            anchors.right: parent.right
            anchors.verticalCenter: parent.verticalCenter
            text: "\u{F040A}"
            tooltipText: strings.t("present")
            onClicked: root.suit([entry.modelData, "--present"])
          }
        }
      }
    }
  }
}
