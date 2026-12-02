//! Native mode (`--native`, `open = "native"`): pages in the viewer's own
//! windows (tao + wry: WKWebView on macOS, WebView2 on Windows, WebKitGTK on
//! Linux with the `native` feature) instead of a browser.
//!
//! The window event loop must own the main thread, so the server runs on
//! another (`run`), exactly as in browser mode: windows load the same
//! `http://127.0.0.1:PORT/…` pages. Windows are opened through `Windows`
//! (from the server thread, or `POST /__mdv/window` for later launches);
//! one per file, brought forward if it's already open, at the size and place
//! it had last time. Links to other pages stay in the window; others open in
//! the default browser. When the server stops (its last window closed a few
//! seconds ago, Ctrl-C, SIGTERM) the app quits; quitting from the menu
//! stops the server first, so it unregisters.
//!
//! Menus (File, Edit, View, Go, Window, Help) run the page's own shortcuts
//! (`mdvKey` in ui.js) or the web view's (print, history). Files from Open…,
//! Open Recent or dropped on a window open here if they're inside the served
//! folder (through `/__mdv/window`, like a later launch), else in another
//! viewer. `MARKDOWN_VIEWER_NATIVE_TEST` hides the windows and makes each
//! page report what it drew (`mdv-native-report` lines on stderr), for
//! tests in the real web engine.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use muda::accelerator::{Accelerator, CMD_OR_CTRL, Code, Modifiers};
use muda::{CheckMenuItem, Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem as P, Submenu};
use tao::dpi::{LogicalPosition, LogicalSize};
use tao::event::{Event, StartCause, WindowEvent};
use tao::event_loop::{
    ControlFlow, EventLoop, EventLoopBuilder, EventLoopProxy, EventLoopWindowTarget,
};
use tao::window::{Window, WindowBuilder, WindowId};
use wry::{DragDropEvent, NewWindowResponse, WebContext, WebView, WebViewBuilder};

use crate::config::{Prefs, SessionWindow, WindowPlace};

enum UserEvent {
    /// Open a window on a page (a path on the server, or a full address),
    /// or bring forward the one showing `file`.
    Open {
        page: String,
        file: PathBuf,
    },
    Title(WindowId, String),
    Menu(MenuId),
    /// A message from a page (`window.ipc.postMessage`).
    Ipc(WindowId, String),
    Dropped(WindowId, Vec<PathBuf>),
    /// A note for a window's page (an export finished).
    Toast(WindowId, String),
    /// The server has stopped: quit with this status.
    Exit(i32),
}

/// Opens windows from any thread, and says when the server has stopped.
#[derive(Clone)]
pub struct Windows {
    proxy: EventLoopProxy<UserEvent>,
    stopped: Arc<AtomicBool>,
}

impl Windows {
    /// A window on `page` (a path such as `/docs/a.md`, or a full
    /// `http://127.0.0.1:…` address) showing `file`.
    pub fn open(&self, page: &str, file: PathBuf) {
        let _ = self.proxy.send_event(UserEvent::Open {
            page: page.to_string(),
            file,
        });
    }

    /// The server has stopped: close the windows and quit with `code`.
    pub fn finished(&self, code: i32) {
        self.stopped.store(true, Ordering::SeqCst);
        let _ = self.proxy.send_event(UserEvent::Exit(code));
    }
}

/// Why this system can't show native windows, if it can't.
pub fn unavailable() -> Option<String> {
    #[cfg(windows)]
    if wry::webview_version().is_err() {
        return Some(
            "native windows need Microsoft Edge WebView2, which isn't installed \
             (https://developer.microsoft.com/microsoft-edge/webview2/)"
                .into(),
        );
    }
    #[cfg(target_os = "linux")]
    if std::env::var_os("DISPLAY").is_none() && std::env::var_os("WAYLAND_DISPLAY").is_none() {
        return Some("native windows need a display".into());
    }
    None
}

/// Tests: hidden windows, and pages report what they drew.
fn testing() -> bool {
    std::env::var_os("MARKDOWN_VIEWER_NATIVE_TEST").is_some()
}

/// Screenshots (`MARKDOWN_VIEWER_NATIVE_TEST=shot`, docs/platform-shot.sh):
/// reports as in tests, but ordinary, visible windows in front.
fn shooting() -> bool {
    std::env::var_os("MARKDOWN_VIEWER_NATIVE_TEST").is_some_and(|v| v == "shot")
}

/// The window frame's theme for the viewer's (`auto`: the system's).
fn frame_theme(name: &str) -> Option<tao::window::Theme> {
    match name {
        "light" => Some(tao::window::Theme::Light),
        "dark" => Some(tao::window::Theme::Dark),
        _ => None,
    }
}

#[cfg(windows)]
thread_local! {
    /// The menu bar's keyboard shortcuts, for the message hook.
    static HACCEL: std::cell::Cell<isize> = const { std::cell::Cell::new(0) };
}

/// The app: made on the main thread before the server starts (so the server
/// can be given `windows()`), then `run` there. `root` is the served folder
/// and `main` the document at `/`.
pub struct NativeApp {
    event_loop: EventLoop<UserEvent>,
    stopped: Arc<AtomicBool>,
    root: PathBuf,
    main: Option<PathBuf>,
    tabs: bool,
}

impl NativeApp {
    /// `tabs`: new windows join the open one as tabs (macOS).
    pub fn new(root: PathBuf, main: Option<PathBuf>, tabs: bool) -> Self {
        #[cfg_attr(not(windows), allow(unused_mut))]
        let mut builder = EventLoopBuilder::<UserEvent>::with_user_event();
        #[cfg(windows)]
        {
            // Menu shortcuts reach the menu even while the page has the
            // keyboard (WebView2 is a child window).
            use tao::platform::windows::EventLoopBuilderExtWindows;
            use windows_sys::Win32::UI::WindowsAndMessaging::{MSG, TranslateAcceleratorW};
            builder.with_msg_hook(|msg| {
                let msg = msg as *const MSG;
                let haccel = HACCEL.with(|h| h.get());
                // SAFETY: tao passes the message being dispatched; the table
                // lives as long as the menu, which lives as long as the loop.
                haccel != 0 && unsafe { TranslateAcceleratorW((*msg).hwnd, haccel as _, msg) } != 0
            });
        }
        #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
        let mut event_loop = builder.build();
        #[cfg(target_os = "macos")]
        {
            use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
            if testing() && !shooting() {
                // No Dock icon, and never take the focus.
                event_loop.set_activation_policy(ActivationPolicy::Accessory);
            } else {
                event_loop.set_activation_policy(ActivationPolicy::Regular);
                event_loop.set_activate_ignoring_other_apps(true);
            }
        }
        Self {
            event_loop,
            stopped: Arc::default(),
            root,
            main,
            tabs,
        }
    }

    pub fn windows(&self) -> Windows {
        Windows {
            proxy: self.event_loop.create_proxy(),
            stopped: self.stopped.clone(),
        }
    }

