//! YAML front matter, shown as a table the way GitHub does: keys across
//! the top, values underneath, nested maps and lists as nested tables.

use yaml_rust2::{Yaml, YamlLoader};

use crate::render::escape_text;

/// The front matter's YAML and the line its closing `---` is on, if the
/// document starts with front matter.
pub fn extract(markdown: &str) -> Option<(&str, usize)> {
    let body = markdown
        .strip_prefix("---\n")
        .or_else(|| markdown.strip_prefix("---\r\n"))?;
    let mut offset = 0;
    for (i, line) in body.split_inclusive('\n').enumerate() {
        let trimmed = line.trim_end_matches(['\n', '\r']);
        if trimmed == "---" || trimmed == "..." {
            return Some((&body[..offset], i + 2));
        }
        offset += line.len();
    }
    None
}

/// The front matter's `title:`, if it has one (a string or number, on one
/// line, of a sensible length).
pub fn title(markdown: &str) -> Option<String> {
    let (yaml, _) = extract(markdown)?;
    let text = string_value(yaml, "title")?;
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    (!text.is_empty() && text.chars().count() <= 200).then_some(text)
}

/// A top-level key's value (any case), if it's a string or number.
fn string_value(yaml: &str, key: &str) -> Option<String> {
    let doc = YamlLoader::load_from_str(yaml).ok()?.into_iter().next()?;
    let Yaml::Hash(map) = doc else { return None };
    let value = map.iter().find_map(|(k, v)| match k {
        Yaml::String(k) if k.eq_ignore_ascii_case(key) => Some(v),
        _ => None,
    })?;
    match value {
        Yaml::String(s) | Yaml::Real(s) => Some(s.clone()),
        Yaml::Integer(i) => Some(i.to_string()),
        _ => None,
    }
}

/// The slide transitions a deck can ask for with `transition:`.
pub const TRANSITIONS: &[&str] = &["fade", "slide", "zoom", "none"];

/// The front matter's `transition:` for presentation mode, if it names
/// one of TRANSITIONS.
pub fn transition(yaml: &str) -> Option<&'static str> {
    let value = string_value(yaml, "transition")?;
    let value = value.trim();
    TRANSITIONS
        .iter()
        .copied()
        .find(|t| t.eq_ignore_ascii_case(value))
}

/// The front matter's block in the page: the table (if `show`), carrying
/// the deck's `data-mdv-transition` for ui.js. Hidden front matter with a
/// transition still leaves an empty, hidden block to carry it, so it
/// follows live updates like any other block.
pub fn block(yaml: &str, end_line: usize, sourcepos: bool, show: bool) -> String {
    let mut html = if show {
        table(yaml, end_line, sourcepos)
    } else {
        String::new()
    };
    if let Some(t) = transition(yaml) {
        let attr = format!("data-mdv-transition=\"{t}\" ");
        if html.is_empty() {
            let pos = if sourcepos {
                format!(" data-sourcepos=\"1:1-{end_line}:3\"")
            } else {
                String::new()
            };
            html = format!("<div class=\"mdv-front-matter\" hidden{pos}></div>\n");
        }
        // Every block starts `<div class=…`.
        html.insert_str("<div ".len(), &attr);
    }
    html
}

/// `title` for a Markdown file, reading only its start, and remembered
/// until the file changes (file lists ask for many at once).
pub fn file_title(path: &std::path::Path) -> Option<String> {
    use std::collections::HashMap;
    use std::io::Read;
    use std::sync::{Mutex, OnceLock};
    type Key = (std::time::SystemTime, u64);
    type Cache = Mutex<HashMap<std::path::PathBuf, (Key, Option<String>)>>;
    static CACHE: OnceLock<Cache> = OnceLock::new();
    if !crate::docs::is_markdown(path) {
        return None;
    }
    let meta = std::fs::metadata(path).ok()?;
    let key = (meta.modified().ok()?, meta.len());
    let cache = CACHE.get_or_init(Default::default);
    if let Some((k, title)) = cache.lock().unwrap().get(path)
        && *k == key
    {
        return title.clone();
    }
    let mut head = Vec::new();
    std::fs::File::open(path)
        .ok()?
        .take(64 * 1024)
        .read_to_end(&mut head)
        .ok()?;
    let title = title(&String::from_utf8_lossy(&head));
    let mut cache = cache.lock().unwrap();
    if cache.len() > 20_000 {
        cache.clear();
    }
    cache.insert(path.to_path_buf(), (key, title.clone()));
    title
}

/// GitHub-style table for the front matter, tagged with its source lines
/// (so click-to-source works on it). Invalid YAML is shown as-is.
pub fn table(yaml: &str, end_line: usize, sourcepos: bool) -> String {
    let pos = if sourcepos {
        format!(" data-sourcepos=\"1:1-{end_line}:3\"")
    } else {
        String::new()
    };
    match YamlLoader::load_from_str(yaml) {
        Ok(docs) => match docs.first() {
            None => String::new(),
            Some(doc @ Yaml::Hash(_)) => {
                format!(
                    "<div class=\"mdv-front-matter\" {pos}>{}</div>\n",
                    value_html(doc)
                )
            }
            Some(other) => format!(
                "<div class=\"mdv-front-matter\" {pos}><table><tbody><tr><td>{}</td></tr></tbody></table></div>\n",
                value_html(other)
            ),
        },
        Err(e) => format!(
            "<div class=\"mdv-front-matter mdv-front-matter-error\" {pos} \
             title=\"{}\"><pre><code>{}</code></pre></div>\n",
            crate::render::escape_attr(&format!("Invalid YAML front matter: {e}")),
            escape_text(yaml)
        ),
    }
}

