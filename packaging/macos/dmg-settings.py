# What Suit's disk image is like, for dmgbuild (build-macos.sh runs it from the root of
# Suit's source, with -D app=PATH/Suit.app -D licence=LICENSE): Suit.app and a link to
# Applications side by side on the picture art.py draws, and Suit's licence agreement,
# which macOS shows to be agreed to before it opens the disk image.
#
# dmgbuild runs this file with `defines` set; what it sets in turn are its settings.
# ruff: noqa: F821 (defines comes from dmgbuild)

import os

app = defines["app"]
name = os.path.basename(app)

# Compressed with LZFSE: quick to open, and every macOS Suit runs on reads it.
format = "ULFO"
files = [app]
symlinks = {"Applications": "/Applications"}
icon = "packaging/macos/suit.icns"

# The window, the size of background.png, with nothing but the two icons in it. The places
# are their middles, as art.py drew the arrow between them.
background = "packaging/macos/background.png"
window_rect = ((200, 160), (640, 400))
default_view = "icon-view"
show_status_bar = False
show_tab_view = False
show_toolbar = False
show_pathbar = False
show_sidebar = False
show_icon_preview = False
icon_size = 128
text_size = 13
icon_locations = {name: (170, 214), "Applications": (470, 214)}


def agreement(path):
    """The licence agreement as macOS shows it: its paragraphs flowing to the width of the
    window, not broken where LICENSE breaks its lines, and Mac line ends."""
    paragraphs, lines = [], []
    for line in open(path, encoding="ascii").read().splitlines() + [""]:
        text = line.strip()
        # A new paragraph at a blank line, and each item of a list on a line of its own.
        item = len(text) > 2 and text[0] in "abcdef123456789" and text[1] == "."
        if not text or item:
            if lines:
                paragraphs.append(" ".join(lines))
            lines = []
        if text:
            lines.append(text)
        elif paragraphs and paragraphs[-1] != "":
            paragraphs.append("")
    return "\r".join(paragraphs).strip("\r")


license = {
    "default-language": "en_US",
    "licenses": {"en_US": agreement(defines["licence"])},
    "buttons": {
        "en_US": (
            "English",
            "Agree",
            "Disagree",
            "Print",
            "Save",
            'Suit is not open source. If you agree to its licence agreement, press "Agree" '
            'to open the disk image and install Suit. If you do not, press "Disagree".',
        )
    },
}
