#!/usr/bin/env python3
"""Builds the pieces and templates that come with Suit: a deck file and a picture for each,
in crates/engine/library/, and the list Suit reads them from,
crates/engine/src/builtin_library.rs. Run it after changing anything here:

    cargo build -p suit-cli
    python3 tools/library.py            # decks, checked by suit-cli; pictures of new ones
    python3 tools/library.py --pictures # and every picture drawn again by Manim (.venv)

A piece is one slide, put on the slide being made; a template is several, a deck to start
from. Each is written with the skill's deck library (.claude/skills/suit-slides), so the
catalogue holds it to what Suit can do, and suit-cli checks it has no problem.
"""

import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
os.environ.setdefault("SUIT_CLI", str(ROOT / "target" / "debug" / ("suit-cli.exe" if os.name == "nt" else "suit-cli")))
sys.path.insert(0, str(ROOT / ".claude" / "skills" / "suit-slides" / "scripts"))
from suitdeck import *  # noqa: E402,F403

OUT = ROOT / "crates" / "engine" / "library"
INDEX = ROOT / "crates" / "engine" / "src" / "builtin_library.rs"
PYTHON = ROOT / ".venv" / ("Scripts/python.exe" if os.name == "nt" else "bin/python")

PROGRAMMING = "Programming"
FUNCTIONS = "Functions and mappings"
ALGEBRA = "Linear algebra and calculus"
GEOMETRY = "Geometry and statistics"
GENERAL = "Lectures"

ITEMS = []


def item(family, name, about, picture=None):
    """Registers what the function below builds: `picture` is the slide (counted from 0)
    whose end is the picture of a template; a piece's is its one slide."""
    def register(build):
        ITEMS.append({"family": family, "name": name, "about": about, "build": build, "picture": picture})
        return build
    return register


def slug(text):
    return "".join(c if c.isalnum() else "-" for c in text.lower()).strip("-").replace("--", "-")


# ── Programming ──────────────────────────────────────────────────────────────


@item(PROGRAMMING, "Tracing a loop",
      "A function's lines lit up in turn as it runs over an array, with its variables changing beside it.")
def tracing_a_loop(deck):
    s = deck.slide("Tracing a loop", notes="Run the loop by hand: say each line as it lights up.")
    code = s.new("code", "Listing",
                 "def total(numbers):\n    sum = 0\n    for n in numbers:\n        sum += n\n    return sum",
                 font_size=26).then("move_to", (-2.6, 0.4))
    mark = s.new("mark", "Highlight", code, line=1)
    numbers = s.new("numbers", "Cells", "3, 1, 4").then("move_to", (3.6, 1.6))
    pointer = s.new("pointer", "Arrow", (0, -1), (0, 0), buff=0, color=YELLOW).then("next_to", numbers[0], DOWN, buff=0.1)
    n_label = s.new("n is", "MathTex", "n =", font_size=44).then("move_to", (2.9, -0.6))
    n_value = s.new("n", "Integer", number=3, font_size=44).then("next_to", n_label, RIGHT)
    sum_label = s.new("sum is", "MathTex", r"\mathit{sum} =", font_size=44).then("move_to", (2.6, -1.6))
    sum_value = s.new("sum", "Integer", number=0, font_size=44).then("next_to", sum_label, RIGHT)
    s.play(FadeIn(code), Create(numbers))
    s.play(FadeIn(mark))
    s.play(animate(mark, "to_line", 2), Write(sum_label), Write(sum_value))
    running = 0
    for index, value in enumerate([3, 1, 4]):
        anims = [animate(mark, "to_line", 3)]
        if index == 0:
            anims += [GrowArrow(pointer), Write(n_label), Write(n_value)]
        else:
            anims += [animate(pointer, "next_to", numbers[index], DOWN, buff=0.1), animate(n_value, "set_value", value)]
        s.play(*anims)
        running += value
        s.play(animate(mark, "to_line", 4), animate(sum_value, "set_value", running))
    s.play(animate(mark, "to_line", 5), FadeOut(pointer))
    s.play(Circumscribe(sum_value, color=YELLOW))


@item(PROGRAMMING, "Swapping two values",
      "Two values of an array lifted out of their places and swapped, as a sort swaps them.")
def swapping(deck):
    s = deck.slide("Swapping two values", notes="a[1] and a[3] trade places; the others stay.")
    array = s.new("array", "Cells", "5, 2, 8, 1, 9").then("move_to", (0.4, 0))
    name = s.new("name", "MathTex", "a =", font_size=48).then("next_to", array, LEFT)
    what = s.new("what", "Text", "swap a[1] and a[3]", font_size=34).then("move_to", (0, 2.4))
    s.play(Write(name), Create(array))
    s.play(FadeIn(what), animate(array[1], "set_color", YELLOW), animate(array[3], "set_color", YELLOW))
    s.play(animate(array[1], "shift", 1.2 * UP), animate(array[3], "shift", 1.2 * DOWN))
    s.play(animate(array[1], "set_x", array[3].x), animate(array[3], "set_x", array[1].x), run_time=1.5)
    s.play(animate(array[1], "shift", 1.2 * DOWN), animate(array[3], "shift", 1.2 * UP))
    s.play(animate(array[1], "set_color", WHITE), animate(array[3], "set_color", WHITE))


