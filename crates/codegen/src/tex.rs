//! Line breaks in LaTeX. In a LaTeX text or a formula, Enter starts a new line on the slide,
//! as it does in a plain text. LaTeX itself takes a line break in its source for a space,
//! so each one is written as LaTeX's own, `\\`, where it is not one already.

use std::borrow::Cow;

/// `source` with each line break it has written as a LaTeX line break, `\\`, where LaTeX
/// would not break there of itself. Left as they are:
///
/// - a line that already ends with `\\` (or `\\[2pt]`),
/// - a line that ends by opening an environment, `\begin{cases}`, and one that closes one,
///   `\end{cases}`, whose rows already say where they break,
/// - blank lines at the start and the end.
///
/// A blank line in between stays as an empty line on the slide.
pub fn line_breaks(source: &str) -> Cow<'_, str> {
    if !source.contains('\n') {
        return Cow::Borrowed(source);
    }
    let lines: Vec<&str> = source
        .split('\n')
        .map(|line| line.strip_suffix('\r').unwrap_or(line))
        .collect();
    let blank = |line: &&str| line.trim().is_empty();
    let (Some(first), Some(last)) = (
        lines.iter().position(|line| !blank(line)),
        lines.iter().rposition(|line| !blank(line)),
    ) else {
        return Cow::Borrowed(source);
    };
    let lines = &lines[first..=last];
    let mut out = String::with_capacity(source.len() + 4 * lines.len());
    for (index, line) in lines.iter().enumerate() {
        // An empty line needs something on it for LaTeX to end it.
        match blank(line) {
            true => out.push_str("\\mbox{}"),
            false => out.push_str(line),
        }
        let Some(next) = lines.get(index + 1) else {
            break;
        };
        let line = line.trim_end();
        if !ends_a_row(line) && !opens(line) && !next.trim_start().starts_with("\\end{") {
            out.push_str(" \\\\");
        }
        out.push('\n');
    }
    Cow::Owned(out)
}

/// Whether `line` ends with a LaTeX line break: `\\`, or `\\[2pt]` with its spacing.
fn ends_a_row(line: &str) -> bool {
    let line = match line.strip_suffix(']') {
        Some(rest) => match rest.rfind('[') {
            Some(open) => &line[..open],
            None => line,
        },
        None => line,
    };
    line.ends_with("\\\\")
}

/// Whether `line` ends by opening an environment: `\begin{name}`, and after it at most
/// what the environment is given, in braces or brackets, as in `\begin{array}{cc}`.
fn opens(line: &str) -> bool {
    let Some(at) = line.rfind("\\begin{") else {
        return false;
    };
    let rest = &line[at + "\\begin".len()..];
    let mut chars = rest.chars().peekable();
    while let Some(open) = chars.next() {
        let close = match open {
            '{' => '}',
            '[' => ']',
            _ => return false,
        };
        if !chars.by_ref().any(|c| c == close) {
            return false;
        }
        while chars.next_if(|c| c.is_whitespace()).is_some() {}
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_line_break_becomes_a_latex_one() {
        assert_eq!(line_breaks("one line"), "one line");
        assert_eq!(line_breaks("one\ntwo"), "one \\\\\ntwo");
        assert_eq!(line_breaks("a\nb\nc"), "a \\\\\nb \\\\\nc");
        assert_eq!(line_breaks("one\r\ntwo"), "one \\\\\ntwo");
    }

    #[test]
    fn an_empty_line_stays_one() {
        assert_eq!(line_breaks("one\n\ntwo"), "one \\\\\n\\mbox{} \\\\\ntwo");
        assert_eq!(line_breaks("one\n   \ntwo"), "one \\\\\n\\mbox{} \\\\\ntwo");
    }

    #[test]
    fn blank_lines_at_either_end_are_dropped() {
        assert_eq!(line_breaks("\none\ntwo\n"), "one \\\\\ntwo");
        assert_eq!(line_breaks("\n\n"), "\n\n");
    }

    #[test]
    fn what_already_breaks_is_left_alone() {
        assert_eq!(line_breaks("a \\\\\nb"), "a \\\\\nb");
        assert_eq!(line_breaks("a \\\\[4pt]  \nb"), "a \\\\[4pt]  \nb");
        // A matrix written over several lines keeps its rows.
        let matrix = "\\begin{pmatrix}\n a & b \\\\\n c & d\n\\end{pmatrix}";
        assert_eq!(line_breaks(matrix), matrix);
        let cases = "f(x) = \\begin{cases}\n0 & x < 0 \\\\\nx & x \\ge 0\n\\end{cases}";
        assert_eq!(line_breaks(cases), cases);
        let array = "\\begin{array}{cc}\n1 & 2\n\\end{array}";
        assert_eq!(line_breaks(array), array);
    }

    #[test]
    fn a_line_that_only_mentions_an_environment_still_breaks() {
        assert_eq!(
            line_breaks("\\begin{cases} 0 \\end{cases}\nnext"),
            "\\begin{cases} 0 \\end{cases} \\\\\nnext"
        );
    }
}
