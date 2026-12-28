Suit 1.2.2, for Windows, Macs with Apple silicon and Linux: the words on a slide can be read on any background.

## What is new

- **The hint on an empty slide can be read in the light theme.** *An empty slide. Pick something from the tools above to put on it.* was dark grey on black there, and it is the first thing a new deck shows. Its colour now goes by the slide's own background, not by the window's theme. So do *Waiting for Manim…* and the other messages in its place.
- **The same was mended on light slides**: the slide's number and *paused* in the corners while presenting were white on white, and the note that the picture is an earlier one was pale yellow.

[Suit 1.2.1](https://github.com/M-Akram-H/Suit/releases/tag/v1.2.1) says what came before: a step can be about any part of an object, chosen from a menu or typed.

## Install or update

| File | For |
|---|---|
| `Suit-1.2.2-Setup.exe` | Windows 10 and 11, 64-bit |
| `Suit-1.2.2-arm64.dmg` | Macs with Apple silicon, macOS 14 or newer |
| `Suit-1.2.2-x86_64.AppImage` | any 64-bit Linux from about 2019 on |
| `suit-1.2.2-1.fc44.x86_64.rpm` | Fedora 44 |
| `suit-slides.zip` | The Claude skill that writes Suit decks, unchanged since 1.2.1: upload it on claude.ai under Settings → Capabilities → Skills, or unzip it into `~/.claude/skills/` for Claude Code |

- **From 1.2.0 or 1.2.1, and from 1.1.0 or 1.1.1 on Fedora**: *Menu → Check for updates*.
- **From 1.0.1 or older**: install this version over it by hand, once. Decks and settings stay.
- **Windows** may say that it *protected your PC*, as the setup is not signed: **More info**, then **Run anyway**.
- **A Mac** blocks Suit the first time, as it is not notarized: **System Settings → Privacy & Security → Open Anyway**.

[Installing](https://github.com/M-Akram-H/Suit/blob/main/docs/02-installing.md) says more.

## How it was tried

Each file was installed and used on GitHub's computers before this release was prepared: it drew a text and a formula, made a PDF of the sample deck, and opened the window on it.

- The Windows setup on Windows Server 2025, installed over 1.2.1 and removed again.
- The disk image on macOS 15, where all of Suit's tests ran as well, and on macOS 26.
- The AppImage on Ubuntu 20.04 and 24.04, Debian 12, Fedora 44, Arch and openSUSE Leap 15.6; the window on Ubuntu 24.04.
- The Fedora package on a clean Fedora 44.
- Not tried: a computer with a real screen and graphics card, and an update started from Suit's own menu.
