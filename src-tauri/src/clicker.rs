use enigo::{Button, Coordinate, Direction, Enigo, Mouse, Settings};
use rand::RngExt;
use serde::Deserialize;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::thread::sleep;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, PartialEq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Btn { Left, Middle, Right }

/// One macro step: click `button` at (x, y), then wait `delay` ms before the next step.
#[derive(Clone, Deserialize)]
pub struct Step { pub x: i32, pub y: i32, pub button: Btn, pub delay: u64 }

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
    pub steps: Vec<Step>, // non-empty = macro mode (the click settings above are ignored except jitter/double)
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

pub fn spawn(c: Config, run: Arc<AtomicBool>, on_done: impl FnOnce() + Send + 'static) {
    std::thread::spawn(move || {
        let Ok(mut enigo) = Enigo::new(&Settings::default()) else {
            run.store(false, Ordering::SeqCst);
            on_done();
            return;
        };
        let mut rng = rand::rng();
        let base = ((c.hours * 60 + c.mins) * 60 + c.secs) * 1000 + c.millis;
        // (position, button, delay after the click in ms); the plain clicker is a one-step macro.
        let targets: Vec<(Option<(i32, i32)>, Button, f64)> = if c.steps.is_empty() {
            vec![(c.fixed.then_some((c.x, c.y)), button(c.button), base.max(1) as f64)]
        } else {
            c.steps.iter().map(|s| (Some((s.x, s.y)), button(s.button), s.delay.max(1) as f64)).collect()
        };
        let mut left = c.repeat;

        'cycles: while run.load(Ordering::SeqCst) {
            for (i, &(pos, btn, base)) in targets.iter().enumerate() {
                if !run.load(Ordering::SeqCst) { break 'cycles; }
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
                if i == targets.len() - 1 {
                    if let Some(n) = &mut left {
                        *n -= 1;
                        if *n == 0 { break 'cycles; }
                    }
                }
                let mut d = base * (1.0 + bell(&mut rng, 2.0 * c.interval_jitter as f64 / 100.0));
                if c.pauses && rng.random_bool(0.03) {
                    d += rng.random_range(300.0..1500.0);
                }
                // Measured from the cycle start so hold time doesn't add to the interval.
                wait_until(start + Duration::from_secs_f64(d.max(1.0) / 1000.0), &run);
            }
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
    fn bell_stays_in_spread() {
        let mut rng = rand::rng();
        for _ in 0..10_000 {
            assert!(bell(&mut rng, 0.4).abs() <= 0.4);
        }
    }
}
