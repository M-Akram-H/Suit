import manim as _manim


def _entries(row):
    """The entries of a row written as one line: separated by `&` as in LaTeX, or by `|`
    or `,`, or else by spaces."""
    for apart in ("&", "|", ","):
        if apart in row:
            return [entry.strip() for entry in row.split(apart)]
    return row.split()


# What is said of the look of an object when it is made.
_LOOK = ("color", "fill_color", "fill_opacity", "stroke_color", "stroke_opacity", "stroke_width")


def _given_look(kwargs):
    """Takes what is said of the look out of `kwargs`."""
    return {name: kwargs.pop(name) for name in _LOOK if name in kwargs}


def _show_look(mobject, look):
    """Gives every part of `mobject` the look that was asked for, as Manim gives it to a
    single shape: Manim's matrix leaves it on the matrix, where nothing shows it."""
    if "color" in look:
        mobject.set_color(look["color"])
    fill = {name[5:]: look[name] for name in ("fill_color", "fill_opacity") if name in look}
    if fill:
        mobject.set_fill(**fill)
    stroke = {
        name[7:]: look[name]
        for name in ("stroke_color", "stroke_opacity", "stroke_width")
        if name in look
    }
    if stroke:
        mobject.set_stroke(**stroke)


def _square(rows, empty):
    """The rows, each as long as the longest, the short ones filled with `empty`."""
    rows = [_entries(row) if isinstance(row, str) else list(row) for row in rows]
    wide = max((len(row) for row in rows), default=0)
    return [row + [empty] * (wide - len(row)) for row in rows]


class Matrix(_manim.Matrix):
    """Manim's matrix, which can also be given its rows as lines of text: `rows` is a list
    such as ["1 & 2", "3 & 4"]. Each entry is typeset by LaTeX."""

    def __init__(self, matrix=None, rows=None, **kwargs):
        if rows is not None:
            matrix = _square(rows, "")
        look = _given_look(kwargs)
        super().__init__(matrix, **kwargs)
        _show_look(self, look)


class Table(_manim.Table):
    """Manim's table, which can also be given its rows as lines of text: `rows` is a list
    such as ["x, x²", "1, 1", "2, 4"]. Each entry is plain text."""

    def __init__(self, table=None, rows=None, **kwargs):
        if rows is not None:
            table = _square(rows, " ")
        super().__init__(table, **kwargs)


class Area(VMobject):
    """The region between a graph and the level where its rule is 0, over `x_range`:
    ⟨from, to, step⟩. Where the rule has no value it is taken as 0. It follows the graph
    if the graph was moved or stretched before it was made, and is the graph's colour, a
    little see-through, unless it is given another."""

    def __init__(self, graph, x_range=None, **kwargs):
        if "color" not in kwargs and "fill_color" not in kwargs:
            kwargs["fill_color"] = graph.get_color()
        kwargs.setdefault("fill_opacity", 0.5)
        kwargs.setdefault("stroke_width", 0)
        super().__init__(**kwargs)
        self.graph = graph
        start, end, step = (list(x_range) + [0.0, 1.0, 0.02][len(x_range) :]) if x_range is not None else (0.0, 1.0, 0.02)
        start, end = sorted((float(start), float(end)))
        step = float(step) if float(step) > 0 else 0.02
        count = max(2, min(5000, int(round((end - start) / step)) + 1))
        where = getattr(graph, "where", lambda x, y: np.array([x, y, 0.0]))

        def value(x):
            try:
                with np.errstate(all="ignore"):
                    y = float(graph.function(x))
            except Exception:
                return 0.0
            return y if np.isfinite(y) else 0.0

        along = [where(x, value(x)) for x in np.linspace(start, end, count)]
        self.set_points_as_corners([where(start, 0.0), *along, where(end, 0.0), where(start, 0.0)])


