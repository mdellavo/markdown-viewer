//! A registry of running viewers, so opening a file (or folder) that's
//! already being served reuses that viewer and its window instead of
//! starting another.
//!
//! Each running server writes `instances/<hash>.json` next to the state
//! file, holding its port and what it serves, and removes it on exit. A
//! leftover entry from a crashed run is ignored: before reusing an entry we
//! ask the server who it is (`/__mdv/whoami`).

use std::io::{Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

pub const WHOAMI_PATH: &str = "/__mdv/whoami";
/// Asks a running viewer to stay up for a page about to open.
pub const CLAIM_PATH: &str = "/__mdv/claim";

#[derive(Debug, Serialize, Deserialize, PartialEq)]
pub struct Entry {
    pub port: u16,
    pub pid: u32,
    /// What it serves (canonical path).
    pub target: String,
    /// Native viewers: the folder it serves, where any file can get a
    /// window in it (`find_native`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub native_root: Option<String>,
}

/// Removes the registry entry when dropped (i.e. when the server stops).
pub struct Registration(PathBuf);

impl Drop for Registration {
    fn drop(&mut self) {
        // Only our own entry: a newer viewer for the same target may have
        // replaced it while this one was stopping.
        let ours = std::fs::read_to_string(&self.0)
            .ok()
            .and_then(|s| serde_json::from_str::<Entry>(&s).ok())
            .is_some_and(|e| e.pid == std::process::id());
        if ours {
            let _ = std::fs::remove_file(&self.0);
        }
    }
}

fn dir() -> Option<PathBuf> {
    crate::config::state_path().and_then(|p| p.parent().map(|d| d.join("instances")))
}

fn entry_path(target: &Path) -> Option<PathBuf> {
    Some(dir()?.join(format!(
        "{:016x}.json",
        fnv1a(target.to_string_lossy().as_bytes())
    )))
}

/// Stable across runs and Rust versions (unlike `DefaultHasher`).
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Record that this process serves `target` on `port`.
/// `native_root`: for native viewers, the folder they serve.
pub fn register(target: &Path, port: u16, native_root: Option<&Path>) -> Option<Registration> {
    let path = entry_path(target)?;
    std::fs::create_dir_all(path.parent()?).ok()?;
    let entry = Entry {
        port,
        pid: std::process::id(),
        target: target.to_string_lossy().into_owned(),
        native_root: native_root.map(|r| r.to_string_lossy().into_owned()),
    };
    std::fs::write(&path, serde_json::to_string(&entry).ok()?).ok()?;
    Some(Registration(path))
}

/// The URL of a live viewer already serving `target`, if there is one.
pub fn find(target: &Path) -> Option<String> {
    let path = entry_path(target)?;
    let entry: Entry = serde_json::from_str(&std::fs::read_to_string(&path).ok()?).ok()?;
    if entry.target != target.to_string_lossy() || entry.pid == std::process::id() {
        return None;
    }
    if whoami(entry.port).as_deref() == Some(entry.target.as_str()) {
        // Alive, but it may be about to stop (its window just closed): only
        // reuse it if it agrees to stay up for the page we'll open.
        claim(entry.port).then(|| format!("http://127.0.0.1:{}/", entry.port))
    } else {
        // Stale (the server crashed or the port was reused): forget it.
        let _ = std::fs::remove_file(&path);
        None
    }
}

/// The URL of a live native viewer serving a folder that holds `file` (so
/// it can open a window on it), the innermost if there are several.
pub fn find_native(file: &Path) -> Option<String> {
    let mut found: Vec<Entry> = std::fs::read_dir(dir()?)
        .ok()?
        .flatten()
        .filter_map(|e| {
            serde_json::from_str::<Entry>(&std::fs::read_to_string(e.path()).ok()?).ok()
        })
        .filter(|e| {
            e.pid != std::process::id()
                && e.native_root
                    .as_deref()
                    .is_some_and(|root| file.starts_with(root))
        })
        .collect();
    found.sort_by_key(|e| std::cmp::Reverse(e.native_root.as_ref().map_or(0, String::len)));
    found.into_iter().find_map(|e| {
        (whoami(e.port).as_deref() == Some(e.target.as_str()) && claim(e.port))
            .then(|| format!("http://127.0.0.1:{}/", e.port))
    })
}

/// The URL of a live viewer showing `file`: one started for the file
/// itself, or for a folder containing it.
pub fn find_serving(file: &Path) -> Option<String> {
    file.ancestors().find_map(find)
}

/// The viewers running now (asked, not just registered), oldest first.
#[cfg_attr(not(mdv_native), allow(dead_code))]
pub fn running() -> Vec<Entry> {
    let Some(entries) = dir().and_then(|d| std::fs::read_dir(d).ok()) else {
        return Vec::new();
    };
    let mut found: Vec<(std::time::SystemTime, Entry)> = entries
        .flatten()
        .filter_map(|e| {
            let at = e.metadata().and_then(|m| m.modified()).ok()?;
            let entry: Entry =
                serde_json::from_str(&std::fs::read_to_string(e.path()).ok()?).ok()?;
            Some((at, entry))
        })
        .filter(|(_, e)| whoami(e.port).as_deref() == Some(e.target.as_str()))
        .collect();
    found.sort_by_key(|(at, _)| *at);
    found.into_iter().map(|(_, e)| e).collect()
}

/// Ask the viewer on `port` to stop.
#[cfg_attr(not(mdv_native), allow(dead_code))]
pub fn stop(port: u16) -> bool {
    post(
        &format!("http://127.0.0.1:{port}/"),
        crate::server::STOP_PATH,
        "{}",
    )
}

/// Ask the viewer at `url` to scroll its pages to `file` at `line`.
pub fn send_goto(url: &str, file: &Path, line: u32) -> bool {
    let body = serde_json::json!({ "file": file, "line": line }).to_string();
    post(url, "/__mdv/goto", &body)
}

/// Ask the native viewer at `url` for a window on `file` (its main page if
/// `None`), at `line`: false if it isn't native or can't show the file.
pub fn send_window(url: &str, file: Option<&Path>, line: Option<u32>) -> bool {
    let body = serde_json::json!({ "file": file, "line": line }).to_string();
    post(url, crate::server::WINDOW_PATH, &body)
}

/// POST JSON to a viewer (with the header only its own pages and launches
/// send); true if it answered 204.
fn post(url: &str, path: &str, body: &str) -> bool {
    let Some(port) = url
        .trim_end_matches('/')
        .rsplit(':')
        .next()
        .and_then(|p| p.parse::<u16>().ok())
    else {
        return false;
    };
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let Ok(mut s) = TcpStream::connect_timeout(&addr, Duration::from_millis(800)) else {
        return false;
    };
    let _ = s.set_read_timeout(Some(Duration::from_secs(2)));
    let request = format!(
        "POST {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\n\
         X-MDV: 1\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    );
    if s.write_all(request.as_bytes()).is_err() {
        return false;
    }
    let mut response = String::new();
    let _ = s.read_to_string(&mut response);
    response.starts_with("HTTP/1.1 204")
}

/// Ask the viewer on `port` to stay up for a page about to open.
fn claim(port: u16) -> bool {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let timeout = Duration::from_millis(800);
    let Ok(mut s) = TcpStream::connect_timeout(&addr, timeout) else {
        return false;
    };
    let _ = s.set_read_timeout(Some(timeout));
    if write!(
        s,
        "POST {CLAIM_PATH} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nX-MDV: 1\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
    )
    .is_err()
    {
        return false;
    }
    let mut response = String::new();
    let _ = s.read_to_string(&mut response);
    response.starts_with("HTTP/1.1 204")
}

/// Ask the server on `port` what it serves.
fn whoami(port: u16) -> Option<String> {
    let addr = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    let timeout = Duration::from_millis(800);
    let mut s = TcpStream::connect_timeout(&addr, timeout).ok()?;
    s.set_read_timeout(Some(timeout)).ok()?;
    write!(
        s,
        "GET {WHOAMI_PATH} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
    )
    .ok()?;
    let mut response = String::new();
    s.read_to_string(&mut response).ok()?;
    let body = response.split_once("\r\n\r\n")?.1;
    let value: serde_json::Value = serde_json::from_str(body.trim()).ok()?;
    value["target"].as_str().map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hash_is_stable() {
        assert_eq!(fnv1a(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a(b"a"), 0xaf63_dc4c_8601_ec8c);
    }

    #[test]
    fn dead_entries_are_ignored() {
        // Nothing listens on port 1.
        assert_eq!(whoami(1), None);
    }
}
