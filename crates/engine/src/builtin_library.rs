//! Written by `tools/library.py`: do not change by hand.

/// A piece or template that comes with Suit.
pub(crate) struct Builtin {
    pub family: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    /// The deck, as its file says it.
    pub deck: &'static str,
    /// What it looks like once it has played, as PNG.
    pub picture: &'static [u8],
}

pub(crate) const BUILTIN: &[Builtin] = &[
    Builtin {
        family: "Programming",
        name: "Tracing a loop",
        about: "A function's lines lit up in turn as it runs over an array, with its variables changing beside it.",
        deck: include_str!("../library/programming/tracing-a-loop.suit.json"),
        picture: include_bytes!("../library/programming/tracing-a-loop.png"),
    },
    Builtin {
        family: "Programming",
        name: "Swapping two values",
        about: "Two values of an array lifted out of their places and swapped, as a sort swaps them.",
        deck: include_str!("../library/programming/swapping-two-values.suit.json"),
        picture: include_bytes!("../library/programming/swapping-two-values.png"),
    },
    Builtin {
        family: "Programming",
        name: "Searching a binary tree",
        about: "A search tree, and the path a search for 7 takes through it: left when smaller, right when larger.",
        deck: include_str!("../library/programming/searching-a-binary-tree.suit.json"),
        picture: include_bytes!("../library/programming/searching-a-binary-tree.png"),
    },
    Builtin {
        family: "Programming",
        name: "A stack: push and pop",
        about: "A value pushed onto the top of a stack, and popped off again: last in, first out.",
        deck: include_str!("../library/programming/a-stack-push-and-pop.suit.json"),
        picture: include_bytes!("../library/programming/a-stack-push-and-pop.png"),
    },
    Builtin {
        family: "Programming",
        name: "Inserting into a linked list",
        about: "Nodes joined by arrows, and a new node put between two of them by changing where the arrows point.",
        deck: include_str!("../library/programming/inserting-into-a-linked-list.suit.json"),
        picture: include_bytes!("../library/programming/inserting-into-a-linked-list.png"),
    },
    Builtin {
        family: "Functions and mappings",
        name: "A function as a mapping",
        about: "Two sets, and an arrow from every element to its image; two arrows meet, so it is not one-to-one.",
        deck: include_str!("../library/functions-and-mappings/a-function-as-a-mapping.suit.json"),
        picture: include_bytes!("../library/functions-and-mappings/a-function-as-a-mapping.png"),
    },
    Builtin {
        family: "Functions and mappings",
        name: "From a table to a graph",
        about: "A table of values of a function, each row a point on the axes, and then the graph through them.",
        deck: include_str!("../library/functions-and-mappings/from-a-table-to-a-graph.suit.json"),
        picture: include_bytes!("../library/functions-and-mappings/from-a-table-to-a-graph.png"),
    },
    Builtin {
        family: "Functions and mappings",
        name: "Shifting a graph",
        about: "The graph of x² moved two to the right and one up, and the rule changing with it.",
        deck: include_str!("../library/functions-and-mappings/shifting-a-graph.suit.json"),
        picture: include_bytes!("../library/functions-and-mappings/shifting-a-graph.png"),
    },
    Builtin {
        family: "Functions and mappings",
        name: "An inverse function",
        about: "The graph of eˣ mirrored in the line y = x gives the graph of ln x, its inverse.",
        deck: include_str!("../library/functions-and-mappings/an-inverse-function.suit.json"),
        picture: include_bytes!("../library/functions-and-mappings/an-inverse-function.png"),
    },
    Builtin {
        family: "Linear algebra and calculus",
        name: "A matrix acting on the plane",
        about: "The grid, the two basis vectors and the unit square all moved by one matrix; the area stays 1.",
        deck: include_str!(
            "../library/linear-algebra-and-calculus/a-matrix-acting-on-the-plane.suit.json"
        ),
        picture: include_bytes!(
            "../library/linear-algebra-and-calculus/a-matrix-acting-on-the-plane.png"
        ),
    },
    Builtin {
        family: "Linear algebra and calculus",
        name: "Eigenvectors keep their line",
        about: "Under a matrix most vectors turn; an eigenvector only stretches, staying on its own line.",
        deck: include_str!(
            "../library/linear-algebra-and-calculus/eigenvectors-keep-their-line.suit.json"
        ),
        picture: include_bytes!(
            "../library/linear-algebra-and-calculus/eigenvectors-keep-their-line.png"
        ),
    },
    Builtin {
        family: "Linear algebra and calculus",
        name: "Adding vectors",
        about: "Two vectors added head to tail: the second starts where the first ends, and the sum joins the two ends.",
        deck: include_str!("../library/linear-algebra-and-calculus/adding-vectors.suit.json"),
        picture: include_bytes!("../library/linear-algebra-and-calculus/adding-vectors.png"),
    },
    Builtin {
        family: "Linear algebra and calculus",
        name: "Riemann sums get finer",
        about: "Rectangles under a graph, halved in width again and again until they fill the area under it.",
        deck: include_str!(
            "../library/linear-algebra-and-calculus/riemann-sums-get-finer.suit.json"
        ),
        picture: include_bytes!(
            "../library/linear-algebra-and-calculus/riemann-sums-get-finer.png"
        ),
    },
    Builtin {
        family: "Linear algebra and calculus",
        name: "The derivative as a slope",
        about: "A tangent sliding along a graph while its slope, the derivative, is read off beside it.",
        deck: include_str!(
            "../library/linear-algebra-and-calculus/the-derivative-as-a-slope.suit.json"
        ),
        picture: include_bytes!(
            "../library/linear-algebra-and-calculus/the-derivative-as-a-slope.png"
        ),
    },
    Builtin {
        family: "Geometry and statistics",
        name: "Pythagoras: squares on the sides",
        about: "A right triangle with a square on each side: the two smaller squares together are as large as the third.",
        deck: include_str!(
            "../library/geometry-and-statistics/pythagoras-squares-on-the-sides.suit.json"
        ),
        picture: include_bytes!(
            "../library/geometry-and-statistics/pythagoras-squares-on-the-sides.png"
        ),
    },
    Builtin {
        family: "Geometry and statistics",
        name: "Unrolling a circle",
        about: "A circle's edge rolled out flat beside it: as long as 2π radii, a little over six.",
        deck: include_str!("../library/geometry-and-statistics/unrolling-a-circle.suit.json"),
        picture: include_bytes!("../library/geometry-and-statistics/unrolling-a-circle.png"),
    },
    Builtin {
        family: "Geometry and statistics",
        name: "Comparing two weeks",
        about: "A bar chart of one week's numbers that turns into the next week's, so the change is seen.",
        deck: include_str!("../library/geometry-and-statistics/comparing-two-weeks.suit.json"),
        picture: include_bytes!("../library/geometry-and-statistics/comparing-two-weeks.png"),
    },
    Builtin {
        family: "Geometry and statistics",
        name: "Within one standard deviation",
        about: "The bell curve of the normal distribution, and the area within one standard deviation of the mean: about 68 %.",
        deck: include_str!(
            "../library/geometry-and-statistics/within-one-standard-deviation.suit.json"
        ),
        picture: include_bytes!(
            "../library/geometry-and-statistics/within-one-standard-deviation.png"
        ),
    },
    Builtin {
        family: "Geometry and statistics",
        name: "A scatter plot and its line",
        about: "Measured points on a pair of axes, and the straight line that best fits them.",
        deck: include_str!(
            "../library/geometry-and-statistics/a-scatter-plot-and-its-line.suit.json"
        ),
        picture: include_bytes!(
            "../library/geometry-and-statistics/a-scatter-plot-and-its-line.png"
        ),
    },
    Builtin {
        family: "Lectures",
        name: "Lecture",
        about: "A lecture to fill in: a title, what is coming, a definition, an example, and a summary.",
        deck: include_str!("../library/lectures/lecture.suit.json"),
        picture: include_bytes!("../library/lectures/lecture.png"),
    },
    Builtin {
        family: "Programming",
        name: "Algorithm walkthrough",
        about: "A deck for one algorithm: the problem on an example, the code, a run traced line by line, and its cost.",
        deck: include_str!("../library/programming/algorithm-walkthrough.suit.json"),
        picture: include_bytes!("../library/programming/algorithm-walkthrough.png"),
    },
    Builtin {
        family: "Functions and mappings",
        name: "Studying a function",
        about: "A deck about one function: its rule, a table of values, its graph, and what moving the graph does to the rule.",
        deck: include_str!("../library/functions-and-mappings/studying-a-function.suit.json"),
        picture: include_bytes!("../library/functions-and-mappings/studying-a-function.png"),
    },
    Builtin {
        family: "Linear algebra and calculus",
        name: "A linear map",
        about: "A deck about one matrix: the matrix, where it sends the basis vectors, what it does to the whole plane, and its determinant.",
        deck: include_str!("../library/linear-algebra-and-calculus/a-linear-map.suit.json"),
        picture: include_bytes!("../library/linear-algebra-and-calculus/a-linear-map.png"),
    },
];
