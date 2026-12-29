#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod apps;
mod bg;
mod clicker;
mod estop;
mod files;
mod foreground;
mod icon;
mod picker;
mod record;
mod shot;
mod wallpaper;

use clicker::Config;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState, hotkey::{Code, HotKey}};
use std::sync::{Arc, Mutex, atomic::{AtomicBool, AtomicU8, Ordering}};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::window::Color;
use tauri::WindowEvent;
use tauri_plugin_autostart::ManagerExt;
use tauri::{AppHandle, Emitter, LogicalSize, Manager, PhysicalPosition, State, Theme, WebviewWindow};

/// Stop flag of the current (or last) run. Each run gets a fresh one, so a finished run's timers cannot stop the next.
#[derive(Default)]
struct Running(Mutex<Arc<AtomicBool>>);

/// Préférence « réduire dans la zone de notification » (la page l'envoie au démarrage et à chaque changement).
struct InTray(AtomicBool);

fn show_main(a: &AppHandle) {
    if let Some(w) = a.get_webview_window("main") { let _ = w.show(); let _ = w.unminimize(); let _ = w.set_focus(); }
}

#[tauri::command]
fn set_tray(on: bool, app: AppHandle, s: State<InTray>) {
    s.0.store(on, Ordering::SeqCst);
    if let Some(t) = app.tray_by_id("main") { let _ = t.set_visible(on); }
}

/// Clic dans le menu de l'icône (fenêtre « tray ») : "open", "quit" ou "close" (juste le refermer).
#[tauri::command]
fn tray_action(action: String, app: AppHandle) {
    if let Some(w) = app.get_webview_window("tray") { let _ = w.hide(); }
    match action.as_str() { "open" => show_main(&app), "quit" => app.exit(0), _ => {} }
}

/// Ouvre le menu à côté du curseur (en haut à gauche de lui si la barre est en bas), sans sortir de l'écran.
fn open_tray_menu(app: &AppHandle, cursor: PhysicalPosition<f64>) {
    let Some(w) = app.get_webview_window("tray") else { return };
    let Ok(size) = w.outer_size() else { return };
    let (mw, mh) = (size.width as f64, size.height as f64);
    let (mut x, mut y) = (cursor.x - mw, cursor.y - mh);
    if let Ok(Some(m)) = app.monitor_from_point(cursor.x, cursor.y) {
        let a = m.work_area();
        let (l, t) = (a.position.x as f64, a.position.y as f64);
        x = x.clamp(l, l + a.size.width as f64 - mw);
        y = if y < t { cursor.y } else { y }.clamp(t, t + a.size.height as f64 - mh);
    }
    let _ = w.set_position(PhysicalPosition::new(x, y));
    let _ = w.show();
    let _ = w.set_focus();
}

/// The manager is only ever touched from the main thread (sync commands run there), so Send is safe.
struct Mgr(GlobalHotKeyManager);
unsafe impl Send for Mgr {}

struct Hotkeys {
    mgr: Mutex<Mgr>,
    bound: Arc<Mutex<Vec<(HotKey, String)>>>, // hotkey → name the UI gave it ("clic", "macro")
}

#[link(name = "user32")]
unsafe extern "system" { fn MapVirtualKeyW(code: u32, map_type: u32) -> u32; }

