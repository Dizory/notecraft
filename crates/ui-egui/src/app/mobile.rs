//! A single navigation bar and a bounded tool drawer for small viewports.
//! Commands, selection and settings stay in the same session as the desktop UI.

use super::*;

pub(super) const TARGET: f32 = 44.0;

impl NoteCraftApp {
    pub(super) fn mobile_band(&mut self, ui: &mut Ui, with_tabs: bool) {
        let t = self.tokens;
        let on = t.on_band();
        let mut acts = Vec::new();
        let band = egui::Panel::top("phone-band").frame(egui::Frame::new().fill(t.band)).show_separator_line(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
            // Frameless desktop windows still need their system controls and drag surface.
            if self.frameless {
                ui.horizontal(|ui| {
                    let width = (ui.available_width() - 150.0).max(0.0);
                    let (_, handle) = ui.allocate_exact_size(vec2(width, 30.0), Sense::drag());
                    if handle.drag_started() {
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }
                    if !self.integrated_title_bar() {
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| self.window_buttons(ui, &on));
                    }
                });
            }
            ui.horizontal(|ui| {
                ui.spacing_mut().interact_size = vec2(TARGET, TARGET);
                if with_tabs {
                    if self.editor.is_some() {
                        let (icon, label) = if self.full_page {
                            (Icon::Notebook, crate::tl_id!("ui.show_the_notebooks_again"))
                        } else {
                            (Icon::Page, crate::tl_id!("ui.full_page"))
                        };
                        if icon_toggle(ui, icon, false, &on, label, label).clicked() {
                            self.full_page = !self.full_page;
                            self.compact_full_page = self.full_page;
                            self.mobile_tools = false;
                            self.ribbon_peek = false;
                        }
                    }
                    let file = crate::tl_id!("ui.file");
                    if icon_toggle(ui, Icon::Folder, false, &on, file, file).clicked() {
                        self.mobile_tools = false;
                        self.ribbon_peek = false;
                        acts.push(ribbon::Act::File);
                    }
                }
                let reserved = if with_tabs { 2.0 * TARGET } else { 0.0 };
                ui.scope(|ui| {
                    ui.spacing_mut().interact_size.y = 36.0;
                    self.search_field(ui, (ui.available_width() - reserved - 12.0).max(36.0));
                });
                if with_tabs {
                    let more = crate::tl_id!("ui.more_tabs");
                    if icon_toggle(ui, Icon::Bars, self.mobile_tools, &on, more, more).clicked() {
                        self.mobile_tools = !self.mobile_tools;
                        self.ribbon_peek = false;
                        self.dismiss_search();
                    }
                    let (_, at) = ui.allocate_space(vec2(TARGET, TARGET));
                    ribbon::display_options(ui, at, self.ribbon_display(true), &on, &mut acts);
                }
            });
        });
        self.band_bottom = band.response.rect.bottom();
        if self.mobile_tools && with_tabs {
            self.mobile_drawer(ui, &mut acts);
        } else if self.theme_window {
            let follow = self.mode_pref == ModePref::System;
            self.theme_choice(ui, self.theme(), None, follow, follow);
        }
        for act in acts {
            self.ribbon_act(act);
        }
    }

    fn mobile_drawer(&mut self, ui: &mut Ui, acts: &mut Vec<ribbon::Act>) {
        let t = self.tokens;
        let tabs = ribbon::tabs(self.show_source, self.caret_in_table());
        let columns = if ui.available_width() < 460.0 { 2 } else { 3 };
        let rows = tabs.len().div_ceil(columns) + 2 + if cfg!(feature = "voice") { 2 } else { 0 };
        let height = (ui.available_height() - 166.0).clamp(TARGET, rows as f32 * (TARGET + 5.0) + 18.0);
        egui::Panel::top("phone-tools").exact_size(height + 12.0).resizable(false).frame(egui::Frame::new().fill(t.panel).inner_margin(6)).show(
            ui,
            |ui| {
                egui::ScrollArea::vertical().max_height(height).auto_shrink([false, true]).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 5.0);
                    ui.spacing_mut().interact_size.y = TARGET;
                    for row in tabs.chunks(columns) {
                        ui.columns(columns, |cells| {
                            for (cell, name) in cells.iter_mut().zip(row.iter().copied()) {
                                let button = egui::Button::new(crate::tl!(name)).selected(self.ribbon_tab == name).wrap();
                                if cell.add_sized([cell.available_width(), TARGET], button).clicked() {
                                    acts.push(ribbon::Act::Tab(name.to_owned()));
                                    self.mobile_tools = false;
                                }
                            }
                        });
                    }
                    ui.separator();
                    egui::ScrollArea::horizontal().id_salt("phone-quick-access").show(ui, |ui| {
                        ui.horizontal(|ui| self.quick_access(ui, t));
                    });
                    ui.horizontal(|ui| {
                        self.theme_menu(ui, t);
                        self.language_menu(ui, Tokens { band_text: t.text, ..t });
                    });
                    #[cfg(feature = "voice")]
                    {
                        let mic = self.dictation_mic();
                        let name = if mic == ribbon::Mic::Live {
                            crate::tl_id!("voice.finish_dictating_0f7d9f4b")
                        } else {
                            crate::tl_id!("voice.dictate_3eaff69c")
                        };
                        if ui.add_enabled(mic != ribbon::Mic::Busy, egui::Button::new(name)).clicked() {
                            acts.push(ribbon::Act::Dictate);
                            self.mobile_tools = false;
                        }
                        if ui.button(crate::tl_id!("voice.dictation_setup_b70a0aa8")).clicked() {
                            acts.push(ribbon::Act::DictationSettings);
                            self.mobile_tools = false;
                        }
                    }
                });
            },
        );
    }

    pub(super) fn mobile_footer(&mut self, ui: &mut Ui) {
        let t = self.tokens;
        let editing = !self.compact_list_fills();
        let shortcuts = editing && !self.mobile_tools && ui.available_height() >= 410.0;
        egui::Panel::bottom("phone-footer").frame(egui::Frame::new().fill(t.panel).inner_margin(egui::Margin::symmetric(4, 0))).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(2.0, 0.0);
            ui.spacing_mut().interact_size.y = TARGET;
            if shortcuts {
                ui.horizontal(|ui| {
                    for (icon, name, enabled) in
                        [(Icon::Undo, crate::tl_id!("ui.undo"), self.can_undo()), (Icon::Redo, crate::tl_id!("ui.redo"), self.can_redo())]
                    {
                        if ui.add_enabled_ui(enabled, |ui| icon_toggle(ui, icon, false, &t, name, name)).inner.clicked() {
                            if icon == Icon::Undo {
                                self.undo();
                            } else {
                                self.redo();
                            }
                        }
                    }
                    let width = ((ui.available_width() - 4.0) / 3.0).max(0.0);
                    for name in ["Home", "Insert", "Draw"] {
                        let selected = self.ribbon_peek && self.ribbon_tab == name;
                        if ui.add_sized([width, TARGET], egui::Button::new(crate::tl!(name)).truncate().selected(selected)).clicked() {
                            self.ribbon_act(ribbon::Act::Tab(name.to_string()));
                        }
                    }
                });
            }
            ui.horizontal(|ui| {
                if editing {
                    self.page_status_tools(ui);
                }
                let saved = self.editor.as_ref().map(|ed| format!("{} - {}", ed.format.label(), self.page_save_state(ed))).unwrap_or_default();
                let text = if self.status.is_empty() { &saved } else { &self.status };
                let color = if self.status_is_error { t.warn } else { t.muted };
                let width = (ui.available_width() - 96.0).max(24.0);
                let label = egui::RichText::new(text).size(12.0).color(color);
                let status = ui.add_sized([width, TARGET], egui::Button::new(label).frame(false).truncate());
                if status.on_hover_text(crate::tl_id!("ui.show_the_whole_message")).clicked() {
                    self.dialog = Some(Dialog::Message { title: "NoteCraft".into(), message: format!("{}\n{saved}", self.status) });
                }
                let (current, _) = self.session.settings.global_format();
                self.default_format_picker(ui, current);
            });
        });
    }
}

