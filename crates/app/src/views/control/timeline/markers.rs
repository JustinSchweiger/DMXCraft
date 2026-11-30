//! Markers of a SUPER SCENE: named places (“Verse 1”, “Drop”) in a lane on
//! top of the ruler, to find a part of a song and to jump there.

#[allow(unused_imports)]
use super::*;
use crate::ui::widgets::dialog::{select_all, text_field, INPUT_H};
use dmxcraft_core::timeline::Marker;

/// Height of the marker lane on top of the ruler (only while the timeline
/// has markers).
pub(crate) const MARKER_H: f32 = 14.0;
/// Width of the flag next to the tick.
const FLAG_W: f32 = 6.0;
/// Width of the field for renaming.
const RENAME_W: f32 = 150.0;
/// While playing “previous marker” skips the one just passed.
const PASSED_MS: u64 = 700;

/// What the view remembers about the markers.
#[derive(Default)]
pub(crate) struct MarkerUi {
    /// SUPER SCENE the state belongs to (marker IDs count per timeline).
    scene: Option<SceneId>,
    /// Last clicked marker – Del removes it.
    sel: Option<u32>,
    /// Marker being dragged and where it was grabbed (ms after its time).
    drag: Option<(u32, f64)>,
    /// Marker being renamed (ID, text).
    rename: Option<(u32, String)>,
    /// The field for renaming still has to get the focus.
    rename_focus: bool,
    /// Time of the last right-click on the ruler.
    menu_ms: Option<f64>,
    /// Marker under the pointer.
    hot: Option<u32>,
}

/// Height of the marker lane of a timeline.
pub(crate) fn marker_lane_h(tl: &Timeline) -> f32 {
    if tl.markers.is_empty() {
        0.0
    } else {
        MARKER_H
    }
}

/// Name shown for a marker: its own or “Marker n”.
fn marker_label(m: &Marker, number: usize) -> String {
    if m.name.is_empty() {
        tr!("Marker {n}", n = number)
    } else {
        m.name.clone()
    }
}

/// Times blocks, the play position and markers snap to.
pub(crate) fn marker_times(tl: &Timeline) -> Vec<u64> {
    tl.markers.iter().map(|m| m.time_ms).collect()
}

impl TimelineView {
    /// Once per frame, before anything is drawn: forget what no longer fits
    /// (other SUPER SCENE, marker gone through undo, a block was selected).
    pub(crate) fn markers_begin(&mut self, scene: SceneId, tl: &Timeline, st: &AppState) {
        let mk = &mut self.markers;
        if mk.scene != Some(scene) {
            *mk = MarkerUi {
                scene: Some(scene),
                ..Default::default()
            };
        }
        let exists = |id: u32| tl.marker(id).is_some();
        mk.sel = mk.sel.filter(|id| exists(*id));
        mk.hot = None;
        if mk.rename.as_ref().is_some_and(|(id, _)| !exists(*id)) {
            mk.rename = None;
        }
        // Delete acts on the last clicked element: a selected block or level
        // point takes over
        if !st.timeline_sel.is_empty() || self.lane_sel.is_some() {
            self.markers.sel = None;
        }
    }

    /// Nothing selected any more (click into the tracks).
    pub(crate) fn clear_marker_selection(&mut self) {
        self.markers.sel = None;
    }

    fn select_marker(&mut self, st: &mut AppState, id: u32) {
        self.markers.sel = Some(id);
        self.lane_sel = None;
        st.timeline_sel.clear();
        st.focus = crate::state::Focus::Timeline;
    }

    /// New marker at `ms`; `rename` opens its name for typing.
    fn add_marker(&mut self, tl: &mut Timeline, ms: f64, rename: bool) {
        let id = tl.add_marker(ms.max(0.0).round() as u64, "");
        if rename {
            self.rename_marker(tl, id);
        }
    }

    fn rename_marker(&mut self, tl: &Timeline, id: u32) {
        if let Some(m) = tl.marker(id) {
            self.markers.rename = Some((id, m.name.clone()));
            self.markers.rename_focus = true;
        }
    }

    /// Remove the selected marker (Del). True if there was one.
    pub(crate) fn delete_selected_marker(&mut self, tl: &mut Timeline) -> bool {
        self.markers
            .sel
            .take()
            .is_some_and(|id| tl.remove_marker(id).is_some())
    }

