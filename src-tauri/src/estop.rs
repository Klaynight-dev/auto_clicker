//! Emergency stop: the user pushes the cursor into a corner of the screen. Fed by the low-level mouse hook with
//! physical moves only, so our own SetCursorPos (which raises no hook event) and injected input never trigger it.
use std::sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}};
use std::time::{Duration, Instant};
use windows_sys::Win32::{Foundation::{LPARAM, POINT, RECT}, Graphics::Gdi::*, UI::WindowsAndMessaging::GetCursorPos};

type Point = (i32, i32);
type Rect = (i32, i32, i32, i32); // left, top, right, bottom (right and bottom excluded)
const CORNER: i32 = 5; // px

struct Watch {
    run: Arc<AtomicBool>,
    monitors: Vec<Rect>,
    /// Where the cursor would be if the clicker did not keep pulling it back to its target.
    pushed: Option<(Point, Instant)>,
}
static WATCH: Mutex<Option<Watch>> = Mutex::new(None);

pub fn arm(run: Option<Arc<AtomicBool>>) {
    *WATCH.lock().unwrap() = run.map(|run| Watch { run, monitors: monitors(), pushed: None });
}

/// `to` is where this physical move leads. True if it just stopped the run.
pub fn on_move(to: Point) -> bool {
    let mut watch = WATCH.lock().unwrap();
    let Some(w) = watch.as_mut() else { return false };
    let mut at = POINT { x: 0, y: 0 };
    if !w.run.load(Ordering::SeqCst) || unsafe { GetCursorPos(&mut at) } == 0 { return false; }
    let hit = push(&mut w.pushed, (at.x, at.y), to, Instant::now(), &w.monitors);
    if hit { w.run.store(false, Ordering::SeqCst); }
    hit
}

/// Adds the move `from` → `to` to the user's own path and says whether that path just entered a corner.
/// Starting in a corner (a click target there, or the cursor left there) does not count: it has to be entered.
fn push(pushed: &mut Option<(Point, Instant)>, from: Point, to: Point, now: Instant, monitors: &[Rect]) -> bool {
    let v = pushed.filter(|(_, t)| now.duration_since(*t) < Duration::from_millis(300)).map_or(from, |(v, _)| v);
    let next = clamp((v.0 + to.0 - from.0, v.1 + to.1 - from.1), monitors);
    *pushed = Some((next, now));
    !in_corner(v, monitors) && in_corner(next, monitors)
}

fn inside(p: Point, r: &Rect) -> bool { p.0 >= r.0 && p.0 < r.2 && p.1 >= r.1 && p.1 < r.3 }

/// Nearest on-screen point.
fn clamp(p: Point, monitors: &[Rect]) -> Point {
    monitors.iter()
        .map(|r| (p.0.clamp(r.0, r.2 - 1), p.1.clamp(r.1, r.3 - 1)))
        .min_by_key(|q| (q.0 as i64 - p.0 as i64).pow(2) + (q.1 as i64 - p.1 as i64).pow(2))
        .unwrap_or(p)
}

/// A real corner of the desktop: a monitor corner with no other screen beside or above/below it to slide onto.
fn in_corner(p: Point, monitors: &[Rect]) -> bool {
    let Some(r) = monitors.iter().find(|r| inside(p, r)) else { return false };
    let beyond = |v: i32, lo: i32, hi: i32| if v < lo + CORNER { Some(lo - 1) } else if v >= hi - CORNER { Some(hi) } else { None };
    match (beyond(p.0, r.0, r.2), beyond(p.1, r.1, r.3)) {
        (Some(x), Some(y)) => !monitors.iter().any(|m| inside((x, p.1), m) || inside((p.0, y), m)),
        _ => false,
    }
}

fn monitors() -> Vec<Rect> {
    unsafe extern "system" fn each(_: HMONITOR, _: HDC, r: *mut RECT, out: LPARAM) -> i32 {
        unsafe {
            let r = &*r;
            (*(out as *mut Vec<Rect>)).push((r.left, r.top, r.right, r.bottom));
        }
        1
    }
    let mut out: Vec<Rect> = Vec::new();
    unsafe { EnumDisplayMonitors(std::ptr::null_mut(), std::ptr::null(), Some(each), &mut out as *mut _ as LPARAM) };
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO: [Rect; 2] = [(0, 0, 1920, 1080), (1920, 0, 3840, 1080)];

    #[test]
    fn only_outer_corners_count() {
        assert!(in_corner((0, 0), &TWO) && in_corner((3839, 1079), &TWO));
        assert!(!in_corner((1919, 0), &TWO) && !in_corner((1920, 1079), &TWO)); // the cursor slides to the other screen
        assert!(!in_corner((0, 500), &TWO) && !in_corner((900, 0), &TWO));
    }

    #[test]
    fn pushing_into_a_corner_triggers_even_while_pulled_back() {
        let (mut s, t) = (None, Instant::now());
        // The cursor is warped back to (500, 500) before every move; the user keeps pushing up-left.
        let hits = (0..10).filter(|_| push(&mut s, (500, 500), (420, 420), t, &TWO)).count();
        assert_eq!(hits, 1);
    }

    #[test]
    fn a_target_in_a_corner_does_not_trigger() {
        let (mut s, t) = (None, Instant::now());
        assert!(!push(&mut s, (0, 0), (2, 1), t, &TWO)); // nudging the mouse while parked there
        assert!(!push(&mut s, (0, 0), (-9, -9), t, &TWO));
    }
}