/// Global hotkeys register a US-layout virtual key, but the UI gives the physical key (JS `code`): on AZERTY the key
/// at the US "Quote" position is another VK. Picks the code whose US VK is the one this layout puts at that position.
fn on_layout(k: HotKey) -> HotKey {
    const OEM: [(Code, u32, u32); 12] = [
        (Code::Semicolon, 0x27, 0xBA), (Code::Equal, 0x0D, 0xBB), (Code::Comma, 0x33, 0xBC), (Code::Minus, 0x0C, 0xBD),
        (Code::Period, 0x34, 0xBE), (Code::Slash, 0x35, 0xBF), (Code::Backquote, 0x29, 0xC0), (Code::BracketLeft, 0x1A, 0xDB),
        (Code::Backslash, 0x2B, 0xDC), (Code::BracketRight, 0x1B, 0xDD), (Code::Quote, 0x28, 0xDE), (Code::IntlBackslash, 0x56, 0xE2),
    ];
    let Some(&(_, scan, _)) = OEM.iter().find(|o| o.0 == k.key) else { return k };
    let vk = unsafe { MapVirtualKeyW(scan, 3) }; // MAPVK_VSC_TO_VK_EX
    OEM.iter().find(|o| o.2 == vk).map_or(k, |o| HotKey::new(Some(k.mods), o.0))
}

/// Mouse buttons used as hotkeys: (button, name the UI gave it). Button numbers are JS `button`: 1 middle, 3 back, 4 forward.
static MOUSE: Mutex<Vec<(u8, String)>> = Mutex::new(Vec::new());
static APP: std::sync::OnceLock<AppHandle> = std::sync::OnceLock::new();
/// Mouse button (0 left, 1 middle, 2 right) whose physical hold runs the clicker ("hold to click" with the mouse); 255 = off.
static HOLD: AtomicU8 = AtomicU8::new(255);

/// Low-level mouse hook: a bound button fires its hotkey (press and release) and is swallowed, so "back" doesn't navigate.
/// Events we inject ourselves (the auto clicker) are ignored.
unsafe extern "system" fn mouse_hook(code: i32, wp: usize, lp: isize) -> isize {
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    unsafe {
        if code >= 0 {
            let ms = &*(lp as *const MSLLHOOKSTRUCT);
            let m = wp as u32;
            if m == WM_MOUSEMOVE && ms.flags & LLMHF_INJECTED == 0 && estop::on_move((ms.pt.x, ms.pt.y)) {
                if let Some(app) = APP.get() { let _ = app.emit("emergency_stop", ()); }
            }
            let button = match m {
                WM_MBUTTONDOWN | WM_MBUTTONUP => Some(1u8),
                WM_XBUTTONDOWN | WM_XBUTTONUP => match ms.mouseData >> 16 { 1 => Some(3), 2 => Some(4), _ => None },
                _ => None,
            };
            if let (Some(b), 0) = (button, ms.flags & LLMHF_INJECTED) {
                let name = MOUSE.lock().unwrap().iter().find(|(k, _)| *k == b).map(|(_, n)| n.clone());
                if let (Some(n), Some(app)) = (name, APP.get()) {
                    let _ = app.emit(if m == WM_MBUTTONDOWN || m == WM_XBUTTONDOWN { "hotkey" } else { "hotkey_up" }, n);
                    return 1;
                }
            }
            // Holding the chosen button runs the clicker: not swallowed, the real click still goes through.
            let hold = match m {
                WM_LBUTTONDOWN => Some((0u8, true)), WM_LBUTTONUP => Some((0, false)),
                WM_MBUTTONDOWN => Some((1, true)), WM_MBUTTONUP => Some((1, false)),
                WM_RBUTTONDOWN => Some((2, true)), WM_RBUTTONUP => Some((2, false)),
                _ => None,
            };
            if let (Some((b, down)), 0) = (hold, ms.flags & LLMHF_INJECTED) {
                if b == HOLD.load(Ordering::Relaxed) {
                    if let Some(app) = APP.get() { let _ = app.emit("mouse_hold", down); }
                }
            }
        }
        CallNextHookEx(std::ptr::null_mut(), code, wp, lp)
    }
}

fn spawn_mouse_hook() {
    use windows_sys::Win32::{System::LibraryLoader::GetModuleHandleW, UI::WindowsAndMessaging::*};
    std::thread::spawn(|| unsafe {
        SetWindowsHookExW(WH_MOUSE_LL, Some(mouse_hook), GetModuleHandleW(std::ptr::null()), 0);
        foreground::watch(); // its events arrive through the same message loop
        let mut msg = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {} // the hook only runs while its thread pumps messages
    });
}

