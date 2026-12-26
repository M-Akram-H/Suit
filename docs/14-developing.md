# 14. Developing

For changing Suit itself. [Chapter 12](12-how-it-works.md) explains the design; this one
is the practical side.

## What you need

- **Rust** 1.90 or newer ([rustup.rs](https://rustup.rs)). The code uses the 2024 edition.
- **Python** (3.12 is what the tests run on) with **Manim 0.21.0** and **manim-slides 5.7.0**, and what
  Manim needs from the system: Cairo, Pango and LaTeX.

On Ubuntu or Debian:

```bash
sudo apt install build-essential pkg-config python3-dev python3-venv \
    libcairo2-dev libpango1.0-dev \
    texlive-latex-extra texlive-fonts-recommended texlive-science cm-super dvisvgm
python3 -m venv .venv
.venv/bin/pip install -r requirements.txt
```

`requirements.txt` pins the two versions the catalogue is written against.
`docker/constraints.txt` lists every package of an environment in which all tests pass,
for an exact copy: `pip install -r requirements.txt -c docker/constraints.txt`.

Suit looks for its Python in this order: the `SUIT_PYTHON` environment variable; the
Python that came with an installed Suit (`python\python.exe` next to `suit.exe` on
Windows, `/usr/lib64/suit/python` for `/usr/bin/suit`, `Contents/Resources/python` in
Suit.app); a `.venv` next to the deck or in a
folder above it; a `.venv` above the working directory; the environment Suit 0.1's set-up
made (`~/.local/share/suit/venv`, on Windows `%LOCALAPPDATA%\Suit\venv`); and finally
`python3` (on Windows `python`). A LaTeX that came with Suit (`TinyTeX\bin\windows` next
to `suit.exe`, `TinyTeX/bin/universal-darwin` in Suit.app) is put first on the `PATH` of
the Python it starts. A Suit built from its
source has neither, and uses the `.venv`.

## Running

```bash
./run.sh                      # builds what changed and starts the editor on the sample deck
./run.sh --new                # an empty deck
./run.sh talk.suit.json       # a deck of your own
cargo run -p suit-cli -- check examples/sample.suit.json
```

`run.sh` checks first that its Python can import Manim, and says what to do if not.

## The layout

```
apps/suit            the window: command line, then hands over to crates/ui
apps/suit-cli        check, timeline, export, pdf, website, probe, signature, sample
crates/core          the deck's data types
crates/sig           the catalogue (builtin.rs), its types, Manim's colours
crates/check         the checker
crates/codegen       export and probes; formula.rs; probe.py, plot.py, tangent.py
crates/render        the Python sidecar; server.py
crates/export        the PDF (pdf.rs), the website (site.rs, render.py, assets/site/),
                     its password (lock.rs) and a server to watch it here (serve.rs)
crates/engine        the session: edit.rs, preview.rs, present.rs, pictures.rs,
                     recovery.rs, library.rs; library/ holds the built-in pieces
crates/ui            the window: one file per panel
crates/update        Suit updating itself: asking GitHub, downloading, installing
docs/                these chapters, and spec/manim-core.md
examples/            example decks; sample.suit.json is compiled into the editor
tools/               checks against the installed Manim, the smoke test, the library
docker/              what the Docker image needs besides the programs
packaging/           the installers: appimage/, linux/, macos/, windows/, bundle.py
.github/workflows/   Suit for Macs and for Windows, built and tried on GitHub; everything
                     a release has
```

## Tests

```bash
cargo test --workspace
```

runs the tests that need no Manim: about 140, in a second or two. They cover the checker
rule by rule, the export text, the formula language, every kind of edit with undo, the
pages of a PDF, and the window driven by simulated clicks and keys.

```bash
SUIT_PYTHON="$PWD/.venv/bin/python" cargo test --workspace -- --ignored
```

runs the 29 that use the real Manim, in two to three minutes: the probe, every maths
object drawn, the
incremental preview against a run from scratch, recordings against predicted frame
counts, stopping a Manim that hangs, a website made, made again and stopped, its videos
counted picture by picture as the processor and as a graphics card encode them, and the
window from start to presenting. One more asks GitHub for Suit's newest release and
downloads a file of it, and so needs the internet.

Before a commit:

```bash
cargo fmt --all
cargo clippy --workspace --all-targets
```

Lines are 100 columns wide (`rustfmt.toml`), and `unsafe` code is forbidden in the whole
workspace.

## The tools

All of them need the Python with Manim.

| Tool | What it does |
|---|---|
| `tools/check_catalog.py` | Checks the catalogue against the installed Manim: every kind and its parent, every setting's name, default lengths and easings, constants, what a fill colour and a stroke colour do to each object, and that what is made of parts (Axes, a Grid) shows nothing of the look it is made with while `set color` and `set stroke` do, nor a picture of a colour. |
| `tools/verify_quirks.py` | Confirms the Manim behaviours the specification's section 6 relies on, one verdict per claim. |
| `tools/verify_render.py` | Compares the frames of a manim-slides render with the numbers the checker predicted. |
| `tools/contact_sheet.py` | Tiles sampled frames of every slide of a render into one picture, for a look at a whole deck. |
| `tools/introspect.py` | Prints Manim's real signatures for the names the catalogue uses. For when the catalogue is extended. |
| `tools/gen_colors.py` | Regenerates `crates/sig/src/colors.rs` from Manim's colour constants. |
| `tools/library.py` | Builds the pieces and templates that come with Suit ([chapter 16](16-the-library.md)): a deck file and a picture for each in `crates/engine/library/`, and the list that compiles them in, `crates/engine/src/builtin_library.rs`. Each is written with the skill's deck library and checked by `suit-cli`. Run it after `cargo build -p suit-cli`; `--pictures` draws every card again with Manim, otherwise only the new ones are. |
| `tools/check_website.js` | Watches an exported website in Chromium as a visitor would: it plays, Next and Rewind work, the notes and the PDF are there. For a website locked with a password, also that a wrong password is refused, the right one opens it, a reload does not ask again and the page explains itself when opened from the disk. `node tools/check_website.js talk-website [PASSWORD]`; needs Playwright with its Chromium. |
| `tools/smoke.sh` | Starts the real window on a hidden display, presses the keys a presenter would, and saves a picture after each. Needs Xvfb, openbox, xdotool, ImageMagick and a software Vulkan driver. |

The catalogue check is the one to run after any change to `crates/sig`:

```bash
cargo run -q -p suit-cli -- signature | .venv/bin/python tools/check_catalog.py
```

```
manim 0.21.0: 690 catalogue facts checked, 0 problem(s)
```

A picture of the window, for documentation or for a bug report:

```bash
cargo run -p suit -- examples/sample.suit.json --select 2:6 --screenshot editor.png
```

## Adding to the catalogue

Say Manim has an object or an animation that Suit should offer.

1. **Look at what Manim takes.** `tools/introspect.py` prints the real signature.
2. **Describe it in `crates/sig/src/builtin.rs`**: its kind and parent, its settings with
   their types, and for an animation the *role* of each object it takes (does it bring
   the object in, change it, use it up?). The roles are what the checker reasons with;
   the specification's section 5.4 defines them.
3. **Run the catalogue check.** It fails if a name or a default is not Manim's.
4. **For an object**, give it a place in the window: the `PALETTE` or `MORE` list in
   `crates/ui/src/stage.rs`, an everyday name and what it starts with in
   `crates/engine/src/edit.rs`. Friendlier labels for settings go in `label()` in
   `crates/ui/src/editors.rs`. An animation needs none of this: the **▾** menu is
   filled from the catalogue.
5. **Add it to Appendix A** of the specification.

Nothing in the checker or the code generator changes: they work from the catalogue.

Something Manim does not have, like the graph that looks before it draws, is written in
Python next to `crates/codegen/src/plot.py`, added to the catalogue the same way, and
emitted into probes and exports by `crates/codegen/src/lib.rs`. Smaller ones, like the code
listing or the tree, go into `crates/codegen/src/maths.py` and are named in
`MATHS_CLASSES` there. One that draws an outline of its own besides its parts (a card, a
tree's edges) takes `_OnlyParts` first, so that its parts are counted from 0 as the deck
counts them.

## Adding to the library

A piece or template that comes with Suit is a function in `tools/library.py`, under
`@item(family, name, about)`, that writes a deck with the skill's deck library. A piece
has one slide, a template more; the first slide's notes are what the presenter says.
Run `python3 tools/library.py` and look at the new picture in `crates/engine/library/`;
`cargo test -p suit-engine --test library` then checks that every item is a deck without
problems that can be put on a slide twice, and with `--ignored` that Manim plays it.

## The specification comes first

`docs/spec/manim-core.md` defines the language: syntax, typing rules, meaning,
translation. A change to what a deck *means* is a change to that document first, and to
the code second. A claim in it about Manim is marked **[src]** if it was read in Manim's
source and **[run]** if a tool confirms it by running Manim.

Changes that are only about the window need no change to the specification.

## Building the installers

Three are built on Linux, and the disk image for Macs on a Mac; all land in `out/dist/`.
Each brings everything Suit needs: a Python of Suit's own ([python-build-standalone](https://github.com/astral-sh/python-build-standalone),
3.12) with exactly the packages of `docker/constraints.txt` installed into it, and on
Windows, on Macs and in the AppImage a LaTeX ([TinyTeX](https://yihui.org/tinytex/)'s smallest
edition, with the four packages Manim's formulas need besides). `packaging/bundle.py` downloads them, checks each
download against a checksum written in it (the LaTeX packages against TeX Live's own
list), and keeps them in `target/bundle/downloads`, so that only the first build needs
the internet. To move to newer versions, change the versions and checksums at the top of
that file. `packaging/THIRD-PARTY.md`, which every installer carries, lists what comes
with Suit and under which licences, and how their source code is to be had where their
licences ask for it.

**Licences.** Suit is under the MIT licence (`LICENSE`), and every installer carries it;
the Windows setup shows it on a first install, and the Mac's disk image before it opens.
The Rust crates Suit is built with are under their own licences, which ask for their
notices to come with the programs: `packaging/licenses/RUST-CRATES.txt` has them, every
installer carries it, and `packaging/rust-notices.py` writes it from `Cargo.lock` and the
crates' sources. Run it after `Cargo.lock` changes; the installers' builds stop until it
has. It takes a crate only under a permissive licence (MIT, Apache-2.0, BSD and the like;
of a choice, the first of those), and stops at one that is not. No crate is published on
crates.io: `publish = false`.

**The AppImage**, one file for every Linux distribution, is built in two containers. It
needs Docker and Python, and nothing else:

```bash
packaging/appimage/build-appimage.sh      # out/dist/Suit-<version>-x86_64.AppImage
packaging/appimage/test-appimage.sh       # tries it on six distributions
```

Suit is compiled in AlmaLinux 8 (`packaging/appimage/Dockerfile`): a program runs on
systems whose C library is as old as the one it was built against or newer, and glibc 2.28
is older than any distribution's of the last years. Suit itself needs nothing else from
the system to start; what draws the window (Vulkan or OpenGL, X11 or Wayland) it finds
while it runs. The two parts of Manim written in C, pycairo and ManimPango, have no
ready-made Linux wheels, so they are compiled there too: pycairo against AlmaLinux's
Cairo, ManimPango against a Pango that `build-text.sh` compiles first, with FriBidi, GLib,
HarfBuzz and Fontconfig (AlmaLinux 8's Pango is older than the 1.44 Manim asks for, and
its Fontconfig cannot read today's font settings; their sources are pinned in
`bundle.py`, and what is compiled is kept in `target/appimage/text` until they or the
script change; Fontconfig's warning that Pango "uses it without calling FcInit()",
which Pango's starting it in a thread of its own sets off, is taken out of its source).
`bundle.py native-libraries` then copies the libraries the two use, with what those use
in turn (all but the C library's own), unchanged into `python/lib/native`, and their
licences beside Suit's. Suit puts that folder in
`LD_LIBRARY_PATH` for the Python it starts when the folder is there, which is only in the
AppImage. (`auditwheel`, which would put the libraries inside the wheels, renames them and
rewrites the modules with `patchelf`, which leaves ManimPango's crashing as it is loaded.)
`bundle.py linux-latex` adds TinyTeX for Linux, and
`bundle.py finish` takes out of the Python what Manim does not use and compiles the rest,
since nothing can be written inside an AppImage. The files are then packed, as SquashFS
behind the [AppImage runtime](https://github.com/AppImage/type2-runtime) (a release of it
pinned in `bundle.py`), in a Fedora container that has the tool for that.

`packaging/appimage/AppRun` is what the AppImage runs: Suit, or with `cli` first the
command-line tool. Started from an AppImage, Suit adds itself to the applications menu
(`apps/suit/src/appimage.rs`).

**The Fedora package** is built in a Fedora container, so that it is linked against
Fedora's own libraries. It needs Docker and Python, and nothing else:

```bash
packaging/linux/build-rpm.sh              # for Fedora 44
FEDORA=43 packaging/linux/build-rpm.sh    # for another version
```

In the container, Manim is installed into the Python with `pip`, which compiles its two
parts written in C, pycairo and ManimPango, against Fedora's Cairo and Pango. Then
`bundle.py finish` takes out what Manim does not use (Tk, the packages' tests, the
commands pip wrote, which name the folder the Python was in at the time) and compiles
the rest, because Python cannot write its compiled files under `/usr`.

`packaging/linux/suit.spec` says what the package contains and requires. It tells `rpm`
to leave the Python in `/usr/lib64/suit` alone: not to offer anything in it to other
packages, not to look for what it needs (it brings that itself), and not to strip or
rewrite it. What it does need from Fedora, the libraries pycairo and ManimPango were
compiled against, and LaTeX, is required by name. The LaTeX requirements are the
smallest set with which Manim's usual formulas typeset; the test for a change to them is
to install the package in a clean `fedora` container and draw a formula there.

**The Windows setup program** is cross-compiled and then packed with
[NSIS](https://nsis.sourceforge.io):

```bash
rustup toolchain install 1.100.1 --target x86_64-pc-windows-gnu
sudo apt install mingw-w64 nsis python3-venv   # Fedora: mingw64-gcc mingw32-nsis
RUSTUP_TOOLCHAIN=1.100.1 packaging/windows/build-windows.sh
```

Not with Rust 1.101: with GNU ld 2.41 its programs end as they start on Windows
(0xC0000005), though they run under Wine. The script looks for what causes it, wrong
relocations, and stops when it finds any, so it also tells when a newer Rust or linker
is fine again.

The Python for Windows is not run to make it: the packages' wheels for Windows are
unpacked into it by `pip install --target --platform win_amd64`. TinyTeX for Windows
comes as a 7-Zip archive, which `bundle.py` reads with py7zr, in a Python environment of
its own in `target/bundle/tools`; the LaTeX packages are added by unpacking TeX Live's
archives of them, and the list of files LaTeX looks things up in is written anew.

`packaging/windows/suit.nsi` is the setup program's script: its pages, what it writes for
Windows (the entry in Settings → Apps, Start menu, Run, the programs for `.json` files),
how it updates a Suit that is there, and the uninstaller. `packaging/windows/art.py` draws
its two pictures, `sidebar.bmp` and `header.bmp`, from the logo and Inter; run it with the
project's `.venv` after changing either. `apps/suit/build.rs` puts the icon into
`suit.exe`. The program can be tried under Wine; give Wine a prefix of its
own and switch off `winemenubuilder`, or it writes shortcuts into your real desktop:

```bash
export WINEPREFIX=/tmp/suit-wine WINEDLLOVERRIDES=winemenubuilder.exe=d
WGPU_BACKEND=vulkan wine target/windows/stage/suit.exe
```

Under Wine 9 the bundled Python runs, and the bundled LaTeX typesets Manim's formulas;
but NumPy calls `crealf` in Windows' C library, which Wine 9 does not have, so Manim
cannot draw there. Output of a Windows program under Wine is best piped (`| cat`): sent
to a file, Python finds no usable standard output.

**The disk image for Macs** with Apple silicon is built on such a Mac, with Xcode's command
line tools, Rust, Python 3.10 or newer and `pkg-config` (`brew install pkgconf`); nothing
else is installed:

```bash
packaging/macos/build-macos.sh            # out/dist/Suit-<version>-arm64.dmg
packaging/macos/test-macos.sh             # tries it as someone who downloaded it would
```

Suit is compiled for macOS 14 and newer (`MACOSX_DEPLOYMENT_TARGET`), which is what the
Mac wheels of PyAV and SciPy need. The Python for Macs is run to install Manim's packages
into it, from their wheels for Macs, all but pycairo's, which has none: `build-cairo.sh`
compiles Cairo for it first, with Pixman and libpng (sources pinned in `bundle.py`, what
is compiled kept in `target/macos/cairo`), without FreeType and Fontconfig, since Manim
gives Cairo shapes only; pycairo is compiled against that, and `delocate` puts the three
libraries into its wheel, as the other packages' wheels carry theirs. ManimPango's wheel
for Macs has Pango built into it. `bundle.py macos-latex` adds TinyTeX for Macs, whose
programs are then cut to their Apple silicon half (`lipo -thin`), and `bundle.py finish`
compiles the Python, since Suit.app is not to be written into. Suit.app holds Suit and
suit-cli in `Contents/MacOS`, and the Python, TinyTeX, the licences and the examples in
`Contents/Resources`, where Suit looks for them; `packaging/macos/Info.plist` is what
macOS knows of it. Every program and library in it is signed, from the inside out, then
the app; [dmgbuild](https://github.com/dmgbuild/dmgbuild), in a Python environment of its
own with Meson, Ninja and delocate (`target/bundle/tools-macos`), makes the disk image:
the window `art.py` draws (its picture, and `suit.icns`, from the logo and Inter), and the
licence, which macOS shows to be agreed to before opening it.

A deck opened from the Finder reaches Suit as an Apple event, not an argument;
`apps/suit/src/macos.rs` takes it, as the application is about to finish launching, and
hands the deck to the window, which opens it as File → Open would. It is the only file
of Suit with `unsafe` code, which talking to AppKit needs; the workspace forbids it
everywhere else.

GitHub's Macs build and test it (`.github/workflows/macos.yml`) when it is started by hand,
under **Actions → macOS → Run workflow** on `main`, or when a branch called `macos` is
pushed: the disk image is built on macOS 15, Suit's tests run there with the Python and
TinyTeX in Suit.app, and `test-macos.sh` tries the disk image on macOS 15 and 26. The
build is signed ad hoc, which a Mac it is downloaded to accepts only once it is allowed
in System Settings. With an Apple Developer ID, `SUIT_SIGN_IDENTITY` signs it under the
hardened runtime (`entitlements.plist` says what Suit's Python needs there) and
`SUIT_NOTARY_PROFILE` has Apple notarize it; `build-macos.sh` says how. This has not been
tried yet, for want of a Developer ID.

The Windows setup is not signed either. Windows therefore warns before running it.
**Actions → Windows → Run workflow** (`.github/workflows/windows.yml`) builds it on Linux
and tries it on Windows with `packaging/windows/test-windows.ps1`.

### Publishing a release

1. **Raise the version**: in `Cargo.toml` (`[workspace.package]`), with `cargo update
   --workspace` for `Cargo.lock` and `packaging/rust-notices.py` for the crates' notices;
   the file names in the README and in [Installing](02-installing.md); and an entry in
   `%changelog` of `packaging/linux/suit.spec`.
2. **Say what is new** in `packaging/RELEASE_NOTES.md`, in place of what it says about the
   version before.
3. Push to `main`, and on GitHub choose **Actions → Release → Run workflow**
   (`.github/workflows/release.yml`). GitHub's computers build the Windows setup, the
   AppImage, the Fedora package and the disk image for Macs, and try each: on six Linux
   distributions, on a clean Fedora, on macOS 15 and 26, and on Windows
   (`packaging/windows/test-windows.ps1`, which installs over the newest release, uses
   and removes it). The pictures of the windows are under *Artifacts*. If all of it works,
   a **draft** of the release is prepared with the files, their checksums and the notes.
4. Look at the draft under **Releases**, and press **Publish release** (behind the pencil).
   That also makes the tag.

Suit [updates itself](02-installing.md#updates) from the releases on GitHub
(`crates/update`), so a release has to be what it looks for:

- **The version** goes up in `Cargo.toml` (`[workspace.package]`), and the release's tag
  is that version with a `v`: `v1.2.0`. Suit offers a release only when its tag is newer
  than the Suit that runs.
- **The files** keep the names the builds give them: `Suit-<version>-Setup.exe`,
  `Suit-<version>-arm64.dmg`, `Suit-<version>-x86_64.AppImage` and
  `suit-<version>-1.fc<N>.x86_64.rpm`. Each Suit picks the one for how it was installed
  by those names. GitHub works out each file's SHA-256 itself, and Suit checks the
  download against it; a file without one is refused.
- **Pre-releases and drafts are never offered.** Publish a release as a pre-release to
  try it first, and make it a full release when it is ready: from then on, every Suit
  that asks is offered it.
- **The Windows setup keeps `/RESTART`.** Suit runs the newer setup program with
  `/S /RESTART`; without that option, it installs the update but does not start Suit
  again.

Asking GitHub and downloading are tried against the real releases with
`cargo test -p suit-update --test live -- --ignored`. Installing itself is tried in the
tests for the AppImage and for the script that finishes on a Mac; on Windows, on a Mac
and on Fedora it is to be tried by hand, with a release made for that.

### The Arch package

`packaging/arch/PKGBUILD` builds Suit and says where it goes. `build-pkg.sh` beside it
runs that in a container, and `test-pkg.sh` installs the package into a clean one and
runs `packaging/linux/try.sh` there.

## The Docker image

```bash
docker compose build          # after changing the code
docker compose up
```

`Dockerfile` has three stages: the editor built from source with the official Rust image,
Manim installed into a Python environment, and the image that runs, which takes the
results of the other two and adds LaTeX and a screen that is reached through a browser.
`docker/start.sh` is what runs when the container starts.

Next: [15. Troubleshooting](15-troubleshooting.md)
