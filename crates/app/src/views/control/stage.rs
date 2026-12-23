//! CONTROL → stage plan: groups and fixture selection (arranging is in
//! SETUP).
//!
//! The groups sit above the plan as pills. A click selects exactly the group
//! (clicking again clears the selection), Ctrl/Shift+click adds or removes
//! it. Double-click renames, right-click opens the group menu, **+** creates
//! a group from the current selection.
//!
//! The sidebar on the right lists the subgroups of the last clicked group
//! (“All” included): a click selects them like a pill, double-click renames,
//! **+** saves the selection as a new subgroup. It shows in EDIT and BLIND
//! (in LIVE only with the setting) and can be collapsed to a narrow rail.
//!
//! The room button (once a fixture is placed in 3D) shows the fixtures at
//! their place in the room instead of the stage plan (`room_plan.rs`).

use crate::i18n::t;
use std::collections::BTreeSet;

use dmxcraft_core::look::{Look, LookPart, LookTarget};
use dmxcraft_core::{ChannelRef, Engine, FixtureId, GroupId, SubGroupId};
use eframe::egui::{self, Color32, Sense, Stroke, StrokeKind, Vec2};

use crate::state::AppState;
use crate::ui::theme;
use crate::ui::widgets::dialog::select_all;
use crate::ui::widgets::menu::{self, MenuItem};
use crate::ui::widgets::{text_field, CanvasMode, Icon, IconButton, StageCanvas, StageInteraction};
use crate::views::fixture_menu::{self, MenuPlace};
use crate::views::{View, ViewCtx};

#[derive(Default)]
pub struct StageView {
    interaction: StageInteraction,
    /// Ongoing rename of a group.
    rename: Option<(GroupId, String)>,
    rename_focus: bool,
    /// LIVE TRACKING instead of the plan.
    tracking: bool,
    tracking_view: super::tracking::TrackingView,
    /// Group whose subgroups the sidebar lists (last clicked pill, None = All).
    open_group: Option<GroupId>,
    /// Ongoing rename of a subgroup.
    sub_rename: Option<(SubGroupId, String)>,
}

/// Width of the subgroup sidebar (open) and of its rail (collapsed).
const SIDE_W: f32 = 190.0;
const SIDE_RAIL_W: f32 = 28.0;
const SUB_ROW_H: f32 = 28.0;

/// Copy/paste of a fixture look (from the right-click menu or shortcuts).
enum LookAction {
    Copy(FixtureId),
    Paste(LookPart, BTreeSet<FixtureId>),
}

enum GroupAction {
    Select(BTreeSet<FixtureId>),
    /// List the subgroups of this group in the sidebar.
    Open(Option<GroupId>),
    New,
    Rename(GroupId),
    SetName(GroupId, String),
    AddSelection(GroupId),
    Delete(GroupId),
}

enum SubAction {
    New,
    Rename(SubGroupId),
    SetName(SubGroupId, String),
    AddSelection(SubGroupId),
    ReplaceWithSelection(SubGroupId),
    Delete(SubGroupId),
}

impl View for StageView {
    fn ui(&mut self, ui: &mut egui::Ui, cx: &mut ViewCtx<'_>) {
        let mut actions = Vec::new();
        // Group bar on the left, the FX, room and tracking buttons on the
        // right (tracking outermost)
        let full = ui.available_rect_before_wrap();
        const STEP: f32 = 28.0 + theme::SP_S;
        let has_room = super::room_plan::available(cx.engine.show());
        let buttons_w = if has_room { 3.0 * STEP } else { 2.0 * STEP } + theme::SP_XS;
        let mut bar = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(full.with_max_x(full.right() - buttons_w - theme::SP_S))
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        self.group_bar(&mut bar, cx.engine, cx.state, &mut actions);
        let bar_h = bar.min_rect().height().max(28.0);
        let track_rect = egui::Rect::from_min_size(
            egui::pos2(full.right() - 28.0, full.top()),
            Vec2::new(28.0, 28.0),
        );
        let mut fx_rect = track_rect.translate(Vec2::new(-STEP, 0.0));
        if has_room {
            self.room_button(ui, fx_rect, cx);
            fx_rect = fx_rect.translate(Vec2::new(-STEP, 0.0));
        }
        fx_button(ui, fx_rect, cx.engine, cx.state);
        let following = cx.engine.show().trackers.iter().any(|t| t.active);
        let r = ui
            .place(
                track_rect,
                IconButton::new(Icon::Center)
                    .size(28.0)
                    .active(self.tracking || following),
            )
            .on_hover_text(t("Live tracking: moving heads follow points"));
        let mapped = crate::mapping::button(ui, &r, "stage/tracking", self.tracking, || {
            (t("Stage").to_string(), t("Live tracking").to_string())
        });
        if r.clicked() || mapped {
            self.tracking = !self.tracking;
        }
        ui.allocate_exact_size(Vec2::new(full.width(), bar_h), Sense::hover());
        self.apply(cx.engine, cx.state, actions);
        ui.add_space(theme::SP_S);
        if self.tracking {
            self.tracking_view.ui(ui, cx.engine, cx.state);
            return;
        }
        // the open group may have been deleted (also by undo)
        if let Some(g) = self.open_group {
            if !cx.engine.show().groups.iter().any(|x| x.id == g) {
                self.open_group = None;
            }
        }
        // subgroup sidebar on the right: EDIT/BLIND, in LIVE by setting
        let full = ui.available_rect_before_wrap();
        let side = cx.state.programmer_mode.is_edit() || cx.state.subgroups_in_live;
        let side_w = match (side, cx.state.subgroups_hidden) {
            (false, _) => 0.0,
            (true, true) => SIDE_RAIL_W,
            (true, false) => SIDE_W.min(full.width() * 0.5),
        };
        if side_w > 0.0 {
            let rect = full.with_min_x(full.right() - side_w);
            ui.painter().vline(
                rect.left(),
                rect.y_range(),
                Stroke::new(1.0, theme::border()),
            );
            let mut sui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(rect.with_min_x(rect.left() + 1.0))
                    .layout(egui::Layout::top_down(egui::Align::Min)),
            );
            sui.set_clip_rect(rect);
            self.subgroup_bar(&mut sui, cx.engine, cx.state);
        }
        let mut plan = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(full.with_max_x(full.right() - side_w - theme::SP_XS))
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        self.plan(&mut plan, cx);
        ui.advance_cursor_after_rect(full);
    }
}