    /// Run the windows until the server stops (`Windows::finished`), or the
    /// app is quit, when `stop` asks the server to stop. Never returns.
    pub fn run(self, stop: impl Fn() + 'static) -> ! {
        let menus = Menus::new();
        let proxy = Mutex::new(self.event_loop.create_proxy());
        MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
            let _ = proxy.lock().unwrap().send_event(UserEvent::Menu(e.id));
        })));
        let stopped = self.stopped;
        let data = crate::config::state_path().and_then(|p| p.parent().map(|d| d.join("webview")));
        let mut app = App {
            proxy: self.event_loop.create_proxy(),
            open: HashMap::new(),
            origin: None,
            first: None,
            focused: None,
            root: self.root,
            main: self.main,
            menus,
            recent: Vec::new(),
            context: WebContext::new(data),
            testing: testing(),
            shot: shooting(),
            tabs: self.tabs,
        };
        self.event_loop.run(move |event, target, control_flow| {
            *control_flow = ControlFlow::Wait;
            match event {
                Event::NewEvents(StartCause::Init) => {
                    #[cfg(target_os = "macos")]
                    if !app.testing {
                        set_dock_icon();
                    }
                    install_dock_menu(&app.menus.dock);
                    app.refresh_recent();
                    if app.testing {
                        eprintln!("mdv-native-dock {}", dock_menu_items());
                    }
                }
                Event::UserEvent(UserEvent::Open { page, file }) => app.open(target, &page, file),
                Event::UserEvent(UserEvent::Title(id, title)) => {
                    if let Some(w) = app.window(id) {
                        w.window.set_title(&title);
                    }
                }
                Event::UserEvent(UserEvent::Menu(id)) => {
                    crate::mdv_debug!("window", "menu: {}", id.0);
                    if app.menu(&id) {
                        *control_flow = ControlFlow::Exit;
                    }
                }
                Event::UserEvent(UserEvent::Ipc(id, msg)) => app.message(id, &msg),
                Event::UserEvent(UserEvent::Dropped(id, paths)) => {
                    crate::mdv_debug!("window", "{id:?}: files dropped: {paths:?}");
                    for path in paths {
                        app.open_path(Some(id), path);
                    }
                }
                Event::UserEvent(UserEvent::Toast(id, text)) => app.toast(id, &text),
                Event::UserEvent(UserEvent::Exit(code)) => {
                    crate::mdv_debug!("window", "server stopped: closing the app ({code})");
                    app.save_places();
                    app.save_session();
                    *control_flow = ControlFlow::ExitWithCode(code);
                }
                Event::WindowEvent {
                    window_id,
                    event: WindowEvent::CloseRequested,
                    ..
                } => app.close(window_id),
                Event::WindowEvent {
                    window_id,
                    event: WindowEvent::Focused(true),
                    ..
                } => {
                    crate::mdv_debug!(
                        "window",
                        "{window_id:?}: focused ({})",
                        app.file_of(window_id)
                            .map(|f| f.display().to_string())
                            .unwrap_or_default()
                    );
                    app.focused = Some(window_id);
                    app.refresh_recent();
                    let on_top = app.window(window_id).is_some_and(|w| w.on_top);
                    app.menus.on_top.set_checked(on_top);
                }
                // The Dock icon clicked with no window open: show the first
                // page again (the server is still in its grace period, or
                // keeps running with --keep-running).
                #[cfg(target_os = "macos")]
                Event::Reopen {
                    has_visible_windows: false,
                    ..
                } => {
                    crate::mdv_debug!("window", "Dock icon clicked with no window: reopening");
                    if let Some((page, file)) = app.first.clone() {
                        app.open(target, &page, file);
                    }
                }
                Event::LoopDestroyed => {
                    crate::mdv_debug!("window", "app quitting");
                    // Quit: stop the server in order (pages told, viewer
                    // unregistered), briefly.
                    app.save_places();
                    app.save_session();
                    if !stopped.load(Ordering::SeqCst) {
                        stop();
                        let deadline = Instant::now() + Duration::from_millis(1500);
                        while !stopped.load(Ordering::SeqCst) && Instant::now() < deadline {
                            std::thread::sleep(Duration::from_millis(20));
                        }
                    }
                }
                _ => {}
            }
        })
    }
}

struct Open {
    window: Window,
    webview: WebView,
    /// Window > Keep on Top.
    on_top: bool,
    /// When it was opened, for cascading new windows from the newest.
    opened: Instant,
}

/// How far each new window is moved from the one before.
const CASCADE: f64 = 28.0;

/// How many recent files the File menu lists.
const RECENT_IN_MENU: usize = 12;

struct App {
    proxy: EventLoopProxy<UserEvent>,
    /// The windows, by the file each opened on.
    open: HashMap<PathBuf, Open>,
    /// `http://127.0.0.1:PORT`, from the first page.
    origin: Option<String>,
    /// The first page, for reopening from the Dock.
    first: Option<(String, PathBuf)>,
    /// The window menus act on.
    focused: Option<WindowId>,
    root: PathBuf,
    main: Option<PathBuf>,
    menus: Menus,
    /// What the Open Recent items open, by position.
    recent: Vec<PathBuf>,
    /// Where the web views keep their data (WebView2 can't use the
    /// program's folder, which may not be writable).
    context: WebContext,
    testing: bool,
    /// Screenshots: visible windows, in front.
    shot: bool,
    /// New windows open as tabs (macOS, `native_tabs`).
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    tabs: bool,
}

impl App {
    fn window(&self, id: WindowId) -> Option<&Open> {
        self.open.values().find(|w| w.window.id() == id)
    }

    fn file_of(&self, id: WindowId) -> Option<PathBuf> {
        self.open
            .iter()
            .find(|(_, w)| w.window.id() == id)
            .map(|(f, _)| f.clone())
    }

    /// The window menus act on: the focused one, else the newest.
    fn current(&self) -> Option<&Open> {
        self.focused
            .and_then(|id| self.window(id))
            .or_else(|| self.open.values().max_by_key(|w| w.opened))
    }

    /// Run a script in the current window's page.
    fn script(&self, js: &str) {
        if let Some(w) = self.current() {
            let _ = w.webview.evaluate_script(js);
        }
    }

    /// One of the page's shortcuts (ui.js), as if pressed.
    fn key(&self, key: &str) {
        self.script(&format!(
            "window.mdvKey && window.mdvKey({})",
            serde_json::to_string(key).unwrap_or_default()
        ));
    }

    fn toast(&self, id: WindowId, text: &str) {
        if let Some(w) = self.window(id) {
            let _ = w.webview.evaluate_script(&format!(
                "window.mdvToast && window.mdvToast({}, 4000)",
                serde_json::to_string(text).unwrap_or_default()
            ));
        }
    }

    fn close(&mut self, id: WindowId) {
        // Closing the page lets the server see it go (and stop a few
        // seconds after the last one, as in browser mode).
        if let Some(file) = self.file_of(id) {
            crate::mdv_debug!("window", "{id:?}: closed ({})", file.display());
            self.save_places();
            self.open.remove(&file);
        }
        if self.focused == Some(id) {
            self.focused = None;
        }
    }

    /// A menu item was chosen; true to quit.
    fn menu(&mut self, id: &MenuId) -> bool {
        let id = id.0.as_str();
        if let Some(n) = id.strip_prefix("recent:") {
            if let Some(path) = n.parse::<usize>().ok().and_then(|n| self.recent.get(n)) {
                self.open_path(None, path.clone());
            }
            return false;
        }
        match id {
            "open" => {
                let picked = rfd::FileDialog::new()
                    .set_title("Open")
                    .add_filter("Markdown", crate::docs::MARKDOWN_EXTENSIONS)
                    .add_filter("Tables", &["csv", "tsv"])
                    .set_directory(&self.root)
                    .pick_file();
                if let Some(path) = picked {
                    self.open_path(None, path);
                }
            }
            "open-folder" => {
                let picked = rfd::FileDialog::new()
                    .set_title("Open Folder")
                    .set_directory(&self.root)
                    .pick_folder();
                if let Some(path) = picked {
                    self.open_path(None, path);
                }
            }
            "export-html" => self.export(false),
            "export-pdf" => self.export(true),
            "on-top" => {
                let id = self.current().map(|w| w.window.id());
                if let Some(w) = self.open.values_mut().find(|w| Some(w.window.id()) == id) {
                    w.on_top = !w.on_top;
                    w.window.set_always_on_top(w.on_top);
                    self.menus.on_top.set_checked(w.on_top);
                }
                self.save_places();
            }
            "print" => {
                if let Some(w) = self.current() {
                    let _ = w.webview.print();
                }
            }
            "close" => {
                if let Some(id) = self.current().map(|w| w.window.id()) {
                    self.close(id);
                }
            }
            "quit" => return true,
            "find" => self.script("window.mdvFind && window.mdvFind.open()"),
            "find-next" => self.script("window.mdvFind && window.mdvFind.next()"),
            "find-previous" => self.script("window.mdvFind && window.mdvFind.previous()"),
            "search-files" => self.key("/"),
            "theme" => self.key("t"),
            "contents" => self.key("o"),
            "files" => self.key("f"),
            "source" => self.key("v"),
            "present" => self.key("s"),
            "zoom-in" => self.key("+"),
            "zoom-out" => self.key("-"),
            "zoom-reset" => self.key("0"),
            "settings" => self.key(","),
            "shortcuts" => self.key("?"),
            "back" => self.script("history.back()"),
            "forward" => self.script("history.forward()"),
            "reload" => self.script("location.reload()"),
            "website" => open_elsewhere(crate::about::REPOSITORY),
            _ => {}
        }
        false
    }

    fn message(&mut self, id: WindowId, msg: &str) {
        crate::mdv_debug!(
            "window",
            "{id:?}: page says {:?}",
            msg.chars().take(200).collect::<String>()
        );
        if msg == "close" {
            self.close(id);
        } else if let Some(name) = msg.strip_prefix("theme:") {
            // The page's theme, for the title bar (ui.js, on load and when
            // it changes).
            if let Some(w) = self.window(id) {
                w.window.set_theme(frame_theme(name));
                self.menus.set_theme(&w.window, frame_theme(name));
            }
        } else if self.testing && msg.starts_with("{\"report\"") {
            // The window's system handle first, for screenshot scripts,
            // which want it active (coloured window buttons) and in front.
            if let Some(w) = self.window(id) {
                if self.shot {
                    #[cfg(target_os = "macos")]
                    activate_app();
                    w.window.set_focus();
                }
                eprintln!("mdv-native-window {}", handle(&w.window));
            }
            eprintln!("mdv-native-report {msg}");
        }
    }

