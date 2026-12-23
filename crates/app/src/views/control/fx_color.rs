//! Settings of a COLOR FX in the “Effects” sidebar: template, preview of the
//! beams, color palette (with saved palettes), gray levels, transform and
//! the sliders of the respective template.

use crate::i18n::t;
use dmxcraft_core::fx::{ColorFx, ColorPreset, Transform};
use eframe::egui::{self, pos2, Color32, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::palettes::{self, NamedPalette};
use crate::ui::theme;
use crate::ui::widgets::dialog::text_field;
use crate::ui::widgets::{Dialog, Toggle};

/// Width of the label column.
pub(super) const LABEL_W: f32 = 112.0;
/// Width of the value display before a slider.
const VALUE_W: f32 = 38.0;
pub(super) const ROW_H: f32 = 24.0;

/// Custom palettes and their windows.
#[derive(Default)]
pub struct PaletteStore {
    user: Option<Vec<NamedPalette>>,
    /// “Save…” open: name and colors to save.
    save: Option<(String, Vec<[u8; 3]>)>,
    /// “Manage…” open.
    manage: bool,
    /// Rename in “Manage…”: index and new name.
    rename: Option<(usize, String)>,
    pub error: Option<String>,
}

impl PaletteStore {
    fn user(&mut self) -> &mut Vec<NamedPalette> {
        self.user.get_or_insert_with(palettes::load_user)
    }

    fn persist(&mut self) {
        if let Err(e) = palettes::save_user(self.user()) {
            self.error = Some(e);
        }
    }

    /// “Save palette” and “Manage palettes” windows.
    pub fn windows(&mut self, ctx: &egui::Context) {
        if let Some((name, colors)) = self.save.as_mut() {
            let mut open = true;
            let mut name_now = name.clone();
            let res = Dialog::new(t("Save palette"))
                .id("palette_save")
                .cancel(t("Cancel"))
                .primary(t("Save"))
                .show(ctx, &mut open, |ui, first| {
                    ui.horizontal(|ui| {
                        ui.add_sized(
                            [crate::ui::widgets::dialog::LABEL_W, 28.0],
                            egui::Label::new(t("Name")),
                        );
                        let r = ui.add(text_field(&mut name_now).desired_width(220.0));
                        if first {
                            r.request_focus();
                        }
                    });
                });
            *name = name_now;
            let colors = colors.clone();
            if res.clicked(1) && !name.trim().is_empty() {
                let name = name.trim().to_string();
                let list = self.user();
                match list.iter_mut().find(|p| p.name == name) {
                    Some(p) => p.colors = colors,
                    None => list.push(NamedPalette { name, colors }),
                }
                self.persist();
                self.save = None;
            } else if !open || res.clicked(0) {
                self.save = None;
            }
        }
        if self.manage {
            let mut open = true;
            let mut list = self.user().clone();
            let before = list.clone();
            let mut delete = None;
            let mut rename = self.rename.clone();
            let mut start_rename = None;
            let mut commit_rename = false;
            let res = Dialog::new(t("Manage palettes"))
                .id("palette_manage")
                .resizable([520.0, 460.0])
                .secondary(t("Restore default palettes"))
                .cancel(t("Close"))
                .show(ctx, &mut open, |ui, _| {
                    ui.label(
                        egui::RichText::new(t(
                            "Double-click a name to rename it. Click a swatch to change its color, right-click to remove it.",
                        ))
                        .color(theme::text_dim()),
                    );
                    ui.add_space(theme::SP_S);
                    egui::ScrollArea::vertical()
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            for (i, p) in list.iter_mut().enumerate() {
                                ui.horizontal(|ui| {
                                    ui.set_min_height(30.0);
                                    let (nr, _) = ui.allocate_exact_size(
                                        Vec2::new(150.0, 26.0),
                                        Sense::hover(),
                                    );
                                    let mut child = ui.new_child(
                                        egui::UiBuilder::new()
                                            .max_rect(nr)
                                            .layout(egui::Layout::left_to_right(egui::Align::Center)),
                                    );
                                    match rename.as_mut().filter(|(r, _)| *r == i) {
                                        Some((_, name)) => {
                                            let r = child.add(text_field(name).desired_width(140.0));
                                            r.request_focus();
                                            if r.lost_focus() {
                                                commit_rename = true;
                                            }
                                        }
                                        None => {
                                            if child
                                                .add(
                                                    egui::Label::new(&p.name)
                                                        .truncate()
                                                        .sense(Sense::click()),
                                                )
                                                .double_clicked()
                                            {
                                                start_rename = Some(i);
                                            }
                                        }
                                    }
                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            if ui
                                                .add(
                                                    crate::ui::widgets::IconButton::new(
                                                        crate::ui::widgets::Icon::Trash,
                                                    )
                                                    .flat(),
                                                )
                                                .on_hover_text(t("Delete palette"))
                                                .clicked()
                                            {
                                                delete = Some(i);
                                            }
                                            ui.with_layout(
                                                egui::Layout::left_to_right(egui::Align::Center),
                                                |ui| {
                                                    edit_colors(
                                                        ui,
                                                        ("manage", i),
                                                        &mut p.colors,
                                                        true,
                                                        18.0,
                                                    );
                                                },
                                            );
                                        },
                                    );
                                });
                            }
                        });
                });
            if let Some(i) = start_rename {
                rename = Some((i, list[i].name.clone()));
            }
            if commit_rename {
                if let Some((i, name)) = rename.take() {
                    if let Some(p) = list.get_mut(i).filter(|_| !name.trim().is_empty()) {
                        p.name = name.trim().to_string();
                    }
                }
            }
            if let Some(i) = delete {
                list.remove(i);
                rename = None;
            }
            if res.clicked(0) {
                // append missing bundled palettes again
                for b in palettes::builtin() {
                    if !list.iter().any(|p| p.name == b.name) {
                        list.push(b);
                    }
                }
            }
            self.rename = rename;
            if list != before {
                *self.user() = list;
                self.persist();
            }
            if !open || res.clicked(1) {
                self.manage = false;
                self.rename = None;
            }
        }
    }
}