    /// Set the play position and bring it into view.
    fn jump_to(&mut self, e: &mut Engine, scene: SceneId, st: &mut AppState, ms: f64, lanes: Rect) {
        st.timeline_cursor = ms;
        e.seek_timeline(scene, ms);
        let visible = f64::from(lanes.width() / self.zoom);
        if ms < self.scroll_ms || ms > self.scroll_ms + visible {
            self.scroll_ms = (ms - visible * 0.2).max(0.0);
        }
    }

    /// Jump to the marker before (`forward` = false) or after the play
    /// position; before the first marker “previous” goes to the start.
    #[allow(clippy::too_many_arguments)]
    fn jump_marker(
        &mut self,
        tl: &Timeline,
        e: &mut Engine,
        scene: SceneId,
        st: &mut AppState,
        lanes: Rect,
        forward: bool,
        running: bool,
    ) {
        let now = st.timeline_cursor.max(0.0).round() as u64;
        let target = if forward {
            tl.marker_after(now).map(|m| m.time_ms)
        } else {
            let from = now.saturating_sub(if running { PASSED_MS } else { 0 });
            Some(tl.marker_before(from).map_or(0, |m| m.time_ms))
        };
        if let Some(ms) = target {
            self.jump_to(e, scene, st, ms as f64, lanes);
        }
    }