impl StageView {
    /// Switches between the stage plan and the room. From LIVE TRACKING it
    /// always leads to the room.
    fn room_button(&mut self, ui: &mut egui::Ui, rect: egui::Rect, cx: &mut ViewCtx<'_>) {
        let on = cx.state.stage_room && !self.tracking;
        let r = ui.place(rect, IconButton::new(Icon::Cube).size(28.0).active(on));
        let r = if on && mapping_target(cx.engine, cx.state).is_some() {
            r.on_hover_text(t(
                "The zone of a mapping belongs to the stage plan, so it is shown while the effect is selected",
            ))
        } else {
            r.on_hover_text(t("Room: fixtures at their place in the 3D view"))
        };
        let mapped = crate::mapping::button(ui, &r, "stage/room", on, || {
            (t("Stage").to_string(), t("Room").to_string())
        });
        if r.clicked() || mapped {
            cx.state.stage_room = !on;
            self.tracking = false;
        }
    }

    /// The stage plan with the fixtures (select, menus, mapping handles).
    fn plan(&mut self, ui: &mut egui::Ui, cx: &mut ViewCtx<'_>) {
        let show = cx.engine.show();
        let order = cx.state.selection_order.clone();
        // clicked mapping: image below the fixtures, frame on top
        let mapping = mapping_target(cx.engine, cx.state);
        let cycles = mapping
            .as_ref()
            .map_or(0.0, |(sc, _, _)| cx.engine.fx_cycles(*sc));
        // the zone of a mapping lies in the stage plan
        let room = (cx.state.stage_room && mapping.is_none() && super::room_plan::available(show))
            .then(|| super::room_plan::RoomPlan::new(show, ui.available_rect_before_wrap()));
        let underlay = |p: &egui::Painter, cam: crate::ui::widgets::stage_canvas::Camera| {
            if let Some((_, _, m)) = &mapping {
                paint_mapping(p, cam, m, cycles);
            }
            if let Some(room) = &room {
                room.map.paint_venue(p, show);
            }
        };
        let canvas = StageCanvas {
            show,
            frame: cx.frame,
            mode: CanvasMode::Select,
            snap: None,
            show_grid: false,
            auto_fit: true,
            order: &order,
            underlay: Some(&underlay),
            live: Some(cx.engine.live()),
            places: room.as_ref().map(|r| &r.places),
        };
        let mut action = None;
        let clip = cx.state.layout_clipboard.is_some();
        let has_fx_clip = !cx.state.fixture_clipboard.is_empty();
        let locked = cx.state.locked;
        let area = ui.available_rect_before_wrap();
        let blind = cx.state.programmer_mode == crate::state::ProgrammerMode::Blind;
        // Fixtures with live values (for “Reset live values”)
        let live_fixtures: BTreeSet<FixtureId> =
            cx.engine.live().keys().map(|c| c.fixture).collect();
        let mut clear_live: Option<BTreeSet<FixtureId>> = None;
        let mut look_action: Option<LookAction> = None;
        let look_source = cx.state.look_clipboard.as_ref().map(|l| l.source.clone());
        // No moves happen in selection mode.
        let _ = canvas.show(
            ui,
            &mut self.interaction,
            &mut cx.state.selected,
            &mut |ui, target, sel| {
                // Target: the selection if the fixture belongs to it, otherwise just the
                // fixture
                let ids: BTreeSet<FixtureId> = match target {
                    Some(t) if !sel.contains(&t) => [t].into(),
                    _ => sel.clone(),
                };
                let affected: BTreeSet<FixtureId> =
                    ids.intersection(&live_fixtures).copied().collect();
                if !affected.is_empty() {
                    menu::begin(ui);
                    if menu::item(ui, MenuItem::new(t("Reset live values")).icon(Icon::Undo)) {
                        clear_live = Some(affected);
                    }
                    menu::separator(ui);
                }
                if locked {
                    ui.label(t("Interface is locked"));
                    return;
                }
                let place = if room.is_some() {
                    MenuPlace::Room
                } else {
                    MenuPlace::Stage
                };
                if let Some(a) = fixture_menu::menu(ui, show, sel, target, place, clip, has_fx_clip)
                {
                    action = Some(a);
                }
                menu::separator(ui);
                // Copy / paste the look (color, intensity, position)
                if menu::item(
                    ui,
                    MenuItem::new(t("Copy look"))
                        .icon(Icon::Copy)
                        .shortcut("Ctrl+Shift+C")
                        .enabled(target.is_some()),
                ) {
                    if let Some(t) = target {
                        look_action = Some(LookAction::Copy(t));
                    }
                }
                let paste_label = match &look_source {
                    Some(src) => tr!("Paste look from {name}", name = src),
                    None => t("Paste look").to_string(),
                };
                menu::sub(
                    ui,
                    MenuItem::new(&paste_label)
                        .icon(Icon::Paste)
                        .enabled(look_source.is_some() && !ids.is_empty()),
                    |ui| {
                        menu::begin(ui);
                        for part in LookPart::ALL {
                            let mut item = MenuItem::new(part_label(part));
                            if part == LookPart::All {
                                item = item.shortcut("Ctrl+Shift+V");
                            }
                            if menu::item(ui, item) {
                                look_action = Some(LookAction::Paste(part, ids.clone()));
                            }
                        }
                    },
                );
                menu::separator(ui);
                if menu::item(
                    ui,
                    MenuItem::new(t("Add to touch surface")).icon(Icon::Touch),
                ) {
                    for id in &ids {
                        crate::mapping::touch_pick_control(
                            ui.ctx(),
                            dmxcraft_core::mapping::Control::Fixture { id: *id },
                        );
                    }
                }
            },
        );
        if blind {
            // Hint: the stage shows the edit, not the output
            ui.painter().text(
                area.right_bottom() - Vec2::new(14.0, 10.0),
                egui::Align2::RIGHT_BOTTOM,
                t("BLIND"),
                egui::FontId::new(22.0, egui::FontFamily::Name(theme::HEADING_FAMILY.into())),
                theme::DANGER,
            );
        }
        // Fixtures in the plan: mappable (toggle selection or a single channel)
        if let Some((rect, cam)) = self.interaction.view {
            let show = cx.engine.show();
            for f in &show.fixtures {
                let placed = room.as_ref().and_then(|r| r.places.at.get(&f.id));
                let (r, deg) = placed.copied().unwrap_or_else(|| {
                    let c =
                        cam.to_screen(crate::ui::widgets::stage_canvas::fixture_pos(show, f.id));
                    let r =
                        crate::ui::widgets::stage_canvas::fixture_rect(show, f.id, c, cam.zoom());
                    (r, show.plan_rotation(f.id))
                });
                if rect.contains_rect(r) {
                    crate::mapping::target_rotated(
                        ui,
                        r,
                        deg,
                        dmxcraft_core::mapping::Control::Fixture { id: f.id },
                    );
                }
            }
        }
        if let Some(ids) = clear_live {
            let chans: Vec<_> = cx
                .engine
                .live()
                .keys()
                .filter(|c| ids.contains(&c.fixture))
                .copied()
                .collect();
            for c in chans {
                cx.engine.clear_live_channel(c);
            }
        }
        if let Some(a) = action {
            fixture_menu::apply(cx.engine, cx.state, a);
        }
        // Ctrl+Shift+C / Ctrl+Shift+V on the stage: copy from / paste onto the selection
        if !locked && ui.rect_contains_pointer(area) && !ui.ctx().egui_wants_keyboard_input() {
            let (copy, paste) = ui.input(|i| {
                let combo = i.modifiers.command && i.modifiers.shift;
                let ev = |key: egui::Key, f: fn(&egui::Event) -> bool| {
                    combo && (i.key_pressed(key) || i.events.iter().any(f))
                };
                (
                    ev(egui::Key::C, |e| matches!(e, egui::Event::Copy)),
                    ev(egui::Key::V, |e| matches!(e, egui::Event::Paste(_))),
                )
            });
            let sel = &cx.state.selected;
            if copy {
                // the first selected fixture (in selection order)
                let first = cx
                    .state
                    .selection_order
                    .iter()
                    .find(|id| sel.contains(id))
                    .or_else(|| sel.iter().next())
                    .copied();
                if let Some(id) = first {
                    look_action = Some(LookAction::Copy(id));
                }
            } else if paste && !sel.is_empty() {
                look_action = Some(LookAction::Paste(LookPart::All, sel.clone()));
            }
        }
        match look_action {
            Some(LookAction::Copy(id)) => copy_look(cx, id),
            Some(LookAction::Paste(part, ids)) => paste_look(cx, part, &ids),
            None => {}
        }
        if let (Some((scene, fx, mut m)), Some((rect, cam))) = (mapping, self.interaction.view) {
            if !locked && mapping_handles(ui, rect, cam, &mut m) {
                if let Some(f) = cx
                    .engine
                    .show_mut()
                    .scene_mut(scene)
                    .and_then(|s| s.effects.iter_mut().find(|f| f.id == fx))
                {
                    f.mapping = Some(m);
                }
            }
            ui.ctx().request_repaint();
        }
    }
}

