Suit 1.2.1, for Windows, Macs with Apple silicon and Linux: a step can be about any part of an object, chosen from a menu or typed.

## What is new

- **Any part of an object can be chosen.** In the library's *A function as a mapping*, the last step points at one element of a set, `f[1][2]`, but Properties only offered whole objects: once changed, it could not be changed back, or to `f[1][1]`. The **▾** beside an object now opens a menu of its parts, each with what it is, `f[1][2] “b”`, and the canvas outlines the one the pointer is on. So with the letters of a formula, the cells of an array, the nodes of a tree and the members of a group.
- **Or typed.** The object is a text field: `circle`, `f[1][1]`. If there is no such object or part, the field says so in red, with why, and the step stays as it was. [Saying which object](https://github.com/M-Akram-H/Suit/blob/main/docs/06-steps-and-animations.md#saying-which-object)
- **The same was mended wherever else a deck held something Properties could not change**: the members of a group after it was made, an object made on the spot inside a setting, and a point in front of the slide or behind it.
- **What came on part by part can leave as a whole.** With both sets and all arrows of a mapping on the slide, or all cells of an array, *FadeOut* takes the whole object; this used to be refused as "only part of it is on the slide".
- **A long slide title** no longer runs into the slide's length in the list of slides.

[Suit 1.2.0](https://github.com/M-Akram-H/Suit/releases/tag/v1.2.0) says what came before: a clearer look, and less than half the memory once Suit is left alone.

## Install or update

| File | For |
|---|---|
| `Suit-1.2.1-Setup.exe` | Windows 10 and 11, 64-bit |
| `Suit-1.2.1-arm64.dmg` | Macs with Apple silicon, macOS 14 or newer |
| `Suit-1.2.1-x86_64.AppImage` | any 64-bit Linux from about 2019 on |
| `suit-1.2.1-1.fc44.x86_64.rpm` | Fedora 44 |
| `suit-slides.zip` | The Claude skill that writes Suit decks, where only a note on mappings is new: upload it on claude.ai under Settings → Capabilities → Skills, or unzip it into `~/.claude/skills/` for Claude Code |

- **From 1.2.0, and from 1.1.0 or 1.1.1 on Fedora**: *Menu → Check for updates*.
- **From 1.0.1 or older**: install this version over it by hand, once. Decks and settings stay.
- **Windows** may say that it *protected your PC*, as the setup is not signed: **More info**, then **Run anyway**.
- **A Mac** blocks Suit the first time, as it is not notarized: **System Settings → Privacy & Security → Open Anyway**.

[Installing](https://github.com/M-Akram-H/Suit/blob/main/docs/02-installing.md) says more.

## How it was tried

Each file was installed and used on GitHub's computers before this release was prepared: it drew a text and a formula, made a PDF of the sample deck, and opened the window on it.

- The Windows setup on Windows Server 2025, installed over 1.2.0 and removed again.
- The disk image on macOS 15, where all of Suit's tests ran as well, and on macOS 26.
- The AppImage on Ubuntu 20.04 and 24.04, Debian 12, Fedora 44, Arch and openSUSE Leap 15.6; the window on Ubuntu 24.04.
- The Fedora package on a clean Fedora 44.
- Not tried: a computer with a real screen and graphics card, and an update started from Suit's own menu.
