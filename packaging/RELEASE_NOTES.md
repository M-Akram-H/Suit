Suit 1.2.0, for Windows, Macs with Apple silicon and Linux: a clearer look, and less than half the memory once it is left alone.

## What is new

- **A clearer look.** Quiet, rounded buttons, with the chosen mode filled; slimmer bars; and the settings of a step in one form, with names, fields and buttons lined up. The window opens maximized and is named after its deck.
- **The side panels keep to sensible widths.** They could be dragged until the canvas was all but gone.
- **Less memory.** The Python that draws with Manim starts much lighter, and is let go after three minutes in which nothing is edited. The next edit starts it again, which takes about half a second longer than usual. On Linux, Suit with the sample deck takes about 150 MB instead of 210, and about 60 MB when left alone. [Memory and speed](https://github.com/M-Akram-H/Suit/blob/main/docs/18-memory.md)
- **Less work for the computer.** Suit draws again only when the next frame is due, and sleeps when there is nothing to do.
- **On Fedora, Suit is ready to draw about a second sooner.** Its Python compiled most of its files anew at every start.
- **On Omarchy**, Suit follows the desktop's theme, and brings a bar widget and a deck picker. They come with the [Arch package](https://github.com/M-Akram-H/Suit/blob/main/docs/17-omarchy.md), which is built from the source.
- **On Fedora, updates are downloaded where nobody else can reach them**: into `~/.cache/suit/update` instead of the shared `/tmp`. An update whose SHA-256 GitHub does not give is refused.

**New on Windows, on Macs and in the AppImage**, which were still at 1.0.1:

- **A website can be locked with a password**, for slides only some are to see: *Export website... → Lock it with a password*. [How it works](https://github.com/M-Akram-H/Suit/blob/main/docs/10-saving-and-exporting.md#locking-it-with-a-password)
- **Suit updates itself.** From this version on, it asks GitHub once a day whether there is a newer one, and offers to install it. *Menu → Check for updates* asks at once.
- **Texts and formulas of several lines**: Enter starts a new line.
- **Lines can be grabbed and dragged** on the canvas, also when they lie flat.

## Install or update

| File | For |
|---|---|
| `Suit-1.2.0-Setup.exe` | Windows 10 and 11, 64-bit |
| `Suit-1.2.0-arm64.dmg` | Macs with Apple silicon, macOS 14 or newer |
| `Suit-1.2.0-x86_64.AppImage` | any 64-bit Linux from about 2019 on |
| `suit-1.2.0-1.fc44.x86_64.rpm` | Fedora 44 |
| `suit-slides.zip` | The Claude skill that writes Suit decks, the same as with 1.1.1: upload it on claude.ai under Settings → Capabilities → Skills, or unzip it into `~/.claude/skills/` for Claude Code |

- **From 1.1.0 or 1.1.1 on Fedora**: *Menu → Check for updates*.
- **From 1.0.1 or older**: install this version over it by hand, once. Decks and settings stay.
- **Windows** may say that it *protected your PC*, as the setup is not signed: **More info**, then **Run anyway**.
- **A Mac** blocks Suit the first time, as it is not notarized: **System Settings → Privacy & Security → Open Anyway**.

[Installing](https://github.com/M-Akram-H/Suit/blob/main/docs/02-installing.md) says more.

## How it was tried

Each file was installed and used on GitHub's computers before this release was prepared: it drew a text and a formula, made a PDF of the sample deck, and opened the window on it.

- The Windows setup on Windows Server 2025, installed over 1.0.1 and removed again.
- The disk image on macOS 15, where all of Suit's tests ran as well, and on macOS 26.
- The AppImage on Ubuntu 20.04 and 24.04, Debian 12, Fedora 44, Arch and openSUSE Leap 15.6; the window on Ubuntu 24.04.
- The Fedora package on a clean Fedora 44, and installed over 1.1.1.
- Not tried: a computer with a real screen and graphics card, an update started from Suit's own menu, and the bar widget and the deck picker being clicked on an Omarchy desktop.