/// Clicked MAPPINGS/COLOR MAPPINGS (scene, effect, settings).
fn mapping_target(
    e: &Engine,
    st: &AppState,
) -> Option<(
    dmxcraft_core::SceneId,
    u32,
    dmxcraft_core::fx::mapping::MappingFx,
)> {
    let (scene, fx) = st.fx_target?;
    let f = e.show().scene(scene)?.effects.iter().find(|f| f.id == fx)?;
    Some((scene, fx, f.mapping.clone()?))
}

/// Image of the mapping as a softly colored grid in the rectangle.
fn paint_mapping(
    p: &egui::Painter,
    cam: crate::ui::widgets::stage_canvas::Camera,
    m: &dmxcraft_core::fx::mapping::MappingFx,
    cycles: f64,
) {
    const N: u32 = 28;
    let mut mesh = egui::epaint::Mesh::default();
    for yi in 0..=N {
        for xi in 0..=N {
            let l = [
                xi as f32 / N as f32 * 2.0 - 1.0,
                yi as f32 / N as f32 * 2.0 - 1.0,
            ];
            let c = m.color_at(l, cycles);
            let col = Color32::from_rgba_unmultiplied(
                (c[0] * 255.0) as u8,
                (c[1] * 255.0) as u8,
                (c[2] * 255.0) as u8,
                200,
            );
            mesh.colored_vertex(cam.to_screen(m.to_plan(l)), col);
        }
    }
    for yi in 0..N {
        for xi in 0..N {
            let i = yi * (N + 1) + xi;
            mesh.add_triangle(i, i + 1, i + N + 1);
            mesh.add_triangle(i + 1, i + N + 2, i + N + 1);
        }
    }
    p.add(egui::Shape::mesh(mesh));
}

