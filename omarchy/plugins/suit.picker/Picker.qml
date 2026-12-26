import QtQuick
import Quickshell
import Quickshell.Wayland
import qs.Commons
import qs.Commons as Commons
import qs.Ui

// The decks Suit opened lately, found by typing: Enter opens the one lit, Shift+Enter
// presents it, and the last line starts an empty deck.
Item {
  id: root

  property var shell: null
  property var manifest: null

  property bool opened: false
  property string filterText: ""
  property int current: 0
  property var decks: []

  readonly property var found: {
    var wanted = root.filterText.toLowerCase()
    var rows = root.decks.filter(function(deck) {
      return deck.toLowerCase().indexOf(wanted) >= 0
    })
    // The empty string stands for a new deck.
    return rows.concat([""])
  }

  readonly property string dataHome: {
    var set = Quickshell.env("XDG_DATA_HOME") || ""
    return set.charAt(0) === "/" ? set : Quickshell.env("HOME") + "/.local/share"
  }

  function nameOf(path) {
    if (!path) return strings.t("new")
    return path.slice(path.lastIndexOf("/") + 1).replace(/\.suit\.json$|\.json$/, "")
  }

  function load() {
    recent.reread()
    var read = []
    try { read = JSON.parse(recent.text || "[]") } catch (e) { read = [] }
    root.decks = !Array.isArray(read) ? [] : read.filter(function(deck) {
      return typeof deck === "string" && deck.charAt(0) === "/"
    })
  }

  function open(payloadJson) {
    root.load()
    root.filterText = ""
    root.current = 0
    root.opened = true
    Qt.callLater(function() { keys.forceActiveFocus() })
  }

  function close() { root.opened = false }

  function dismiss() {
    root.opened = false
    if (root.shell && typeof root.shell.hide === "function")
      root.shell.hide((root.manifest && root.manifest.id) || "suit.picker")
  }

  function toggle() {
    if (root.opened) root.dismiss()
    else root.open("{}")
  }

  // Arguments go as a list, so nothing in a file's name is read by a shell.
  function choose(deck, present) {
    var args = !deck ? ["suit", "--new"] : present ? ["suit", deck, "--present"] : ["suit", deck]
    root.dismiss()
    Quickshell.execDetached(args)
  }

  onFilterTextChanged: root.current = 0

  Commons.Translations { id: strings; directory: Qt.resolvedUrl("i18n") }
  Commons.WatchedFile { id: recent; path: root.dataHome + "/suit/recent.json" }

  OverlayWindow {
    id: panel
    shown: root.opened
    WlrLayershell.namespace: "suit-picker"

    Rectangle {
      anchors.fill: parent
      color: Commons.Color.menu.scrim
    }

    MouseArea {
      anchors.fill: parent
      onClicked: root.dismiss()
    }

    BorderSurface {
      id: card
      width: Math.min(Style.space(420), panel.width - Style.gapsOut * 2)
      height: column.implicitHeight + Style.spacing.panelPadding * 2
      anchors.centerIn: parent
      radius: Style.cornerRadius
      color: Commons.Color.menu.background
      borderSpec: Border.surfaceSpec("menu", "border", Commons.Color.menu.border, Math.max(1, Style.space(2)))
      padding: Style.spacing.panelPadding

      MouseArea { anchors.fill: parent; onClicked: {} }

      Item {
        id: keys
        anchors.fill: parent
        focus: true

        Keys.priority: Keys.BeforeItem
        Keys.onPressed: function(event) {
          if (event.key === Qt.Key_Escape) {
            if (root.filterText) root.filterText = ""
            else root.dismiss()
          } else if (event.key === Qt.Key_Down || event.key === Qt.Key_Tab) {
            root.current = (root.current + 1) % root.found.length
          } else if (event.key === Qt.Key_Up || event.key === Qt.Key_Backtab) {
            root.current = (root.current + root.found.length - 1) % root.found.length
          } else if (event.key === Qt.Key_Return || event.key === Qt.Key_Enter) {
            root.choose(root.found[root.current], !!(event.modifiers & Qt.ShiftModifier))
          } else if (Util.editsFilter(event, root.filterText)) {
            root.filterText = Util.editedFilter(event, root.filterText)
          } else if (event.text && event.text.length === 1 && event.text.charCodeAt(0) >= 32 && event.text.charCodeAt(0) !== 127) {
            root.filterText += event.text
          } else {
            return
          }
          event.accepted = true
        }
      }

      Column {
        id: column
        x: card.contentLeftInset
        y: card.contentTopInset
        width: card.width - card.contentLeftInset - card.contentRightInset
        spacing: Style.space(4)

        Text {
          textFormat: Text.PlainText
          width: parent.width
          text: root.filterText || strings.t("prompt")
          color: Commons.Color.menu.text
          opacity: root.filterText ? 1 : 0.58
          font.family: Style.font.menuFamily
          font.pixelSize: Style.font.heading
          elide: Text.ElideRight
        }

        ListView {
          width: parent.width
          height: Math.min(contentHeight, Style.spacing.popupRowHeight * 10)
          clip: true
          model: root.found
          currentIndex: root.current

          delegate: PopupMenuRow {
            required property string modelData
            required property int index
            width: ListView.view.width
            highlighted: index === root.current
            text: root.nameOf(modelData)
            onTriggered: root.choose(modelData, false)
          }
        }

        Text {
          textFormat: Text.PlainText
          width: parent.width
          text: strings.t("hint")
          color: Commons.Color.menu.text
          opacity: 0.58
          font.family: Style.font.menuFamily
          font.pixelSize: Style.font.bodySmall
          elide: Text.ElideRight
        }
      }
    }
  }
}
