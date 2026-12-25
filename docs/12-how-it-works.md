# 12. How it works

Suit is a Rust program that talks to a Python process running Manim. This chapter follows
a deck through the program: what each part does, and what passes between the parts.

## The idea: a small language with a definition

A deck is not a pile of widgets. It is a program in a small language called
**Manim Core**: slides are lists of commands, commands make objects and play animations.
The language has a written definition, [the specification](spec/manim-core.md), which
says what every construct means, which decks are well formed, and what Python each one
becomes.

Everything else follows from that:

- the **checker** implements the definition's typing rules;
- the **code generator** implements its translation to Python;
- the **editor** is a way of writing Manim Core by clicking;
- **Manim itself** is the reference for what the vocabulary draws.

## The parts

```mermaid
flowchart TD
    ui["ui · the window (egui)"]
    engine["engine · the session: deck, undo, selection, preview"]
    check["check · the type checker"]
    codegen["codegen · deck → Python"]
    render["render · runs Python, reads the answers"]
    export["export · PDF and website"]
    sig["sig · the catalogue"]
    core["core · the deck's data types"]
    manim(["Python · Manim"])

    ui --> engine
    engine --> check
    engine --> codegen
    engine --> render
    engine --> export
    export --> render
    export --> codegen
    check --> sig
    codegen --> sig
    check --> core
    codegen --> core
    sig --> core
    render -- "probe scripts" --> manim
    manim -- "outlines as JSON" --> render
```

They are eight crates in `crates/`, and two programs in `apps/` (`suit`, the window, and
`suit-cli`, the command line).

| Crate | What it is | Spec |
|---|---|---|
| `core` | The data types of a deck: `Deck`, `Slide`, `Command`, `Object`, `Anim`, `Expr`. No behaviour, only the tree and its JSON form. | §3, §4 |
| `sig` | The **catalogue** (the *signature* Σ): which kinds of object exist and how they are related, which settings each takes, which methods, animations, easings, functions and constants there are. Data, not code. | §2 |
| `check` | The **checker**. Walks the deck once and works out, for every step, what exists and whether it is on the slide; reports errors and warnings; computes the exact length of every step and slide. | §5 |
| `codegen` | The **translation** to Python: the export, and the *probe* scripts the editor runs. Also the formula language people type. | §7, §3.1 |
| `render` | Manim as a **sidecar** process: starts Python, sends scripts, reads results, stops it when asked. | §2 |
| `export` | The deck as a **PDF**, drawn from what Manim showed, and as a **website**: a manim-slides render driven from Suit, and the player for the browser. | §7.1 |
| `engine` | The **session**: the open deck, every edit as an undoable change, the selection, and the preview kept in step with the deck. No user interface. | |
| `ui` | The **window**, drawn with egui. It changes nothing itself: every edit is a call into the session. | |

## What happens when you edit

Say you drag a circle.

1. **`ui`** turns the drag into a call on the session: *move this object to here*.
2. **`engine`** applies it as a change to the deck, records the old deck for Undo, and
   runs the checker.
3. **`check`** reads the whole deck again. It runs nothing, so this is quick enough to be
   done on every change. Its result holds the problems, the length of everything, and
   the objects that exist at each step.
4. **`engine`** asks for a new preview, in a background thread.
5. **`codegen`** writes a Python script for the slides that changed.
6. **`render`** sends it to the Python process, which runs it in Manim and writes back
   what is on the scene after each step.
7. **`ui`** draws that on the canvas.

Steps 1 to 3 happen within one frame, so the step list, the properties and the problems
are always current. Steps 4 to 7 take up to about a second for the slide you are on,
during which the canvas shows what it had; the slides after it follow in the background.

## Asking Manim: the probe

Suit never computes what Manim would draw. It asks.

A **probe** is the deck translated to Python as for an export, with two differences:
animations are not played but jumped to their end, and after every step a hook reports
the scene. For each object on the scene the report holds its outline as Bézier curves,
its colours, and which object of the deck it belongs to; for a picture, the image and its
corners. That is a few kilobytes of JSON per step.

The canvas draws these outlines itself (with tiny-skia). This is why the canvas can be
clicked and dragged: Suit knows which outline is which object.

A picture is painted by all the cores of the processor, up to eight: it is cut from
edge to edge into strips that take about as long as each other, so that two lines of
text are shared out among the cores and the empty rows around them cost nothing. Every
curve is first turned into straight pieces a twentieth of a pixel from it at most.
tiny-skia paints straight edges exactly, and curves only to a quarter of a pixel, and
differently where a curve leaves the surface: the strips would not fit together.

### Keeping it fast

