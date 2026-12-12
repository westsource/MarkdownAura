//! App assembly: state, plugins, the command surface, and CLI handling.

mod commands;
mod defaultapp;
mod diag;
mod emphasis;
mod engines;
mod error;
mod fs_ops;
#[cfg(target_os = "macos")]
mod mac_drag;
mod markdown;
mod session;
mod trail;
mod watcher;

/// CommonMark / GFM conformance against the vendored spec fixtures (IMPL.md §10). Test-only: the
/// fixtures are CC-BY-SA 4.0 test data and nothing in it ships.
#[cfg(test)]
mod spec;

pub use error::ApiError;

use std::path::PathBuf;
use std::sync::Mutex;

use serde::Serialize;
use tauri::{Emitter, Manager, WebviewUrl, WebviewWindowBuilder};

use watcher::{FsWatcher, SelfWrites};

/// Emitted to the running window when a second launch hands over a path.
pub const OPEN_EVENT: &str = "app://open";

#[derive(Debug, Clone, Default)]
pub struct Startup {
    pub target: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StartupInfo {
    pub path: Option<String>,
}

pub struct AppState {
    pub startup: Mutex<Startup>,
    /// macOS only. `RunEvent::Opened` can arrive before the frontend mounts its listener (the
    /// launch-time Apple event), so paths are buffered until the frontend calls `frontend_ready`;
    /// after that they go straight out as OPEN_EVENT. `startup_target` also drains the buffer,
    /// which covers an event that lands between boot's listener mount and its ready call.
    #[cfg(target_os = "macos")]
    pub mac_open: Mutex<MacOpen>,
}

#[cfg(target_os = "macos")]
#[derive(Default)]
pub struct MacOpen {
    pub ready: bool,
    pub pending: Vec<PathBuf>,
}

/// The watcher is optional on purpose: if it cannot be created the app should still read
/// markdown, it just cannot promise live reload. `None` is a state, not a panic.
pub struct WatcherState(pub Mutex<Option<FsWatcher>>);

/// `markdownaura <folder|file>`. The first non-flag argument wins; unknown flags are ignored.
fn parse_args<I: Iterator<Item = String>>(args: I) -> Startup {
    let mut startup = Startup::default();
    for arg in args {
        match arg.as_str() {
            other if other.starts_with('-') => {
                // Unknown flags are ignored rather than fatal: a stray argument from a shell
                // integration must not stop the window from opening.
            }
            // Absolute from here on: the watcher reports absolute paths, so a relative target would
            // silently lose live reload (see `fs_ops::absolute`).
            other if startup.target.is_none() => {
                startup.target = Some(crate::fs_ops::absolute(std::path::Path::new(other)))
            }
            _ => {}
        }
    }
    startup
}

pub fn run() {
    // First statement, before any Tauri type exists: a panic inside plugin init or the window
    // build is exactly the kind of failure this has to capture (IMPL.md §13.2).
    diag::init();
    let startup = parse_args(std::env::args().skip(1));

    // The boot breadcrumb. Paths and counts only — argv is a document path at most (IMPL.md §13.9).
    crate::diag_info!("app", "start", {
        "version": env!("CARGO_PKG_VERSION"),
        "pid": std::process::id(),
        "os": std::env::consts::OS,
        "arch": std::env::consts::ARCH,
        "exe": std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_default(),
        "log_dir": diag::dir().display().to_string(),
        "browser_args": std::env::var_os("MARKDOWNAURA_BROWSER_ARGS").is_some(),
        "argv": std::env::args_os().skip(1).map(|a| a.to_string_lossy().into_owned()).collect::<Vec<_>>(),
    });

    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build());

