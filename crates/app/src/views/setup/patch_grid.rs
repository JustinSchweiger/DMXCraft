//! SETUP → patch grid: address usage of a universe.
//!
//! * **Patch** mode: fixtures as bars across their address range; drag them
//!   to a new start address, free addresses are visible at once.
//! * **Output** mode: the DMX values currently being sent.

use crate::i18n::t;
use dmxcraft_core::{FixtureId, UNIVERSE_SIZE};
use eframe::egui::{self, pos2, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::state::LibraryDrag;
use crate::ui::theme;
use crate::ui::widgets::{DipSwitch, Icon, IconButton, Segmented};
use crate::views::fixture_menu::{self, MenuPlace};
use crate::views::{View, ViewCtx};

const COLUMNS: usize = 32;
const ROWS: usize = UNIVERSE_SIZE / COLUMNS;
/// The cell height adapts to the available height (between these limits).
const CELL_H_MIN: f32 = 18.0;
const CELL_H_MAX: f32 = 30.0;

#[derive(Clone, Copy, PartialEq, Eq, Default)]
enum GridMode {
    #[default]
    Patch,
    Output,
}

struct Drag {
    fixture: FixtureId,
    /// Cell within the fixture where it was grabbed.
    offset: usize,
}

#[derive(Default)]
pub struct PatchGrid {
    universe: usize,
    mode: GridMode,
    drag: Option<Drag>,
    context_target: Option<FixtureId>,
    /// Ongoing rename: fixture and edited name.
    rename: Option<(FixtureId, String)>,
    /// Keep the name selected until the mouse is released after the
    /// double-click (otherwise the second click puts the cursor into the field).
    rename_fresh: bool,
    /// Selection as the grid last saw it: fixtures selected since then
    /// elsewhere (stage plan, groups) bring their universe into view.
    seen_selection: std::collections::BTreeSet<FixtureId>,
}

/// Universe to show after the selection changed from `seen` to `selected`:
/// the one of the fixture selected last, if none of the newly selected
/// fixtures lies in the universe shown now. A click in the grid itself only
/// ever selects fixtures of the shown universe, so it never leaves it.
fn universe_of_new_selection(
    show: &dmxcraft_core::Show,
    seen: &std::collections::BTreeSet<FixtureId>,
    selected: &std::collections::BTreeSet<FixtureId>,
    order: &[FixtureId],
    shown: usize,
) -> Option<usize> {
    let universe = |id: &FixtureId| show.fixture(*id).map(|f| usize::from(f.universe));
    let added: Vec<FixtureId> = selected.difference(seen).copied().collect();
    if added.is_empty() || added.iter().any(|id| universe(id) == Some(shown)) {
        return None;
    }
    // the fixture selected last decides, without an order the first one
    order
        .iter()
        .rev()
        .find(|id| added.contains(id))
        .or(added.first())
        .and_then(universe)
}

impl View for PatchGrid {
    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut ViewCtx<'_>) {
        // The show has as many universes as the patch uses. One more can be
        // opened: patching a fixture there adds it.
        let used = cx.engine.show().universe_count();
        let reachable = (used + 1).min(usize::from(dmxcraft_core::MAX_UNIVERSES));
        if std::mem::take(&mut cx.state.show_dmx_levels) {
            self.mode = GridMode::Output;
        }
        if let Some(id) = cx.state.monitor_focus.take() {
            if let Some(f) = cx.engine.show().fixture(id) {
                self.universe = usize::from(f.universe);
                cx.state.selected.clear();
                cx.state.selected.insert(id);
            }
        }
        if cx.state.selected != self.seen_selection {
            if let Some(u) = universe_of_new_selection(
                cx.engine.show(),
                &self.seen_selection,
                &cx.state.selected,
                &cx.state.selection_order,
                self.universe,
            ) {
                self.universe = u;
            }
            self.seen_selection = cx.state.selected.clone();
        }
        self.universe = self.universe.min(reachable - 1);
        let universes = used.max(self.universe + 1);

        let map = cx.engine.show().address_map(self.universe as u8);
        let free = map.iter().filter(|s| s.is_none()).count();
        if let Some(id) = cx.state.rename_request.take() {
            if let Some(f) = cx.engine.show().fixture(id) {
                self.universe = usize::from(f.universe);
                self.rename = Some((id, f.name.clone()));
                self.rename_fresh = true;
            }
        }
        let dip_address = (cx.state.selected.len() == 1)
            .then(|| {
                cx.state
                    .selected
                    .iter()
                    .next()
                    .and_then(|id| cx.engine.show().fixture(*id))
            })
            .flatten()
            .filter(|f| usize::from(f.universe) == self.universe)
            .map(|f| (f.address, ()));
        ui.horizontal(|ui| {
            ui.set_min_height(30.0);
            // "Patch" stays untranslated: the key "Patch" is the verb of the
            // patch button ("Patchen"), the tab is the noun
            Segmented::new(&[(GridMode::Patch, "Patch"), (GridMode::Output, t("Output"))])
                .show(ui, &mut self.mode);
            ui.add_space(theme::SP_M);
            if ui
                .add(IconButton::new(Icon::Prev).enabled(self.universe > 0))
                .clicked()
            {
                self.universe -= 1;
            }
            ui.label(
                egui::RichText::new(tr!(
                    "Universe {universe_nr} / {universes}",
                    universes = universes,
                    universe_nr = self.universe + 1
                ))
                .strong(),
            );
            let next = ui.add(IconButton::new(Icon::Next).enabled(self.universe + 1 < reachable));
            // the step past the last used universe opens an empty one
            let next = if self.universe + 1 == used {
                next.on_hover_text(t("New universe"))
            } else {
                next
            };
            if next.clicked() {
                self.universe += 1;
            }
            ui.add_space(theme::SP_M);
            ui.label(
                egui::RichText::new(tr!("{free} of 512 free", free = free))
                    .color(theme::text_dim()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some((addr, _)) = &dip_address {
                    DipSwitch {
                        address: *addr,
                        compact: true,
                    }
                    .show(ui);
                }
            });
        });
        ui.add_space(theme::SP_XS);

        egui::CentralPanel::default_margins()
            .frame(egui::Frame::new())
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        self.grid(ui, cx, &map);
                    });
            });
    }
}

