//! What an object's own text says about its parts.
//!
//! How many letters a formula has is only known once LaTeX has set it. But some of Suit's
//! objects are made from a list of what is to be in them, and that says it: a mapping of
//! "1, 2" has two elements in its first set. Knowing so, the checker can tell that such an
//! object is wholly on the slide when each of its parts has been brought in, and that
//! there is no third element. It has to be what `maths.py` makes of the same text.
//!
//! Objects with an outline of their own beside their parts, such as a tree with its edges,
//! are left out: with every node of it on the slide, the edges are still missing.

use std::collections::BTreeSet;

use suit_core::{Arg, Args, Expr};

use crate::env::Shape;

/// The shape of what `ctor` makes of `args`.
pub(crate) fn made_of(ctor: &str, args: &Args) -> Shape {
    let text = |name: &str| match args.iter().find(|(given, _)| &**given == name) {
        None => Some(""),
        Some((_, Arg::Expr(Expr::Str(text)))) => Some(text.as_str()),
        Some(_) => None,
    };
    let known = match ctor {
        "Mapping" => mapping(&text),
        "Cells" => text("values").map(cells),
        "AxisLabels" => Some(several(2)),
        _ => None,
    };
    known.unwrap_or(Shape::Opaque)
}

/// This many parts, of which nothing more is known.
fn several(count: usize) -> Shape {
    Shape::Made(vec![Shape::Opaque; count])
}

/// The entries of a row written as one line: separated by `&`, `|` or `,`, else by spaces.
fn entries(row: &str) -> Vec<&str> {
    match ['&', '|', ',']
        .into_iter()
        .find(|&apart| row.contains(apart))
    {
        Some(apart) => row.split(apart).map(str::trim).collect(),
        None => row.split_whitespace().collect(),
    }
}

/// Two sets, each an oval and its elements, and an arrow for every pair whose ends are
/// elements of them.
fn mapping<'a>(text: &impl Fn(&str) -> Option<&'a str>) -> Option<Shape> {
    let elements = |text: &'a str| {
        let mut names = entries(text);
        names.retain(|name| !name.is_empty());
        if names.is_empty() {
            names.push(" ");
        }
        names
    };
    let (domain, codomain) = (elements(text("domain")?), elements(text("codomain")?));
    let from: BTreeSet<&str> = domain.iter().copied().collect();
    let to: BTreeSet<&str> = codomain.iter().copied().collect();
    let arrows = text("pairs")?
        .split(['\n', ','])
        .filter_map(|pair| pair.split_once('-'))
        .filter(|(start, end)| from.contains(start.trim()) && to.contains(end.trim()))
        .count();
    Some(Shape::Made(vec![
        several(1 + domain.len()),
        several(1 + codomain.len()),
        several(arrows),
    ]))
}

/// Boxes, each with its value in it, or with nothing.
fn cells(values: &str) -> Shape {
    let mut values = entries(values);
    if values.is_empty() {
        values.push("");
    }
    let cell = |value: &str| match value {
        "" => Shape::Made(vec![Shape::Opaque, several(0)]),
        _ => several(2),
    };
    Shape::Made(values.into_iter().map(cell).collect())
}
