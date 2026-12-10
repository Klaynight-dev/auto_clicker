use enigo::{Button, Coordinate, Direction, Enigo, Key, Keyboard, Mouse, Settings};
use rand::RngExt;
use serde::Deserialize;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::thread::sleep;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Btn { Left, Middle, Right }

/// One macro action. Click/Wait/Text/Key/Launch run in order; `combo` is "ctrl+alt+shift+KeyA" (same names as the hotkeys).
#[derive(Clone, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Action {
    Click { x: i32, y: i32, button: Btn },
    Wait { ms: u64 },
    Text { text: String, #[serde(default)] enter: bool },
    Key { combo: String },
    Launch { path: String },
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
    pub steps: Vec<Action>, // non-empty = macro mode (only the jitter settings and `repeat` above are used)
}

fn button(b: Btn) -> Button {
    match b { Btn::Left => Button::Left, Btn::Middle => Button::Middle, Btn::Right => Button::Right }
}

pub fn cursor() -> Option<(i32, i32)> {
    Enigo::new(&Settings::default()).ok()?.location().ok()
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

/// JS `KeyboardEvent.code` → enigo key (letters, digits, F1–F12, arrows and the usual editing keys).
fn key_of(code: &str) -> Option<Key> {
    let one = |p: &str| code.strip_prefix(p).filter(|r| r.len() == 1).and_then(|r| r.chars().next());
    Some(match code {
        _ if one("Key").is_some() => Key::Unicode(one("Key")?.to_ascii_lowercase()),
        _ if one("Digit").is_some() => Key::Unicode(one("Digit")?),
        "Enter" => Key::Return, "Tab" => Key::Tab, "Space" => Key::Space, "Escape" => Key::Escape,
        "Backspace" => Key::Backspace, "Delete" => Key::Delete,
        "ArrowUp" => Key::UpArrow, "ArrowDown" => Key::DownArrow, "ArrowLeft" => Key::LeftArrow, "ArrowRight" => Key::RightArrow,
        "Home" => Key::Home, "End" => Key::End, "PageUp" => Key::PageUp, "PageDown" => Key::PageDown,
        "F1" => Key::F1, "F2" => Key::F2, "F3" => Key::F3, "F4" => Key::F4, "F5" => Key::F5, "F6" => Key::F6,
        "F7" => Key::F7, "F8" => Key::F8, "F9" => Key::F9, "F10" => Key::F10, "F11" => Key::F11, "F12" => Key::F12,
        _ => return None,
    })
}

/// The key of a combo: a keyboard key or a mouse button ("Mouse0" left, 1 middle, 2 right, 3 back, 4 forward: JS `button` numbers).
enum Main { Key(Key), Mouse(Button) }

fn main_of(code: &str) -> Option<Main> {
    if let Some(n) = code.strip_prefix("Mouse") {
        return Some(Main::Mouse(match n {
            "0" => Button::Left, "1" => Button::Middle, "2" => Button::Right, "3" => Button::Back, "4" => Button::Forward,
            _ => return None,
        }));
    }
    key_of(code).map(Main::Key)
}

/// Presses the modifiers, taps the key or clicks the button (at the current cursor), releases in reverse. An unknown name does nothing.
fn press_combo(enigo: &mut Enigo, combo: &str) {
    let mut mods = Vec::new();
    let mut main = None;
    for part in combo.split('+') {
        match part {
            "ctrl" => mods.push(Key::Control),
            "alt" => mods.push(Key::Alt),
            "shift" => mods.push(Key::Shift),
            code => main = main_of(code),
        }
    }
    let Some(main) = main else { return };
    for m in &mods { let _ = enigo.key(*m, Direction::Press); }
    match main {
        Main::Key(k) => { let _ = enigo.key(k, Direction::Click); }
        Main::Mouse(b) => { let _ = enigo.button(b, Direction::Click); }
    }
    for m in mods.iter().rev() { let _ = enigo.key(*m, Direction::Release); }
}

/// Runs the macro `repeat` times (None = until stopped). `on_step(index, cycle)` reports progress.
fn run_macro(enigo: &mut Enigo, c: &Config, run: &AtomicBool, on_step: &(impl Fn(usize, u32) + ?Sized)) {
    let mut rng = rand::rng();
    let mut cycle = 0u32;
    while run.load(Ordering::SeqCst) {
        cycle += 1;
        let start = Instant::now();
        for (i, a) in c.steps.iter().enumerate() {
            if !run.load(Ordering::SeqCst) { return; }
            on_step(i, cycle);
            match a {
                Action::Click { x, y, button: b } => {
                    let j = c.pos_jitter as f64;
                    let (dx, dy) = (bell(&mut rng, 2.0 * j) as i32, bell(&mut rng, 2.0 * j) as i32);
                    let _ = enigo.move_mouse(x + dx, y + dy, Coordinate::Abs);
                    let _ = enigo.button(button(*b), Direction::Press);
                    wait(rng.random_range(15.0..45.0), run); // humans hold the button down briefly
                    let _ = enigo.button(button(*b), Direction::Release);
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

pub fn spawn(c: Config, run: Arc<AtomicBool>, on_step: impl Fn(usize, u32) + Send + 'static, on_done: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        let Ok(mut enigo) = Enigo::new(&Settings::default()) else {
            run.store(false, Ordering::SeqCst);
            on_done();
            return;
        };
        if !c.steps.is_empty() {
            run_macro(&mut enigo, &c, &run, &on_step);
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
            // Hold/gap times are capped by the interval so fast rates stay reachable.
            let hold_max = (base / 3.0).min(80.0);
            if let Some((x, y)) = pos {
                let j = c.pos_jitter as f64;
                let (dx, dy) = (bell(&mut rng, 2.0 * j) as i32, bell(&mut rng, 2.0 * j) as i32);
                let _ = enigo.move_mouse(x + dx, y + dy, Coordinate::Abs);
            }
            for k in 0..if c.double { 2 } else { 1 } {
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

    #[test]
    fn key_names_map() {
        assert!(matches!(key_of("KeyS"), Some(Key::Unicode('s'))));
        assert!(matches!(key_of("Digit4"), Some(Key::Unicode('4'))));
        assert!(matches!(key_of("F7"), Some(Key::F7)));
        assert!(key_of("KeyAB").is_none() && key_of("Nope").is_none());
    }

    #[test]
    fn mouse_buttons_are_valid_keys() {
        assert!(matches!(main_of("Mouse0"), Some(Main::Mouse(Button::Left))));
        assert!(matches!(main_of("Mouse4"), Some(Main::Mouse(Button::Forward))));
        assert!(main_of("Mouse9").is_none() && matches!(main_of("F7"), Some(Main::Key(Key::F7))));
    }

    #[test]
    fn actions_parse_from_ui_json() {
        let a: Vec<Action> = serde_json::from_str(
            r#"[{"type":"click","x":1,"y":2,"button":"left"},{"type":"wait","ms":250},{"type":"text","text":"hi"},{"type":"key","combo":"ctrl+KeyS"},{"type":"launch","path":"notepad"}]"#,
        ).unwrap();
        assert_eq!(a.len(), 5);
    }

    #[test]
    fn bell_stays_in_spread() {
        let mut rng = rand::rng();
        for _ in 0..10_000 {
            assert!(bell(&mut rng, 0.4).abs() <= 0.4);
        }
    }
}
