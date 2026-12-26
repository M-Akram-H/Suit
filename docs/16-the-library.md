# 16. The library

The library holds slides that are already made, to put on your own: **pieces**, one slide's
worth of objects with their animations, and **templates**, whole decks to start from. Suit
comes with pieces and templates for programming, functions and mappings, linear algebra
and calculus, and geometry and statistics. What you keep there yourself sits beside them.

![The library, showing the pieces for linear algebra and calculus](images/library.png)

## Opening it

- **Library** on the Build ribbon, or **Menu → Library…**
- **Menu → New from a template…** opens it on the templates.
- **Ctrl+K** finds every piece and template by name: type "binary tree" or "riemann" and
  press **Enter** to put it on the slide.

Along the left are the families; **All**, **For a slide** and **Whole decks** choose
between pieces and templates, and the search field finds anything by its name, its family
or what it is about. Each card shows the slide as it looks once it has played.

## Putting a piece on a slide

**Put on this slide** adds the piece's objects and steps after the selected step, so the
piece plays from there. **On a new slide** adds a slide after the selected one and puts the
piece on it, with the piece's title and notes.

Once it is there, it is yours like anything else on the slide: change the code, the
values, the colours, the timing; delete the steps you do not want. Nothing links it back
to the library.

Each object keeps the name it has in the piece unless the deck already has one by that
name: a second *Tracing a loop* makes `code 2` and `mark 2`, and its highlight lights up
the second listing, not the first. One click of **Undo** takes the whole piece away again.

## Starting from a template

**Start a deck** opens a new deck that starts as the template is, asking first about
unsaved changes, just as **+** beside the deck's tab does. **Add its slides** puts the template's slides after
the selected one, in the deck you have open.

## What there is

| Family | Pieces | Template |
|---|---|---|
| **Programming** | Tracing a loop · Swapping two values · Searching a binary tree · A stack: push and pop · Inserting into a linked list | Algorithm walkthrough |
| **Functions and mappings** | A function as a mapping · From a table to a graph · Shifting a graph · An inverse function | Studying a function |
| **Linear algebra and calculus** | A matrix acting on the plane · Eigenvectors keep their line · Adding vectors · Riemann sums get finer · The derivative as a slope | A linear map |
| **Geometry and statistics** | Pythagoras: squares on the sides · Unrolling a circle · Comparing two weeks · Within one standard deviation · A scatter plot and its line | |
| **Lectures** | | Lecture: a title, an outline, a definition, an example and a summary |

They are made of the objects of [chapter 5](05-objects.md), the code, arrays, trees,
mappings and Riemann sums among them, and the animations of
[chapter 6](06-steps-and-animations.md). Opening one is a good way to see how something
is done: its steps say it.

## Keeping your own

Under **Your own**:

- **Keep this slide…** keeps the selected slide as a piece.
- **Keep this deck…** keeps the whole deck as a template.

Give it a name and a family. A family can be one that is there already (**▾** lists
them) or a new one, which then has its own entry on the left; with none, it goes into
*My own*. The first slide's notes become what the card says about it, and Suit takes the
picture for the card from the slide as it last showed it.

A slide can be kept as a piece only if it stands on its own. One whose steps use an
object that a slide before it made (a circle that it only fades out, say) is refused, with
the name of that object: put the slide that makes it into a template instead, or make the
object on this slide too.

### Where it is kept

Your own are deck files, kept in a folder: `library` in `~/.local/share/suit` (or
`$XDG_DATA_HOME/suit`; on Windows `%LOCALAPPDATA%\Suit\library`; on a Mac
`~/Library/Application Support/Suit/library`). **Open the folder**
shows it. Each family is a folder in it, and each piece or template a `.suit.json` file
with a `.png` beside it for its card.

So you can also put decks there by hand, or copy a colleague's: whatever is in the
folder is in the library the next time it is opened. A deck with one slide is a piece, one
with more a template. A file that cannot be read as a deck is not lost or changed: the
library names it, under *Your own*, and leaves it be.

To take something out of the library, delete its file. To change it, open the file with
**Menu → Open…**, change it and save, or keep it again under the same name with
**Replace what has that name already** ticked.

Next: [12. How it works](12-how-it-works.md)
