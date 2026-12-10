#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod clicker;

use clicker::Config;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState, hotkey::{Code, HotKey}};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use tauri::window::Color;
use tauri::{AppHandle, Emitter, Manager, State, Theme, WebviewWindow};

#[derive(Default)]
struct Running(Arc<AtomicBool>);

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

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .manage(Running::default())
        .invoke_handler(tauri::generate_handler![start, stop, cursor, ready])
        .setup(|app| {
            // Native background matching the page, so the window never flashes white while the webview loads.
            if let Some(w) = app.get_webview_window("main") {
                let c = match w.theme() {
                    Ok(Theme::Light) => Color(246, 244, 239, 255),
                    _ => Color(18, 17, 24, 255),
                };
                let _ = w.set_background_color(Some(c));
            }
            // The UI owns the config, so F1 just tells it to toggle.
            let mgr = GlobalHotKeyManager::new()?;
            // F1 déjà pris par une autre appli : l'app s'ouvre quand même (le bouton reste utilisable).
            let _ = mgr.register(HotKey::new(None, Code::F1));
            Box::leak(Box::new(mgr)); // must outlive the app or F1 stops working
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                for e in GlobalHotKeyEvent::receiver() {
                    if e.state == HotKeyState::Pressed {
                        let _ = handle.emit("hotkey", ());
                    }
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("tauri error");
}
