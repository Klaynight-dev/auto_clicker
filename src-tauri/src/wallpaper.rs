//! The desktop wallpaper behind our page. Animated apps (Wallpaper Engine, Lively…) draw into their own window under
//! Progman/WorkerW: we capture that window alone, so no icons and no other program. Without one, the wallpaper image file.
//! The UI polls `wallpaper_frame`; nothing runs when it stops asking.

use base64::{Engine, engine::general_purpose::STANDARD};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ptr::{null, null_mut};
use tauri::WebviewWindow;
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, System::Threading::GetCurrentProcessId, UI::WindowsAndMessaging::*};

#[link(name = "user32")]
unsafe extern "system" { fn PrintWindow(hwnd: HWND, hdc: HDC, flags: u32) -> i32; }

#[derive(serde::Serialize)]
pub struct Frame {
    /// Send it back with the next call: an unchanged picture then comes without `data`.
    key: String,
    data: Option<String>,
    live: bool,
    /// Box where the picture goes (background-size: cover), in CSS px from the window's top-left corner.
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

fn overlap(a: &RECT, b: &RECT) -> RECT {
    let (left, top) = (a.left.max(b.left), a.top.max(b.top));
    RECT { left, top, right: a.right.min(b.right).max(left), bottom: a.bottom.min(b.bottom).max(top) }
}

fn area(r: &RECT) -> i64 {
    (r.right - r.left) as i64 * (r.bottom - r.top) as i64
}

fn rect_of(h: HWND) -> RECT {
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    unsafe { GetWindowRect(h, &mut r) };
    r
}

fn pid_of(h: HWND) -> u32 {
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(h, &mut pid) };
    pid
}

unsafe extern "system" fn push(h: HWND, list: LPARAM) -> i32 {
    unsafe { (*(list as *mut Vec<HWND>)).push(h) };
    1
}

/// The wallpaper app's window covering most of `monitor`: a descendant of the desktop that is neither Explorer's nor ours.
/// Half the monitor at least, which leaves out desktop widgets.
fn live_window(monitor: &RECT) -> Option<HWND> {
    let (mut tops, mut kids): (Vec<HWND>, Vec<HWND>) = (Vec::new(), Vec::new());
    unsafe {
        EnumWindows(Some(push), &mut tops as *mut _ as LPARAM);
        let explorer = pid_of(FindWindowW(windows_sys::w!("Progman"), null()));
        for t in tops {
            let mut class = [0u16; 16];
            let n = GetClassNameW(t, class.as_mut_ptr(), 16) as usize;
            if matches!(String::from_utf16_lossy(&class[..n]).as_str(), "Progman" | "WorkerW") {
                EnumChildWindows(t, Some(push), &mut kids as *mut _ as LPARAM);
            }
        }
        let mut best = (area(monitor) / 2, None);
        for k in kids {
            let pid = pid_of(k);
            if pid == explorer || pid == GetCurrentProcessId() || IsWindowVisible(k) == 0 { continue; }
            let a = area(&overlap(&rect_of(k), monitor));
            if a > best.0 { best = (a, Some(k)); } // strictly: a parent comes before its children and wins the tie
        }
        best.1
    }
}

/// A memory DC with a 32-bit top-down bitmap whose pixels we can read.
struct Canvas { dc: HDC, bmp: HBITMAP, old: HGDIOBJ, bits: *const u8, len: usize }

impl Canvas {
    fn new(w: i32, h: i32) -> Option<Canvas> {
        unsafe {
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
            let dc = CreateCompatibleDC(null_mut());
            let mut bits = null_mut();
            let bmp = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            if bmp.is_null() { DeleteDC(dc); return None; }
            Some(Canvas { dc, bmp, old: SelectObject(dc, bmp), bits: bits as *const u8, len: w as usize * h as usize * 4 })
        }
    }
    fn pixels(&self) -> &[u8] {
        unsafe { GdiFlush(); std::slice::from_raw_parts(self.bits, self.len) }
    }
}

impl Drop for Canvas {
    fn drop(&mut self) {
        unsafe { SelectObject(self.dc, self.old); DeleteObject(self.bmp); DeleteDC(self.dc); }
    }
}

/// RGB pixels of the part `crop` (screen coordinates, inside the window) of `hwnd`, at half size. None if it can't be
/// captured. PrintWindow reads the window itself, so whatever covers the desktop doesn't matter.
// shortcut: an all-black picture counts as a failed capture, so a fade to black shows the still image for a frame.
fn grab(hwnd: HWND, crop: &RECT) -> Option<(Vec<u8>, i32, i32)> {
    let src = rect_of(hwnd);
    let full = Canvas::new(src.right - src.left, src.bottom - src.top)?;
    let (cw, ch) = (crop.right - crop.left, crop.bottom - crop.top);
    let (w, h) = ((cw / 2).max(1), (ch / 2).max(1));
    let small = Canvas::new(w, h)?;
    unsafe {
        if PrintWindow(hwnd, full.dc, 2 /* PW_RENDERFULLCONTENT */) == 0 { return None; }
        SetStretchBltMode(small.dc, HALFTONE);
        SetBrushOrgEx(small.dc, 0, 0, null_mut());
        StretchBlt(small.dc, 0, 0, w, h, full.dc, crop.left - src.left, crop.top - src.top, cw, ch, SRCCOPY);
    }
    let rgb: Vec<u8> = small.pixels().chunks_exact(4).flat_map(|p| [p[2], p[1], p[0]]).collect();
    rgb.iter().any(|&c| c != 0).then_some((rgb, w, h))
}

