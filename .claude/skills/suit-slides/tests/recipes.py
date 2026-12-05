"""Builds every recipe of references/recipes.md into one deck, checks it, and (with
--preview) renders it. Run after changing the recipes or the library:

    python3 tests/recipes.py [--preview]
"""

import subprocess
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent / "scripts"))
from suitdeck import *  # noqa: E402,F403

out = Path(tempfile.mkdtemp(prefix="suit-recipes-"))
deck = Deck()

# 1
s = deck.slide("Title", notes="Welcome; what we will see today.")
title = s.new("title", "Text", "Eigenvalues", font_size=64)
subtitle = s.new("subtitle", "Text", "Linear Algebra, lecture 7", font_size=32, color=GRAY)
subtitle.then("next_to", title, DOWN, buff=0.4)
s.play(Write(title), run_time=1.5)
s.play(FadeIn(subtitle, shift=0.3 * UP))

# 2, 3
s = deck.slide("Bullets")
s.play(FadeOut(title), FadeOut(subtitle))
heading = s.new("heading", "Text", "Definition", font_size=44).then("to_edge", UP)
s.play(Write(heading))
lines = ["vectors that keep their direction",
         "they are only stretched",
         "by a factor: the eigenvalue"]
points = []
for i, text in enumerate(lines, start=1):
    bullet = s.new(f"point{i}", "Text", f"• {text}", font_size=34)
    if points:
        bullet.then("next_to", points[-1], DOWN, buff=0.35, aligned_edge=LEFT)
    else:
        bullet.then("move_to", (0, 1.5)).then("to_edge", LEFT, buff=1.5)
    points.append(bullet)
for bullet in points:
    s.play(FadeIn(bullet, shift=0.2 * RIGHT))
items = s.group("items", *points)
heading2 = s.new("heading2", "Text", "Example", font_size=44).then("to_edge", UP)
s.play(ReplacementTransform(heading, heading2))

# 4
s = deck.slide("Algebra")
s.play(FadeOut(items), FadeOut(heading2))
step1 = s.new("step1", "MathTex", "2x", "+", "3", "=", "11", font_size=60)
step2 = s.new("step2", "MathTex", "2x", "=", "11", "-", "3", font_size=60)
step3 = s.new("step3", "MathTex", "2x", "=", "8", font_size=60)
step4 = s.new("step4", "MathTex", "x", "=", "4", font_size=60)
s.play(Write(step1))
s.play(TransformMatchingTex(step1, step2))
s.play(TransformMatchingTex(step2, step3))
s.play(TransformMatchingTex(step3, step4))
s.play(Circumscribe(step4))

# 5
s = deck.slide("Pointing")
s.play(FadeOut(step4))
energy = s.new("energy", "MathTex", "E", "=", "m", "c^2", font_size=72)
s.play(Write(energy))
frame = s.new("frame", "SurroundingRectangle", energy[3], color=YELLOW, buff=0.1)
note = s.new("note", "Text", "the speed of light, squared", font_size=28, color=YELLOW)
note.then("next_to", frame, DOWN)
s.play(Create(frame), FadeIn(note))
s.play(Indicate(energy[3]))

# 6, 7, 8
s = deck.slide("Graph")
s.play(FadeOut(energy), FadeOut(frame), FadeOut(note))
grid = s.new("grid", "NumberPlane").then("set_opacity", 0.35)
graph = s.new("graph", "Plot", lambda x: sin(x) + x / 3, color=BLUE, stroke_width=5)
rule = s.new("rule", "MathTex", r"f(x) = \sin x + \frac{x}{3}", color=BLUE).then("to_corner", UL)
s.play(FadeIn(grid))
s.play(Create(graph), run_time=2)
s.play(Write(rule))
tangent = s.new("tangent", "Tangent", graph, at=-2, dot=True, length=3, color=YELLOW)
label = s.new("label", "MathTex", "f'(x) =", color=YELLOW).then("next_to", rule, DOWN, aligned_edge=LEFT)
slope = s.new("slope", "DecimalNumber", number=0, num_decimal_places=2, color=YELLOW)
slope.then("next_to", label, RIGHT)
s.play(Create(tangent), FadeIn(label), FadeIn(slope))
s.keep(slope, "set_value", tangent.slope)
s.play(Glide(tangent, to=3), run_time=4)
s.stop(slope)
t = s.new("t", "ValueTracker", value=-3)
mover = s.new("mover", "Dot", color=RED)
s.keep(mover, "move_to", point(t.value, sin(t.value) + t.value / 3))
s.show(t, mover)
s.play(animate(t, "set_value", 3), run_time=4, rate="linear")
s.stop(mover)

