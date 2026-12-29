use enigo::{Axis, Button, Direction, Enigo, Key, Keyboard, Mouse, Settings, EXT};
use rand::RngExt;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::thread::sleep;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Debug, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Btn { Left, Middle, Right }

/// One macro action. Click/Wait/Text/Key/Launch run in order; `combo` is "ctrl+alt+shift+KeyA" (same names as the hotkeys).
#[derive(Clone, PartialEq, Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Action {
    Click { x: i32, y: i32, button: Btn },
    Wait { ms: u64 },
    Text { text: String, #[serde(default)] enter: bool },
    Key { combo: String },
    Launch { path: String },
    /// Wheel notches at (x, y): dy > 0 scrolls down, dx > 0 right.
    Scroll { x: i32, y: i32, #[serde(default)] dx: i32, #[serde(default)] dy: i32 },
    Drag { x: i32, y: i32, x2: i32, y2: i32, button: Btn, #[serde(default = "drag_ms")] ms: u64 },
    Move { x: i32, y: i32 },
    /// Waits until the screen pixel matches `color` ("#rrggbb", per channel within `tolerance`). After `timeout` ms (0 = never) the run stops.
    WaitColor { x: i32, y: i32, color: String, #[serde(default = "tolerance")] tolerance: u8, #[serde(default = "color_timeout")] timeout: u64 },
}

fn drag_ms() -> u64 { 300 }
fn tolerance() -> u8 { 10 }
fn color_timeout() -> u64 { 10_000 }
fn yes() -> bool { true }

/// What a run reports while it goes.
pub enum Progress {
    Countdown(u64),      // seconds left before the first action (0 = starting)
    Step(usize, u32),    // macro action index, cycle
    ColorTimeout(usize), // index of the WaitColor action that gave up
}

#[derive(Clone, Copy, PartialEq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppMode { #[default] Off, White, Black }

/// Full path of the program owning a window.
fn exe_path(hwnd: windows_sys::Win32::Foundation::HWND) -> Option<String> {
    use windows_sys::Win32::{Foundation::CloseHandle, System::Threading::*, UI::WindowsAndMessaging::GetWindowThreadProcessId};
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        let h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if h.is_null() { return None; }
        let mut buf = [0u16; 520];
        let mut n = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut n) != 0;
        CloseHandle(h);
        ok.then(|| String::from_utf16_lossy(&buf[..n as usize]))
    }
}

fn file_name(path: &str) -> &str { path.rsplit(['\\', '/']).next().unwrap_or("") }

/// Exe name (lowercase) of the program owning a window.
pub fn exe_of(hwnd: windows_sys::Win32::Foundation::HWND) -> Option<String> {
    Some(file_name(&exe_path(hwnd)?).to_lowercase())
}

fn foreground_exe() -> Option<String> {
    exe_of(unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() })
}

/// Programs that currently show a window, as (exe name, full path), sorted and without duplicates.
pub fn open_programs() -> Vec<(String, String)> {
    use windows_sys::Win32::{Foundation::{HWND, LPARAM}, UI::WindowsAndMessaging::*};
    unsafe extern "system" fn each(h: HWND, out: LPARAM) -> i32 {
        unsafe {
            if IsWindowVisible(h) != 0 && GetWindowTextLengthW(h) > 0 && GetWindow(h, GW_OWNER).is_null() {
                if let Some(p) = exe_path(h) { (*(out as *mut Vec<String>)).push(p); }
            }
        }
        1
    }
    let mut paths: Vec<String> = Vec::new();
    unsafe { EnumWindows(Some(each), &mut paths as *mut _ as LPARAM) };
    let mut out: Vec<(String, String)> = paths.into_iter().map(|p| (file_name(&p).to_lowercase(), p)).collect();
    out.sort();
    out.dedup_by(|a, b| a.0 == b.0);
    out
}

