//! A small screenshot of the whole desktop (every monitor), as a PNG data URL: the preview of where a fixed click lands.
use base64::{Engine, engine::general_purpose::STANDARD};
use windows_sys::Win32::{Graphics::Gdi::*, UI::WindowsAndMessaging::*};

#[derive(serde::Serialize)]
pub struct Shot { pub url: String, pub x: i32, pub y: i32, pub w: i32, pub h: i32 }

/// The virtual screen (x, y, w, h) in physical pixels.
pub fn bounds() -> (i32, i32, i32, i32) {
    unsafe { (GetSystemMetrics(SM_XVIRTUALSCREEN), GetSystemMetrics(SM_YVIRTUALSCREEN), GetSystemMetrics(SM_CXVIRTUALSCREEN), GetSystemMetrics(SM_CYVIRTUALSCREEN)) }
}

/// Colour of one screen pixel (physical virtual-desktop coordinates). None off screen.
pub fn pixel(x: i32, y: i32) -> Option<[u8; 3]> {
    unsafe {
        let screen = GetDC(std::ptr::null_mut());
        let c = GetPixel(screen, x, y);
        ReleaseDC(std::ptr::null_mut(), screen);
        (c != CLR_INVALID).then(|| [c as u8, (c >> 8) as u8, (c >> 16) as u8]) // COLORREF is 0x00BBGGRR
    }
}

/// The virtual screen scaled down to `tw` pixels wide. Hide our own windows first: they would be in it.
pub fn take(tw: i32) -> Option<Shot> {
    let (x, y, w, h) = bounds();
    if w <= 0 || h <= 0 { return None; }
    let th = (tw as i64 * h as i64 / w as i64).max(1) as i32;
    unsafe {
        let screen = GetDC(std::ptr::null_mut());
        let mem = CreateCompatibleDC(screen);
        let bm = CreateCompatibleBitmap(screen, tw, th);
        let old = SelectObject(mem, bm.cast());
        SetStretchBltMode(mem, HALFTONE);
        let ok = StretchBlt(mem, 0, 0, tw, th, screen, x, y, w, h, SRCCOPY) != 0;
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: tw, biHeight: -th, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
        let mut px = vec![0u8; (tw * th * 4) as usize];
        let got = ok && GetDIBits(mem, bm, 0, th as u32, px.as_mut_ptr().cast(), &mut bi, DIB_RGB_COLORS) != 0;
        SelectObject(mem, old);
        DeleteObject(bm.cast());
        DeleteDC(mem);
        ReleaseDC(std::ptr::null_mut(), screen);
        if !got { return None; }
        for p in px.chunks_exact_mut(4) { p.swap(0, 2); p[3] = 255; } // BGRA → opaque RGBA
        let mut png = Vec::new();
        let mut enc = png::Encoder::new(&mut png, tw as u32, th as u32);
        enc.set_color(png::ColorType::Rgba);
        enc.set_depth(png::BitDepth::Eight);
        enc.write_header().ok()?.write_image_data(&px).ok()?;
        Some(Shot { url: format!("data:image/png;base64,{}", STANDARD.encode(png)), x, y, w, h })
    }
}