/// Frame of the mapping on the stage: dragging the area moves it, sides and
/// corners scale (the opposite one stays, with Ctrl the center does), the
/// handle at the top rotates. `true` if something changed.
fn mapping_handles(
    ui: &mut egui::Ui,
    area: egui::Rect,
    cam: crate::ui::widgets::stage_canvas::Camera,
    m: &mut dmxcraft_core::fx::mapping::MappingFx,
) -> bool {
    let before = m.clone();
    let id = egui::Id::unique("mapping_handles");
    let p = ui.painter_at(area);
    let corners =
        [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].map(|c| cam.to_screen(m.to_plan(c)));
    for i in 0..4 {
        p.add(egui::Shape::dashed_line(
            &[corners[i], corners[(i + 1) % 4]],
            Stroke::new(1.5, theme::handle()),
            5.0,
            4.0,
        ));
    }
    // Area: move (as a polygon hull the enclosing rectangle is not enough when
    // rotated – hit test in local coordinates)
    let body = egui::Rect::from_points(&corners);
    let r = ui.interact(body, id.with("body"), Sense::drag());
    let inside = r
        .interact_pointer_pos()
        .or(r.hover_pos())
        .is_some_and(|q| m.local(cam.to_world(q)).is_some());
    if r.dragged() && inside {
        let d = r.drag_delta() / cam.scale();
        m.center = [m.center[0] + d.x, m.center[1] + d.y];
    }
    if inside && (r.hovered() || r.dragged()) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    }
    // Sides and corners: size
    let symmetric = ui.input(|i| i.modifiers.command);
    const HANDLES: [[i8; 2]; 8] = [
        [0, -1],
        [1, 0],
        [0, 1],
        [-1, 0],
        [-1, -1],
        [1, -1],
        [1, 1],
        [-1, 1],
    ];
    for handle in HANDLES {
        let local = handle.map(f32::from);
        let c = cam.to_screen(m.to_plan(local));
        let r = ui
            .interact(
                egui::Rect::from_center_size(c, Vec2::splat(14.0)),
                id.with(("size", handle)),
                Sense::drag(),
            )
            .on_hover_text(tr!(
                "Drag to scale – with {key} both sides at once",
                key = crate::titlebar::keys::modifier()
            ));
        if r.dragged() {
            if let Some(q) = r.interact_pointer_pos() {
                m.drag_side(handle, cam.to_world(q), symmetric);
            }
        }
        let hot = r.hovered() || r.dragged();
        let c = cam.to_screen(m.to_plan(local));
        p.rect_filled(
            egui::Rect::from_center_size(c, Vec2::splat(8.0)),
            1.0,
            if hot {
                theme::accent()
            } else {
                theme::handle()
            },
        );
    }
    // Rotation handle above the top edge
    let top = cam.to_screen(m.to_plan([0.0, -1.0]));
    let dir = (top - cam.to_screen(m.center)).normalized();
    // outside the area: put the handle inside
    let knob = if area.shrink(8.0).contains(top + dir * 22.0) {
        top + dir * 22.0
    } else {
        top - dir * 22.0
    };
    p.line_segment([top, knob], Stroke::new(1.0, theme::handle()));
    let r = ui.interact(
        egui::Rect::from_center_size(knob, Vec2::splat(16.0)),
        id.with("rotate"),
        Sense::drag(),
    );
    if r.dragged() {
        if let Some(q) = r.interact_pointer_pos() {
            let w = cam.to_world(q);
            let a = (w[1] - m.center[1]).atan2(w[0] - m.center[0]).to_degrees() + 90.0;
            m.rotation = (a / 5.0).round() * 5.0;
        }
    }
    let hot = r.hovered() || r.dragged();
    p.circle_filled(
        knob,
        5.0,
        if hot {
            theme::accent()
        } else {
            theme::handle()
        },
    );
    *m != before
}

