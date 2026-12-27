#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod model;
#[cfg(windows)] mod shell;
#[cfg(windows)] mod shell_notifications;
#[cfg(windows)] mod items;
#[cfg(windows)] mod ui;
#[cfg(windows)] mod preview;
#[cfg(windows)]
fn main() -> eframe::Result<()> {
    eframe::run_native("RustRecycle", eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_icon(app_icon()).with_inner_size([1180.0, 720.0]).with_min_inner_size([720.0, 440.0]),
        ..Default::default()
    }, Box::new(|cc| Ok(Box::new(ui::RecycleApp::new(cc)))))
}
#[cfg(not(windows))]
fn main() { eprintln!("RustRecycle requires Windows 10 or 11."); }

#[cfg(windows)]
fn app_icon() -> eframe::egui::IconData {
    let mut rgba = vec![0u8; 64*64*4];
    for y in 0..64 { for x in 0..64 {
        let p = (y*64+x)*4;
        let inside = (x as i32-32).pow(2)+(y as i32-32).pow(2) <= 30*30;
        if inside { rgba[p..p+4].copy_from_slice(&[24,92,98,255]); }
        let body = (19..45).contains(&x) && (25..49).contains(&y);
        let lid = (15..49).contains(&x) && (19..23).contains(&y);
        let handle = (26..38).contains(&x) && (15..19).contains(&y);
        if body || lid || handle { rgba[p..p+4].copy_from_slice(&[240,248,248,255]); }
        if body && ((25..28).contains(&x)||(36..39).contains(&x)) && (29..45).contains(&y) { rgba[p..p+4].copy_from_slice(&[24,92,98,255]); }
    }}
    eframe::egui::IconData { rgba, width:64, height:64 }
}
