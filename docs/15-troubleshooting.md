# 15. Troubleshooting

## Docker

**`docker compose up` fails while building.**
Mostly a download that broke. Run it again: Docker keeps the stages that finished and
carries on from there. If it keeps failing at the same place, the message above the
failure says which download or which command it was.

**`docker: 'compose' is not a docker command`, or `docker-compose: command not found`.**
Compose is missing. With Docker Desktop it is included. On Linux, install the
`docker-compose-plugin` package and use `docker compose` (with a space).

**The browser says it cannot connect, or noVNC shows *Failed to connect to server*.**
The container is not running, or not yet. Look at it:

```bash
docker compose ps
docker compose logs
```

The address works once the log says *Suit is starting*. If the container has stopped,
the log ends with the reason.

**`port is already allocated`.**
Something else on your computer uses port 6080. Choose another, in a file `.env` next to
`docker-compose.yml`:

```
SUIT_PORT=6081
```

and open `http://localhost:6081`.

**The container does not start on Windows, and the log mentions `bash\r` or
`no such file or directory`.**
The start script was checked out with Windows line endings. The repository tells Git not
to do that, so this only happens with a copy made in another way. Clone again with
`git clone`, and rebuild with `docker compose build`.

**Keys do nothing.**
Click once inside the picture: the keyboard goes to Suit only while the picture has it.
Keys the browser keeps for itself (F5, Ctrl+W, sometimes Ctrl+S) never arrive; use the
**Present** button and the **Menu**.

**The picture is blurred, or everything is too small.**
The browser scales the screen inside the container to its window. Set `SUIT_SCREEN` in
`.env` to the size of your browser window for a sharp picture, or to something smaller,
like `1280x720`, to make everything larger. Then `docker compose up` again.