impl StageView {
    fn group_bar(
        &mut self,
        ui: &mut egui::Ui,
        e: &Engine,
        st: &AppState,
        actions: &mut Vec<GroupAction>,
    ) {
        let show = e.show();
        let locked = st.locked;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing.x = theme::SP_S;
            ui.label(theme::heading_text(t("Groups")));
            ui.label(egui::RichText::new("|").color(theme::text_faint()));
            let all: BTreeSet<FixtureId> = show.all_fixtures().map(|f| f.id).collect();
            let pill = PillResult::show(ui, None, t("All"), &all, &st.selected);
            if pill.resp.clicked() {
                actions.push(GroupAction::Open(None));
            }
            if let Some(a) = pill.action {
                actions.push(a);
            }
            for g in &show.groups {
                let set: BTreeSet<FixtureId> = g.fixtures.iter().copied().collect();
                if let Some((_, text)) = self.rename.as_mut().filter(|(id, _)| *id == g.id) {
                    let r = ui.add(text_field(text).desired_width(140.0));
                    if std::mem::take(&mut self.rename_focus) {
                        r.request_focus();
                        select_all(ui.ctx(), r.id, text);
                    }
                    let (enter, esc) = ui.input(|i| {
                        (
                            i.key_pressed(egui::Key::Enter),
                            i.key_pressed(egui::Key::Escape),
                        )
                    });
                    if esc {
                        self.rename = None;
                    } else if enter || r.lost_focus() {
                        let name = text.trim().to_string();
                        self.rename = None;
                        if !name.is_empty() {
                            actions.push(GroupAction::SetName(g.id, name));
                        }
                    }
                    continue;
                }
                let pill = PillResult::show(ui, Some(g.id), &g.name, &set, &st.selected);
                if pill.resp.clicked() {
                    actions.push(GroupAction::Open(Some(g.id)));
                }
                if let Some(a) = pill.action {
                    actions.push(a);
                }
                if locked {
                    continue;
                }
                if pill.resp.double_clicked() {
                    actions.push(GroupAction::Rename(g.id));
                }
                let some = !st.selected.is_empty();
                let id = g.id;
                menu::context(&pill.resp, |ui| {
                    menu::begin(ui);
                    menu::title(ui, &g.name);
                    if menu::item(ui, MenuItem::new(t("Rename")).icon(Icon::Edit)) {
                        actions.push(GroupAction::Rename(id));
                    }
                    if menu::item(
                        ui,
                        MenuItem::new(t("Add selected fixtures"))
                            .icon(Icon::Plus)
                            .enabled(some),
                    ) {
                        actions.push(GroupAction::AddSelection(id));
                    }
                    menu::separator(ui);
                    if menu::item(ui, MenuItem::new(t("Delete")).icon(Icon::Trash).danger()) {
                        actions.push(GroupAction::Delete(id));
                    }
                });
            }
            if !locked {
                let some = !st.selected.is_empty();
                let r = ui
                    .add_enabled(some, IconButton::new(Icon::Plus).flat())
                    .on_hover_text(t("New group from selection"))
                    .on_disabled_hover_text(t("Select fixtures first"));
                if r.clicked() {
                    actions.push(GroupAction::New);
                }
            }
        });
    }

    fn apply(&mut self, e: &mut Engine, st: &mut AppState, actions: Vec<GroupAction>) {
        for a in actions {
            match a {
                GroupAction::Select(set) => st.selected = set,
                GroupAction::Open(g) => self.open_group = g,
                GroupAction::New => {
                    let name = tr!("Group {n}", n = e.show().groups.len() + 1);
                    let ids = st.selected.iter().copied().collect();
                    let id = e.show_mut().add_group(name.clone(), ids);
                    self.rename = Some((id, name));
                    self.rename_focus = true;
                }
                GroupAction::Rename(id) => {
                    if let Some(g) = e.show().groups.iter().find(|g| g.id == id) {
                        self.rename = Some((id, g.name.clone()));
                        self.rename_focus = true;
                    }
                }
                GroupAction::SetName(id, name) => {
                    if let Some(g) = e.show_mut().groups.iter_mut().find(|g| g.id == id) {
                        g.name = name;
                    }
                }
                GroupAction::AddSelection(id) => {
                    if let Some(g) = e.show_mut().groups.iter_mut().find(|g| g.id == id) {
                        for f in &st.selected {
                            if !g.fixtures.contains(f) {
                                g.fixtures.push(*f);
                            }
                        }
                    }
                }
                GroupAction::Delete(id) => e.show_mut().remove_group(id),
            }
        }
    }
}

