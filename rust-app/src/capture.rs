use std::{ffi::c_void, ptr::null_mut};
type Handle = *mut c_void;
#[link(name = "user32")]
extern "system" {
    fn GetForegroundWindow() -> Handle;
    fn GetWindowTextW(w: Handle, s: *mut u16, n: i32) -> i32;
    fn GetDC(w: Handle) -> Handle;
    fn ReleaseDC(w: Handle, d: Handle) -> i32;
    fn GetClientRect(w: Handle, r: *mut i32) -> i32;

}
#[link(name = "gdi32")]
extern "system" {
    fn CreateCompatibleDC(d: Handle) -> Handle;
    fn CreateDIBSection(
        d: Handle,
        i: *const u32,
        u: u32,
        p: *mut Handle,
        h: Handle,
        o: u32,
    ) -> Handle;
    fn SelectObject(d: Handle, h: Handle) -> Handle;
    fn BitBlt(d: Handle, x: i32, y: i32, w: i32, h: i32, s: Handle, a: i32, b: i32, op: u32)
        -> i32;
    fn GdiFlush() -> i32;
    fn DeleteDC(d: Handle) -> i32;
    fn DeleteObject(h: Handle) -> i32;
}
pub enum Region{Lane,Skills,Glass}
pub struct Surface {
    dc: Handle,
    bmp: Handle,
    old: Handle,
    p: Handle,
    w: i32,
    h: i32,
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.bmp);
            DeleteDC(self.dc);
        }
    }
}
impl Surface {
    unsafe fn make(src: Handle, w: i32, h: i32) -> Option<Self> {
        let mut info = [0u32; 11];
        info[..4].copy_from_slice(&[40, w as u32, (-h) as u32, 32 << 16 | 1]);
        let mut p = null_mut();
        let dc = CreateCompatibleDC(src);
        if dc.is_null() {
            return None;
        }
        let bmp = CreateDIBSection(src, info.as_ptr(), 0, &mut p, null_mut(), 0);
        let old = SelectObject(dc, bmp);
        let surface = Self {
            dc,
            bmp,
            old,
            p,
            w,
            h,
        };
        if old.is_null() || p.is_null() || bmp.is_null() {
            return None;
        }
        Some(surface)
    }
    pub fn read(cache: &mut Option<Self>, region:Region) -> Option<(&[u32], usize, usize, i32)> {
        unsafe {
            let window = GetForegroundWindow();
            let mut name = [0u16; 128];
            let n = GetWindowTextW(window, name.as_mut_ptr(), 128);
            let title = String::from_utf16_lossy(&name[..n as usize]);
            if title != "Dota 2" && !title.starts_with("Dota 2 -") {
                return None;
            }
            let mut rect = [0; 4];
            if GetClientRect(window, rect.as_mut_ptr()) == 0 {
                return None;
            }
            let [_, _, width, height] = rect;
            if !(640..=8192).contains(&width) || !(480..=4320).contains(&height) {
                return None;
            }
            let skills=matches!(region,Region::Skills);
            let glass=matches!(region,Region::Glass);
            let w = if glass{width/12}else if skills{height*420/1080}else{width.min(1800)};
            let h = if glass{height/12}else if skills{height*48/1080}else{(height * 3 / 4).min(1200)};
            let src = GetDC(window);
            if src.is_null() {
                return None;
            }
            if cache.as_ref().map(|s| (s.w, s.h)) != Some((w, h)) {
                *cache = Self::make(src, w, h)
            }
            let ok = cache.as_ref().is_some_and(|s| {
                if glass {return windows_sys::Win32::Graphics::Gdi::StretchBlt(s.dc,0,0,w,h,src,0,0,width,height,0xcc0020)!=0&&GdiFlush()!=0}
                BitBlt(
                    s.dc,
                    0,
                    0,
                    w,
                    h,
                    src,
                    (width - w) / 2,
                    if skills{height-height*184/1080}else{(height - h) / 2},
                    0xcc0020,
                ) != 0
                    && GdiFlush() != 0
            });
            ReleaseDC(window, src);
            if !ok || GetForegroundWindow() != window {
                return None;
            }
            let s = cache.as_ref()?;
            // The DIB stays selected and alive until the next mutable borrow.
            Some((
                std::slice::from_raw_parts(s.p.cast(), (w * h) as usize),
                w as usize,
                h as usize,
                height,
            ))
        }
    }
}