@item(PROGRAMMING, "Searching a binary tree",
      "A search tree, and the path a search for 7 takes through it: left when smaller, right when larger.")
def binary_tree(deck):
    s = deck.slide("Searching a binary tree", notes="At each node: smaller goes left, larger goes right.")
    tree = s.new("tree", "Tree", "8-3, 8-10, 3-1, 3-6, 10-14, 6-4, 6-7").then("shift", 0.4 * DOWN)
    what = s.new("what", "Text", "find 7", font_size=36).then("to_corner", UL, buff=0.8)
    s.play(Create(tree), run_time=2)
    s.play(Write(what))
    # The nodes are counted in the order their names first appear: 8, 3, 10, 1, 6, 14, 4, 7.
    for node in [0, 1, 4, 7]:
        s.play(animate(tree[node][0], "set_stroke", color=YELLOW, width=8), run_time=0.7)
    s.play(Indicate(tree[7], color=YELLOW))


@item(PROGRAMMING, "A stack: push and pop",
      "A value pushed onto the top of a stack, and popped off again: last in, first out.")
def stack(deck):
    s = deck.slide("A stack: push and pop", notes="Only the top is ever touched.")
    stack = s.new("stack", "Cells", "7, 2, 9", vertical=True).then("move_to", (0, -0.6))
    top = s.new("top", "Text", "top", font_size=30, color=YELLOW).then("next_to", stack[0], LEFT, buff=0.6)
    pushed = s.new("pushed", "Cells", "4").then("next_to", stack, UP, buff=0).then("set_color", YELLOW)
    push = s.new("push", "Text", "push 4", font_size=34).then("move_to", (3.2, 1.5))
    pop = s.new("pop", "Text", "pop → 4", font_size=34).then("move_to", (3.2, 1.5))
    s.play(Create(stack), FadeIn(top))
    s.play(FadeIn(push))
    s.play(FadeIn(pushed, shift=DOWN), animate(top, "next_to", pushed, LEFT, buff=0.6))
    s.play(ReplacementTransform(push, pop))
    s.play(FadeOut(pushed, shift=UP), animate(top, "next_to", stack[0], LEFT, buff=0.6))


@item(PROGRAMMING, "Inserting into a linked list",
      "Nodes joined by arrows, and a new node put between two of them by changing where the arrows point.")
def linked_list(deck):
    s = deck.slide("Inserting into a linked list", notes="Point the new node at the next one first, then the one before at it.")
    first = s.new("first", "Cells", "12").then("move_to", (-4, 0.8))
    second = s.new("second", "Cells", "31").then("move_to", (0, 0.8))
    third = s.new("third", "Cells", "47").then("move_to", (4, 0.8))
    one = s.new("first to second", "Arrow", first.right, second.left, buff=0.1)
    two = s.new("second to third", "Arrow", second.right, third.left, buff=0.1)
    new = s.new("new", "Cells", "20").then("move_to", (-2, -1.4)).then("set_color", YELLOW)
    new_next = s.new("new to second", "Arrow", new.right, second.bottom, buff=0.1, color=YELLOW)
    first_new = s.new("first to new", "Arrow", first.bottom, new.left, buff=0.1, color=YELLOW)
    s.play(Create(first), Create(second), Create(third))
    s.play(GrowArrow(one), GrowArrow(two))
    s.play(FadeIn(new, shift=UP))
    s.play(GrowArrow(new_next))
    s.play(ReplacementTransform(one, first_new))


# ── Functions and mappings ───────────────────────────────────────────────────


@item(FUNCTIONS, "A function as a mapping",
      "Two sets, and an arrow from every element to its image; two arrows meet, so it is not one-to-one.")
def mapping(deck):
    s = deck.slide("A function as a mapping", notes="Every element of A has exactly one arrow; b is hit twice.")
    f = s.new("f", "Mapping", "1, 2, 3, 4", "a, b, c", pairs="1-a, 2-b, 3-b, 4-c").then("shift", 0.3 * DOWN)
    a = s.new("A", "MathTex", "A", font_size=48).then("next_to", f[0], UP)
    b = s.new("B", "MathTex", "B", font_size=48).then("next_to", f[1], UP)
    name = s.new("name", "MathTex", r"f\colon A \to B", font_size=48).then("to_edge", UP)
    s.play(FadeIn(f[0]), FadeIn(f[1]), Write(a), Write(b))
    s.play(Write(name))
    s.play(Create(f[2][0]), Create(f[2][1]), Create(f[2][2]), Create(f[2][3]), lag=0.6, run_time=3)
    s.play(Indicate(f[1][2], color=YELLOW, scale_factor=1.6))


@item(FUNCTIONS, "From a table to a graph",
      "A table of values of a function, each row a point on the axes, and then the graph through them.")
