//! `--pdf`: print the rendered page to PDF with a Chromium-based browser in
//! headless mode, after its scripts (diagrams, math) have run.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result, bail};

/// Browsers tried in order. `MARKDOWN_VIEWER_CHROME` overrides the search.
#[cfg(target_os = "macos")]
const CANDIDATES: &[&str] = &[
    "Google Chrome.app/Contents/MacOS/Google Chrome",
    "Chromium.app/Contents/MacOS/Chromium",
    "Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
    "Brave Browser.app/Contents/MacOS/Brave Browser",
    "Vivaldi.app/Contents/MacOS/Vivaldi",
];
#[cfg(not(target_os = "macos"))]
const CANDIDATES: &[&str] = &[
    "google-chrome",
    "google-chrome-stable",
    "chromium",
    "chromium-browser",
    "microsoft-edge",
    "microsoft-edge-stable",
    "brave-browser",
    "vivaldi-stable",
];

/// Find a Chromium-based browser to print with.
pub fn find_browser() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("MARKDOWN_VIEWER_CHROME") {
        return Some(PathBuf::from(p));
    }
    if cfg!(windows) {
        return crate::platform::windows_chromium_browsers()
            .into_iter()
            .next();
    }
    if cfg!(target_os = "macos") {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let dirs = [
            Some(PathBuf::from("/Applications")),
            home.map(|h| h.join("Applications")),
        ];
        for dir in dirs.iter().flatten() {
            for app in CANDIDATES {
                let p = dir.join(app);
                if p.is_file() {
                    return Some(p);
                }
            }
        }
        None
    } else {
        let path = std::env::var_os("PATH")?;
        CANDIDATES.iter().find_map(|name| {
            std::env::split_paths(&path)
                .map(|d| d.join(name))
                .find(|p| p.is_file())
        })
    }
}

/// Print `html` (a self-contained page; relative links resolve via its
/// `<base>`) to `out`: with a Chromium-based browser when there is one,
/// else the system's web engine (builds with native windows).
/// `MARKDOWN_VIEWER_PDF_ENGINE=chrome` or `native` chooses (tests).
/// `dir` is the document's folder (its images and other files).
pub fn print(html: &str, out: &Path, dir: &Path) -> Result<()> {
    let engine = std::env::var("MARKDOWN_VIEWER_PDF_ENGINE").unwrap_or_default();
    let browser = if engine == "native" {
        None
    } else {
        find_browser()
    };
    match browser {
        Some(browser) => print_with(&browser, html, out),
        None if engine != "chrome" && native_engine() => print_natively(html, out, dir),
        None => bail!(
            "--pdf needs Chrome, Chromium, Edge, Brave or Vivaldi; none was found \
             (set MARKDOWN_VIEWER_CHROME to its path){}",
            if cfg!(target_os = "linux") {
                ", or a build with native windows (the `native` feature)"
            } else {
                ""
            }
        ),
    }
}

/// Whether the system's web engine can print here.
fn native_engine() -> bool {
    #[cfg(mdv_native)]
    {
        crate::native::unavailable().is_none()
    }
    #[cfg(not(mdv_native))]
    {
        false
    }
}

/// Through the system's web engine: the page in a window you don't see,
/// served with its folder from 127.0.0.1 (web engines won't reliably load
/// a `file://` page in a hidden window).
fn print_natively(html: &str, out: &Path, dir: &Path) -> Result<()> {
    #[cfg(mdv_native)]
    {
        let work = tempfile::tempdir()?;
        let printed = work.path().join("out.pdf");
        let url = serve_for_printing(html, dir)?;
        crate::native::print_pdf(&url, &printed)?;
        if !std::fs::metadata(&printed).is_ok_and(|m| m.len() > 0) {
            bail!("the system's web engine didn't produce a PDF");
        }
        let out_abs = if out.is_absolute() {
            out.to_path_buf()
        } else {
            std::env::current_dir()?.join(out)
        };
        if std::fs::rename(&printed, &out_abs).is_err() {
            std::fs::copy(&printed, &out_abs)
                .with_context(|| format!("cannot write {}", out_abs.display()))?;
        }
        Ok(())
    }
    #[cfg(not(mdv_native))]
    {
        let _ = (html, out, dir);
        bail!("no native web engine in this build")
    }
}