/// Whether the app filter lets input through right now (unknown foreground program: whitelist blocks, blacklist allows).
fn allowed(c: &Config) -> bool {
    if c.app_mode == AppMode::Off { return true; }
    let listed = foreground_exe().is_some_and(|e| c.apps.iter().any(|a| file_name(a).eq_ignore_ascii_case(&e)));
    listed == (c.app_mode == AppMode::White)
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub hours: u64, pub mins: u64, pub secs: u64, pub millis: u64,
    pub button: Btn,
    pub double: bool,
    pub repeat: Option<u32>, // None = until stopped
    pub fixed: bool,
    pub x: i32, pub y: i32,
    pub interval_jitter: u32, // % of base interval
    pub pos_jitter: u32,      // px, fixed position only
    pub pauses: bool,
    #[serde(default)]
    pub app_mode: AppMode,
    #[serde(default)]
    pub apps: Vec<String>, // exe names or full paths; only the file name is compared
    #[serde(default)]
    pub steps: Vec<Action>, // non-empty = macro mode (only the jitter, app filter and `repeat` settings above are used, plus the three below)
    #[serde(default)]
    pub duration_ms: Option<u64>, // stop after this long, counted from the first action (None or 0 = no limit)
    #[serde(default)]
    pub start_delay_ms: u64,
    #[serde(default = "yes")]
    pub emergency_stop: bool, // the user pushing the cursor into a screen corner stops the run
}

fn button(b: Btn) -> Button {
    match b { Btn::Left => Button::Left, Btn::Middle => Button::Middle, Btn::Right => Button::Right }
}

pub fn cursor() -> Option<(i32, i32)> {
    Enigo::new(&Settings::default()).ok()?.location().ok()
}

/// Not enigo's absolute move: it maps to the primary monitor only (and rounds a pixel off). Physical virtual-desktop pixels, like `cursor()`.
fn move_to(x: i32, y: i32) {
    use windows_sys::Win32::UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::SetCursorPos};
    let mut nudge: INPUT = unsafe { std::mem::zeroed() };
    nudge.r#type = INPUT_MOUSE;
    nudge.Anonymous.mi.dwFlags = MOUSEEVENTF_MOVE;
    unsafe {
        SetCursorPos(x, y);
        // SetCursorPos injects no input; this zero-length move gives games reading raw input a real event.
        SendInput(1, &nudge, size_of::<INPUT>() as i32);
    }
}

/// Waits until `deadline`: sleeps in small slices (Stop reacts quickly), spins the last
/// 2 ms because Windows sleeps overshoot by up to ~15 ms, which capped the rate near 60/s.
fn wait_until(deadline: Instant, run: &AtomicBool) {
    while run.load(Ordering::SeqCst) {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() { break; }
        if left > Duration::from_millis(3) {
            sleep((left - Duration::from_millis(2)).min(Duration::from_millis(20)));
        } else {
            std::hint::spin_loop();
        }
    }
}

fn wait(ms: f64, run: &AtomicBool) {
    wait_until(Instant::now() + Duration::from_secs_f64(ms / 1000.0), run);
}

/// Sum of two uniforms: bell-shaped, so delays cluster near the mean like a human's.
fn bell(rng: &mut impl rand::Rng, spread: f64) -> f64 {
    (rng.random_range(-1.0..1.0) + rng.random_range(-1.0..1.0)) / 2.0 * spread
}