def table_to_graph(deck):
    s = deck.slide("From a table to a graph", notes="Each row of the table is one point.")
    axes = s.new("axes", "Axes", x_range=(0, 4, 1), y_range=(0, 4, 1), x_length=4, y_length=4).then("move_to", (2.5, 0))
    table = s.new("table", "Table", rows=["x, f(x)", "0, 0", "1, 0.25", "2, 1", "3, 2.25", "4, 4"]).then("scale", 0.55).then("move_to", (-3.6, 0))
    graph = s.new("graph", "Plot", lambda x: x * x / 4, on=[(0, 4)], color=BLUE, stroke_width=5).then("shift", axes.c2p(0, 0))
    s.play(Create(axes), FadeIn(table))
    dots = []
    for row, (x, y) in enumerate([(0, 0), (1, 0.25), (2, 1), (3, 2.25), (4, 4)], start=1):
        dot = s.new(f"point {row}", "Dot", axes.c2p(x, y), color=YELLOW)
        dots.append(dot)
    for dot in dots:
        s.play(FadeIn(dot, scale=2), run_time=0.5)
    rule = s.new("rule", "MathTex", r"f(x) = \tfrac{x^2}{4}", color=BLUE).then("next_to", axes, UP)
    s.play(Create(graph), Write(rule), run_time=2)


@item(FUNCTIONS, "Shifting a graph",
      "The graph of x² moved two to the right and one up, and the rule changing with it.")
def shifting(deck):
    s = deck.slide("Shifting a graph", notes="Moving right by 2 means subtracting 2 from x.")
    grid = s.new("grid", "NumberPlane").then("set_opacity", 0.3)
    before = s.new("before", "Plot", lambda x: x * x, color=BLUE, stroke_width=5)
    after = s.new("after", "Plot", lambda x: (x - 2) * (x - 2) + 1, color=YELLOW, stroke_width=5)
    rule = s.new("rule", "MathTex", "f(x) = x^2", color=BLUE).then("to_corner", UL)
    moved = s.new("moved", "MathTex", "g(x) = (x - 2)^2 + 1", color=YELLOW).then("to_corner", UL)
    s.play(FadeIn(grid))
    s.play(Create(before), Write(rule))
    s.play(TransformFromCopy(before, after), run_time=2)
    s.play(ReplacementTransform(rule, moved))


@item(FUNCTIONS, "An inverse function",
      "The graph of eˣ mirrored in the line y = x gives the graph of ln x, its inverse.")
def inverse(deck):
    s = deck.slide("An inverse function", notes="Swapping x and y mirrors the graph in y = x.")
    grid = s.new("grid", "NumberPlane").then("set_opacity", 0.3)
    mirror = s.new("mirror", "DashedLine", (-4, -4), (4, 4), color=GRAY)
    exponential = s.new("exponential", "Plot", lambda x: exp(x), color=BLUE, stroke_width=5)
    logarithm = s.new("logarithm", "Plot", lambda x: log(x), color=YELLOW, stroke_width=5)
    e = s.new("e", "MathTex", "y = e^x", color=BLUE).then("move_to", (-3, 2.5))
    ln = s.new("ln", "MathTex", r"y = \ln x", color=YELLOW).then("move_to", (4.5, 1.2))
    line = s.new("line", "MathTex", "y = x", color=GRAY).then("move_to", (3.6, 3.2))
    s.play(FadeIn(grid))
    s.play(Create(exponential), Write(e))
    s.play(Create(mirror), Write(line))
    s.play(TransformFromCopy(exponential, logarithm), run_time=2)
    s.play(Write(ln))


# ── Linear algebra and calculus ──────────────────────────────────────────────


@item(ALGEBRA, "A matrix acting on the plane",
      "The grid, the two basis vectors and the unit square all moved by one matrix; the area stays 1.")
def matrix_on_plane(deck):
    s = deck.slide("A matrix acting on the plane", notes="Watch where the two basis vectors land: they are the columns.")
    # Two units of the picture to one of the grid, so that the basis vectors are seen.
    plane = s.new("plane", "NumberPlane", x_range=(-6, 6, 1), y_range=(-4, 4, 1), x_length=24, y_length=16)
    square = s.new("square", "Polygon", (0, 0), (2, 0), (2, 2), (0, 2), color=YELLOW, fill_opacity=0.4)
    i = s.new("i", "Vector", (2, 0), color=GREEN)
    j = s.new("j", "Vector", (0, 2), color=RED)
    card = s.new("card", "Rectangle", width=3.6, height=2.9, fill_color=BLACK, fill_opacity=0.85, stroke_width=0).then("to_corner", UL, buff=0.15)
    name = s.new("name", "MathTex", "A =").then("move_to", (-6.1, 2.9))
    label = s.new("label", "Matrix", rows=["1 & 1", "0 & 1"]).then("next_to", name, RIGHT)
    words = s.new("words", "MathTex", r"\det A = 1").then("next_to", label, DOWN).then("align_to", name, LEFT)
    s.play(Create(plane), run_time=1.5)
    s.play(FadeIn(square), GrowArrow(i), GrowArrow(j))
    s.play(FadeIn(card), Write(name), Write(label))
    shear = (1, 1, 0, 1)
    s.play(animate(plane, "transform_by", *shear), animate(square, "transform_by", *shear),
           animate(i, "transform_by", *shear), animate(j, "transform_by", *shear), run_time=3)
    s.play(Write(words))


