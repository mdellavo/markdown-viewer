//! `--debug` (or `MARKDOWN_VIEWER_DEBUG=1`): the configuration in effect at
//! startup, then what happens, on stderr: requests to the server, pages
//! connecting and leaving, what pages report (loaded, hidden, closed,
//! script errors), native windows and their menus, file changes, and
//! shutdown. Each line starts with `[mdv +SECONDS] AREA`.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

static ON: AtomicBool = AtomicBool::new(false);
static START: OnceLock<Instant> = OnceLock::new();

/// The variable that turns it on (and passes it to viewers we start).
pub const ENV: &str = "MARKDOWN_VIEWER_DEBUG";

/// Turn debug output on if `flag` or the variable asks for it. The
/// variable is then set, so the programs we start (background viewers,
/// exports from the native menus) log too.
pub fn init(flag: bool) {
    let from_env = std::env::var(ENV)
        .ok()
        .is_some_and(|v| !v.is_empty() && v != "0" && v != "false");
    if flag || from_env {
        START.get_or_init(Instant::now);
        ON.store(true, Ordering::SeqCst);
        if !from_env {
            // SAFETY: called at startup, before any other thread runs.
            unsafe { std::env::set_var(ENV, "1") };
        }
    }
}

pub fn on() -> bool {
    ON.load(Ordering::Relaxed)
}

/// Print one line (see `mdv_debug!`).
pub fn emit(area: &str, msg: std::fmt::Arguments) {
    let t = START.get_or_init(Instant::now).elapsed().as_secs_f64();
    let text = msg.to_string();
    // Keep each event on one line, so the output can be grepped.
    let text = text.replace('\n', "\n    ");
    eprintln!("[mdv +{t:.3}] {area:<8} {text}");
}

/// A block of text (the configuration), indented under a heading.
pub fn block(area: &str, heading: &str, text: &str) {
    if !on() {
        return;
    }
    emit(area, format_args!("{heading}:\n{}", text.trim_end()));
}

/// `mdv_debug!("server", "GET {path}")`: a debug line, formatted only when
/// debug output is on.
#[macro_export]
macro_rules! mdv_debug {
    ($area:expr, $($arg:tt)*) => {
        if $crate::debug::on() {
            $crate::debug::emit($area, format_args!($($arg)*));
        }
    };
}

/// What a page reported (`POST /__mdv/log`): one event, kept short.
pub fn page_event(doc: &str, event: &str, detail: &str) {
    let clip = |s: &str, n: usize| -> String {
        let s: String = s.chars().filter(|c| !c.is_control()).collect();
        if s.chars().count() > n {
            format!("{}…", s.chars().take(n).collect::<String>())
        } else {
            s
        }
    };
    let doc = if doc.is_empty() { "/" } else { doc };
    let detail = clip(detail, 500);
    if detail.is_empty() {
        emit(
            "page",
            format_args!("{} {}", clip(doc, 200), clip(event, 40)),
        );
    } else {
        emit(
            "page",
            format_args!("{} {}: {detail}", clip(doc, 200), clip(event, 40)),
        );
    }
}