impl StageView {
    /// Sidebar with the subgroups of the open group, or its narrow rail
    /// while collapsed.
    fn subgroup_bar(&mut self, ui: &mut egui::Ui, e: &mut Engine, st: &mut AppState) {
        let full = ui.max_rect();
        let head = egui::Rect::from_min_size(full.min, Vec2::new(full.width(), SUB_ROW_H));
        if st.subgroups_hidden {
            let r = ui
                .place(
                    head,
                    IconButton::new(Icon::ChevronLeft).size(SUB_ROW_H).flat(),
                )
                .on_hover_text(t("Show subgroups"));
            if r.clicked() {
                st.subgroups_hidden = false;
            }
            return;
        }
        let mut actions = Vec::new();
        let locked = st.locked;
        let show = e.show();
        let title = match self.open_group {
            Some(id) => show
                .groups
                .iter()
                .find(|g| g.id == id)
                .map_or(t("All"), |g| g.name.as_str()),
            None => t("All"),
        };
        // Header: name of the open group, button to collapse
        let hide = egui::Rect::from_min_size(
            egui::pos2(head.right() - SUB_ROW_H, head.top()),
            Vec2::splat(SUB_ROW_H),
        );
        let label = head
            .with_min_x(head.left() + theme::SP_S)
            .with_max_x(hide.left() - theme::SP_XS);
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(label)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
            |ui| {
                ui.add(
                    egui::Label::new(theme::heading_text(title))
                        .truncate()
                        .selectable(false),
                );
            },
        );
        let r = ui
            .place(
                hide,
                IconButton::new(Icon::ChevronRight).size(SUB_ROW_H).flat(),
            )
            .on_hover_text(t("Hide subgroups"));
        if r.clicked() {
            st.subgroups_hidden = true;
        }
        // Footer: + saves the selection as a new subgroup
        let foot = egui::Rect::from_min_max(
            egui::pos2(full.left(), full.bottom() - SUB_ROW_H - theme::SP_XS),
            full.right_bottom(),
        );
        if !locked {
            let plus = egui::Rect::from_min_size(
                egui::pos2(foot.right() - SUB_ROW_H - theme::SP_XS, foot.top()),
                Vec2::splat(SUB_ROW_H),
            );
            let r = ui
                .place(
                    plus,
                    IconButton::new(Icon::Plus)
                        .size(SUB_ROW_H)
                        .flat()
                        .enabled(!st.selected.is_empty()),
                )
                .on_hover_text(t("New subgroup from selection"))
                .on_disabled_hover_text(t("Select fixtures first"));
            if r.clicked() && !st.selected.is_empty() {
                actions.push(SubAction::New);
            }
        }
        // The list (scrolls when long)
        let list = egui::Rect::from_min_max(
            egui::pos2(full.left() + theme::SP_XS, head.bottom() + theme::SP_XS),
            egui::pos2(full.right() - theme::SP_XS, foot.top() - theme::SP_XS),
        );
        let mut lui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(list)
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        let mut select = None;
        egui::ScrollArea::vertical()
            .id_salt("stage_subgroups")
            .auto_shrink(false)
            .show(&mut lui, |ui| {
                ui.spacing_mut().item_spacing.y = theme::SP_XS;
                for g in show.subgroups_of(self.open_group) {
                    let size = Vec2::new(ui.available_width(), SUB_ROW_H);
                    if let Some((_, text)) = self.sub_rename.as_mut().filter(|(id, _)| *id == g.id)
                    {
                        let r = ui.add_sized(size, text_field(text));
                        if std::mem::take(&mut self.rename_focus) {
                            r.request_focus();
                            select_all(ui.ctx(), r.id, text);
                        }
                        let (enter, esc) = ui.input(|i| {
                            (
                                i.key_pressed(egui::Key::Enter),
                                i.key_pressed(egui::Key::Escape),
                            )
                        });
                        if esc {
                            self.sub_rename = None;
                        } else if enter || r.lost_focus() {
                            let name = text.trim().to_string();
                            self.sub_rename = None;
                            if !name.is_empty() {
                                actions.push(SubAction::SetName(g.id, name));
                            }
                        }
                        continue;
                    }
                    let set: BTreeSet<FixtureId> = g.fixtures.iter().copied().collect();
                    let resp = subgroup_row(ui, size, &g.name, &set, &st.selected);
                    if resp.clicked() {
                        let mods = ui.input(|i| i.modifiers);
                        select = Some(click_selection(&set, &st.selected, mods));
                    }
                    if locked {
                        continue;
                    }
                    if resp.double_clicked() {
                        actions.push(SubAction::Rename(g.id));
                    }
                    let some = !st.selected.is_empty();
                    let id = g.id;
                    menu::context(&resp, |ui| {
                        menu::begin(ui);
                        menu::title(ui, &g.name);
                        if menu::item(ui, MenuItem::new(t("Rename")).icon(Icon::Edit)) {
                            actions.push(SubAction::Rename(id));
                        }
                        if menu::item(
                            ui,
                            MenuItem::new(t("Add selected fixtures"))
                                .icon(Icon::Plus)
                                .enabled(some),
                        ) {
                            actions.push(SubAction::AddSelection(id));
                        }
                        if menu::item(
                            ui,
                            MenuItem::new(t("Replace with selected fixtures"))
                                .icon(Icon::Reset)
                                .enabled(some),
                        ) {
                            actions.push(SubAction::ReplaceWithSelection(id));
                        }
                        menu::separator(ui);
                        if menu::item(ui, MenuItem::new(t("Delete")).icon(Icon::Trash).danger()) {
                            actions.push(SubAction::Delete(id));
                        }
                    });
                }
            });
        if let Some(set) = select {
            st.selected = set;
        }
        self.apply_sub(e, st, actions);
    }

    fn apply_sub(&mut self, e: &mut Engine, st: &AppState, actions: Vec<SubAction>) {
        // the selection in click order (as the effects use it)
        let selection = || {
            let mut ids: Vec<FixtureId> = st
                .selection_order
                .iter()
                .filter(|f| st.selected.contains(f))
                .copied()
                .collect();
            for f in &st.selected {
                if !ids.contains(f) {
                    ids.push(*f);
                }
            }
            ids
        };
        for a in actions {
            match a {
                SubAction::New => {
                    let n = e.show().subgroups_of(self.open_group).count() + 1;
                    let name = tr!("Subgroup {n}", n = n);
                    let id = e
                        .show_mut()
                        .add_subgroup(self.open_group, name.clone(), selection());
                    self.sub_rename = Some((id, name));
                    self.rename_focus = true;
                }
                SubAction::Rename(id) => {
                    if let Some(g) = e.show().subgroups.iter().find(|g| g.id == id) {
                        self.sub_rename = Some((id, g.name.clone()));
                        self.rename_focus = true;
                    }
                }
                SubAction::SetName(id, name) => {
                    if let Some(g) = e.show_mut().subgroups.iter_mut().find(|g| g.id == id) {
                        g.name = name;
                    }
                }
                SubAction::AddSelection(id) => {
                    let ids = selection();
                    if let Some(g) = e.show_mut().subgroups.iter_mut().find(|g| g.id == id) {
                        for f in ids {
                            if !g.fixtures.contains(&f) {
                                g.fixtures.push(f);
                            }
                        }
                    }
                }
                SubAction::ReplaceWithSelection(id) => {
                    let ids = selection();
                    if let Some(g) = e.show_mut().subgroups.iter_mut().find(|g| g.id == id) {
                        g.fixtures = ids;
                    }
                }
                SubAction::Delete(id) => e.show_mut().remove_subgroup(id),
            }
        }
    }
}

