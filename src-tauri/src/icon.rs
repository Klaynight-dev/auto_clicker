//! The shell icon of a program, shortcut or file, as a PNG data URL for the UI.
use base64::{Engine, engine::general_purpose::STANDARD};
use windows_sys::Win32::{
    Graphics::Gdi::*,
    System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED},
    UI::{Shell::{SHFILEINFOW, SHGFI_ICON, SHGFI_LARGEICON, SHGetFileInfoW}, WindowsAndMessaging::*},
};

/// 32-bit top-down BGRA pixels of a bitmap.
unsafe fn pixels(bm: HBITMAP, w: i32, h: i32) -> Option<Vec<u8>> {
    unsafe {
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, ..std::mem::zeroed() };
        let mut buf = vec![0u8; (w * h * 4) as usize];
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        let n = GetDIBits(dc, bm, 0, h as u32, buf.as_mut_ptr().cast(), &mut bi, DIB_RGB_COLORS);
        DeleteDC(dc);
        (n != 0).then_some(buf)
    }
}

pub fn of(path: &str) -> Option<String> {
    let wide: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
    unsafe {
        CoInitializeEx(std::ptr::null(), COINIT_APARTMENTTHREADED as u32); // shortcuts need COM; already-initialised is fine
        let mut sfi: SHFILEINFOW = std::mem::zeroed();
        if SHGetFileInfoW(wide.as_ptr(), 0, &mut sfi, size_of::<SHFILEINFOW>() as u32, SHGFI_ICON | SHGFI_LARGEICON) == 0 || sfi.hIcon.is_null() {
            return None;
        }
        let mut ii: ICONINFO = std::mem::zeroed();
        let got = GetIconInfo(sfi.hIcon, &mut ii) != 0;
        let out = got.then(|| {
            let mut b: BITMAP = std::mem::zeroed();
            GetObjectW(ii.hbmColor, size_of::<BITMAP>() as i32, (&mut b as *mut BITMAP).cast());
            let (w, h) = (b.bmWidth, b.bmHeight);
            let mut px = pixels(ii.hbmColor, w, h)?;
            if px.chunks_exact(4).all(|p| p[3] == 0) {
                // Old icons have no alpha channel: the mask (black = opaque) says what is drawn.
                let mask = pixels(ii.hbmMask, w, h)?;
                for (p, m) in px.chunks_exact_mut(4).zip(mask.chunks_exact(4)) { p[3] = if m[0] == 0 { 255 } else { 0 }; }
            }
            for p in px.chunks_exact_mut(4) { p.swap(0, 2); } // BGRA → RGBA
            let mut png = Vec::new();
            let mut enc = png::Encoder::new(&mut png, w as u32, h as u32);
            enc.set_color(png::ColorType::Rgba);
            enc.set_depth(png::BitDepth::Eight);
            enc.write_header().ok()?.write_image_data(&px).ok()?;
            Some(format!("data:image/png;base64,{}", STANDARD.encode(png)))
        }).flatten();
        if got { DeleteObject(ii.hbmColor.cast()); DeleteObject(ii.hbmMask.cast()); }
        DestroyIcon(sfi.hIcon);
        out
    }
}