    /// The File menu's Open Recent: what the Recent page lists.
    fn refresh_recent(&mut self) {
        let shown = crate::recent::shown(&Prefs::load().recent, &self.root);
        while self.menus.recent.remove_at(0).is_some() {}
        while self.menus.dock.remove_at(0).is_some() {}
        self.recent.clear();
        for item in shown.into_iter().take(RECENT_IN_MENU) {
            let label = format!("{}  —  {}", item.name, item.folder).replace('&', "&&");
            let id = format!("recent:{}", self.recent.len());
            let _ = self
                .menus
                .recent
                .append(&MenuItem::with_id(&id, &label, true, None));
            // The Dock menu (macOS) lists them too, by name only.
            let _ = self.menus.dock.append(&MenuItem::with_id(
                &id,
                item.name.replace('&', "&&"),
                true,
                None,
            ));
            self.recent.push(PathBuf::from(item.path));
        }
        self.menus.recent.set_enabled(!self.recent.is_empty());
    }

    /// Open a file or folder (from Open…, Open Recent, or dropped on window
    /// `from`): a window here if it's inside the served folder, else
    /// another viewer (which may be one already showing it).
    fn open_path(&self, from: Option<WindowId>, path: PathBuf) {
        if !path.is_dir() && !crate::docs::is_viewable(&path) {
            if let Some(id) = from.or_else(|| self.current().map(|w| w.window.id())) {
                self.toast(id, "Only Markdown, CSV and TSV files and folders open here");
            }
            return;
        }
        let origin = self.origin.clone();
        std::thread::spawn(move || {
            let here = origin
                .as_deref()
                .is_some_and(|o| crate::instances::send_window(o, Some(&path), None));
            if !here && let Ok(exe) = std::env::current_exe() {
                let mut cmd = std::process::Command::new(exe);
                cmd.args(["--native", "--watch"]).arg(&path);
                cmd.stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null());
                crate::platform::detach(&mut cmd);
                let _ = cmd.spawn();
            }
        });
    }

    /// The file the current window shows, from its address.
    fn current_file(&self, w: &Open) -> Option<PathBuf> {
        let url = w.webview.url().ok()?;
        let file = file_for(&url, &self.root, self.main.as_deref())?;
        file.is_file().then_some(file)
    }

    /// Export the current page's file as HTML or PDF, by running
    /// markdown-viewer on it (`-o`, `--pdf`) where the user chose.
    fn export(&self, pdf: bool) {
        let Some(w) = self.current() else {
            return;
        };
        let id = w.window.id();
        let file = self.current_file(w).filter(|f| crate::docs::is_markdown(f));
        let Some(file) = file else {
            self.toast(id, "Only Markdown files can be exported");
            return;
        };
        let ext = if pdf { "pdf" } else { "html" };
        let stem = file
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| "page".into());
        let mut dialog = rfd::FileDialog::new()
            .set_title(if pdf { "Export PDF" } else { "Export HTML" })
            .set_file_name(format!("{stem}.{ext}"))
            .add_filter(ext.to_uppercase(), &[ext]);
        if let Some(dir) = file.parent() {
            dialog = dialog.set_directory(dir);
        }
        let Some(out) = dialog.save_file() else {
            return;
        };
        let proxy = self.proxy.clone();
        std::thread::spawn(move || {
            let result = std::env::current_exe().and_then(|exe| {
                std::process::Command::new(exe)
                    .arg(&file)
                    .arg(if pdf { "--pdf" } else { "-o" })
                    .arg(&out)
                    .stdin(std::process::Stdio::null())
                    .output()
            });
            let name = out
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            let text = match result {
                Ok(o) if o.status.success() => format!("Exported {name}"),
                Ok(o) => {
                    let err = String::from_utf8_lossy(&o.stderr);
                    let line = err.lines().next().unwrap_or("failed");
                    format!(
                        "Couldn't export: {}",
                        line.trim_start_matches("markdown-viewer: ")
                    )
                }
                Err(e) => format!("Couldn't export: {e}"),
            };
            let _ = proxy.send_event(UserEvent::Toast(id, text));
        });
    }

    fn open(&mut self, target: &EventLoopWindowTarget<UserEvent>, page: &str, file: PathBuf) {
        if let Some(w) = self.open.get(&file) {
            crate::mdv_debug!(
                "window",
                "{:?}: already open ({})",
                w.window.id(),
                file.display()
            );
            // `--goto` (a line): scroll there, as a browser page does,
            // without taking focus from the editor that asked.
            if let Some(line) = page
                .rsplit_once("#mdv-line-")
                .and_then(|(_, n)| n.parse::<u32>().ok())
            {
                let _ = w.webview.evaluate_script(&format!(
                    "document.dispatchEvent(new CustomEvent('mdv:goto', {{ detail: {{ line: {line} }} }}));"
                ));
                return;
            }
            if !self.testing || self.shot {
                w.window.set_focus();
            }
            return;
        }
        let url = if page.starts_with("http://") {
            if self.origin.is_none() {
                self.origin = Some(origin(page));
            }
            page.to_string()
        } else {
            match &self.origin {
                Some(o) => format!("{o}{page}"),
                None => return,
            }
        };
        let first = self.first.is_none();
        if first {
            self.first = Some((url.clone(), file.clone()));
        }
        let monitors: Vec<_> = target
            .available_monitors()
            .map(|m| {
                let scale = m.scale_factor();
                let p = m.position().to_logical::<f64>(scale);
                let s = m.size().to_logical::<f64>(scale);
                (p.x, p.y, s.width, s.height)
            })
            .collect();
        let saved = Prefs::load().windows;
        let own = saved
            .get(&file.to_string_lossy().into_owned())
            .copied()
            .filter(|p| on_screen(p, &monitors));
        // A file with no place of its own: below and right of the newest
        // window (as macOS cascades them), else where the last one was.
        let place = own.or_else(|| {
            let newest = self.open.values().max_by_key(|w| w.opened)?;
            let scale = newest.window.scale_factor();
            let pos = newest
                .window
                .inner_position()
                .ok()?
                .to_logical::<f64>(scale);
            let size = newest.window.inner_size().to_logical::<f64>(scale);
            Some(WindowPlace {
                x: pos.x + CASCADE,
                y: pos.y + CASCADE,
                width: size.width,
                height: size.height,
                at: 0,
                on_top: false,
            })
            .filter(|p| on_screen(p, &monitors))
        });
        let place = place.or_else(|| saved.get("").copied().filter(|p| on_screen(p, &monitors)));
        // The page says its theme once loaded; start with the remembered one.
        let theme = Prefs::load().theme.and_then(|t| match t {
            crate::theme::Theme::Light => Some(tao::window::Theme::Light),
            crate::theme::Theme::Dark => Some(tao::window::Theme::Dark),
            crate::theme::Theme::Auto => None,
        });
        let mut builder = WindowBuilder::new()
            .with_title("markdown-viewer")
            .with_window_icon(window_icon())
            .with_theme(theme)
            .with_inner_size(LogicalSize::new(980.0, 820.0));
        if let Some(p) = place {
            builder = builder
                .with_inner_size(LogicalSize::new(p.width, p.height))
                .with_position(LogicalPosition::new(p.x, p.y));
        }
        #[cfg(target_os = "macos")]
        {
            use tao::platform::macos::WindowBuilderExtMacOS;
            builder = builder.with_tabbing_identifier("markdown-viewer");
        }
        let Ok(window) = builder.build(target) else {
            return;
        };
        // Window > Show Tab Bar, Merge All Windows… (AppKit adds them).
        #[cfg(target_os = "macos")]
        {
            use tao::platform::macos::WindowExtMacOS;
            window.set_allows_automatic_window_tabbing(true);
        }
        // `native_tabs`: a tab of the current window, not a window of its own.
        #[cfg(target_os = "macos")]
        if self.tabs
            && let Some(host) = self.current()
        {
            use objc2::msg_send;
            use objc2::runtime::AnyObject;
            use tao::platform::macos::WindowExtMacOS;
            let host = host.window.ns_window() as *mut AnyObject;
            let ns = window.ns_window() as *mut AnyObject;
            // SAFETY: tao's own NSWindows, on the main thread
            // (NSWindowAbove = 1: the new tab goes after the current one).
            unsafe {
                let _: () = msg_send![host, addTabbedWindow: ns, ordered: 1isize];
            }
        }
        if self.testing && !self.shot {
            see_through(&window);
        }
        self.menus.attach(&window, theme);
        let id = window.id();
        let origin = self.origin.clone().unwrap_or_default();
        let same_site = {
            let origin = origin.clone();
            move |url: &str| url == origin || url.starts_with(&format!("{origin}/"))
        };
        let new_window_proxy = self.proxy.clone();
        let new_window_site = same_site.clone();
        let title_proxy = self.proxy.clone();
        let ipc_proxy = self.proxy.clone();
        let drop_proxy = self.proxy.clone();
        let mut init = String::from("window.mdvNative = true;");
        if self.testing {
            init.push_str(REPORT_SCRIPT);
        }
        let builder = WebViewBuilder::new_with_web_context(&mut self.context)
            // Tests: a store of their own, not the one every
            // markdown-viewer process on this Mac shares.
            .with_incognito(self.testing && !self.shot)
            .with_url(&url)
            // Pages can tell they're in a native window.
            .with_initialization_script(&init)
            .with_navigation_handler(move |to| {
                if same_site(&to) || to.starts_with("about:") {
                    return true;
                }
                open_elsewhere(&to);
                false
            })
            .with_new_window_req_handler(move |to, _features| {
                if new_window_site(&to) {
                    // Another of our pages: its own window.
                    let _ = new_window_proxy.send_event(UserEvent::Open {
                        file: PathBuf::from(&to),
                        page: to,
                    });
                } else {
                    open_elsewhere(&to);
                }
                NewWindowResponse::Deny
            })
            .with_document_title_changed_handler(move |title| {
                let _ = title_proxy.send_event(UserEvent::Title(id, title));
            })
            .with_ipc_handler(move |req| {
                let _ = ipc_proxy.send_event(UserEvent::Ipc(id, req.body().to_string()));
            })
            .with_drag_drop_handler(move |e| {
                if let DragDropEvent::Drop { paths, .. } = e {
                    let _ = drop_proxy.send_event(UserEvent::Dropped(id, paths));
                }
                // Files never replace the page.
                true
            });
        #[cfg(not(target_os = "linux"))]
        let webview = builder.build(&window);
        #[cfg(target_os = "linux")]
        let webview = {
            use tao::platform::unix::WindowExtUnix;
            use wry::WebViewBuilderExtUnix;
            match window.default_vbox() {
                Some(vbox) => builder.build_gtk(vbox),
                None => builder.build_gtk(window.gtk_window()),
            }
        };
        let webview = match webview {
            Ok(webview) => webview,
            Err(e) => {
                crate::mdv_debug!("window", "{id:?}: no web view for {url}: {e}");
                return;
            }
        };
        crate::mdv_debug!("window", "{id:?}: opened {url} ({})", file.display());
        if !self.testing || self.shot {
            window.set_focus();
        }
        self.focused = Some(id);
        // Kept on top last time (its own place only, not a cascade).
        let on_top = own.is_some_and(|p| p.on_top);
        if on_top {
            window.set_always_on_top(true);
        }
        self.menus.on_top.set_checked(on_top);
        self.open.insert(
            file,
            Open {
                window,
                webview,
                on_top,
                opened: Instant::now(),
            },
        );
        if first {
            self.restore(target);
        }
    }

    /// The windows open when this folder's viewer last quit, besides the
    /// one just opened.
    fn restore(&mut self, target: &EventLoopWindowTarget<UserEvent>) {
        if self.testing {
            return;
        }
        let root = self.root.to_string_lossy().into_owned();
        let Some(saved) = Prefs::load().sessions.remove(&root) else {
            return;
        };
        for w in saved {
            let file = PathBuf::from(&w.file);
            if !self.open.contains_key(&file) && file.exists() && w.page.starts_with('/') {
                self.open(target, &w.page, file);
            }
        }
    }

    /// Remember the open windows (the page each shows now) for next time;
    /// none open (the last was closed) forgets them.
    fn save_session(&self) {
        if self.testing {
            return;
        }
        let origin = self.origin.clone().unwrap_or_default();
        let mut windows: Vec<(Instant, SessionWindow)> = self
            .open
            .iter()
            .filter_map(|(file, w)| {
                let url = w.webview.url().ok()?;
                let page = url.strip_prefix(&origin)?.to_string();
                Some((
                    w.opened,
                    SessionWindow {
                        page: if page.is_empty() { "/".into() } else { page },
                        file: file.to_string_lossy().into_owned(),
                    },
                ))
            })
            .collect();
        // Reopened in the order they were opened.
        windows.sort_by_key(|(at, _)| *at);
        let root = self.root.to_string_lossy().into_owned();
        let windows = windows.into_iter().map(|(_, w)| w).collect();
        let _ = Prefs::update(|p| p.remember_session(root, windows));
    }

    /// Persist where every open window is: where its content starts (what
    /// `with_position` places), not its title bar, or windows would creep up.
    fn save_places(&self) {
        if self.testing {
            return;
        }
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let places: Vec<(String, WindowPlace)> = self
            .open
            .iter()
            .filter_map(|(file, w)| {
                let scale = w.window.scale_factor();
                let pos = w.window.inner_position().ok()?.to_logical::<f64>(scale);
                let size = w.window.inner_size().to_logical::<f64>(scale);
                Some((
                    file.to_string_lossy().into_owned(),
                    WindowPlace {
                        x: pos.x,
                        y: pos.y,
                        width: size.width,
                        height: size.height,
                        at: now,
                        on_top: w.on_top,
                    },
                ))
            })
            .collect();
        if !places.is_empty() {
            let _ = Prefs::update(|p| p.remember_windows(places));
        }
    }
}