# 9
s = deck.slide("Number line")
s.play(FadeOut(graph), FadeOut(rule), FadeOut(tangent), FadeOut(label), FadeOut(slope), FadeOut(mover), FadeOut(grid))
line = s.new("line", "NumberLine", x_range=(-5, 5, 1), length=10, include_numbers=True)
marker = s.new("marker", "Triangle", color=YELLOW, fill_opacity=1).then("scale", 0.2).then("rotate", PI)
x = s.new("x", "ValueTracker", value=0)
s.keep(marker, "next_to", line.n2p(x.value), UP, buff=0.1)
s.play(Create(line))
s.show(x)
s.play(FadeIn(marker))
s.play(animate(x, "set_value", 3.5), run_time=2)
s.stop(marker)

# 10
s = deck.slide("Vectors")
s.play(FadeOut(line), FadeOut(marker))
plane = s.new("plane", "NumberPlane").then("set_opacity", 0.35)
s.play(FadeIn(plane))
v, w = (2, 1), (1, 2)
a = s.new("a", "Arrow", ORIGIN, v, buff=0, color=YELLOW)
b = s.new("b", "Arrow", v, (3, 3), buff=0, color=GREEN)
total = s.new("total", "Arrow", ORIGIN, (3, 3), buff=0, color=RED)
s.play(GrowArrow(a))
s.play(GrowArrow(b))
s.play(GrowArrow(total))
va = s.new("va", "MathTex", r"\vec v", color=YELLOW).then("next_to", a, UP)
s.play(Write(va))

# 11, 12
s = deck.slide("Table and matrix")
s.play(FadeOut(a), FadeOut(b), FadeOut(total), FadeOut(va), FadeOut(plane))
table = s.new("table", "Table", rows=["Name | Score", "Ada | 92", "Ben | 85"])
table.then("scale", 0.7).then("move_to", 3 * LEFT)
matrix = s.new("matrix", "Matrix", rows=["2 & 1", "1 & 2"])
matrix.then("move_to", 3 * RIGHT)
s.play(Write(table), Write(matrix))

# 13
s = deck.slide("Picture")
s.play(FadeOut(table), FadeOut(matrix))
(out / "pictures").mkdir()
subprocess.run([find_python() or sys.executable, "-c",
                "from PIL import Image, ImageDraw; im = Image.new('RGB', (400, 300), '#335577'); "
                "ImageDraw.Draw(im).ellipse((100, 50, 300, 250), fill='#ffcc00'); "
                f"im.save({str(out / 'pictures' / 'euler.png')!r})"], check=True)
photo = s.new("photo", "ImageMobject", "pictures/euler.png").then("scale_to_fit_height", 4)
s.play(FadeIn(photo))

# 14
s = deck.slide("Side by side")
s.play(FadeOut(photo))
left = s.new("left", "MathTex", r"\frac{d}{dx} x^2 = 2x").then("move_to", 3.5 * LEFT)
right = s.new("right", "MathTex", r"\int 2x \, dx = x^2 + C").then("move_to", 3.5 * RIGHT)
divider = s.new("divider", "Line", (0, -3), (0, 3), color=GRAY)
s.play(Write(left), Create(divider), Write(right))

# 15, 16
spinner = s.new("spinner", "Square", color=BLUE)
s.play(FadeOut(left), FadeOut(divider), FadeOut(right))
s.play(Create(spinner))
s = deck.slide("Waiting", loop=True)
s.play(Rotate(spinner, angle=PI / 2), run_time=1, rate="linear")
s = deck.slide("A matrix")
s.play(FadeOut(spinner))