fn value_html(value: &Yaml) -> String {
    match value {
        Yaml::Hash(map) => {
            let mut head = String::new();
            let mut row = String::new();
            for (k, v) in map {
                head.push_str(&format!("<th>{}</th>", scalar(k)));
                let tags = k
                    .as_str()
                    .filter(|k| crate::tags::is_tags_key(k))
                    .map(|_| crate::tags::front_matter_tags(v))
                    .filter(|t| !t.is_empty());
                match tags {
                    // Tags as chips, like the text's #tags.
                    Some(tags) => {
                        let chips: Vec<String> =
                            tags.iter().map(|t| crate::tags::chip(t)).collect();
                        row.push_str(&format!("<td class=\"mdv-tags\">{}</td>", chips.join(" ")));
                    }
                    None => row.push_str(&format!("<td>{}</td>", value_html(v))),
                }
            }
            format!("<table><thead><tr>{head}</tr></thead><tbody><tr>{row}</tr></tbody></table>")
        }
        Yaml::Array(items) => {
            let cells: String = items
                .iter()
                .map(|v| format!("<td>{}</td>", value_html(v)))
                .collect();
            format!("<table><tbody><tr>{cells}</tr></tbody></table>")
        }
        other => format!("<div>{}</div>", scalar(other)),
    }
}

fn scalar(value: &Yaml) -> String {
    let text = match value {
        Yaml::String(s) | Yaml::Real(s) => s.clone(),
        Yaml::Integer(i) => i.to_string(),
        Yaml::Boolean(b) => b.to_string(),
        Yaml::Null | Yaml::BadValue => String::new(),
        Yaml::Alias(_) | Yaml::Hash(_) | Yaml::Array(_) => String::new(),
    };
    escape_text(&text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_front_matter() {
        let md = "---\ntitle: X\ntags: [a, b]\n---\n# Body\n";
        let (yaml, end) = extract(md).unwrap();
        assert_eq!(yaml, "title: X\ntags: [a, b]\n");
        assert_eq!(end, 4);
        assert!(extract("# No front matter\n---\n").is_none());
        assert!(extract("---\nnever closed\n").is_none());
    }

    #[test]
    fn renders_like_github() {
        let html = table(
            "title: A <b>\ntags: [x, y]\nmeta:\n  draft: true\n",
            6,
            true,
        );
        assert!(html.contains("data-sourcepos=\"1:1-6:3\""));
        assert!(
            html.contains("<th>title</th><th>tags</th><th>meta</th>"),
            "{html}"
        );
        assert!(html.contains("<div>A &lt;b&gt;</div>"), "escaped: {html}");
        // Tags are chips; other lists stay nested tables.
        assert!(
            html.contains("<td class=\"mdv-tags\"><a class=\"mdv-tag\" data-mdv-tag=\"x\">#x</a> <a class=\"mdv-tag\""),
            "{html}"
        );
        assert!(html.contains("<th>draft</th>") && html.contains("<div>true</div>"));
    }

    #[test]
    fn invalid_yaml_is_shown_raw() {
        let html = table("title: [unclosed\n", 3, false);
        assert!(html.contains("mdv-front-matter-error"));
        assert!(html.contains("title: [unclosed"));
    }

    #[test]
    fn transitions() {
        let shown = block("title: X\ntransition: Slide\n", 4, true, true);
        assert!(
            shown.starts_with("<div data-mdv-transition=\"slide\" class=\"mdv-front-matter\""),
            "{shown}"
        );
        assert!(shown.contains("<th>transition</th>"), "{shown}");
        let hidden = block("transition: zoom\n", 3, true, false);
        assert_eq!(
            hidden,
            "<div data-mdv-transition=\"zoom\" class=\"mdv-front-matter\" hidden \
             data-sourcepos=\"1:1-3:3\"></div>\n"
        );
        assert_eq!(block("title: X\n", 3, false, false), "");
        assert_eq!(transition("transition: spin\n"), None);
        assert_eq!(transition("transition: [fade]\n"), None);
        assert_eq!(transition("Transition: none\n"), Some("none"));
        let plain = block("title: X\n", 3, false, true);
        assert!(!plain.contains("data-mdv-transition"), "{plain}");
    }

    #[test]
    fn titles() {
        assert_eq!(
            title("---\ntitle: My  Notes\ntags: [a]\n---\n# X\n").as_deref(),
            Some("My Notes")
        );
        assert_eq!(title("---\nTitle: 2026\n---\n").as_deref(), Some("2026"));
        assert_eq!(title("---\ntitle: [a, b]\n---\n"), None);
        assert_eq!(title("---\ntitle: ''\n---\n"), None);
        assert_eq!(title("# No front matter\n"), None);
        let dir = tempfile::tempdir().unwrap();
        let md = dir.path().join("a.md");
        std::fs::write(&md, "---\ntitle: First\n---\n").unwrap();
        assert_eq!(file_title(&md).as_deref(), Some("First"));
        std::fs::write(&md, "---\ntitle: Second one\n---\n").unwrap();
        assert_eq!(file_title(&md).as_deref(), Some("Second one"), "changed");
        let csv = dir.path().join("a.csv");
        std::fs::write(&csv, "---\ntitle: x\n---\n").unwrap();
        assert_eq!(file_title(&csv), None);
    }
}