enum PdfEvent {
    /// The page has drawn its diagrams and math.
    Ready,
    /// Where the printed pages break (macOS).
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    Layout(serde_json::Value),
    Done(Result<(), String>),
}

/// How long the page may take to draw before it's printed anyway, and
/// to print before giving up.
const PDF_DRAW_LIMIT: Duration = Duration::from_secs(40);
const PDF_TIME_LIMIT: Duration = Duration::from_secs(120);

/// Sent once the page has loaded and drawn (at most 30 s).
const PDF_READY_SCRIPT: &str = r#"
(function () {
  var sent = false;
  function go() { if (!sent) { sent = true; setTimeout(function () { window.ipc.postMessage("ready"); }, 300); } }
  setTimeout(go, 30000);
  addEventListener("load", function () { Promise.all(window.mdvInitial || []).then(go, go); });
})();
"#;

/// `--pdf` through the system's web engine: the standalone page at `url`
/// in a window you don't see, printed to `out` once it has drawn.
pub fn print_pdf(url: &str, out: &Path) -> anyhow::Result<()> {
    use tao::platform::run_return::EventLoopExtRunReturn;
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut event_loop = EventLoopBuilder::<PdfEvent>::with_user_event().build();
    #[cfg(target_os = "macos")]
    {
        use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
        event_loop.set_activation_policy(ActivationPolicy::Accessory);
    }
    let proxy = event_loop.create_proxy();
    // No App Nap while printing: macOS slows apps with no visible window,
    // and WebKit's page with them.
    #[cfg(target_os = "macos")]
    let _awake = stay_awake("Printing a page to PDF");
    let mut shown: Option<(Window, WebView)> = None;
    let mut result: Option<Result<(), String>> = None;
    let mut started = false;
    let out = out.to_path_buf();
    let began = Instant::now();
    event_loop.run_return(|event, target, control_flow| {
        *control_flow = ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(500));
        // Time limits that don't depend on the page: print what there is
        // if it never says it has drawn, and give up if printing hangs.
        if !started && began.elapsed() > PDF_DRAW_LIMIT {
            let _ = proxy.send_event(PdfEvent::Ready);
        }
        if began.elapsed() > PDF_TIME_LIMIT && result.is_none() {
            result = Some(Err(format!(
                "the page didn't finish printing within {} s",
                PDF_TIME_LIMIT.as_secs()
            )));
            *control_flow = ControlFlow::Exit;
            return;
        }
        match event {
            // Made once the loop runs: WebKit doesn't load a page before.
            Event::NewEvents(StartCause::Init) => match pdf_window(target, url, &proxy) {
                Ok(made) => shown = Some(made),
                Err(e) => {
                    result = Some(Err(e.to_string()));
                    *control_flow = ControlFlow::Exit;
                }
            },
            Event::UserEvent(PdfEvent::Ready) if !started => {
                started = true;
                if let Some((_, webview)) = &shown {
                    print_webview(webview, &out, proxy.clone());
                }
            }
            #[cfg(target_os = "macos")]
            Event::UserEvent(PdfEvent::Layout(layout)) => {
                if let Some((_, webview)) = &shown {
                    capture_pages(webview, &layout, proxy.clone());
                }
            }
            Event::UserEvent(PdfEvent::Done(done)) => {
                result = Some(done);
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
    drop(shown);
    match result {
        Some(Ok(())) => Ok(()),
        Some(Err(e)) => anyhow::bail!("the system's web engine couldn't print: {e}"),
        None => anyhow::bail!("the system's web engine stopped before printing"),
    }
}

/// The window `print_pdf` prints from, loading `url`.
fn pdf_window(
    target: &EventLoopWindowTarget<PdfEvent>,
    url: &str,
    proxy: &EventLoopProxy<PdfEvent>,
) -> anyhow::Result<(Window, WebView)> {
    #[cfg_attr(target_os = "macos", allow(unused_mut))]
    let mut builder = WindowBuilder::new()
        .with_title("markdown-viewer")
        // US Letter's width at 96 pixels an inch.
        .with_inner_size(LogicalSize::new(816.0, 1056.0));
    #[cfg(windows)]
    {
        use tao::platform::windows::WindowBuilderExtWindows;
        builder = builder
            .with_skip_taskbar(true)
            .with_position(LogicalPosition::new(-30000.0, -30000.0));
    }
    #[cfg(target_os = "linux")]
    {
        use tao::platform::unix::WindowBuilderExtUnix;
        builder = builder.with_skip_taskbar(true);
    }
    let window = builder.build(target)?;
    // macOS: on screen (WebKit suspends pages it thinks are hidden) but
    // invisible.
    see_through(&window);
    let ready = proxy.clone();
    let builder = WebViewBuilder::new()
        .with_url(url)
        .with_initialization_script(PDF_READY_SCRIPT)
        .with_ipc_handler(move |req| {
            if req.body() == "ready" {
                let _ = ready.send_event(PdfEvent::Ready);
            }
        });
    #[cfg(not(target_os = "linux"))]
    let webview = builder.build(&window)?;
    #[cfg(target_os = "linux")]
    let webview = {
        use tao::platform::unix::WindowExtUnix;
        use wry::WebViewBuilderExtUnix;
        match window.default_vbox() {
            Some(vbox) => builder.build_gtk(vbox)?,
            None => builder.build_gtk(window.gtk_window())?,
        }
    };
    Ok((window, webview))
}

/// Keep the process at full speed (no App Nap) while the returned token
/// lives.
#[cfg(target_os = "macos")]
fn stay_awake(reason: &str) -> Option<objc2::rc::Retained<objc2::runtime::AnyObject>> {
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use objc2_foundation::NSString;
    let reason = NSString::from_str(reason);
    // NSActivityUserInitiated.
    let options: u64 = 0x00FF_FFFF;
    // SAFETY: NSProcessInfo's API; the token is released when dropped,
    // which ends the activity.
    unsafe {
        let info: *mut AnyObject = msg_send![class!(NSProcessInfo), processInfo];
        let token: Option<Retained<AnyObject>> =
            msg_send![info, beginActivityWithOptions: options, reason: &*reason];
        token
    }
}

/// Where to cut the page into printed pages: page-sized slices that end
/// at the top of a block (a paragraph, list item, table row, code line)
/// where one starts in the lower half, so lines aren't cut in two.
#[cfg(target_os = "macos")]
const PAGE_BREAKS_SCRIPT: &str = r#"
(function () {
  var W = document.documentElement.clientWidth;
  var H = Math.round(W * 11 / 8.5);
  var total = Math.ceil(document.documentElement.scrollHeight);
  var tops = [];
  document.querySelectorAll(".markdown-body > *, .markdown-body li, .markdown-body tr, .markdown-body p, .markdown-body .mdv-line, footer")
    .forEach(function (n) { tops.push(n.getBoundingClientRect().top + window.scrollY); });
  tops.sort(function (a, b) { return a - b; });
  var heads = [];
  document.querySelectorAll(".markdown-body h1, .markdown-body h2, .markdown-body h3, .markdown-body h4")
    .forEach(function (n) { heads.push(n.getBoundingClientRect().top + window.scrollY); });
  var slices = [], y = 0;
  while (y < total - 1) {
    var end = Math.min(y + H, total);
    if (y + H < total) {
      for (var i = tops.length - 1; i >= 0; i--) {
        if (tops[i] <= y + H && tops[i] > y + H / 2) { end = tops[i]; break; }
      }
      // A heading just above the break goes with what follows it.
      heads.forEach(function (h) { if (h < end && h > end - 80 && h > y + H / 2) end = h; });
    }
    slices.push([y, end]);
    y = end;
  }
  return JSON.stringify({ width: W, height: H, slices: slices });
})()
"#;

/// Print the page to `out`, then say so with `PdfEvent::Done`. macOS:
/// WebKit's print operation never finishes for a page that isn't the
/// user's, so each page-sized slice is captured with `createPDF` and the
/// slices joined with PDFKit, on pages of one size with margins.
#[cfg(target_os = "macos")]
fn print_webview(webview: &WebView, out: &Path, proxy: EventLoopProxy<PdfEvent>) {
    let p = proxy.clone();
    let asked = webview.evaluate_script_with_callback(PAGE_BREAKS_SCRIPT, move |json| {
        // The script's value (a JSON string), as JSON.
        let layout = serde_json::from_str::<String>(&json)
            .ok()
            .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok());
        let _ = p.send_event(match layout {
            Some(layout) => PdfEvent::Layout(layout),
            None => PdfEvent::Done(Err(format!("no page layout: {json}"))),
        });
    });
    if let Err(e) = asked {
        let _ = proxy.send_event(PdfEvent::Done(Err(e.to_string())));
    }
    PRINT_TO.with(|t| *t.borrow_mut() = Some(out.to_path_buf()));
}

#[cfg(target_os = "macos")]
thread_local! {
    static PRINT_TO: std::cell::RefCell<Option<PathBuf>> = const { std::cell::RefCell::new(None) };
}

#[cfg(target_os = "macos")]
#[link(name = "PDFKit", kind = "framework")]
unsafe extern "C" {}

/// Capture each slice of `layout` (from `PAGE_BREAKS_SCRIPT`), then join
/// them into the file `print_webview` was given.
#[cfg(target_os = "macos")]
fn capture_pages(webview: &WebView, layout: &serde_json::Value, proxy: EventLoopProxy<PdfEvent>) {
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use objc2_foundation::{NSPoint, NSRect, NSSize};
    use std::cell::RefCell;
    use std::rc::Rc;
    use wry::WebViewExtMacOS;
    let width = layout["width"].as_f64().unwrap_or(816.0);
    let height = layout["height"].as_f64().unwrap_or(1056.0);
    let slices: Vec<(f64, f64)> = layout["slices"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|s| Some((s[0].as_f64()?, s[1].as_f64()?)))
                .collect()
        })
        .unwrap_or_default();
    if slices.is_empty() {
        let _ = proxy.send_event(PdfEvent::Done(Err("an empty page".into())));
        return;
    }
    let Some(out) = PRINT_TO.with(|t| t.borrow_mut().take()) else {
        return;
    };
    let wk = webview.webview();
    let wk: *mut AnyObject = Retained::as_ptr(&wk) as *mut AnyObject;
    let count = slices.len();
    let pages: Rc<RefCell<Vec<Option<Retained<AnyObject>>>>> =
        Rc::new(RefCell::new(vec![None; count]));
    let failed = Rc::new(std::cell::Cell::new(false));
    for (i, (top, bottom)) in slices.into_iter().enumerate() {
        let pages = pages.clone();
        let failed = failed.clone();
        let proxy = proxy.clone();
        let out = out.clone();
        let done = block2::RcBlock::new(move |data: *mut AnyObject, _error: *mut AnyObject| {
            // SAFETY: WebKit hands over the slice's PDF (or nil on failure).
            match unsafe { Retained::retain(data) } {
                Some(data) => pages.borrow_mut()[i] = Some(data),
                None => failed.set(true),
            }
            let all = pages.borrow().iter().all(Option::is_some);
            if failed.get() {
                let _ = proxy.send_event(PdfEvent::Done(Err("a page couldn't be captured".into())));
            } else if all {
                let joined = join_pages(&pages.borrow(), width, height, &out);
                let _ = proxy.send_event(PdfEvent::Done(joined));
            }
        });
        // SAFETY: WebKit's API, on the main thread; the block is copied by
        // WebKit and called on the main thread.
        unsafe {
            let config: Retained<AnyObject> = msg_send![class!(WKPDFConfiguration), new];
            let rect = NSRect::new(NSPoint::new(0.0, top), NSSize::new(width, bottom - top));
            let _: () = msg_send![&*config, setRect: rect];
            let _: () =
                msg_send![wk, createPDFWithConfiguration: &*config, completionHandler: &*done];
        }
    }
}