/// Edit color swatches: click = color picker, right-click = remove,
/// “+” = add. `true` if something changed.
pub(super) fn edit_colors(
    ui: &mut egui::Ui,
    salt: impl std::hash::Hash + Copy + std::fmt::Debug,
    colors: &mut Vec<[u8; 3]>,
    enabled: bool,
    size: f32,
) -> bool {
    let before = colors.clone();
    ui.spacing_mut().item_spacing.x = 3.0;
    let n = colors.len();
    let mut remove = None;
    for (i, c) in colors.iter_mut().enumerate() {
        let (r, resp) = ui.allocate_exact_size(
            Vec2::splat(size),
            if enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let p = ui.painter();
        p.rect_filled(r, 2.0, theme::rgb(*c));
        p.rect_stroke(
            r,
            2.0,
            Stroke::new(
                1.0,
                if resp.hovered() && enabled {
                    Color32::WHITE
                } else {
                    theme::border()
                },
            ),
            StrokeKind::Inside,
        );
        let resp = resp.on_hover_text(format!(
            "#{:02X}{:02X}{:02X} · {}",
            c[0],
            c[1],
            c[2],
            t("Right-click: remove")
        ));
        crate::ui::widgets::menu::dropdown(&resp, |ui| {
            ui.set_min_width(212.0);
            crate::ui::widgets::color_picker::color_picker(
                ui,
                ui.make_persistent_id(("palette_color", salt, i)),
                c,
            );
        });
        if resp.secondary_clicked() && n > 1 {
            remove = Some(i);
        }
    }
    if let Some(i) = remove {
        colors.remove(i);
    }
    if ui
        .add_enabled(
            enabled && colors.len() < 16,
            egui::Button::new(egui::RichText::new("+").color(theme::text_dim()))
                .frame(false)
                .min_size(Vec2::splat(size)),
        )
        .on_hover_text(t("Add color"))
        .clicked()
    {
        let last = colors.last().copied().unwrap_or([255, 255, 255]);
        colors.push(last);
    }
    *colors != before
}

/// Shows the settings; `true` if something changed.
#[allow(clippy::too_many_arguments)]
pub fn color_fx_ui(
    ui: &mut egui::Ui,
    salt: u32,
    fx: &mut ColorFx,
    preview: &[[u8; 3]],
    accent: Color32,
    enabled: bool,
    store: &mut PaletteStore,
    values: bool,
) -> bool {
    let before = fx.clone();
    let id = |s: &str| egui::Id::unique(("color_fx", salt, s.to_owned()));
    ui.spacing_mut().item_spacing.y = 2.0;

    // Template
    ui.add_enabled_ui(enabled, |ui| {
        egui::ComboBox::from_id_salt(id("preset"))
            .selected_text(fx.preset.label())
            .width(ui.available_width() - 4.0)
            .show_ui(ui, |ui| {
                for p in ColorPreset::ALL {
                    if ui.selectable_label(fx.preset == p, p.label()).clicked() && fx.preset != p {
                        let keep = fx.palette.clone();
                        fx.set_preset(p);
                        if values {
                            // VALUE FX keeps its gray values
                            fx.palette = keep;
                        }
                    }
                }
            });
    });
    ui.add_space(theme::SP_XS);
    // Preview: current color of every beam
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::hover());
    paint_strip(ui.painter(), r, preview);
    ui.add_space(theme::SP_XS);

    // Color palette
    // Row with the palette menu, below it the color swatches across the full
    // width
    label_row(ui, if values { t("Values") } else { t("Palette") }, |ui| {
        palette_editor(ui, &mut fx.palette, enabled, store);
    });
    ui.horizontal_wrapped(|ui| {
        edit_colors(ui, ("fx", salt), &mut fx.palette, enabled, 18.0);
    });
    ui.add_space(theme::SP_XS);
    if !values {
        toggle_row(ui, t("Grayscale"), &mut fx.grayscale, enabled);
    }
    label_row(ui, t("Transform"), |ui| {
        ui.add_enabled_ui(enabled, |ui| {
            egui::ComboBox::from_id_salt(id("transform"))
                .selected_text(t(fx.transform.label()))
                .width(ui.available_width() - 4.0)
                .show_ui(ui, |ui| {
                    for tr in Transform::ALL {
                        ui.selectable_value(&mut fx.transform, tr, t(tr.label()));
                    }
                });
        });
    });

    // Sliders of the template
    let s =
        |ui: &mut egui::Ui, key: &str, label: &str, v: &mut f32, min: f32, max: f32, dec: usize| {
            slider_row(ui, id(key), label, v, (min, max), dec, enabled, accent);
        };
    match fx.preset {
        ColorPreset::Rainbow => {
            s(ui, "width", t("Color width"), &mut fx.width, 0.0, 100.0, 1);
            s(ui, "angle", t("Angle"), &mut fx.angle, 0.0, 360.0, 0);
            s(ui, "blend", t("Blend"), &mut fx.blend, 0.0, 100.0, 1);
        }
        ColorPreset::Burst => {
            s(ui, "width", t("Color width"), &mut fx.width, 0.0, 500.0, 0);
            s(ui, "blend", t("Blend"), &mut fx.blend, 0.0, 100.0, 1);
        }
        ColorPreset::Plasma => {
            s(
                ui,
                "sx",
                t("Size X axis"),
                &mut fx.plasma_size[0],
                0.0,
                10.0,
                0,
            );
            s(
                ui,
                "px",
                t("Parameter"),
                &mut fx.plasma_param[0],
                0.0,
                10.0,
                0,
            );
            s(
                ui,
                "sy",
                t("Size Y axis"),
                &mut fx.plasma_size[1],
                0.0,
                10.0,
                0,
            );
            s(
                ui,
                "py",
                t("Parameter"),
                &mut fx.plasma_param[1],
                0.0,
                10.0,
                0,
            );
            s(
                ui,
                "vx",
                t("Speed X axis"),
                &mut fx.plasma_speed[0],
                -5.0,
                5.0,
                0,
            );
            s(
                ui,
                "vpx",
                t("Parameter"),
                &mut fx.plasma_speed_param[0],
                -5.0,
                5.0,
                0,
            );
            s(
                ui,
                "vy",
                t("Speed Y axis"),
                &mut fx.plasma_speed[1],
                -5.0,
                5.0,
                0,
            );
            s(
                ui,
                "vpy",
                t("Parameter"),
                &mut fx.plasma_speed_param[1],
                -5.0,
                5.0,
                0,
            );
        }
        ColorPreset::KnightRider => {
            s(ui, "size", t("Size"), &mut fx.size, 1.0, 32.0, 0);
            toggle_row(ui, t("One direction only"), &mut fx.one_direction, enabled);
            toggle_row(ui, t("Crossfade"), &mut fx.crossfade, enabled);
            toggle_row(ui, t("Fade outward"), &mut fx.fade_outward, enabled);
            slider_row(
                ui,
                id("trail"),
                t("Trail"),
                &mut fx.trail,
                (0.0, 100.0),
                0,
                enabled,
                accent,
            );
        }
        ColorPreset::Sweep => {
            toggle_row(ui, t("Alternate direction"), &mut fx.alternate, enabled);
        }
        ColorPreset::Sparkle => {
            s(
                ui,
                "count",
                t("Sparkle count"),
                &mut fx.sparkle_count,
                1.0,
                50.0,
                0,
            );
            s(
                ui,
                "life",
                t("Sparkle lifetime"),
                &mut fx.sparkle_life,
                0.0,
                1.0,
                1,
            );
            s(
                ui,
                "sw",
                t("Sparkle width"),
                &mut fx.sparkle_width,
                1.0,
                16.0,
                0,
            );
        }
        ColorPreset::RandomFill => {
            s(ui, "dot", t("Dot width"), &mut fx.dot_width, 1.0, 16.0, 0);
        }
        ColorPreset::Perlin => {
            s(ui, "oct", t("Octaves"), &mut fx.octaves, 1.0, 8.0, 0);
            s(ui, "zoom", t("Zoom"), &mut fx.zoom, 0.0, 100.0, 0);
            s(ui, "dir", t("Direction"), &mut fx.direction, 0.0, 7.0, 0);
            s(ui, "tempo", t("Tempo"), &mut fx.tempo, 0.0, 10.0, 0);
            s(ui, "amp", t("Amplitude"), &mut fx.amplitude, 0.0, 100.0, 0);
        }
    }
    *fx != before
}

