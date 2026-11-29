//! New files from the Files sidebar: a name typed in the filter becomes a
//! Markdown file in the served folder, opened in the editor (`POST
//! /__mdv/new`). Only Markdown files, only inside the served folder, never
//! replacing one that exists.

use std::path::{Path, PathBuf};

use crate::platform::Canonical as _;

/// Where a new file named `typed` (a `/`-separated path relative to `root`)
/// would go, or why it can't. Without an extension it gets `.md`.
pub fn plan(root: &Path, typed: &str) -> Result<PathBuf, String> {
    let rel = typed.trim().replace('\\', "/");
    let rel = rel.trim_start_matches('/');
    if rel.is_empty() {
        return Err("type a name for the new file".into());
    }
    let mut parts: Vec<String> = Vec::new();
    for part in rel.split('/') {
        let part = part.trim();
        if part.is_empty() || part == "." || part == ".." {
            return Err(format!("{typed:?} isn't a path inside this folder"));
        }
        if part.starts_with('.') {
            return Err("names starting with \".\" are hidden; pick another".into());
        }
        // Characters some systems don't allow in names.
        if part
            .chars()
            .any(|c| c.is_control() || "<>:\"|?*".contains(c))
        {
            return Err(format!("{part:?} has a character file names can't have"));
        }
        parts.push(part.to_string());
    }
    let last = parts.last_mut().expect("at least one part");
    if Path::new(last.as_str()).extension().is_none() {
        last.push_str(".md");
    } else if !crate::docs::is_markdown(Path::new(last.as_str())) {
        return Err("new files are Markdown (.md)".into());
    }
    let path = parts
        .iter()
        .fold(root.to_path_buf(), |p, part| p.join(part));
    // The nearest folder that exists must be inside the root (a symlinked
    // folder could point anywhere).
    let mut existing = path.parent();
    while let Some(dir) = existing {
        if dir.exists() {
            break;
        }
        existing = dir.parent();
    }
    let inside = existing
        .and_then(|d| d.canonical().ok())
        .is_some_and(|d| d.starts_with(root));
    if !inside {
        return Err(format!("{typed:?} isn't inside this folder"));
    }
    Ok(path)
}

/// Create the file `plan` chose, with its name as the heading, and any
/// folders it's in. `Ok(false)` if it was already there (it's left as is).
pub fn create(path: &Path) -> std::io::Result<bool> {
    if path.exists() {
        return Ok(false);
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let title = path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    use std::io::Write as _;
    // create_new: never replace a file that appeared in the meantime.
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
    {
        Ok(mut f) => {
            writeln!(f, "# {title}\n")?;
            Ok(true)
        }
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_markdown_files_inside_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().canonical().unwrap();
        std::fs::create_dir(root.join("docs")).unwrap();
        assert_eq!(plan(&root, "ideas").unwrap(), root.join("ideas.md"));
        assert_eq!(
            plan(&root, "/docs/Meeting notes.markdown").unwrap(),
            root.join("docs").join("Meeting notes.markdown")
        );
        assert_eq!(
            plan(&root, "new/deeper/a").unwrap(),
            root.join("new").join("deeper").join("a.md"),
            "folders that don't exist yet are fine"
        );
        for bad in [
            "",
            "../x",
            "docs/../../x",
            ".hidden",
            "docs/.git/x",
            "a:b",
            "x.txt",
            "a//b",
        ] {
            assert!(plan(&root, bad).is_err(), "{bad:?}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn refuses_symlinks_out_of_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let outside = tempfile::tempdir().unwrap();
        let root = dir.path().canonical().unwrap();
        std::os::unix::fs::symlink(outside.path(), root.join("out")).unwrap();
        assert!(plan(&root, "out/x").is_err());
        assert!(plan(&root, "out/new/x").is_err());
    }

    #[test]
    fn creates_once_with_a_heading() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a").join("Plan.md");
        assert!(create(&path).unwrap());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "# Plan\n\n");
        std::fs::write(&path, "kept").unwrap();
        assert!(!create(&path).unwrap(), "already there");
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "kept");
    }
}