class AxisLabels(VGroup):
    """The names of a pair of axes, at the ends of the axes: `x_label` and `y_label`,
    typeset by LaTeX."""

    def __init__(self, axes, x_label="x", y_label="y", **kwargs):
        look = _given_look(kwargs)
        super().__init__(**kwargs)
        self.add(*axes.get_axis_labels(MathTex(x_label), MathTex(y_label)))
        _show_look(self, look)


def _transform_by(self, a=1.0, b=0.0, c=0.0, d=1.0, about_point=None):
    """Moves every point of the object by the matrix [[a, b], [c, d]]: (x, y) goes to
    (a x + b y, c x + d y), measured from `about_point`, the origin unless said otherwise.
    Animated, each point moves straight to where the matrix takes it, which is how a linear
    map is shown: the grid lines stay straight, parallel and evenly spaced all the way."""
    return self.apply_matrix(
        [[float(a), float(b)], [float(c), float(d)]],
        about_point=_manim.ORIGIN if about_point is None else about_point,
    )


_manim.Mobject.transform_by = _transform_by


# ── For lessons on programming ───────────────────────────────────────────────


class _OnlyParts:
    """An object with an outline of its own (a card, the edges of a tree) that is not one
    of its parts. Manim counts such an outline as the object's first part: here the
    parts, and so `object[0]`, are only what was put in it."""

    def split(self):
        return list(self.submobjects)

    def __iter__(self):
        return iter(self.submobjects)

    def __len__(self):
        return len(self.submobjects)

    def __bool__(self):
        return True

    def __getitem__(self, value):
        if isinstance(value, slice):
            return VGroup(*self.submobjects[value])
        return self.submobjects[value]


class Listing(_OnlyParts, VMobject):
    """Code, coloured as an editor colours it, on a card: `code` is the text and
    `language` what it is written in (python, c, cpp, java, javascript, rust, haskell, …:
    whatever Pygments knows). Each line is a part of its own, counted from 0: `listing[2]`
    is the third line, with its number in front unless `line_numbers` is False. The card
    is the listing's own outline, so it goes wherever the lines go."""

    def __init__(self, code="", language="python", line_numbers=True, style="monokai",
                 font_size=22, **kwargs):
        look = _given_look(kwargs)
        super().__init__(**kwargs)
        lines = str(code).expandtabs(4).split("\n") or [""]
        # Manim leaves out a line with nothing on it, and so the count; a space keeps it.
        text = "\n".join(line if line.strip() else " " for line in lines)
        made = _manim.Code(
            code_string=text,
            language=language or None,
            formatter_style=style,
            add_line_numbers=bool(line_numbers),
            background="rectangle",
            background_config={"buff": 0.3, "corner_radius": 0.15},
            paragraph_config={"font_size": font_size, "font": "Monospace"},
        )
        card = made.background
        self.set_points(card.points)
        self.match_style(card)
        numbers = list(made.line_numbers) if bool(line_numbers) else []
        for index, line in enumerate(made.code_lines):
            parts = [numbers[index]] if index < len(numbers) else []
            # For the editor, which offers the lines by what is written in them.
            line.said = lines[index]
            self.add(VGroup(*parts, line))
        _show_look(self, look)



class Highlight(VMobject):
    """A bar across a line of a listing, behind which the line shows through: `line`
    counted from 1, as the numbers at the side count. `to_line` moves it to another
    line; animated, it glides there."""

    def __init__(self, listing, line=1, **kwargs):
        if "color" not in kwargs and "fill_color" not in kwargs:
            kwargs["fill_color"] = _manim.YELLOW
        kwargs.setdefault("fill_opacity", 0.25)
        kwargs.setdefault("stroke_width", 0)
        super().__init__(**kwargs)
        self.listing = listing
        self._cover(line)

    def _cover(self, line):
        rows = self.listing.submobjects
        if not rows:
            return self
        row = rows[max(0, min(len(rows), int(line)) - 1)]
        left = self.listing.get_left()[0] + 0.08
        right = self.listing.get_right()[0] - 0.08
        middle = row.get_center()[1]
        step = abs(rows[1].get_center()[1] - rows[0].get_center()[1]) if len(rows) > 1 else row.height * 1.4
        half = max(step, row.height) / 2
        self.set_points_as_corners([
            [left, middle - half, 0], [right, middle - half, 0],
            [right, middle + half, 0], [left, middle + half, 0], [left, middle - half, 0],
        ])
        return self

    def to_line(self, line):
        """Covers line `line` instead."""
        return self._cover(line)


