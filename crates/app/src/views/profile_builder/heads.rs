//! Profile Builder, tab “Heads”: fixtures with several heads or segments
//! that can be controlled one by one (multi-head bars, pixel bars). Per
//! mode: a grid (columns × rows), the heads placed in its cells by
//! dragging, and which channels belong to the selected head. Without own
//! settings the heads are recognized from the channel names (“Pan 1”,
//! “Red 1” …).

use dmxcraft_core::heads::distribute_blocks;
use dmxcraft_ofl::profile::{ModeHeads, ProfileHead};
use dmxcraft_ofl::{Profile, ProfileMode};
use eframe::egui::{self, pos2, vec2, Align, Align2, Layout, Rect, Sense, Stroke, Ui};

use super::{list_row, separator_v, split, ROW_H};
use crate::i18n::t;
use crate::ui::theme;
use crate::ui::widgets::{form, Icon, IconButton, Toggle};

/// Largest grid side.
const MAX_SIDE: u8 = 32;

impl super::ProfileBuilder {
    pub(super) fn heads_tab(&mut self, ui: &mut Ui, rect: Rect) {
        let (list_rect, detail_rect) = split(rect);
        // ----- modes -----
        let mut lui = ui.new_child(egui::UiBuilder::new().max_rect(list_rect));
        lui.add_space(ROW_H + theme::SP_XS);
        egui::ScrollArea::vertical()
            .id_salt("builder_heads_modes")
            .auto_shrink([false, false])
            .show(&mut lui, |ui| {
                for (i, m) in self.draft.modes.iter().enumerate() {
                    let n = current(m, &self.draft).map_or(0, |h| h.heads.len());
                    let extra = if n >= 2 {
                        tr!("{n} heads", n = n)
                    } else {
                        String::new()
                    };
                    let name = if m.name.is_empty() { "–" } else { &m.name };
                    if list_row(ui, i == self.sel_mode, name, &extra).clicked() {
                        self.sel_mode = i;
                        self.sel_head = 0;
                    }
                }
            });
        separator_v(ui, list_rect.right() + theme::SP_S, rect);
        let mi = self.sel_mode;
        if mi >= self.draft.modes.len() {
            return;
        }
        let mut dui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(detail_rect)
                .layout(Layout::top_down(Align::Min)),
        );
        let profile = self.draft.clone();
        let mode = &mut self.draft.modes[mi];
        let auto = mode.heads.is_none();
        let shown = current(mode, &profile).unwrap_or_else(|| ModeHeads {
            columns: 1,
            rows: 1,
            heads: Vec::new(),
        });
        let mut heads = shown.clone();
        let mut auto_on = auto;
        let mut distribute = false;
        form(&mut dui, "builder_heads", |f| {
            f.row(t("Recognize heads"), |ui| {
                ui.add(Toggle::new(&mut auto_on, ""))
                    .on_hover_text(t("Heads from numbered channel names (Pan 1, Red 1 …)"));
            });
            f.row(t("Grid"), |ui| {
                ui.add_enabled_ui(!auto_on, |ui| {
                    ui.label(egui::RichText::new(t("Columns")).color(theme::text_faint()));
                    ui.add(egui::DragValue::new(&mut heads.columns).range(1..=MAX_SIDE));
                    ui.add_space(theme::SP_S);
                    ui.label(egui::RichText::new(t("Rows")).color(theme::text_faint()));
                    ui.add(egui::DragValue::new(&mut heads.rows).range(1..=MAX_SIDE));
                });
            });
        });
        dui.add_space(theme::SP_M);

        // Two columns: grid | channels of the selected head
        let top = dui.cursor().top();
        let cols = Rect::from_min_max(pos2(detail_rect.left(), top), detail_rect.max);
        let gap = theme::SP_L;
        let left_w = (cols.width() - gap) * 0.5;
        let left = Rect::from_min_size(cols.min, vec2(left_w, cols.height()));
        let right = Rect::from_min_max(pos2(left.right() + gap, cols.top()), cols.max);