#[tauri::command]
fn set_hold_mouse(button: Option<u8>) {
    HOLD.store(button.unwrap_or(255), Ordering::Relaxed);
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
    let mut mouse = Vec::new();
    record::set_ignored(keys.iter().map(|(_, k)| k.clone()).collect());
    for (name, key) in keys {
        if let Some(b) = key.rsplit('+').next().and_then(|k| k.strip_prefix("Mouse")).and_then(|n| n.parse::<u8>().ok()) {
            mouse.push((b, name)); // not a keyboard hotkey: the mouse hook handles it
            continue;
        }
        let r = key.parse::<HotKey>().map(on_layout).map_err(|e| e.to_string()).and_then(|k| {
            if bound.iter().any(|(b, _)| *b == k) { return Err(format!("{key} : déjà utilisée par une autre action")); }
            mgr.0.register(k).map_err(|e| format!("{key} : {e}"))?;
            bound.push((k, name));
            Ok(())
        });
        err = err.or(r.err());
    }
    *MOUSE.lock().unwrap() = mouse;
    err.map_or(Ok(()), Err)
}

#[tauri::command]
fn start(cfg: Config, app: AppHandle, running: State<Running>) {
    let flag = {
        let mut current = running.0.lock().unwrap();
        if current.load(Ordering::SeqCst) {
            return; // already running
        }
        *current = Arc::new(AtomicBool::new(true));
        current.clone()
    };
    estop::arm(cfg.emergency_stop.then(|| flag.clone()));
    let (done, progress, mine) = (app.clone(), app.clone(), flag.clone());
    let _ = app.emit("running", true); // before the worker starts, so "countdown" and "step" come after it
    clicker::spawn(cfg, flag, move |p| {
        let _ = match p {
            clicker::Progress::Countdown(s) => progress.emit("countdown", s),
            clicker::Progress::Step(i, cycle) => progress.emit("step", (i, cycle)),
            clicker::Progress::ColorTimeout(i) => progress.emit("color_timeout", i),
        };
    }, move || {
        // Stopped then restarted before this run noticed: the new run is the one the UI shows.
        if Arc::ptr_eq(&done.state::<Running>().0.lock().unwrap(), &mine) {
            let _ = done.emit("running", false);
        }
    });
}

#[tauri::command]
fn stop(running: State<Running>) {
    running.0.lock().unwrap().store(false, Ordering::SeqCst); // worker emits "running": false
}

/// The window starts hidden; the page calls this as soon as it starts (inline script in index.html).
#[tauri::command]
fn ready(win: WebviewWindow) {
    // Focus too: after an update the new instance must come to the foreground, not just appear behind other windows.
    if win.label() != "main" { return; }
    // Launched by the OS at login: stay out of the way, minimized in the taskbar.
    if std::env::args().any(|a| a == "--autostart") { let _ = win.show(); let _ = win.minimize(); } else { show_main(win.app_handle()); }
}

#[tauri::command]
fn autostart_get(app: AppHandle) -> bool {
    app.autolaunch().is_enabled().unwrap_or(false)
}

#[tauri::command]
fn autostart_set(on: bool, app: AppHandle) -> Result<(), String> {
    let a = app.autolaunch();
    (if on { a.enable() } else { a.disable() }).map_err(|e| e.to_string())
}

#[tauri::command]
fn cursor() -> Option<(i32, i32)> {
    clicker::cursor()
}

/// "#rrggbb" of a screen pixel. The short wait lets a picker overlay disappear first.
#[tauri::command]
async fn pixel_color(x: i32, y: i32) -> Option<String> {
    std::thread::sleep(std::time::Duration::from_millis(150));
    shot::pixel(x, y).map(|[r, g, b]| format!("#{r:02x}{g:02x}{b:02x}"))
}

