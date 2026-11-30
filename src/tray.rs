//! `--tray`: a menu bar icon (macOS) or tray icon (Windows, Linux) listing
//! the running viewers (from the registry in instances.rs, checked every
//! few seconds), to bring one forward or stop it. One process for all of
//! them, so it can be a login item; it opens no windows itself.

use std::path::Path;
use std::time::{Duration, Instant};

use tao::event::{Event, StartCause};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem, Submenu};
use tray_icon::{Icon, TrayIconBuilder};

use crate::instances::{self, Entry};

enum Ev {
    /// The viewers running now.
    Viewers(Vec<Entry>),
    Menu(tray_icon::menu::MenuId),
}

/// How often the list is checked.
const EVERY: Duration = Duration::from_secs(3);

pub fn run() -> ! {
    // One tray at a time (login may start one while another runs): a lock
    // the system drops when the process ends.
    let lock = crate::config::state_path()
        .and_then(|p| p.parent().map(|d| d.join("tray.lock")))
        .and_then(|path| {
            let _ = std::fs::create_dir_all(path.parent()?);
            std::fs::OpenOptions::new()
                .create(true)
                .truncate(false)
                .write(true)
                .open(path)
                .ok()
        });
    if let Some(file) = &lock
        && file.try_lock().is_err()
    {
        eprintln!("markdown-viewer: the tray is already running");
        std::process::exit(0);
    }
    #[cfg(windows)]
    free_console();
    #[cfg_attr(not(target_os = "macos"), allow(unused_mut))]
    let mut event_loop = EventLoopBuilder::<Ev>::with_user_event().build();
    #[cfg(target_os = "macos")]
    {
        // A menu bar item only: no Dock icon.
        use tao::platform::macos::{ActivationPolicy, EventLoopExtMacOS};
        event_loop.set_activation_policy(ActivationPolicy::Accessory);
    }
    let proxy = std::sync::Mutex::new(event_loop.create_proxy());
    MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |e: MenuEvent| {
        let _ = proxy.lock().unwrap().send_event(Ev::Menu(e.id));
    })));
    let checker = event_loop.create_proxy();
    let menu = Menu::new();
    let mut tray = None;
    let mut shown: Option<Vec<(u16, String)>> = None;
    let mut viewers: Vec<Entry> = Vec::new();
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::WaitUntil(Instant::now() + EVERY);
        // The icon and the lock last as long as the loop.
        let _ = (&tray, &lock);
        match event {
            Event::NewEvents(StartCause::Init) => {
                // Made once the loop runs (macOS needs it then).
                tray = TrayIconBuilder::new()
                    .with_menu(Box::new(menu.clone()))
                    .with_tooltip("markdown-viewer")
                    .with_icon(icon())
                    .build()
                    .map_err(|e| eprintln!("markdown-viewer: no tray icon: {e}"))
                    .ok();
                if tray.is_none() {
                    *control_flow = ControlFlow::ExitWithCode(crate::EXIT_ERROR);
                    return;
                }
                fill(&menu, &[]);
                check(&checker);
            }
            Event::NewEvents(StartCause::ResumeTimeReached { .. }) => check(&checker),
            Event::UserEvent(Ev::Viewers(list)) => {
                let now: Vec<(u16, String)> =
                    list.iter().map(|e| (e.port, e.target.clone())).collect();
                if shown.as_ref() != Some(&now) {
                    fill(&menu, &list);
                    shown = Some(now);
                }
                viewers = list;
            }
            Event::UserEvent(Ev::Menu(id)) => {
                let id = id.0;
                if id == "quit" {
                    *control_flow = ControlFlow::Exit;
                } else if id == "stop-all" {
                    let ports: Vec<u16> = viewers.iter().map(|e| e.port).collect();
                    let checker = checker.clone();
                    std::thread::spawn(move || {
                        for port in ports {
                            instances::stop(port);
                        }
                        refresh_soon(&checker);
                    });
                } else if let Some(port) =
                    id.strip_prefix("stop:").and_then(|p| p.parse::<u16>().ok())
                {
                    let checker = checker.clone();
                    std::thread::spawn(move || {
                        instances::stop(port);
                        refresh_soon(&checker);
                    });
                } else if let Some(port) =
                    id.strip_prefix("show:").and_then(|p| p.parse::<u16>().ok())
                    && let Some(entry) = viewers.iter().find(|e| e.port == port)
                {
                    show(entry);
                }
            }
            _ => {}
        }
    })
}