@item(ALGEBRA, "Eigenvectors keep their line",
      "Under a matrix most vectors turn; an eigenvector only stretches, staying on its own line.")
def eigenvectors(deck):
    s = deck.slide("Eigenvectors keep their line", notes="v is only stretched, by 3: its eigenvalue. w is turned.")
    plane = s.new("plane", "NumberPlane", x_range=(-12, 12, 1), y_range=(-10, 10, 1)).then("set_opacity", 0.6)
    line = s.new("line", "DashedLine", (-4, -4), (4, 4), color=YELLOW)
    v = s.new("v", "Vector", (1, 1), color=YELLOW)
    w = s.new("w", "Vector", (1, 0), color=PINK)
    card = s.new("card", "Rectangle", width=3.6, height=2.9, fill_color=BLACK, fill_opacity=0.85, stroke_width=0).then("to_corner", UL, buff=0.15)
    name = s.new("name", "MathTex", "A =").then("move_to", (-6.1, 2.9))
    label = s.new("label", "Matrix", rows=["2 & 1", "1 & 2"]).then("next_to", name, RIGHT)
    value = s.new("value", "MathTex", r"A v = 3 v", color=YELLOW).then("next_to", label, DOWN).then("align_to", name, LEFT)
    s.play(Create(plane), FadeIn(card), Write(name), Write(label))
    s.play(Create(line), GrowArrow(v), GrowArrow(w))
    stretch = (2, 1, 1, 2)
    s.play(animate(plane, "transform_by", *stretch), animate(v, "transform_by", *stretch),
           animate(w, "transform_by", *stretch), run_time=3)
    s.play(Write(value))


@item(ALGEBRA, "Adding vectors",
      "Two vectors added head to tail: the second starts where the first ends, and the sum joins the two ends.")
def adding_vectors(deck):
    s = deck.slide("Adding vectors", notes="Put the tail of v on the head of u.")
    plane = s.new("plane", "NumberPlane").then("set_opacity", 0.4)
    u = s.new("u", "Vector", (3, 1), color=BLUE)
    v = s.new("v", "Vector", (1, 2), color=GREEN)
    moved = s.copy("v moved", v)
    total = s.new("u plus v", "Vector", (4, 3), color=YELLOW)
    u_name = s.new("u name", "MathTex", r"\vec u", color=BLUE).then("move_to", (1.6, 0.2))
    v_name = s.new("v name", "MathTex", r"\vec v", color=GREEN).then("move_to", (0.1, 1.2))
    sum_name = s.new("sum name", "MathTex", r"\vec u + \vec v", color=YELLOW).then("move_to", (1.6, 2.4))
    s.play(FadeIn(plane))
    s.play(GrowArrow(u), Write(u_name))
    s.play(GrowArrow(v), Write(v_name))
    s.show(moved)
    s.play(animate(moved, "shift", (3, 1)), run_time=1.5)
    s.play(GrowArrow(total), Write(sum_name))


@item(ALGEBRA, "Riemann sums get finer",
      "Rectangles under a graph, halved in width again and again until they fill the area under it.")
def riemann(deck):
    s = deck.slide("Riemann sums get finer", notes="Thinner rectangles miss less: in the limit, the integral.")
    axes = s.new("axes", "Axes", x_range=(0, 4, 1), y_range=(0, 4, 1), x_length=4, y_length=4).then("move_to", (-1, -0.3))
    graph = s.new("graph", "Plot", lambda x: x * x / 5 + 0.6, on=[(0, 4)], color=BLUE, stroke_width=5).then("shift", axes.c2p(0, 0))
    coarse = s.new("width 1", "Riemann", graph, x_range=(0, 4, 1))
    half = s.new("width 0.5", "Riemann", graph, x_range=(0, 4, 0.5))
    quarter = s.new("width 0.25", "Riemann", graph, x_range=(0, 4, 0.25))
    fine = s.new("width 0.1", "Riemann", graph, x_range=(0, 4, 0.1))
    integral = s.new("integral", "MathTex", r"\int_0^4 f(x)\,dx").then("move_to", (4.4, 1.5))
    s.play(Create(axes), Create(graph))
    s.play(FadeIn(coarse))
    s.play(ReplacementTransform(coarse, half))
    s.play(ReplacementTransform(half, quarter))
    s.play(ReplacementTransform(quarter, fine))
    s.play(Write(integral))


@item(ALGEBRA, "The derivative as a slope",
      "A tangent sliding along a graph while its slope, the derivative, is read off beside it.")
