use crate::{items::{self, Item}, shell};
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{collections::{HashSet, HashMap, VecDeque}, sync::mpsc::{self, Receiver}, time::{Duration, Instant}};

#[derive(Clone, Copy)]
enum Action { Refresh, Restore, Delete, Empty }
#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Settings { dark: bool, russian: bool, auto_refresh: bool, refresh_seconds: u64, show_details: bool }
impl Default for Settings {
    fn default() -> Self { Self { dark: true, russian: false, auto_refresh: true, refresh_seconds: 10, show_details: true } }
}
pub struct RecycleApp {
    rows: Vec<Item>, selected: HashSet<String>, search: String, kind: String,
    pending: Option<Receiver<(Result<Vec<Item>, String>, Option<String>)>>,
    error: Option<String>, confirm: Option<Action>, settings: Settings,
    sort: usize, reverse: bool, last_refresh: Instant, selected_item: Option<String>,
    settings_open: bool, preview_id: Option<String>, preview_rx: Option<Receiver<(String, Option<crate::preview::Pixels>)>>, preview_texture: Option<egui::TextureHandle>,
    thumbnails: HashMap<String, Option<egui::TextureHandle>>, thumbnail_order: VecDeque<String>,
    icons: HashMap<String, Option<egui::TextureHandle>>, icon_order: VecDeque<String>, icon_rx: Option<Receiver<(String, Option<crate::preview::Pixels>)>>,
}
impl RecycleApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let settings = cc.storage.and_then(|s| eframe::get_value(s, "settings")).unwrap_or_default();
        let mut app = Self { rows: vec![], selected: HashSet::new(), search: String::new(), kind: String::new(),
            pending: None, error: None, confirm: None, settings, sort: 0, reverse: false,
            last_refresh: Instant::now(), selected_item: None, settings_open: false, preview_id: None, preview_rx: None, preview_texture: None, thumbnails: HashMap::new(), thumbnail_order: VecDeque::new(), icons: HashMap::new(), icon_order: VecDeque::new(), icon_rx: None };
        app.run(Action::Refresh); app
    }
    fn run(&mut self, action: Action) {
        if self.pending.is_some() { return; }
        let ids = self.selected.clone();
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx); self.error = None; self.last_refresh = Instant::now();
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
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, "settings", &self.settings);
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.settings.auto_refresh && self.last_refresh.elapsed() >= Duration::from_secs(self.settings.refresh_seconds.clamp(5,60)) && self.pending.is_none() && self.confirm.is_none() && !self.error.as_ref().is_some_and(|e| e.contains("0x80070050")) {
            self.run(Action::Refresh);
        }
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok((result, operation_error)) => {
                    self.pending = None; self.last_refresh = Instant::now(); self.error = operation_error;
                    match result {
                        Ok(rows) => {
                            self.rows = rows;
                            let ids: HashSet<&str> = self.rows.iter().map(|r| r.id.as_str()).collect();
                            self.selected.retain(|id| ids.contains(id.as_str()));
                            self.icons.retain(|id,_| ids.contains(id.as_str()));
                            self.icon_order.retain(|id| ids.contains(id.as_str()));
                            self.thumbnails.retain(|id,_| ids.contains(id.as_str()));
                            self.thumbnail_order.retain(|id| ids.contains(id.as_str()));
                            if self.selected_item.as_ref().is_some_and(|id| !ids.contains(id.as_str())) { self.selected_item = None; }
                        }
                        Err(e) => { self.rows.clear(); self.selected.clear(); self.error = Some(format!("{} {}", self.error.take().unwrap_or_default(), e)); }
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => { self.pending = None; self.error = Some(if self.settings.russian { "Фоновый поток остановлен".into() } else { "Worker stopped".into() }); }
                Err(mpsc::TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(150)),
            }
        }
        if let Some(rx) = &self.preview_rx {
            match rx.try_recv() {
                Ok((id, pixels)) => {
                    self.preview_rx = None;
                    if self.selected_item.as_ref() == Some(&id) {
                        self.preview_texture = pixels.map(|p| ctx.load_texture("shell-preview", egui::ColorImage::from_rgba_unmultiplied([p.width,p.height], &p.rgba), egui::TextureOptions::LINEAR));
                        if self.thumbnails.len() >= 32 { if let Some(old) = self.thumbnail_order.pop_front() { self.thumbnails.remove(&old); } }
                        self.thumbnail_order.push_back(id.clone()); self.thumbnails.insert(id, self.preview_texture.clone());
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => { self.preview_rx = None; }
                Err(mpsc::TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(150)),
            }
        }
        if self.preview_id != self.selected_item && self.preview_rx.is_none() {
            self.preview_id = self.selected_item.clone(); self.preview_texture = None;
            if let Some(id) = self.selected_item.clone() {
                if let Some(cached) = self.thumbnails.get(&id) { self.preview_texture = cached.clone(); } else {
                let (tx, rx) = mpsc::channel(); self.preview_rx = Some(rx);
                std::thread::spawn(move || {
                    let image = crate::preview::load(&id, true).or_else(|_| crate::preview::load(&id, false)).ok();
                    let _ = tx.send((id, image));
                });
                }
            }
        }
        if let Some(rx) = &self.icon_rx {
            match rx.try_recv() {
                Ok((id, pixels)) => {
                    self.icon_rx = None;
                    if self.icons.len() >= 256 {
                        if let Some(old) = self.icon_order.pop_front() { self.icons.remove(&old); }
                    }
                    let texture = pixels.map(|p| ctx.load_texture("shell-icon", egui::ColorImage::from_rgba_unmultiplied([p.width,p.height], &p.rgba), egui::TextureOptions::LINEAR));
                    self.icon_order.push_back(id.clone()); self.icons.insert(id, texture);
                }
                Err(mpsc::TryRecvError::Disconnected) => { self.icon_rx = None; }
                Err(mpsc::TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(150)),
            }
        }
        let ru = self.settings.russian;
        let t = |en: &'static str, r: &'static str| if ru { r } else { en };
        let mut visuals = if self.settings.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        visuals.selection.bg_fill = if self.settings.dark { egui::Color32::from_rgb(35, 83, 91) } else { egui::Color32::from_rgb(190, 225, 228) };
        ctx.set_visuals(visuals);
        ctx.style_mut(|s| { s.spacing.item_spacing = egui::vec2(8.0, 5.0); s.spacing.button_padding = egui::vec2(9.0, 5.0); });

        // Keyboard shortcuts: F5 refresh, Ctrl+A select filtered rows, Esc clear selection,
        // Delete asks for confirmation before permanent deletion.
        let mut refresh = false; let mut select_all = false; let mut clear = false; let mut delete = false;
        ctx.input(|i| {
            refresh = i.key_pressed(egui::Key::F5);
            select_all = i.modifiers.command && i.key_pressed(egui::Key::A);
            clear = i.key_pressed(egui::Key::Escape);
            delete = i.key_pressed(egui::Key::Delete);
        });
        if refresh && self.confirm.is_none() { self.run(Action::Refresh); }
        if clear && !ctx.wants_keyboard_input() { if self.confirm.is_some() { self.confirm = None; } else { self.selected.clear(); self.selected_item = None; } }
        if delete && !ctx.wants_keyboard_input() && self.pending.is_none() && !self.selected.is_empty() && self.confirm.is_none() { self.confirm = Some(Action::Delete); }

        let idle = self.pending.is_none() && self.confirm.is_none();
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("RustRecycle");
                ui.label(egui::RichText::new("0.1.0").small().weak());
                if ui.button(t("Settings","Настройки")).clicked() { self.settings_open = !self.settings_open; }
                ui.separator();
                if ui.button(t("Windows bin","Корзина Windows")).clicked() { if let Err(e) = shell::open_system_bin() { self.error = Some(e); } }
                if ui.add_enabled(idle, egui::Button::new(t("Refresh", "Обновить"))).clicked() { self.run(Action::Refresh); }
                if ui.add_enabled(idle && !self.selected.is_empty(), egui::Button::new(t("Restore", "Восстановить"))).clicked() { self.confirm = Some(Action::Restore); }
                if ui.add_enabled(idle && !self.selected.is_empty(), egui::Button::new(t("Delete permanently", "Удалить навсегда"))).clicked() { self.confirm = Some(Action::Delete); }
                if ui.add_enabled(idle && !self.rows.is_empty(), egui::Button::new(t("Empty bin", "Очистить корзину"))).clicked() { self.confirm = Some(Action::Empty); }
                if self.pending.is_some() { ui.spinner(); }
            });
            ui.horizontal(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(220.0).hint_text(t("Search name or path", "Поиск имени или пути")));
                ui.add(egui::TextEdit::singleline(&mut self.kind).desired_width(120.0).hint_text(t("Type filter", "Фильтр типа")));
                egui::ComboBox::from_id_salt("sort").selected_text([t("Name","Имя"),t("Size","Размер"),t("Type","Тип"),t("Location","Расположение"),t("Date deleted","Дата удаления")][self.sort]).show_ui(ui, |ui| {
                    for (i,label) in [t("Name","Имя"),t("Size","Размер"),t("Type","Тип"),t("Location","Расположение"),t("Date deleted","Дата удаления")].iter().enumerate() { ui.selectable_value(&mut self.sort,i,*label); }
                });
                ui.checkbox(&mut self.reverse, t("Descending","По убыванию"));
            });
        });

        let q = self.search.to_lowercase(); let k = self.kind.to_lowercase();
        let mut visible: Vec<&Item> = self.rows.iter().filter(|r| (r.name.to_lowercase().contains(&q) || r.original.to_lowercase().contains(&q)) && r.kind.to_lowercase().contains(&k)).collect();
        visible.sort_by(|a,b| {
            let order = match self.sort { 1 => a.bytes.cmp(&b.bytes), 2 => a.kind.cmp(&b.kind), 3 => a.original.cmp(&b.original), 4 => a.deleted_ticks.cmp(&b.deleted_ticks), _ => a.name.to_lowercase().cmp(&b.name.to_lowercase()) };
            if self.reverse { order.reverse() } else { order }
        });
        if select_all && !ctx.wants_keyboard_input() && idle { self.selected.extend(visible.iter().map(|r| r.id.clone())); }

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("{}: {} / {}", t("Selected","Выбрано"), self.selected.len(), self.rows.len()));
                ui.separator();
                ui.label(format!("{} {}", t("Visible","Показано"), visible.len()));
                ui.separator();
                if self.pending.is_some() { ui.label(t("Working…","Выполняется…")); }
                else { ui.label(t("Ready","Готово")); }
                if let Some(e) = &self.error { ui.colored_label(egui::Color32::LIGHT_RED, format!("{}: {}", t("Operation error","Ошибка операции"), e)); }
            });
        });

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.columns(if self.settings.show_details { 2 } else { 1 }, |cols| {
                let table_ui = &mut cols[0];
                egui::ScrollArea::both().show_rows(table_ui, 24.0, visible.len(), |ui, range| {
                    egui::Grid::new("recycle_table").striped(true).min_col_width(70.0).show(ui, |ui| {
                        ui.strong(""); ui.strong(t("Name","Имя")); ui.strong(t("Original location","Исходное расположение"));
                        ui.strong(t("Deleted","Удалён")); ui.strong(t("Type","Тип")); ui.strong(t("Size","Размер")); ui.end_row();
                        for row in &visible[range] {
                            let mut checked = self.selected.contains(&row.id);
                            if ui.add_enabled(idle, egui::Checkbox::without_text(&mut checked)).changed() {
                                if checked { self.selected.insert(row.id.clone()); } else { self.selected.remove(&row.id); }
                            }
                            let response = ui.horizontal(|ui| {
                                if let Some(Some(texture)) = self.icons.get(&row.id) {
                                    ui.add(egui::Image::new(texture).fit_to_exact_size(egui::vec2(18.0,18.0)));
                                } else {
                                    ui.allocate_space(egui::vec2(18.0,18.0));
                                    if self.icon_rx.is_none() && !self.icons.contains_key(&row.id) {
                                        let id = row.id.clone(); let (tx, rx) = mpsc::channel(); self.icon_rx = Some(rx);
                                        std::thread::spawn(move || { let image = crate::preview::load(&id, false).ok(); let _ = tx.send((id,image)); });
                                    }
                                }
                                ui.selectable_label(self.selected_item.as_deref() == Some(row.id.as_str()), &row.name)
                            }).inner;
                            if response.clicked() { self.selected_item = Some(row.id.clone()); }
                            response.context_menu(|ui| {
                                if ui.add_enabled(idle, egui::Button::new(t("Restore", "Восстановить"))).clicked() { self.selected.clear(); self.selected.insert(row.id.clone()); self.confirm = Some(Action::Restore); ui.close_menu(); }
                                if ui.add_enabled(idle, egui::Button::new(t("Delete permanently", "Удалить навсегда"))).clicked() { self.selected.clear(); self.selected.insert(row.id.clone()); self.confirm = Some(Action::Delete); ui.close_menu(); }
                            });
                            ui.label(&row.original); ui.label(&row.deleted); ui.label(&row.kind); ui.label(&row.size); ui.end_row();
                        }
                    });
                });
                if self.settings.show_details {
                    let panel = &mut cols[1];
                    panel.heading(t("Details", "Сведения"));
                    if let Some(item) = self.selected_item.as_ref().and_then(|id| self.rows.iter().find(|r| &r.id == id)) {
                        panel.label(item.name.as_str());
                        panel.separator();
                        panel.label(format!("{}: {}", t("Original path","Исходный путь"), item.original));
                        panel.label(format!("{}: {}", t("Deleted","Удалён"), item.deleted));
                        panel.label(format!("{}: {}", t("Type","Тип"), item.kind));
                        panel.label(format!("{}: {}", t("Size","Размер"), item.size));
                        if let Some(texture) = &self.preview_texture {
                            if self.preview_id.as_ref() == Some(&item.id) { panel.image(texture); }
                        } else { panel.small(t("Preview unavailable or loading", "Предпросмотр недоступен или загружается")); }
                    } else { panel.label(t("Select an item to see details.", "Выберите файл для просмотра сведений.")); }
                }
            });
        });

        egui::Window::new(t("Settings", "Настройки")).id(egui::Id::new("settings")).open(&mut self.settings_open).resizable(false).show(ctx, |ui| {
            ui.checkbox(&mut self.settings.dark, t("Dark theme", "Тёмная тема"));
            ui.checkbox(&mut self.settings.russian, t("Russian language", "Русский язык"));
            ui.checkbox(&mut self.settings.auto_refresh, t("Auto-refresh", "Автообновление"));
            ui.add_enabled(self.settings.auto_refresh, egui::Slider::new(&mut self.settings.refresh_seconds, 5..=60).text(t("Refresh interval (seconds)", "Интервал (секунды)")));
            ui.checkbox(&mut self.settings.show_details, t("Show details panel", "Показывать панель сведений"));
        });

        if self.error.as_ref().is_some_and(|e| e.contains("0x80070050")) {
            egui::Window::new(t("Restore conflict","Конфликт восстановления")).collapsible(false).show(ctx, |ui| {
                ui.label(t("A destination exists or cannot be checked. Nothing was restored during preflight.", "Исходный путь занят или недоступен для проверки. Предварительная проверка остановила восстановление."));
                if ui.button(t("Open Windows Recycle Bin","Открыть корзину Windows")).clicked() { let _ = shell::open_system_bin(); }
                if ui.button(t("Close","Закрыть")).clicked() { self.error = None; }
            });
        }
        if let Some(action) = self.confirm {
            egui::Window::new(t("Confirm action","Подтверждение")).collapsible(false).resizable(false).show(ctx, |ui| {
                ui.label(format!("{}: {}", t("Selected items","Выбрано объектов"), self.selected.len()));
                ui.label(match action {
                    Action::Restore => t("Restore selected items?","Восстановить выбранные файлы?"),
                    Action::Delete => t("Permanently delete selected items?","Удалить выбранные файлы навсегда?"),
                    _ => t("Permanently empty the entire system bin?","Очистить всю системную корзину навсегда?"),
                });
                if matches!(action, Action::Restore) { ui.small(t("Existing destinations are not overwritten. Resolve conflicts in Windows Explorer and retry.", "Существующие файлы не перезаписываются. Разрешите конфликт в Проводнике и повторите попытку.")); }
                ui.horizontal(|ui| {
                    if ui.button(t("Cancel","Отмена")).clicked() { self.confirm = None; }
                    if ui.add_enabled(self.pending.is_none(), egui::Button::new(t("Continue","Продолжить"))).clicked() { self.confirm = None; self.run(action); }
                });
            });
        }
        if self.settings.auto_refresh { ctx.request_repaint_after(Duration::from_secs(self.settings.refresh_seconds.clamp(5,60))); }
    }
}