impl PatchGrid {
    fn grid(&mut self, ui: &mut egui::Ui, cx: &mut ViewCtx<'_>, map: &[Option<FixtureId>]) {
        let width = ui.available_width().max(400.0);
        let cell_w = width / COLUMNS as f32;
        let cell_h = (ui.available_height() / ROWS as f32).clamp(CELL_H_MIN, CELL_H_MAX);
        let (rect, resp) = ui.allocate_exact_size(
            Vec2::new(width, cell_h * ROWS as f32),
            Sense::click_and_drag(),
        );
        let cell_rect = |i: usize| {
            Rect::from_min_size(
                pos2(
                    rect.left() + (i % COLUMNS) as f32 * cell_w,
                    rect.top() + (i / COLUMNS) as f32 * cell_h,
                ),
                Vec2::new(cell_w, cell_h),
            )
            .shrink(1.0)
        };
        let cell_at = |p: Pos2| -> Option<usize> {
            if !rect.contains(p) {
                return None;
            }
            let c = ((p.x - rect.left()) / cell_w) as usize;
            let r = ((p.y - rect.top()) / cell_h) as usize;
            (c < COLUMNS && r < ROWS).then_some(r * COLUMNS + c)
        };
        let show = cx.engine.show();
        let universe = self.universe as u8;
        let fixtures: Vec<(FixtureId, usize, usize, String)> = show
            .fixtures
            .iter()
            .filter(|f| f.universe == universe)
            .map(|f| {
                (
                    f.id,
                    usize::from(f.address).saturating_sub(1),
                    usize::from(show.fixture_channels(f.id)),
                    f.name.clone(),
                )
            })
            .collect();
        let pointer = ui.input(|i| i.pointer.latest_pos());
        let hovered_cell = resp.hover_pos().and_then(cell_at);
        let hovered_fixture = hovered_cell.and_then(|c| map[c]);
        let additive = ui.input(|i| i.modifiers.shift || i.modifiers.command);

        // ----- Interaction (only patch mode moves) -----
        if self.mode == GridMode::Patch && resp.drag_started() {
            let origin = ui
                .input(|i| i.pointer.press_origin())
                .or(resp.interact_pointer_pos());
            if let Some(cell) = origin.and_then(cell_at) {
                if let Some(fid) = map[cell] {
                    let start = fixtures.iter().find(|f| f.0 == fid).map_or(cell, |f| f.1);
                    self.drag = Some(Drag {
                        fixture: fid,
                        offset: cell - start,
                    });
                    cx.state.selected.clear();
                    cx.state.selected.insert(fid);
                }
            }
        }
        // Target position of the dragged fixture
        let mut ghost: Option<(usize, usize, bool, String)> = None;
        if let Some(d) = &self.drag {
            if let (Some(p), Some((_, _, len, _))) =
                (pointer, fixtures.iter().find(|f| f.0 == d.fixture))
            {
                if let Some(cell) = cell_at(p) {
                    let max_start = UNIVERSE_SIZE.saturating_sub(*len);
                    let start = cell.saturating_sub(d.offset).min(max_start);
                    let type_key = show
                        .fixture(d.fixture)
                        .map(|f| f.type_key.clone())
                        .unwrap_or_default();
                    let check = show.check_placement(
                        &type_key,
                        universe,
                        start as u16 + 1,
                        Some(d.fixture),
                    );
                    let msg = match &check {
                        Ok(()) => tr!("Address {start_nr}", start_nr = start + 1),
                        Err(e) => e.to_string(),
                    };
                    ghost = Some((start, *len, check.is_ok(), msg));
                }
            }
        }
        let mut repatch: Option<(FixtureId, u16)> = None;
        if resp.drag_stopped() {
            if let (Some(d), Some((start, _, ok, msg))) = (self.drag.take(), ghost.clone()) {
                if ok {
                    repatch = Some((d.fixture, start as u16 + 1));
                } else {
                    cx.state.error(tr!("Not moved: {msg}", msg = msg));
                }
            }
            self.drag = None;
        }
        if resp.double_clicked() && self.mode == GridMode::Patch {
            if let Some(id) = hovered_fixture {
                self.rename = show.fixture(id).map(|f| (id, f.name.clone()));
                self.rename_fresh = true;
            }
        }
        // clicked cell = target for pasting
        if resp.clicked() || resp.secondary_clicked() {
            if let Some(c) = hovered_cell {
                cx.state.patch_cursor = Some((universe, c as u16 + 1));
            }
        }
        if resp.clicked() {
            match hovered_fixture {
                Some(id) if additive => {
                    if !cx.state.selected.remove(&id) {
                        cx.state.selected.insert(id);
                    }
                }
                Some(id) => {
                    cx.state.selected.clear();
                    cx.state.selected.insert(id);
                }
                None if !additive => cx.state.selected.clear(),
                None => {}
            }
        }
        if resp.secondary_clicked() {
            self.context_target = hovered_fixture;
            if let Some(id) = hovered_fixture {
                if !cx.state.selected.contains(&id) {
                    cx.state.selected.clear();
                    cx.state.selected.insert(id);
                }
            }
        }
        let mut action = None;
        let target = self.context_target;
        let has_clip = cx.state.layout_clipboard.is_some();
        let has_fx_clip = !cx.state.fixture_clipboard.is_empty();
        let selected = &cx.state.selected;
        crate::ui::widgets::menu::context(&resp, |ui| {
            action = fixture_menu::menu(
                ui,
                show,
                selected,
                target,
                MenuPlace::Patch,
                has_clip,
                has_fx_clip,
            );
        });

        // ----- Drawing -----
        let p = ui.painter_at(rect);
        let data = cx.frame.universe(self.universe);
        for (i, owner) in map.iter().enumerate() {
            let r = cell_rect(i);
            match self.mode {
                GridMode::Patch => {
                    p.rect_filled(
                        r,
                        theme::R_S,
                        if owner.is_some() {
                            theme::bg()
                        } else {
                            theme::raised()
                        },
                    );
                    p.text(
                        r.center(),
                        egui::Align2::CENTER_CENTER,
                        (i + 1).to_string(),
                        theme::caption(),
                        theme::text_faint(),
                    );
                }
                GridMode::Output => {
                    let v = data.map_or(0, |d| d[i]);
                    let level = f32::from(v) / 255.0;
                    p.rect_filled(r, theme::R_S, theme::raised());
                    if v > 0 {
                        let fill = Rect::from_min_max(
                            pos2(r.left(), r.bottom() - r.height() * level),
                            r.max,
                        );
                        p.rect_filled(fill, theme::R_S, theme::accent().gamma_multiply(0.35));
                    }
                    p.text(
                        r.center(),
                        egui::Align2::CENTER_CENTER,
                        v.to_string(),
                        theme::caption(),
                        if v > 0 {
                            theme::text()
                        } else {
                            theme::text_faint()
                        },
                    );
                }
            }
        }

        // Fixtures as bars (one segment per row)
        let segments = |start: usize, len: usize| -> Vec<(usize, usize)> {
            let mut out = Vec::new();
            let end = (start + len).min(UNIVERSE_SIZE);
            let mut i = start;
            while i < end {
                let row_end = ((i / COLUMNS) + 1) * COLUMNS;
                let seg_end = end.min(row_end);
                out.push((i, seg_end - 1));
                i = seg_end;
            }
            out
        };
        for (id, start, len, name) in &fixtures {
            let dragging = self.drag.as_ref().is_some_and(|d| d.fixture == *id);
            let selected = cx.state.selected.contains(id);
            let hovered = hovered_fixture == Some(*id);
            for (si, (a, b)) in segments(*start, *len).into_iter().enumerate() {
                let seg = cell_rect(a).union(cell_rect(b));
                match self.mode {
                    GridMode::Patch => {
                        let fill = if selected {
                            theme::accent_dim()
                        } else if hovered {
                            theme::raised_hover()
                        } else {
                            theme::fixture_bar()
                        };
                        let fill = if dragging {
                            fill.gamma_multiply(0.4)
                        } else {
                            fill
                        };
                        p.rect_filled(seg, theme::R_S, fill);
                        p.rect_stroke(
                            seg,
                            theme::R_S,
                            Stroke::new(
                                // selection: 2 px border in the accent color
                                if selected { 2.0 } else { 1.0 },
                                if selected {
                                    theme::accent()
                                } else {
                                    theme::border()
                                },
                            ),
                            StrokeKind::Inside,
                        );
                        if si == 0 {
                            let label = format!("{}  {}", start + 1, name);
                            let max_chars = ((seg.width() - 10.0) / 6.6).max(1.0) as usize;
                            p.text(
                                seg.left_center() + Vec2::new(6.0, 0.0),
                                egui::Align2::LEFT_CENTER,
                                clip(&label, max_chars),
                                theme::caption(),
                                if selected {
                                    theme::text()
                                } else {
                                    theme::text_dim()
                                },
                            );
                        }
                    }
                    GridMode::Output => {
                        p.rect_stroke(
                            seg,
                            theme::R_S,
                            Stroke::new(
                                if selected { 2.0 } else { 1.0 },
                                if selected {
                                    theme::accent()
                                } else {
                                    theme::accent_dim()
                                },
                            ),
                            StrokeKind::Inside,
                        );
                    }
                }
            }
        }
        // Preview while dragging
        if let Some((start, len, ok, msg)) = &ghost {
            let color = if *ok { theme::OK } else { theme::DANGER };
            for (a, b) in segments(*start, *len) {
                let seg = cell_rect(a).union(cell_rect(b));
                p.rect_filled(seg, theme::R_S, color.gamma_multiply(0.25));
                p.rect_stroke(seg, theme::R_S, Stroke::new(2.0, color), StrokeKind::Inside);
            }
            if let Some(pt) = pointer {
                p.text(
                    pt + Vec2::new(14.0, -14.0),
                    egui::Align2::LEFT_BOTTOM,
                    msg,
                    theme::body(),
                    color,
                );
            }
        }
        // Rename directly in the grid
        let mut rename_commit: Option<(FixtureId, String)> = None;
        if let Some((id, text)) = &mut self.rename {
            if let Some((_, start, len, _)) = fixtures.iter().find(|f| f.0 == *id) {
                let first_end = (*start + *len).min(((*start / COLUMNS) + 1) * COLUMNS) - 1;
                let seg = cell_rect(*start).union(cell_rect(first_end)).shrink(2.0);
                let seg =
                    Rect::from_min_size(seg.min, Vec2::new(seg.width().max(160.0), seg.height()));
                let edit = ui.put(
                    seg,
                    egui::TextEdit::singleline(text)
                        .font(theme::body())
                        .align(egui::Align2::CENTER_CENTER)
                        .margin(egui::Margin::symmetric(4, 2)),
                );
                if !edit.has_focus() && !edit.lost_focus() {
                    edit.request_focus();
                }
                if self.rename_fresh {
                    crate::ui::widgets::dialog::select_all(ui.ctx(), edit.id, text);
                    let (down, released) =
                        ui.input(|i| (i.pointer.any_down(), i.pointer.any_released()));
                    if !down && !released && edit.has_focus() {
                        self.rename_fresh = false;
                    }
                }
                let enter = ui.input(|i| i.key_pressed(egui::Key::Enter));
                let esc = ui.input(|i| i.key_pressed(egui::Key::Escape));
                if esc {
                    self.rename = None;
                } else if edit.lost_focus() || enter {
                    rename_commit = Some((*id, text.as_str().trim().to_string()));
                }
            } else {
                // Fixture lies in another universe
                self.rename = None;
            }
        }

        if self.drag.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        } else if self.mode == GridMode::Patch && hovered_fixture.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        }
        if let (Some(c), None) = (hovered_cell, &self.drag) {
            let text = match hovered_fixture.and_then(|id| show.fixture(id)) {
                Some(f) => {
                    let ch = c + 1 - usize::from(f.address);
                    let ch_name = show
                        .type_of(f)
                        .and_then(|t| t.channels.get(ch))
                        .map_or(String::new(), |d| d.name.clone());
                    tr!(
                        "Address {c_nr} · {v} · channel {ch_nr} {ch_name}",
                        c_nr = c + 1,
                        v = f.name,
                        ch_nr = ch + 1,
                        ch_name = ch_name
                    )
                }
                None => tr!("Address {c_nr} · free", c_nr = c + 1),
            };
            resp.on_hover_text_at_pointer(text);
        }

        // Drop a fixture from the library
        let mut lib_drop = None;
        if let Some(d) = egui::DragAndDrop::payload::<LibraryDrag>(ui.ctx()) {
            if let Some(cell) = pointer.and_then(cell_at) {
                let n = usize::from(d.0.channel_count()).max(1);
                let fits = cell + n <= map.len() && map[cell..cell + n].iter().all(|s| s.is_none());
                let color = if fits { theme::OK } else { theme::DANGER };
                for i in cell..(cell + n).min(map.len()) {
                    ui.painter()
                        .rect_filled(cell_rect(i), theme::R_S, color.gamma_multiply(0.35));
                }
                if ui.input(|i| i.pointer.any_released()) {
                    lib_drop = Some((d.0.clone(), cell, fits));
                    egui::DragAndDrop::clear_payload(ui.ctx());
                }
            }
        }
        if let Some((ty, cell, fits)) = lib_drop {
            if fits {
                let e = &mut *cx.engine;
                e.show_mut().upsert_fixture_type(ty.clone());
                let n = e
                    .show()
                    .fixtures
                    .iter()
                    .filter(|f| f.type_key == ty.key)
                    .count()
                    + 1;
                let name = format!("{} {n}", ty.model);
                match e
                    .show_mut()
                    .add_fixture(name.clone(), &ty.key, universe, cell as u16 + 1)
                {
                    Ok(id) => {
                        cx.state.selected = std::iter::once(id).collect();
                        cx.state.info(tr!(
                            "Patched “{name}” at address {addr}",
                            name = name,
                            addr = cell + 1
                        ));
                    }
                    Err(err) => cx.state.error(err.to_string()),
                }
            } else {
                cx.state.error(t("Not enough free channels there"));
            }
        }

        if let Some((id, name)) = rename_commit {
            self.rename = None;
            if !name.is_empty() {
                if let Some(f) = cx.engine.show_mut().fixture_mut(id) {
                    f.name = name;
                }
            }
        }
        if let Some((id, addr)) = repatch {
            if let Err(e) = cx.engine.show_mut().repatch_fixture(id, universe, addr) {
                cx.state.error(e.to_string());
            } else {
                cx.state.info(tr!("New start address {addr}", addr = addr));
            }
        }
        if let Some(a) = action {
            fixture_menu::apply(cx.engine, cx.state, a);
        }
    }
}