/// One PDF of the slices, each on a page `width` × `height` plus half-inch
/// margins, at the top of it.
#[cfg(target_os = "macos")]
fn join_pages(
    pages: &[Option<objc2::rc::Retained<objc2::runtime::AnyObject>>],
    width: f64,
    height: f64,
    out: &Path,
) -> Result<(), String> {
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
    let margin = 36.0;
    // SAFETY: PDFKit's API with the PDFs WebKit made, on the main thread.
    unsafe {
        let doc: Retained<AnyObject> = msg_send![class!(PDFDocument), new];
        for (i, data) in pages.iter().flatten().enumerate() {
            let part: objc2::rc::Allocated<AnyObject> = msg_send![class!(PDFDocument), alloc];
            let part: Option<Retained<AnyObject>> = msg_send![part, initWithData: &**data];
            let Some(part) = part else {
                return Err("WebKit's PDF couldn't be read".into());
            };
            let page: *mut AnyObject = msg_send![&*part, pageAtIndex: 0usize];
            if page.is_null() {
                return Err("an empty page".into());
            }
            // The slice at the top of a page of the full size.
            let media: NSRect = msg_send![page, boundsForBox: 0isize];
            let h = media.size.height;
            let bounds = NSRect::new(
                NSPoint::new(
                    media.origin.x - margin,
                    media.origin.y + h - height - margin,
                ),
                NSSize::new(width + 2.0 * margin, height + 2.0 * margin),
            );
            let _: () = msg_send![page, setBounds: bounds, forBox: 0isize];
            let _: () = msg_send![page, setBounds: bounds, forBox: 1isize];
            let _: () = msg_send![&*doc, insertPage: page, atIndex: i];
        }
        let path = NSString::from_str(&out.to_string_lossy());
        let ok: bool = msg_send![&*doc, writeToFile: &*path];
        if ok {
            Ok(())
        } else {
            Err(format!("couldn't write {}", out.display()))
        }
    }
}