    /// Keys: M drops a marker at the play position (also while playing),
    /// “,” and “.” jump to the previous and next marker.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn marker_keys(
        &mut self,
        ui: &egui::Ui,
        tl: &mut Timeline,
        e: &mut Engine,
        scene: SceneId,
        st: &mut AppState,
        lanes: Rect,
        locked: bool,
        running: bool,
    ) {
        // not while typing, and not in mapping mode (keys are tried out there)
        if ui.ctx().egui_wants_keyboard_input() || st.mapping.is_some() {
            return;
        }
        let (add, prev, next) = ui.input(|i| {
            let plain = |k| i.modifiers.is_none() && i.key_pressed(k);
            (
                plain(egui::Key::M),
                plain(egui::Key::Comma),
                plain(egui::Key::Period),
            )
        });
        if add && !locked {
            // while playing the keys stay free for the next marker
            self.add_marker(tl, st.timeline_cursor, !running);
        }
        if prev || next {
            self.jump_marker(tl, e, scene, st, lanes, next, running);
        }
    }

    /// Menu of the ruler (right-click): markers.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn ruler_menu(
        &mut self,
        ui: &mut egui::Ui,
        tl: &mut Timeline,
        e: &mut Engine,
        scene: SceneId,
        st: &mut AppState,
        lanes: Rect,
        locked: bool,
    ) {
        menu::begin(ui);
        let running = e.timeline_running(scene);
        let now = st.timeline_cursor.max(0.0).round() as u64;
        if menu::item(
            ui,
            MenuItem::new(t("Add marker here"))
                .icon(Icon::Plus)
                .enabled(!locked),
        ) {
            let at = self.markers.menu_ms.unwrap_or(st.timeline_cursor).max(0.0);
            let at = self.snap(at, tl, &[], 0);
            self.add_marker(tl, at, true);
        }
        if menu::item(
            ui,
            MenuItem::new(t("Add marker at play position"))
                .icon(Icon::Plus)
                .shortcut("M")
                .enabled(!locked),
        ) {
            self.add_marker(tl, st.timeline_cursor, !running);
        }
        menu::separator(ui);
        if menu::item(
            ui,
            MenuItem::new(t("Previous marker"))
                .icon(Icon::Prev)
                .shortcut("“,”")
                .enabled(now > 0),
        ) {
            self.jump_marker(tl, e, scene, st, lanes, false, running);
        }
        if menu::item(
            ui,
            MenuItem::new(t("Next marker"))
                .icon(Icon::Next)
                .shortcut("“.”")
                .enabled(tl.marker_after(now).is_some()),
        ) {
            self.jump_marker(tl, e, scene, st, lanes, true, running);
        }
    }

    /// Remember where the ruler was right-clicked.
    pub(crate) fn ruler_menu_at(&mut self, ms: Option<f64>) {
        self.markers.menu_ms = ms;
    }

    /// The marker lane on top of the ruler: a flag per marker with its name
    /// (hidden where it would run into the next marker). Click jumps there,
    /// dragging moves, double-click renames, right-click opens the menu.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn marker_lane(
        &mut self,
        ui: &mut egui::Ui,
        p: &egui::Painter,
        lane: Rect,
        ruler: Rect,
        lanes: Rect,
        tl: &mut Timeline,
        e: &mut Engine,
        scene: SceneId,
        st: &mut AppState,
        locked: bool,
    ) {
        if tl.markers.is_empty() {
            self.markers.drag = None;
            return;
        }
        // Ongoing drag: the marker follows the pointer and snaps like a block
        if let Some((id, grab)) = self.markers.drag {
            let (down, q) = ui.input(|i| (i.pointer.primary_down(), i.pointer.interact_pos()));
            if !down || locked || tl.marker(id).is_none() {
                self.markers.drag = None;
            } else if let Some(q) = q {
                let targets: Vec<u64> = tl
                    .tracks
                    .iter()
                    .flat_map(|tr| tr.clips.iter().flat_map(|c| [c.start_ms, c.end_ms()]))
                    .chain(std::iter::once(st.timeline_cursor.max(0.0) as u64))
                    .collect();
                let ms = self.snap((self.ms_at(q.x, lanes) - grab).max(0.0), tl, &targets, 0);
                tl.move_marker(id, ms.max(0.0) as u64);
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
            }
        }

        let (scroll_ms, zoom) = (self.scroll_ms, self.zoom);
        let x_of = move |ms: u64| lanes.left() + ((ms as f64 - scroll_ms) as f32) * zoom;
        let cp = p.with_clip_rect(ruler.intersect(p.clip_rect()));
        let font = egui::FontId::proportional(theme::FS_CAPTION);
        let list = tl.markers.clone();
        let dragged = self.markers.drag.map(|d| d.0);
        let mut jump: Option<u64> = None;
        let mut rename: Option<u32> = None;
        let mut delete: Option<u32> = None;
        for (i, m) in list.iter().enumerate() {
            let x = x_of(m.time_ms);
            if x > lane.right() + 4.0 {
                break;
            }
            let label = marker_label(m, i + 1);
            let renaming = matches!(&self.markers.rename, Some((id, _)) if *id == m.id);
            let galley = cp.layout_no_wrap(label.clone(), font.clone(), theme::text_dim());
            let name_x = x + FLAG_W + 3.0;
            let name_end = name_x + galley.size().x;
            let next_x = list.get(i + 1).map_or(f32::INFINITY, |n| x_of(n.time_ms));
            let show_name = !renaming && name_end + 6.0 <= next_x;
            let hit = Rect::from_min_max(
                pos2(x - 4.0, lane.top()),
                pos2(
                    if show_name {
                        name_end + 2.0
                    } else {
                        (x + FLAG_W + 2.0).min(next_x - 1.0).max(x + 2.0)
                    },
                    lane.bottom(),
                ),
            )
            .intersect(lane);
            if !hit.is_positive() {
                continue;
            }
            let resp = ui.interact(
                hit,
                ui.scope_id().with(("marker", m.id)),
                if locked {
                    Sense::click()
                } else {
                    Sense::click_and_drag()
                },
            );
            if resp.hovered() {
                self.markers.hot = Some(m.id);
            }
            if resp.drag_started() {
                let press = ui
                    .input(|i| i.pointer.press_origin())
                    .map_or(m.time_ms as f64, |q| self.ms_at(q.x, lanes));
                self.markers.drag = Some((m.id, press - m.time_ms as f64));
                self.select_marker(st, m.id);
            }
            if resp.clicked() {
                jump = Some(m.time_ms);
                self.select_marker(st, m.id);
            }
            if resp.secondary_clicked() {
                self.select_marker(st, m.id);
            }
            if !locked {
                if resp.double_clicked() {
                    rename = Some(m.id);
                }
                menu::context(&resp, |ui| {
                    menu::begin(ui);
                    if menu::item(ui, MenuItem::new(t("Rename")).icon(Icon::Edit)) {
                        rename = Some(m.id);
                    }
                    menu::separator(ui);
                    ui.horizontal(|ui| {
                        ui.add_space(theme::SP_S);
                        ui.label(
                            egui::RichText::new(t("Marker colour"))
                                .small()
                                .color(theme::text_dim()),
                        );
                    });
                    if let Some(c) = color_swatches(
                        ui,
                        ui.make_persistent_id(("marker_color", m.id)),
                        m.color,
                        t("No colour"),
                    ) {
                        if let Some(mm) = tl.marker_mut(m.id) {
                            mm.color = c;
                        }
                    }
                    menu::separator(ui);
                    if menu::item(
                        ui,
                        MenuItem::new(t("Delete"))
                            .icon(Icon::Trash)
                            .shortcut(crate::titlebar::keys::delete())
                            .danger(),
                    ) {
                        delete = Some(m.id);
                    }
                });
            }
            // Flag and name; the last clicked or touched marker stands out
            let active = self.markers.sel == Some(m.id)
                || self.markers.hot == Some(m.id)
                || dragged == Some(m.id);
            let color = m.color.map_or_else(theme::text_dim, theme::rgb);
            let top = lane.top() + 2.0;
            cp.line_segment(
                [pos2(x, top), pos2(x, lane.bottom())],
                Stroke::new(1.5, color),
            );
            cp.add(Shape::convex_polygon(
                vec![
                    pos2(x, top),
                    pos2(x + FLAG_W, top + 3.0),
                    pos2(x, top + 6.0),
                ],
                color,
                Stroke::NONE,
            ));
            if show_name {
                cp.galley_with_override_text_color(
                    pos2(name_x, lane.center().y - galley.size().y / 2.0),
                    galley,
                    if active {
                        theme::text()
                    } else {
                        theme::text_dim()
                    },
                );
            }
            if dragged.is_none() {
                resp.on_hover_text(format!("{label} · {}", fmt_ms(m.time_ms as f64)));
            }
        }
        if let Some(ms) = jump {
            self.jump_to(e, scene, st, ms as f64, lanes);
        }
        if let Some(id) = delete {
            tl.remove_marker(id);
            self.markers.sel = self.markers.sel.filter(|s| *s != id);
        }
        if let Some(id) = rename {
            self.rename_marker(tl, id);
        }
        self.marker_rename_field(ui, ruler, x_of, tl);
    }

    /// Rename in place: the field sits at the marker, the whole name is
    /// selected, Enter applies, Esc cancels.
    fn marker_rename_field(
        &mut self,
        ui: &mut egui::Ui,
        ruler: Rect,
        x_of: impl Fn(u64) -> f32,
        tl: &mut Timeline,
    ) {
        let Some((id, text)) = self.markers.rename.as_mut() else {
            return;
        };
        let id = *id;
        let Some(time) = tl.marker(id).map(|m| m.time_ms) else {
            self.markers.rename = None;
            return;
        };
        let left = (x_of(time) + FLAG_W + 1.0)
            .clamp(ruler.left(), (ruler.right() - RENAME_W).max(ruler.left()));
        let field = Rect::from_min_size(
            pos2(left, ruler.top()),
            Vec2::new(RENAME_W, INPUT_H.min(ruler.height())),
        );
        let r = ui.put(field, text_field(text).desired_width(RENAME_W));
        if std::mem::take(&mut self.markers.rename_focus) {
            r.request_focus();
            select_all(ui.ctx(), r.id, text);
        }
        let (enter, esc) = ui.input(|i| {
            (
                i.key_pressed(egui::Key::Enter),
                i.key_pressed(egui::Key::Escape),
            )
        });
        // (a click elsewhere takes the focus away – not asked for directly:
        // the double-click that opens the field is itself a click elsewhere)
        if esc {
            self.markers.rename = None;
        } else if enter || r.lost_focus() {
            let name = text.trim().to_string();
            if let Some(m) = tl.marker_mut(id) {
                m.name = name;
            }
            self.markers.rename = None;
        }
    }

    /// Thin line through the ruler and the tracks – only for the marker
    /// under the pointer and the selected one, so the tracks stay calm.
    pub(crate) fn marker_hairlines(
        &self,
        p: &egui::Painter,
        tl: &Timeline,
        lanes: Rect,
        top: f32,
        bottom: f32,
    ) {
        let mk = &self.markers;
        let mut shown: Vec<u32> = Vec::new();
        for id in [mk.hot, mk.sel, mk.drag.map(|d| d.0)].into_iter().flatten() {
            if shown.contains(&id) {
                continue;
            }
            shown.push(id);
            let Some(m) = tl.marker(id) else {
                continue;
            };
            let x = self.x_at(m.time_ms as f64, lanes);
            if x < lanes.left() || x > lanes.right() {
                continue;
            }
            let color = m.color.map_or_else(theme::text_dim, theme::rgb);
            p.line_segment(
                [pos2(x, top), pos2(x, bottom)],
                Stroke::new(1.0, color.gamma_multiply(0.7)),
            );
        }
    }
}