**A deck I saved is gone.**
It was saved outside `/decks`, and went with the container. Only the `decks` folder is
kept ([chapter 2](02-installing.md#where-your-decks-are)).

**The files in `decks` belong to root (Linux).**
This happens if the `decks` folder did not exist and Docker made it. Take it back, and
it stays yours:

```bash
sudo chown -R "$USER" decks
```

## The installers

**Windows says *Windows protected your PC*.**
The setup program is not signed. Choose **More info**, then **Run anyway**.

**After installing a newer Suit over Suit 0.1.**
Suit 0.1 had Manim installed separately, into `%LOCALAPPDATA%\Suit\venv` on Windows and
`~/.local/share/suit/venv` on Fedora. Suit brings its own now and no longer uses that one.
The Windows setup offers to remove it; on Fedora, remove it with
`rm -rf ~/.local/share/suit/venv`.

**Suit does not open on Windows, and a note opens instead.**
Suit tried three ways of drawing its window and none started, which is mostly a graphics
driver that is missing or too old. The note says what the system reported.

**A formula needs a LaTeX package Suit did not bring.**
The status bar names the file LaTeX could not find. On Fedora, install it with
`sudo dnf install 'tex(name.sty)'`. On Windows, the TinyTeX that came with Suit has its
own package manager: in a command window, run
`"%LOCALAPPDATA%\Programs\Suit\TinyTeX\bin\windows\tlmgr.bat" install name`. The
LaTeX inside the AppImage cannot be added to: install your distribution's (`texlive`, with
the package in it) and start the AppImage as `SUIT_LATEX=system ./Suit-….AppImage`, which
uses the system's LaTeX instead of its own. `suit-cli doctor` says which one Suit uses.

**The AppImage does not start.**
Run it from a terminal to see why. If it mentions FUSE, install the package `fuse3`, or
start it with `--appimage-extract-and-run`. If it says `GLIBC_2.28 not found`, the
distribution is older than 2018, which the AppImage does not reach; build Suit from the
source there ([chapter 2](02-installing.md#without-docker-on-linux)).

**The AppImage is not in the applications menu.**
Suit adds it when it is started from the AppImage, once for each place the file is in.
Some desktops read the menu again only at the next login. If the entry was deleted by
hand, Suit leaves it deleted until the file is moved; delete
`~/.local/share/suit/appimage.txt` to have it added at the next start.

## The canvas stays empty

**The status bar says *Preview stopped: … has no Manim*, or *There is no Python here*.**
Suit has not found a Python with Manim. `suit-cli doctor` (on Windows
`"%LOCALAPPDATA%\Programs\Suit\suit-cli.exe" doctor`) says which Python it uses and what
that Python says when asked to draw. An installed Suit brings its own: if it is missing,
part of the installation was removed; install Suit again. If `SUIT_PYTHON` is
set, it is used before Suit's own: unset it. From the source, start Suit with `./run.sh`, which looks for the right Python and says what is
missing. In any case a Python that has Manim can be named in `SUIT_PYTHON`. If `run.sh`
reports that the `.venv` was made for another Python version, the `.venv` was created on
another system or before an upgrade: delete it and make it again
([chapter 2](02-installing.md#3-suit-and-manim)).

**It says *Asking Manim…* for a long time.**
The very first time, LaTeX typesets every formula and builds its font caches, which
takes a while. Later runs reuse the results. If it never ends, **Stop** appears
after four seconds; press it, and **Try again**.

**It says *Preview stopped* with a LaTeX error.**
A formula cannot be typeset. The message names it. Common causes are an unclosed brace
and a command from a LaTeX package that is not loaded. Correct the formula; the preview
starts again by itself.

**It says *Preview stopped* with a Python error.**
If the deck has a **Python code** step, look there first. Otherwise a formula probably
divides by zero.

**The canvas says *Manim stopped before this, so the picture is an earlier one*.**
Manim could not run the deck as it is now, and the canvas kept what it had. The status bar
and Problems say why.

## Things that look wrong but are Manim

**A fill colour does not show.**
Manim fills nothing unless given a fill opacity, and a line has no inside at all. Suit
warns and offers the correction ([chapter 5](05-objects.md#colours)).

**A stroke colour does not show.**
Texts, formulas, numbers, dots and braces have no outline until they are given a stroke
width. Suit adds one when you add the stroke colour, and warns of one that has none
([chapter 5](05-objects.md#colours)).

**A colour given to Axes or a Grid does not show.**
Manim builds their lines separately, and a setting of the whole reaches none of them. Suit
does not offer such a setting, and warns of one that is there. Use **Then also… → set
color** ([chapter 5](05-objects.md#colours)).

**A graph does not line up with the ticks of the Axes.**
A graph is drawn in scene units, and Manim's Axes are not. Use a **Grid** behind a graph
([chapter 7](07-graphs-and-tangents.md#units-and-what-to-draw-it-on)).

**An object rotates by shrinking and growing instead of turning.**
That is how Manim animates a changed *rotate*. Use the **Rotate** animation
([chapter 6](06-steps-and-animations.md#animating-a-change)).

**A slide starts with the objects of the slide before.**
Slides share one scene. Begin a slide with **More → Clear the slide**, or with FadeOut
steps for what should go ([chapter 9](09-slides-and-presenting.md#slides)).

## Speed

**Every edit takes a moment to show.**
That is Manim working out the scene. The slide you are on comes first, within about a
second, while the bar says *Asking Manim…*; then the slides after it, which the change
may have moved, while it says *Updating the slides after this one…*. You can go on
editing meanwhile: the work starts
over with the newest deck. Slides before the one you are editing are not run again.

**Play does not start at once.**
The slide has not been played through by Manim yet, or has just changed. Suit does this
in the background when the deck is left alone for a moment.

**Presenting stutters.**
Suit draws every frame as it shows it. For a talk, export the deck and present the
rendered result ([chapter 10](10-saving-and-exporting.md#rendering-and-presenting-the-export)).

## Exports

**Export PDF… says *Waiting for Manim to finish the slides…***
The PDF is drawn from what Manim showed, and the last edit has not reached every slide
yet. It goes on by itself within seconds. If the status bar says *Preview stopped*, press
**Try again** there first.

**Export website… says the folder *has other files in it*.**
Suit writes a website only into a new folder, an empty one, or one it wrote before, so
that it never replaces files of yours. Move the other files away, or rename the old
folder.

**The website stopped with *Manim stopped: …*.**
The reason is Manim's own. A deck that previews fine renders fine as a rule; the
exceptions are a slide that takes very long to render or a disk that is full. Exporting
Python and rendering it with `manim-slides render` (above) shows Manim's whole message.

**The website is not rendered with my graphics card.**
The status bar says *Rendering the slides with the graphics card* when it is. Suit uses
NVIDIA cards on Windows and Linux, and AMD and Intel ones on Windows, with their usual
drivers installed. It tries the card with a few pictures when the export starts, and
where that fails it says why in the file `render.log`, in the newest `render-…` folder
of the cache (`~/.cache/suit`, or `%LOCALAPPDATA%\Suit\cache`): mostly a driver that
is missing or too old. In Docker there is no graphics card. The website is the same
either way, and the processor is not much slower
([chapter 10](10-saving-and-exporting.md#how-long-it-takes)). To make Suit leave the
card alone, untick *Encode the videos with the graphics card* when exporting.

**The website is too big for my host.**
Export it again with smaller videos. 854×480 makes the sample deck's videos about half
the size they are at full HD.

**A locked website says it opens only from a web address.**
Browsers do not let a page opened from the disk read the files next to it, and a locked
website has to read its slides to decrypt them. Press **Watch it** in Suit after the
export, or run `python3 -m http.server` in the website's folder and open
<http://localhost:8000>. Online, at an `https://` address, it opens as it is. At a plain
`http://` address other than `localhost`, browsers give a page no Web Crypto, and the
page says it needs a secure address.

**I forgot the password of a locked website.**
It cannot be found again, by Suit or anyone: export the website again with a new one, and
put it online again.

## After a crash

**Suit offers to restore a deck I don't want back.**
Choose **Discard**. Copies are only made of decks with unsaved changes, and only offered
back when the Suit that made them ended without closing.

**Suit crashed, and nothing was offered when it started again.**
The deck had no unsaved changes, or Suit was started on another account or with
`--screenshot`, which keeps no copies. The copies are in the `recovery` folder of
Suit's own folder ([chapter 12](12-how-it-works.md#where-things-are-kept)), as JSON files
that hold the deck under `"deck"`; Suit offers each one back for as long as it is there.

## Starting afresh

Suit keeps nothing but a cache of typeset texts. Deleting it is always safe:

```bash
rm -rf ~/.cache/suit                 # without Docker
rm -rf ~/Library/Caches/Suit         # on a Mac
docker compose down --volumes        # with Docker
```

## Reporting a problem

Open an issue at <https://github.com/M-Akram-H/Suit/issues> with:

- what you did, what you expected, and what happened instead;
- the message from the status bar or from Problems, word for word;
- the deck file, if you can share it;
- how you run Suit (Docker or directly), and on which system.

For a problem with starting it, add the output of `docker compose logs`, or of `./run.sh`.

Back to the [contents](README.md)