class Cells(VGroup):
    """Values in a row of boxes, as an array is drawn: `values` written as one line, the
    values separated by `,` or `|` (or else by spaces). Each box with its value is a part
    of its own, counted from 0 as an array is: `cells[0]` is the first. `vertical` puts
    them one under another, the first at the top."""

    def __init__(self, values="", vertical=False, side=0.9, font_size=32, **kwargs):
        look = _given_look(kwargs)
        super().__init__(**kwargs)
        for value in _entries(str(values)) or [""]:
            box = _manim.Square(side_length=side)
            label = _manim.Text(value, font_size=font_size) if value else VGroup()
            if value:
                label.scale_to_fit_height(min(label.height, side * 0.5)) if label.height > side * 0.5 else None
                label.move_to(box)
            self.add(VGroup(box, label))
        self.arrange(_manim.DOWN if vertical else _manim.RIGHT, buff=0)
        _show_look(self, look)


class Tree(_OnlyParts, VMobject):
    """A tree drawn from its edges: `edges` written as one line, each edge a parent and a
    child with a `-` between them, the edges separated by `,`: "a-b, a-c, b-d". The first
    parent is the root, at the top. Each node is a circle with its name, a part of its
    own, in the order the names first appear: `tree[0]` is the root. The edges are the
    tree's own outline, so they are drawn under the nodes."""

    def __init__(self, edges="", radius=0.35, level=1.4, spread=1.1, font_size=28, **kwargs):
        look = _given_look(kwargs)
        super().__init__(**kwargs)
        pairs, order = [], []
        for edge in str(edges).replace("\n", ",").split(","):
            ends = [end.strip() for end in edge.split("-", 1)]
            if len(ends) != 2 or not all(ends):
                continue
            pairs.append(ends)
            order += [end for end in ends if end not in order]
        if not order and str(edges).strip():
            order = [str(edges).strip()]
        children = {name: [] for name in order}
        has_parent = set()
        for parent, child in pairs:
            if child not in has_parent and child != parent and child not in children[parent]:
                children[parent].append(child)
                has_parent.add(child)
        roots = [name for name in order if name not in has_parent] or order[:1]
        place, leaves = {}, [0]

        def lay(name, depth, seen):
            seen.add(name)
            below = [child for child in children[name] if child not in seen]
            for child in below:
                lay(child, depth + 1, seen)
            if below:
                x = (place[below[0]][0] + place[below[-1]][0]) / 2
            else:
                x = leaves[0] * spread
                leaves[0] += 1
            place[name] = (x, -depth * level)

        seen = set()
        for root in roots:
            lay(root, 0, seen)
        if place:
            middle_x = (min(x for x, _ in place.values()) + max(x for x, _ in place.values())) / 2
            middle_y = (min(y for _, y in place.values()) + max(y for _, y in place.values())) / 2
            place = {name: np.array([x - middle_x, y - middle_y, 0.0]) for name, (x, y) in place.items()}
        for parent, child in pairs:
            if parent in place and child in place and child in children[parent]:
                start, end = place[parent], place[child]
                along = (end - start) / max(np.linalg.norm(end - start), 1e-9)
                self.start_new_path(start + along * radius)
                self.add_line_to(end - along * radius)
        for name in order:
            node = _manim.Circle(radius=radius, color=_manim.BLUE).set_fill(_manim.BLACK, 1)
            label = _manim.Text(name, font_size=font_size)
            if label.width > radius * 1.6:
                label.scale_to_fit_width(radius * 1.6)
            self.add(VGroup(node, label.move_to(node)).move_to(place.get(name, _manim.ORIGIN)))
        self.set_stroke(_manim.WHITE, 3, family=False)
        _show_look(self, look)