def derivative(deck):
    s = deck.slide("The derivative as a slope", notes="Where the graph turns, the slope is 0.")
    grid = s.new("grid", "NumberPlane").then("set_opacity", 0.3)
    graph = s.new("graph", "Plot", lambda x: sin(x) + x / 3, color=BLUE, stroke_width=5)
    rule = s.new("rule", "MathTex", r"f(x) = \sin x + \frac{x}{3}", color=BLUE).then("to_corner", UL)
    tangent = s.new("tangent", "Tangent", graph, at=-3, dot=True, length=3, color=YELLOW)
    label = s.new("label", "MathTex", "f'(x) =", color=YELLOW).then("next_to", rule, DOWN, aligned_edge=LEFT)
    slope = s.new("slope", "DecimalNumber", number=0, num_decimal_places=2, color=YELLOW).then("next_to", label, RIGHT)
    s.play(FadeIn(grid))
    s.play(Create(graph), Write(rule), run_time=2)
    s.play(Create(tangent), FadeIn(label), FadeIn(slope))
    s.keep(slope, "set_value", tangent.slope)
    s.play(Glide(tangent, to=3), run_time=5)
    s.stop(slope)


# ── Geometry and statistics ──────────────────────────────────────────────────


@item(GEOMETRY, "Pythagoras: squares on the sides",
      "A right triangle with a square on each side: the two smaller squares together are as large as the third.")
def pythagoras(deck):
    s = deck.slide("Pythagoras: squares on the sides", notes="Sides 3, 4 and 5: 9 + 16 = 25.")
    shift = (-1.6, -0.8)

    def at(x, y):
        return (x + shift[0], y + shift[1])

    triangle = s.new("triangle", "Polygon", at(0, 0), at(1.5, 0), at(0, 2), color=WHITE)
    corner = s.new("corner", "Polygon", at(0, 0), at(0.25, 0), at(0.25, 0.25), at(0, 0.25), color=WHITE)
    a = s.new("a square", "Polygon", at(0, 0), at(1.5, 0), at(1.5, -1.5), at(0, -1.5), color=BLUE, fill_opacity=0.5)
    b = s.new("b square", "Polygon", at(0, 0), at(0, 2), at(-2, 2), at(-2, 0), color=GREEN, fill_opacity=0.5)
    c = s.new("c square", "Polygon", at(1.5, 0), at(0, 2), at(2, 3.5), at(3.5, 1.5), color=YELLOW, fill_opacity=0.5)
    a_name = s.new("a squared", "MathTex", "a^2").then("move_to", at(0.75, -0.75))
    b_name = s.new("b squared", "MathTex", "b^2").then("move_to", at(-1, 1))
    c_name = s.new("c squared", "MathTex", "c^2").then("move_to", at(1.75, 1.75))
    law = s.new("law", "MathTex", "a^2 + b^2 = c^2", font_size=56).then("move_to", (4.4, -2.6))
    s.play(Create(triangle), Create(corner))
    s.play(DrawBorderThenFill(a), Write(a_name))
    s.play(DrawBorderThenFill(b), Write(b_name))
    s.play(DrawBorderThenFill(c), Write(c_name))
    s.play(Write(law))


@item(GEOMETRY, "Unrolling a circle",
      "A circle's edge rolled out flat beside it: as long as 2π radii, a little over six.")
def unrolling(deck):
    s = deck.slide("Unrolling a circle", notes="The circumference is 2π r, about 6.28 r.")
    circle = s.new("circle", "Circle", radius=1, color=BLUE).then("move_to", (0, 1.3))
    radius = s.new("radius", "Line", (0, 1.3), (1, 1.3), color=YELLOW)
    r = s.new("r", "MathTex", "r", color=YELLOW).then("next_to", radius, UP, buff=0.1)
    rolled = s.new("rolled out", "Line", (-3.1416, -1.4), (3.1416, -1.4), color=BLUE, stroke_width=6)
    brace = s.new("brace", "Brace", rolled, direction=DOWN)
    length = s.new("length", "MathTex", r"2\pi r").then("next_to", brace, DOWN)
    s.play(Create(circle))
    s.play(Create(radius), Write(r))
    s.play(TransformFromCopy(circle, rolled), run_time=2)
    s.play(GrowFromCenter(brace), Write(length))


@item(GEOMETRY, "Comparing two weeks",
      "A bar chart of one week's numbers that turns into the next week's, so the change is seen.")
def bar_charts(deck):
    s = deck.slide("Comparing two weeks", notes="Which day changed most?")
    names = ["Mon", "Tue", "Wed", "Thu", "Fri"]
    first = s.new("week 1", "BarChart", values=[3, 5, 2, 4, 6], bar_names=names, y_range=(0, 8, 2), x_length=8, y_length=4.5).then("shift", 0.4 * DOWN)
    second = s.new("week 2", "BarChart", values=[4, 3, 5, 4, 7], bar_names=names, y_range=(0, 8, 2), x_length=8, y_length=4.5).then("shift", 0.4 * DOWN)
    title = s.new("title", "Text", "Week 1", font_size=40).then("to_edge", UP)
    later = s.new("later", "Text", "Week 2", font_size=40).then("to_edge", UP)
    s.play(Create(first), Write(title), run_time=2)
    s.play(ReplacementTransform(first, second), ReplacementTransform(title, later), run_time=2)


@item(GEOMETRY, "Within one standard deviation",
      "The bell curve of the normal distribution, and the area within one standard deviation of the mean: about 68 %.")