fn png_url(rgb: &[u8], w: i32, h: i32) -> Option<String> {
    let mut out = Vec::new();
    let mut enc = png::Encoder::new(&mut out, w as u32, h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_compression(png::Compression::Fast);
    enc.write_header().ok()?.write_image_data(rgb).ok()?;
    Some(format!("data:image/png;base64,{}", STANDARD.encode(out)))
}

/// The wallpaper image set in Windows: (key, data URL unless the key is `known`). None for a plain colour.
// shortcut: one image for every monitor; per-monitor pictures and fit modes other than "fill" need IDesktopWallpaper.
fn still(known: Option<&str>) -> Option<(String, Option<String>)> {
    let mut path = [0u16; 1024];
    if unsafe { SystemParametersInfoW(SPI_GETDESKWALLPAPER, path.len() as u32, path.as_mut_ptr().cast(), 0) } == 0 { return None; }
    let path = String::from_utf16_lossy(&path[..path.iter().position(|&c| c == 0)?]);
    let meta = std::fs::metadata(&path).ok()?; // an empty path (plain colour) ends here
    if meta.len() > 30_000_000 { return None; }
    let mut hash = DefaultHasher::new();
    (&path, meta.len(), meta.modified().ok()).hash(&mut hash);
    let key = format!("still-{:x}", hash.finish());
    if known == Some(&key) { return Some((key, None)); }
    let b = std::fs::read(&path).ok()?;
    let mime = match b.get(..4)? { [0x89, b'P', ..] => "image/png", [b'B', b'M', ..] => "image/bmp", b"GIF8" => "image/gif", b"RIFF" => "image/webp", _ => "image/jpeg" };
    Some((key, Some(format!("data:{mime};base64,{}", STANDARD.encode(b)))))
}

/// The wallpaper behind the window right now. None when there is nothing to draw: window hidden, minimized or pinned
/// (always on top), or a plain colour desktop.
#[tauri::command]
pub async fn wallpaper_frame(key: Option<String>, win: WebviewWindow) -> Option<Frame> {
    if !win.is_visible().ok()? || win.is_minimized().ok()? || win.is_always_on_top().ok()? { return None; }
    let (pos, size, scale) = (win.inner_position().ok()?, win.inner_size().ok()?, win.scale_factor().ok()?);
    let ours = RECT { left: pos.x, top: pos.y, right: pos.x + size.width as i32, bottom: pos.y + size.height as i32 };
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..unsafe { std::mem::zeroed() } };
    let hwnd = win.hwnd().ok()?.0 as HWND;
    if unsafe { GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info) } == 0 { return None; }
    let monitor = info.rcMonitor;
    let at = |r: &RECT, key: String, data, live| Frame {
        key, data, live,
        x: (r.left - ours.left) as f64 / scale,
        y: (r.top - ours.top) as f64 / scale,
        width: (r.right - r.left) as f64 / scale,
        height: (r.bottom - r.top) as f64 / scale,
    };
    if let Some(source) = live_window(&monitor) {
        let crop = overlap(&overlap(&ours, &rect_of(source)), &monitor);
        if area(&crop) > 0 && let Some((rgb, w, h)) = grab(source, &crop) {
            let mut hash = DefaultHasher::new();
            (&rgb, crop.left - ours.left, crop.top - ours.top).hash(&mut hash);
            let new = format!("live-{:x}", hash.finish());
            let data = if key.as_deref() == Some(&new) { None } else { Some(png_url(&rgb, w, h)?) };
            return Some(at(&crop, new, data, true));
        }
    }
    let (new, data) = still(key.as_deref())?;
    Some(at(&monitor, new, data, false))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rects_and_still_wallpaper() {
        let r = |left, top, right, bottom| RECT { left, top, right, bottom };
        assert_eq!(area(&overlap(&r(0, 0, 100, 100), &r(50, 50, 200, 200))), 2500);
        assert_eq!(area(&overlap(&r(0, 0, 10, 10), &r(20, 20, 30, 30))), 0);
        if let Some((key, data)) = still(None) {
            assert!(data.unwrap().starts_with("data:image/"));
            assert!(still(Some(&key)).unwrap().1.is_none());
        }
    }

    /// Cost of one live frame. WALL_HWND = any window drawing with the GPU; default: the wallpaper app's, if one runs.
    #[test]
    #[ignore]
    fn measure() {
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
        let screen = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        let found = live_window(&screen);
        println!("wallpaper app window: {}", found.is_some());
        let h = std::env::var("WALL_HWND").ok().map(|s| s.parse::<usize>().unwrap() as HWND).or(found).expect("no window");
        let r = rect_of(h);
        let crop = RECT { left: r.left + 510, top: r.top + 240, right: r.left + 1410, bottom: r.top + 840 }; // our 900×600 window, centred
        let cpu = || unsafe {
            let mut t: [FILETIME; 4] = std::mem::zeroed();
            let [a, b, c, d] = &mut t;
            GetProcessTimes(GetCurrentProcess(), a, b, c, d);
            (c.dwLowDateTime as u64 + d.dwLowDateTime as u64) as f64 / 10_000.0
        };
        let (n, start, c0) = (50, std::time::Instant::now(), cpu());
        let (mut len, mut keys) = (0, std::collections::HashSet::new());
        for _ in 0..n {
            let (rgb, w, h_) = grab(h, &crop).expect("capture failed");
            len = png_url(&rgb, w, h_).unwrap().len();
            keys.insert(rgb);
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        let wall = start.elapsed().as_secs_f64() * 1000.0 / n as f64 - 100.0;
        println!("per frame: cpu {:.1} ms, elapsed {wall:.1} ms, {} KB; {} distinct frames of {n}", (cpu() - c0) / n as f64, len / 1024, keys.len());
    }
}
