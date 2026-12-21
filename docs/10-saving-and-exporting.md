# 10. Saving and exporting

## Deck files

A deck is one file whose name ends in `.suit.json`. It holds the slides, their steps, the
names of the objects, and the deck's size and frame rate. [Chapter 13](13-deck-file-format.md)
describes what is inside.

| Menu | What it does |
|---|---|
| **New deck** | An empty deck with one slide |
| **Open…** | Opens a deck. Suit's own file browser walks through folders; only decks are listed. |
| **Open recent** | The eight decks opened or saved last, newest first. One that is no longer where it was is left out. |
| **Open the sample deck** | The deck Suit starts with, as a fresh unsaved copy |
| **Save** (Ctrl+S) | Saves to the deck's file, asking for one the first time |
| **Save as…** | Saves under another name or in another folder |

A dot after the deck's name in its tab means there are unsaved changes. Closing the window,
or opening another deck, asks first what to do with them.

Undo and Redo are not saved: they belong to the session.

### After a crash, a power cut, or a computer turned off

Nothing is lost that was done more than a second before. Two things see to that:

- **Saving cannot break a deck.** The deck is written to a new file next to it, which is
  put on the disk and only then takes the place of the old one. If the computer stops
  while Suit is saving, the file is the deck as it was before, or as it is now, never
  half of each.
- **Unsaved changes are kept.** A moment after every change, Suit writes a copy of the
  deck into a folder of its own (below). The copy goes as soon as the deck is saved, or
  when Suit is closed and you choose to throw the changes away.

If Suit ends without closing properly, because it crashed or the computer was turned
off, the next time it starts it shows **Restore unsaved work**, with every deck that had
changes: its name, how many slides, when it was last changed, and where its file is.

| Choice | What happens |
|---|---|
| **Restore** | The deck opens as it was, with its changes still to be saved. Save it to keep them. |
| **Discard** | The copy is thrown away for good. |
| **Decide later** | The copies stay, and Suit asks again next time. |

Two Suits running at the same time keep their copies apart, and neither offers the
other's: only copies of a Suit that is no longer running are offered back.

### In Docker

The container sees one folder of your computer: `decks`, next to `docker-compose.yml`,
which is `/decks` inside. The file browser opens there. Save your decks there and keep
your pictures there, and they are ordinary files on your computer. Anything saved elsewhere
in the container is lost when it stops.

## Pictures

A deck names its pictures by where they are relative to the deck file, so a deck and its
pictures can be moved together. If you save a deck to another folder, the names are
rewritten so that they still point at the same files.

**Menu → Gather pictures** copies the pictures that are somewhere else into a folder next
to the deck. Do this before sending a deck to someone.

## Exporting

A deck can leave Suit in three forms. Each is written next to the deck, so the deck has
to have been saved once; and none is written while Problems lists errors.

| Menu, or the tools of Export | Gives | For |
|---|---|---|
| **Export PDF…** | `talk.pdf` | Printing, handing out, reading without Manim |
| **Export website…** | the folder `talk-website` | Watching the talk in any browser, on any device, and putting it online |
| **Export Python** | `talk.py` | Rendering with manim-slides yourself, and learning Manim from your own deck |

## Exporting a PDF

**Menu → Export PDF…** asks one thing:

| Choice | Pages |
|---|---|
| **A page for every slide, as it ends** | The picture each slide rests on: what the audience sees before you move on. This is what manim-slides makes a PDF of. |
| **A page for every step, as the slide builds up** | A page whenever a step changes the picture, so a reader can follow how a slide is built. A step that changes nothing that shows makes no page, and neither does an empty screen, such as a slide clearing away the one before. |

The pages are drawn from what Manim showed after each step, the same pictures as the
canvas. They are not screenshots: every letter and every curve is a shape in the PDF, so
it stays sharp at any zoom and the file stays small. Pictures in the deck go in as they
are. The PDF has a bookmark for every slide, named by its title. A page is 7.5 inches
high, as wide as the deck's shape asks (13.33 inches for 16:9, PowerPoint's widescreen
size). Skipped slides have no page.