        // ----- grid -----
        let mut gui = dui.new_child(
            egui::UiBuilder::new()
                .max_rect(left)
                .layout(Layout::top_down(Align::Min)),
        );
        gui.add_enabled_ui(!auto_on, |ui| {
            ui.horizontal(|ui| {
                ui.set_height(ROW_H);
                ui.label(theme::heading_text(t("Heads")));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    let sel = self.sel_head.min(heads.heads.len().saturating_sub(1));
                    if ui
                        .add(IconButton::new(Icon::Trash).enabled(!heads.heads.is_empty()))
                        .on_hover_text(t("Remove head"))
                        .clicked()
                    {
                        heads.heads.remove(sel);
                        self.sel_head = sel.saturating_sub(1);
                    }
                    if ui
                        .add(IconButton::new(Icon::ArrangeRow))
                        .on_hover_text(t("Distribute the channels automatically: by numbered names, otherwise in repeating blocks"))
                        .clicked()
                    {
                        distribute = true;
                    }
                    if ui
                        .add(IconButton::new(Icon::Plus))
                        .on_hover_text(t("Add head"))
                        .clicked()
                    {
                        add_head(&mut heads);
                        self.sel_head = heads.heads.len() - 1;
                    }
                });
            });
            ui.add_space(theme::SP_XS);
            let size = vec2(ui.available_width(), ui.available_height().min(360.0));
            grid(ui, size, &mut heads, &mut self.sel_head);
        });
        separator_v(&mut dui, left.right() + gap / 2.0, cols);

        // ----- channels of the selected head -----
        let mut rui = dui.new_child(egui::UiBuilder::new().max_rect(right));
        rui.horizontal(|ui| {
            ui.set_height(ROW_H);
            let title = if heads.heads.is_empty() {
                t("Channels").to_string()
            } else {
                tr!(
                    "Channels of head {n}",
                    n = self.sel_head.min(heads.heads.len() - 1) + 1
                )
            };
            ui.label(theme::heading_text(&title));
        });
        let names: Vec<String> = mode
            .channels
            .iter()
            .filter(|n| !n.is_empty() && profile.resolve(n).is_none_or(|(_, fine)| fine == 0))
            .cloned()
            .collect();
        egui::ScrollArea::vertical()
            .id_salt(("builder_heads_channels", mi))
            .auto_shrink([false, false])
            .show(&mut rui, |ui| {
                ui.add_enabled_ui(!auto_on && !heads.heads.is_empty(), |ui| {
                    let sel = self.sel_head.min(heads.heads.len().saturating_sub(1));
                    for name in &names {
                        let owner = heads.heads.iter().position(|h| h.channels.contains(name));
                        ui.horizontal(|ui| {
                            ui.set_height(ROW_H);
                            let mut on = owner == Some(sel);
                            if ui.add(Toggle::new(&mut on, name)).changed() {
                                for h in &mut heads.heads {
                                    h.channels.retain(|c| c != name);
                                }
                                if on {
                                    heads.heads[sel].channels.push(name.clone());
                                    let order = |c: &String| names.iter().position(|n| n == c);
                                    heads.heads[sel].channels.sort_by_key(order);
                                }
                            }
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if let Some(o) = owner.filter(|o| *o != sel) {
                                    ui.label(
                                        egui::RichText::new(tr!("Head {n}", n = o + 1))
                                            .color(theme::text_faint()),
                                    );
                                }
                            });
                        });
                    }
                });
            });

        // ----- take over -----
        if distribute {
            heads = distributed(mode, &profile, &heads);
            self.sel_head = 0;
        }
        if auto_on != auto {
            mode.heads = if auto_on { None } else { Some(shown) };
        } else if !auto_on && heads != shown {
            let n = heads.heads.len();
            let mut layout = heads;
            fit(&mut layout);
            // one head left: the fixture is not split
            mode.heads = Some(if n == 0 {
                ModeHeads {
                    columns: 1,
                    rows: 1,
                    heads: Vec::new(),
                }
            } else {
                layout
            });
        }
    }
}

/// Heads of a mode: as set, otherwise recognized from the names.
fn current(mode: &ProfileMode, profile: &Profile) -> Option<ModeHeads> {
    match &mode.heads {
        Some(h) => Some(h.clone()),
        None => ModeHeads::detect(mode, profile),
    }
}

/// New head in the first free cell (the grid grows if it is full).
fn add_head(h: &mut ModeHeads) {
    let taken = |c: [u8; 2]| h.heads.iter().any(|x| x.cell == c);
    let free = (0..h.rows)
        .flat_map(|r| (0..h.columns).map(move |c| [c, r]))
        .find(|c| !taken(*c));
    let cell = free.unwrap_or_else(|| {
        if h.rows == 1 {
            h.columns = (h.columns + 1).min(MAX_SIDE);
            [h.columns - 1, 0]
        } else {
            h.rows = (h.rows + 1).min(MAX_SIDE);
            [0, h.rows - 1]
        }
    });
    h.heads.push(ProfileHead {
        channels: Vec::new(),
        cell,
    });
}

/// Grid big enough for all heads, heads on free cells inside it.
fn fit(h: &mut ModeHeads) {
    let mut l = dmxcraft_core::heads::HeadLayout {
        columns: h.columns,
        rows: h.rows,
        heads: h
            .heads
            .iter()
            .map(|x| dmxcraft_core::heads::HeadDef {
                channels: Vec::new(),
                cell: x.cell,
            })
            .collect(),
    };
    l.fit();
    h.columns = l.columns;
    h.rows = l.rows;
    for (x, d) in h.heads.iter_mut().zip(&l.heads) {
        x.cell = d.cell;
    }
}

