#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod apps;
mod clicker;
mod picker;

use clicker::Config;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState, hotkey::HotKey};
use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::window::Color;
use tauri::WindowEvent;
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
    let (done, steps) = (app.clone(), app.clone());
    clicker::spawn(cfg, running.0.clone(), move |i, cycle| { let _ = steps.emit("step", (i, cycle)); }, move || {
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

/// Next left click anywhere (except on our window) is swallowed and sent back as "picked" [x, y].
#[tauri::command]
fn pick_click(app: AppHandle, win: WebviewWindow) -> Result<(), String> {
    let hwnd = win.hwnd().map_err(|e| e.to_string())?.0 as isize;
    picker::pick(hwnd, Box::new(move |p| { let _ = app.emit("picked", p); }));
    Ok(())
}

/// Native "open file" dialog (programs, shortcuts, any file); None if cancelled.
#[tauri::command]
async fn pick_app(win: WebviewWindow) -> Option<String> {
    let f = rfd::AsyncFileDialog::new().set_parent(&win).set_title("Choisir un programme ou un fichier").pick_file().await?;
    Some(f.path().to_string_lossy().into_owned())
}

/// Installed programs found in the Start Menu: [(name, path)].
#[tauri::command]
async fn list_apps() -> Vec<(String, String)> {
    apps::installed()
}

#[tauri::command]
fn cancel_pick() {
    picker::cancel();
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
        .invoke_handler(tauri::generate_handler![start, stop, cursor, ready, set_hotkeys, pin, pick_click, cancel_pick, pick_app, list_apps])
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
            // Tray icon: the app lives on in the background; left click or "Ouvrir" shows the window, "Quitter" exits.
            let show = |a: &AppHandle| if let Some(w) = a.get_webview_window("main") { let _ = w.show(); let _ = w.unminimize(); let _ = w.set_focus(); };
            let menu = Menu::with_items(app, &[
                &MenuItem::with_id(app, "open", "Ouvrir", true, None::<&str>)?,
                &MenuItem::with_id(app, "quit", "Quitter", true, None::<&str>)?,
            ])?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Auto Clicker")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(move |a, e| match e.id.as_ref() { "open" => show(a), _ => a.exit(0) })
                .on_tray_icon_event(move |t, e| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e { show(t.app_handle()) }
                })
                .build(app)?;
            Ok(())
        })
        .on_window_event(|w, e| {
            if let WindowEvent::CloseRequested { api, .. } = e {
                api.prevent_close(); // closing = hide to tray
                let _ = w.hide();
            }
        })
        .run(tauri::generate_context!())
        .expect("tauri error");
}