/// Windows: WebView2 prints to PDF itself, laying out pages as Edge does.
#[cfg(windows)]
fn print_webview(webview: &WebView, out: &Path, proxy: EventLoopProxy<PdfEvent>) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_7, ICoreWebView2PrintSettings,
    };
    use webview2_com::PrintToPdfCompletedHandler;
    use windows::core::{HSTRING, Interface};
    use wry::WebViewExtWindows;
    let path = HSTRING::from(out.as_os_str());
    let done = proxy.clone();
    let started = (|| -> windows::core::Result<()> {
        let printer: ICoreWebView2_7 = webview.webview().cast()?;
        let handler = PrintToPdfCompletedHandler::create(Box::new(move |result, ok| {
            let printed = if result.is_ok() && ok {
                Ok(())
            } else {
                Err("WebView2 couldn't print the page".to_string())
            };
            let _ = done.send_event(PdfEvent::Done(printed));
            Ok(())
        }));
        // SAFETY: WebView2's API on its own thread (the event loop's).
        unsafe { printer.PrintToPdf(&path, None::<&ICoreWebView2PrintSettings>, &handler) }
    })();
    if let Err(e) = started {
        let _ = proxy.send_event(PdfEvent::Done(Err(e.to_string())));
    }
}

/// Linux: WebKitGTK's print operation, to a file.
#[cfg(target_os = "linux")]
fn print_webview(webview: &WebView, out: &Path, proxy: EventLoopProxy<PdfEvent>) {
    use webkit2gtk::PrintOperationExt;
    use wry::WebViewExtUnix;
    let op = webkit2gtk::PrintOperation::new(&webview.webview());
    let settings = gtk::PrintSettings::new();
    settings.set_printer("Print to File");
    settings.set("output-uri", Some(&crate::platform::file_url(out)));
    settings.set("output-file-format", Some("pdf"));
    op.set_print_settings(&settings);
    let finished = proxy.clone();
    op.connect_finished(move |_| {
        let _ = finished.send_event(PdfEvent::Done(Ok(())));
    });
    op.connect_failed(move |_, error| {
        let _ = proxy.send_event(PdfEvent::Done(Err(error.to_string())));
    });
    op.print();
}

/// Tests only: collect the page's errors, and once it has drawn (its
/// first render's promises, then a moment), post what it shows. A deck with
/// a front matter `transition:` is also presented and moved on one slide,
/// and the report says what animated (`slides`).
const REPORT_SCRIPT: &str = r#"
(function () {
  var errors = [];
  addEventListener("error", function (e) { errors.push(String(e.message)); });
  addEventListener("unhandledrejection", function (e) { errors.push("rejection: " + String(e.reason)); });
  var ce = console.error;
  console.error = function () { errors.push(Array.prototype.join.call(arguments, " ")); return ce.apply(console, arguments); };
  var sent = false;
  var q = function (s) { return document.querySelectorAll(s).length; };
  function send(settled, slides) {
    if (sent) return;
    sent = true;
    window.ipc.postMessage(JSON.stringify({ report: {
      slides: slides || null,
      url: location.href, title: document.title, errors: errors, settled: settled,
      native: !!window.mdvNative, ui: !!window.mdvKey,
      nav: q(".mdv-nav"), mermaid: q(".markdown-body .mermaid svg"),
      mermaidWaiting: q(".markdown-body pre.mermaid"), mermaidFailed: q(".mermaid-error"),
      mermaidLoaded: !!(window.mermaid && typeof window.mermaid.initialize === "function"),
      math: q(".markdown-body .katex"), figures: q(".markdown-body figure svg"),
      blocks: q(".markdown-body > *")
    } }));
  }
  // Something never finished drawing: say what there is.
  setTimeout(function () { send(false); }, 45000);
  addEventListener("DOMContentLoaded", function () {
    Promise.all(window.mdvInitial || []).then(function () {
      setTimeout(function () { presentDeck(function (slides) { send(true, slides); }); }, 1500);
    });
  });
  // The slide animations just after moving on (each slide's, as the engine
  // runs them), and the slides left once they end.
  function presentDeck(done) {
    var fm = document.querySelector(".markdown-body > .mdv-front-matter[data-mdv-transition]");
    if (!fm || !window.mdvKey) return done(null);
    window.mdvKey("s");
    setTimeout(function () {
      window.mdvKey("ArrowRight");
      var running = (document.getAnimations ? document.getAnimations() : []).filter(function (a) {
        var t = a.effect && a.effect.target;
        return t && t.classList && t.classList.contains("mdv-slide-inner");
      });
      var animations = running.map(function (a) {
        return { duration: a.effect.getTiming().duration, state: a.playState };
      });
      var during = q(".mdv-slide-inner");
      // Once they've ended (slow engines run late; at most 5 s), and the
      // page has had a moment to remove the old slide.
      var ended = Promise.all(running.map(function (a) { return a.finished.catch(function () {}); }));
      var limit = new Promise(function (r) { setTimeout(r, 5000); });
      Promise.race([ended, limit]).then(function () { return new Promise(function (r) { setTimeout(r, 300); }); }).then(function () {
        var bar = document.querySelector(".mdv-present-bar");
        var result = {
          transition: fm.getAttribute("data-mdv-transition"),
          reducedMotion: matchMedia("(prefers-reduced-motion: reduce)").matches,
          animations: animations, during: during, after: q(".mdv-slide-inner"),
          bar: bar ? bar.textContent : null
        };
        window.mdvKey("Escape");
        done(result);
      });
    }, 300);
  }
})();
"#;

/// The file a page address shows: the main document at `/`, else the path
/// under `root`.
fn file_for(url: &str, root: &Path, main: Option<&Path>) -> Option<PathBuf> {
    let after = url.find("://").map_or(0, |i| i + 3);
    let path = url[after..].find('/').map_or("/", |i| &url[after + i..]);
    let path = path.split(['#', '?']).next().unwrap_or("/");
    let rel = percent_encoding::percent_decode_str(path.trim_matches('/'))
        .decode_utf8()
        .ok()?
        .into_owned();
    if rel.is_empty() {
        return Some(main.map_or_else(|| root.to_path_buf(), Path::to_path_buf));
    }
    if rel.split('/').any(|p| p == "..") {
        return None;
    }
    Some(
        rel.split('/')
            .fold(root.to_path_buf(), |p, part| p.join(part)),
    )
}