def normal(deck):
    s = deck.slide("Within one standard deviation", notes="About two thirds of the values lie within one σ of the mean.")
    axes = s.new("axes", "Axes", x_range=(-4, 4, 1), y_range=(0, 0.5, 0.1), x_length=8, y_length=3.5).then("shift", 0.6 * DOWN)
    bell = s.new("bell", "Plot", lambda x: exp(-x * x / 2) / sqrt(2 * PI), on=[(-4, 4)], color=BLUE, stroke_width=5)
    bell.then("transform_by", 1, 0, 0, 7).then("shift", axes.c2p(0, 0))
    area = s.new("area", "Area", bell, x_range=(-1, 1, 0.02), color=YELLOW)
    share = s.new("share", "MathTex", r"\approx 68\,\%", color=YELLOW, font_size=56).then("move_to", (3.6, 2.2))
    minus = s.new("minus sigma", "MathTex", r"-\sigma").then("next_to", axes.c2p(-1, 0), DOWN, buff=0.4)
    plus = s.new("plus sigma", "MathTex", r"\sigma").then("next_to", axes.c2p(1, 0), DOWN, buff=0.4)
    s.play(Create(axes))
    s.play(Create(bell), run_time=2)
    s.play(FadeIn(area), Write(minus), Write(plus))
    s.play(Write(share))


@item(GEOMETRY, "A scatter plot and its line",
      "Measured points on a pair of axes, and the straight line that best fits them.")
def scatter(deck):
    s = deck.slide("A scatter plot and its line", notes="The line passes as close as it can to every point.")
    axes = s.new("axes", "Axes", x_range=(0, 10, 2), y_range=(0, 10, 2), x_length=6, y_length=5).then("move_to", (-1.2, -0.2))
    points = [(1, 2.2), (2, 2.4), (3, 4.1), (4, 3.9), (5, 5.3), (6, 5.6), (7, 6.9), (8, 7.4), (9, 8.6)]
    dots = [s.new(f"point {n}", "Dot", axes.c2p(x, y), color=YELLOW) for n, (x, y) in enumerate(points, start=1)]
    cloud = s.group("points", *dots)
    fit = s.new("fit", "Line", axes.c2p(0, 1.2), axes.c2p(10, 9.6), color=BLUE, stroke_width=5)
    rule = s.new("rule", "MathTex", r"y \approx 0.84\,x + 1.2", color=BLUE).then("move_to", (4.6, 2.4))
    s.play(Create(axes))
    s.play(FadeIn(cloud), run_time=2)
    s.play(Create(fit), Write(rule))


# ── Templates: decks to start from ───────────────────────────────────────────


@item(GENERAL, "Lecture", "A lecture to fill in: a title, what is coming, a definition, an example, and a summary.", picture=0)
def lecture(deck):
    s = deck.slide("Title", notes="Welcome everyone; say what today is about.")
    title = s.new("title", "Text", "The title of the lecture", font_size=60)
    subtitle = s.new("subtitle", "Text", "Course · Lecture 1", font_size=32, color=GRAY).then("next_to", title, DOWN, buff=0.5)
    s.play(Write(title))
    s.play(FadeIn(subtitle, shift=0.3 * UP))

    s = deck.slide("Outline", notes="What we will see, in order.")
    heading = s.new("heading", "Title", "Today")
    plan = s.new("plan", "BulletedList", "What it is", "An example", "What to remember").then("shift", 0.3 * DOWN)
    s.play(FadeOut(title), FadeOut(subtitle))
    s.play(Write(heading))
    s.play(FadeIn(plan), run_time=2)

    s = deck.slide("Definition", notes="State it slowly; leave it on screen.")
    defining = s.new("defining", "Title", "Definition")
    statement = s.new("statement", "Tex", r"A \emph{thing} is something that \dots").then("shift", 0.6 * UP)
    formula = s.new("formula", "MathTex", r"f(x) = x^2", font_size=60).then("shift", 0.9 * DOWN)
    box = s.new("box", "SurroundingRectangle", formula, color=YELLOW, buff=0.25)
    s.play(FadeOut(plan), ReplacementTransform(heading, defining))
    s.play(Write(statement))
    s.play(Write(formula))
    s.play(Create(box))

    s = deck.slide("Example", notes="Work it out step by step.")
    example = s.new("example", "Title", "Example")
    first = s.new("first", "MathTex", "f(3) = 3^2", font_size=56)
    second = s.new("second", "MathTex", "f(3) = 9", font_size=56)
    s.play(FadeOut(statement), FadeOut(formula), FadeOut(box), ReplacementTransform(defining, example))
    s.play(Write(first))
    s.play(TransformMatchingTex(first, second))

    s = deck.slide("Summary", notes="The one thing to take home.")
    summary = s.new("summary", "Title", "To remember")
    points = s.new("points", "BulletedList", "The first point", "The second point").then("shift", 0.3 * DOWN)
    s.play(FadeOut(second), ReplacementTransform(example, summary))
    s.play(FadeIn(points), run_time=2)