/// Records the user's input until `record_stop`. Nothing is stored or logged.
#[tauri::command]
fn record_start(app: AppHandle) -> Result<(), String> {
    record::start()?;
    let _ = app.emit("recording", true);
    Ok(())
}

/// The actions recorded since `record_start` (empty if none was running).
#[tauri::command]
fn record_stop(app: AppHandle) -> Vec<clicker::Action> {
    let actions = record::stop();
    let _ = app.emit("recording", false);
    actions
}

/// Next left click anywhere (except on our window) is swallowed and sent back as "picked" [x, y].
#[tauri::command]
fn pick_click(app: AppHandle, win: WebviewWindow) -> Result<(), String> {
    let hwnd = win.hwnd().map_err(|e| e.to_string())?.0 as isize;
    picker::pick(hwnd, Box::new(move |p| { let _ = app.emit("picked", p); }));
    Ok(())
}

/// Dim overlay over every monitor with a crosshair cursor: it catches the click, so the app underneath is never touched.
/// The click's screen position comes back as "picked" [x, y]; Esc or right click sends null. Returns a screenshot taken
/// without our own window, for the preview of where the click will land.
#[tauri::command]
async fn pick_screen(app: AppHandle) -> Result<Option<shot::Shot>, String> {
    let e = |e: tauri::Error| e.to_string();
    if let Some(w) = app.get_webview_window("picker") { let _ = w.close(); }
    let main = app.get_webview_window("main");
    if let Some(m) = &main { let _ = m.hide(); }
    std::thread::sleep(std::time::Duration::from_millis(220)); // let the window actually disappear before the capture
    let shot = shot::take(360);
    let (x, y, w, h) = shot::bounds();
    let win = tauri::WebviewWindowBuilder::new(&app, "picker", tauri::WebviewUrl::App("index.html#picker".into()))
        .decorations(false).transparent(true).shadow(false).resizable(false).always_on_top(true).skip_taskbar(true).visible(false).focused(true)
        .build().map_err(e)?;
    win.set_position(PhysicalPosition::new(x, y)).map_err(e)?;
    win.set_size(tauri::PhysicalSize::new(w as u32, h as u32)).map_err(e)?;
    if let Some(m) = &main { let _ = m.show(); } // back, under the overlay
    win.show().map_err(e)?;
    win.set_focus().map_err(e)?;
    Ok(shot)
}

#[tauri::command]
fn pick_screen_done(ok: bool, app: AppHandle) {
    let p = if ok { clicker::cursor() } else { None };
    if let Some(w) = app.get_webview_window("picker") { let _ = w.close(); }
    let _ = app.emit("picked", p);
}

/// Native "open file" dialog (programs, shortcuts, any file); None if cancelled.
#[tauri::command]
async fn pick_app(win: WebviewWindow) -> Option<String> {
    let f = rfd::AsyncFileDialog::new().set_parent(&win).set_title("Choisir un programme ou un fichier").pick_file().await?;
    Some(f.path().to_string_lossy().into_owned())
}

// ── Stockage des profils, macros et préférences : un fichier JSON dans le dossier de données (ou celui choisi dans les préférences) ──
const STORE: &str = "auto-clicker.json";

fn data_dir(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    app.path().app_data_dir().map_err(|e| e.to_string())
}

/// Dossier choisi par l'utilisateur, mémorisé dans `location.txt` à côté des données par défaut.
fn store_dir(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    let def = data_dir(app)?;
    let custom = std::fs::read_to_string(def.join("location.txt")).unwrap_or_default();
    let custom = custom.trim();
    Ok(if custom.is_empty() { def } else { custom.into() })
}

