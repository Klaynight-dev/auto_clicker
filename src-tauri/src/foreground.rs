//! Tells the UI which program is in front ("foreground" event), for profiles per application. Our own windows are skipped.
use std::sync::Mutex;
use tauri::Emitter;
use windows_sys::Win32::{Foundation::HWND, System::Threading::GetCurrentProcessId, UI::{Accessibility::*, WindowsAndMessaging::*}};

static LAST: Mutex<Option<String>> = Mutex::new(None);

fn seen(hwnd: HWND) {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(hwnd, &mut pid) };
    if pid == unsafe { GetCurrentProcessId() } { return; }
    let Some(exe) = crate::clicker::exe_of(hwnd) else { return };
    let mut last = LAST.lock().unwrap();
    if last.as_ref() == Some(&exe) { return; }
    *last = Some(exe.clone());
    drop(last);
    if let Some(app) = crate::APP.get() { let _ = app.emit("foreground", exe); }
}

unsafe extern "system" fn changed(_: HWINEVENTHOOK, _: u32, hwnd: HWND, _: i32, _: i32, _: u32, _: u32) {
    seen(hwnd);
}

/// Call from a thread that pumps messages: that is where the events are delivered.
pub fn watch() {
    unsafe {
        SetWinEventHook(EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND, std::ptr::null_mut(), Some(changed), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS);
        seen(GetForegroundWindow());
    }
}

/// Exe name (lowercase) of the last program in front that was not us.
#[tauri::command]
pub fn foreground_app() -> Option<String> {
    LAST.lock().unwrap().clone()
}