@item(PROGRAMMING, "Algorithm walkthrough",
      "A deck for one algorithm: the problem on an example, the code, a run traced line by line, and its cost.", picture=2)
def algorithm(deck):
    s = deck.slide("The problem", notes="Say what goes in and what should come out.")
    heading = s.new("heading", "Title", "Finding the largest value")
    array = s.new("array", "Cells", "4, 9, 2, 7, 5")
    s.play(Write(heading))
    s.play(Create(array))
    s.play(Indicate(array[1], color=YELLOW))

    s = deck.slide("The code", notes="Read it once, top to bottom.")
    code = s.new("code", "Listing",
                 "def largest(values):\n    best = values[0]\n    for v in values:\n        if v > best:\n            best = v\n    return best",
                 font_size=26)
    s.play(FadeOut(heading), FadeOut(array))
    s.play(FadeIn(code))

    s = deck.slide("A run, line by line", notes="Trace it on the example.")
    s.play(animate(code, "scale", 0.8, also=[("to_edge", LEFT)]), run_time=1)
    mark = s.new("mark", "Highlight", code, line=2)
    values = s.new("values", "Cells", "4, 9, 2, 7, 5").then("scale", 0.8).then("move_to", (3.4, 1.8))
    pointer = s.new("pointer", "Arrow", (0, -1), (0, 0), buff=0, color=YELLOW).then("next_to", values[0], DOWN, buff=0.1)
    best_is = s.new("best is", "MathTex", r"\mathit{best} =", font_size=44).then("move_to", (2.8, -0.6))
    best = s.new("best", "Integer", number=4, font_size=44).then("next_to", best_is, RIGHT)
    s.play(FadeIn(mark), Create(values))
    s.play(Write(best_is), Write(best))
    s.play(animate(mark, "to_line", 3), GrowArrow(pointer))
    s.play(animate(mark, "to_line", 4), animate(pointer, "next_to", values[1], DOWN, buff=0.1))
    s.play(animate(mark, "to_line", 5), animate(best, "set_value", 9))
    s.play(animate(mark, "to_line", 6), FadeOut(pointer))

    s = deck.slide("What it costs", notes="Every value is looked at once.")
    cost = s.new("cost", "MathTex", r"\text{time} \in O(n)", font_size=72)
    why = s.new("why", "Text", "each value is looked at once", font_size=32, color=GRAY).then("next_to", cost, DOWN, buff=0.5)
    s.play(FadeOut(code), FadeOut(mark), FadeOut(values), FadeOut(best_is), FadeOut(best))
    s.play(Write(cost))
    s.play(FadeIn(why))


@item(FUNCTIONS, "Studying a function",
      "A deck about one function: its rule, a table of values, its graph, and what moving the graph does to the rule.", picture=2)
def function_study(deck):
    s = deck.slide("The rule", notes="Read the rule aloud.")
    rule = s.new("rule", "MathTex", r"f(x) = x^2 - 1", font_size=72)
    s.play(Write(rule))

    s = deck.slide("A table of values", notes="Work out a few values together.")
    table = s.new("table", "Table", rows=["x, -2, -1, 0, 1, 2", "f(x), 3, 0, -1, 0, 3"]).then("scale", 0.7)
    s.play(animate(rule, "to_edge", UP))
    s.play(FadeIn(table))

    s = deck.slide("The graph", notes="The table's points lie on it.")
    grid = s.new("grid", "NumberPlane").then("set_opacity", 0.3)
    graph = s.new("graph", "Plot", lambda x: x * x - 1, color=BLUE, stroke_width=5)
    s.play(FadeOut(table), animate(rule, "to_corner", UL))
    s.play(FadeIn(grid), Create(graph), run_time=2)

    s = deck.slide("Moving the graph", notes="Up by 2: add 2 to the rule.")
    higher = s.new("higher", "Plot", lambda x: x * x + 1, color=YELLOW, stroke_width=5)
    new_rule = s.new("new rule", "MathTex", r"g(x) = x^2 + 1", color=YELLOW).then("to_corner", UL)
    s.play(TransformFromCopy(graph, higher), run_time=2)
    s.play(ReplacementTransform(rule, new_rule))


@item(ALGEBRA, "A linear map",
      "A deck about one matrix: the matrix, where it sends the basis vectors, what it does to the whole plane, and its determinant.", picture=2)