# ── For lessons on functions and calculus ────────────────────────────────────


class Riemann(VGroup):
    """The rectangles of a Riemann sum under a graph, over `x_range`: ⟨from, to, width of
    a rectangle⟩. Each rectangle is as high as the graph at the left of it, or at its
    middle (`at` ½) or right (`at` 1). Where the rule has no value it is taken as 0. Each
    rectangle is a part of its own, from the left; they follow the graph as the area
    does, and are the graph's colour, a little see-through, unless given another."""

    def __init__(self, graph, x_range=None, at=0.0, **kwargs):
        look = _given_look(kwargs)
        super().__init__(**kwargs)
        start, end, width = (list(x_range) + [0.0, 1.0, 0.25][len(x_range):]) if x_range is not None else (0.0, 1.0, 0.25)
        start, end = sorted((float(start), float(end)))
        width = float(width) if float(width) > 0 else 0.25
        count = max(1, min(400, int(round((end - start) / width))))
        where = getattr(graph, "where", lambda x, y: np.array([x, y, 0.0]))

        def value(x):
            try:
                with np.errstate(all="ignore"):
                    y = float(graph.function(x))
            except Exception:
                return 0.0
            return y if np.isfinite(y) else 0.0

        colour = graph.get_color()
        for index in range(count):
            left = start + index * width
            right = min(end, left + width)
            height = value(left + float(at) * (right - left))
            corners = [where(left, 0.0), where(right, 0.0), where(right, height), where(left, height)]
            rectangle = _manim.Polygon(*corners, stroke_color=_manim.WHITE, stroke_width=1.5)
            rectangle.set_fill(colour, 0.55)
            self.add(rectangle)
        _show_look(self, look)


class Mapping(VGroup):
    """A function drawn as a mapping between two sets: each set an oval with its
    elements, and an arrow from every element to its image. `domain` and `codomain` are
    the elements, written as one line, separated by `,`; `pairs` is where each goes:
    "1-a, 2-b". The parts are the first set (`mapping[0]`), the second (`mapping[1]`) and
    the arrows (`mapping[2]`, one part for each pair, in their order); the elements of a
    set are its parts after the oval, `mapping[0][1]` the first."""

    def __init__(self, domain="", codomain="", pairs="", gap=4.0, font_size=32, **kwargs):
        look = _given_look(kwargs)
        super().__init__(**kwargs)

        def oval(elements, x):
            names = [name for name in _entries(str(elements)) if name] or [" "]
            spacing = 0.8
            labels = [_manim.Text(name, font_size=font_size) for name in names]
            height = max(1.6, spacing * len(names) + 0.6)
            shape = _manim.Ellipse(width=max(1.6, max(label.width for label in labels) + 1.0), height=height, color=_manim.BLUE)
            group = VGroup(shape)
            for index, label in enumerate(labels):
                label.move_to([0, (len(names) - 1) / 2 * spacing - index * spacing, 0])
                group.add(label)
            group.shift(x * _manim.RIGHT)
            return group, dict(zip(names, labels))

        first, sources = oval(domain, -gap / 2)
        second, targets = oval(codomain, gap / 2)
        arrows = VGroup()
        for pair in str(pairs).replace("\n", ",").split(","):
            ends = [end.strip() for end in pair.split("-", 1)]
            if len(ends) == 2 and ends[0] in sources and ends[1] in targets:
                start, end = sources[ends[0]], targets[ends[1]]
                arrows.add(_manim.Arrow(start.get_right(), end.get_left(), buff=0.15, stroke_width=4,
                                        max_tip_length_to_length_ratio=0.12, color=_manim.YELLOW))
        self.add(first, second, arrows)
        _show_look(self, look)
