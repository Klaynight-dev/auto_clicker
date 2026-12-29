//! Macro recorder: the user's real clicks, drags, wheel and keys, with the delays between them. Injected input, our own
//! windows and the bound hotkeys are left out. The hooks exist only while recording; events stay in memory.
use crate::clicker::{Action, Btn, code_of};
use std::ptr::{null, null_mut};
use std::sync::{Mutex, mpsc};
use windows_sys::Win32::{Foundation::{HWND, LPARAM, LRESULT, WPARAM}, System::{LibraryLoader::GetModuleHandleW, Threading::{GetCurrentProcessId, GetCurrentThreadId}}};
use windows_sys::Win32::UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*};

const MAX_EVENTS: usize = 5000;

enum Ev {
    Down { button: Btn, at: (i32, i32), t: u32 },
    Up { button: Btn, at: (i32, i32), t: u32 },
    Wheel { at: (i32, i32), dx: i32, dy: i32, t: u32 }, // raw units (120 per notch), already in our sign convention
    Key { combo: String, t: u32 },
}

struct Rec { thread: u32, events: Vec<Ev> }
static REC: Mutex<Option<Rec>> = Mutex::new(None);
static IGNORED: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The hotkeys currently bound, as the UI names them.
pub fn set_ignored(keys: Vec<String>) {
    *IGNORED.lock().unwrap() = keys;
}

/// A mouse hotkey takes its button whatever the modifiers (as the hotkey hook does); a keyboard one needs the same set.
fn ignored(combo: &str, keys: &[String]) -> bool {
    let parts = |s: &str| {
        let mut p: Vec<String> = s.split('+').map(String::from).collect();
        if let Some(mouse) = p.iter().position(|x| x.starts_with("Mouse")) { return vec![p.swap_remove(mouse)]; }
        p.sort();
        p
    };
    let got = parts(combo);
    keys.iter().any(|k| parts(k) == got)
}

fn own(hwnd: HWND) -> bool {
    let mut pid = 0;
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
        pid == GetCurrentProcessId()
    }
}

fn add(e: Ev) {
    if let Some(r) = REC.lock().unwrap().as_mut() {
        if r.events.len() < MAX_EVENTS { r.events.push(e); }
    }
}

unsafe extern "system" fn mouse(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let ms = unsafe { &*(l as *const MSLLHOOKSTRUCT) };
        let m = w as u32;
        if ms.flags & LLMHF_INJECTED == 0 && m != WM_MOUSEMOVE && !own(unsafe { GetAncestor(WindowFromPoint(ms.pt), GA_ROOT) }) {
            let (at, t) = ((ms.pt.x, ms.pt.y), ms.time);
            let delta = (ms.mouseData >> 16) as i16 as i32;
            let button = match m {
                WM_LBUTTONDOWN | WM_LBUTTONUP => Some((Btn::Left, "Mouse0")),
                WM_MBUTTONDOWN | WM_MBUTTONUP => Some((Btn::Middle, "Mouse1")),
                WM_RBUTTONDOWN | WM_RBUTTONUP => Some((Btn::Right, "Mouse2")),
                _ => None,
            };
            match (button, m) {
                (Some((button, name)), _) if !ignored(name, &IGNORED.lock().unwrap()) => {
                    add(if matches!(m, WM_LBUTTONDOWN | WM_MBUTTONDOWN | WM_RBUTTONDOWN) { Ev::Down { button, at, t } } else { Ev::Up { button, at, t } });
                }
                (None, WM_MOUSEWHEEL) => add(Ev::Wheel { at, dx: 0, dy: -delta, t }), // Windows: positive = up
                (None, WM_MOUSEHWHEEL) => add(Ev::Wheel { at, dx: delta, dy: 0, t }),
                _ => {}
            }
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, w, l) }
}

unsafe extern "system" fn keyboard(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 && matches!(w as u32, WM_KEYDOWN | WM_SYSKEYDOWN) {
        let k = unsafe { &*(l as *const KBDLLHOOKSTRUCT) };
        let down = |vk: u16| unsafe { GetAsyncKeyState(vk as i32) } < 0;
        let scan = k.scanCode as u16 | if k.flags & LLKHF_EXTENDED != 0 { enigo::EXT } else { 0 };
        // Win shortcuts cannot be replayed: recording only their letter would be wrong.
        if k.flags & LLKHF_INJECTED == 0 && !own(unsafe { GetForegroundWindow() }) && !down(VK_LWIN) && !down(VK_RWIN) {
            if let Some(name) = code_of(scan) {
                let mut combo: String = [(VK_CONTROL, "ctrl+"), (VK_MENU, "alt+"), (VK_SHIFT, "shift+")].iter().filter(|m| down(m.0)).map(|m| m.1).collect();
                combo += &name;
                if !ignored(&combo, &IGNORED.lock().unwrap()) { add(Ev::Key { combo, t: k.time }); }
            }
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, w, l) }
}