/// Row: label on the left, content to the right of it.
pub(super) fn label_row(ui: &mut egui::Ui, label: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(ROW_H);
        let (r, _) = ui.allocate_exact_size(Vec2::new(LABEL_W, ROW_H), Sense::hover());
        ui.painter().text(
            pos2(r.left(), r.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            theme::body(),
            theme::text_dim(),
        );
        add(ui);
    });
}

pub(super) fn toggle_row(ui: &mut egui::Ui, label: &str, v: &mut bool, enabled: bool) {
    ui.horizontal(|ui| {
        ui.set_min_height(ROW_H);
        ui.label(egui::RichText::new(label).color(theme::text_dim()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.add(Toggle::new(v, "").enabled(enabled));
        });
    });
}

/// Dragging a value: change per step and mouse travel per step in points.
/// Whole numbers, tenths only where the range is small.
fn drag_step(min: f32, max: f32, dec: usize) -> (f32, f32) {
    let step = if max - min >= 50.0 {
        1.0
    } else {
        10f32.powi(-(dec as i32))
    };
    (step, (300.0 * step / (max - min)).clamp(3.0, 8.0))
}

/// Value of a slider, like on the fader: dragging up/down changes it, a click
/// types it in (Enter applies, Esc cancels).
fn typed_value(
    ui: &mut egui::Ui,
    id: egui::Id,
    v: &mut f32,
    (min, max): (f32, f32),
    dec: usize,
    enabled: bool,
    accent: Color32,
) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(VALUE_W, ROW_H), Sense::hover());
    let cell = Rect::from_center_size(rect.center(), Vec2::new(VALUE_W, 20.0));
    let edit = id.with("typed");
    let typing: Option<String> = ui.data(|d| d.get_temp(edit));
    if let Some(mut text) = typing.filter(|_| enabled) {
        let r = crate::ui::widgets::dialog::value_input(ui, cell, &mut text, accent);
        if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            ui.data_mut(|d| d.remove::<String>(edit));
        } else if r.lost_focus() {
            ui.data_mut(|d| d.remove::<String>(edit));
            if let Some(n) = parse_value(&text, min, max, dec) {
                *v = n;
            }
        } else {
            ui.data_mut(|d| d.insert_temp(edit, text));
        }
        return;
    }
    let sense = if enabled {
        Sense::click_and_drag()
    } else {
        Sense::hover()
    };
    let r = ui.interact(rect, id.with("value"), sense);
    if enabled && (r.hovered() || r.dragged()) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        ui.painter()
            .rect_filled(cell, theme::R_S, theme::raised_hover());
    }
    let acc_id = id.with("value_drag");
    if r.drag_started() {
        ui.data_mut(|d| d.insert_temp(acc_id, 0.0f32));
    }
    let delta = crate::ui::widgets::drag::endless_delta(ui, &r);
    if r.dragged() {
        let (step, travel) = drag_step(min, max, dec);
        let mut acc: f32 = ui.data(|d| d.get_temp(acc_id)).unwrap_or(0.0);
        acc -= delta.y / travel;
        let steps = acc.trunc();
        if steps != 0.0 {
            acc -= steps;
            let k = 10f32.powi(dec as i32);
            *v = (((*v + steps * step) * k).round() / k).clamp(min, max);
        }
        ui.data_mut(|d| d.insert_temp(acc_id, acc));
    }
    let text = format!("{:.*}", dec, *v);
    ui.painter().text(
        cell.center(),
        egui::Align2::CENTER_CENTER,
        &text,
        theme::caption(),
        if enabled {
            theme::text()
        } else {
            theme::text_faint()
        },
    );
    if r.clicked() {
        ui.data_mut(|d| d.insert_temp(edit, text));
    }
}