Starting Python and importing Manim takes a while, and running a whole deck takes longer
the longer the deck is. These keep an edit short:

- **One Python process stays alive.** It imports Manim once and then runs script after
  script.
- **Slides are run one at a time, and their starting points are kept.** Before each
  slide the Python side saves the whole state of the scene, under a key computed from
  everything that led up to it. After an edit, Suit works out the first slide whose key
  changed, and Manim starts from the saved state before that slide. The slide on the
  canvas is run first; the ones after it, which the change may have moved, follow, and
  are given up as soon as the deck changes again. A state is saved only once the scene
  moves on from it: while you type into a slide, every key starts again from the state
  before that slide, and the one after it would be out of date at once.
- **Animations whose end is plain are not run at all.** To skip an animation Manim still
  copies its objects several times over, and a text is made of many shapes. One that only
  brings an object in, takes it away, or points at it there and back, with an easing
  that ends where it should, leaves a scene Suit can set up itself. Everything else is
  run by Manim. A test runs decks both ways and compares every step; setting
  `SUIT_PROBE_EXACT=1` makes the probe run every animation.
- **Text is kept.** Formulas are typeset once and cached by Manim on disk, under Suit's
  cache folder. A `Text`, which Pango draws and Manim reads back curve by curve, takes a
  fifth of a second to make, and every edit makes the words of its slide again: the
  probe keeps each one it made, by what it was made from, and copies it the next time,
  which takes a hundredth.
- **Python's garbage collector waits.** It looks through every object there is each time
  enough new ones have been made, and restoring a slide's state makes hundreds of
  thousands. It runs between probes instead, while nothing is asked of Python.

A script that takes too long can be stopped: the Python side checks between steps
whether it is still wanted, and if it does not answer, the process is replaced.

### Playing: recordings

To play a slide, Suit needs every frame, not every step. A second kind of probe runs one
slide with its animations really playing, and reports the outlines of every frame. That
is a **recording**. It is drawn the same way as a step.

Recordings are made in the background when the deck has been left alone for a moment,
one slide after another, and are kept under the same keys as the saved states. Play and
Present use them. A slide that is not recorded yet is waited for.

### What Manim adds to the problems

While it runs a deck, the Python side notices things only Manim can know, and reports
them as *remarks*: an object with points that are not numbers, a graph asked to draw
where its rule has no value, a tangent with nothing to touch. The engine puts them into
words and lists them with the checker's findings.

### Exports: a PDF and a website

A **PDF** needs no new run of Manim: its pages are the states the probe already reported,
the ones the canvas draws. `crates/export/src/pdf.rs` writes their outlines as PDF paths,
filled and then stroked as Manim's Cairo camera does, with Cairo's caps and joins, so the
page and the canvas show the same picture.

A **website** is a real render. Suit exports the deck's Python into a folder of its own
in the cache and runs `render.py` there with the same Python as the preview. That script
loads the deck's `Deck` class and has manim-slides render it as `manim-slides render`
would, with two additions: it reports how far the scene has got after every animation,
and it stops between two animations when Suit asks, so Manim never leaves half a video in
its cache.

The script also takes the encoding of the videos into its own hands, because half of a
Manim render is spent there. Manim hands every picture to its encoder as a copy made
byte by byte, which at full HD takes longer than encoding it: the script hands over the
picture itself. Manim encodes one animation after the other: the script lets it draw the
next while the last are being encoded. And where a graphics card can encode (NVIDIA,
AMD on Windows, Intel), the card does it. Opening a card's encoder takes half a second,
and Manim makes a video file of every animation, so one encoder is kept for the whole
render: each animation's file begins with a picture that stands alone and with the
stream's settings, and can be played and joined like any other. The card is given
Manim's pictures as they are and turns their colours into video's itself. What a card
cannot do is tried when the export starts, with a few pictures that are read back; and
should its encoder fail later, the script ends with a status of its own and Suit runs
it again for the processor. Videos encoded in different ways cannot be joined into one
slide, so the script notes in its folder how the videos there were encoded, and makes
them all again when that changes. Every video says how its colours are to be read
(BT.601, narrow range), which Manim leaves unsaid; a browser that is not told takes a
full-HD video for BT.709 and shows every colour a little off.

The rewind videos are made by the script too, in place of manim-slides, which decodes
four seconds at a time in as many processes as the processor has cores. The script
decodes a second at a time, from one picture that stands alone to the next, last second
first, and encodes its pictures in the opposite order with the same encoder, on threads.