/// Channels distributed automatically: by numbered names, otherwise in
/// repeating blocks onto the heads there are (at least two; the cells of
/// the grid count too). The grid stays if all heads fit into it.
fn distributed(mode: &ProfileMode, profile: &Profile, now: &ModeHeads) -> ModeHeads {
    let cells = usize::from(now.columns) * usize::from(now.rows);
    let n = now.heads.len().max(cells).max(2);
    let mut out = ModeHeads::detect(mode, profile).unwrap_or_else(|| {
        // coarse channels only: the fine ones follow their channel
        let names: Vec<&String> = mode
            .channels
            .iter()
            .filter(|c| !c.is_empty() && profile.resolve(c).is_none_or(|(_, fine)| fine == 0))
            .collect();
        let kinds: Vec<_> = names.iter().map(|c| profile.kind_of(c)).collect();
        let blocks = distribute_blocks(&kinds, n).unwrap_or_default();
        ModeHeads {
            columns: now.columns,
            rows: now.rows,
            heads: blocks
                .into_iter()
                .map(|b| ProfileHead {
                    channels: b.into_iter().map(|i| names[i].clone()).collect(),
                    cell: [0, 0],
                })
                .collect(),
        }
    });
    // keep the grid and the cells of the heads that were there
    if out.heads.len() <= cells {
        out.columns = now.columns;
        out.rows = now.rows;
        let mut free = (0..now.rows).flat_map(|r| (0..now.columns).map(move |c| [c, r]));
        for (i, h) in out.heads.iter_mut().enumerate() {
            h.cell = match now.heads.get(i) {
                Some(old) => old.cell,
                None => free
                    .find(|c| !now.heads.iter().any(|x| x.cell == *c))
                    .unwrap_or([0, 0]),
            };
        }
    }
    fit(&mut out);
    out
}

/// The grid: cells, heads with their number, the selected one framed.
/// Click selects a head, dragging moves it to another cell (a head there
/// swaps places).
fn grid(ui: &mut Ui, size: egui::Vec2, h: &mut ModeHeads, sel: &mut usize) {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click_and_drag());
    let p = ui.painter_at(rect);
    let (cols, rows) = (f32::from(h.columns.max(1)), f32::from(h.rows.max(1)));
    let cell = (rect.width() / cols).min(rect.height() / rows).min(72.0);
    let area = Rect::from_center_size(
        pos2(rect.center().x, rect.top() + cell * rows / 2.0),
        vec2(cell * cols, cell * rows),
    );
    // housing
    p.rect_filled(area.expand(theme::SP_S), theme::R_S as f32, theme::canvas());
    let cell_rect = |c: [u8; 2]| {
        Rect::from_min_size(
            area.min + vec2(f32::from(c[0]) * cell, f32::from(c[1]) * cell),
            vec2(cell, cell),
        )
        .shrink(3.0)
    };
    let cell_at = |pos: egui::Pos2| -> Option<[u8; 2]> {
        if !area.contains(pos) {
            return None;
        }
        let c = ((pos.x - area.left()) / cell).floor() as u8;
        let r = ((pos.y - area.top()) / cell).floor() as u8;
        (c < h.columns && r < h.rows).then_some([c, r])
    };
    for r in 0..h.rows {
        for c in 0..h.columns {
            p.rect_stroke(
                cell_rect([c, r]),
                theme::R_S as f32,
                Stroke::new(1.0, theme::border()),
                egui::StrokeKind::Inside,
            );
        }
    }
    // selecting and dragging (hit at the press point)
    let press = ui.input(|i| i.pointer.press_origin());
    let pressed_head = press
        .and_then(cell_at)
        .and_then(|c| h.heads.iter().position(|x| x.cell == c));
    // the dragged head (the press point is gone once the button is up)
    let drag_id = resp.id.with("head");
    if resp.clicked() || resp.drag_started() {
        if let Some(i) = pressed_head {
            *sel = i;
            if resp.drag_started() {
                ui.data_mut(|d| d.insert_temp(drag_id, i));
            }
        }
    }
    let dragged: Option<usize> = ui
        .data(|d| d.get_temp(drag_id))
        .filter(|i| *i < h.heads.len());
    let hover = resp.hover_pos().or(ui.input(|i| i.pointer.latest_pos()));
    if resp.drag_stopped() {
        if let (Some(i), Some(to)) = (dragged, hover.and_then(cell_at)) {
            let from = h.heads[i].cell;
            if let Some(other) = h.heads.iter().position(|x| x.cell == to) {
                h.heads[other].cell = from;
            }
            h.heads[i].cell = to;
        }
        ui.data_mut(|d| d.remove::<usize>(drag_id));
    }
    let dragging = resp.dragged();
    for (i, head) in h.heads.iter().enumerate() {
        let mut r = cell_rect(head.cell);
        if dragging && Some(i) == dragged {
            if let Some(pos) = hover {
                r = Rect::from_center_size(pos, r.size());
            }
        }
        let selected = i == (*sel).min(h.heads.len() - 1);
        let fill = if head.channels.is_empty() {
            theme::raised()
        } else {
            theme::accent_dim()
        };
        p.rect_filled(r, theme::R_S as f32, fill);
        if selected {
            p.rect_stroke(
                r,
                theme::R_S as f32,
                Stroke::new(2.0, theme::accent()),
                egui::StrokeKind::Inside,
            );
        }
        p.text(
            r.center(),
            Align2::CENTER_CENTER,
            (i + 1).to_string(),
            theme::body(),
            theme::text(),
        );
    }
}
