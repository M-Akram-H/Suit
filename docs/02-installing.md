# 2. Installing

There are six ways to run Suit.

| Way | For whom | What you install |
|---|---|---|
| [**The Windows installer**](#with-the-installer-on-windows) | Windows 10 and 11 | One setup program. It brings everything: Suit, a Python of its own with Manim, and LaTeX. |
| [**The disk image for Macs**](#with-the-disk-image-on-a-mac) | Macs with Apple silicon (M1 and newer), macOS 14 Sonoma and newer | One disk image. Suit.app in it brings everything, as the Windows installer does. |
| [**The AppImage**](#with-the-appimage-on-any-linux) | Any Linux distribution of the last years | Nothing: one file, which you run. It brings everything, as the Windows installer does. |
| [**The Fedora package**](#with-the-package-on-fedora) | Fedora Linux | One RPM. It brings Suit and a Python of its own with Manim; `dnf` adds LaTeX from Fedora. |
| [**Docker**](#with-docker-on-any-machine) | Everyone, on Linux, macOS (also on Intel) or Windows | Git and Docker. Manim, LaTeX and Suit itself come in the image. Suit is shown in a web browser. |
| [**From the source**](#without-docker-on-linux) | Developers | Rust, Python, Manim, LaTeX |

The installers are on the [Releases page](https://github.com/M-Akram-H/Suit/releases).
Suit 1.1.1 is made for Fedora so far; for Windows, Macs and the AppImage, the newest is
[Suit 1.0.1](https://github.com/M-Akram-H/Suit/releases/tag/v1.0.1), and its file names
below say 1.0.1.

All four bring the Python Suit draws with, with Manim and everything Manim needs
installed into it, in Suit's own folder. It is for Suit alone: no other program uses it,
it uses no other Python that may be on the computer, and nothing of it is installed for
the whole computer. Nothing has to be downloaded or set up after installing.

### Updates

Suits newer than 1.0.1 keep themselves up to date. Once a day, when it starts, Suit asks
GitHub which release is the newest. If it is newer than the Suit that runs, a strip under
the tools says so, with **What's new** and **Download and install**:

1. Suit downloads the update while you go on working, with a bar that shows how far it
   is. **Stop** stops it. The download is checked against the size and the SHA-256 GitHub
   gives for the file, and is not used if either differs. On Fedora it goes into
   `~/.cache/suit/update`, which only you can open, so that nobody else who uses the
   computer can change the package before it is installed.
2. Once it is there, Suit asks about unsaved changes, as when it closes; **Keep editing**
   waits, and **Restart and install** in the strip goes on when you are ready. It never
   restarts during a presentation.
3. Suit closes, the update is installed, and Suit starts again with the deck that was
   open. The status bar says which version it is now.

How it installs depends on how Suit was installed: on Windows the newer setup program
runs without asking anything, on a Mac the new Suit.app takes the old one's place in
Applications, the AppImage is replaced by the newer file in the same folder, and on Fedora
`dnf` installs the newer package, after asking for your password. A Suit built from the
source or run with Docker cannot update itself: the strip offers the **Download page**.

**Menu → Check for updates** asks at once. **Menu → Check for updates each day** turns
the daily asking off and on. Asking sends nothing about you or your decks: it reads the
same public page a browser would. Without an internet connection, the daily asking says
nothing.

Suit 1.0.1 and earlier do not ask: update them once by hand, as below.

## With the installer, on Windows

### What you need

Windows 10 or 11 (64-bit), and about 700 MB of free space. You do not need to be
an administrator, nor an internet connection once you have the setup program: everything
goes into your own account.

### Installing

1. Download `Suit-1.0.1-Setup.exe` (157 MB) and run it.
2. Windows may say ***Windows protected your PC***. That is what it says about any
   program whose maker has not bought a signing certificate. Choose **More info**, then
   **Run anyway**.
3. Click through the four pages: what Suit is, its licence (MIT), and then **Where and
   how**: the folder Suit goes into, whether it gets a shortcut on the desktop, and whether
   decks open in Suit with a double-click. The last page starts Suit.

Afterwards Suit is in the Start menu (type *Suit*), and typing `suit` in **Run**
(Windows+R) starts it too.

**Opening decks with a double-click.** Windows tells files apart by their last ending
alone, and a deck (`name.suit.json`) ends in `.json`, as many other files do. So Suit is
made the program that opens `.json` files only on a computer where no other program has
been chosen for them, by you or by a program you installed; it never takes them over
from another. Everywhere, a deck can be opened with a right-click → **Open with** →
**Suit**, where **Always** makes Suit the program for every `.json` file. A `.json` file
that is not a deck opens Suit with a message saying so.

### Updating

Suit [updates itself](#updates). By hand: run the setup program of the newer Suit. It
sees the Suit that is there, says which
version it will replace, and updates it in the same folder with the choices made the first
time, asking nothing else. Your decks, your library and your settings stay. If Suit is
open, it asks you to close it first.

Updating from Suit 0.2 also tidies up after it: its folder in the Start menu becomes a
single entry. If an earlier Suit had Manim set up for your account (Suit 0.1), the setup
program asks whether that may go: Suit no longer uses it.

### For many computers

`Suit-1.0.1-Setup.exe /S` installs, or updates, without a window and without asking;
`/D=C:\Path\To\Suit`, last on the line, chooses the folder. It installs for the account
that runs it. `uninstall.exe /S`, in Suit's folder, removes it the same way.

### What goes where

| What | Where |
|---|---|
| Suit, its examples, the uninstaller, the licences | `%LOCALAPPDATA%\Programs\Suit` |
| The Python with Manim, and the LaTeX ([TinyTeX](https://yihui.org/tinytex/)) | `python` and `TinyTeX`, in the same folder |
| What Manim has typeset, the decks opened lately, the chosen theme, your library, copies of unsaved decks | `%LOCALAPPDATA%\Suit` |
| Shortcuts | The Start menu, and the desktop if you chose so |

**More LaTeX.** The LaTeX that comes with Suit has what Manim's ordinary formulas need.
For a formula that uses a package it does not have, the status bar names the file LaTeX
could not find; [chapter 15](15-troubleshooting.md#the-installers) says how to add it.

**Uninstalling**: Settings → Apps → Suit. It takes the Python and the LaTeX with it, and
asks whether what Suit kept to work faster (what Manim typeset, the decks opened lately,
the theme) should go as well. The pieces and templates you kept in the
[library](16-the-library.md) stay, and so do your decks, wherever they are.

### What it was tested on

The Windows build is made on Linux, and there has been no Windows PC to try it on. Under
[Wine](https://www.winehq.org/) 9, which runs Windows programs on Linux, the setup
program installs fresh, silently (`/S`, in half a minute) and over Suit 0.2 (replacing its
Start-menu folder with one entry and keeping the choices), writes what Windows needs to list it in Settings → Apps, to
offer it for `.json` files and to start it from **Run**, and uninstalls cleanly, leaving
the library. The installed `suit-cli` checks decks and finds the Python and the LaTeX
that came with it; that LaTeX typesets Manim's formulas into the same shapes as on Linux;
and every package Manim uses loads in that Python but NumPy, which calls a function of
Windows' C library (`crealf`) that Wine 9 does not have, and Wine stops it. Drawing with
Manim could therefore not be tried there. If something fails on your PC, `suit-cli
doctor` ([chapter 15](15-troubleshooting.md)) says what Suit found; please
[report it](15-troubleshooting.md#reporting-a-problem).

## With the disk image, on a Mac

### What you need

A Mac with Apple silicon (M1 or newer) and macOS 14 Sonoma or newer, and about 800 MB of
free space. Macs with an Intel processor can run Suit in [Docker](#with-docker-on-any-machine).
You do not need to be an administrator, nor an internet connection once you have the disk
image.

### Installing

1. Download `Suit-1.0.1-arm64.dmg` (210 MB) and open it.
2. macOS shows Suit's licence first, the MIT licence; **Agree** opens the disk image.
3. In the window that opens, drag **Suit** onto **Applications**. Then eject the disk
   image (the ⏏ beside it in the Finder's sidebar); the `.dmg` file can go.
4. Open **Suit** from Applications. The first time, macOS says *"Suit" Not Opened*:
   Apple could not check it for malicious software. It says that of every app Apple has
   not notarized, and Suit is not yet. Choose **Done**, then open **System Settings →
   Privacy & Security**, find *"Suit" was blocked to protect your Mac* near the bottom,
   and choose **Open Anyway**, then once more **Open Anyway** with your password or Touch
   ID. macOS asks this only once.

Suit's keys are those of [chapter 4](04-the-window.md#the-keyboard), with ⌘ for Ctrl. Its
command-line tool is in the app:
`/Applications/Suit.app/Contents/MacOS/suit-cli doctor` says what Suit found
([chapter 10](10-saving-and-exporting.md#the-command-line)); to have it as `suit-cli` in
the Terminal, add `export PATH="/Applications/Suit.app/Contents/MacOS:$PATH"` to
`~/.zshrc`.

**Opening decks with a double-click.** macOS, like Windows, tells files apart by their
last ending alone, and a deck (`name.suit.json`) ends in `.json`. Suit says it edits JSON
files: a double-click on a deck opens Suit unless another app has been chosen for them,
and Suit is offered under right-click → **Open With** everywhere. To make Suit the app for
every `.json` file, select one, **File → Get Info** (⌘I), choose Suit under **Open with**,
and **Change All…**. A deck opened while Suit is open takes the place of the one in its
window, after asking about unsaved changes, as **File → Open…** does. A `.json` file that
is not a deck opens Suit with a message saying so.

### Updating

Suit [updates itself](#updates), as long as it is in a folder your account may change,
such as Applications. By hand: quit Suit, open the newer disk image, agree to the
licence, and drag Suit onto
Applications again; choose **Replace**. Your decks, your library and your settings stay:
they are not in the app. macOS may ask once more to allow the newer Suit, as in step 4.

### What goes where

| What | Where |
|---|---|
| Suit, its Python with Manim, LaTeX ([TinyTeX](https://yihui.org/tinytex/)), the example decks, the licences | Inside `Suit.app`, in `Contents/Resources` (right-click → **Show Package Contents**) |
| What Manim has typeset | `~/Library/Caches/Suit` |
| The decks opened lately, the theme, your library, copies of unsaved decks | `~/Library/Application Support/Suit` |

**More LaTeX.** The LaTeX inside Suit.app has what Manim's ordinary formulas need, and is
not to be added to (that would break the app's signature). A formula that needs more (the
status bar names the file LaTeX could not find) can use a LaTeX of the Mac's own instead,
[MacTeX](https://tug.org/mactex/): install it, and start Suit from the Terminal with
`SUIT_LATEX=system /Applications/Suit.app/Contents/MacOS/suit`.

**Removing**: quit Suit and drag it from Applications to the Bin. That takes its Python
and LaTeX with it. What Suit kept is in the two folders of your Library above: delete
`~/Library/Caches/Suit` too, and `~/Library/Application Support/Suit` if you do not want
your library and settings back (Finder → **Go → Go to Folder…** reaches them).

### What it was tested on

The disk image is built on GitHub's Macs with Apple silicon, on macOS 15, by
`.github/workflows/macos.yml`; there all of Suit's tests pass with the Python and the LaTeX
inside Suit.app. The disk image is then used as someone who downloaded it would, on macOS
15.8 and on macOS 26.7: declined, its licence keeps it shut, and agreed to, it opens; Suit.app copied out of it is signed whole and uses the Python and the LaTeX it
brings; Manim draws a text and a formula; a deck becomes a PDF and a website; the window
opens on the sample deck, its slides drawn by Manim; and a deck handed over as the Finder
does it (`open -a Suit deck.suit.json`) opens in it. Suit.app takes 590 MB once
installed. It has not been tried on a Mac with someone at it, where Gatekeeper's
**Open Anyway**, dragging to Applications and double-clicking a deck come into play, nor
on macOS 14, which GitHub no longer offers. `packaging/macos/test-macos.sh` repeats the
tests on a Mac.

## With the AppImage, on any Linux

### What you need

A 64-bit PC with a Linux distribution from about 2019 on: Ubuntu 20.04 or newer, Debian
11 or newer, Fedora, Arch, openSUSE, Linux Mint, Pop!_OS, elementary and the others built
on them. About 230 MB for the file. Nothing else: no Python, no LaTeX, no administrator.

### Running it

1. Download `Suit-1.0.1-x86_64.AppImage` (223 MB).
2. Make it a program: in the file manager, **Properties → Permissions → Allow executing
   file as program**; or in a terminal, `chmod +x Suit-1.0.1-x86_64.AppImage`.
3. Double-click it, or run `./Suit-1.0.1-x86_64.AppImage`.

The first time it starts, Suit adds itself to your applications menu, with its icon, and
tells your desktop that decks (`name.suit.json`) open in it, so that a double-click on one
does. That is all it adds, and only for your account (in `~/.local/share`). Keep the file
where it is, say in `~/Applications`: if you move it, the next start updates the menu
entry; if you delete it, the entry leaves the menu by itself.

`./Suit-1.0.1-x86_64.AppImage cli doctor` runs the command-line tool, `suit-cli`, from
the same file ([chapter 10](10-saving-and-exporting.md#the-command-line)).

**Updating**: Suit [updates itself](#updates): the newer AppImage is downloaded into the
folder of the old one, under the old one's name with the new version in it, and the old
one is deleted. By hand: download the newer AppImage and start it; delete the old one. The
menu entry follows the newest file you started.

**Removing**: delete the file. To take the menu entry away while keeping the file, delete
`~/.local/share/applications/suit-appimage.desktop`; it does not come back unless the file
is moved. What Suit kept (what Manim typeset, the decks opened lately, your library) is in
`~/.cache/suit` and `~/.local/share/suit`.

**If it does not start** and a terminal says something about FUSE: an AppImage opens
itself with the system's `fusermount3` (or `fusermount`), which desktops have and some
minimal installations leave out. Install the package `fuse3`, or start it with
`./Suit-1.0.1-x86_64.AppImage --appimage-extract-and-run`, which needs nothing and is a
little slower to start.

### What goes where

| What | Where |
|---|---|
| Suit, its Python with Manim, LaTeX ([TinyTeX](https://yihui.org/tinytex/)), the example decks | Inside the file |
| The menu entry, the icon, what a deck file is | `~/.local/share/applications`, `icons`, `mime` |
| What Manim has typeset | `~/.cache/suit` |
| The decks opened lately, the theme, your library, copies of unsaved decks | `~/.local/share/suit` |

**More LaTeX.** The LaTeX inside has what Manim's ordinary formulas need, and cannot be
added to. A formula that needs more (the status bar names the file LaTeX could not find)
can use the system's LaTeX instead: install it from your distribution (`texlive`), and
start Suit with `SUIT_LATEX=system` ([chapter 15](15-troubleshooting.md#the-installers)).

### What it was tested on

The AppImage was started as an ordinary user in clean containers of Ubuntu 20.04 and
24.04, Debian 12, Fedora 44, Arch Linux and openSUSE Leap 15.6, with nothing added but a
font: C libraries from glibc 2.31, Ubuntu 20.04's, to today's. On each it used the Python
and the LaTeX inside it, Manim drew a text and a formula, and a deck became a PDF. On
Ubuntu 20.04, the oldest, the deck also became a website; on Ubuntu 24.04 the window
opened on the sample deck, its slides drawn by Manim, on a screen nobody saw, and Suit
added itself to the applications menu. A container cannot mount an AppImage, so there it
was unpacked and run (`--appimage-extract-and-run`, otherwise the same); on a Fedora 45
desktop it mounted itself with FUSE, as when it is double-clicked, and `cli doctor` found
all working. It has not been tried with a real screen, where the menu entry, the icon and
opening a deck by double click come into play. `packaging/appimage/test-appimage.sh`
repeats the tests in containers.

## With the package, on Fedora

### Installing

Download `suit-1.1.1-1.fc44.x86_64.rpm` (138 MB) and install it:

```bash
sudo dnf install ./suit-1.1.1-1.fc44.x86_64.rpm
```

`dnf` brings the LaTeX packages Manim's formulas use from Fedora's own, and the Cairo and
Pango libraries Manim draws with, which any Fedora desktop has already. Then start
**Suit** from the applications overview, or type `suit`. A deck (`something.suit.json`)
can also be opened by double-clicking it.

### What goes where

| What | Where |
|---|---|
| `suit`, `suit-cli` | `/usr/bin` |
| The Python with Manim | `/usr/lib64/suit/python` |
| Example decks | `/usr/share/suit/examples` |
| What Manim has typeset | `~/.cache/suit` |

**More LaTeX.** The package brings what Manim's ordinary formulas need. If a formula uses
a LaTeX package that is missing, the status bar names the file LaTeX could not find; install
it with `sudo dnf install 'tex(name.sty)'`, or everything at once with
`sudo dnf install texlive-scheme-medium`.

**Updating**: Suit [updates itself](#updates), asking for your password for `dnf`. By
hand: download the newer package and `sudo dnf install` it, as above.

**Removing**: `sudo dnf remove suit`. It takes the Python with it.

**Coming from Suit 0.1**, which had Manim set up with `suit-setup`: that copy in
`~/.local/share/suit/venv` is no longer used, and can go: `rm -rf ~/.local/share/suit/venv`.

**Another Fedora version.** The package is built for Fedora 44. For another one, build
it yourself: [chapter 14](14-developing.md#building-the-installers).

### What it was tested on

The package was installed with `dnf` on a clean Fedora 44 (in a container) and used as an
ordinary user: `dnf` found everything it requires; Suit used the Python that came with it;
Manim drew texts and formulas with Fedora's LaTeX; a deck became a PDF and a website; and
the window opened on the sample deck, its slides drawn by Manim. It has not been tried on
a Fedora desktop with a real screen, where the launcher entry, the icon and opening a deck
by double click come into play. `packaging/linux/test-rpm.sh` repeats this test.

## With a package, on Ubuntu, Debian, Arch or Red Hat

These packages hold what the Fedora one does: Suit and a Python of its own with Manim in
it; LaTeX comes from the distribution. Build the one for your system from this folder, or
take it from a release that has it.

| System | Build | Install |
|---|---|---|
| Ubuntu 22.04 and newer, Debian 12 and newer | `packaging/debian/build-deb.sh` | `sudo apt install ./out/dist/suit_*_amd64.deb` |
| Arch Linux, Omarchy | `cd packaging/arch && makepkg -si` | that installs it |
| Red Hat Enterprise Linux 9 and 10, AlmaLinux, Rocky Linux | `EL=9 packaging/linux/build-rpm.sh` (or `EL=10`) | `sudo dnf install epel-release`, then `sudo dnf install ./out/dist/suit-*.el9.x86_64.rpm` |

The build scripts work in a container, with Docker or, with `DOCKER=podman`, Podman, and
install nothing on the computer they run on. `packaging/arch/build-pkg.sh` builds the Arch
package that way too. They need Python 3.10 or newer, and 64-bit x86.

On Red Hat Enterprise Linux two of the LaTeX packages are in
[EPEL](https://docs.fedoraproject.org/en-US/epel/), which is why it is added first.

### What goes where

The programs are in `/usr/bin`, Suit's Python in `/usr/lib/suit` (`/usr/lib64/suit` on
Red Hat), the examples in `/usr/share/suit`. Removing the package
with `apt remove suit`, `pacman -R suit` or `dnf remove suit` takes it all away; your
decks and your own [library](16-the-library.md) stay.

## With Docker, on any machine

### What you need

- **Git**, to get the code: [git-scm.com](https://git-scm.com/downloads).
- **Docker** with Compose:
  - Windows and macOS: [Docker Desktop](https://www.docker.com/products/docker-desktop/).
    Start it, and wait until it says it is running.
  - Linux: [Docker Engine](https://docs.docker.com/engine/install/) with the Compose
    plugin (or Docker Desktop).
- About **4 GB of free disk space**, and for the first start an internet connection.

### From nothing to a running Suit

Open a terminal (on Windows: PowerShell) and run these three lines:

```bash
git clone https://github.com/M-Akram-H/Suit.git
cd Suit
docker compose up
```

The first time, Docker builds the image: it downloads LaTeX and Manim (about 2 GB) and
compiles Suit. This takes from fifteen minutes to three quarters of an hour, depending
mostly on the internet connection. It happens once.

When the terminal says

```
Suit is starting. Open http://localhost:6080 in a web browser.
```

open **<http://localhost:6080>** in a browser. Suit is there, with its sample deck:

![The editor with the sample deck open](images/editor.png)

Click once inside the picture so that the keyboard goes to Suit, and carry on with
[chapter 3](03-first-deck.md).

### Stopping and starting again

- **Stop**: press Ctrl+C in the terminal, or run `docker compose down` in the Suit
  folder from another terminal.
- **Start again**: `docker compose up`. From the second time on this takes a few seconds.
- **In the background**: `docker compose up -d` gives the terminal back.
  `docker compose logs` shows what Suit said, `docker compose down` stops it.

### Where your decks are

The container sees one folder of your computer: **`decks`**, inside the Suit folder.
In the container it is called `/decks`, and Suit's file browser opens there.

- Save your decks there (**Menu → Save as…**).
- Put the pictures you want to use there, before choosing them with **Picture**.
- Exports appear there.

They are ordinary files on your computer, and stay when the container is stopped or the
image rebuilt. **Anything saved to another folder inside the container is lost** when it
stops.

To start straight on one of your decks instead of the sample:

```bash
docker compose run --rm --service-ports suit talk.suit.json
```

### Settings

Two things can be set, as environment variables or, more comfortably, in a file called
`.env` next to `docker-compose.yml`:

```
SUIT_SCREEN=1920x1080
SUIT_PORT=6080
```

| Setting | Meaning | Usual value |
|---|---|---|
| `SUIT_SCREEN` | The size of the screen inside the container. The browser scales it to its window, so choose the size of your browser's window, or of the projector, for a sharp picture. A smaller size makes everything in Suit larger. | `1600x900` |
| `SUIT_PORT` | The port on your computer. Change it if 6080 is taken; the address is then `http://localhost:` and that number. | `6080` |

### Things to know about the browser

- The page is [noVNC](https://novnc.com/): a remote screen in a browser tab. A small
  handle at the left edge opens its menu, with **full screen**, the clipboard, and
  settings.
- **Some keys belong to the browser.** F5 reloads the page, Ctrl+W closes the tab, and
  Ctrl+S may ask to save the page. Use Suit's buttons and menus for those: **Present**,
  **Menu → Save**. A reload is harmless, by the way: Suit keeps running in the container
  and the page connects again.
- **Copy and paste** between your computer and Suit goes through the clipboard panel of
  the handle.
- **It is drawn by the processor.** There is no graphics card in the container. Editing
  is fine; playing a slide is less smooth than in a window of its own.
- **Only your computer can reach it.** The port is bound to `127.0.0.1`, and there is no
  password in front of the screen. Think before you change that in `docker-compose.yml`.

### Other programs in the container

The image also has `suit-cli`, `manim` and `manim-slides`. They are run next to your
decks:

```bash
docker compose run --rm suit suit-cli check talk.suit.json
docker compose run --rm suit manim-slides render talk.py Deck
docker compose run --rm suit manim-slides convert Deck talk.html
docker compose run --rm suit bash
```

[Chapter 10](10-saving-and-exporting.md) explains what they are for.

### Updating and removing

```bash
git pull                 # get the new version
docker compose build     # rebuild the image; only what changed is redone
```

```bash
docker compose down --volumes --rmi all    # remove the container, its cache and the image
```

Your `decks` folder is not touched by either.

### What it was tested on

The image was built and run on Linux (x86-64) with Docker 29 and Compose 5: drawing,
typing, saving into `decks`, presenting, and the command line tools. It is made of parts
that exist for Windows, macOS and ARM processors alike, but it has **not been run on
those yet**. If it fails for you, [chapter 15](15-troubleshooting.md) says what to look
at and where to report it.

## Without Docker, on Linux

Suit then runs in a window of its own, drawn by your graphics card.

### 1. Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Version 1.90 or newer is needed.

### 2. What Manim needs from the system

On Ubuntu and Debian:

```bash
sudo apt install build-essential pkg-config python3-dev python3-venv \
    libcairo2-dev libpango1.0-dev \
    texlive-latex-extra texlive-fonts-recommended texlive-science cm-super dvisvgm
```

Other distributions have the same things under other names: a C compiler, the
development files of Cairo and Pango, and a LaTeX with the `latex-extra` and `science`
collections and `dvisvgm`. [Manim's own guide](https://docs.manim.community/en/stable/installation.html)
lists them.

### 3. Suit and Manim

```bash
git clone https://github.com/M-Akram-H/Suit.git
cd Suit
python3 -m venv .venv
.venv/bin/pip install -r requirements.txt
```

### 4. Run it

```bash
./run.sh
```

The first run compiles Suit, which takes some minutes. After that it starts at once.

```bash
./run.sh --new                       # an empty deck
./run.sh talk.suit.json              # a deck of your own
./run.sh talk.suit.json --present    # straight into presenting it
./run.sh --help                      # everything it can be started with
```

`run.sh` can be called from any folder. It checks that its Python has Manim before it
starts Suit, and says what is missing if not. To use another Python than `.venv`, name it
in `SUIT_PYTHON`:

```bash
SUIT_PYTHON=/path/to/python ./run.sh
```

If the `.venv` was made inside a [distrobox](https://distrobox.it/) container and
`run.sh` is called from outside it, the script notices and starts Suit in that container.

### macOS

On a Mac with Apple silicon, the [disk image](#with-the-disk-image-on-a-mac) is the way.
To build it from the source, `packaging/macos/build-macos.sh` makes Suit.app with its own
Python and LaTeX ([chapter 14](14-developing.md#building-the-installers)); a Suit built
with `cargo` alone runs as well, given a `.venv` with Manim, which needs Cairo, Pango and
LaTeX from Homebrew and MacTeX. On an Intel Mac, Docker is the way.

Next: [3. Your first deck](03-first-deck.md)