/// `http://127.0.0.1:1234/a/b` → `http://127.0.0.1:1234`.
fn origin(url: &str) -> String {
    let after = url.find("://").map_or(0, |i| i + 3);
    match url[after..].find('/') {
        Some(slash) => url[..after + slash].to_string(),
        None => url.to_string(),
    }
}

/// Web links (and anything not ours) open in the default browser.
fn open_elsewhere(url: &str) {
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("http://") || lower.starts_with("https://") || lower.starts_with("mailto:")
    {
        let url = url.to_string();
        std::thread::spawn(move || {
            let _ = opener::open_browser(&url);
        });
    }
}

/// Whether a remembered place is still on a screen (its top-left area, so
/// the title bar can be reached), monitors given as logical (x, y, w, h).
fn on_screen(p: &WindowPlace, monitors: &[(f64, f64, f64, f64)]) -> bool {
    let (x, y) = (p.x + 40.0, p.y + 10.0);
    p.width >= 200.0
        && p.height >= 150.0
        && monitors
            .iter()
            .any(|&(mx, my, mw, mh)| x >= mx && x < mx + mw && y >= my && y < my + mh)
}

/// Bring the app to the front, even from a background launch.
#[cfg(target_os = "macos")]
fn activate_app() {
    use objc2::MainThreadMarker;
    use objc2_app_kit::NSApplication;
    if let Some(mtm) = MainThreadMarker::new() {
        #[allow(deprecated)]
        NSApplication::sharedApplication(mtm).activateIgnoringOtherApps(true);
    }
}

/// The window's handle on this system, for capturing it: its window number
/// on macOS (`screencapture -l`), its HWND on Windows, 0 on Linux (scripts
/// find it by title there).
fn handle(window: &Window) -> i64 {
    #[cfg(target_os = "macos")]
    {
        use objc2::msg_send;
        use objc2::runtime::AnyObject;
        use tao::platform::macos::WindowExtMacOS;
        let ns = window.ns_window() as *mut AnyObject;
        // SAFETY: tao's own NSWindow, on the main thread.
        let number: isize = unsafe { msg_send![ns, windowNumber] };
        number as i64
    }
    #[cfg(windows)]
    {
        use tao::platform::windows::WindowExtWindows;
        window.hwnd() as i64
    }
    #[cfg(target_os = "linux")]
    {
        let _ = window;
        0
    }
}

/// Tests: a window that's on screen (web engines suspend pages they think
/// can't be seen) but invisible, and clicks go through it. Elsewhere tests
/// run on CI's own screens (Xvfb on Linux), so it's left as it is.
#[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
fn see_through(window: &Window) {
    #[cfg(target_os = "macos")]
    {
        use objc2::msg_send;
        use objc2::runtime::AnyObject;
        use tao::platform::macos::WindowExtMacOS;
        let ns = window.ns_window() as *mut AnyObject;
        // SAFETY: tao's own NSWindow, on the main thread.
        unsafe {
            let _: () = msg_send![ns, setAlphaValue: 0.0f64];
            let _: () = msg_send![ns, setIgnoresMouseEvents: true];
        }
    }
}

#[cfg(target_os = "macos")]
thread_local! {
    /// The NSMenu `applicationDockMenu:` answers with.
    static DOCK_MENU: std::cell::Cell<*mut std::ffi::c_void> =
        const { std::cell::Cell::new(std::ptr::null_mut()) };
}

/// Give the Dock icon's menu the recent files: AppKit asks the app's
/// delegate (tao's) for it with `applicationDockMenu:`, which we add to its
/// class. AppKit adds the open windows below.
#[cfg(target_os = "macos")]
fn install_dock_menu(dock: &Submenu) {
    use muda::ContextMenu as _;
    use objc2::runtime::{AnyClass, AnyObject, Imp, Sel};
    use objc2::{MainThreadMarker, sel};
    use objc2_app_kit::NSApplication;
    unsafe extern "C-unwind" fn dock_menu(
        _this: *mut AnyObject,
        _cmd: Sel,
        _app: *mut AnyObject,
    ) -> *mut AnyObject {
        DOCK_MENU.with(|m| m.get()).cast()
    }
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    DOCK_MENU.with(|m| m.set(dock.ns_menu()));
    let Some(delegate) = NSApplication::sharedApplication(mtm).delegate() else {
        return;
    };
    let object: *const AnyObject = objc2::rc::Retained::as_ptr(&delegate).cast();
    // SAFETY: the delegate's own class; the method has the signature
    // AppKit calls it with (returns an NSMenu, takes the NSApplication).
    unsafe {
        let class = objc2::ffi::object_getClass(object) as *mut AnyClass;
        let imp: Imp = std::mem::transmute::<
            unsafe extern "C-unwind" fn(*mut AnyObject, Sel, *mut AnyObject) -> *mut AnyObject,
            Imp,
        >(dock_menu);
        objc2::ffi::class_replaceMethod(class, sel!(applicationDockMenu:), imp, c"@@:@".as_ptr());
    }
}

#[cfg(not(target_os = "macos"))]
fn install_dock_menu(_dock: &Submenu) {}

/// Tests: how many items the Dock menu has, asked the way AppKit asks.
fn dock_menu_items() -> isize {
    #[cfg(target_os = "macos")]
    {
        use objc2::runtime::AnyObject;
        use objc2::{MainThreadMarker, msg_send};
        use objc2_app_kit::NSApplication;
        let Some(mtm) = MainThreadMarker::new() else {
            return -1;
        };
        let app = NSApplication::sharedApplication(mtm);
        let Some(delegate) = app.delegate() else {
            return -1;
        };
        let delegate: *const AnyObject = objc2::rc::Retained::as_ptr(&delegate).cast();
        let app: *const AnyObject = objc2::rc::Retained::as_ptr(&app).cast();
        // SAFETY: the method install_dock_menu added, and NSMenu's count.
        unsafe {
            let menu: *mut AnyObject = msg_send![delegate, applicationDockMenu: app];
            if menu.is_null() {
                return -1;
            }
            msg_send![menu, numberOfItems]
        }
    }
    #[cfg(not(target_os = "macos"))]
    -1
}

/// The window icon on Windows and Linux (the title bar, taskbar and
/// window switcher); macOS shows the app's icon instead (`set_dock_icon`).
fn window_icon() -> Option<tao::window::Icon> {
    #[cfg(not(target_os = "macos"))]
    {
        static PNG: &[u8] = include_bytes!("../assets/icon-64.png");
        let mut reader = png::Decoder::new(std::io::Cursor::new(PNG))
            .read_info()
            .ok()?;
        let mut rgba = vec![0; reader.output_buffer_size()?];
        let info = reader.next_frame(&mut rgba).ok()?;
        if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
            return None;
        }
        rgba.truncate(info.buffer_size());
        tao::window::Icon::from_rgba(rgba, info.width, info.height).ok()
    }
    #[cfg(target_os = "macos")]
    None
}

/// The app's icon in the Dock (a bare program has a generic one).
#[cfg(target_os = "macos")]
fn set_dock_icon() {
    use objc2::AllocAnyThread as _;
    use objc2::MainThreadMarker;
    use objc2_app_kit::{NSApplication, NSImage};
    use objc2_foundation::NSData;
    static ICON: &[u8] = include_bytes!("../assets/macos/AppIcon.icns");
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let data = NSData::with_bytes(ICON);
    if let Some(image) = NSImage::initWithData(NSImage::alloc(), &data) {
        // SAFETY: on the main thread, with a valid image.
        unsafe { NSApplication::sharedApplication(mtm).setApplicationIconImage(Some(&image)) };
    }
}

/// The menu bar, and Open Recent (rebuilt as the list changes).
struct Menus {
    #[cfg_attr(target_os = "macos", allow(dead_code))]
    menu: Menu,
    recent: Submenu,
    /// Window > Keep on Top, showing the focused window's state.
    on_top: CheckMenuItem,
    /// The Dock's menu (macOS): the recent files.
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    dock: Submenu,
}

fn item(id: &str, text: &str, accel: Option<(Modifiers, Code)>) -> MenuItem {
    MenuItem::with_id(id, text, true, accel.map(|(m, c)| Accelerator::new(m, c)))
}

fn about() -> muda::AboutMetadata {
    muda::AboutMetadata {
        name: Some("markdown-viewer".into()),
        version: Some(crate::about::VERSION.into()),
        website: Some(crate::about::REPOSITORY.into()),
        ..Default::default()
    }
}