/// Windows opens a console for us when started at login: let it go, unless
/// a terminal shares it (run from a prompt, the messages stay there).
#[cfg(windows)]
fn free_console() {
    use windows_sys::Win32::System::Console::{FreeConsole, GetConsoleProcessList};
    let mut ids = [0u32; 2];
    // SAFETY: a buffer of the length given.
    let sharing = unsafe { GetConsoleProcessList(ids.as_mut_ptr(), ids.len() as u32) };
    if sharing == 1 {
        // SAFETY: detaching from our own console.
        unsafe { FreeConsole() };
    }
}

/// Look for running viewers off the event loop (each is asked, which can
/// take a moment).
fn check(proxy: &tao::event_loop::EventLoopProxy<Ev>) {
    let proxy = proxy.clone();
    std::thread::spawn(move || {
        let _ = proxy.send_event(Ev::Viewers(instances::running()));
    });
}

/// After stopping one: the list once it has gone.
fn refresh_soon(proxy: &tao::event_loop::EventLoopProxy<Ev>) {
    std::thread::sleep(Duration::from_millis(800));
    let _ = proxy.send_event(Ev::Viewers(instances::running()));
}

/// Bring a viewer forward: its window (native viewers), or its page in
/// the browser.
fn show(entry: &Entry) {
    let url = format!("http://127.0.0.1:{}/", entry.port);
    let native = entry.native_root.is_some();
    std::thread::spawn(move || {
        if native && instances::send_window(&url, None, None) {
            return;
        }
        if !crate::browser::focus(&url, None) {
            let _ = crate::browser::open(&url, None, crate::browser::Mode::App);
        }
    });
}

/// The menu: one submenu per viewer (Show, Stop), then Stop All and Quit.
fn fill(menu: &Menu, viewers: &[Entry]) {
    while menu.remove_at(0).is_some() {}
    let home = crate::platform::home();
    if viewers.is_empty() {
        let _ = menu.append(&MenuItem::new("No viewers running", false, None));
    }
    for e in viewers {
        let label = describe(
            Path::new(&e.target),
            home.as_deref(),
            e.native_root.is_some(),
        );
        let sub = Submenu::new(label.replace('&', "&&"), true);
        let _ = sub.append_items(&[
            &MenuItem::with_id(format!("show:{}", e.port), "Show", true, None),
            &MenuItem::with_id(format!("stop:{}", e.port), "Stop", true, None),
        ]);
        let _ = menu.append(&sub);
    }
    let _ = menu.append_items(&[
        &PredefinedMenuItem::separator(),
        &MenuItem::with_id("stop-all", "Stop All", !viewers.is_empty(), None),
        &MenuItem::with_id("quit", "Quit markdown-viewer Tray", true, None),
    ]);
}

/// "notes.md — ~/Documents" (and "window" for native viewers).
fn describe(target: &Path, home: Option<&Path>, native: bool) -> String {
    let name = target
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| target.display().to_string());
    let folder = target
        .parent()
        .map(|p| match home.and_then(|h| p.strip_prefix(h).ok()) {
            Some(rel) if rel.as_os_str().is_empty() => "~".to_string(),
            Some(rel) => format!("~/{}", rel.display()),
            None => p.display().to_string(),
        });
    let mut label = match folder {
        Some(f) if !f.is_empty() => format!("{name}  —  {f}"),
        _ => name,
    };
    if native {
        label.push_str("  (window)");
    }
    label
}

/// The app icon, small.
fn icon() -> Icon {
    static PNG: &[u8] = include_bytes!("../assets/icon-64.png");
    let decoded = (|| {
        let mut reader = png::Decoder::new(std::io::Cursor::new(PNG))
            .read_info()
            .ok()?;
        let mut rgba = vec![0; reader.output_buffer_size()?];
        let info = reader.next_frame(&mut rgba).ok()?;
        rgba.truncate(info.buffer_size());
        Icon::from_rgba(rgba, info.width, info.height).ok()
    })();
    decoded.unwrap_or_else(|| Icon::from_rgba(vec![0; 4], 1, 1).expect("a 1×1 icon"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn viewers_are_named_by_file_and_folder() {
        let home = Path::new("/home/me");
        assert_eq!(
            describe(Path::new("/home/me/notes/a.md"), Some(home), false),
            "a.md  —  ~/notes"
        );
        assert_eq!(
            describe(Path::new("/home/me/a.md"), Some(home), true),
            "a.md  —  ~  (window)"
        );
        assert_eq!(
            describe(Path::new("/srv/docs"), Some(home), false),
            "docs  —  /srv"
        );
    }

    #[test]
    fn the_icon_decodes() {
        let _ = icon();
    }
}