    #[cfg(desktop)]
    {
        // Without this, "Open with MarkdownAura" on a .md starts a new window per file. The plugin
        // covers Windows, Linux and macOS: on Linux it goes through the session D-Bus (a Flatpak or
        // Snap package whose id differs from the app identifier has to set `DBUS_ID` — see the
        // plugin's README), so nothing extra is needed here.
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            let forwarded = parse_args(argv.into_iter().skip(1));
            if let Some(path) = forwarded.target {
                let _ = app.emit(OPEN_EVENT, path.display().to_string());
            }
            if let Some(window) = app.get_webview_window("main") {
                let _ = window.set_focus();
            }
        }));
    }

    builder
        .manage(AppState {
            startup: Mutex::new(startup),
            #[cfg(target_os = "macos")]
            mac_open: Mutex::new(MacOpen::default()),
        })
        .manage(WatcherState(Mutex::new(None)))
        .manage(SelfWrites::default())
        .setup(|app| {
            // The single-instance plugin has already decided this process owns the window, so this
            // is the earliest safe point to record the run marker (IMPL.md §13.5).
            diag::mark_running();

            // The window is created here rather than in tauri.conf.json because one of its
            // settings cannot be static: on restricted sessions (remote desktop, some
            // sandboxes) the WebView2 browser process crashes at startup — one Crashpad dump per
            // launch, no webview2 process left alive, and a window that is a perfectly sized
            // empty shell. `--no-sandbox` fixes it there, and it is exactly the flag that must
            // never be a shipped default.
            //
            // So it is opt-in through the environment, and nothing else about the window differs
            // between the two paths. On a normal desktop the variable is unset and the sandbox
            // stays on.
            let mut window = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("MarkdownAura")
                .inner_size(1200.0, 800.0)
                .min_inner_size(720.0, 480.0)
                .center()
                .resizable(true)
                .decorations(false);
            // macOS keeps the native traffic lights: Overlay draws them over our own titlebar,
            // which reserves their room in CSS (`html.platform-mac`, main.ts) and hides the
            // hand-drawn min/max/close buttons. The inset is the gap above the 16px buttons:
            // (38 - 16) / 2 = 11 puts their centre on the bar's midline (y=19), level with the
            // mark and the tab text. hidden_title drops the native title text, which would
            // paint over the tab strip.
            #[cfg(target_os = "macos")]
            {
                window = window
                    .decorations(true)
                    .hidden_title(true)
                    .title_bar_style(tauri::TitleBarStyle::Overlay)
                    .traffic_light_position(tauri::LogicalPosition::new(13.0, 11.0));
            }
            // `drag_and_drop` is a Windows-only builder method — tauri gates it `#[cfg(windows)]`,
            // and it is a different switch from `disable_drag_drop_handler`. Elsewhere the handler
            // is what decides whether the WebView sees HTML5 drop events, and it is on by default,
            // so the frontend listens to Tauri's drag events on every platform (main.ts).
            #[cfg(windows)]
            {
                window = window.drag_and_drop(true);
            }

            // WebView2-only: WKWebView and WebKitGTK have no browser-args surface, so the
            // variable is a Windows escape hatch and is ignored elsewhere rather than misapplied.
            #[cfg(windows)]
            if let Ok(args) = std::env::var("MARKDOWNAURA_BROWSER_ARGS") {
                crate::diag_info!("app", "applying MARKDOWNAURA_BROWSER_ARGS", {"args": args});
                // Debug builds keep the stderr mirror: the console is the fast feedback loop there.
                #[cfg(debug_assertions)]
                eprintln!("MarkdownAura: applying MARKDOWNAURA_BROWSER_ARGS: {args}");
                window = window.additional_browser_args(&args);
            }

            let window = window.build()?;

            // Titlebar drag on macOS: the JS `data-tauri-drag-region` path goes through an async
            // IPC, and by the time `start_dragging` runs on the main thread the original mousedown
            // is no longer NSApp.currentEvent — performWindowDragWithEvent then has nothing to
            // track. tao's NSWindow subclass starts the drag synchronously inside sendEvent when
            // movableByWindowBackground is set, so the flag stays — but on its own it drags the
            // window from *any* left mouse-down, the rendered content included. mac_drag gates it
            // to the title bar band (mac_drag.rs).
            #[cfg(target_os = "macos")]
            {
                let ns_window = window.ns_window()? as *mut objc2_app_kit::NSWindow;
                unsafe {
                    (*ns_window).setMovableByWindowBackground(true);
                    mac_drag::install(ns_window);
                }

                // The builder's traffic_light_position inset is re-applied by tao/wry on redraw,
                // but AppKit re-lays the titlebar container on resize and the buttons drift back
                // to the top (measured: centre y=9 instead of 19). Pin them after every resize —
                // and once now. The button's superview is the NSTitlebarView, whose coordinates
                // are bottom-up: centre on the bar's midline (19 from top of the 38px bar) means
                // origin.y = container_h - 19 - button_h/2. x keeps AppKit's own spacing.
                unsafe fn pin_traffic_lights(win: &objc2_app_kit::NSWindow) {
                    for kind in [
                        objc2_app_kit::NSWindowButton::CloseButton,
                        objc2_app_kit::NSWindowButton::MiniaturizeButton,
                        objc2_app_kit::NSWindowButton::ZoomButton,
                    ] {
                        if let Some(button) = win.standardWindowButton(kind) {
                            let frame = button.frame();
                            let container_h = button
                                .superview()
                                .map(|v| v.frame().size.height)
                                .unwrap_or(38.0);
                            let y = container_h - 19.0 - frame.size.height / 2.0;
                            button.setFrameOrigin(objc2_foundation::NSPoint::new(frame.origin.x, y));
                        }
                    }
                }
                unsafe { pin_traffic_lights(&*ns_window) };
                let resize_win = window.clone();
                window.on_window_event(move |event| {
                    if matches!(event, tauri::WindowEvent::Resized(_) | tauri::WindowEvent::ScaleFactorChanged { .. }) {
                        if let Ok(ptr) = resize_win.ns_window() {
                            unsafe { pin_traffic_lights(&*(ptr as *mut objc2_app_kit::NSWindow)) };
                        }
                    }
                });
            }

            let handle = app.handle().clone();
            let watcher = match FsWatcher::new(handle) {
                Ok(w) => Some(w),
                Err(err) => {
                    // Degrade, do not die: the window opens without live reload.
                    crate::diag_warn!("watcher", "file watching is unavailable", {"err": err.to_string()});
                    #[cfg(debug_assertions)]
                    eprintln!("file watching is unavailable: {err}");
                    None
                }
            };
            *app.state::<WatcherState>().0.lock().expect("watcher lock") = watcher;

            // Compiled in at every level and inert unless the variable is set — the acceptance
            // hooks for the whole section (IMPL.md §13.11).
            if let Ok(kind) = std::env::var("MARKDOWNAURA_SELFTEST") {
                spawn_selftest(app.handle().clone(), kind);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::open_folder,
            commands::read_dir,
            commands::resolve_target,
            commands::read_file,
            commands::save_doc,
            commands::render_doc,
            commands::render_text,
            commands::reveal_in_explorer,
            commands::link_target,
            commands::watch_set,
            commands::watch_stop_all,
            commands::watcher_status,
            commands::session_load,
            commands::session_save,
            commands::engine_status,
            commands::startup_target,
            commands::note_recent,
            commands::trail_list,
            commands::trail_note,
            commands::trail_position,
            commands::trail_clear,
            commands::data_directory,
            commands::default_app_status,
            commands::set_default_app,
            commands::log_event,
            commands::set_log_level,
            commands::set_log_dir,
            commands::diag_status,
            commands::open_log_folder,
            commands::frontend_ready,
            commands::set_drag_band,
        ])
        .build(tauri::generate_context!())
        .expect("MarkdownAura failed to start")
        .run(|app, event| match event {
            // Finder hands documents over as Apple events, not argv: this is the macOS half of
            // "Open with MarkdownAura", and it arrives both at launch and while running. Each
            // file:// URL becomes the same OPEN_EVENT a second instance's argv produces.
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Opened { urls } => {
                let app_state = app.state::<AppState>();
                let mut state = app_state.mac_open.lock().expect("mac open lock");
                for url in urls {
                    if url.scheme() != "file" {
                        continue;
                    }
                    if let Ok(path) = url.to_file_path() {
                        crate::diag_info!("app", "open event", {"path": path.display().to_string(), "ready": state.ready});
                        if state.ready {
                            let _ = app.emit(OPEN_EVENT, path.display().to_string());
                        } else {
                            state.pending.push(path);
                        }
                    }
                }
                drop(state);
                if let Some(window) = app.get_webview_window("main") {
                    let _ = window.set_focus();
                }
            }
            // Dock click with no visible window: bring the existing one back rather than doing
            // nothing — the window is the app here, there is no second surface to show.
            #[cfg(target_os = "macos")]
            tauri::RunEvent::Reopen { has_visible_windows, .. } => {
                if !has_visible_windows {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.show();
                        let _ = window.set_focus();
                    }
                }
            }
            // `code` is `None` when the window's close button asked and `Some` when the exit was
            // programmatic (a relaunch), which is the one fact that separates the two in the log.
            tauri::RunEvent::ExitRequested { code, .. } => {
                crate::diag_info!("app", "exit requested", {"code": code});
                diag::mark_clean_exit();
            }
            tauri::RunEvent::Exit => diag::mark_clean_exit(),
            _ => {}
        });
}

