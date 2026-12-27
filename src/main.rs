#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod model;
#[cfg(windows)] mod shell;
#[cfg(windows)] mod items;
#[cfg(windows)] mod ui;
#[cfg(windows)] mod preview;
#[cfg(windows)]
fn main() -> eframe::Result<()> {
    eframe::run_native("RustRecycle", eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default().with_inner_size([1000.0, 650.0]).with_min_inner_size([500.0, 350.0]),
        ..Default::default()
    }, Box::new(|cc| Ok(Box::new(ui::RecycleApp::new(cc)))))
}
#[cfg(not(windows))]
fn main() { eprintln!("RustRecycle requires Windows 10 or 11."); }