/// JS `KeyboardEvent.code` (physical position) → hardware scancode, sent as-is so layout and games' raw input see a real key.
fn scan_of(code: &str) -> Option<u16> {
    let row = |keys: &str, first: u16, k: char| keys.find(k).map(|i| first + i as u16);
    let one = |p: &str| code.strip_prefix(p).filter(|r| r.len() == 1).and_then(|r| r.chars().next());
    if let Some(k) = one("Key") {
        return row("QWERTYUIOP", 0x10, k).or(row("ASDFGHJKL", 0x1E, k)).or(row("ZXCVBNM", 0x2C, k));
    }
    if let Some(d) = one("Digit") {
        return row("1234567890", 0x02, d);
    }
    if let Some(n) = code.strip_prefix('F').and_then(|n| n.parse::<u16>().ok()) {
        return match n { 1..=10 => Some(0x3A + n), 11 | 12 => Some(0x57 + n - 11), _ => None };
    }
    Some(match code {
        "Escape" => 0x01, "Minus" => 0x0C, "Equal" => 0x0D, "Backspace" => 0x0E, "Tab" => 0x0F,
        "BracketLeft" => 0x1A, "BracketRight" => 0x1B, "Enter" => 0x1C, "Semicolon" => 0x27, "Quote" => 0x28,
        "Backquote" => 0x29, "Backslash" => 0x2B, "Comma" => 0x33, "Period" => 0x34, "Slash" => 0x35,
        "IntlBackslash" => 0x56, "Space" => 0x39,
        "Delete" => 0x53 | EXT, "Home" => 0x47 | EXT, "End" => 0x4F | EXT, "PageUp" => 0x49 | EXT, "PageDown" => 0x51 | EXT,
        "ArrowUp" => 0x48 | EXT, "ArrowLeft" => 0x4B | EXT, "ArrowRight" => 0x4D | EXT, "ArrowDown" => 0x50 | EXT,
        _ => return None,
    })
}

/// Reverse of `scan_of`, for the recorder. None for keys a macro cannot replay.
pub fn code_of(scan: u16) -> Option<String> {
    let letters = ('A'..='Z').map(|c| format!("Key{c}"));
    let digits = ('0'..='9').map(|c| format!("Digit{c}"));
    let f = (1..=12).map(|n| format!("F{n}"));
    let named = ["Escape", "Minus", "Equal", "Backspace", "Tab", "BracketLeft", "BracketRight", "Enter", "Semicolon", "Quote",
        "Backquote", "Backslash", "Comma", "Period", "Slash", "IntlBackslash", "Space", "Delete", "Home", "End", "PageUp",
        "PageDown", "ArrowUp", "ArrowLeft", "ArrowRight", "ArrowDown"].into_iter().map(String::from);
    letters.chain(digits).chain(f).chain(named).find(|c| scan_of(c) == Some(scan))
}

/// The key of a combo: a keyboard key or a mouse button ("Mouse0" left, 1 middle, 2 right, 3 back, 4 forward: JS `button` numbers).
enum Main { Key(u16), Mouse(Button) }

fn main_of(code: &str) -> Option<Main> {
    if let Some(n) = code.strip_prefix("Mouse") {
        return Some(Main::Mouse(match n {
            "0" => Button::Left, "1" => Button::Middle, "2" => Button::Right, "3" => Button::Back, "4" => Button::Forward,
            _ => return None,
        }));
    }
    scan_of(code).map(Main::Key)
}

/// Presses the modifiers, taps the key or clicks the button (at the current cursor), releases in reverse. An unknown name does nothing.
fn press_combo(enigo: &mut Enigo, combo: &str) {
    let mut mods = Vec::new();
    let mut main = None;
    for part in combo.split('+') {
        match part {
            "ctrl" => mods.push(0x1D),
            "alt" => mods.push(0x38),
            "shift" => mods.push(0x2A),
            code => main = main_of(code),
        }
    }
    let Some(main) = main else { return };
    for m in &mods { let _ = enigo.raw(*m, Direction::Press); }
    match main {
        Main::Key(k) => { let _ = enigo.raw(k, Direction::Click); }
        Main::Mouse(b) => { let _ = enigo.button(b, Direction::Click); }
    }
    for m in mods.iter().rev() { let _ = enigo.raw(*m, Direction::Release); }
}

fn hex(color: &str) -> Option<[u8; 3]> {
    let h = color.strip_prefix('#').filter(|h| h.len() == 6 && h.bytes().all(|b| b.is_ascii_hexdigit()))?;
    let v = u32::from_str_radix(h, 16).ok()?;
    Some([(v >> 16) as u8, (v >> 8) as u8, v as u8])
}

fn close(a: [u8; 3], b: [u8; 3], tolerance: u8) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= tolerance)
}

/// Seconds shown by the countdown: rounded up, so it never reads 0 while still waiting.
fn secs_left(left: Duration) -> u64 {
    left.as_millis().div_ceil(1000) as u64
}