/// `MARKDOWNAURA_SELFTEST=panic|abort|jserror`: 1500 ms after `setup` finishes it does exactly
/// that. The `selfcheck` line is written first so an intentional crash is never mistaken for a
/// real one. The delay lets the window paint and the front end connect, so `jserror` has somewhere
/// to throw.
fn spawn_selftest(app: tauri::AppHandle, kind: String) {
    let _ = std::thread::Builder::new()
        .name("markdownaura-selftest".to_string())
        .spawn(move || {
            std::thread::sleep(std::time::Duration::from_millis(1500));
            crate::diag_info!("selfcheck", "MARKDOWNAURA_SELFTEST", {"kind": kind});
            match kind.as_str() {
                "panic" => panic!("MARKDOWNAURA_SELFTEST"),
                "abort" => std::process::abort(),
                "jserror" => {
                    if let Some(window) = app.get_webview_window("main") {
                        let _ = window.eval("setTimeout(()=>{throw new Error('MARKDOWNAURA_SELFTEST')},1500)");
                    }
                }
                _ => {}
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Startup {
        parse_args(list.iter().map(|s| s.to_string()))
    }

    #[test]
    fn a_bare_path_is_the_target() {
        let s = args(&["E:\\notes"]);
        let target = s.target.expect("a target");
        // Absolute, and the tail is what the user typed. It is not compared for equality because the two
        // platforms read `E:\notes` differently: on Windows it is an absolute path that stays as it is, on
        // Unix it is one (legal) file *name*, so `absolute` prepends the working directory — which is the
        // right answer there. The Windows-only suite is why this went unnoticed until the Linux run.
        assert!(target.is_absolute(), "{target:?} should be absolute");
        assert!(
            target.file_name().unwrap().to_string_lossy().contains("notes"),
            "{target:?} should keep the name the user gave"
        );
    }

    #[test]
    fn a_relative_target_is_made_absolute() {
        // The watcher reports absolute paths (`notify` joins the root it resolved), so a tab holding a
        // relative one never matched an event: live reload was silently dead for a command-line launch,
        // and a file deleted under such a tab was never marked missing. Found 2026-10-08.
        let s = args(&["notes/README.md"]);
        let target = s.target.expect("a target");
        assert!(target.is_absolute(), "{target:?} should be absolute");
        assert!(target.ends_with("notes/README.md"), "{target:?} should keep the tail");
    }

    #[test]
    fn unknown_flags_are_ignored_and_do_not_become_a_path() {
        // `--last` used to be a flag; session restore is unconditional now, so it is just an
        // unknown argument like any other. Absolute + tail for the same reason as the test above.
        let s = args(&["--last", "E:\\notes\\README.md"]);
        let target = s.target.expect("a target");
        assert!(target.is_absolute(), "{target:?} should be absolute");
        assert!(
            target.file_name().unwrap().to_string_lossy().contains("README.md"),
            "{target:?} should keep the file name"
        );
        let s = args(&["--last"]);
        assert_eq!(s.target, None);
    }

    #[test]
    fn only_the_first_path_wins_and_unknown_flags_are_ignored() {
        let s = args(&["--wat", "one.md", "two.md"]);
        // The first path wins; it is absolute because `parse_args` resolves it (a relative target would
        // never match a watcher event, see `a_relative_target_is_made_absolute`).
        let target = s.target.expect("a target");
        assert!(target.is_absolute(), "{target:?} should be absolute");
        assert!(target.ends_with("one.md"), "{target:?} should be the first path");
    }
}
