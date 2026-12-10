#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod clicker;

use clicker::Config;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState, hotkey::{Code, HotKey}};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use tauri::{AppHandle, Emitter, State, WebviewWindow};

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

/// The window starts hidden; the UI calls this after its first paint so users never see a blank frame.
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
            // The UI owns the config, so F1 just tells it to toggle.
            let mgr = GlobalHotKeyManager::new()?;
            mgr.register(HotKey::new(None, Code::F1))?;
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
