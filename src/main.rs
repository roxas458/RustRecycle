#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod model;
#[cfg(windows)]
mod shell;
#[cfg(windows)]
mod ui;

#[cfg(windows)]
fn main() -> eframe::Result<()> {
    eframe::run_native("RustRecycle", eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([900.0, 650.0]).with_min_inner_size([420.0, 300.0]),
        ..Default::default()
    }, Box::new(|_| Ok(Box::new(ui::RecycleApp::new()))))
}

#[cfg(not(windows))]
fn main() {
    eprintln!("RustRecycle requires Windows 10 or 11.");
}