/// A subgroup in the sidebar: name, number of fixtures on the right. Fully
/// selected = filled, partially selected = colored border (like the pills).
fn subgroup_row(
    ui: &mut egui::Ui,
    size: Vec2,
    name: &str,
    set: &BTreeSet<FixtureId>,
    selected: &BTreeSet<FixtureId>,
) -> egui::Response {
    let hit = set.iter().filter(|f| selected.contains(f)).count();
    let full = !set.is_empty() && hit == set.len();
    let partial = hit > 0 && !full;
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    let p = ui.painter();
    let accent = theme::accent();
    let fill = if full {
        theme::accent_dim()
    } else if resp.hovered() {
        theme::raised_hover()
    } else {
        theme::raised()
    };
    p.rect_filled(rect, theme::R_S, fill);
    let stroke = if full {
        Stroke::new(1.0, accent)
    } else if partial {
        Stroke::new(1.0, accent.gamma_multiply(0.6))
    } else {
        Stroke::new(1.0, theme::border())
    };
    p.rect_stroke(rect, theme::R_S, stroke, StrokeKind::Inside);
    let count = if partial {
        format!("{hit}/{}", set.len())
    } else {
        set.len().to_string()
    };
    let count = p.layout_no_wrap(
        count,
        theme::caption(),
        if full {
            theme::text()
        } else {
            theme::text_faint()
        },
    );
    let count_x = rect.right() - theme::SP_S - count.size().x;
    p.galley(
        egui::pos2(count_x, rect.center().y - count.size().y * 0.5),
        count,
        theme::text(),
    );
    let mut job = egui::text::LayoutJob::simple_singleline(
        name.to_string(),
        theme::body(),
        if full || partial {
            theme::text()
        } else {
            theme::text_dim()
        },
    );
    job.wrap = egui::text::TextWrapping::truncate_at_width(
        (count_x - theme::SP_S - rect.left() - theme::SP_S).max(0.0),
    );
    let label = p.layout_job(job);
    p.galley(
        egui::pos2(
            rect.left() + theme::SP_S,
            rect.center().y - label.size().y * 0.5,
        ),
        label,
        theme::text(),
    );
    resp.on_hover_text(name)
}

/// FX button: takes over the current fixture selection into the last
/// clicked effect. Only visible while an effect is selected. Gray while the
/// selection matches the effect's fixtures; red when it differs.
fn fx_button(ui: &mut egui::Ui, rect: egui::Rect, e: &mut Engine, st: &mut AppState) {
    let target = st.fx_target.filter(|(scene, fx)| {
        e.show()
            .scene(*scene)
            .is_some_and(|s| s.effects.iter().any(|f| f.id == *fx))
    });
    // no button without a clicked effect
    if target.is_none() {
        return;
    }
    let current: Option<Vec<FixtureId>> = target.and_then(|(scene, fx)| {
        e.show()
            .scene(scene)?
            .effects
            .iter()
            .find(|f| f.id == fx)
            .map(|f| f.fixtures.clone())
    });
    // different fixtures or a different order
    let pending = !st.locked
        && !st.selected.is_empty()
        && current.as_ref().is_some_and(|c| *c != st.selection_order);
    // red background as soon as the selection differs from the effect
    let btn = IconButton::new(Icon::Fx)
        .size(28.0)
        .enabled(pending)
        .active(pending)
        .tint(theme::DANGER);
    let r = ui
        .place(rect, btn)
        .on_hover_text(t("Update the effect with the current selection"))
        .on_disabled_hover_text(t("Click an effect, then change the fixtures"));
    let mapped = crate::mapping::button(ui, &r, "stage/fx_update", pending, || {
        (
            t("Stage").to_string(),
            t("Update the effect with the current selection").to_string(),
        )
    });
    if (r.clicked() || mapped) && pending {
        if let Some((scene, fx)) = target {
            let ids = st.selection_order.clone();
            if let Some(f) = e
                .show_mut()
                .scene_mut(scene)
                .and_then(|s| s.effects.iter_mut().find(|f| f.id == fx))
            {
                f.fixtures = ids;
            }
        }
    }
}

struct PillResult {
    resp: egui::Response,
    action: Option<GroupAction>,
}

