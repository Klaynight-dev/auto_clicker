//! One-shot global left-click capture: the click is swallowed, so the app under the cursor never receives it.
//! Clicks on our own window pass through (so its Cancel button still works).
use std::ptr::{null, null_mut};
use std::sync::{Mutex, atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering}};
use windows_sys::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

type Done = Box<dyn FnOnce((i32, i32)) + Send>;
static DONE: Mutex<Option<Done>> = Mutex::new(None);
static THREAD: AtomicU32 = AtomicU32::new(0);
static OWN: AtomicIsize = AtomicIsize::new(0); // our window handle
static SWALLOW_UP: AtomicBool = AtomicBool::new(false);

unsafe extern "system" fn hook(code: i32, w: WPARAM, l: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let pt = unsafe { (*(l as *const MSLLHOOKSTRUCT)).pt };
        let own = unsafe { GetAncestor(WindowFromPoint(pt), GA_ROOT) } as isize == OWN.load(Ordering::SeqCst);
        match w as u32 {
            WM_LBUTTONDOWN if !own => {
                if let Some(done) = DONE.lock().unwrap().take() {
                    SWALLOW_UP.store(true, Ordering::SeqCst);
                    done((pt.x, pt.y));
                    return 1;
                }
            }
            WM_LBUTTONUP if SWALLOW_UP.swap(false, Ordering::SeqCst) => {
                unsafe { PostThreadMessageW(THREAD.load(Ordering::SeqCst), WM_QUIT, 0, 0) }; // done: remove the hook
                return 1;
            }
            _ => {}
        }
    }
    unsafe { CallNextHookEx(null_mut(), code, w, l) }
}

pub fn pick(own: isize, done: Done) {
    cancel();
    OWN.store(own, Ordering::SeqCst);
    *DONE.lock().unwrap() = Some(done);
    std::thread::spawn(|| unsafe {
        THREAD.store(GetCurrentThreadId(), Ordering::SeqCst);
        let h = SetWindowsHookExW(WH_MOUSE_LL, Some(hook), GetModuleHandleW(null()), 0);
        if h.is_null() { return; }
        let mut m = std::mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {}
        UnhookWindowsHookEx(h);
        THREAD.store(0, Ordering::SeqCst);
    });
}

pub fn cancel() {
    DONE.lock().unwrap().take();
    let t = THREAD.load(Ordering::SeqCst);
    if t != 0 { unsafe { PostThreadMessageW(t, WM_QUIT, 0, 0) }; }
}