fn countdown(ms: u64, run: &AtomicBool, on: &impl Fn(Progress)) {
    if ms == 0 { return; }
    let end = Instant::now() + Duration::from_millis(ms.min(u32::MAX as u64));
    while run.load(Ordering::SeqCst) {
        let s = secs_left(end.saturating_duration_since(Instant::now()));
        on(Progress::Countdown(s));
        if s == 0 { break; }
        wait_until(end - Duration::from_secs(s - 1), run);
    }
}

/// Runs the macro `repeat` times (None = until stopped), reporting progress to `on`.
fn run_macro(enigo: &mut Enigo, c: &Config, run: &AtomicBool, on: &impl Fn(Progress)) {
    let mut rng = rand::rng();
    let mut cycle = 0u32;
    while run.load(Ordering::SeqCst) {
        cycle += 1;
        let start = Instant::now();
        for (i, a) in c.steps.iter().enumerate() {
            if !run.load(Ordering::SeqCst) { return; }
            on(Progress::Step(i, cycle));
            if !matches!(a, Action::Wait { .. } | Action::WaitColor { .. } | Action::Launch { .. }) && !allowed(c) { continue; }
            let j = c.pos_jitter as f64;
            let (dx_j, dy_j) = (bell(&mut rng, 2.0 * j) as i32, bell(&mut rng, 2.0 * j) as i32);
            match a {
                Action::Click { x, y, button: b } => {
                    move_to(x + dx_j, y + dy_j);
                    let _ = enigo.button(button(*b), Direction::Press);
                    wait(rng.random_range(15.0..45.0), run); // humans hold the button down briefly
                    let _ = enigo.button(button(*b), Direction::Release);
                }
                Action::Move { x, y } => move_to(x + dx_j, y + dy_j),
                Action::Scroll { x, y, dx, dy } => {
                    move_to(x + dx_j, y + dy_j);
                    wait(10.0, run);
                    // Clamped: enigo multiplies by 120.
                    if *dy != 0 { let _ = enigo.scroll((*dy).clamp(-100, 100), Axis::Vertical); }
                    if *dx != 0 { let _ = enigo.scroll((*dx).clamp(-100, 100), Axis::Horizontal); }
                }
                Action::Drag { x, y, x2, y2, button: b, ms } => {
                    let (from, to) = ((x + dx_j, y + dy_j), (x2 + dx_j, y2 + dy_j));
                    let n = (*ms / 10).clamp(10, 500) as i64;
                    move_to(from.0, from.1);
                    let _ = enigo.button(button(*b), Direction::Press);
                    wait(30.0, run);
                    for k in 1..=n {
                        if !run.load(Ordering::SeqCst) { break; }
                        let at = |a: i32, z: i32| (a as i64 + (z as i64 - a as i64) * k / n) as i32;
                        move_to(at(from.0, to.0), at(from.1, to.1));
                        wait(*ms as f64 / n as f64, run);
                    }
                    wait(30.0, run);
                    let _ = enigo.button(button(*b), Direction::Release); // always, even when stopped mid-drag
                }
                Action::WaitColor { x, y, color, tolerance, timeout } => {
                    let start = Instant::now();
                    let want = hex(color);
                    while run.load(Ordering::SeqCst) {
                        if want.zip(crate::shot::pixel(*x, *y)).is_some_and(|(w, got)| close(w, got, *tolerance)) { break; }
                        // An unreadable colour can never match: give up at once rather than hang.
                        if want.is_none() || (*timeout > 0 && start.elapsed() >= Duration::from_millis(*timeout)) {
                            run.store(false, Ordering::SeqCst); // going on would act on a screen that is not the expected one
                            on(Progress::ColorTimeout(i));
                            break;
                        }
                        wait(50.0, run);
                    }
                }
                Action::Wait { ms } => {
                    let d = *ms as f64 * (1.0 + bell(&mut rng, 2.0 * c.interval_jitter as f64 / 100.0));
                    wait(d.max(1.0), run);
                }
                Action::Text { text, enter } => {
                    let _ = enigo.text(text);
                    if *enter { let _ = enigo.key(Key::Return, Direction::Click); }
                }
                Action::Key { combo } => press_combo(enigo, combo),
                // explorer opens programs, files and links alike, with no shell parsing of the text.
                Action::Launch { path } => { let _ = std::process::Command::new("explorer").arg(path).spawn(); }
            }
        }
        if c.repeat.is_some_and(|n| cycle >= n) { return; }
        wait_until(start + Duration::from_millis(20), run); // a loop with no waits must not hammer the machine
    }
}