/// Serve `html` at `/` (its `<base>` pointed here) and the files under
/// `dir` beside it, from a thread that lasts as long as the process (a
/// `--pdf` run). Returns the page's address.
#[cfg(mdv_native)]
fn serve_for_printing(html: &str, dir: &Path) -> Result<String> {
    use std::io::{BufRead, BufReader, Write};
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0))?;
    let origin = format!("http://127.0.0.1:{}/", listener.local_addr()?.port());
    let page = match (html.find("<base href=\""), html.find("<title>")) {
        (Some(start), Some(title)) if start < title => {
            let end = start + html[start..].find('>').unwrap_or(0) + 1;
            format!("{}<base href=\"{origin}\">{}", &html[..start], &html[end..])
        }
        _ => html.to_string(),
    };
    let page = std::sync::Arc::new(page);
    let dir = std::sync::Arc::new(dir.to_path_buf());
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            // A thread each: engines open connections ahead of time and may
            // send nothing on them.
            let (page, dir) = (page.clone(), dir.clone());
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(30)));
                let mut reader = BufReader::new(&stream);
                let mut request = String::new();
                if reader.read_line(&mut request).is_err() || request.is_empty() {
                    return;
                }
                let path = request.split_whitespace().nth(1).unwrap_or("/");
                let path = path.split(['?', '#']).next().unwrap_or("/");
                let (status, kind, body) = if path == "/" {
                    (
                        "200 OK",
                        "text/html; charset=utf-8".to_string(),
                        page.as_bytes().to_vec(),
                    )
                } else {
                    let rel = percent_encoding::percent_decode_str(path.trim_start_matches('/'))
                        .decode_utf8_lossy()
                        .into_owned();
                    let inside = !rel.split(['/', '\\']).any(|p| p == "..");
                    match inside.then(|| std::fs::read(dir.join(&rel))) {
                        Some(Ok(bytes)) => (
                            "200 OK",
                            mime_guess::from_path(&rel)
                                .first_or_octet_stream()
                                .to_string(),
                            bytes,
                        ),
                        _ => ("404 Not Found", "text/plain".into(), b"not found".to_vec()),
                    }
                };
                let mut stream = &stream;
                let _ = write!(
                    stream,
                    "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                let _ = stream.write_all(&body);
            });
        }
    });
    Ok(origin)
}

fn print_with(browser: &Path, html: &str, out: &Path) -> Result<()> {
    let work = tempfile::tempdir()?;
    let page = work.path().join("page.html");
    std::fs::write(&page, html)?;
    let out_abs = if out.is_absolute() {
        out.to_path_buf()
    } else {
        std::env::current_dir()?.join(out)
    };
    // Printed to the work folder first, so a failure leaves any existing
    // PDF alone.
    let printed = work.path().join("out.pdf");

    let output = Command::new(browser)
        .arg("--headless")
        .arg("--disable-gpu")
        .arg("--no-first-run")
        .arg("--no-default-browser-check")
        // A throwaway profile, so this never touches (or waits on) the
        // user's running browser.
        .arg(format!(
            "--user-data-dir={}",
            work.path().join("profile").display()
        ))
        // Let diagrams and math render before printing.
        .arg("--virtual-time-budget=15000")
        .arg("--run-all-compositor-stages-before-draw")
        .arg("--no-pdf-header-footer")
        .arg("--print-to-pdf-no-header")
        .arg(format!("--print-to-pdf={}", printed.display()))
        .arg(crate::platform::file_url(&page))
        .output()
        .with_context(|| format!("cannot run {}", browser.display()))?;

    let ok = std::fs::metadata(&printed).is_ok_and(|m| m.len() > 0);
    if !ok {
        bail!(
            "{} didn't produce a PDF: {}",
            browser.display(),
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    // Renaming fails across file systems (the temp folder may be on
    // another one); copy then.
    if std::fs::rename(&printed, &out_abs).is_err() {
        std::fs::copy(&printed, &out_abs)
            .with_context(|| format!("cannot write {}", out_abs.display()))?;
    }
    Ok(())
}