/// Typed number within the range of the slider; a comma works too.
fn parse_value(text: &str, min: f32, max: f32, dec: usize) -> Option<f32> {
    let text = text.trim().trim_end_matches(['°', '%']).replace(',', ".");
    let n: f32 = text.trim().parse().ok()?;
    let k = 10f32.powi(dec as i32);
    n.is_finite().then(|| ((n * k).round() / k).clamp(min, max))
}

/// Slider with value display; integer when `dec == 0`.
#[allow(clippy::too_many_arguments)]
pub(super) fn slider_row(
    ui: &mut egui::Ui,
    id: egui::Id,
    label: &str,
    v: &mut f32,
    (min, max): (f32, f32),
    dec: usize,
    enabled: bool,
    accent: Color32,
) {
    label_row(ui, label, |ui| {
        typed_value(ui, id, v, (min, max), dec, enabled, accent);
        let w = (ui.available_width() - 6.0).max(40.0);
        let (rect, _) = ui.allocate_exact_size(Vec2::new(w, ROW_H), Sense::hover());
        let sense = if enabled {
            Sense::click_and_drag()
        } else {
            Sense::hover()
        };
        let resp = ui.interact(rect, id, sense);
        let track = Rect::from_center_size(rect.center(), Vec2::new(rect.width() - 10.0, 3.0));
        if resp.dragged() || resp.clicked() {
            if let Some(p) = resp.interact_pointer_pos() {
                let f = ((p.x - track.left()) / track.width()).clamp(0.0, 1.0);
                let mut nv = min + f * (max - min);
                let k = 10f32.powi(dec as i32);
                nv = (nv * k).round() / k;
                *v = nv;
            }
        }
        if resp.double_clicked() {
            // Double-click: center or minimum
            *v = if min < 0.0 { 0.0 } else { min };
        }
        let f = ((*v - min) / (max - min)).clamp(0.0, 1.0);
        let p = ui.painter();
        p.rect_filled(track, 1.5, theme::bg());
        let filled = Rect::from_min_max(
            track.min,
            pos2(track.left() + track.width() * f, track.bottom()),
        );
        p.rect_filled(
            filled,
            1.5,
            if enabled {
                accent.gamma_multiply(0.7)
            } else {
                theme::border()
            },
        );
        let hx = track.left() + track.width() * f;
        let handle = Rect::from_center_size(pos2(hx, rect.center().y), Vec2::new(8.0, 15.0));
        let hot = resp.hovered() || resp.dragged();
        p.rect_filled(handle, 2.0, theme::raised_hover());
        p.rect_stroke(
            handle,
            2.0,
            Stroke::new(
                1.0,
                if hot && enabled {
                    theme::text()
                } else {
                    theme::text_dim()
                },
            ),
            StrokeKind::Inside,
        );
    });
}

