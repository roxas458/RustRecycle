use crate::{model::{BinStats, format_size}, shell};
use eframe::egui;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

pub struct RecycleApp {
    stats: Option<BinStats>,
    pending: Option<Receiver<Result<BinStats, String>>>,
    error: Option<String>,
    confirm: bool,
    dark: bool,
}

impl RecycleApp {
    pub fn new() -> Self {
        let mut app = Self { stats: None, pending: None, error: None, confirm: false, dark: true };
        app.run(false);
        app
    }
    fn run(&mut self, empty: bool) {
        if self.pending.is_some() { return; }
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx);
        self.error = None;
        std::thread::spawn(move || {
            let result = if empty { shell::empty().and_then(|_| shell::query()) } else { shell::query() };
            let _ = tx.send(result);
        });
    }
}

impl eframe::App for RecycleApp {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok(result) => {
                    self.pending = None;
                    match result { Ok(stats) => self.stats = Some(stats), Err(e) => { self.error = Some(e); self.stats = None; } }
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.pending = None;
                    self.error = Some("Background operation stopped.".into());
                    self.stats = None;
                }
                Err(mpsc::TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(100)),
            }
        }
        ctx.set_visuals(if self.dark { egui::Visuals::dark() } else { egui::Visuals::light() });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("RustRecycle");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.checkbox(&mut self.dark, "Dark");
                });
            });
            ui.separator();
            ui.add_space(24.0);
            ui.heading("Recycle Bin");
            if let Some(stats) = self.stats {
                ui.label(format!("{} items  |  {}", stats.items, format_size(stats.bytes)));
            } else { ui.label("Statistics unavailable"); }
            ui.add_space(16.0);
            let idle = self.pending.is_none() && !self.confirm;
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(idle, egui::Button::new("Refresh")).clicked() { self.run(false); }
                if ui.add_enabled(idle, egui::Button::new("Browse / Restore in Explorer")).clicked() {
                    if let Err(e) = shell::open_system_bin() { self.error = Some(e); }
                }
                if ui.add_enabled(idle && self.stats.is_some_and(|s| s.items > 0), egui::Button::new("Empty Recycle Bin")).clicked() {
                    self.confirm = true;
                }
            });
            if self.pending.is_some() { ui.spinner(); }
            if let Some(error) = &self.error { ui.colored_label(egui::Color32::LIGHT_RED, error); }
            ui.add_space(24.0);
            ui.label("Native Windows Recycle Bin • 0.1.0 development");
        });
        if self.confirm {
            egui::Window::new("Confirm permanent deletion").collapsible(false).resizable(false).show(ctx, |ui| {
                ui.label("Permanently delete all items in the Windows Recycle Bin?");
                ui.label("This cannot be undone.");
                ui.horizontal(|ui| {
                    if ui.button("Cancel").clicked() { self.confirm = false; }
                    if ui.button("Continue").clicked() { self.confirm = false; self.run(true); }
                });
            });
        }
    }
}