impl Menus {
    fn new() -> Self {
        let cmd = CMD_OR_CTRL;
        let shift = cmd | Modifiers::SHIFT;
        let mac = cfg!(target_os = "macos");
        let recent = Submenu::new("Open &Recent", true);
        let menu = Menu::new();

        if mac
            && let Ok(app) = Submenu::with_items(
                "markdown-viewer",
                true,
                &[
                    &P::about(None, Some(about())),
                    &P::separator(),
                    &item("settings", "Settings…", Some((cmd, Code::Comma))),
                    &P::separator(),
                    &P::services(None),
                    &P::separator(),
                    &P::hide(None),
                    &P::hide_others(None),
                    &P::show_all(None),
                    &P::separator(),
                    &P::quit(None),
                ],
            )
        {
            let _ = menu.append(&app);
        }

        let file = Submenu::new("&File", true);
        let _ = file.append_items(&[
            &item("open", "&Open…", Some((cmd, Code::KeyO))),
            &item("open-folder", "Open &Folder…", Some((shift, Code::KeyO))),
            &recent,
            &P::separator(),
            &item("export-html", "Export &HTML…", Some((shift, Code::KeyE))),
            &item("export-pdf", "Export P&DF…", None),
            &item("print", "&Print…", Some((cmd, Code::KeyP))),
            &P::separator(),
        ]);
        if mac {
            let _ = file.append(&P::close_window(None));
        } else {
            let _ = file.append_items(&[
                &item("close", "&Close Window", Some((cmd, Code::KeyW))),
                &item("settings", "&Settings…", Some((cmd, Code::Comma))),
                &P::separator(),
                &item("quit", "&Quit", Some((cmd, Code::KeyQ))),
            ]);
        }

        let edit = Submenu::new("&Edit", true);
        let _ = edit.append_items(&[
            &P::undo(None),
            &P::redo(None),
            &P::separator(),
            &P::cut(None),
            &P::copy(None),
            &P::paste(None),
            &P::select_all(None),
            &P::separator(),
            &item("find", "&Find…", Some((cmd, Code::KeyF))),
            &item("find-next", "Find &Next", Some((cmd, Code::KeyG))),
            &item("find-previous", "Find Pre&vious", Some((shift, Code::KeyG))),
            &item(
                "search-files",
                "&Search Files…",
                Some((cmd | Modifiers::ALT, Code::KeyF)),
            ),
        ]);

        let view = Submenu::new("&View", true);
        let _ = view.append_items(&[
            &item("theme", "Next &Theme", Some((shift, Code::KeyT))),
            &item("source", "Markdown &Source", Some((cmd, Code::KeyU))),
            &P::separator(),
            &item("contents", "&Contents", Some((shift, Code::KeyC))),
            &item("files", "&Files", Some((shift, Code::KeyF))),
            &P::separator(),
            &item("zoom-in", "Zoom &In", Some((cmd, Code::Equal))),
            &item("zoom-out", "Zoom &Out", Some((cmd, Code::Minus))),
            &item("zoom-reset", "&Actual Size", Some((cmd, Code::Digit0))),
            &P::separator(),
            &item("present", "&Present", Some((shift, Code::KeyP))),
        ]);
        if mac {
            let _ = view.append_items(&[&P::separator(), &P::fullscreen(None)]);
        }

        let go = Submenu::new("&Go", true);
        let _ = go.append_items(&[
            &item("back", "&Back", Some((cmd, Code::BracketLeft))),
            &item("forward", "&Forward", Some((cmd, Code::BracketRight))),
            &item("reload", "&Reload", Some((cmd, Code::KeyR))),
        ]);

        let on_top = CheckMenuItem::with_id(
            "on-top",
            "Keep on &Top",
            true,
            false,
            Some(Accelerator::new(cmd | Modifiers::ALT, Code::KeyT)),
        );
        let window = Submenu::new("&Window", true);
        let _ = window.append_items(&[
            &P::minimize(None),
            &P::maximize(None),
            &P::separator(),
            &on_top,
        ]);
        if mac {
            let _ = window.append_items(&[&P::separator(), &P::bring_all_to_front(None)]);
        }

        let help = Submenu::new("&Help", true);
        let _ = help.append_items(&[
            &item("shortcuts", "&Keyboard Shortcuts", Some((cmd, Code::Slash))),
            &item("website", "markdown-viewer &Website", None),
        ]);
        if !mac {
            let _ = help.append_items(&[&P::separator(), &P::about(None, Some(about()))]);
        }

        let _ = menu.append_items(&[&file, &edit, &view, &go, &window, &help]);
        #[cfg(target_os = "macos")]
        {
            menu.init_for_nsapp();
            window.set_as_windows_menu_for_nsapp();
            help.set_as_help_menu_for_nsapp();
        }
        #[cfg(windows)]
        HACCEL.with(|h| h.set(menu.haccel()));
        Self {
            menu,
            recent,
            on_top,
            dock: Submenu::new("Dock", true),
        }
    }

    /// Give a new window the menu bar (macOS has one for the app), in
    /// the window's theme.
    #[cfg_attr(not(windows), allow(unused_variables))]
    fn attach(&self, window: &Window, theme: Option<tao::window::Theme>) {
        #[cfg(windows)]
        {
            use tao::platform::windows::WindowExtWindows;
            // SAFETY: the window's own handle, and the menu outlives it.
            let _ = unsafe {
                self.menu
                    .init_for_hwnd_with_theme(window.hwnd(), menu_theme(theme))
            };
        }
        #[cfg(target_os = "linux")]
        {
            use tao::platform::unix::WindowExtUnix;
            let _ = self
                .menu
                .init_for_gtk_window(window.gtk_window(), window.default_vbox());
        }
    }
}

impl Menus {
    /// Windows draws the menu bar itself: light or dark with the page.
    /// (macOS's is the system's; GTK's follows the window's theme.)
    #[cfg_attr(not(windows), allow(unused_variables))]
    fn set_theme(&self, window: &Window, theme: Option<tao::window::Theme>) {
        #[cfg(windows)]
        {
            use tao::platform::windows::WindowExtWindows;
            // SAFETY: the window's own handle, and the menu outlives it.
            let _ = unsafe {
                self.menu
                    .set_theme_for_hwnd(window.hwnd(), menu_theme(theme))
            };
        }
    }
}

#[cfg(windows)]
fn menu_theme(theme: Option<tao::window::Theme>) -> muda::MenuTheme {
    match theme {
        Some(tao::window::Theme::Dark) => muda::MenuTheme::Dark,
        Some(tao::window::Theme::Light) => muda::MenuTheme::Light,
        _ => muda::MenuTheme::Auto,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn origins() {
        assert_eq!(
            origin("http://127.0.0.1:5000/docs/a.md#x"),
            "http://127.0.0.1:5000"
        );
        assert_eq!(origin("http://127.0.0.1:5000"), "http://127.0.0.1:5000");
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn the_window_icon_decodes() {
        assert!(window_icon().is_some());
    }

    #[test]
    fn files_for_addresses() {
        let root = Path::new("/r");
        let main = Path::new("/r/README.md");
        assert_eq!(
            file_for("http://127.0.0.1:5000/", root, Some(main)),
            Some(main.to_path_buf())
        );
        assert_eq!(
            file_for("http://127.0.0.1:5000/#mdv-line-3", root, None),
            Some(root.to_path_buf())
        );
        assert_eq!(
            file_for("http://127.0.0.1:5000/docs/My%20notes.md?x#y", root, None),
            Some(root.join("docs").join("My notes.md"))
        );
        assert_eq!(
            file_for("http://127.0.0.1:5000/a/../../x", root, None),
            None
        );
    }

    #[test]
    fn places_off_screen_are_ignored() {
        let screens = [(0.0, 0.0, 1440.0, 900.0), (1440.0, 0.0, 1920.0, 1080.0)];
        let at = |x, y| WindowPlace {
            x,
            y,
            width: 800.0,
            height: 600.0,
            at: 0,
            on_top: false,
        };
        assert!(on_screen(&at(100.0, 50.0), &screens));
        assert!(on_screen(&at(2000.0, 100.0), &screens), "second screen");
        assert!(
            !on_screen(&at(4000.0, 100.0), &screens),
            "a screen that's gone"
        );
        assert!(!on_screen(&at(100.0, -500.0), &screens));
        let tiny = WindowPlace {
            width: 50.0,
            ..at(100.0, 100.0)
        };
        assert!(!on_screen(&tiny, &screens));
    }
}
