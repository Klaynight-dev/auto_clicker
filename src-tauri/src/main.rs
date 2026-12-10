#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod clicker;

use clicker::Config;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState, hotkey::HotKey};
use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};
use tauri::window::Color;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, State, Theme, WebviewWindow};

#[derive(Default)]
struct Running(Arc<AtomicBool>);

/// The manager is only ever touched from the main thread (sync commands run there), so Send is safe.
struct Mgr(GlobalHotKeyManager);
unsafe impl Send for Mgr {}

struct Hotkeys {
    mgr: Mutex<Mgr>,
    bound: Arc<Mutex<Vec<(HotKey, String)>>>, // hotkey → name the UI gave it ("clic", "macro")
}

/// Replaces every global hotkey: `keys` = [(name, "ctrl+KeyA")…]. The UI gets the name back in "hotkey".
#[tauri::command]
fn set_hotkeys(keys: Vec<(String, String)>, hk: State<Hotkeys>) -> Result<(), String> {
    let mgr = hk.mgr.lock().unwrap();
    let mut bound = hk.bound.lock().unwrap();
    for (k, _) in bound.drain(..) {
        let _ = mgr.0.unregister(k);
    }
    let mut err = None;
    for (name, key) in keys {
        let r = key.parse::<HotKey>().map_err(|e| e.to_string()).and_then(|k| {
            mgr.0.register(k).map_err(|e| format!("{key} : {e}"))?;
            bound.push((k, name));
            Ok(())
        });
        err = err.or(r.err());
    }
    err.map_or(Ok(()), Err)
}

#[tauri::command]
fn start(cfg: Config, app: AppHandle, running: State<Running>) {
    if running.0.swap(true, Ordering::SeqCst) {
        return; // already running
    }
    let done = app.clone();
    clicker::spawn(cfg, running.0.clone(), move || {
        let _ = done.emit("running", false);
    });
    let _ = app.emit("running", true);
}

#[tauri::command]
fn stop(running: State<Running>) {
    running.0.store(false, Ordering::SeqCst); // worker emits "running": false
}

/// The window starts hidden; the page calls this as soon as it starts (inline script in index.html).
#[tauri::command]
fn ready(win: WebviewWindow) {
    let _ = win.show();
}

#[tauri::command]
fn cursor() -> Option<(i32, i32)> {
    clicker::cursor()
}

/// Pinned = tiny always-on-top window parked in a work-area corner ("tl", "tr", "bl", "br"); unpinned = back to normal.
#[tauri::command]
fn pin(on: bool, corner: String, win: WebviewWindow) -> Result<(), String> {
    let e = |e: tauri::Error| e.to_string();
    let (w, h) = if on { (260.0, 170.0) } else { (900.0, 600.0) };
    win.set_always_on_top(on).map_err(e)?;
    win.set_size(LogicalSize::new(w, h)).map_err(e)?;
    let Some(m) = win.current_monitor().map_err(e)?.filter(|_| on) else {
        return win.center().map_err(e);
    };
    let (s, a) = (m.scale_factor(), m.work_area());
    let (pw, ph, gap) = ((w * s) as i32, (h * s) as i32, (12.0 * s) as i32);
    let (aw, ah) = (a.size.width as i32, a.size.height as i32);
    let x = a.position.x + if corner.ends_with('r') { aw - pw - gap } else { gap };
    let y = a.position.y + if corner.starts_with('b') { ah - ph - gap } else { gap };
    win.set_position(PhysicalPosition::new(x, y)).map_err(e)
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(Running::default())
        .invoke_handler(tauri::generate_handler![start, stop, cursor, ready, set_hotkeys, pin])
        .setup(|app| {
            // Native background matching the page, so the window never flashes white while the webview loads.
            if let Some(w) = app.get_webview_window("main") {
                let c = match w.theme() {
                    Ok(Theme::Light) => Color(246, 244, 239, 255),
                    _ => Color(18, 17, 24, 255),
                };
                let _ = w.set_background_color(Some(c));
            }
            // The UI owns the config and the key bindings (set_hotkeys); a hotkey press just tells it which one fired.
            let bound = Arc::new(Mutex::new(Vec::new()));
            app.manage(Hotkeys { mgr: Mutex::new(Mgr(GlobalHotKeyManager::new()?)), bound: bound.clone() });
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                for e in GlobalHotKeyEvent::receiver() {
                    if e.state != HotKeyState::Pressed { continue; }
                    let name = bound.lock().unwrap().iter().find(|(k, _)| k.id() == e.id).map(|(_, n)| n.clone());
                    if let Some(n) = name {
                        let _ = handle.emit("hotkey", n);
                    }
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("tauri error");
}
