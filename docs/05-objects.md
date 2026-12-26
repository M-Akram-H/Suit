# 5. Objects

An object is anything that can be seen on a slide. This chapter lists what there is, and
explains the settings all objects share.

## Adding an object

Click its name in the **Add** bar. Two steps are added after the selected step: one that
makes the object, and one that brings it onto the slide (*Write* for texts and numbers,
*Create* for shapes, *FadeIn* for pictures). Delete the second step if you want to bring
the object in some other way.

A new text, formula or graph takes the keyboard straight away, so its words or its rule
can be typed at once.

The words of a **Text**, a **Styled text**, a **LaTeX text** and a **Formula** are typed
in a field of several lines, as in any editor: **Enter** starts a new line, and the words
on the slide break there too. A text's **line spacing** setting says how far apart the
lines are.

LaTeX itself takes a line break for a space, so in a LaTeX text and a formula Suit writes
each one as LaTeX's own, `\\`. It leaves alone a line that already ends with `\\`, one
that ends by opening an environment (`\begin{cases}`), and one followed by `\end{…}`, so
a matrix or a `cases` written over several lines keeps its rows. The lines of a formula
are lined up as LaTeX's `align*` lines them up: on the right, unless a `&` in each line
says where.

## What there is

### Among the tools of Build

| Button | What it makes | Starts as |
|---|---|---|
| **Text** | Plain text, typeset with the fonts of the system | the word *Text* |
| **Formula** | A LaTeX formula (Manim's `MathTex`) | x² |
| **Circle**, **Square**, **Rectangle**, **Triangle**, **Star**, **Dot** | The shape | Manim's usual size |
| **Line**, **Arrow** | From a start to an end, each a point or another object | one unit either side of the middle |
| **Axes** | A pair of axes with ticks | Manim's usual ranges |
| **Number line** | One axis | |
| **Picture** | An image from a file ([below](#pictures)) | |

### Under More

| Entry | What it makes |
|---|---|
| **Ellipse**, **Rounded rectangle**, **Regular polygon**, **Polygon**, **Arc** | More shapes. A polygon is given its corners one by one. |
| **Dashed line**, **Double arrow** | More lines |
| **Brace under…** | A curly brace along another object |
| **Frame around…** | A rectangle drawn around another object |
| **Number**, **Whole number** | A number shown as digits, which a step can change |
| **LaTeX text** | Text typeset by LaTeX (Manim's `Tex`) |
| **Styled text** | Text with bold, slanted and coloured parts (Pango markup) |
| **Grid** | A coordinate grid (Manim's `NumberPlane`) |
| **Graph of a function**, **Tangent to a graph** | [Chapter 7](07-graphs-and-tangents.md) |
| **Curve** | A curve traced by a point that depends on `t` |
| **Number that can change** | A number that is not seen, for other things to follow ([chapter 6](06-steps-and-animations.md#keep-doing)) |
| **Named value** | A number with a name, for formulas to use ([chapter 8](08-formulas.md)) |
| **Vector** | An arrow from the middle of the slide to a point, as vectors are drawn in linear algebra |
| **Angle between lines…**, **Right angle between lines…** | The arc that marks the angle where two lines meet, and the square corner that marks a right angle |
| **Area under a graph…** | The region between a graph of a function and the level where its rule is 0, over a stretch of x. It has the graph's colour, half see-through. |
| **Labels for axes…** | *x* and *y* at the ends of a pair of axes, typeset by LaTeX, as any letters you like |
| **Matrix** | A matrix in square brackets, its entries typeset by LaTeX |
| **Table** | A table of plain text, with lines between the entries |
| **Bar chart** | Bars over a pair of axes, one for every value, each with a name under it |
| **Riemann sum under a graph…** | The rectangles of a Riemann sum under a graph of a function ([below](#riemann-sums-and-mappings)) |
| **Mapping between two sets** | A function drawn as two sets in ovals, with an arrow from each element to its image ([below](#riemann-sums-and-mappings)) |
| **Code** | Code, coloured as an editor colours it, on a card, with the lines numbered ([below](#code-arrays-and-trees)) |
| **Highlight on a line of code…** | A bar that lights up one line of code, and can glide to another |
| **Array of values** | Values in a row of boxes, as an array is drawn |
| **Tree** | A tree drawn from its edges, each node a circle with its name |
| **Bulleted list** | A list typeset by LaTeX, with a dot before every item |
| **Title** | A title at the top of the slide, with a line under it |

*Brace under…*, *Frame around…*, *Tangent to a graph*, *Area under a graph…* and *Labels
for axes…*, *Riemann sum under a graph…* and *Highlight on a line of code…* are made around
another object: the one that is picked if it suits, otherwise the newest one that does. An angle is made between two lines (an arrow is a line too): the
one that is picked and the newest other, or the two newest. If there is none, Suit says so.

### Matrices and tables

A matrix and a table are given their **rows**, one line of text each. The entries of a row
are separated by `&`, as in LaTeX, or by `|` or `,`; without any of those, by spaces. So
the rows `1 & 2` and `3 & 4` make the matrix with 1 and 2 on top. A row that is shorter
than the others is filled up with empty entries. **Add setting → rows** adds a row.

In a matrix every entry is typeset by LaTeX: `\frac{1}{2}`, `\lambda`, `a_{11}`. In a table
they are plain text. Colours given to either go to every entry.

### Code, arrays and trees

For lessons on programming. All three are made of parts that steps can move and colour one
by one: in a step a part is written with its number after the object's name, counted from
0, as `array[1]` for the second box, or chosen from the menu of the object's parts
([chapter 6](06-steps-and-animations.md#saying-which-object)). The pieces in the
[library](16-the-library.md) show how they are used.

- **Code** is given its **code** in a field of several lines, and the **language** it is
  written in (python, c, cpp, java, javascript, rust, haskell, and every other language
  [Pygments](https://pygments.org/languages/) knows), which decides the colours. **line
  numbers** can be turned off and **style** chooses another set of colours (monokai unless
  given another). Each line is a part: `code[0]` is the first, with its number.
- **Highlight on a line of code…** lies across one **line** of a listing, counted from 1
  as the numbers at the side count, and lets the line show through. To move it, animate a
  change (*Move, turn, resize, recolour…* under **Change it**) and choose **do → to
  line**: it glides to the other line, as a debugger steps through code.
- **Array of values** is given its **values** as one line, separated by `,` or `|` (or
  else spaces). Each box with its value is a part, counted from 0 as an array is.
  **vertical** stacks them, the first at the top: a stack.
- **Tree** is given its **edges** as one line: a parent and a child with `-` between them,
  the edges separated by `,`, as in `8-3, 8-10, 3-1, 3-6`. The first parent is the root, at
  the top. Each node is a part, in the order its name first appears (`tree[0]` is the
  root), and is a circle with the name inside: `tree[4][0]` is the circle of the fifth.
  **radius**, **level** and **spread** set the size of the circles, how far apart the levels
  are, and how far apart the leaves.

### Riemann sums and mappings

- **Riemann sum under a graph…** draws rectangles under a graph of a function over its
  **x range**: from, to, and how wide each rectangle is. Each is as high as the graph at
  its left side, or at its middle (**at** ½) or right (**at** 1). They have the graph's
  colour, a little see-through, and follow the graph if it is moved. To show the sum
  getting finer, transform one Riemann sum into another with narrower rectangles.
- **Mapping between two sets** is given its **domain** and **codomain**, each as one line
  of elements separated by `,`, and **pairs** that say where each element goes: `1-a,
  2-b`. The parts are the first set (`mapping[0]`), the second (`mapping[1]`) and the
  arrows (`mapping[2]`), and in a set its elements come after the oval: `mapping[0][1]` is
  the first element. **gap** is how far apart the two sets are.

### Angles

The arc of an angle is drawn where the two lines meet, between the first line and the
second, counter-clockwise; **other angle** takes the one on the other side. Two lines
that stop short of each other are taken as going on, and the mark is where they would
meet. Two lines that are parallel never meet, and nothing is drawn: a new line and a new
arrow lie on top of each other, so turn or drag one of them first.

## Settings

Select the step that makes an object, or pick the object on the canvas. Properties shows
its **name** and the settings it was made with.

- **Add setting** lists the settings that can still be given. One that is not given has
  Manim's usual value.
- **×** next to a setting removes it again.
- **fx** turns a setting into a formula ([chapter 8](08-formulas.md)).
- **Then also…** does something to the object as soon as it is made: move it to a point,
  put it next to another object, scale it, turn it. This is how an object is *placed*.

The name is what the steps and formulas call the object. Change it freely; everything
that mentions the object follows.

### Where things are

The frame is 8 units high and, at 16:9, about 14.2 units wide. The middle is (0, 0); x
grows to the right and y upwards. A point is written `(x, y)`.

A setting that is a direction or a position can be given in three ways, chosen from a
small menu next to it:

| Form | Example | Meaning |
|---|---|---|
| direction | `RIGHT` | One unit that way. Also `UP`, `DOWN`, `LEFT`, and the diagonals `UL`, `UR`, `DL`, `DR`. |
| distance | `2.5 × LEFT` | That many units that way |
| point | `(3, -1)` | Exactly there |

### Colours

Every object can be given a **color** (Axes and a Grid in a way of their own, below),
except a picture, which keeps its own colours, and a number that can change, which is never
drawn. Shapes have more:

| Setting | What it colours |
|---|---|
| **color** | The whole object. For a shape that is its outline, and its inside once that is filled. This is the one you usually want. |
| **fill color**, **fill opacity** | The inside. Manim leaves the inside of a shape fully transparent unless a fill opacity is given, so Suit adds the opacity when you add the colour. |
| **stroke color**, **stroke opacity**, **stroke width** | The outline. Texts, formulas, numbers, dots and braces have none until they are given a stroke width, so Suit adds a width of 2 when you add a stroke colour or opacity to them. |

Lines, arrows, graphs and tangents have no inside, so a fill is not offered for them.
**Then also… → set fill** likewise starts with an opacity, and on a text, a formula, a
number, a dot or a brace **Then also… → set stroke** starts with a width.

If a deck has a fill colour that does not show, or a stroke colour or opacity on something
without an outline, Suit warns, and Properties offers the correction: **Use color
instead**, **Add fill opacity** or **Add stroke width**.

A colour is picked from Manim's named colours (`BLUE`, `YELLOW`, `GRAY`, and their shades
such as `BLUE_A` to `BLUE_E`), or written as a formula like `#58c4dd`.

**Axes** and a **Grid** are offered none of these settings. Manim builds their lines
separately, and a colour or an outline given to the whole reaches none of them. Colour
them with **Then also… → set color**, and change the width or the opacity of their lines
with **Then also… → set stroke**: those go to every line.

If a deck gives them such a setting all the same, Suit warns that it shows nothing, and
Properties offers **Use set color instead** (or **set stroke**, or both), which moves the
setting to where it shows. A fill has nowhere to go, since there is no inside: take it
away with **×**.

## Pictures

**Picture** among the tools of Build opens a file browser. Choose a PNG, JPEG, GIF, BMP or WebP file.

A deck remembers a picture by where it is *relative to the deck file*. Keep the pictures
in the deck's folder, or below it, and the deck can be moved or sent to someone together
with them.

**Menu → Gather pictures** copies every picture that lives somewhere else into a folder
next to the deck, and points the deck at the copies.

## Groups

A group is several objects that move and are animated as one.

- Shift-click the objects on the canvas and choose **Group these…**, or
- choose **More → Group…** above the steps and tick the objects.

Grouping is a step: from that step on the group has a name of its own, and its members
are used through the group. With the step selected, Properties lists the members: **×**
takes one out, **Add another object** puts one in, and a name can be changed for another.

## Copies

**More → Duplicate** above the steps makes a copy of the picked object, next to it. The
copy is an object of its own from then on.

## The whole catalogue

Every kind of object Suit knows, with the settings of its own. All of them also take the
colour settings above, except Axes and NumberPlane.

| Object | Settings of its own |
|---|---|
| Angle | line 1, line 2, radius, other angle, dot |
| Arc | radius, start angle, angle, arc center |
| Area | graph, x range |
| Arrow, DoubleArrow | start, end, buff |
| Axes | x range, y range, x length, y length, tips |
| AxisLabels (labels for axes) | axes, x label, y label |
| BarChart | values, bar names, y range, x length, y length, bar width, bar fill opacity |
| Brace | object, direction, buff |
| BulletedList | items, buff, font size |
| Cells (array of values) | values, vertical, side, font size |
| Circle | radius |
| DashedLine | start, end, buff, dash length, dashed ratio |
| DecimalNumber | number, decimals, include sign, font size |
| Dot | point, radius |
| Ellipse | width, height |
| FunctionGraph | function, x range |
| Highlight (on a line of code) | listing, line |
| ImageMobject (picture) | file |
| Integer | number, font size |
| Line | start, end, buff, path arc |
| Listing (code) | code, language, line numbers, style, font size |
| Mapping | domain, codomain, pairs, gap, font size |
| MarkupText | text, font size, font |
| MathTex, Tex | formula, font size |
| Matrix | rows, v buff, h buff |
| NumberLine | x range, length, include numbers, include ticks, include tip |
| NumberPlane (grid) | x range, y range, x length, y length |
| ParametricFunction (curve) | function, t range |
| Plot (graph) | function, on, step, asymptotes |
| Polygon | vertices |
| Rectangle | width, height |
| RegularPolygon | n |
| Riemann (Riemann sum) | graph, x range, at |
| RightAngle | line 1, line 2, length |
| RoundedRectangle | corner radius, width, height |
| Square | side length |
| Star | n, outer radius, inner radius |
| SurroundingRectangle (frame) | objects, buff, corner radius |
| Table | rows, include outer lines, v buff, h buff |
| Tangent | graph, at x, length, mark the point |
| Text | text, font size, font, weight, slant, line spacing |
| Title | text, include underline, match underline width to text, font size |
| Tree | edges, radius, level, spread, font size |
| Triangle | |
| ValueTracker | value |
| Vector | direction, buff |

The names are Manim's, so Manim's own documentation says what each setting does. Ten
are Suit's own, written into the export of any deck that uses them, so that it needs
nothing but Manim: `Plot`, `Tangent`, `Area`, `AxisLabels`, `Listing`, `Highlight`,
`Cells`, `Tree`, `Riemann` and `Mapping`. `Matrix` and `Table` are Manim's, and the export
adds the way of giving them their rows as text.

Next: [6. Steps and animations](06-steps-and-animations.md)