fn clip(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        s.to_string()
    } else if max <= 3 {
        s.chars().take(max).collect()
    } else {
        format!("{}...", s.chars().take(max - 3).collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dmxcraft_core::Show;
    use std::collections::BTreeSet;

    #[test]
    fn selection_from_elsewhere_brings_its_universe_into_view() {
        let mut show = Show::new("T", 0);
        for t in dmxcraft_core::library::builtin_fixture_types() {
            show.upsert_fixture_type(t);
        }
        let a = show.add_fixture("A", "generic/dimmer-1ch", 0, 1).unwrap();
        let b = show.add_fixture("B", "generic/dimmer-1ch", 1, 1).unwrap();
        let c = show.add_fixture("C", "generic/dimmer-1ch", 3, 1).unwrap();
        let set = |ids: &[FixtureId]| ids.iter().copied().collect::<BTreeSet<_>>();
        let go = |seen: &[FixtureId], sel: &[FixtureId], order: &[FixtureId], shown| {
            universe_of_new_selection(&show, &set(seen), &set(sel), order, shown)
        };

        // a fixture of another universe is selected on the stage plan
        assert_eq!(go(&[], &[b], &[b], 0), Some(1));
        assert_eq!(go(&[b], &[c], &[c], 1), Some(3));
        // a click in the grid selects within the shown universe: it stays
        assert_eq!(go(&[], &[a], &[a], 0), None);
        // added to the selection: the new fixture decides, not the old ones
        assert_eq!(go(&[a], &[a, c], &[a, c], 0), Some(3));
        // several at once (group, rubber band): the one selected last
        assert_eq!(go(&[], &[b, c], &[c, b], 0), Some(1));
        assert_eq!(go(&[], &[b, c], &[], 0), Some(1), "no order yet: the first");
        // one of the new ones is in view already: nothing moves
        assert_eq!(go(&[], &[a, c], &[a, c], 0), None);
        // only deselected, or a fixture that is gone: nothing moves
        assert_eq!(go(&[a, b], &[a], &[a], 3), None);
        assert_eq!(go(&[], &[FixtureId(999)], &[], 0), None);
    }
}
