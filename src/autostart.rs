//! `--install-tray` / `--uninstall-tray`: start `markdown-viewer --tray` at
//! login, for the current user, and now.
//!
//! - macOS: a LaunchAgent (`~/Library/LaunchAgents`), loaded with
//!   `launchctl`.
//! - Windows: the `Run` key under `HKEY_CURRENT_USER`.
//! - Linux: an autostart entry (`~/.config/autostart`).
//!
//! Tests set `MARKDOWN_VIEWER_AUTOSTART` to a folder (macOS, Linux) or a
//! registry key under `HKEY_CURRENT_USER` (Windows): the entry goes there
//! and nothing is started or loaded.

use std::path::Path;
#[cfg(not(windows))]
use std::path::PathBuf;
use std::process::Command;

#[cfg(not(windows))]
use anyhow::Context;
use anyhow::Result;

/// Where tests put the entry instead (and then nothing is started).
fn test_place() -> Option<String> {
    std::env::var("MARKDOWN_VIEWER_AUTOSTART")
        .ok()
        .filter(|s| !s.is_empty())
}

/// Start the tray now, as login will.
fn start_now(exe: &Path) {
    let mut cmd = Command::new(exe);
    cmd.arg("--tray")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null());
    crate::platform::detach(&mut cmd);
    let _ = cmd.spawn();
}

#[cfg(target_os = "macos")]
const LABEL: &str = "io.github.mdellavo.markdown-viewer.tray";

#[cfg(target_os = "macos")]
fn agent_path() -> Result<PathBuf> {
    let dir = match test_place() {
        Some(dir) => PathBuf::from(dir),
        None => crate::platform::home()
            .context("can't find your home folder")?
            .join("Library/LaunchAgents"),
    };
    Ok(dir.join(format!("{LABEL}.plist")))
}

/// The LaunchAgent: run at login, not restarted once quit from its menu.
#[cfg(target_os = "macos")]
fn agent(exe: &Path, log: &Path) -> String {
    let esc = |s: &str| {
        s.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
    };
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
	<key>Label</key>
	<string>{LABEL}</string>
	<key>ProgramArguments</key>
	<array>
		<string>{exe}</string>
		<string>--tray</string>
	</array>
	<key>RunAtLoad</key>
	<true/>
	<key>ProcessType</key>
	<string>Interactive</string>
	<key>StandardErrorPath</key>
	<string>{log}</string>
</dict>
</plist>
"#,
        exe = esc(&exe.to_string_lossy()),
        log = esc(&log.to_string_lossy()),
    )
}