The PDF is made at once, from the slides as they are on the canvas. While Manim is still
working out the slides after an edit, the window says *Waiting for Manim to finish the
slides…* and Export waits with it.

## Exporting a website

**Menu → Export website…** turns the deck into a website: every slide rendered by Manim
as a video, and a player that runs them in the browser the way **Present** runs them in
Suit. It works on a computer, a tablet or a phone, from a web host or straight from the
disk. It can be locked with a password, for slides only some are to see
([below](#locking-it-with-a-password)).


| Choice | Meaning |
|---|---|
| **Size of the videos** | The deck's own size, or 1280×720 or 854×480. Smaller videos render sooner, make a smaller folder and load faster on a phone; the deck's size looks sharpest on a big screen. |
| **Add a PDF of the slides to download** | The page gets a download button for the PDF, with a page for every slide or every step. On unless you untick it. |
| **Put my notes on it, shown with N** | The slides' notes go with them, and N or a button shows them. Off unless you tick it, because anyone who opens the website can read them (anyone with its password, if it is locked). |
| **Lock it with a password** | Only those you tell the password can watch the slides, read the notes or get the PDF. Type the password twice. Off unless you tick it ([below](#locking-it-with-a-password)). |
| **Encode the videos with the graphics card, if it can** | Lets an NVIDIA, AMD or Intel graphics card turn Manim's pictures into video, which it does several times faster than the processor ([below](#how-long-it-takes)). On unless you untick it; where there is no such card, or its encoder fails, the processor does it. |

**Export** starts Manim, and the status bar shows how far it has got: *Rendering the
slides*, then *Making the rewind videos*, then *Getting the videos ready for the web*.
While a graphics card encodes the videos, the bar says *Rendering the slides with the
graphics card*. The sample deck, 22 seconds of slides, takes about 25 seconds at full HD
on a laptop. You can go on editing meanwhile; the
website is of the deck as it was when you pressed Export. **Stop** in the bar stops
Manim and leaves the folder as it was. When the website is written, the bar says where
and how big it is, and **Watch it** opens it in your browser (a locked one from a web
server only your computer can reach, which lasts as long as Suit does).

Exporting the same deck again is quicker: Manim keeps the animations it rendered (in
Suit's cache folder, for a day) and uses them again where nothing about them changed.
The sample deck takes half as long the second time.

### How long it takes

A render has two halves: Manim draws every picture, and the pictures are encoded as
video. Suit makes both as short as they can be made without changing a picture:

- **A graphics card encodes the videos**, where there is one that can: NVIDIA's (NVENC),
  AMD's on Windows (AMF) or Intel's (Quick Sync). Suit tries each when the export starts,
  with a few pictures of the slides' size that it reads back and looks at, and uses the
  first that gets them right. If the card's encoder fails in the middle of a render,
  which a driver can do at any moment, Suit starts again on the processor and says so.
- **The processor encodes them otherwise**, on all its cores, while Manim is already
  drawing the next animation.
- **The rewind videos** are made by Suit, a second of video at a time, with the same
  encoder.

Drawing is Manim's own work: it runs on one core of the processor, and no graphics card
can take it over. Once the encoding is fast, the drawing is most of what is left, so a
card shortens a full-HD render only a little further; it counts for more the larger the
videos are.

| The sample deck at full HD (1320 pictures, and as many rewound) | Time |
|---|---|
| Suit 0.1 | 52 s |
| With the processor only | 25 s |
| With an NVIDIA GeForce GTX 1660 Ti | 23 s |

Measured on a laptop with a Ryzen 7 3750H, with the command line tool, which also asks
Manim for the PDF's pages; in the window that is already there. NVIDIA's encoder is the
one Suit was tried with. AMD's and Intel's are set up the same way and checked the same
way before they are used, but **have not been tried on such a card yet**; and on Linux
an AMD or Intel card is not used, because the video library Manim comes with has no
encoder for them there.

The videos are the same either way to the eye: the same size and frame rate, the quality
Manim's own setting gives or a little better, and files a tenth to a fifth larger.

### What is in the folder

| File | What it is |
|---|---|
| `index.html`, `player.js`, `player.css` | The page and the player: plain HTML, JavaScript and CSS, with nothing to install and no outside services. |
| `deck.js` | The slides: their titles, settings, notes if you chose them, and videos. |
| `videos/` | Every slide as Manim rendered it, forwards and backwards. |
| `slides.pdf` | The PDF, if you chose it. |
| `README.md` | How to watch it, and how to put it online. |
| `vercel.json` | Tells Vercel that a video never changes under the same name, so browsers keep it. |
| `icon.png` | The icon of the browser tab. Replace it with your own if you like. |

Exporting again rewrites the first five rows and leaves everything else in the folder
alone: your own `README.md`, `vercel.json` and `icon.png`, a `.git` repository, and the
`.vercel` folder Vercel keeps its link to the project in. So the website can be put
online once and updated with the same command after every export. Suit refuses to write
into a folder that has other files in it and that it did not write before.

### Locking it with a password

A website is a folder of files that its host gives to anyone who asks for them, so for
slides that are not for everyone Suit encrypts them. Tick **Lock it with a password** and
type the password twice. The videos, the PDF and the description of the deck (the slides'
titles, their notes, the deck's name) are written encrypted, with AES-256-GCM, under a key
made from the password with PBKDF2 (SHA-256, 600 000 rounds). The page asks for the
password, and the browser decrypts the slides itself, with its own Web Crypto: nothing is
sent anywhere, and no host has to support anything. Without the password, the files are
noise. The page is called *Protected presentation* until it is opened.

- **Choose a long password**, of several words. Anyone who has the files can try
  passwords without end; each try costs them most of a second, so a long one cannot be
  found that way, a short one can. Suit says so when a password is short.
- **Nobody can get the password back** if it is forgotten, Suit included. Export again
  with a new one; the old files are then replaced.
- **Telling someone the password lets them watch for good**: they can keep the slides, as
  anyone can who watches them. To shut out someone who knows it, export again with a new
  password and put the website online again.
- **What it does not hide**: how many files there are and how big they are, and the
  address of the website, which a host often makes from the name you give the project.
- A browser keeps the password's key until the tab is closed, so reloading the page does
  not ask again.
- Exporting again with the **same password** leaves the files of slides that did not
  change as they were, so a host (or a repository) gets only what changed. With a new
  password, every file is new.
- A website that was online **without a password** before was public then: its old
  files may still be in a repository's history or in someone's browser.

A browser reads a locked website only from a web address (`https://…`, or
`http://localhost`): opened from the disk, the page says so instead of asking for the
password. **Watch it** in Suit shows it from a web server of its own; without Suit, run
`python3 -m http.server` in the folder and open <http://localhost:8000>. Each video is
fetched whole and decrypted before it plays, so a locked slide starts once its video has
arrived; the player fetches the next ones while one plays.

Locked websites have been tried in Chromium, with `tools/check_website.js`: a wrong
password refused, the right one playing the slides, Rewind, the notes, the PDF, a reload,
and the page opened from the disk. Firefox and Safari have the same Web Crypto, but have
not been tried yet, nor phones.

### Watching it

Open `index.html` in a browser (a locked website from a web address, as above). The slide fills the window; the keys are those of
**Present**, and so of manim-slides:

| Key | What it does |
|---|---|
| → , Page Down, Enter, or a click | **Next.** Starts the next slide at once; on a held slide, lets it carry on. |
| ← , Page Up | **Previous.** The slide before, from its start. |
| V | **Rewind.** The slide before, backwards. Next then plays it forwards again. |
| R | **Replay.** This slide again, from its start. |
| Space | **Hold**, and carry on. |
| Home, End | The first slide, the last slide. |
| F | Full screen on or off. |
| N | The notes of this slide, if they were exported. |
| B or . | Blank the screen, and back: what the blank button of a presentation remote sends. |
| H | Hide or show the mouse pointer. |
| ? | The keys. |

Moving the mouse or touching the screen brings up a row of buttons for the same, the
number of the slide (click it for a list of all slides, to jump to one) and, if there is
one, the PDF. On a phone or tablet, tap the right of the slide for the next one and the
left third for the one before, or swipe. Looping slides loop, slides that move on by
themselves do, and where the browser allows it, the screen does not go to sleep while
the slides are shown.

The address follows the slide: `…/#5` is slide 5, so a link can point at one, and
reloading the page stays there. Three choices of manim-slides' presenter can be added to
the address: `?start-paused`, `?next-terminates-loop` and `?skip-all`, as in
`index.html?start-paused#1` (chapter 9 says what each does).

### Putting it online

The folder is a complete static website: there is nothing to build and no program to run
on the server, so any host that serves files will do. The folder's `README.md` has the
steps; in short:

- **Vercel**: with [Node.js](https://nodejs.org) installed, run `npx vercel --prod` in the
  folder. The first time it asks you to log in and to name the project; the other answers
  it suggests are right. It prints the address of the site. After the next export, the
  same command updates the same address. Or put the folder in a GitHub repository and
  import that at [vercel.com/new](https://vercel.com/new), with *Other* as the framework
  and no build command; every push then updates the site.
- **Netlify**: drag the folder onto [app.netlify.com/drop](https://app.netlify.com/drop).
- **GitHub Pages**: push the folder to a repository and choose *Settings → Pages → Deploy
  from a branch*.

Vercel's free plan takes up to 100 MB per upload from its command line. Manim's flat
pictures make small videos: the sample deck, 22 seconds of slides, comes to 1.5 MB at full
HD with its rewind videos, and 0.7 MB at 854×480. It takes a long deck, or one with a lot
of movement, to reach 100 MB. Suit says so when a website is bigger than that; export
with smaller videos to bring it down.

### In Docker

The website is written to `decks`, next to the deck, like everything else. **Watch it**
cannot open a browser from inside the container: open `index.html` from the `decks`
folder on your computer instead, or, for a locked website, run `python3 -m http.server`
in its folder there and open <http://localhost:8000>.

## Exporting Python

**Menu → Export Python** writes the deck as a Python file for
[manim-slides](https://manim-slides.eertmans.be/), next to the deck and with the same
name: `talk.suit.json` gives `talk.py`. A deck with errors in Problems is not exported
until they are fixed.

The file is ordinary Manim code with one call per step:

```python
class Deck(Slide):
    def construct(self):
        # ── Slide 1: Title ──
        self.next_slide(notes="Welcome everyone.")
        title_2 = Text("Manim, without the code", font_size=56.0)
        title_2.set_z_index(1)
        self.play(Write(title_2, run_time=1.5))
        self.wait(0.1)
```

It is yours to read, learn from, and render. It says at the top that edits are overwritten
by the next export: change the deck in Suit, not the file.

Two things in it are Suit's own rather than Manim's, and are written into any export that
uses them: the classes behind *Graph of a function* (`Plot`) and behind tangents
(`Tangent`, `Glide`). The file therefore needs nothing but Manim and manim-slides.

### Rendering and presenting the export

```bash
manim-slides render talk.py Deck      # renders every slide to video
manim-slides present Deck             # presents them, in manim-slides' own window
manim-slides convert Deck talk.html   # or: one HTML page that presents in any browser
```

`manim-slides present` needs a Qt library (`pip install "manim-slides[pyside6]"`); the
other two do not. The HTML page is the easiest thing to carry to another computer: it
comes with a folder of assets, `talk_assets`, which has to stay next to it.

With Docker, the same commands run in the container, on the files in `decks`:

```bash
docker compose run --rm suit manim-slides render talk.py Deck
docker compose run --rm suit manim-slides convert Deck talk.html
```

The results appear in `decks` on your computer. Open `talk.html` in a browser.
(`manim-slides present` opens a window of its own, which the container has no screen for;
use the HTML page, or Suit's own **Present**.)

Rendering a full-HD deck at 60 frames per second takes a while. For a quick look, export
a smaller picture with the command line tool below (`--height 270`).

## The command line

`suit-cli` does without a window what does not need one. The Fedora package installs it
as `suit-cli`, the Windows setup as `suit-cli.exe` in Suit's folder, and the AppImage runs
it as `./Suit-….AppImage cli …`. From the project folder it is run as
`cargo run -p suit-cli -- …`; in Docker as `docker compose run --rm suit suit-cli …`.

| Command | What it does |
|---|---|
| `suit-cli check talk.suit.json` | Lists the problems in a deck. Fails if there are errors, so it can guard a script. |
| `suit-cli timeline talk.suit.json` | Lists every slide and step with its length and its frames |
| `suit-cli export talk.suit.json -o talk.py` | Writes the Python file. `--height 270` renders smaller, for speed; `--class-name Talk` names the class. |
| `suit-cli pdf talk.suit.json` | Writes `talk.pdf` next to the deck, a page for every slide; `--every-step` for a page for every step, `-o` for another name. Needs Manim. |
| `suit-cli website talk.suit.json` | Writes the website to `talk-website` next to the deck, printing how far it has got. `--height 720` for smaller videos, `--notes` to put the notes on it, `--no-pdf` to leave the PDF out, `--every-step` for its pages, `--no-graphics-card` to encode with the processor, `-o` for another folder, `--password-file secret.txt` to lock it with the password on the first line of that file (`--password-file -` reads it from standard input, so it stays out of the shell's history). It says at the end what encoded the videos. Needs Manim. |
| `suit-cli sample -o sample.suit.json` | Writes the sample deck |
| `suit-cli doctor` | Says which Python and which LaTeX Suit uses, and has them draw a text and a formula: what to run when the canvas stays empty. |
| `suit-cli signature` | Prints the catalogue of objects, actions and animations as JSON |
| `suit-cli python script.py` | Runs a Python script, or anything Python is given (`-c CODE`, `-m MODULE`), in the Python Suit draws with, as Suit runs it: with the LaTeX that came with Suit found first. For scripts that use Manim the way Suit does, such as the preview of the suit-slides skill. Ends as Python ends. |
| `suit-cli probe talk.suit.json` | Writes the script Suit runs in Manim to see the scene after every step. For the curious and for debugging. |

`timeline` is a quick way to see where the time of a talk goes:

```
Slide 2 “Its slope”  9.10 s  546 frames
   1  New tangent (Tangent)
   2  Create tangent  1.00 s, frames 0–59
   …
   7  Glide tangent  4.00 s, frames 120–359
Total  13.20 s  792 frames at 60 fps
```

These times are exact. They are worked out from the steps without running Manim, and the
tests check them against the number of frames Manim really renders.

## Size, frame rate and background

A new deck is 1920×1080 at 60 frames per second on black. **Menu → Deck settings…**
changes that:

| Setting | Meaning |
|---|---|
| **Size of the picture** | 1920×1080, 1280×720 or 3840×2160 (16:9), 1920×1200 (16:10), 1440×1080 (4:3), 1080×1080 (square), 1080×1920 (upright), or any size typed in. A side is made even, because video has no odd sizes. |
| **Pictures a second** | 60, 50, 30, 25 or 24, or any number. Fewer render sooner; 60 moves most smoothly. |
| **Background** | Any colour. Manim's objects are white unless they are given a colour, so on a light background give them one. |
| **At the end of a slide, hold for** | The short hold after every slide, so that it rests on the picture after its last animation has finished; 0 for none. **Looping slides too** gives it to looping slides as well. |

The slide is always 8 units high, whatever its size in pixels: a deck made at full HD
looks the same at 4K, only sharper. Its width follows from its shape, and the window
says what it comes to: 14.22 units at 16:9, 10.67 at 4:3. What was placed near the left
and right edges of a wide deck is outside a narrower one.

**Apply** changes the deck, as one step that **Undo** takes back, and Manim runs all
the slides again. **Cancel**, or Esc, leaves the deck as it is.

Next: [11. Problems](11-problems.md)