When the render is done it copies each slide's video and rewind video with
their index moved to the front (`faststart`), so a browser can start playing before the
whole file has arrived, and names each after what is in it, so that a host may let
browsers keep it for good. Suit then writes the page, the player and `deck.js` around
them, and only when all of it is ready does it replace the old website in the folder.

A website **locked with a password** (`crates/export/src/lock.rs`) has those files
encrypted before they are put in place. PBKDF2-HMAC-SHA256 makes 64 bytes from the
password and a random salt: the first 32 are an AES-256-GCM key, the rest an HMAC key.
Every file is encrypted with AES-GCM under a nonce that is the HMAC of what is in it, cut
to 12 bytes, as in AES-GCM-SIV: the same file comes out the same way, and two different
files never share a nonce. The file holds the nonce and then what AES-GCM made of it, and
is named after a digest of that, with `.locked` at the end. `deck.js` holds the salt, the
number of rounds and the deck's description, encrypted the same way. When the folder was
locked before with the same password, its salt is used again, so the files of slides that
did not change stay as they were. The player asks for the password, makes the same key
with the browser's Web Crypto, decrypts the deck, and fetches and decrypts every video
before it shows it, as a blob. A browser reads files only from a web address, so
**Watch it** serves a locked website from a web server of Suit's own
(`crates/export/src/serve.rs`), at `127.0.0.1` alone, for that folder alone.

The player, `crates/export/assets/site/player.js`, follows the table of presenting in
§6.6 of the specification, like Suit's own presenter: the same states (playing, held,
resting at the end), the same answers to Next, Previous, Rewind and Replay, loops beating
moving on by itself.

## Suit's own objects

Two things in the catalogue are not Manim's: `Plot`, the graph that looks before it
draws, and `Tangent` with its animation `Glide`. They are written in Python
(`crates/codegen/src/plot.py`, `tangent.py`), a few hundred lines together. The probe
scripts always carry them, and an export carries them when the deck uses them, so an
exported file needs nothing but Manim.

## Being sure

Much of Suit is there to make sure the three views of a deck agree: what the checker
predicts, what the canvas shows, and what manim-slides renders.

- **The catalogue is checked against Manim.** `tools/check_catalog.py` loads the
  installed Manim and verifies every kind, setting, default length and constant in the
  catalogue: about 700 facts. A typing mistake in the catalogue fails this check, not a
  render months later.
- **The timing is checked against renders.** The checker says how many frames each slide
  has. The tests render decks with manim-slides and count the frames in the videos.
- **The preview is checked against itself.** A deck edited many times, with undo, must
  give the same pictures as the same deck run from scratch.
- **The window is tested as a person uses it**: by simulated clicks, keys and drags
  (`crates/ui/tests/interaction.rs`), and by a script that drives the real window on a
  hidden display (`tools/smoke.sh`).

[Chapter 14](14-developing.md) says how to run all of these.

## Where things are kept

| What | Where |
|---|---|
| The deck | The `.suit.json` file you save |
| Undo history, selection, recordings | In memory, for the session |
| Manim's typeset texts and formulas, the scripts in flight | `~/.cache/suit` (or `$XDG_CACHE_HOME/suit`; on a Mac `~/Library/Caches/Suit`). Safe to delete. |
| What Manim rendered for a website, so that exporting it again is quicker | `render-…` folders in the same place, one per website folder, removed after a day unused |
| The Python and Manim an installed Suit runs, and on Windows and Macs its LaTeX | In Suit's own folder: `python` and `TinyTeX` next to `suit.exe` on Windows, in `Suit.app/Contents/Resources` on a Mac, `/usr/lib64/suit/python` on Fedora. Removed with Suit. |
| The decks opened lately | `recent.json` in `~/.local/share/suit` (or `$XDG_DATA_HOME/suit`; on Windows `%LOCALAPPDATA%\Suit`; on a Mac `~/Library/Application Support/Suit`): a list of file names. Safe to delete. |
| Copies of decks with unsaved changes | `recovery` in the same folder: one copy and one lock file per running Suit. The copy goes when the deck is saved or Suit closes properly; a copy whose lock no running Suit holds is offered back ([chapter 10](10-saving-and-exporting.md#after-a-crash-a-power-cut-or-a-computer-turned-off)). |
| Your own pieces and templates | `library` in the same folder: a folder for each family, and in it the deck files with a picture beside each ([chapter 16](16-the-library.md#where-it-is-kept)). Yours: Suit never deletes anything there. |
| Settings | `settings.json` in the same folder: the theme chosen with ☀ / ☾. Safe to delete. |

What is done to keep the memory these take down is in [Memory and speed](18-memory.md).

Next: [13. The deck file](13-deck-file-format.md)
