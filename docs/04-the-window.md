# 4. The window

![The editor with the sample deck open](images/editor.png)

The window has the deck's tab along the very top; under it a row with the **Menu**,
three **modes** (Build, Slideshow, Export), the search and **Present**; under that the
tools of the mode. Then the slides on the left, the canvas in the middle, the steps and
their properties on the right, and a status bar along the bottom. The borders between
the panels can be dragged.

It comes in a light theme and a dark one: the button at the top right goes round
**light**, **dark**, and **as the system is**, and Suit remembers the choice.

## Along the top

| Item | What it does |
|---|---|
| **Suit** and the deck's tab | The open deck's file name. A dot after it means there are unsaved changes. The window is named after the deck too. |
| **+** | Starts a new, empty deck (asking first about unsaved changes). |
| ☀ / ☾ at the right | The theme: light, dark, or as the system is. |
| **Menu** | New deck, New from a template…, Open…, Open recent, Open the sample deck, Save, Save as…, Library… ([chapter 16](16-the-library.md)), Deck settings…, Gather pictures, Export PDF…, Export website…, Export Python ([chapter 10](10-saving-and-exporting.md)). |
| **Build**, **Slideshow**, **Export** | What the row of tools under them is for: putting things on slides; how a presentation runs; exporting. |
| **Find tools and commands** (Ctrl+K) | The command search, [below](#the-command-search). |
| ↶ ↷ | Undo and Redo. Every change to the deck can be undone; hover to see what would be. |
| 💾 | Save (Ctrl+S). |
| **Present** | Shows the deck full screen from the selected slide (F5, [chapter 9](09-slides-and-presenting.md)). |

### The tools of each mode

| Mode | Tools |
|---|---|
| **Build** | Everything that can be put on a slide: Text, Formula, Circle, Square, Rectangle, Triangle, Star, Dot, Line, Arrow, Axes, Number line, Picture, **More** for the rest ([chapter 5](05-objects.md)), and **Library**: pieces and templates to start from ([chapter 16](16-the-library.md)). |
| **Slideshow** | **From the start**, and how a presentation runs, whether your notes get a window, and whether slides are made ready to play while you edit ([chapter 9](09-slides-and-presenting.md#how-a-presentation-runs)). |
| **Export** | Export PDF…, Export website…, Export Python, Gather the pictures ([chapter 10](10-saving-and-exporting.md)). |

### The command search

**Ctrl+K**, or a click on **Find tools and commands**, opens a search over everything
Suit can do: every object to add ("matrix", "angle"), the steps (Copy step, Clear the
slide), slides, files, exports, the deck's settings, the theme, and every piece and
template of the [library](16-the-library.md) ("binary tree"). Type a few letters; the
best match is first. **↑** and **↓** choose, **Enter** does it, **Esc** closes. Words a
command is known by also find it: "fps" finds Deck settings…, "web" finds Export
website….

On a Mac the menus at the top of the screen, **File**, **Edit**, **View**, **Slideshow**,
**Window** and **Help**, hold the same things, with the Mac's keys. Clicking Suit's icon in
the Dock with the right button lists the decks opened lately.

## Along the bottom

| Item | What it does |
|---|---|
| *Asking Manim…* | Manim is working out what the deck looks like. After four seconds a **Stop** button appears, in case it never finishes. |
| *Updating the slides after this one…* | The slide you are on is up to date; Manim is redoing the slides after it, which the change may have moved. **Stop** appears here too. |
| *Preview stopped: …* | Manim could not run the deck. The reason is given (all of it when the pointer rests on it); **Try again** asks once more. |
| *Website: …* | A website of the deck is being made, and how far it has got. **Stop** stops it. When it is done, the bar says where it went and **Watch it** opens it in your browser (a website locked with a password from a web server only your computer can reach). |
| on the left | Number of slides, the length of the deck, and its size and frame rate. |
| on the right: ✓ **Ready to export** / ⚠ **2 problems** | Whether the deck has problems. A click shows or hides the list of them, which also opens by itself when there are some ([chapter 11](11-problems.md)). |

## Slides

The list on the left shows every slide with a small picture of how it ends, its number,
its title and how long it takes. A looping slide is marked with a loop sign, and a slide
with a problem with a warning sign.

- Click a slide to select it.
- **Add slide** puts a new one after the selected slide.
- **↑** and **↓** move the selected slide.

With a slide selected and no step selected, Properties shows the slide's own settings
([chapter 9](09-slides-and-presenting.md#a-slides-settings)).

## The canvas

The tools of **Build** put a new object on the slide, after the selected step. The canvas
shows the scene as it is after the selected step.

| On the canvas | What happens |
|---|---|
| Click an object | It is picked: outlined, with its name. Properties shows its settings. |
| Shift-click another | Both are picked. **Group these…** puts them together. |
| Drag an object | It moves. What that means is asked where it is not obvious ([chapter 6](06-steps-and-animations.md#dragging-on-the-canvas)). |
| Double-click a text | The keyboard goes to its words. **Enter** starts a new line. |
| Click empty canvas | Nothing is picked. |

Under the canvas are **‹** and **›**, which go to the slide before and after, and
**Play**, which plays the selected slide the way Manim animates it. While it plays there is
a bar to drag through the slide, and **Back to editing**.

## Steps

The top right lists the steps of the selected slide. *Start of the slide* stands for the
moment before the first step. Each step has an icon that says what kind it is, and the
time it takes if it takes any.

| Icon | Kind of step |
|---|---|
| ⊕ | A new object |
| # | A named value |
| ▷ in a circle | An animation, or several at once |
| a pencil | A change made instantly |
| an eye / a struck-out eye | An object shown or hidden without an animation |
| ⏸ in a circle | A pause |
| a loop / ■ in a circle | An object starts, or stops, doing something on every frame |
| </> | Python code |

The buttons above the list act on the object that is picked, or on the selected step:

| Button | What it does |
|---|---|
| **Animate** | Adds an animation of the picked object: it fades in if it is not on the slide, and is pointed out if it is. |
| **▾** | Every animation that suits the object as it is now, sorted by what it is for. |
| **Change** | Changes the object instantly, between two frames. |
| **Show**, **Hide** | Puts the object on the slide, or takes it off, without an animation. |
| **Pause** | Holds still for a moment. |
| **More** | Keep doing…, Stop keeping on, Duplicate, Python code, Group…, Clear the slide, Apply a matrix to the slide, Copy step, Paste step |
| **↑**, **↓** | Move the selected step. |
| **Delete** | Deletes the selected step. |

A button is greyed out when there is nothing it could apply to.

## Properties

The bottom right shows what is selected, and is where it is changed:

- **A step**: its settings. For a new object these are the object's settings
  ([chapter 5](05-objects.md#settings)); for an animation, which animation, of what, for
  how long ([chapter 6](06-steps-and-animations.md#the-settings-of-an-animation)).
- **A picked object**: the settings it was made with, the slide and step that made it,
  and **Go to that step**.
- **A slide**: its title, what happens at its end, and your notes.

**As text** at the bottom shows the step written out, which is a compact way to read
what a step does exactly.

## Problems

When the deck has problems, their list opens above the status bar; the badge in the
status bar shows or hides it at any time. Click a problem to go to its step.
[Chapter 11](11-problems.md) explains each kind.

## The keyboard

| Key | In the editor |
|---|---|
| Ctrl+Z | Undo |
| Ctrl+Shift+Z or Ctrl+Y | Redo |
| Ctrl+S | Save |
| Ctrl+K | Find tools and commands |
| ↑ / ↓ | Select the step above or below |
| Page Up / Page Down | Select the previous or next slide |
| Delete or Backspace | Delete the selected step |
| Ctrl+C, Ctrl+X | Copy the selected step; cut it |
| Ctrl+V | Paste the step after the selected one |
| Space | Play the slide, pause, carry on |
| Esc | Stop playing |
| F5 | Present |

Plain keys go to a text field while one is being typed in. On a Mac (Suit.app, or Suit
run directly), Ctrl is ⌘. In Docker the keys go through the web browser, which keeps some for
itself: use the **Present** button if F5 reloads the page.

The keys while presenting are in [chapter 9](09-slides-and-presenting.md#keys).

Next: [5. Objects](05-objects.md)
