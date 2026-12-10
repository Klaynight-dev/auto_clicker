use enigo::{Button, Coordinate, Direction, Enigo, Mouse, Settings};
use rand::RngExt;
use serde::Deserialize;
use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
use std::thread::sleep;
use std::time::Duration;

#[derive(Clone, Copy, PartialEq, Debug, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Btn { Left, Middle, Right }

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
}

pub fn cursor() -> Option<(i32, i32)> {
    Enigo::new(&Settings::default()).ok()?.location().ok()
}

/// Sleeps in small slices so Stop reacts quickly even on long intervals.
fn wait(ms: u64, run: &AtomicBool) {
    let mut left = ms;
    while left > 0 && run.load(Ordering::SeqCst) {
        let step = left.min(20);
        sleep(Duration::from_millis(step));
        left -= step;
    }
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
        let button = match c.button {
            Btn::Left => Button::Left,
            Btn::Middle => Button::Middle,
            Btn::Right => Button::Right,
        };
        let base = ((c.hours * 60 + c.mins) * 60 + c.secs) * 1000 + c.millis;
        let base = base.max(1) as f64;
        let mut left = c.repeat;

        while run.load(Ordering::SeqCst) {
            if c.fixed {
                let j = c.pos_jitter as f64;
                let (dx, dy) = (bell(&mut rng, 2.0 * j) as i32, bell(&mut rng, 2.0 * j) as i32);
                let _ = enigo.move_mouse(c.x + dx, c.y + dy, Coordinate::Abs);
            }
            for i in 0..if c.double { 2 } else { 1 } {
                if i == 1 {
                    wait(rng.random_range(50..120), &run);
                }
                let _ = enigo.button(button, Direction::Press);
                wait(rng.random_range(20..80), &run); // humans hold the button down briefly
                let _ = enigo.button(button, Direction::Release);
            }
            if let Some(n) = &mut left {
                *n -= 1;
                if *n == 0 { break; }
            }
            let mut d = base * (1.0 + bell(&mut rng, 2.0 * c.interval_jitter as f64 / 100.0));
            if c.pauses && rng.random_bool(0.03) {
                d += rng.random_range(300.0..1500.0);
            }
            wait(d.max(1.0) as u64, &run);
        }
        run.store(false, Ordering::SeqCst);
        on_done();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bell_stays_in_spread() {
        let mut rng = rand::rng();
        for _ in 0..10_000 {
            assert!(bell(&mut rng, 0.4).abs() <= 0.4);
        }
    }
}