/// A thumb-sized first row for the most common actions. The complete ribbon,
/// including user-defined groups, is still available immediately below it.
pub(super) fn command_row(ui: &mut Ui, tab: &str, view: &ribbon::View<'_>, t: &Tokens, acts: &mut Vec<ribbon::Act>) {
    use crate::floating::Glyph::{Icon as Symbol, Mark as Format};
    use crate::ribbon::{Act as Command, Pointer};
    use crate::ribbon_icons::Mark;
    let items = match tab {
        "Home" => [
            (Format(Mark::Bold), crate::tl_id!("ui.bold"), view.marks.bold, Command::Mark("bold")),
            (Format(Mark::Italic), crate::tl_id!("ui.italic"), view.marks.italic, Command::Mark("italic")),
            (Format(Mark::Underline), crate::tl_id!("ui.underline"), view.marks.underline, Command::Mark("underline")),
            (Format(Mark::Strike), crate::tl_id!("ui.strikethrough"), view.marks.strike, Command::Mark("strike")),
            (Symbol(Icon::ClearFormat), crate::tl_id!("ui.clear_formatting_2"), false, Command::ClearFormatting),
        ],
        "Insert" => [
            (Symbol(Icon::Picture), crate::tl_id!("ui.pictures"), false, Command::AddPicture),
            (Symbol(Icon::Attach), crate::tl_id!("ui.file_attachment_2"), false, Command::AddFile),
            (Symbol(Icon::Table), crate::tl_id!("ui.insert_table"), false, Command::InsertTableDialog),
            (Symbol(Icon::Link), crate::tl_id!("ui.link"), false, Command::Insert("link")),
            (Symbol(Icon::Calendar), crate::tl_id!("ui.date"), false, Command::Insert("date")),
        ],
        "Draw" => [
            (Symbol(Icon::DirLtr), crate::tl_id!("ui.type"), view.pointer == Pointer::Write, Command::InkPointer(Pointer::Write)),
            (Symbol(Icon::Pen), crate::tl_id!("ui.pen"), view.pointer == Pointer::Draw, Command::InkPen(view.nib)),
            (Symbol(Icon::Eraser), crate::tl_id!("ui.eraser"), view.pointer == Pointer::Erase, Command::InkPointer(Pointer::Erase)),
            (Symbol(Icon::Pointer), crate::tl_id!("ui.select"), view.pointer == Pointer::Pick, Command::InkPointer(Pointer::Pick)),
            (Symbol(Icon::Hand), crate::tl_id!("ui.panning_hand_2"), view.pointer == Pointer::Pan, Command::InkPointer(Pointer::Pan)),
        ],
        _ => return,
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        let width = ((ui.available_width() - 8.0) / 5.0).clamp(0.0, 76.0);
        for (glyph, name, on, command) in items {
            let enabled = match command {
                Command::InsertTableDialog => view.table_insertion_available,
                Command::InkPointer(_) => true,
                Command::InkPen(index) => index < view.rack.len() && view.text_editable,
                _ => view.text_editable,
            };
            let button = egui::Button::new("").min_size(vec2(width, TARGET)).selected(on);
            let resp = ui.add_enabled(enabled, button);
            let rect = egui::Rect::from_center_size(resp.rect.center(), vec2(20.0, 20.0));
            glyph.paint(&ui.painter_at(resp.rect), rect, t);
            resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, enabled, on, name));
            if resp.on_hover_text(name).clicked() {
                acts.push(command);
            }
        }
    });
}