/// Color swatches of the palette: click = choose color, right-click =
/// remove, “+” = add color, “…” = saved palettes.
pub(super) fn palette_editor(
    ui: &mut egui::Ui,
    palette: &mut Vec<[u8; 3]>,
    enabled: bool,
    store: &mut PaletteStore,
) {
    let small = |ui: &mut egui::Ui, text: &str, tip: &str| {
        ui.add_enabled(
            enabled,
            egui::Button::new(egui::RichText::new(text).color(theme::text_dim()))
                .frame(false)
                .min_size(Vec2::new(18.0, 18.0)),
        )
        .on_hover_text(tip)
    };
    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
        let more = small(ui, "•••", t("Palettes"));
        crate::ui::widgets::menu::dropdown(&more, |ui| {
            use crate::ui::widgets::menu::{self, MenuItem};
            menu::begin(ui);
            ui.set_max_width(220.0);
            let mut pick = None;
            let user = store.user().clone();
            for p in user.iter() {
                let (rect, resp) = ui.allocate_exact_size(Vec2::new(220.0, 34.0), Sense::click());
                let resp = resp.on_hover_cursor(egui::CursorIcon::PointingHand);
                let r = rect.shrink2(Vec2::new(8.0, 3.0));
                let painter = ui.painter();
                if resp.hovered() {
                    painter.rect_filled(rect, 2.0, theme::raised_hover());
                }
                painter.text(
                    r.left_top(),
                    egui::Align2::LEFT_TOP,
                    &p.name,
                    theme::caption(),
                    theme::text(),
                );
                let sr = Rect::from_min_max(pos2(r.left(), r.bottom() - 10.0), r.max);
                paint_strip(painter, sr, &p.colors);
                if resp.clicked() {
                    pick = Some(p.colors.clone());
                    ui.close();
                }
            }
            menu::separator(ui);
            if menu::item(ui, MenuItem::new(t("New"))) {
                pick = Some(vec![[0, 0, 0], [255, 255, 255]]);
            }
            if menu::item(ui, MenuItem::new(t("Save…"))) {
                store.save = Some((String::new(), palette.clone()));
            }
            if menu::item(ui, MenuItem::new(t("Manage…"))) {
                store.manage = true;
            }
            if let Some(colors) = pick {
                *palette = colors;
            }
        });
    });
}