/// `run` must be a fresh flag per run: the duration timer clears it later, whatever happens in between.
pub fn spawn(c: Config, run: Arc<AtomicBool>, on: impl Fn(Progress) + Send + 'static, on_done: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        let Ok(mut enigo) = Enigo::new(&Settings::default()) else {
            run.store(false, Ordering::SeqCst);
            on_done();
            return;
        };
        countdown(c.start_delay_ms, &run, &on);
        if let Some(ms) = c.duration_ms.filter(|ms| *ms > 0) {
            let run = run.clone();
            std::thread::spawn(move || {
                wait_until(Instant::now() + Duration::from_millis(ms.min(u32::MAX as u64)), &run);
                run.store(false, Ordering::SeqCst);
            });
        }
        if !c.steps.is_empty() {
            run_macro(&mut enigo, &c, &run, &on);
            run.store(false, Ordering::SeqCst);
            on_done();
            return;
        }
        let mut rng = rand::rng();
        let base = (((c.hours * 60 + c.mins) * 60 + c.secs) * 1000 + c.millis).max(1) as f64;
        let pos = c.fixed.then_some((c.x, c.y));
        let btn = button(c.button);
        let mut left = c.repeat;

        while run.load(Ordering::SeqCst) {
            let start = Instant::now();
            let go = allowed(&c);
            // Hold/gap times are capped by the interval so fast rates stay reachable.
            let hold_max = (base / 3.0).min(80.0);
            if let Some((x, y)) = pos.filter(|_| go) {
                let j = c.pos_jitter as f64;
                let (dx, dy) = (bell(&mut rng, 2.0 * j) as i32, bell(&mut rng, 2.0 * j) as i32);
                move_to(x + dx, y + dy);
            }
            for k in 0..if !go { 0 } else if c.double { 2 } else { 1 } {
                if k == 1 {
                    wait(rng.random_range(0.5..1.5) * hold_max, &run);
                }
                let _ = enigo.button(btn, Direction::Press);
                wait(rng.random_range(0.25..1.0) * hold_max, &run); // humans hold the button down briefly
                let _ = enigo.button(btn, Direction::Release);
            }
            if let Some(n) = &mut left {
                *n -= 1;
                if *n == 0 { break; }
            }
            let mut d = base * (1.0 + bell(&mut rng, 2.0 * c.interval_jitter as f64 / 100.0));
            // A 0.3–1.5 s pause is only "human" at human rates; at fast rates it shows as huge spikes.
            if c.pauses && base >= 200.0 && rng.random_bool(0.03) {
                d += rng.random_range(300.0..1500.0);
            }
            // Measured from the cycle start so hold time doesn't add to the interval.
            wait_until(start + Duration::from_secs_f64(d.max(1.0) / 1000.0), &run);
        }
        run.store(false, Ordering::SeqCst);
        on_done();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_ms_cycles_reach_about_1000_per_second() {
        let run = AtomicBool::new(true);
        let t = Instant::now();
        for _ in 0..500 {
            let start = Instant::now();
            wait_until(start + Duration::from_millis(1), &run);
        }
        let ms = t.elapsed().as_millis();
        assert!(ms < 600, "500 cycles of 1 ms took {ms} ms");
    }

    /// Moves the real cursor (then puts it back), so run by hand: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn move_to_lands_exactly() {
        use windows_sys::Win32::UI::WindowsAndMessaging::*;
        let (ox, oy) = cursor().unwrap();
        let (l, t, w, h) = unsafe { (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN), GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN)) };
        // Bounding box corners: with monitors of unequal size a corner can be off-screen, adjust if that fails.
        let got: Vec<_> = [(l, t), (l + 1, t + 1), (l + w - 1, t + h - 1)].map(|(x, y)| { move_to(x, y); (cursor(), Some((x, y))) }).into();
        move_to(ox, oy);
        for (got, want) in got { assert_eq!(got, want); }
    }

    #[test]
    fn key_names_map() {
        assert_eq!(scan_of("KeyS"), Some(0x1F));
        assert_eq!(scan_of("Digit4"), Some(0x05));
        assert_eq!(scan_of("F7"), Some(0x41));
        assert_eq!(scan_of("F11"), Some(0x57));
        assert_eq!(scan_of("Backquote"), Some(0x29));
        assert!(scan_of("KeyAB").is_none() && scan_of("Nope").is_none());
    }

    #[test]
    fn mouse_buttons_are_valid_keys() {
        assert!(matches!(main_of("Mouse0"), Some(Main::Mouse(Button::Left))));
        assert!(matches!(main_of("Mouse4"), Some(Main::Mouse(Button::Forward))));
        assert!(main_of("Mouse9").is_none() && matches!(main_of("F7"), Some(Main::Key(0x41))));
    }

    #[test]
    fn actions_parse_from_ui_json() {
        let a: Vec<Action> = serde_json::from_str(
            r#"[{"type":"click","x":1,"y":2,"button":"left"},{"type":"wait","ms":250},{"type":"text","text":"hi"},{"type":"key","combo":"ctrl+KeyS"},{"type":"launch","path":"notepad"}]"#,
        ).unwrap();
        assert_eq!(a.len(), 5);
    }

    #[test]
    fn new_actions_and_defaults_parse() {
        let a: Vec<Action> = serde_json::from_str(
            r##"[{"type":"scroll","x":1,"y":2,"dy":-3},{"type":"drag","x":1,"y":2,"x2":3,"y2":4,"button":"left"},{"type":"move","x":1,"y":2},{"type":"waitcolor","x":1,"y":2,"color":"#ff8000"}]"##,
        ).unwrap();
        assert_eq!(a[1], Action::Drag { x: 1, y: 2, x2: 3, y2: 4, button: Btn::Left, ms: 300 });
        assert_eq!(a[3], Action::WaitColor { x: 1, y: 2, color: "#ff8000".into(), tolerance: 10, timeout: 10_000 });
        // A config saved before these features.
        let c: Config = serde_json::from_str(r#"{"hours":0,"mins":0,"secs":0,"millis":133,"button":"left","double":false,"repeat":null,"fixed":false,"x":0,"y":0,"intervalJitter":20,"posJitter":2,"pauses":true}"#).unwrap();
        assert!(c.emergency_stop && c.duration_ms.is_none() && c.start_delay_ms == 0);
    }

    #[test]
    fn colors_compare_within_tolerance() {
        assert_eq!(hex("#FF8000"), Some([255, 128, 0]));
        assert!(hex("ff8000").is_none() && hex("#+f8000").is_none() && hex("#fff").is_none());
        assert!(close([10, 20, 30], [15, 20, 25], 5) && !close([10, 20, 30], [16, 20, 30], 5));
    }

    #[test]
    fn countdown_rounds_up_and_stops() {
        assert_eq!([0, 1, 1000, 1001].map(|ms| secs_left(Duration::from_millis(ms))), [0, 1, 1, 2]);
        let run = AtomicBool::new(true);
        let t = Instant::now();
        countdown(60_000, &run, &|_| run.store(false, Ordering::SeqCst)); // Stop during the countdown
        assert!(t.elapsed() < Duration::from_secs(1));
    }

    #[test]
    fn recorded_scancodes_map_back() {
        for c in ["KeyS", "Digit4", "F11", "Space", "Delete", "ArrowUp"] {
            assert_eq!(code_of(scan_of(c).unwrap()).as_deref(), Some(c));
        }
        assert_eq!(code_of(0x1D), None);
    }

    #[test]
    fn bell_stays_in_spread() {
        let mut rng = rand::rng();
        for _ in 0..10_000 {
            assert!(bell(&mut rng, 0.4).abs() <= 0.4);
        }
    }
}