# 17
grid = s.new("grid", "NumberPlane")
square = s.new("square", "Square", side_length=1, color=YELLOW, fill_opacity=0.5)
square.then("move_to", (0.5, 0.5))
s.play(Create(grid), FadeIn(square))
shear = (1, 1, 0, 1)
s.play(animate(grid, "transform_by", *shear),
       animate(square, "transform_by", *shear), run_time=2)
# 18
s = deck.slide("Code")
s.play(FadeOut(grid), FadeOut(square))
code = s.new("code", "Listing",
             "def total(numbers):\n    sum = 0\n    for n in numbers:\n        sum += n\n    return sum",
             language="python", font_size=26).then("move_to", 2.5 * LEFT)
mark = s.new("mark", "Highlight", code, line=1)
s.play(FadeIn(code))
s.play(FadeIn(mark))
for line in [2, 3, 4, 3, 4, 5]:
    s.play(animate(mark, "to_line", line), run_time=0.6)

# 19
s = deck.slide("Array")
s.play(FadeOut(code), FadeOut(mark))
array = s.new("array", "Cells", "5, 2, 8, 1, 9")
name = s.new("name", "MathTex", "a =").then("next_to", array, LEFT)
s.play(Write(name), Create(array))
s.play(animate(array[1], "set_color", YELLOW), animate(array[3], "set_color", YELLOW))
s.play(animate(array[1], "shift", 1.2 * UP), animate(array[3], "shift", 1.2 * DOWN))
s.play(animate(array[1], "set_x", array[3].x), animate(array[3], "set_x", array[1].x))
s.play(animate(array[1], "shift", 1.2 * DOWN), animate(array[3], "shift", 1.2 * UP))

# 20
s = deck.slide("Tree")
s.play(FadeOut(name), FadeOut(array))
tree = s.new("tree", "Tree", "8-3, 8-10, 3-1, 3-6, 10-14, 6-4, 6-7")
s.play(Create(tree), run_time=2)
for node in [0, 1, 4, 7]:
    s.play(animate(tree[node][0], "set_stroke", color=YELLOW, width=8), run_time=0.7)

# 21
s = deck.slide("Mapping")
s.play(FadeOut(tree))
f = s.new("f", "Mapping", "1, 2, 3, 4", "a, b, c", pairs="1-a, 2-b, 3-b, 4-c")
a = s.new("A", "MathTex", "A").then("next_to", f[0], UP)
b = s.new("B", "MathTex", "B").then("next_to", f[1], UP)
s.play(FadeIn(f[0]), FadeIn(f[1]), Write(a), Write(b))
s.play(Create(f[2][0]), Create(f[2][1]), Create(f[2][2]), Create(f[2][3]), lag=0.6, run_time=3)
s.play(Indicate(f[1][2], color=YELLOW))

# 22
s = deck.slide("Riemann")
s.play(FadeOut(f[0]), FadeOut(f[1]), *[FadeOut(f[2][i]) for i in range(4)], FadeOut(a), FadeOut(b))
axes = s.new("axes", "Axes", x_range=(0, 4, 1), y_range=(0, 4, 1), x_length=4, y_length=4)
graph = s.new("graph", "Plot", lambda x: x * x / 5 + 0.6, on=[(0, 4)], color=BLUE)
graph.then("shift", axes.c2p(0, 0))
coarse = s.new("coarse", "Riemann", graph, x_range=(0, 4, 1))
fine = s.new("fine", "Riemann", graph, x_range=(0, 4, 0.25))
s.play(Create(axes), Create(graph))
s.play(FadeIn(coarse))
s.play(ReplacementTransform(coarse, fine))

s = deck.slide("End")
s.play(FadeOut(axes), FadeOut(graph), FadeOut(fine))

path = deck.save(out / "recipes.suit.json")
if "--preview" in sys.argv:
    subprocess.run([sys.executable, str(HERE.parent / "scripts" / "preview.py"), str(path), "--samples", "2"], check=True)
print("deck in", out)