impl PillResult {
    /// Group pill: name and number of fixtures. Fully selected = filled,
    /// partially selected = colored border.
    fn show(
        ui: &mut egui::Ui,
        group: Option<GroupId>,
        label: &str,
        set: &BTreeSet<FixtureId>,
        selected: &BTreeSet<FixtureId>,
    ) -> Self {
        let hit = set.iter().filter(|f| selected.contains(f)).count();
        let full = !set.is_empty() && hit == set.len();
        let partial = hit > 0 && !full;

        let font = theme::body();
        let count = set.len().to_string();
        let name_w = ui
            .painter()
            .layout_no_wrap(label.to_string(), font.clone(), Color32::WHITE)
            .size()
            .x;
        let count_w = ui
            .painter()
            .layout_no_wrap(count.clone(), theme::caption(), Color32::WHITE)
            .size()
            .x
            .max(10.0)
            + 10.0;
        let h = 28.0;
        let w = theme::SP_M + name_w + theme::SP_S + count_w + 4.0;
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
        let p = ui.painter();
        let r = h * 0.5;
        let accent = theme::accent();
        let fill = if full {
            theme::accent_dim()
        } else if resp.hovered() {
            theme::raised_hover()
        } else {
            theme::raised()
        };
        p.rect_filled(rect, r, fill);
        let stroke = if full {
            Stroke::new(1.0, accent)
        } else if partial {
            Stroke::new(1.0, accent.gamma_multiply(0.6))
        } else {
            Stroke::new(1.0, theme::border())
        };
        p.rect_stroke(rect, r, stroke, StrokeKind::Inside);
        p.text(
            egui::pos2(rect.left() + theme::SP_M, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            font,
            if full || partial {
                theme::text()
            } else {
                theme::text_dim()
            },
        );
        // Count as a small badge on the right
        let badge = egui::Rect::from_center_size(
            egui::pos2(rect.right() - 4.0 - count_w * 0.5, rect.center().y),
            Vec2::new(count_w, 18.0),
        );
        p.rect_filled(
            badge,
            9.0,
            if full {
                accent.gamma_multiply(0.35)
            } else {
                theme::bg()
            },
        );
        p.text(
            badge.center(),
            egui::Align2::CENTER_CENTER,
            if partial {
                format!("{hit}/{count}")
            } else {
                count
            },
            theme::caption(),
            if full {
                theme::text()
            } else {
                theme::text_faint()
            },
        );

        let mut action = None;
        crate::mapping::target(
            ui,
            resp.rect,
            dmxcraft_core::mapping::Control::Group { id: group },
        );
        if resp.clicked() {
            let mods = ui.input(|i| i.modifiers);
            action = Some(GroupAction::Select(click_selection(set, selected, mods)));
        }
        Self { resp, action }
    }
}

/// Selection after a click on a group or subgroup: exactly its fixtures
/// (clicking again clears), Ctrl/Shift adds or removes them.
fn click_selection(
    set: &BTreeSet<FixtureId>,
    selected: &BTreeSet<FixtureId>,
    mods: egui::Modifiers,
) -> BTreeSet<FixtureId> {
    let full = !set.is_empty() && set.is_subset(selected);
    if mods.command || mods.shift {
        if full {
            selected.difference(set).copied().collect()
        } else {
            selected.union(set).copied().collect()
        }
    } else if full && selected.len() == set.len() {
        BTreeSet::new()
    } else {
        set.clone()
    }
}

fn part_label(p: LookPart) -> &'static str {
    match p {
        LookPart::All => t("Everything"),
        LookPart::Color => t("Color"),
        LookPart::Intensity => t("Intensity"),
        LookPart::Position => t("Position"),
    }
}

/// Remember the current look of a fixture (programmer/live value, otherwise
/// what is output right now).
fn copy_look(cx: &mut ViewCtx<'_>, id: FixtureId) {
    let e = &*cx.engine;
    let show = e.show();
    let Some((f, ty)) = show.fixture(id).and_then(|f| Some((f, show.type_of(f)?))) else {
        return;
    };
    let layer = crate::views::quick::Layer::of(cx.state.programmer_mode);
    let value = |i: u16| {
        let ch = ChannelRef {
            fixture: id,
            channel: i,
        };
        layer
            .get(e, ch)
            .or_else(|| e.output_value(cx.frame, ch))
            .unwrap_or_else(|| ty.channels[usize::from(i)].default)
    };
    let virtual_dimmer = show
        .virtual_dimmer(id)
        .map(|ch| layer.get(e, ch).unwrap_or(255));
    let look = Look::capture(f.name.clone(), ty, value, virtual_dimmer);
    cx.state.info(tr!("Look of {name} copied", name = f.name));
    cx.state.look_clipboard = Some(look);
}

/// Apply the copied look to fixtures, translated to their type.
fn paste_look(cx: &mut ViewCtx<'_>, part: LookPart, ids: &BTreeSet<FixtureId>) {
    let Some(look) = cx.state.look_clipboard.clone() else {
        return;
    };
    let layer = crate::views::quick::Layer::of(cx.state.programmer_mode);
    let mut n = 0;
    for id in ids {
        let show = cx.engine.show();
        let Some(ty) = show.fixture(*id).and_then(|f| show.type_of(f)).cloned() else {
            continue;
        };
        let values = look.apply(&ty, part);
        if values.is_empty() {
            continue;
        }
        n += 1;
        for (target, v) in values {
            let ch = match target {
                LookTarget::Channel(c) => ChannelRef {
                    fixture: *id,
                    channel: c,
                },
                LookTarget::VirtualDimmer => ChannelRef::virtual_dimmer(*id),
            };
            layer.set(cx.engine, ch, v);
        }
    }
    if n == 0 {
        cx.state
            .error(t("The selected fixtures have nothing to paste this onto"));
    } else {
        cx.state.info(tr!(
            "Look of {name} pasted onto {n} fixture(s)",
            name = look.source,
            n = n
        ));
    }
}