/// (contenu du fichier, dossier utilisé, dossier par défaut)
#[tauri::command]
fn load_store(app: AppHandle) -> Result<(Option<String>, String, String), String> {
    let dir = store_dir(&app)?;
    let data = std::fs::read_to_string(dir.join(STORE)).ok();
    Ok((data, dir.to_string_lossy().into_owned(), data_dir(&app)?.to_string_lossy().into_owned()))
}

#[tauri::command]
fn save_store(data: String, app: AppHandle) -> Result<(), String> {
    let dir = store_dir(&app)?;
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // Écrit puis renomme : un plantage en pleine écriture ne détruit pas le fichier existant.
    let tmp = dir.join(format!("{STORE}.tmp"));
    std::fs::write(&tmp, data).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, dir.join(STORE)).map_err(|e| e.to_string())
}

/// Change le dossier de stockage (None = dossier par défaut) et y emporte le fichier actuel s'il n'en a pas déjà un.
#[tauri::command]
fn set_store_dir(dir: Option<String>, app: AppHandle) -> Result<String, String> {
    let old = store_dir(&app)?;
    let def = data_dir(&app)?;
    let new = dir.filter(|d| !d.trim().is_empty()).map(std::path::PathBuf::from).unwrap_or_else(|| def.clone());
    std::fs::create_dir_all(&new).map_err(|e| e.to_string())?;
    if new != old && !new.join(STORE).exists() && old.join(STORE).exists() {
        std::fs::copy(old.join(STORE), new.join(STORE)).map_err(|e| e.to_string())?;
    }
    if new != old {
        bg::copy_all(&old, &new).map_err(|e| e.to_string())?;
    }
    std::fs::create_dir_all(&def).map_err(|e| e.to_string())?;
    std::fs::write(def.join("location.txt"), if new == def { String::new() } else { new.to_string_lossy().into_owned() }).map_err(|e| e.to_string())?;
    Ok(new.to_string_lossy().into_owned())
}

#[tauri::command]
async fn pick_dir(win: WebviewWindow) -> Option<String> {
    let f = rfd::AsyncFileDialog::new().set_parent(&win).set_title("Dossier de stockage").pick_folder().await?;
    Some(f.path().to_string_lossy().into_owned())
}

/// Installed programs found in the Start Menu: [(name, path)].
/// PNG data URL of the icon of a program, shortcut or file.
#[tauri::command]
async fn app_icon(path: String) -> Option<String> {
    icon::of(&path)
}

/// Opens the online documentation in the default browser. The URL is fixed: the webview cannot make us launch anything else.
#[tauri::command]
fn open_docs() {
    let _ = std::process::Command::new("explorer").arg("https://klaynight.fr/auto_clicker/docs/").spawn();
}

/// Programs showing a window right now: [(exe name, path)].
#[tauri::command]
async fn open_programs() -> Vec<(String, String)> {
    clicker::open_programs()
}

/// Program a Start Menu shortcut points to (the filter compares exe names, not shortcut names). None if it has no file target.
#[tauri::command]
async fn resolve_lnk(path: String) -> Option<String> {
    use std::os::windows::process::CommandExt;
    // The path goes through the environment: -Command would append an argument to the script text.
    // UTF-8 output, otherwise accents come back in the OEM code page.
    let out = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", "[Console]::OutputEncoding=[Text.Encoding]::UTF8;(New-Object -ComObject WScript.Shell).CreateShortcut($env:LNK_PATH).TargetPath"])
        .env("LNK_PATH", &path)
        .creation_flags(0x0800_0000) // CREATE_NO_WINDOW
        .output().ok()?;
    let t = String::from_utf8_lossy(&out.stdout).trim().to_string();
    t.to_lowercase().ends_with(".exe").then_some(t)
}

#[tauri::command]
async fn list_apps() -> Vec<(String, String)> {
    apps::installed()
}

