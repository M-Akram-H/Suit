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