def linear_map(deck):
    s = deck.slide("The matrix", notes="Its columns are where the basis vectors go.")
    # The plane and the card are made first, so that they are under the matrix once they
    # are shown on the next slide: what is made later is drawn on top.
    plane = s.new("plane", "NumberPlane", x_range=(-6, 6, 1), y_range=(-4, 4, 1), x_length=24, y_length=16).then("set_opacity", 0.6)
    card = s.new("card", "Rectangle", width=3.6, height=2.2, fill_color=BLACK, fill_opacity=0.85, stroke_width=0).then("to_corner", UL, buff=0.15)
    label = s.new("label", "Matrix", rows=["2 & 1", "0 & 1"])
    name = s.new("name", "MathTex", "A =").then("next_to", label, LEFT)
    s.play(Write(name), Write(label))

    s = deck.slide("The basis vectors", notes="i goes to the first column, j to the second.")
    i = s.new("i", "Vector", (2, 0), color=GREEN)
    j = s.new("j", "Vector", (0, 2), color=RED)
    s.play(animate(name, "move_to", (-6.1, 2.9)), animate(label, "move_to", (-4.4, 2.9)), run_time=1)
    s.play(Create(plane), FadeIn(card), GrowArrow(i), GrowArrow(j))
    shear = (2, 1, 0, 1)
    s.play(animate(i, "transform_by", *shear), animate(j, "transform_by", *shear), run_time=2)

    s = deck.slide("The whole plane", notes="Grid lines stay straight, parallel and evenly spaced.")
    square = s.new("square", "Polygon", (0, 0), (2, 0), (2, 2), (0, 2), color=YELLOW, fill_opacity=0.4)
    s.play(FadeIn(square))
    s.play(animate(plane, "transform_by", *shear), animate(square, "transform_by", *shear), run_time=3)

    s = deck.slide("The determinant", notes="The square's area doubled: det A = 2.")
    det = s.new("det", "MathTex", r"\det A = 2", color=YELLOW, font_size=60).then("move_to", (4, -2.5))
    s.play(Write(det))
    s.play(Indicate(square, color=YELLOW))


# ── Building ─────────────────────────────────────────────────────────────────


def build_all(pictures):
    entries = []
    for entry in ITEMS:
        deck = Deck()
        entry["build"](deck)
        folder = OUT / slug(entry["family"])
        path = deck.save(folder / f"{slug(entry['name'])}.suit.json")
        picture = path.with_name(path.name.replace(".suit.json", ".png"))
        if pictures or not picture.exists():
            draw(path, picture, entry["picture"])
        entries.append((entry, path, picture))
    # What is no longer built goes; the pictures of what is stay unless asked to be drawn.
    made = {path for _, path, _ in entries} | {picture for _, _, picture in entries}
    for old in OUT.rglob("*"):
        if old.is_file() and old not in made:
            old.unlink()
    for folder in sorted(OUT.glob("*"), reverse=True):
        if folder.is_dir() and not any(folder.iterdir()):
            folder.rmdir()
    write_index(entries)


def draw(deck_path, picture, slide):
    """The picture of a deck as it rests at the end of `slide` (or of its last), drawn by
    Manim, 480 pixels wide."""
    with tempfile.TemporaryDirectory(prefix="suit-library-") as work:
        work = Path(work)
        data = json.loads(deck_path.read_text())
        if slide is not None:
            data["slides"] = data["slides"][: slide + 1]
        cut = work / "deck.suit.json"
        cut.write_text(json.dumps(data))
        script = work / "deck.py"
        subprocess.run([os.environ["SUIT_CLI"], "export", str(cut), "-o", str(script), "--height", "270"], check=True)
        # manim-slides joins the slides' videos once the scene has played, and there are
        # none when only the last frame is drawn: played as a plain scene, it is drawn.
        with script.open("a") as python:
            python.write("\n\nclass Still(Deck):\n    def render(self, *args, **kwargs):\n"
                         "        return Scene.render(self, *args, **kwargs)\n")
        subprocess.run([str(PYTHON), "-m", "manim", "render", "-s", "--disable_caching", "--resolution", "480,270",
                        "--media_dir", str(work / "media"), "-v", "WARNING", str(script), "Still"], check=True, cwd=work)
        found = sorted((work / "media").rglob("*.png"))
        if not found:
            raise SystemExit(f"Manim drew no picture of {deck_path}")
        shutil.copyfile(found[-1], picture)
        print(f"drew {picture}")


def write_index(entries):
    lines = [
        "//! Written by `tools/library.py`: do not change by hand.",
        "",
        "/// A piece or template that comes with Suit.",
        "pub(crate) struct Builtin {",
        "    pub family: &'static str,",
        "    pub name: &'static str,",
        "    pub about: &'static str,",
        "    /// The deck, as its file says it.",
        "    pub deck: &'static str,",
        "    /// What it looks like once it has played, as PNG.",
        "    pub picture: &'static [u8],",
        "}",
        "",
        "pub(crate) const BUILTIN: &[Builtin] = &[",
    ]
    for entry, path, picture in entries:
        relative = lambda p: "../" + p.relative_to(ROOT / "crates" / "engine").as_posix()
        lines += [
            "    Builtin {",
            f"        family: {json.dumps(entry['family'], ensure_ascii=False)},",
            f"        name: {json.dumps(entry['name'], ensure_ascii=False)},",
            f"        about: {json.dumps(entry['about'], ensure_ascii=False)},",
            f"        deck: include_str!({json.dumps(relative(path))}),",
            f"        picture: include_bytes!({json.dumps(relative(picture))}),",
            "    },",
        ]
    lines.append("];")
    INDEX.write_text("\n".join(lines) + "\n")
    print(f"wrote {INDEX}")


if __name__ == "__main__":
    build_all("--pictures" in sys.argv)
