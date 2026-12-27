use crate::{items::{self, Item}, shell};
use eframe::egui;
use egui_extras::{Column, TableBuilder};
use serde::{Deserialize, Serialize};
use std::{collections::{HashSet, HashMap, VecDeque}, sync::mpsc::{self, Receiver}, time::{Duration, Instant}};

#[derive(Clone, Copy)]
enum Action { Refresh, Restore, Delete, Empty }
struct WakeOnDrop(egui::Context);
impl Drop for WakeOnDrop { fn drop(&mut self) { self.0.request_repaint(); } }
#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Settings { dark: bool, russian: bool, auto_refresh: bool, refresh_seconds: u64, show_details: bool, show_icons: bool }
impl Default for Settings {
    fn default() -> Self { Self { dark: true, russian: false, auto_refresh: false, refresh_seconds: 30, show_details: true, show_icons: true } }
}
pub struct RecycleApp {
    rows: Vec<Item>, selected: HashSet<String>, search: String, kind: String,
    ctx: egui::Context, shell_events: crate::shell_notifications::Listener, shell_dirty: bool,
    applied_theme: Option<bool>, startup_pending: bool,
    visible_indices: Vec<usize>, filter_key: Option<(String, String, usize, bool)>,
    total_bytes: u64, unknown_sizes: usize,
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
        let app = Self { rows: vec![], selected: HashSet::new(), search: String::new(), kind: String::new(),
            ctx: cc.egui_ctx.clone(), shell_events: crate::shell_notifications::start(cc.egui_ctx.clone()), shell_dirty: false, applied_theme: None, startup_pending: true, visible_indices: Vec::new(), filter_key: None, total_bytes: 0, unknown_sizes: 0, pending: None, error: None, confirm: None, settings, sort: 0, reverse: false,
            last_refresh: Instant::now(), selected_item: None, settings_open: false, preview_id: None, preview_rx: None, preview_texture: None, thumbnails: HashMap::new(), thumbnail_order: VecDeque::new(), icons: HashMap::new(), icon_order: VecDeque::new(), icon_rx: None };
        app
    }
    fn run(&mut self, action: Action) {
        if self.pending.is_some() { return; }
        let ids = if matches!(action, Action::Restore | Action::Delete) { self.selected.clone() } else { HashSet::new() };
        let ctx = self.ctx.clone();
        let (tx, rx) = mpsc::channel();
        self.pending = Some(rx); self.error = None; self.last_refresh = Instant::now();
        std::thread::spawn(move || {
            let _wake = WakeOnDrop(ctx.clone());
            let result = match action {
                Action::Refresh => Ok(()), Action::Restore => items::operate(ids, true),
                Action::Delete => items::operate(ids, false), Action::Empty => shell::empty(),
            };
            let _ = tx.send((items::list(), result.err()));
            ctx.request_repaint();
        });
    }
}
impl eframe::App for RecycleApp {
    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, "settings", &self.settings);
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if self.startup_pending { self.startup_pending = false; self.run(Action::Refresh); }
        self.shell_events.poll();
        while self.shell_events.events.try_recv().is_ok() { self.shell_dirty = true; }
        if self.shell_dirty && self.pending.is_none() && self.confirm.is_none() && self.last_refresh.elapsed() >= Duration::from_millis(350) { self.shell_dirty = false; self.run(Action::Refresh); }
        if self.shell_dirty && self.pending.is_none() && self.confirm.is_none() { ctx.request_repaint_after(Duration::from_millis(350)); }
        if (self.settings.auto_refresh || self.shell_events.failed) && self.last_refresh.elapsed() >= Duration::from_secs(self.settings.refresh_seconds.clamp(5,60)) && self.pending.is_none() && self.confirm.is_none() && !self.error.as_ref().is_some_and(|e| e.contains("0x80070050")) {
            self.run(Action::Refresh);
        }
        if let Some(rx) = &self.pending {
            match rx.try_recv() {
                Ok((result, operation_error)) => {
                    self.pending = None; self.last_refresh = Instant::now(); self.error = operation_error;
                    match result {
                        Ok(rows) => {
                            self.rows = rows;
                            self.filter_key = None;
                            if self.rows.is_empty() {
                                self.visible_indices = Vec::new(); self.selected = HashSet::new();
                                self.icons = HashMap::new(); self.icon_order = VecDeque::new();
                                self.thumbnails = HashMap::new(); self.thumbnail_order = VecDeque::new();
                                self.preview_texture = None; self.preview_id = None;
                            }
                            self.total_bytes = self.rows.iter().filter_map(|r| r.bytes).fold(0u64, u64::saturating_add);
                            self.unknown_sizes = self.rows.iter().filter(|r| r.bytes.is_none()).count();
                            let ids: HashSet<&str> = self.rows.iter().map(|r| r.id.as_str()).collect();
                            self.selected.retain(|id| ids.contains(id.as_str()));
                            self.icons.retain(|id,_| ids.contains(id.as_str()));
                            self.icon_order.retain(|id| ids.contains(id.as_str()));
                            self.thumbnails.retain(|id,_| ids.contains(id.as_str()));
                            self.thumbnail_order.retain(|id| ids.contains(id.as_str()));
                            if self.selected_item.as_ref().is_some_and(|id| !ids.contains(id.as_str())) { self.selected_item = None; self.preview_id = None; self.preview_texture = None; }
                        }
                        Err(e) => { self.error = Some(format!("{} {}", self.error.take().unwrap_or_default(), e)); }
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => { self.pending = None; self.last_refresh = Instant::now(); self.error = Some(if self.settings.russian { "Фоновый поток остановлен".into() } else { "Worker stopped".into() }); }
                Err(mpsc::TryRecvError::Empty) => {},
            }
        }
        if let Some(rx) = &self.preview_rx {
            match rx.try_recv() {
                Ok((id, pixels)) => {
                    self.preview_rx = None;
                    if self.settings.show_details && self.selected_item.as_ref() == Some(&id) {
                        self.preview_texture = pixels.map(|p| ctx.load_texture("shell-preview", egui::ColorImage::from_rgba_unmultiplied([p.width,p.height], &p.rgba), egui::TextureOptions::LINEAR));
                        if self.thumbnails.len() >= 4 { if let Some(old) = self.thumbnail_order.pop_front() { self.thumbnails.remove(&old); } }
                        self.thumbnail_order.push_back(id.clone()); self.thumbnails.insert(id, self.preview_texture.clone());
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => { self.preview_rx = None; self.preview_texture = None; }
                Err(mpsc::TryRecvError::Empty) => {},
            }
        }
        if !self.settings.show_details { self.preview_texture = None; self.preview_id = None; if !self.thumbnails.is_empty() { self.thumbnails = HashMap::new(); self.thumbnail_order = VecDeque::new(); } }
        if !self.settings.show_icons && !self.icons.is_empty() { self.icons = HashMap::new(); self.icon_order = VecDeque::new(); }
        if self.pending.is_none() && self.settings.show_details && self.preview_id != self.selected_item && self.preview_rx.is_none() {
            self.preview_id = self.selected_item.clone(); self.preview_texture = None;
            if let Some(id) = self.selected_item.clone() {
                if let Some(cached) = self.thumbnails.get(&id) { self.preview_texture = cached.clone(); } else {
                let (tx, rx) = mpsc::channel(); self.preview_rx = Some(rx);
                let ctx = ctx.clone();
                std::thread::spawn(move || {
                    let _wake = WakeOnDrop(ctx.clone());
                    let image = crate::preview::load(&id, true).or_else(|_| crate::preview::load(&id, false)).ok();
                    let _ = tx.send((id, image)); ctx.request_repaint();
                });
                }
            }
        }
        if let Some(rx) = &self.icon_rx {
            match rx.try_recv() {
                Ok((id, pixels)) => {
                    self.icon_rx = None;
                    if self.settings.show_icons && self.rows.iter().any(|r| r.id == id) {
                    if self.icons.len() >= 128 {
                        if let Some(old) = self.icon_order.pop_front() { self.icons.remove(&old); }
                    }
                    let texture = pixels.map(|p| ctx.load_texture("shell-icon", egui::ColorImage::from_rgba_unmultiplied([p.width,p.height], &p.rgba), egui::TextureOptions::LINEAR));
                    self.icon_order.push_back(id.clone()); self.icons.insert(id, texture);
                    }
                }
                Err(mpsc::TryRecvError::Disconnected) => { self.icon_rx = None; }
                Err(mpsc::TryRecvError::Empty) => {},
            }
        }
        let ru = self.settings.russian;
        let t = |en: &'static str, r: &'static str| if ru { r } else { en };
        if self.applied_theme != Some(self.settings.dark) {
        self.applied_theme = Some(self.settings.dark);
        let mut visuals = if self.settings.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        visuals.selection.bg_fill = if self.settings.dark { egui::Color32::from_rgb(35, 83, 91) } else { egui::Color32::from_rgb(190, 225, 228) };
        visuals.panel_fill = if self.settings.dark { egui::Color32::from_rgb(24,27,30) } else { egui::Color32::from_rgb(248,249,250) };
        visuals.override_text_color = Some(if self.settings.dark { egui::Color32::from_rgb(231,235,239) } else { egui::Color32::from_rgb(30,34,40) });
        visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(6);
        visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(6);
        visuals.widgets.active.corner_radius = egui::CornerRadius::same(6);
        ctx.set_visuals(visuals);
        ctx.style_mut(|s| {
            s.spacing.item_spacing = egui::vec2(10.0, 8.0);
            s.spacing.button_padding = egui::vec2(12.0, 8.0);
            s.spacing.interact_size.y = 30.0;
            s.text_styles.insert(egui::TextStyle::Body, egui::FontId::proportional(15.0));
            s.text_styles.insert(egui::TextStyle::Button, egui::FontId::proportional(15.0));
            s.text_styles.insert(egui::TextStyle::Small, egui::FontId::proportional(12.0));
        });

        }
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
                ui.heading(egui::RichText::new("RustRecycle").size(25.0).strong());
                ui.label(egui::RichText::new(env!("CARGO_PKG_VERSION")).small().weak());
                if ui.button(t("Settings","Настройки")).clicked() { self.settings_open = !self.settings_open; }
                });
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button(t("Windows bin","Корзина Windows")).clicked() { if let Err(e) = shell::open_system_bin() { self.error = Some(e); } }
                if ui.add_enabled(idle, egui::Button::new(t("↻ Refresh", "↻ Обновить"))).clicked() { self.run(Action::Refresh); }
                if ui.add_enabled(idle && !self.selected.is_empty(), egui::Button::new(t("↶ Restore", "↶ Восстановить"))).clicked() { self.confirm = Some(Action::Restore); }
                if ui.add_enabled(idle && !self.selected.is_empty(), egui::Button::new(t("× Delete permanently", "× Удалить навсегда"))).clicked() { self.confirm = Some(Action::Delete); }
                if ui.add_enabled(idle && !self.rows.is_empty(), egui::Button::new(egui::RichText::new(t("Empty bin", "Очистить корзину")).color(egui::Color32::WHITE)).fill(egui::Color32::from_rgb(145, 48, 48))).clicked() { self.confirm = Some(Action::Empty); }
                if self.pending.is_some() { ui.spinner(); }
            });
            ui.add_space(4.0);
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.add(egui::TextEdit::singleline(&mut self.search).desired_width(220.0).hint_text(t("Search name or path", "Поиск имени или пути")));
                ui.add(egui::TextEdit::singleline(&mut self.kind).desired_width(120.0).hint_text(t("Type filter", "Фильтр типа")));
                egui::ComboBox::from_id_salt("sort").selected_text([t("Name","Имя"),t("Size","Размер"),t("Type","Тип"),t("Location","Расположение"),t("Date deleted","Дата удаления")][self.sort]).show_ui(ui, |ui| {
                    for (i,label) in [t("Name","Имя"),t("Size","Размер"),t("Type","Тип"),t("Location","Расположение"),t("Date deleted","Дата удаления")].iter().enumerate() { ui.selectable_value(&mut self.sort,i,*label); }
                });
                ui.checkbox(&mut self.reverse, t("Descending","По убыванию"));
            });
        });

        let total_bytes = self.total_bytes;
        let unknown_sizes = self.unknown_sizes;
        let dirty = self.filter_key.as_ref().is_none_or(|(q,k,s,r)| q != &self.search || k != &self.kind || *s != self.sort || *r != self.reverse);
        if dirty {
            let q = self.search.to_lowercase(); let k = self.kind.to_lowercase();
            self.visible_indices.clear();
            self.visible_indices.extend(self.rows.iter().enumerate().filter(|(_,r)| (q.is_empty() || r.name.to_lowercase().contains(&q) || r.original.to_lowercase().contains(&q)) && (k.is_empty() || r.kind.to_lowercase().contains(&k))).map(|(i,_)| i));
            let rows = &self.rows;
            let sort = self.sort;
            let reverse = self.reverse;
            let name_keys = if sort == 0 { rows.iter().map(|r| r.name.to_lowercase()).collect::<Vec<_>>() } else { Vec::new() };
            self.visible_indices.sort_unstable_by(|&a,&b| {
                let name_order = if sort == 0 { name_keys[a].cmp(&name_keys[b]) } else { std::cmp::Ordering::Equal };
                let (a,b) = (&rows[a],&rows[b]);
                let order = match sort { 1 => a.bytes.cmp(&b.bytes), 2 => a.kind.cmp(&b.kind), 3 => a.original.cmp(&b.original), 4 => a.deleted_ticks.cmp(&b.deleted_ticks), _ => name_order }.then_with(|| a.id.cmp(&b.id));
                if reverse { order.reverse() } else { order }
            });
            self.filter_key = Some((self.search.clone(),self.kind.clone(),self.sort,self.reverse));
        }
        let visible = &self.visible_indices;
        if select_all && !ctx.wants_keyboard_input() && idle { self.selected.extend(visible.iter().map(|&i| self.rows[i].id.clone())); }

        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(format!("{}: {} · {}{}", t("Total","Всего"), self.rows.len(), crate::model::format_size(total_bytes), if unknown_sizes > 0 { "+" } else { "" })).on_hover_text(t("Sum of known item sizes; folders may have unknown sizes.", "Сумма известных размеров; размеры папок могут быть неизвестны."));
                ui.separator();
                ui.label(format!("{}: {} / {}", t("Selected","Выбрано"), self.selected.len(), self.rows.len()));
                ui.separator();
                ui.label(format!("{} {}", t("Visible","Показано"), visible.len()));
                ui.separator();
                if self.pending.is_some() { ui.label(t("Working…","Выполняется…")); }
                else { ui.label(t("Ready","Готово")); }
                if let Some(e) = &self.error { ui.colored_label(egui::Color32::LIGHT_RED, format!("{}: {}", t("Operation error","Ошибка операции"), e)); }
            });
        });

        let mut empty_refresh = false;
        egui::CentralPanel::default().show(ctx, |ui| {
            if self.settings.show_details && !self.rows.is_empty() {
                egui::SidePanel::right("details_panel").resizable(true).default_width(260.0).width_range(180.0..=400.0).show_inside(ui, |panel| {
                    panel.heading(t("Preview", "Предпросмотр"));
                    panel.separator();
                    if let Some(item) = self.selected_item.as_ref().and_then(|id| self.rows.iter().find(|r| &r.id == id)) {
                        panel.strong(item.name.as_str());
                        panel.separator();
                        panel.label(format!("{}: {}", t("Original path","Исходный путь"), item.original));
                        panel.label(format!("{}: {}", t("Deleted","Удалён"), item.deleted));
                        panel.label(format!("{}: {}", t("Type","Тип"), item.kind));
                        panel.label(format!("{}: {}", t("Size","Размер"), item.size));
                        if let Some(texture) = &self.preview_texture {
                            if self.preview_id.as_ref() == Some(&item.id) { panel.add(egui::Image::new(texture).max_size(egui::vec2(220.0,220.0))); }
                        } else { panel.small(t("Preview unavailable or loading", "Предпросмотр недоступен или загружается")); }
                    } else { panel.label(t("Select an item to see details.", "Выберите файл для просмотра сведений.")); }
                });
            }
            if visible.is_empty() {
                ui.with_layout(egui::Layout::centered_and_justified(egui::Direction::TopDown), |ui| {
                    ui.vertical_centered(|ui| {
                        if self.rows.is_empty() && self.pending.is_none() {
                            let (rect, _) = ui.allocate_exact_size(egui::vec2(112.0, 100.0), egui::Sense::hover());
                            let painter = ui.painter();
                            let center = rect.center();
                            let color = if self.settings.dark { egui::Color32::from_rgb(112, 145, 151) } else { egui::Color32::from_rgb(92, 123, 129) };
                            let bucket = egui::Rect::from_center_size(center + egui::vec2(0.0, 12.0), egui::vec2(54.0, 57.0));
                            painter.rect_filled(bucket, egui::CornerRadius::same(9), color.linear_multiply(0.18));
                            painter.rect_stroke(bucket, egui::CornerRadius::same(9), egui::Stroke::new(2.5, color), egui::StrokeKind::Inside);
                            painter.line_segment([center + egui::vec2(-34.0,-22.0), center + egui::vec2(34.0,-22.0)], egui::Stroke::new(3.0,color));
                            painter.line_segment([center + egui::vec2(-12.0,-31.0), center + egui::vec2(12.0,-31.0)], egui::Stroke::new(3.0,color));
                            for x in [-12.0,0.0,12.0] { painter.line_segment([center + egui::vec2(x,-2.0), center + egui::vec2(x,30.0)], egui::Stroke::new(2.0,color)); }
                            ui.add_space(8.0);
                        }
                        ui.heading(egui::RichText::new(if self.pending.is_some() { t("Loading…","Загрузка…") } else if self.rows.is_empty() && self.error.is_some() { t("Unable to load Recycle Bin","Не удалось загрузить корзину") } else if self.rows.is_empty() { t("Recycle Bin is empty","Корзина пуста") } else { t("No matching files","Файлы не найдены") }).size(22.0).strong());
                        ui.label(egui::RichText::new(if self.rows.is_empty() { t("Deleted files will appear here.","Удалённые файлы будут отображаться здесь.") } else { t("Try changing your search or filters.","Измените поисковый запрос или фильтры.") }).color(if self.settings.dark { egui::Color32::from_rgb(180,190,195) } else { egui::Color32::from_rgb(75,85,90) }));
                        if self.rows.is_empty() && self.pending.is_none() {
                            ui.add_space(10.0);
                            if ui.button(t("↻ Refresh","↻ Обновить")).clicked() { empty_refresh = true; }
                        }
                    });
                });
            } else {
                TableBuilder::new(ui).striped(true).resizable(true)
                    .column(Column::exact(28.0))
                    .column(Column::initial(260.0).at_least(90.0))
                    .column(Column::initial(220.0).at_least(80.0))
                    .column(Column::initial(155.0))
                    .column(Column::initial(100.0))
                    .column(Column::initial(110.0).at_least(70.0))
                    .header(36.0, |mut header| {
                        for label in ["",t("Name","Имя"),t("Original location","Исходное расположение"),t("Deleted","Удалён"),t("Type","Тип"),t("Size","Размер")] {
                            header.col(|ui| { ui.strong(label); });
                        }
                    }).body(|body| {
                        body.rows(36.0, visible.len(), |mut table_row| {
                            let row = &self.rows[visible[table_row.index()]];
                            table_row.col(|ui| {
                            let mut checked = self.selected.contains(&row.id);
                            if ui.add_enabled(idle, egui::Checkbox::without_text(&mut checked)).changed() {
                                if checked { self.selected.insert(row.id.clone()); } else { self.selected.remove(&row.id); }
                            }

                            });
                            table_row.col(|ui| {
                            let response = ui.horizontal(|ui| {
                                if self.settings.show_icons {
                                if let Some(Some(texture)) = self.icons.get(&row.id) {
                                    ui.add(egui::Image::new(texture).fit_to_exact_size(egui::vec2(22.0,22.0)));
                                } else {
                                    ui.allocate_space(egui::vec2(18.0,18.0));
                                    if idle && self.icon_rx.is_none() && !self.icons.contains_key(&row.id) {
                                        let id = row.id.clone(); let (tx, rx) = mpsc::channel(); self.icon_rx = Some(rx);
                                        let ctx = ctx.clone();
                                        std::thread::spawn(move || { let _wake = WakeOnDrop(ctx.clone()); let image = crate::preview::load(&id, false).ok(); let _ = tx.send((id,image)); ctx.request_repaint(); });
                                    }
                                }
                                }
                                ui.selectable_label(self.selected_item.as_deref() == Some(row.id.as_str()) || self.selected.contains(&row.id), &row.name).on_hover_text(&row.name)
                            }).inner;
                            if response.clicked() { self.selected_item = Some(row.id.clone()); }
                            response.context_menu(|ui| {
                                if ui.add_enabled(idle, egui::Button::new(t("Restore", "Восстановить"))).clicked() { self.selected.clear(); self.selected.insert(row.id.clone()); self.confirm = Some(Action::Restore); ui.close_menu(); }
                                if ui.add_enabled(idle, egui::Button::new(t("Delete permanently", "Удалить навсегда"))).clicked() { self.selected.clear(); self.selected.insert(row.id.clone()); self.confirm = Some(Action::Delete); ui.close_menu(); }
                            });

                            });
                            for value in [&row.original,&row.deleted,&row.kind,&row.size] {
                                table_row.col(|ui| { ui.add(egui::Label::new(value.as_str()).truncate()).on_hover_text(value.as_str()); });
                            }
                        });
                    });
            }
        });

        if empty_refresh { self.run(Action::Refresh); }
        egui::Window::new(t("Settings", "Настройки")).id(egui::Id::new("settings")).open(&mut self.settings_open).resizable(false).show(ctx, |ui| {
            ui.heading(t("Appearance","Внешний вид"));
            ui.checkbox(&mut self.settings.dark, t("Dark theme", "Тёмная тема"));
            ui.checkbox(&mut self.settings.russian, t("Russian language", "Русский язык"));
            ui.checkbox(&mut self.settings.show_icons, t("Show file icons","Показывать значки файлов"));
            ui.separator();
            ui.heading(t("Behavior","Поведение"));
            ui.checkbox(&mut self.settings.auto_refresh, t("Periodic refresh (optional)", "Периодическое обновление (необязательно)"));
            ui.add_enabled(self.settings.auto_refresh, egui::Slider::new(&mut self.settings.refresh_seconds, 5..=60).text(t("Refresh interval (seconds)", "Интервал (секунды)")));
            ui.checkbox(&mut self.settings.show_details, t("Show details panel", "Показывать панель сведений"));
            ui.separator();
            if ui.button(t("Reset settings","Сбросить настройки")).clicked() { self.settings = Settings::default(); }
        });

        if self.error.as_ref().is_some_and(|e| e.contains("0x80070050")) {
            egui::Window::new(t("Restore conflict","Конфликт восстановления")).collapsible(false).show(ctx, |ui| {
                ui.label(t("A destination exists or cannot be checked. Some items may already have been restored; refresh to verify.", "Исходный путь занят или недоступен для проверки. Некоторые файлы могли быть восстановлены; обновите список."));
                if ui.button(t("Open Windows Recycle Bin","Открыть корзину Windows")).clicked() { let _ = shell::open_system_bin(); }
                if ui.button(t("Close","Закрыть")).clicked() { self.error = None; }
            });
        }
        if let Some(action) = self.confirm {
            egui::Window::new(t("Confirm action","Подтверждение")).collapsible(false).resizable(false).show(ctx, |ui| {
                ui.label(format!("{}: {}", if matches!(action, Action::Empty) { t("All items","Все объекты") } else { t("Selected items","Выбрано объектов") }, if matches!(action, Action::Empty) { self.rows.len() } else { self.selected.len() }));
                ui.label(match action {
                    Action::Restore => t("Restore selected items?","Восстановить выбранные файлы?"),
                    Action::Delete => t("Permanently delete selected items?","Удалить выбранные файлы навсегда?"),
                    _ => t("Permanently empty the entire system bin?","Очистить всю системную корзину навсегда?"),
                });
                if matches!(action, Action::Restore) { ui.small(t("Existing destinations are not overwritten. Resolve conflicts in Windows Explorer and retry.", "Существующие файлы не перезаписываются. Разрешите конфликт в Проводнике и повторите попытку.")); }
                ui.horizontal(|ui| {
                    if ui.button(t("Cancel","Отмена")).clicked() { self.confirm = None; }
                    if ui.add_enabled(self.pending.is_none(), egui::Button::new(if matches!(action, Action::Empty) { t("Empty bin","Очистить корзину") } else { t("Continue","Продолжить") })).clicked() { self.confirm = None; self.run(action); }
                });
            });
        }
        if (self.settings.auto_refresh || self.shell_events.failed) && self.pending.is_none() && self.confirm.is_none() && !self.error.as_ref().is_some_and(|e| e.contains("0x80070050")) { ctx.request_repaint_after(Duration::from_secs(self.settings.refresh_seconds.clamp(5,60)).saturating_sub(self.last_refresh.elapsed())); }
    }
}
