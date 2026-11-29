//! Windows integration: `--install-explorer` / `--uninstall-explorer`.
//!
//! For the current user only (under `HKEY_CURRENT_USER\Software\Classes`,
//! no administrator needed): a "Markdown Viewer" program that Explorer
//! offers under Open With for Markdown, CSV and TSV files, and that can be
//! made their default. Each file opens with `markdown-viewer FILE`, in a
//! native window or the browser as the settings say.
//!
//! `MARKDOWN_VIEWER_REGISTRY_ROOT` puts the keys elsewhere under
//! `HKEY_CURRENT_USER` (the tests use it, so they never touch the real
//! file associations).

use anyhow::{Context, Result};
use winreg::RegKey;
use winreg::enums::HKEY_CURRENT_USER;

const PROG_ID: &str = "MarkdownViewer.Document";
const APP: &str = "markdown-viewer.exe";

/// The file types: Markdown's extensions, and CSV and TSV tables.
fn extensions() -> Vec<String> {
    crate::docs::MARKDOWN_EXTENSIONS
        .iter()
        .chain(&["csv", "tsv"])
        .map(|e| format!(".{e}"))
        .collect()
}

fn classes() -> String {
    std::env::var("MARKDOWN_VIEWER_REGISTRY_ROOT")
        .unwrap_or_else(|_| r"Software\Classes".to_string())
}

pub fn install() -> Result<()> {
    let exe = std::env::current_exe().context("can't find this program")?;
    let exe = crate::platform::Canonical::canonical(exe.as_path()).unwrap_or(exe);
    let command = format!("\"{}\" \"%1\"", exe.display());
    let icon = format!("\"{}\",0", exe.display());
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let classes = classes();

    // The document type the extensions point at.
    let (prog, _) = user.create_subkey(format!(r"{classes}\{PROG_ID}"))?;
    prog.set_value("", &"Markdown document")?;
    prog.create_subkey("DefaultIcon")?.0.set_value("", &icon)?;
    prog.create_subkey(r"shell\open\command")?
        .0
        .set_value("", &command)?;

    // The program, as Open With lists it.
    let (app, _) = user.create_subkey(format!(r"{classes}\Applications\{APP}"))?;
    app.set_value("FriendlyAppName", &"Markdown Viewer")?;
    app.create_subkey(r"shell\open\command")?
        .0
        .set_value("", &command)?;
    let (types, _) = app.create_subkey("SupportedTypes")?;
    for ext in extensions() {
        types.set_value(&ext, &"")?;
        // Offered (not made the default) for each extension.
        user.create_subkey(format!(r"{classes}\{ext}\OpenWithProgids"))?
            .0
            .set_value(PROG_ID, &"")?;
    }
    refresh_explorer();
    println!("Added Markdown Viewer to Open With for Markdown, CSV and TSV files.");
    println!("To make it the default, right-click a .md file > Open with > Choose another app.");
    Ok(())
}

pub fn uninstall() -> Result<()> {
    let user = RegKey::predef(HKEY_CURRENT_USER);
    let classes = classes();
    let _ = user.delete_subkey_all(format!(r"{classes}\{PROG_ID}"));
    let _ = user.delete_subkey_all(format!(r"{classes}\Applications\{APP}"));
    for ext in extensions() {
        if let Ok(key) = user.open_subkey_with_flags(
            format!(r"{classes}\{ext}\OpenWithProgids"),
            winreg::enums::KEY_ALL_ACCESS,
        ) {
            let _ = key.delete_value(PROG_ID);
        }
    }
    refresh_explorer();
    println!("Removed Markdown Viewer from Open With.");
    Ok(())
}

/// Tell Explorer the associations changed.
fn refresh_explorer() {
    use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};
    // SAFETY: a notification with no items.
    unsafe {
        SHChangeNotify(
            SHCNE_ASSOCCHANGED as i32,
            SHCNF_IDLIST,
            std::ptr::null(),
            std::ptr::null(),
        )
    };
}
