//! Shell-generated thumbnails and icons, copied into owned RGBA buffers.
use windows::{core::Interface, Win32::{Foundation::SIZE, Graphics::Gdi::{GetObjectW, GetDIBits, GetDC, ReleaseDC, DeleteObject, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS}, UI::Shell::{IShellItemImageFactory, SIIGBF_ICONONLY, SIIGBF_THUMBNAILONLY, SIGDN_DESKTOPABSOLUTEPARSING}}};
struct BitmapGuard(windows::Win32::Graphics::Gdi::HBITMAP);
impl Drop for BitmapGuard { fn drop(&mut self) { unsafe { let _ = DeleteObject(self.0); } } }
struct DcGuard(windows::Win32::Graphics::Gdi::HDC);
impl Drop for DcGuard { fn drop(&mut self) { unsafe { let _ = ReleaseDC(None, self.0); } } }
pub struct Pixels { pub width: usize, pub height: usize, pub rgba: Vec<u8> }
pub fn load(id: &str, thumbnail: bool) -> Result<Pixels, String> {
    let _apartment = crate::items::Apartment::new().map_err(|e| e.to_string())?;
    let mut result = None;
    crate::items::visit_until(|item| {
        if result.is_some() || crate::items::display(&item, SIGDN_DESKTOPABSOLUTEPARSING)? != id { return Ok(false); }
        let factory: IShellItemImageFactory = item.cast()?;
        let edge = if thumbnail { 256 } else { 32 };
        let bitmap = unsafe { factory.GetImage(SIZE { cx: edge, cy: edge }, if thumbnail { SIIGBF_THUMBNAILONLY } else { SIIGBF_ICONONLY })? };
        let _bitmap_guard = BitmapGuard(bitmap);
        let pixels = unsafe {
            let mut bm = BITMAP::default();
            let got = GetObjectW(bitmap, std::mem::size_of::<BITMAP>() as i32, Some((&mut bm as *mut BITMAP).cast()));
            let w = bm.bmWidth; let h = bm.bmHeight.checked_abs().unwrap_or(0);
            if got == 0 || w <= 0 || h <= 0 || w > 512 || h > 512 { None } else {
                let mut info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() }, ..Default::default() };
                let mut data = vec![0u8; (w*h*4) as usize];
                let dc = GetDC(None);
                let lines = if dc.is_invalid() { 0 } else { let _dc_guard = DcGuard(dc); GetDIBits(dc, bitmap, 0, h as u32, Some(data.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS) };
                if lines != h { None } else {
                    let opaque = data.chunks_exact(4).all(|p| p[3] == 0);
                    for p in data.chunks_exact_mut(4) { p.swap(0,2); if opaque { p[3] = 255; } }
                    Some(Pixels { width: w as usize, height: h as usize, rgba: data })
                }
            }
        };
        result = pixels;
        Ok(true)
    }).map_err(|e| e.to_string())?;
    result.ok_or_else(|| "Shell image unavailable".into())
}