/// Color strip with equally wide fields.
pub(super) fn paint_strip(p: &egui::Painter, r: Rect, colors: &[[u8; 3]]) {
    p.rect_filled(r, 2.0, theme::bg());
    if colors.is_empty() {
        return;
    }
    let w = r.width() / colors.len() as f32;
    for (i, c) in colors.iter().enumerate() {
        let cell = Rect::from_min_size(
            pos2(r.left() + i as f32 * w, r.top()),
            Vec2::new(w + 0.5, r.height()),
        );
        p.rect_filled(cell, 0.0, theme::rgb(*c));
    }
    p.rect_stroke(
        r,
        2.0,
        Stroke::new(1.0, theme::border()),
        StrokeKind::Inside,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput};

    #[test]
    fn typed_numbers_stay_in_the_range() {
        let p = |text| parse_value(text, 0.0, 360.0, 0);
        assert_eq!(p("45"), Some(45.0));
        assert_eq!(p(" 90° "), Some(90.0));
        assert_eq!(p("400"), Some(360.0));
        assert_eq!(p("-5"), Some(0.0));
        for wrong in ["", "abc", "NaN", "inf"] {
            assert_eq!(p(wrong), None, "{wrong}");
        }
        assert_eq!(parse_value("1,25", -4.0, 4.0, 1), Some(1.3));
    }

    /// Shows the row and feeds it one list of events per frame.
    fn row_after(frames: Vec<Vec<Event>>) -> f32 {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut v = 10.0f32;
        let mut time = 0.0;
        let mut frame = |events: Vec<Event>| {
            time += 0.1;
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(400.0, 60.0))),
                time: Some(time),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let id = egui::Id::unique("test_row");
                let accent = theme::accent();
                slider_row(ui, id, "Angle", &mut v, (0.0, 360.0), 0, true, accent);
            });
            out.textures_delta.clear();
        };
        for events in frames {
            frame(events);
        }
        v
    }

    /// Middle of the value.
    fn value_pos() -> Pos2 {
        pos2(LABEL_W + 20.0, ROW_H * 0.5)
    }

    fn button(pos: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    /// Click the value, type `text`, press `key`.
    fn type_value(text: &str, key: Key) -> f32 {
        let pos = value_pos();
        row_after(vec![
            vec![Event::PointerMoved(pos)],
            vec![button(pos, true)],
            vec![button(pos, false)],
            vec![],
            vec![],
            vec![Event::Text(text.into())],
            vec![Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            vec![],
        ])
    }

    /// Drag the value by `dy` points, then type a number without clicking.
    fn drag_value(dy: f32) -> f32 {
        let pos = value_pos();
        let to = pos + Vec2::new(0.0, dy);
        row_after(vec![
            vec![Event::PointerMoved(pos)],
            vec![button(pos, true)],
            vec![Event::PointerMoved(pos + Vec2::new(0.0, dy * 0.5))],
            vec![Event::PointerMoved(to)],
            vec![button(to, false)],
            vec![],
            vec![Event::Text("222".into())],
            vec![],
        ])
    }

    #[test]
    fn dragging_the_value_changes_it() {
        // up = more, 3 points per degree; it does not open the input
        assert_eq!(drag_value(-60.0), 30.0);
        assert_eq!(drag_value(15.0), 5.0);
        assert_eq!(drag_value(300.0), 0.0);
        // tenths only in small ranges, few steps are further apart
        assert_eq!(drag_step(0.0, 100.0, 1), (1.0, 3.0));
        assert_eq!(drag_step(-4.0, 4.0, 1), (0.1, 3.75));
        assert_eq!(drag_step(1.0, 8.0, 0), (1.0, 8.0));
    }

    #[test]
    fn a_click_on_the_value_types_it_in() {
        // the old value is selected: typing replaces it
        assert_eq!(type_value("135", Key::Enter), 135.0);
        assert_eq!(type_value("135", Key::Escape), 10.0);
    }
}
