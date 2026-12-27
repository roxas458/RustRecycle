use crate::{items::{self, Item}, shell};
use eframe::egui;
use std::{collections::HashSet, sync::mpsc::{self, Receiver}, time::Duration};

#[derive(Clone, Copy)]
enum Action { Refresh, Restore, Delete, Empty }
pub struct RecycleApp {
    rows: Vec<Item>, selected: HashSet<String>, search: String, kind: String,
    pending: Option<Receiver<(Result<Vec<Item>, String>, Option<String>)>>,
    error: Option<String>, confirm: Option<Action>, dark: bool, ru: bool, sort: usize, reverse: bool,
}
impl RecycleApp {
    pub fn new() -> Self {
        let mut app = Self { rows: vec![], selected: HashSet::new(), search: String::new(), kind: String::new(),
            pending: None, error: None, confirm: None, dark: true, ru: false, sort: 0, reverse: false };
        app.run(Action::Refresh); app
    }
    fn run(&mut self, action: Action) {
        if self.pending.is_some() { return; }
        let ids = self.selected.clone();
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx); self.error = None;
        std::thread::spawn(move || {
            let result = match action {
                Action::Refresh => Ok(()), Action::Restore => items::operate(ids, true),
                Action::Delete => items::operate(ids, false), Action::Empty => shell::empty(),
            };
            let _ = tx.send((items::list(), result.err()));
        });
    }
}
impl eframe::App for RecycleApp {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok((result, operation_error)) => {
                    self.pending = None;
                    self.error = operation_error;
                    match result {
                        Ok(rows) => { self.rows = rows; self.selected.retain(|id| self.rows.iter().any(|r| &r.id == id)); }
                        Err(e) => { self.rows.clear(); self.selected.clear(); self.error = Some(format!("{} {}", self.error.take().unwrap_or_default(), e)); }
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => { self.pending = None; self.error = Some("Worker stopped".into()); }
                Err(mpsc::TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(100)),
            }
        }
        let ru = self.ru;
        let t = |en: &'static str, r: &'static str| if ru { r } else { en };
        ctx.set_visuals(if self.dark { egui::Visuals::dark() } else { egui::Visuals::light() });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("RustRecycle");
                ui.checkbox(&mut self.dark, t("Dark", "Тёмная"));
                ui.checkbox(&mut self.ru, "Русский");
            });
            ui.separator();
            let idle = self.pending.is_none() && self.confirm.is_none();
            ui.horizontal_wrapped(|ui| {
                if ui.add_enabled(idle, egui::Button::new(t("Refresh", "Обновить"))).clicked() { self.run(Action::Refresh); }
                for (action, label, enabled) in [
                    (Action::Restore, t("Restore", "Восстановить"), !self.selected.is_empty()),
                    (Action::Delete, t("Delete permanently", "Удалить навсегда"), !self.selected.is_empty()),
                    (Action::Empty, t("Empty bin", "Очистить корзину"), !self.rows.is_empty()),
                ] {
                    if ui.add_enabled(idle && enabled, egui::Button::new(label)).clicked() { self.confirm = Some(action); }
                }
                if !idle && self.pending.is_some() { ui.spinner(); }
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.search).hint_text(t("Search name or path", "Поиск имени или пути")));
                ui.add(egui::TextEdit::singleline(&mut self.kind).hint_text(t("File type", "Тип файла")));
                egui::ComboBox::from_id_salt("sort").selected_text([t("Name","Имя"),t("Size","Размер"),t("Type","Тип"),t("Original location","Исходный путь")][self.sort]).show_ui(ui, |ui| {
                    for (i,label) in [t("Name","Имя"),t("Size","Размер"),t("Type","Тип"),t("Original location","Исходный путь")].iter().enumerate() { ui.selectable_value(&mut self.sort,i,*label); }
                });
                ui.checkbox(&mut self.reverse, t("Descending","По убыванию"));
            });
            let q = self.search.to_lowercase(); let k = self.kind.to_lowercase();
            let mut visible: Vec<&Item> = self.rows.iter().filter(|r| (r.name.to_lowercase().contains(&q) || r.original.to_lowercase().contains(&q)) && r.kind.to_lowercase().contains(&k)).collect();
            visible.sort_by(|a,b| {
                let order = match self.sort { 1 => a.bytes.cmp(&b.bytes), 2 => a.kind.cmp(&b.kind), 3 => a.original.cmp(&b.original), _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()) };
                if self.reverse { order.reverse() } else { order }
            });
            ui.horizontal(|ui| {
                if ui.add_enabled(idle, egui::Button::new(t("Select visible","Выбрать видимые"))).clicked() { self.selected.extend(visible.iter().map(|r| r.id.clone())); }
                if ui.add_enabled(idle, egui::Button::new(t("Clear selection","Снять выделение"))).clicked() { self.selected.clear(); }
                ui.label(format!("{}: {} / {}", t("Selected","Выбрано"), self.selected.len(), self.rows.len()));
            });
            if let Some(e) = &self.error { ui.colored_label(egui::Color32::LIGHT_RED, e); }
            ui.separator();
            egui::ScrollArea::vertical().show_rows(ui, 70.0, visible.len(), |ui, range| {
                for r in &visible[range] {
                    ui.horizontal(|ui| {
                        let mut checked = self.selected.contains(&r.id);
                        if ui.add_enabled(idle, egui::Checkbox::without_text(&mut checked)).changed() {
                            if checked { self.selected.insert(r.id.clone()); } else { self.selected.remove(&r.id); }
                        }
                        ui.vertical(|ui| {
                            ui.strong(&r.name);
                            ui.label(format!("{}  |  {}  |  {}", r.kind, r.size, r.deleted));
                            ui.label(&r.original);
                        });
                    });
                    ui.separator();
                }
            });
        });
        if let Some(action) = self.confirm {
            egui::Window::new(t("Confirm","Подтверждение")).collapsible(false).resizable(false).show(ctx, |ui| {
                ui.label(match action {
                    Action::Restore => t("Restore selected items?","Восстановить выбранные файлы?"),
                    Action::Delete => t("Permanently delete selected items?","Удалить выбранные файлы навсегда?"),
                    _ => t("Permanently empty the entire system bin?","Очистить всю системную корзину навсегда?"),
                });
                ui.horizontal(|ui| {
                    if ui.button(t("Cancel","Отмена")).clicked() { self.confirm = None; }
                    if ui.button(t("Continue","Продолжить")).clicked() { self.confirm = None; self.run(action); }
                });
            });
        }
    }
}