#[tauri::command]
fn cancel_pick(app: AppHandle) {
    picker::cancel();
    if let Some(w) = app.get_webview_window("picker") { let _ = w.close(); }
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
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec!["--autostart"])))
        .manage(Running::default())
        .manage(InTray(AtomicBool::new(true)))
        .invoke_handler(tauri::generate_handler![start, stop, cursor, ready, set_hotkeys, set_hold_mouse, pin, pick_click, pick_screen, pick_screen_done, cancel_pick, pick_app, list_apps, bg::pick_image, bg::bg_import, bg::bg_read, bg::bg_remove, resolve_lnk, open_programs, open_docs, app_icon, set_tray, tray_action, autostart_get, autostart_set, load_store, save_store, set_store_dir, pick_dir, pixel_color, record_start, record_stop, files::export_json, files::import_json, foreground::foreground_app, wallpaper::wallpaper_frame])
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
            let _ = APP.set(app.handle().clone());
            spawn_mouse_hook();
            app.manage(Hotkeys { mgr: Mutex::new(Mgr(GlobalHotKeyManager::new()?)), bound: bound.clone() });
            let handle = app.handle().clone();
            std::thread::spawn(move || {
                for e in GlobalHotKeyEvent::receiver() {
                    let event = if e.state == HotKeyState::Pressed { "hotkey" } else { "hotkey_up" };
                    let name = bound.lock().unwrap().iter().find(|(k, _)| k.id() == e.id).map(|(_, n)| n.clone());
                    if let Some(n) = name {
                        let _ = handle.emit(event, n);
                    }
                }
            });
            // Tray icon: left click shows the window, right click opens our own menu (window "tray").
            TrayIconBuilder::with_id("main")
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("Auto Clicker")
                .on_tray_icon_event(|t, e| {
                    if let TrayIconEvent::Click { button, button_state: MouseButtonState::Up, position, .. } = e {
                        match button {
                            MouseButton::Left => show_main(t.app_handle()),
                            MouseButton::Right => open_tray_menu(t.app_handle(), position),
                            _ => {}
                        }
                    }
                })
                .build(app)?;
            Ok(())
        })
        .on_window_event(|w, e| match (w.label(), e) {
            ("main", WindowEvent::CloseRequested { api, .. }) => {
                if w.app_handle().state::<InTray>().0.load(Ordering::SeqCst) {
                    api.prevent_close(); // closing = hide to tray
                    let _ = w.hide();
                    // Never keep recording behind a hidden window.
                    record::stop();
                    let _ = w.app_handle().emit("recording", false);
                } else {
                    w.app_handle().exit(0); // the hidden "tray" window would otherwise keep the app alive
                }
            }
            ("tray", WindowEvent::Focused(false)) => { let _ = w.hide(); }
            _ => {}
        })
        .run(tauri::generate_context!())
        .expect("tauri error");
}

#[cfg(test)]
mod tests {
    #[test]
    fn shortcut_with_accents_resolves_to_its_exe() {
        let dir = std::env::temp_dir().join(format!("lnk test é {}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (exe, lnk) = (dir.join("Éditeur à côté.exe"), dir.join("Raccourci é.lnk"));
        std::fs::write(&exe, "").unwrap();
        let made = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", "$s=(New-Object -ComObject WScript.Shell).CreateShortcut($env:LNK);$s.TargetPath=$env:EXE;$s.Save()"])
            .env("LNK", &lnk)
            .env("EXE", &exe)
            .status()
            .unwrap();
        let got = tauri::async_runtime::block_on(super::resolve_lnk(lnk.to_string_lossy().into_owned()));
        // Comparés une fois canoniques : sur la CI, %TEMP% est en nom court (RUNNER~1) et le raccourci rend le nom long.
        let real = |p: &str| std::fs::canonicalize(p).ok();
        let (got, want) = (got.as_deref().and_then(real), real(exe.to_str().unwrap()));
        let _ = std::fs::remove_dir_all(&dir);
        assert!(made.success());
        assert!(want.is_some());
        assert_eq!(got, want);
    }
}