pub fn start() -> Result<(), String> {
    stop();
    let (ready, installed) = mpsc::channel();
    std::thread::spawn(move || unsafe {
        // The queue WM_QUIT is posted to, created before the hooks: they call into our windows, which wait for `ready`.
        let mut msg = std::mem::zeroed();
        PeekMessageW(&mut msg, null_mut(), 0, 0, PM_NOREMOVE);
        let module = GetModuleHandleW(null());
        let m = SetWindowsHookExW(WH_MOUSE_LL, Some(mouse), module, 0);
        let k = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard), module, 0);
        if !m.is_null() && !k.is_null() {
            *REC.lock().unwrap() = Some(Rec { thread: GetCurrentThreadId(), events: Vec::new() });
            let _ = ready.send(true);
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {}
        } else {
            let _ = ready.send(false);
        }
        if !m.is_null() { UnhookWindowsHookEx(m); }
        if !k.is_null() { UnhookWindowsHookEx(k); }
    });
    if installed.recv() == Ok(true) { Ok(()) } else { Err("hook".into()) }
}

/// Removes the hooks and returns what was recorded.
pub fn stop() -> Vec<Action> {
    let Some(r) = REC.lock().unwrap().take() else { return Vec::new() };
    unsafe { PostThreadMessageW(r.thread, WM_QUIT, 0, 0) };
    build(r.events, unsafe { GetSystemMetrics(SM_CXDRAG) }.max(4))
}

/// Adds the pause since the previous action, then the action. Pauses before the first and after the last are dropped.
fn push(out: &mut Vec<Action>, end: &mut Option<u32>, from: u32, to: u32, a: Action) {
    let gap = end.map_or(0, |end| from.saturating_sub(end));
    if gap >= 10 { out.push(Action::Wait { ms: gap as u64 }); }
    out.push(a);
    *end = Some(to);
}

/// A press and release closer than `slack` px is a click, further is a drag. Wheel ticks in a burst become one scroll.
fn build(events: Vec<Ev>, slack: i32) -> Vec<Action> {
    let (mut out, mut end) = (Vec::new(), None);
    let mut held: Vec<(Btn, (i32, i32), u32)> = Vec::new();
    let mut events = events.into_iter().peekable();
    while let Some(e) = events.next() {
        match e {
            Ev::Down { button, at, t } => {
                held.retain(|h| h.0 != button);
                held.push((button, at, t));
            }
            Ev::Up { button, at, t } => {
                // No matching press (it was on our window, or before recording): nothing to replay.
                let Some(i) = held.iter().position(|h| h.0 == button) else { continue };
                let (_, (x, y), from) = held.remove(i);
                let a = if (at.0 - x).abs() <= slack && (at.1 - y).abs() <= slack {
                    Action::Click { x, y, button }
                } else {
                    Action::Drag { x, y, x2: at.0, y2: at.1, button, ms: t.saturating_sub(from).clamp(50, 60_000) as u64 }
                };
                push(&mut out, &mut end, from, t, a);
            }
            Ev::Wheel { at, mut dx, mut dy, t } => {
                let mut last = t;
                while let Some(&Ev::Wheel { at: a, dx: x, dy: y, t }) = events.peek() {
                    if a != at || t.saturating_sub(last) > 200 { break; }
                    (dx, dy, last) = (dx + x, dy + y, t);
                    events.next();
                }
                let notches = |v: i32| (v as f64 / 120.0).round() as i32;
                if (notches(dx), notches(dy)) != (0, 0) {
                    push(&mut out, &mut end, t, last, Action::Scroll { x: at.0, y: at.1, dx: notches(dx), dy: notches(dy) });
                }
            }
            Ev::Key { combo, t } => push(&mut out, &mut end, t, t, Action::Key { combo }),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_become_actions_with_delays() {
        let left = Btn::Left;
        let got = build(vec![
            Ev::Up { button: left, at: (0, 0), t: 50 }, // release of the click that started the recording
            Ev::Down { button: left, at: (10, 10), t: 100 }, Ev::Up { button: left, at: (11, 10), t: 160 },
            Ev::Down { button: left, at: (10, 10), t: 660 }, Ev::Up { button: left, at: (90, 40), t: 960 },
            Ev::Wheel { at: (5, 5), dx: 0, dy: 120, t: 1000 }, Ev::Wheel { at: (5, 5), dx: 0, dy: 120, t: 1050 },
            Ev::Key { combo: "ctrl+KeyS".into(), t: 2050 },
        ], 4);
        assert_eq!(got, vec![
            Action::Click { x: 10, y: 10, button: left },
            Action::Wait { ms: 500 },
            Action::Drag { x: 10, y: 10, x2: 90, y2: 40, button: left, ms: 300 },
            Action::Wait { ms: 40 },
            Action::Scroll { x: 5, y: 5, dx: 0, dy: 2 },
            Action::Wait { ms: 1000 },
            Action::Key { combo: "ctrl+KeyS".into() },
        ]);
    }

    #[test]
    fn bound_hotkeys_are_left_out() {
        let keys = ["F1".to_string(), "shift+ctrl+KeyR".into(), "ctrl+Mouse1".into()];
        assert!(ignored("F1", &keys) && ignored("ctrl+shift+KeyR", &keys) && ignored("Mouse1", &keys));
        assert!(!ignored("shift+F1", &keys) && !ignored("KeyR", &keys) && !ignored("Mouse0", &keys));
    }
}
