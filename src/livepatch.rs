//! What live pages are sent when a document changes. Each rendered version
//! has a fingerprint (`Rendered::id`); a page says which version it shows
//! when it connects, and from then on gets only the blocks that changed
//! (`Patch`), not the whole page: on a big document that's kilobytes
//! instead of megabytes, and the browser parses only what's new.

use serde::Serialize;

/// One rendered version of a document.
#[derive(Debug)]
pub struct Rendered {
    pub html: String,
    /// Fingerprint of `html`.
    pub id: String,
    /// How to get here from the version before, if that's a change of some
    /// blocks (`None` for the first version, or when blocks can't be
    /// matched up, e.g. loose text at the top level).
    pub patch: Option<Patch>,
}

impl Rendered {
    pub fn first(html: String) -> Self {
        Self {
            id: fingerprint(&html),
            html,
            patch: None,
        }
    }

    /// The version after `before`.
    pub fn next(before: &Rendered, html: String) -> Self {
        let patch = diff(&before.html, &html).map(|p| Patch {
            from: before.id.clone(),
            ..p
        });
        Self {
            id: fingerprint(&html),
            html,
            patch,
        }
    }
}

/// Replace `removed` top-level blocks from `start` (of the `before` blocks
/// the page has) with `html`, and move the source lines of the blocks after
/// them by `shift`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Patch {
    pub from: String,
    pub start: usize,
    pub removed: usize,
    pub before: usize,
    pub shift: i64,
    pub html: String,
}

fn fingerprint(html: &str) -> String {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    html.hash(&mut h);
    format!("{:016x}{:x}", h.finish(), html.len())
}

/// The top-level elements, or `None` if there's loose text at the top level
/// (pages count elements only, so indexes wouldn't match). Comments are
/// skipped: pages don't show them.
fn elements(html: &str) -> Option<Vec<&str>> {
    let mut out = Vec::new();
    for block in crate::diffview::blocks(html) {
        if block.starts_with("<!--") {
            continue;
        }
        if !block.starts_with('<') {
            if block.trim().is_empty() {
                continue;
            }
            return None;
        }
        out.push(block);
    }
    Some(out)
}

/// The first source line in a block (`data-sourcepos="12:1-…"`).
fn first_line(block: &str) -> Option<i64> {
    let at = block.find(SOURCEPOS)? + SOURCEPOS.len();
    let rest = &block[at..];
    rest[..rest.find(':')?].parse().ok()
}

const SOURCEPOS: &str = "data-sourcepos=\"";

/// `block` with every source position moved down `delta` lines.
pub fn shift_lines(block: &str, delta: i64) -> String {
    if delta == 0 {
        return block.to_string();
    }
    let mut out = String::with_capacity(block.len() + 16);
    let mut rest = block;
    while let Some(at) = rest.find(SOURCEPOS) {
        let start = at + SOURCEPOS.len();
        out.push_str(&rest[..start]);
        let Some(end) = rest[start..].find('"').map(|e| start + e) else {
            break;
        };
        let value = &rest[start..end];
        // `l1:c1-l2:c2`
        let shifted = value.split_once('-').and_then(|(a, b)| {
            let line = |p: &str| -> Option<String> {
                let (l, c) = p.split_once(':')?;
                Some(format!("{}:{c}", l.parse::<i64>().ok()? + delta))
            };
            Some(format!("{}-{}", line(a)?, line(b)?))
        });
        out.push_str(shifted.as_deref().unwrap_or(value));
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

/// The change from `old` to `new`: blocks matched from both ends, those
/// after the change allowed to have moved by a number of lines (all by the
/// same number, as an edit above them shifts them).
pub fn diff(old: &str, new: &str) -> Option<Patch> {
    let a = elements(old)?;
    let b = elements(new)?;
    let (na, nb) = (a.len(), b.len());
    let mut head = 0;
    while head < na && head < nb && a[head] == b[head] {
        head += 1;
    }
    let shift = match (a.last(), b.last()) {
        (Some(x), Some(y)) => match (first_line(x), first_line(y)) {
            (Some(l1), Some(l2)) => l2 - l1,
            _ => 0,
        },
        _ => 0,
    };
    let mut tail = 0;
    while tail < na - head
        && tail < nb - head
        && shift_lines(a[na - 1 - tail], shift) == b[nb - 1 - tail]
    {
        tail += 1;
    }
    Some(Patch {
        from: String::new(),
        start: head,
        removed: na - head - tail,
        before: na,
        shift: if tail > 0 { shift } else { 0 },
        html: b[head..nb - tail].join("\n"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(line: u32, text: &str) -> String {
        format!(
            "<p data-sourcepos=\"{line}:1-{line}:{}\">{text}</p>\n",
            text.len()
        )
    }

    #[test]
    fn shifts_positions() {
        assert_eq!(
            shift_lines(
                "<ul data-sourcepos=\"3:1-4:5\"><li data-sourcepos=\"3:1-3:5\">x</li></ul>",
                2
            ),
            "<ul data-sourcepos=\"5:1-6:5\"><li data-sourcepos=\"5:1-5:5\">x</li></ul>"
        );
    }

    #[test]
    fn patches_only_what_changed() {
        let old = [p(1, "a"), p(3, "b"), p(5, "c"), p(7, "d")].concat();
        // "b" edited into two paragraphs: "c" and "d" move down two lines.
        let new = [p(1, "a"), p(3, "b1"), p(5, "b2"), p(7, "c"), p(9, "d")].concat();
        let patch = diff(&old, &new).unwrap();
        assert_eq!(
            (patch.start, patch.removed, patch.before, patch.shift),
            (1, 1, 4, 2)
        );
        assert_eq!(patch.html, [p(3, "b1"), p(5, "b2")].concat().trim_end());
        // Nothing changed but positions: no blocks, just the move.
        let moved = [p(2, "a"), p(4, "b")].concat();
        let patch = diff(&[p(1, "a"), p(3, "b")].concat(), &moved).unwrap();
        assert_eq!(
            (patch.start, patch.removed, patch.shift, patch.html.as_str()),
            (0, 0, 1, "")
        );
        // Loose text at the top level: no patch, the page gets it all.
        assert_eq!(diff("<p>a</p>\ntext", "<p>b</p>\ntext"), None);
    }

    #[test]
    fn versions_chain() {
        let one = Rendered::first(p(1, "a"));
        let two = Rendered::next(&one, [p(1, "a"), p(3, "b")].concat());
        let patch = two.patch.as_ref().unwrap();
        assert_eq!(patch.from, one.id);
        assert_ne!(one.id, two.id);
        assert_eq!((patch.start, patch.removed), (1, 0));
    }
}