#[cfg(target_os = "macos")]
fn launchctl(args: &[&str]) -> bool {
    Command::new("launchctl")
        .args(args)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

#[cfg(target_os = "macos")]
fn user_domain() -> String {
    let uid = Command::new("id")
        .arg("-u")
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_default();
    format!("gui/{uid}")
}

#[cfg(target_os = "macos")]
pub fn install() -> Result<()> {
    let exe = crate::platform::stable_exe()?;
    let path = agent_path()?;
    let log = match test_place() {
        Some(dir) => PathBuf::from(dir).join("tray.log"),
        None => crate::platform::home()
            .context("can't find your home folder")?
            .join("Library/Logs/markdown-viewer-tray.log"),
    };
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, agent(&exe, &log))
        .with_context(|| format!("cannot write {}", path.display()))?;
    if test_place().is_none() {
        // Loaded now (a version from before is replaced), as at login.
        let domain = user_domain();
        launchctl(&["bootout", &format!("{domain}/{LABEL}")]);
        if !launchctl(&["bootstrap", &domain, &path.to_string_lossy()]) {
            start_now(&exe);
        }
    }
    println!("The tray starts at login now ({}).", path.display());
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn uninstall() -> Result<()> {
    let path = agent_path()?;
    if test_place().is_none() {
        launchctl(&["bootout", &format!("{}/{LABEL}", user_domain())]);
    }
    remove(&path)
}

#[cfg(windows)]
const RUN_VALUE: &str = "Markdown Viewer Tray";

#[cfg(windows)]
fn run_key() -> String {
    test_place().unwrap_or_else(|| r"Software\Microsoft\Windows\CurrentVersion\Run".to_string())
}

#[cfg(windows)]
pub fn install() -> Result<()> {
    use winreg::RegKey;
    use winreg::enums::HKEY_CURRENT_USER;
    let exe = crate::platform::stable_exe()?;
    let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(run_key())?;
    key.set_value(RUN_VALUE, &format!("\"{}\" --tray", exe.display()))?;
    if test_place().is_none() {
        start_now(&exe);
    }
    println!("The tray starts at login now.");
    Ok(())
}

#[cfg(windows)]
pub fn uninstall() -> Result<()> {
    use winreg::RegKey;
    use winreg::enums::{HKEY_CURRENT_USER, KEY_ALL_ACCESS};
    if let Ok(key) =
        RegKey::predef(HKEY_CURRENT_USER).open_subkey_with_flags(run_key(), KEY_ALL_ACCESS)
    {
        let _ = key.delete_value(RUN_VALUE);
    }
    println!("The tray no longer starts at login (quit a running one from its menu).");
    Ok(())
}

#[cfg(target_os = "linux")]
fn entry_path() -> Result<PathBuf> {
    let dir = match test_place() {
        Some(dir) => PathBuf::from(dir),
        None => match std::env::var_os("XDG_CONFIG_HOME").filter(|d| !d.is_empty()) {
            Some(config) => PathBuf::from(config).join("autostart"),
            None => crate::platform::home()
                .context("can't find your home folder")?
                .join(".config/autostart"),
        },
    };
    Ok(dir.join("markdown-viewer-tray.desktop"))
}

/// The autostart entry. `Exec` quotes the path if it needs it.
#[cfg(target_os = "linux")]
fn entry(exe: &Path) -> String {
    let exe = exe.to_string_lossy();
    let exe = if exe.contains([' ', '"', '\\']) {
        format!("\"{}\"", exe.replace('\\', "\\\\").replace('"', "\\\""))
    } else {
        exe.into_owned()
    };
    format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Name=Markdown Viewer Tray\n\
         Comment=Lists the running markdown-viewer viewers\n\
         Exec={exe} --tray\n\
         Icon=markdown-viewer\n\
         Terminal=false\n\
         NoDisplay=true\n\
         X-GNOME-Autostart-enabled=true\n"
    )
}

#[cfg(target_os = "linux")]
pub fn install() -> Result<()> {
    let exe = crate::platform::stable_exe()?;
    let path = entry_path()?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    std::fs::write(&path, entry(&exe))
        .with_context(|| format!("cannot write {}", path.display()))?;
    if test_place().is_none() {
        start_now(&exe);
    }
    println!("The tray starts at login now ({}).", path.display());
    Ok(())
}

#[cfg(target_os = "linux")]
pub fn uninstall() -> Result<()> {
    remove(&entry_path()?)
}

#[cfg(not(windows))]
fn remove(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Ok(()) => println!(
            "The tray no longer starts at login (removed {}).",
            path.display()
        ),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            println!("The tray wasn't set to start at login.")
        }
        Err(e) => return Err(e).with_context(|| format!("cannot remove {}", path.display())),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[cfg(target_os = "macos")]
    #[test]
    fn the_agent_runs_the_tray_and_parses() {
        let dir = tempfile::tempdir().unwrap();
        let plist = dir.path().join("a.plist");
        std::fs::write(
            &plist,
            super::agent(
                std::path::Path::new("/opt/my <bin>/markdown-viewer"),
                std::path::Path::new("/tmp/t.log"),
            ),
        )
        .unwrap();
        let ok = std::process::Command::new("plutil")
            .arg("-lint")
            .arg(&plist)
            .output()
            .unwrap();
        assert!(
            ok.status.success(),
            "{}",
            String::from_utf8_lossy(&ok.stdout)
        );
        let text = std::fs::read_to_string(&plist).unwrap();
        assert!(text.contains("<string>/opt/my &lt;bin&gt;/markdown-viewer</string>"));
        assert!(text.contains("<string>--tray</string>"));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn the_entry_quotes_paths_with_spaces() {
        let e = super::entry(std::path::Path::new("/opt/my bin/markdown-viewer"));
        assert!(
            e.contains("Exec=\"/opt/my bin/markdown-viewer\" --tray\n"),
            "{e}"
        );
        let e = super::entry(std::path::Path::new("/usr/bin/markdown-viewer"));
        assert!(e.contains("Exec=/usr/bin/markdown-viewer --tray\n"), "{e}");
    }
}
