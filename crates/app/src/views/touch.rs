//! TOUCH: freely arranged controls on pages. In edit mode elements can be
//! created, moved, resized, labeled, colored and given an icon or image;
//! otherwise they are operated.
//!
//! Positions and sizes are stored in units of [`UNIT`] pixels (at 100 %).
//! The grid (step size, snapping, display) is adjustable.
//!
//! Elements are added via Alt + click on a control (scene, bank, fader,
//! fixture …), via the context menu or the “Add” bar.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;

use dmxcraft_core::mapping::{ButtonMode, Control, Mapping};
use dmxcraft_core::touch::{ButtonStyle, ImageFit, StateLook, TouchItem, TouchKind, LONG_PRESS_MS};
use dmxcraft_core::{ChannelKind, ChannelRef, Engine, FixtureId, Show};
use eframe::egui::{
    self, pos2, vec2, Align, Align2, Color32, Layout, Mesh, Pos2, Rect, Sense, Shape, Stroke,
    StrokeKind, Ui,
};

use crate::i18n::t;
use crate::state::AppState;
use crate::ui::theme;
use crate::ui::widgets::dialog::{form, select_all};
use crate::ui::widgets::icon_library;
use crate::ui::widgets::menu::{self, MenuItem};
use crate::ui::widgets::{section_header, text_field, Icon, IconButton, Segmented, Toggle};
use crate::views::control::tracking::RoomMap;
use crate::views::{View, ViewCtx};

mod deck;
mod live;
mod paint;
mod target;
pub(crate) use live::*;
pub(crate) use paint::*;
use target::*;

/// Pixels of one unit at 100 %.
pub const UNIT: f32 = 72.0;
/// Spacing between elements.
const GAP: f32 = 6.0;
/// Margin around the page (so nothing is cut off at the top/left).
const PAD: f32 = 10.0;
/// Width of the edit bar on the right.
const PANEL_W: f32 = 300.0;
/// LIVE TRACKING: how close (pixels) a touch must be to grab a target.
const TARGET_GRAB: f32 = 28.0;
/// Hue at the right edge of the color field.
const MAX_HUE: f32 = 0.996;
/// Grid steps (pixels at 100 %).
const GRID_STEPS: [f32; 6] = [12.0, 18.0, 24.0, 36.0, 48.0, 72.0];

/// Colors for surfaces and text.
const COLORS: [[u8; 3]; 14] = [
    [239, 68, 68],
    [249, 115, 22],
    [234, 179, 8],
    [132, 204, 22],
    [34, 197, 94],
    [20, 184, 166],
    [56, 189, 248],
    [59, 130, 246],
    [139, 92, 246],
    [217, 70, 239],
    [244, 114, 182],
    [255, 255, 255],
    [120, 120, 130],
    [20, 20, 24],
];

/// Dragging in edit mode.
#[derive(Clone, Copy)]
enum Drag {
    Move { id: u32, grab: egui::Vec2 },
    Resize { id: u32 },
}

/// What an image is loaded for.
#[derive(Clone, Copy)]
enum ImageTarget {
    Page(u32),
    /// Page, element, on look.
    Item(u32, u32, bool),
}

pub struct TouchView {
    /// View size (1.0 = 100 %).
    zoom: f32,
    drag: Option<Drag>,
    /// Selection rectangle: start point.
    marquee: Option<Pos2>,
    rename_page: Option<(u32, String)>,
    rename_focus: bool,
    /// Pressed buttons (for releasing).
    held: Vec<u32>,
    textures: HashMap<u32, egui::TextureHandle>,
    /// Properties: the On look of a button is being edited.
    edit_on: bool,
    image_dialog: Option<(ImageTarget, Receiver<Option<PathBuf>>)>,
    /// Stream Deck page: key being dragged to another place.
    deck_drag: Option<u32>,
    /// Last drawn Stream Deck page (the tests click its keys).
    #[cfg(test)]
    deck_geometry: Option<deck::Geometry>,
    /// LIVE TRACKING: the target being dragged (element, tracker).
    track_drag: Option<(u32, u32)>,
    /// Page tab being dragged to a new position.
    page_drag: Option<u32>,
    /// Long-press buttons being held: element → start time (s).
    holding: HashMap<u32, f64>,
    /// Element type being dragged from the edit bar onto the page.
    add_drag: Option<TouchKind>,
    /// Last drawn grid: visible area, origin, pixels per unit, snap step
    /// (units).
    grid_geo: Option<(Rect, Pos2, f32, Option<f32>)>,
}

impl Default for TouchView {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            drag: None,
            marquee: None,
            rename_page: None,
            rename_focus: false,
            held: Vec::new(),
            textures: HashMap::new(),
            edit_on: false,
            image_dialog: None,
            deck_drag: None,
            #[cfg(test)]
            deck_geometry: None,
            track_drag: None,
            page_drag: None,
            holding: HashMap::new(),
            add_drag: None,
            grid_geo: None,
        }
    }
}

/// Select only this element.
fn select_only(st: &mut AppState, id: u32) {
    st.touch_sel = Some(id);
    st.touch_multi = vec![id];
}

/// Add the element to the selection or remove it (Shift/Ctrl + click).
fn toggle_selected(st: &mut AppState, id: u32) {
    if let Some(pos) = st.touch_multi.iter().position(|i| *i == id) {
        st.touch_multi.remove(pos);
    } else {
        st.touch_multi.push(id);
    }
    st.touch_sel = if st.touch_multi.contains(&id) {
        Some(id)
    } else {
        st.touch_multi.first().copied()
    };
}

/// Mapping an element triggers with (like a key).
pub(crate) fn mapping_of(item: &TouchItem) -> Option<Mapping> {
    let control = item.control?;
    let fader = matches!(item.kind, TouchKind::Fader | TouchKind::Knob);
    Some(Mapping {
        id: 0,
        control,
        element: None,
        input: None,
        mode: if fader {
            ButtonMode::Value
        } else {
            ButtonMode::Toggle
        },
        flash: item.flash,
        feedback: None,
        name: None,
        channels: item.channels.clone(),
    })
}

impl View for TouchView {
    fn ui(&mut self, ui: &mut Ui, cx: &mut ViewCtx<'_>) {
        self.poll_image(ui.ctx(), cx);
        let editing = cx.state.touch_edit && !cx.state.locked;
        let pages: Vec<(u32, String)> = cx
            .engine
            .show()
            .touch
            .pages
            .iter()
            .map(|p| (p.id, p.name.clone()))
            .collect();
        if !pages.iter().any(|p| Some(p.0) == cx.state.touch_page) {
            cx.state.touch_page = pages.first().map(|p| p.0);
        }

        // ----- Header: pages, zoom, edit -----
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = theme::SP_S;
            self.page_tabs(ui, cx, &pages, editing);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if !cx.state.locked {
                    let r = ui.add(egui::Button::new(t("Edit")).selected(cx.state.touch_edit));
                    if r.clicked() {
                        cx.state.touch_edit = !cx.state.touch_edit;
                        cx.state.touch_sel = None;
                    }
                }
                ui.add_space(theme::SP_S);
                if ui
                    .add(IconButton::new(Icon::ZoomIn).flat())
                    .on_hover_text(t("Zoom in"))
                    .clicked()
                {
                    self.zoom = (self.zoom + 0.1).min(2.5);
                }
                let r = ui
                    .add(
                        egui::Label::new(
                            egui::RichText::new(format!("{:.0} %", self.zoom * 100.0))
                                .color(theme::text_dim()),
                        )
                        .sense(Sense::click()),
                    )
                    .on_hover_text(t("Reset"));
                if r.clicked() {
                    self.zoom = 1.0;
                }
                if ui
                    .add(IconButton::new(Icon::ZoomOut).flat())
                    .on_hover_text(t("Zoom out"))
                    .clicked()
                {
                    self.zoom = (self.zoom - 0.1).max(0.4);
                }
            });
        });
        ui.add_space(theme::SP_S);

        let full = ui.available_rect_before_wrap();
        let (grid_rect, panel_rect) = if editing {
            let split = full.right() - PANEL_W;
            (
                Rect::from_min_max(full.min, pos2(split - theme::SP_M, full.bottom())),
                Some(Rect::from_min_max(pos2(split, full.top()), full.max)),
            )
        } else {
            (full, None)
        };
        ui.allocate_rect(full, Sense::hover());

        match cx.state.touch_page {
            None => self.empty(ui, grid_rect, cx),
            Some(page_id) if Self::shown_deck(cx).is_some() => {
                self.grid_geo = None;
                self.deck_page(ui, cx, page_id, grid_rect, editing);
            }
            Some(page_id) => {
                let mut grid_ui = ui.new_child(egui::UiBuilder::new().max_rect(grid_rect));
                grid_ui.set_clip_rect(grid_rect);
                egui::ScrollArea::both()
                    .id_salt("touch_grid")
                    .auto_shrink([false, false])
                    .show(&mut grid_ui, |ui| self.grid(ui, cx, page_id, editing));
            }
        }
        if let Some(r) = panel_rect {
            self.panel(ui, r, cx, cx.state.touch_page);
        }
        self.drop_new(ui, cx, editing);
    }
}

impl TouchView {
    /// Element dragged from the edit bar: preview on the page, created where
    /// it is released.
    fn drop_new(&mut self, ui: &mut Ui, cx: &mut ViewCtx<'_>, editing: bool) {
        let Some(kind) = self.add_drag else {
            return;
        };
        let (pos, released) = ui.input(|i| (i.pointer.hover_pos(), !i.pointer.primary_down()));
        let place = match (self.grid_geo, pos, cx.state.touch_page) {
            (Some((vis, origin, u, snap)), Some(pos), Some(page)) if vis.contains(pos) => {
                let (w, h) = kind.default_size();
                // pointer in the middle of the new element
                let mut x = (pos.x - origin.x) / u - w / 2.0;
                let mut y = (pos.y - origin.y) / u - h / 2.0;
                if let Some(s) = snap {
                    x = (x / s).round() * s;
                    y = (y / s).round() * s;
                }
                let (x, y) = (x.max(0.0), y.max(0.0));
                let rect = Rect::from_min_size(origin + vec2(x * u, y * u), vec2(w * u, h * u));
                Some((page, x, y, rect))
            }
            _ => None,
        };
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        let layer = egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("touch_add_drag"));
        let p = ui.ctx().layer_painter(layer);
        match place {
            Some((_, _, _, rect)) => {
                p.rect_filled(rect, theme::R_M, theme::accent().gamma_multiply(0.25));
                p.rect_stroke(
                    rect,
                    theme::R_M,
                    Stroke::new(1.5, theme::accent()),
                    StrokeKind::Inside,
                );
                p.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    kind_name(kind),
                    theme::body(),
                    theme::text(),
                );
            }
            None => {
                if let Some(pos) = pos {
                    p.text(
                        pos + vec2(12.0, 12.0),
                        Align2::LEFT_TOP,
                        kind_name(kind),
                        theme::body(),
                        theme::text(),
                    );
                }
            }
        }
        if !released {
            return;
        }
        self.add_drag = None;
        if let (true, Some((page, x, y, _))) = (editing, place) {
            let mut item = TouchItem::new(kind);
            if kind == TouchKind::Label {
                item.label = t("Label").to_string();
            }
            if kind.uses_fixtures() {
                item.fixtures = cx.state.selection_order.clone();
            }
            let id = cx.engine.show_mut().touch.add_item_at(page, item, x, y);
            cx.state.touch_sel = id;
            cx.state.touch_multi = id.into_iter().collect();
        }
    }

    fn page_tabs(
        &mut self,
        ui: &mut Ui,
        cx: &mut ViewCtx<'_>,
        pages: &[(u32, String)],
        editing: bool,
    ) {
        let mut delete = None;
        let mut moved: Option<(u32, usize)> = None;
        let mut tabs: Vec<(u32, Rect)> = Vec::new();
        for (index, (id, name)) in pages.iter().enumerate() {
            if let Some((_, text)) = self.rename_page.as_mut().filter(|(p, _)| p == id) {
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
                    self.rename_page = None;
                } else if enter || r.lost_focus() {
                    let name = text.trim().to_string();
                    let id = *id;
                    self.rename_page = None;
                    if !name.is_empty() {
                        if let Some(p) = cx.engine.show_mut().touch.page_mut(id) {
                            p.name = name;
                        }
                    }
                }
                continue;
            }
            let selected = cx.state.touch_page == Some(*id);
            let is_deck = |p: &dmxcraft_core::touch::TouchPage| p.deck.is_some();
            let r = if cx.engine.show().touch.page(*id).is_some_and(is_deck) {
                // Stream Deck pages carry an icon before their name
                let text = egui::RichText::new(format!("      {name}"));
                let r = ui.add(egui::Button::new(text).selected(selected));
                let icon = Rect::from_center_size(
                    pos2(r.rect.left() + 16.0, r.rect.center().y),
                    vec2(14.0, 14.0),
                );
                Icon::StreamDeck.paint(ui.painter(), icon, theme::text_dim());
                r
            } else {
                ui.add(egui::Button::new(name.as_str()).selected(selected))
            };
            tabs.push((*id, r.rect));
            if editing {
                // drag a tab to reorder the pages
                let d = r.interact(Sense::drag());
                if d.drag_started() {
                    self.page_drag = Some(*id);
                }
                if self.page_drag == Some(*id) {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
                    ui.painter().rect_stroke(
                        r.rect,
                        theme::R_S,
                        Stroke::new(1.5, theme::accent()),
                        StrokeKind::Outside,
                    );
                }
            }
            if r.clicked() {
                cx.state.touch_page = Some(*id);
                cx.state.touch_sel = None;
            }
            if editing {
                if r.double_clicked() {
                    self.rename_page = Some((*id, name.clone()));
                    self.rename_focus = true;
                }
                menu::context(&r, |ui| {
                    menu::begin(ui);
                    if menu::item(ui, MenuItem::new(t("Rename")).icon(Icon::Edit)) {
                        self.rename_page = Some((*id, name.clone()));
                        self.rename_focus = true;
                    }
                    if index > 0 && menu::item(ui, MenuItem::new(t("Move left"))) {
                        moved = Some((*id, index - 1));
                    }
                    if index + 1 < pages.len() && menu::item(ui, MenuItem::new(t("Move right"))) {
                        moved = Some((*id, index + 1));
                    }
                    if menu::item(ui, MenuItem::new(t("Delete page")).icon(Icon::Trash)) {
                        delete = Some(*id);
                    }
                });
            }
        }
        if let Some(dragged) = self.page_drag {
            let (pos, down) = ui.input(|i| (i.pointer.interact_pos(), i.pointer.primary_down()));
            if !down || !editing {
                self.page_drag = None;
            } else if let Some(pos) = pos {
                // new place: behind every other tab whose middle lies left of
                // the pointer (stable with tabs of different widths)
                let to = tabs
                    .iter()
                    .filter(|(id, r)| *id != dragged && r.center().x < pos.x)
                    .count();
                if tabs.iter().position(|(id, _)| *id == dragged) != Some(to) {
                    moved = Some((dragged, to));
                }
            }
        }
        if let Some((id, to)) = moved {
            cx.engine.show_mut().touch.move_page(id, to);
        }
        if editing {
            let add = ui
                .add(IconButton::new(Icon::Plus).flat())
                .on_hover_text(t("Add page"));
            menu::dropdown(&add, |ui| deck::new_page_menu(ui, cx));
        }
        if let Some(id) = delete {
            cx.engine.show_mut().touch.remove_page(id);
            if cx.state.touch_page == Some(id) {
                cx.state.touch_page = None;
            }
        }
    }

    /// No page yet.
    fn empty(&mut self, ui: &mut Ui, rect: Rect, cx: &mut ViewCtx<'_>) {
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::top_down(Align::Center)),
        );
        child.add_space(rect.height() * 0.35);
        child.label(
            egui::RichText::new(t("No touch surface yet"))
                .color(theme::text_dim())
                .size(theme::FS_TITLE),
        );
        child.add_space(theme::SP_M);
        if !cx.state.locked {
            let add = child.button(t("Add page"));
            menu::dropdown(&add, |ui| deck::new_page_menu(ui, cx));
            if cx.state.touch_page.is_some() {
                cx.state.touch_edit = true;
            }
        }
    }

    /// Pixels per unit (with zoom).
    fn unit(&self) -> f32 {
        UNIT * self.zoom
    }

    fn texture(
        &mut self,
        ctx: &egui::Context,
        show: &Show,
        id: u32,
    ) -> Option<egui::TextureHandle> {
        if let Some(t) = self.textures.get(&id) {
            return Some(t.clone());
        }
        let img = show.touch.image(id)?;
        let rgba = image::load_from_memory(&img.data.0).ok()?.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let tex = ctx.load_texture(
            format!("touch_image_{id}"),
            egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()),
            egui::TextureOptions::LINEAR,
        );
        self.textures.insert(id, tex.clone());
        Some(tex)
    }

    /// Grid with the elements of a page.
    fn grid(&mut self, ui: &mut Ui, cx: &mut ViewCtx<'_>, page_id: u32, editing: bool) {
        let Some(page) = cx.engine.show().touch.page(page_id).cloned() else {
            return;
        };
        let (step_px, snap, show_grid) = {
            let t = &cx.engine.show().touch;
            (t.cell.max(6.0), t.snap, t.show_grid)
        };
        let u = self.unit();
        let step = step_px * self.zoom;
        // Area: visible region or up to beyond the last element
        let right = page.items.iter().map(|i| i.x + i.w).fold(0.0, f32::max) + 2.0;
        let bottom = page.items.iter().map(|i| i.y + i.h).fold(0.0, f32::max) + 2.0;
        let avail = ui.available_size();
        let size = vec2(
            (right * u + 2.0 * PAD).max(avail.x),
            (bottom * u + 2.0 * PAD).max(avail.y),
        );
        let (area, bg) = ui.allocate_exact_size(
            size,
            if editing {
                Sense::click_and_drag()
            } else {
                Sense::click()
            },
        );
        let origin = area.min + vec2(PAD, PAD);
        self.grid_geo = Some((
            ui.clip_rect().intersect(area),
            origin,
            u,
            snap.then_some(step_px / UNIT),
        ));
        // Clean up the selection: only elements of this page, main selection
        // included
        {
            let st = &mut *cx.state;
            st.touch_multi
                .retain(|id| page.items.iter().any(|i| i.id == *id));
            match st.touch_sel {
                Some(s) if !st.touch_multi.contains(&s) => st.touch_multi = vec![s],
                None => st.touch_multi.clear(),
                _ => {}
            }
        }
        let mods = ui.input(|i| i.modifiers);
        let additive = mods.shift || mods.command;
        let p = ui.painter().clone();

        // Background of the page
        if let Some(c) = page.background_color {
            p.rect_filled(area, 0.0, theme::rgb(c));
        }
        if let Some(tex) = page
            .background
            .and_then(|id| self.texture(ui.ctx(), cx.engine.show(), id))
        {
            paint_cover(&p, ui.clip_rect().intersect(area), &tex, 1.0);
        }
        // Grid
        if show_grid || editing {
            let vis = ui.clip_rect().intersect(area);
            let alpha = if editing { 1.0 } else { 0.5 };
            let first_x = ((vis.left() - origin.x) / step).floor().max(0.0) as i32;
            let first_y = ((vis.top() - origin.y) / step).floor().max(0.0) as i32;
            let nx = (vis.width() / step).ceil() as i32 + 1;
            let ny = (vis.height() / step).ceil() as i32 + 1;
            if step >= 30.0 && show_grid {
                let gap = (step * 0.08).clamp(2.0, GAP);
                for y in first_y..first_y + ny {
                    for x in first_x..first_x + nx {
                        let r = Rect::from_min_size(
                            origin + vec2(x as f32 * step, y as f32 * step),
                            vec2(step - gap, step - gap),
                        );
                        p.rect_filled(r, theme::R_S, theme::raised().gamma_multiply(0.55 * alpha));
                    }
                }
            } else {
                // fine grid: dots at the intersections
                for y in first_y..first_y + ny {
                    for x in first_x..first_x + nx {
                        let c = origin + vec2(x as f32 * step, y as f32 * step);
                        p.circle_filled(c, 1.2, theme::border().gamma_multiply(alpha));
                    }
                }
            }
        }
        if editing && bg.clicked() && !additive {
            cx.state.touch_sel = None;
            cx.state.touch_multi.clear();
        }
        if editing && bg.drag_started() {
            self.marquee = bg.interact_pointer_pos();
        }

        let item_rect = |i: &TouchItem| {
            Rect::from_min_size(
                origin + vec2(i.x * u, i.y * u),
                vec2((i.w * u - GAP).max(8.0), (i.h * u - GAP).max(8.0)),
            )
        };
        let states: HashMap<u64, bool> = crate::mapping::ui_states(ui.ctx());
        let mut changes: Vec<TouchItem> = Vec::new();
        let mut remove: Vec<u32> = Vec::new();
        let mut duplicate: Vec<u32> = Vec::new();
        let multi = cx.state.touch_multi.clone();
        for item in &page.items {
            let rect = item_rect(item);
            // the On tab of the properties shows the selected button switched on
            let preview = editing && self.edit_on && cx.state.touch_sel == Some(item.id);
            let on = preview || button_on(cx.engine, cx.state, &states, item);
            let shown = item.in_state(on);
            let tex = shown
                .image
                .and_then(|id| self.texture(ui.ctx(), cx.engine.show(), id));
            let id = ui.make_persistent_id(("touch_item", item.id));
            let value = item_value(cx.engine, cx.state, item);
            if editing {
                let resp = ui.interact(rect, id, Sense::click_and_drag());
                paint_item(&p, cx.engine, on, &shown, rect, value, false, tex.as_ref());
                let sel = multi.contains(&item.id);
                if sel || resp.hovered() {
                    p.rect_stroke(
                        rect.expand(2.0),
                        theme::R_M,
                        Stroke::new(if sel { 2.0 } else { 1.0 }, theme::accent()),
                        StrokeKind::Outside,
                    );
                }
                // Handle for resizing
                let handle =
                    Rect::from_min_size(rect.right_bottom() - vec2(16.0, 16.0), vec2(16.0, 16.0));
                let hresp = ui.interact(handle, id.with("resize"), Sense::drag());
                if sel || hresp.hovered() {
                    p.add(Shape::convex_polygon(
                        vec![
                            handle.right_top() + vec2(0.0, 4.0),
                            handle.right_bottom(),
                            handle.left_bottom() + vec2(4.0, 0.0),
                        ],
                        theme::accent(),
                        Stroke::NONE,
                    ));
                }
                if hresp.hovered() || hresp.dragged() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeNwSe);
                }
                if hresp.drag_started() {
                    self.drag = Some(Drag::Resize { id: item.id });
                    select_only(cx.state, item.id);
                } else if resp.drag_started() {
                    let grab = resp
                        .interact_pointer_pos()
                        .map_or(vec2(0.0, 0.0), |p| p - rect.min);
                    self.drag = Some(Drag::Move { id: item.id, grab });
                    // in a multi-selection: move all together
                    if !sel {
                        select_only(cx.state, item.id);
                    }
                }
                if resp.clicked() {
                    if additive {
                        toggle_selected(cx.state, item.id);
                    } else {
                        select_only(cx.state, item.id);
                    }
                }
                if resp.secondary_clicked() && !sel {
                    select_only(cx.state, item.id);
                }
                // The context menu acts on the whole selection if the element belongs to it
                let group: Vec<u32> = if sel && multi.len() > 1 {
                    multi.clone()
                } else {
                    vec![item.id]
                };
                menu::context(&resp, |ui| {
                    menu::begin(ui);
                    if group.len() > 1 {
                        menu::title(ui, &tr!("{n} items", n = group.len()));
                    } else {
                        menu::title(ui, &item_title(item));
                        target_entry(ui, cx.engine.show(), item);
                    }
                    menu::separator(ui);
                    if menu::item(ui, MenuItem::new(t("Duplicate")).icon(Icon::Copy)) {
                        duplicate = group.clone();
                    }
                    if menu::item(ui, MenuItem::new(t("Delete")).icon(Icon::Trash)) {
                        remove = group.clone();
                    }
                    menu::separator(ui);
                    let mut c = item.color;
                    if swatch_row(ui, &mut c, true) {
                        for i in page.items.iter().filter(|i| group.contains(&i.id)) {
                            let mut i = i.clone();
                            i.color = c;
                            changes.push(i);
                        }
                        ui.close();
                    }
                });
            } else {
                self.play_item(ui, &p, cx, on, &shown, rect, id, tex.as_ref());
            }
        }

        // Apply the drag
        let snap_to = |v: f32| {
            if snap {
                let s = step_px / UNIT;
                (v / s).round() * s
            } else {
                (v * 100.0).round() / 100.0
            }
        };
        if let Some(d) = self.drag {
            let pointer = ui.input(|i| i.pointer.interact_pos());
            let released = ui.input(|i| i.pointer.any_released());
            let preview: Option<Vec<TouchItem>> = match (d, pointer) {
                (Drag::Move { id, grab }, Some(pos)) => {
                    page.items.iter().find(|i| i.id == id).map(|it| {
                        let tl = (pos - grab - origin) / u;
                        let group: Vec<&TouchItem> = page
                            .items
                            .iter()
                            .filter(|i| i.id == id || cx.state.touch_multi.contains(&i.id))
                            .collect();
                        // Offset of the dragged element, the group stays within the area
                        let min_x = group.iter().map(|i| i.x).fold(f32::MAX, f32::min);
                        let min_y = group.iter().map(|i| i.y).fold(f32::MAX, f32::min);
                        let dx = (snap_to(tl.x) - it.x).max(-min_x);
                        let dy = (snap_to(tl.y) - it.y).max(-min_y);
                        group
                            .into_iter()
                            .map(|i| {
                                let mut n = i.clone();
                                n.x = (n.x + dx).max(0.0);
                                n.y = (n.y + dy).max(0.0);
                                n
                            })
                            .collect()
                    })
                }
                (Drag::Resize { id }, Some(pos)) => {
                    page.items.iter().find(|i| i.id == id).map(|it| {
                        let rel = (pos - origin) / u;
                        let min = if snap { step_px / UNIT } else { 0.25 };
                        let mut n = it.clone();
                        n.w = snap_to(rel.x - it.x).max(min);
                        n.h = snap_to(rel.y - it.y).max(min);
                        vec![n]
                    })
                }
                _ => None,
            };
            match preview {
                Some(ns) => {
                    for n in &ns {
                        p.rect_stroke(
                            item_rect(n),
                            theme::R_M,
                            Stroke::new(2.0, theme::accent()),
                            StrokeKind::Outside,
                        );
                    }
                    if released {
                        changes.extend(ns);
                        self.drag = None;
                    }
                }
                None => self.drag = None,
            }
        }

        // Selection rectangle
        if let Some(start) = self.marquee {
            let pointer = ui.input(|i| i.pointer.interact_pos());
            let released = ui.input(|i| i.pointer.any_released());
            if !editing || pointer.is_none() {
                self.marquee = None;
            } else if let Some(pos) = pointer {
                let r = Rect::from_two_pos(start, pos);
                p.rect_filled(r, 0.0, theme::accent().gamma_multiply(0.12));
                p.rect_stroke(
                    r,
                    0.0,
                    Stroke::new(1.0, theme::accent()),
                    StrokeKind::Inside,
                );
                let hits: Vec<u32> = page
                    .items
                    .iter()
                    .filter(|i| item_rect(i).intersects(r))
                    .map(|i| i.id)
                    .collect();
                for i in page.items.iter().filter(|i| hits.contains(&i.id)) {
                    p.rect_stroke(
                        item_rect(i).expand(2.0),
                        theme::R_M,
                        Stroke::new(1.0, theme::accent()),
                        StrokeKind::Outside,
                    );
                }
                if released {
                    self.marquee = None;
                    let st = &mut *cx.state;
                    if !additive {
                        st.touch_multi.clear();
                    }
                    for id in hits {
                        if !st.touch_multi.contains(&id) {
                            st.touch_multi.push(id);
                        }
                    }
                    st.touch_sel = st.touch_multi.first().copied();
                }
            }
        }

        // Delete deletes, arrow keys move the selected element
        if editing && !ui.ctx().egui_wants_keyboard_input() {
            if remove.is_empty()
                && ui.input(|i| {
                    i.key_pressed(egui::Key::Delete) || i.key_pressed(egui::Key::Backspace)
                })
            {
                remove = cx.state.touch_multi.clone();
            }
            // Ctrl+A: select everything on the page
            if ui.input(|i| i.modifiers.command && i.key_pressed(egui::Key::A)) {
                cx.state.touch_multi = page.items.iter().map(|i| i.id).collect();
                cx.state.touch_sel = cx.state.touch_multi.first().copied();
            }
            let sel_items: Vec<&TouchItem> = page
                .items
                .iter()
                .filter(|i| cx.state.touch_multi.contains(&i.id))
                .collect();
            if !sel_items.is_empty() {
                let s = if snap { step_px / UNIT } else { 0.05 };
                let (dx, dy) = ui.input(|i| {
                    let mut d = (0.0, 0.0);
                    if i.key_pressed(egui::Key::ArrowLeft) {
                        d.0 -= s;
                    }
                    if i.key_pressed(egui::Key::ArrowRight) {
                        d.0 += s;
                    }
                    if i.key_pressed(egui::Key::ArrowUp) {
                        d.1 -= s;
                    }
                    if i.key_pressed(egui::Key::ArrowDown) {
                        d.1 += s;
                    }
                    d
                });
                if dx != 0.0 || dy != 0.0 {
                    let min_x = sel_items.iter().map(|i| i.x).fold(f32::MAX, f32::min);
                    let min_y = sel_items.iter().map(|i| i.y).fold(f32::MAX, f32::min);
                    let (dx, dy) = (dx.max(-min_x), dy.max(-min_y));
                    for i in sel_items {
                        let mut n = i.clone();
                        n.x += dx;
                        n.y += dy;
                        changes.push(n);
                    }
                }
            }
        }
        let touch = &mut cx.engine.show_mut().touch;
        if let Some(pg) = touch.page_mut(page_id) {
            for n in changes {
                if let Some(slot) = pg.items.iter_mut().find(|i| i.id == n.id) {
                    *slot = n;
                }
            }
            if !remove.is_empty() {
                pg.items.retain(|i| !remove.contains(&i.id));
                cx.state.touch_multi.retain(|i| !remove.contains(i));
                cx.state.touch_sel = cx.state.touch_multi.first().copied();
            }
        }
        if !remove.is_empty() {
            touch.prune_images();
        }
        if !duplicate.is_empty() {
            // Copies become the new selection
            let copies: Vec<u32> = duplicate
                .iter()
                .filter_map(|id| touch.duplicate(page_id, *id))
                .collect();
            cx.state.touch_sel = copies.first().copied();
            cx.state.touch_multi = copies;
        }
    }

    /// Trigger a button while it is pressed. Returns whether it is pressed
    /// and the progress of a long press (0–1).
    fn press_button(
        &mut self,
        ui: &Ui,
        cx: &mut ViewCtx<'_>,
        item: &TouchItem,
        resp: &egui::Response,
    ) -> (bool, Option<f32>) {
        let pressed = resp.is_pointer_button_down_on();
        let was = self.held.contains(&item.id);
        // long press: only counts once held long enough
        let mut hold = None;
        let down = if item.long_press {
            let now = ui.input(|i| i.time);
            if pressed {
                let start = *self.holding.entry(item.id).or_insert(now);
                let k = ((now - start) * 1000.0 / LONG_PRESS_MS as f64) as f32;
                if k < 1.0 {
                    hold = Some(k);
                    ui.ctx().request_repaint();
                }
                k >= 1.0 || was
            } else {
                self.holding.remove(&item.id);
                false
            }
        } else {
            pressed
        };
        if let Some(m) = mapping_of(item) {
            if down && !was {
                let deck = Self::shown_deck(cx).is_some();
                if let (Control::DeckPage { target }, true) = (m.control, deck) {
                    // on a Stream Deck page: changes the page shown here (from
                    // a free page it changes the one on the devices)
                    if !cx.state.playback_locked() {
                        Self::go_to_page(cx, target);
                        self.holding.remove(&item.id);
                    }
                    return (pressed, hold);
                }
                self.held.push(item.id);
                cx.state.touch_fire.push((m, true, 127, false));
            } else if !down && was {
                self.held.retain(|h| *h != item.id);
                cx.state.touch_fire.push((m, false, 0, false));
            }
        }
        (pressed, hold)
    }

    /// Operate an element.
    #[allow(clippy::too_many_arguments)]
    fn play_item(
        &mut self,
        ui: &mut Ui,
        p: &egui::Painter,
        cx: &mut ViewCtx<'_>,
        on: bool,
        item: &TouchItem,
        rect: Rect,
        id: egui::Id,
        tex: Option<&egui::TextureHandle>,
    ) {
        let value = item_value(cx.engine, cx.state, item);
        match item.kind {
            TouchKind::Label => {
                paint_item(p, cx.engine, on, item, rect, 0.0, false, tex);
            }
            TouchKind::Button => {
                let resp = ui.interact(rect, id, Sense::click_and_drag());
                let (pressed, hold) = self.press_button(ui, cx, item, &resp);
                paint_item(p, cx.engine, on, item, rect, 0.0, pressed, tex);
                if let Some(k) = hold {
                    // progress of the long press along the bottom edge
                    let bar = Rect::from_min_size(
                        pos2(rect.left() + 6.0, rect.bottom() - 7.0),
                        vec2((rect.width() - 12.0) * k, 3.0),
                    );
                    p.rect_filled(bar, 1.5, Color32::WHITE);
                }
            }
            TouchKind::Fader | TouchKind::Knob => {
                let resp = ui.interact(rect, id, Sense::click_and_drag());
                let mut v = value;
                if item.kind == TouchKind::Fader {
                    if let Some(pos) = resp
                        .interact_pointer_pos()
                        .filter(|_| resp.dragged() || resp.clicked())
                    {
                        let travel = fader_parts(rect, item.horizontal).1;
                        v = if item.horizontal {
                            ((pos.x - travel.left()) / travel.width()).clamp(0.0, 1.0)
                        } else {
                            (1.0 - (pos.y - travel.top()) / travel.height()).clamp(0.0, 1.0)
                        };
                    }
                } else if resp.dragged() {
                    v = (value - resp.drag_delta().y / 160.0).clamp(0.0, 1.0);
                }
                if resp.double_clicked() {
                    v = if value > 0.0 { 0.0 } else { 1.0 };
                }
                if (v - value).abs() > f32::EPSILON {
                    cx.state.touch_values.insert(item.id, v);
                    if let Some(m) = mapping_of(item) {
                        let raw = (v * 127.0).round() as u8;
                        cx.state.touch_fire.push((m, raw > 0, raw, true));
                    }
                }
                let hot = resp.hovered() || resp.dragged();
                paint_item(p, cx.engine, on, item, rect, v, hot, tex);
            }
            TouchKind::Color => {
                let resp = ui.interact(rect, id, Sense::click_and_drag());
                let field = content_rect(rect, item);
                let picked = if item.round {
                    wheel_pos(ui, &resp, field).map(|(h, s)| wheel_color(h, s))
                } else {
                    field_pos(ui, &resp, field).map(|(x, y)| {
                        // not quite 1: that is red again, the marker would
                        // jump to the left edge
                        let h = x.min(MAX_HUE);
                        egui::ecolor::Hsva::new(h, 1.0 - y, 1.0, 1.0).to_srgb()
                    })
                };
                if let Some(rgb) = picked {
                    set_color(cx.engine, &item.fixtures, rgb);
                }
                paint_item(p, cx.engine, on, item, rect, 0.0, false, tex);
            }
            TouchKind::Xy => {
                let resp = ui.interact(rect, id, Sense::click_and_drag());
                let field = content_rect(rect, item);
                if let Some((x, y)) = field_pos(ui, &resp, field) {
                    set_position(cx.engine, &item.fixtures, x, y);
                }
                paint_item(p, cx.engine, on, item, rect, 0.0, false, tex);
            }
            TouchKind::Tracking => {
                // drag a target to move it, tap it to switch following
                let resp = ui.interact(rect, id, Sense::click_and_drag());
                let (field, bar) = tracking_parts(cx.engine.show(), content_rect(rect, item));
                let map = RoomMap::new(cx.engine.show(), field);
                // height bar: moves the target touched last up and down
                if let Some(travel) = bar.map(height_travel) {
                    let y = field_pos(ui, &resp, travel).map(|(_, y)| 1.0 - y);
                    let id = current_target(ui.ctx(), cx.engine.show(), item.id);
                    if let (Some(y), Some(id)) = (y, id) {
                        let top = cx.engine.show().tracking_height();
                        if let Some(t) = cx.engine.show_mut().tracker_mut(id) {
                            t.target[1] = y * top;
                        }
                    }
                }
                let on_map = |p: &Pos2| bar.is_none_or(|b| p.x < b.left() - 4.0);
                if resp.drag_started() {
                    let origin = ui.input(|i| i.pointer.press_origin()).filter(on_map);
                    self.track_drag = origin
                        .and_then(|o| map.target_at(cx.engine.show(), o, TARGET_GRAB))
                        .map(|tr| (item.id, tr));
                    if let Some((_, tr)) = self.track_drag {
                        set_current_target(ui.ctx(), item.id, tr);
                    }
                }
                let dragging = self.track_drag.filter(|(i, _)| *i == item.id);
                if let (Some((_, tr)), Some(pos)) = (dragging, resp.interact_pointer_pos()) {
                    if resp.dragged() {
                        let [x, z] = map.to_room(pos);
                        if let Some(t) = cx.engine.show_mut().tracker_mut(tr) {
                            t.target[0] = x;
                            t.target[2] = z;
                        }
                    }
                }
                if resp.drag_stopped() && dragging.is_some() {
                    self.track_drag = None;
                }
                if resp.clicked() {
                    let hit = resp
                        .interact_pointer_pos()
                        .filter(on_map)
                        .and_then(|pos| map.target_at(cx.engine.show(), pos, TARGET_GRAB));
                    if let Some(tr) = hit {
                        set_current_target(ui.ctx(), item.id, tr);
                    }
                    if let Some(t) = hit.and_then(|tr| cx.engine.show_mut().tracker_mut(tr)) {
                        t.active = !t.active;
                    }
                }
                paint_item(p, cx.engine, on, item, rect, 0.0, false, tex);
            }
        }
    }

    /// Edit bar: page, grid, new elements, properties.
    fn panel(&mut self, ui: &mut Ui, rect: Rect, cx: &mut ViewCtx<'_>, page: Option<u32>) {
        ui.painter().line_segment(
            [
                rect.left_top() - vec2(theme::SP_M * 0.5, 0.0),
                rect.left_bottom() - vec2(theme::SP_M * 0.5, 0.0),
            ],
            Stroke::new(1.0, theme::border()),
        );
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(Layout::top_down(Align::Min)),
        );
        egui::ScrollArea::vertical()
            .id_salt("touch_panel")
            .auto_shrink([false, false])
            .show(&mut child, |ui| {
                ui.set_width(rect.width() - theme::SP_S);
                let Some(page) = page else {
                    return;
                };
                if Self::shown_deck(cx).is_some() {
                    if cx.state.touch_multi.len() > 1 {
                        self.multi_panel(ui, cx, page);
                    } else if let Some(sel) = cx.state.touch_sel {
                        self.properties(ui, cx, page, sel);
                    } else {
                        self.deck_panel(ui, cx, page);
                    }
                    return;
                }
                // ----- Add -----
                section_header(ui, t("Add"), |_| {});
                let kinds = [
                    (TouchKind::Button, "square", t("Button")),
                    (TouchKind::Fader, "sliders", t("Fader")),
                    (TouchKind::Knob, "circle", t("Knob")),
                    (TouchKind::Label, "x", t("Label")),
                    (TouchKind::Color, "palette", t("Color wheel")),
                    (TouchKind::Xy, "plus", t("XY pad")),
                    (TouchKind::Tracking, "person", t("Live tracking")),
                ];
                let w = (ui.available_width() - 2.0 * theme::SP_S) / 3.0;
                for row in kinds.chunks(3) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = theme::SP_S;
                        for (k, icon, label) in row {
                            let tile = add_tile(ui, w, *k, icon, label);
                            if tile.drag_started() {
                                self.add_drag = Some(*k);
                            }
                            if tile.clicked() {
                                let mut item = TouchItem::new(*k);
                                if *k == TouchKind::Label {
                                    item.label = t("Label").to_string();
                                }
                                if k.uses_fixtures() {
                                    item.fixtures = cx.state.selection_order.clone();
                                }
                                cx.state.touch_sel =
                                    cx.engine.show_mut().touch.add_item(page, item);
                            }
                        }
                    });
                    ui.add_space(theme::SP_S);
                }

                // ----- Multi-selection -----
                if cx.state.touch_multi.len() > 1 {
                    ui.add_space(theme::SP_S);
                    self.multi_panel(ui, cx, page);
                    return;
                }

                // ----- Properties of the selected element -----
                if let Some(sel) = cx.state.touch_sel {
                    ui.add_space(theme::SP_S);
                    self.properties(ui, cx, page, sel);
                    return;
                }

                // ----- Page -----
                ui.add_space(theme::SP_S);
                section_header(ui, t("Side"), |_| {});
                let (mut bg, mut img) = cx
                    .engine
                    .show()
                    .touch
                    .page(page)
                    .map_or((None, None), |p| (p.background_color, p.background));
                form(ui, "touch_page", |f| {
                    f.tall_row(t("Background"), |ui| {
                        swatch_row(ui, &mut bg, true);
                    });
                    f.row(t("Image"), |ui| {
                        if ui.button(t("Load …")).clicked() {
                            self.image_dialog =
                                Some((ImageTarget::Page(page), pick_image(ui.ctx())));
                        }
                        if img.is_some() && ui.button(t("Remove")).clicked() {
                            img = None;
                        }
                    });
                });
                if let Some(p) = cx.engine.show().touch.page(page) {
                    if p.background_color != bg || p.background != img {
                        let touch = &mut cx.engine.show_mut().touch;
                        if let Some(p) = touch.page_mut(page) {
                            p.background_color = bg;
                            p.background = img;
                        }
                        touch.prune_images();
                    }
                }

                // ----- Grid -----
                ui.add_space(theme::SP_M);
                section_header(ui, t("Grid"), |_| {});
                let tl = cx.engine.show().touch.clone();
                let (mut show_grid, mut snap, mut cell) = (tl.show_grid, tl.snap, tl.cell);
                form(ui, "touch_grid", |f| {
                    f.row(t("Visible"), |ui| {
                        ui.add(Toggle::new(&mut show_grid, ""));
                    });
                    f.row(t("Snap"), |ui| {
                        ui.add(Toggle::new(&mut snap, ""));
                    });
                    f.row(t("Step size"), |ui| {
                        egui::ComboBox::from_id_salt("touch_step")
                            .selected_text(format!("{cell:.0} px"))
                            .width(ui.available_width())
                            .show_ui(ui, |ui| {
                                for s in GRID_STEPS {
                                    ui.selectable_value(&mut cell, s, format!("{s:.0} px"));
                                }
                            });
                    });
                });
                if (show_grid, snap, cell) != (tl.show_grid, tl.snap, tl.cell) {
                    let touch = &mut cx.engine.show_mut().touch;
                    touch.show_grid = show_grid;
                    touch.snap = snap;
                    touch.cell = cell;
                }
            });
    }

    /// Properties of the selected element.
    /// Several elements selected: count, color for all, duplicate, delete.
    fn multi_panel(&mut self, ui: &mut Ui, cx: &mut ViewCtx<'_>, page: u32) {
        let ids = cx.state.touch_multi.clone();
        section_header(ui, &tr!("{n} items selected", n = ids.len()), |_| {});
        ui.label(
            egui::RichText::new(t(
                "Drag moves all of them, so do the arrow keys; Delete removes them. Shift/Ctrl + click adds or removes.",
            ))
            .small()
            .color(theme::text_dim()),
        );
        ui.add_space(theme::SP_S);
        let first_color = cx
            .engine
            .show()
            .touch
            .page(page)
            .and_then(|p| p.items.iter().find(|i| ids.contains(&i.id)))
            .and_then(|i| i.color);
        let mut c = first_color;
        form(ui, "touch_multi", |f| {
            f.tall_row(t("Color"), |ui| {
                if swatch_row(ui, &mut c, true) {
                    if let Some(p) = cx.engine.show_mut().touch.page_mut(page) {
                        for i in p.items.iter_mut().filter(|i| ids.contains(&i.id)) {
                            i.color = c;
                        }
                    }
                }
            });
        });
        ui.add_space(theme::SP_S);
        ui.horizontal(|ui| {
            if ui.button(t("Duplicate")).clicked() {
                let touch = &mut cx.engine.show_mut().touch;
                let copies: Vec<u32> = ids
                    .iter()
                    .filter_map(|id| touch.duplicate(page, *id))
                    .collect();
                cx.state.touch_sel = copies.first().copied();
                cx.state.touch_multi = copies;
            }
            if ui.button(t("Delete")).clicked() {
                let touch = &mut cx.engine.show_mut().touch;
                if let Some(p) = touch.page_mut(page) {
                    p.items.retain(|i| !ids.contains(&i.id));
                }
                touch.prune_images();
                cx.state.touch_sel = None;
                cx.state.touch_multi.clear();
            }
        });
    }

    fn properties(&mut self, ui: &mut Ui, cx: &mut ViewCtx<'_>, page: u32, sel: u32) {
        let Some(mut item) = cx
            .engine
            .show()
            .touch
            .page(page)
            .and_then(|p| p.items.iter().find(|i| i.id == sel))
            .cloned()
        else {
            cx.state.touch_sel = None;
            return;
        };
        let before = item.clone();
        let on_deck = Self::shown_deck(cx).is_some();
        // older shows: automatic name and separate icon become the label text
        if item.auto_label || item.icon.is_some() {
            item.label = display_label(cx.engine.show(), &item);
            item.icon = None;
            item.auto_label = false;
        }
        let mut remove = false;
        let mut duplicate = false;
        section_header(ui, kind_name(item.kind), |ui| {
            if ui
                .add(IconButton::new(Icon::Trash).flat().danger())
                .on_hover_text(t("Delete"))
                .clicked()
            {
                remove = true;
            }
            if ui
                .add(IconButton::new(Icon::Copy).flat())
                .on_hover_text(t("Duplicate"))
                .clicked()
            {
                duplicate = true;
            }
            if ui
                .add(IconButton::new(Icon::Close).flat())
                .on_hover_text(t("Clear selection"))
                .clicked()
            {
                cx.state.touch_sel = None;
            }
        });
        let show = cx.engine.show();
        if !matches!(item.kind, TouchKind::Label | TouchKind::Tracking) {
            let text = if item.kind.uses_fixtures() {
                match item.fixtures.len() {
                    0 => t("no devices").to_string(),
                    1 => show
                        .fixture(item.fixtures[0])
                        .map_or_else(String::new, |f| f.name.clone()),
                    n => crate::tr!("{n} fixtures", n = n),
                }
            } else {
                item_target(show, &item)
            };
            if matches!(
                item.kind,
                TouchKind::Button | TouchKind::Fader | TouchKind::Knob
            ) {
                if let Some((control, name)) = target_menu(ui, show, &item) {
                    // the label follows the target unless it was changed
                    let old = item.control.map(|_| short_name(&item_target(show, &item)));
                    if item.label.is_empty() || old.as_deref() == Some(item.label.as_str()) {
                        item.label = name;
                    }
                    if let Some(Control::Scene {
                        target: dmxcraft_core::mapping::SceneTarget::Scene { id },
                    }) = control
                    {
                        if let Some(sc) = show.scene(id) {
                            item.color = item.color.or(sc.color);
                        }
                    }
                    item.control = control;
                    item.channels.clear();
                }
            } else {
                ui.label(egui::RichText::new(text).color(theme::text_dim()));
            }
            ui.add_space(theme::SP_XS);
        }
        let mut pick_img = false;
        // buttons: the look is edited per state (Off / On)
        let states = item.kind == TouchKind::Button;
        if !states {
            self.edit_on = false;
        }
        if states {
            let items = [(false, t("Off")), (true, t("On"))];
            Segmented::new(&items).show(ui, &mut self.edit_on);
            ui.add_space(theme::SP_XS);
        }
        let on_tab = states && self.edit_on;
        form(ui, "touch_props", |f| {
            if on_tab {
                let off = OffLook {
                    label: &item.label,
                    text_size: item.text_size,
                    text_color: item.text_color,
                    color: item.color,
                };
                on_look_rows(f, off, &mut item.on, ("touch", sel), &mut pick_img);
            } else {
                f.row(t("Label"), |ui| {
                    ui.add(
                        egui::TextEdit::multiline(&mut item.label)
                            .desired_rows(1)
                            .desired_width(ui.available_width())
                            .hint_text(t("Text – icons as :name:")),
                    );
                });
                f.row(t("Text size"), |ui| {
                    ui.add(text_size_value(&mut item.text_size));
                });
                f.tall_row(t("Text colour"), |ui| {
                    swatch_row(ui, &mut item.text_color, true);
                });
                f.tall_row(t("Color"), |ui| {
                    swatch_row(ui, &mut item.color, true);
                });
                if matches!(item.kind, TouchKind::Button | TouchKind::Label) {
                    f.row(t("Icon"), |ui| {
                        // inserts the icon into the text (move and scale it there)
                        let mut pick = None;
                        icon_picker(ui, ("touch_icon", sel), &mut pick);
                        if let Some(name) = pick {
                            push_icon(&mut item.label, &name);
                        }
                    });
                    f.row(t("Image"), |ui| {
                        if ui.button(t("Load …")).clicked() {
                            pick_img = true;
                        }
                        if item.image.is_some() && ui.button(t("Remove")).clicked() {
                            item.image = None;
                        }
                    });
                }
            }
            if matches!(item.kind, TouchKind::Button | TouchKind::Label) {
                f.row(t("Image fit"), |ui| {
                    let items = [(ImageFit::Fill, t("Fill")), (ImageFit::Fit, t("Fit"))];
                    Segmented::new(&items).show(ui, &mut item.image_fit);
                });
            }
            if !on_deck {
                f.row(t("Size"), |ui| {
                    ui.add(
                        egui::DragValue::new(&mut item.w)
                            .range(0.25..=40.0)
                            .speed(0.05)
                            .max_decimals(2),
                    );
                    ui.label("×");
                    ui.add(
                        egui::DragValue::new(&mut item.h)
                            .range(0.25..=40.0)
                            .speed(0.05)
                            .max_decimals(2),
                    );
                });
            }
            if item.kind.uses_fixtures() {
                f.row("", |ui| {
                    if ui
                        .add_enabled(
                            !cx.state.selected.is_empty(),
                            egui::Button::new(t("Use selection")),
                        )
                        .clicked()
                    {
                        item.fixtures = cx.state.selection_order.clone();
                    }
                });
            }
            if item.kind == TouchKind::Button {
                f.row(t("Style"), |ui| {
                    egui::ComboBox::from_id_salt(("touch_style", sel))
                        .selected_text(style_name(item.style))
                        .show_ui(ui, |ui| {
                            // a Stream Deck key has its own look or shows
                            // only the image
                            let deck = [ButtonStyle::Normal, ButtonStyle::Image];
                            for s in ButtonStyle::ALL {
                                if on_deck && !deck.contains(&s) {
                                    continue;
                                }
                                ui.selectable_value(&mut item.style, s, style_name(s));
                            }
                        });
                });
                f.row(t("Behaviour"), |ui| {
                    egui::ComboBox::from_id_salt(("touch_behaviour", sel))
                        .selected_text(if item.flash {
                            t("While held")
                        } else {
                            t("Toggle")
                        })
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut item.flash, false, t("Toggle"));
                            ui.selectable_value(&mut item.flash, true, t("While held"));
                        });
                });
                f.row(t("Long press"), |ui| {
                    ui.add(Toggle::new(&mut item.long_press, ""))
                        .on_hover_text(t("Only triggers when held – against accidental touches"));
                });
            }
            if item.kind == TouchKind::Color {
                f.row(t("Round"), |ui| {
                    ui.add(Toggle::new(&mut item.round, ""))
                        .on_hover_text(t("Round wheel or a field with the hue from left to right"));
                });
            }
            if item.kind == TouchKind::Fader {
                let mut horizontal = item.horizontal;
                f.row(t("Horizontal"), |ui| {
                    ui.add(Toggle::new(&mut horizontal, ""));
                });
                if horizontal != item.horizontal {
                    // turn it on its side: width and height swap
                    item.horizontal = horizontal;
                    std::mem::swap(&mut item.w, &mut item.h);
                }
            }
        });
        if pick_img {
            self.image_dialog = Some((ImageTarget::Item(page, sel, on_tab), pick_image(ui.ctx())));
        }

        let touch = &mut cx.engine.show_mut().touch;
        if remove {
            if let Some(p) = touch.page_mut(page) {
                p.items.retain(|i| i.id != sel);
            }
            touch.prune_images();
            cx.state.touch_sel = None;
            return;
        }
        if item != before {
            let image_changed = item.image != before.image || item.on.image != before.on.image;
            if let Some(slot) = touch
                .page_mut(page)
                .and_then(|p| p.items.iter_mut().find(|i| i.id == sel))
            {
                *slot = item;
            }
            if image_changed {
                touch.prune_images();
            }
        }
        if duplicate {
            match touch.duplicate(page, sel) {
                Some(id) => cx.state.touch_sel = Some(id),
                None => cx.state.error(t("No free key on this page")),
            }
        }
    }

    /// Take over the result of the image dialog.
    fn poll_image(&mut self, ctx: &egui::Context, cx: &mut ViewCtx<'_>) {
        let Some((target, rx)) = &self.image_dialog else {
            return;
        };
        let Ok(path) = rx.try_recv() else {
            return;
        };
        let target = *target;
        self.image_dialog = None;
        let Some(path) = path else {
            return;
        };
        match prepare_image(&path) {
            Ok(bytes) => {
                let name = path
                    .file_name()
                    .map_or_else(String::new, |n| n.to_string_lossy().to_string());
                let touch = &mut cx.engine.show_mut().touch;
                let id = touch.add_image(name, bytes);
                match target {
                    ImageTarget::Page(p) => {
                        if let Some(p) = touch.page_mut(p) {
                            p.background = Some(id);
                        }
                    }
                    ImageTarget::Item(p, i, on) => {
                        if let Some(it) = touch
                            .page_mut(p)
                            .and_then(|p| p.items.iter_mut().find(|x| x.id == i))
                        {
                            if on {
                                it.on.image = Some(id);
                            } else {
                                it.image = Some(id);
                            }
                        }
                    }
                }
                touch.prune_images();
                ctx.request_repaint();
            }
            Err(e) => cx.state.message = Some((e, true)),
        }
    }
}

/// “Add element” tile: icon and name.
fn add_tile(ui: &mut Ui, w: f32, kind: TouchKind, icon: &str, label: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 64.0), Sense::click_and_drag());
    let p = ui.painter();
    let fill = if resp.hovered() {
        theme::raised_hover()
    } else {
        theme::raised()
    };
    p.rect_filled(rect, theme::R_M, fill);
    p.rect_stroke(
        rect,
        theme::R_M,
        Stroke::new(1.0, theme::border()),
        StrokeKind::Inside,
    );
    let icon_c = pos2(rect.center().x, rect.top() + 24.0);
    let color = if resp.hovered() {
        theme::accent()
    } else {
        theme::text_dim()
    };
    match kind {
        TouchKind::Label => {
            p.text(
                icon_c,
                Align2::CENTER_CENTER,
                "Aa",
                egui::FontId::proportional(18.0),
                color,
            );
        }
        _ => icon_library::paint(p, icon_c, icon, 22.0, color),
    }
    p.text(
        pos2(rect.center().x, rect.bottom() - 13.0),
        Align2::CENTER_CENTER,
        label,
        theme::caption(),
        theme::text(),
    );
    resp.on_hover_text(t("Click to add, or drag onto the page"))
}

/// Color swatches (optionally with “none”). Returns `true` if changed.
/// Text size field (0 = automatic).
pub(crate) fn text_size_value(v: &mut f32) -> egui::DragValue<'_> {
    egui::DragValue::new(v)
        .range(0.0..=96.0)
        .speed(0.5)
        .custom_formatter(|v, _| {
            if v <= 0.0 {
                t("automatic").to_string()
            } else {
                format!("{v:.0}")
            }
        })
}

/// Append an icon token to a label.
pub(crate) fn push_icon(label: &mut String, name: &str) {
    if !label.is_empty() && !label.ends_with(char::is_whitespace) {
        label.push(' ');
    }
    label.push_str(&format!(":{name}:"));
}

/// Button back to the off look (shown only for parts the on look sets).
pub(crate) fn like_off(ui: &mut Ui, set: bool) -> bool {
    set && ui
        .add(IconButton::new(Icon::Reset).flat())
        .on_hover_text(t("Like off"))
        .clicked()
}

/// The off look an On look falls back to.
pub(crate) struct OffLook<'a> {
    pub label: &'a str,
    pub text_size: f32,
    pub text_color: Option<[u8; 3]>,
    pub color: Option<[u8; 3]>,
}

/// Rows of the On look (button on, pad playing): every part starts as in
/// the off look; changing it gives the state its own value. `pick_img` is
/// set when an image should be loaded.
pub(crate) fn on_look_rows(
    f: &mut crate::ui::widgets::dialog::Form<'_>,
    off: OffLook<'_>,
    on: &mut StateLook,
    id: impl std::hash::Hash,
    pick_img: &mut bool,
) {
    const RESET_W: f32 = 28.0;
    // room for the reset arrow
    let reset = |set: bool| if set { RESET_W + theme::SP_S } else { 0.0 };
    f.row(t("Label"), |ui| {
        ui.horizontal(|ui| {
            let mut l = on.label.clone().unwrap_or_else(|| off.label.to_string());
            let w = ui.available_width() - if on.label.is_some() { RESET_W } else { 0.0 };
            let r = ui.add(
                egui::TextEdit::multiline(&mut l)
                    .desired_rows(1)
                    .desired_width(w)
                    .hint_text(t("Text – icons as :name:")),
            );
            if r.changed() {
                on.label = Some(l);
            }
            if like_off(ui, on.label.is_some()) {
                on.label = None;
            }
        });
    });
    f.row(t("Text size"), |ui| {
        let mut v = on.text_size.unwrap_or(off.text_size);
        if ui.add(text_size_value(&mut v)).changed() {
            on.text_size = Some(v);
        }
        if like_off(ui, on.text_size.is_some()) {
            on.text_size = None;
        }
    });
    f.tall_row(t("Text colour"), |ui| {
        ui.horizontal_top(|ui| {
            let mut c = on.text_color.or(off.text_color);
            let room = ui.available_width() - reset(on.text_color.is_some());
            if swatches(ui, &mut c, false, room) {
                on.text_color = c;
            }
            if like_off(ui, on.text_color.is_some()) {
                on.text_color = None;
            }
        });
    });
    f.tall_row(t("Color"), |ui| {
        ui.horizontal_top(|ui| {
            let mut c = on.color.or(off.color);
            let room = ui.available_width() - reset(on.color.is_some());
            if swatches(ui, &mut c, false, room) {
                on.color = c;
            }
            if like_off(ui, on.color.is_some()) {
                on.color = None;
            }
        });
    });
    f.row(t("Icon"), |ui| {
        let mut pick = None;
        icon_picker(ui, ("look_icon_on", id), &mut pick);
        if let Some(name) = pick {
            let mut l = on.label.clone().unwrap_or_else(|| off.label.to_string());
            push_icon(&mut l, &name);
            on.label = Some(l);
        }
    });
    f.row(t("Image"), |ui| {
        if ui.button(t("Load …")).clicked() {
            *pick_img = true;
        }
        if like_off(ui, on.image.is_some()) {
            on.image = None;
        }
    });
}

pub(crate) fn swatch_row(ui: &mut Ui, value: &mut Option<[u8; 3]>, allow_none: bool) -> bool {
    let width = ui.available_width();
    swatches(ui, value, allow_none, width)
}

/// Color swatches in lines of at most `width`.
fn swatches(ui: &mut Ui, value: &mut Option<[u8; 3]>, allow_none: bool, width: f32) -> bool {
    const S: f32 = 16.0;
    const SPACE: f32 = 3.0;
    let mut changed = false;
    // Reserve the real height of all lines: a wrapping layout is centered in
    // its form row like a single line and would run into the next row.
    let count = COLORS.len() + 1 + usize::from(allow_none);
    let fit = ((width + SPACE) / (S + SPACE)).floor();
    let per_line = (fit.max(1.0) as usize).min(count);
    let lines = count.div_ceil(per_line);
    let length = |n: usize| n as f32 * (S + SPACE) - SPACE;
    let size = vec2(length(per_line), length(lines));
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    // (a little wider, so that rounding does not wrap early)
    let area = area.with_max_x(area.right() + 1.0);
    let layout = Layout::left_to_right(Align::Min).with_main_wrap(true);
    let mut line = ui.new_child(egui::UiBuilder::new().max_rect(area).layout(layout));
    line.scope(|ui| {
        ui.spacing_mut().item_spacing = vec2(SPACE, SPACE);
        if allow_none {
            let (r, resp) = ui.allocate_exact_size(vec2(S, S), Sense::click());
            let p = ui.painter();
            p.rect_stroke(
                r,
                3.0,
                Stroke::new(1.0, theme::border()),
                StrokeKind::Inside,
            );
            p.line_segment(
                [r.left_bottom(), r.right_top()],
                Stroke::new(1.0, theme::DANGER),
            );
            if value.is_none() {
                p.rect_stroke(
                    r.expand(2.0),
                    4.0,
                    Stroke::new(1.5, theme::text()),
                    StrokeKind::Outside,
                );
            }
            if resp.clicked() && value.is_some() {
                *value = None;
                changed = true;
            }
        }
        for c in COLORS {
            let (r, resp) = ui.allocate_exact_size(vec2(S, S), Sense::click());
            let p = ui.painter();
            p.rect_filled(r, 3.0, theme::rgb(c));
            if *value == Some(c) {
                p.rect_stroke(
                    r.expand(2.0),
                    4.0,
                    Stroke::new(1.5, theme::text()),
                    StrokeKind::Outside,
                );
            }
            if resp.clicked() && *value != Some(c) {
                *value = Some(c);
                changed = true;
            }
        }
        // own color
        let mut rgb = value.unwrap_or([255, 255, 255]);
        let custom = value.is_some_and(|v| !COLORS.contains(&v));
        let (r, resp) = ui.allocate_exact_size(vec2(S, S), Sense::click());
        {
            let p = ui.painter();
            if custom {
                p.rect_filled(r, 3.0, theme::rgb(rgb));
                p.rect_stroke(
                    r.expand(2.0),
                    4.0,
                    Stroke::new(1.5, theme::text()),
                    StrokeKind::Outside,
                );
            } else {
                p.rect_stroke(
                    r,
                    3.0,
                    Stroke::new(1.0, theme::border()),
                    StrokeKind::Inside,
                );
                p.text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    "+",
                    theme::caption(),
                    theme::text_dim(),
                );
            }
        }
        if resp.clicked() {
            egui::Popup::toggle_id(ui.ctx(), resp.id);
        }
        menu::dropdown(&resp, |ui| {
            ui.set_min_width(212.0);
            if crate::ui::widgets::color_picker::color_picker(ui, resp.id.with("picker"), &mut rgb)
            {
                *value = Some(rgb);
                changed = true;
            }
        });
    });
    changed
}

/// Button with the chosen icon; click opens the icon library.
pub(crate) fn icon_picker(ui: &mut Ui, id: impl std::hash::Hash, icon: &mut Option<String>) {
    let (rect, resp) = ui.allocate_exact_size(vec2(40.0, 28.0), Sense::click());
    let p = ui.painter();
    p.rect_filled(
        rect,
        theme::R_S,
        if resp.hovered() {
            theme::raised_hover()
        } else {
            theme::bg()
        },
    );
    p.rect_stroke(
        rect,
        theme::R_S,
        Stroke::new(1.0, theme::border()),
        StrokeKind::Inside,
    );
    match icon {
        Some(name) => icon_library::paint(p, rect.center(), name, 18.0, theme::text()),
        None => {
            p.text(
                rect.center(),
                Align2::CENTER_CENTER,
                "–",
                theme::body(),
                theme::text_faint(),
            );
        }
    }
    let _ = id;
    if resp.clicked() {
        egui::Popup::toggle_id(ui.ctx(), resp.id);
    }
    menu::dropdown(&resp, |ui| {
        ui.set_width(10.0 * 32.0);
        if ui.button(t("No icon")).clicked() {
            *icon = None;
            ui.close();
        }
        egui::ScrollArea::vertical()
            .max_height(280.0)
            .show(ui, |ui| {
                egui::Grid::new(resp.id.with("grid"))
                    .spacing(vec2(2.0, 2.0))
                    .show(ui, |ui| {
                        for (i, (name, _)) in icon_library::LIBRARY.iter().enumerate() {
                            let (r, cell) =
                                ui.allocate_exact_size(vec2(30.0, 30.0), Sense::click());
                            let on = icon.as_deref() == Some(*name);
                            if on || cell.hovered() {
                                ui.painter().rect_filled(r, 3.0, theme::raised_hover());
                            }
                            icon_library::paint(
                                ui.painter(),
                                r.center(),
                                name,
                                18.0,
                                if on { theme::accent() } else { theme::text() },
                            );
                            if cell.clicked() {
                                *icon = Some((*name).to_string());
                                ui.close();
                            }
                            if i % 10 == 9 {
                                ui.end_row();
                            }
                        }
                    });
            });
    });
}

/// Menu entry with the element's target (for debugging).
fn target_entry(ui: &mut Ui, show: &Show, item: &TouchItem) {
    let text = if item.kind.uses_fixtures() {
        let names: Vec<String> = item
            .fixtures
            .iter()
            .filter_map(|f| show.fixture(*f).map(|f| f.name.clone()))
            .collect();
        if names.is_empty() {
            t("no devices").to_string()
        } else {
            names.join(", ")
        }
    } else if matches!(item.kind, TouchKind::Label | TouchKind::Tracking) {
        return;
    } else {
        item_target(show, item)
    };
    ui.add(MenuItem::new(&crate::tr!("Target: {target}", target = text)).enabled(false));
    if !item.channels.is_empty() {
        let chans: Vec<String> = item
            .channels
            .iter()
            .map(|c| crate::mapping::channel_name(show, *c))
            .collect();
        for c in chans.iter().take(8) {
            ui.add(MenuItem::new(c).enabled(false));
        }
        if chans.len() > 8 {
            ui.add(
                MenuItem::new(&crate::tr!("… and {n} more", n = chans.len() - 8)).enabled(false),
            );
        }
    }
}

pub(crate) fn pick_image(ctx: &egui::Context) -> Receiver<Option<PathBuf>> {
    let (tx, rx) = std::sync::mpsc::channel();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let path = rfd::FileDialog::new()
            .set_title(t("Load image"))
            .add_filter(t("Images"), &["png", "jpg", "jpeg"])
            .pick_file();
        let _ = tx.send(path);
        ctx.request_repaint();
    });
    rx
}

/// Read an image and bring it to a sensible size (max. 1600 px).
pub(crate) fn prepare_image(path: &std::path::Path) -> Result<Vec<u8>, String> {
    let bytes = std::fs::read(path).map_err(|e| e.to_string())?;
    let img = image::load_from_memory(&bytes).map_err(|e| e.to_string())?;
    if img.width().max(img.height()) <= 1600 && bytes.len() < 1_500_000 {
        return Ok(bytes);
    }
    let img = img.resize(1600, 1600, image::imageops::FilterType::Triangle);
    let mut out = std::io::Cursor::new(Vec::new());
    if img.color().has_alpha() {
        img.write_to(&mut out, image::ImageFormat::Png)
    } else {
        img.to_rgb8().write_to(&mut out, image::ImageFormat::Jpeg)
    }
    .map_err(|e| e.to_string())?;
    Ok(out.into_inner())
}

fn add_page(cx: &mut ViewCtx<'_>) {
    let touch = &mut cx.engine.show_mut().touch;
    let n = touch.pages.len() + 1;
    let id = touch.add_page(crate::tr!("Page {n}", n = n));
    cx.state.touch_page = Some(id);
}

fn style_name(s: ButtonStyle) -> &'static str {
    match s {
        ButtonStyle::Normal => t("Normal"),
        ButtonStyle::Outline => t("Outline"),
        ButtonStyle::Switch => t("Switch"),
        ButtonStyle::Led => t("Status light"),
        ButtonStyle::Round => t("Round"),
        ButtonStyle::Image => t("Image only"),
    }
}

fn kind_name(k: TouchKind) -> &'static str {
    match k {
        TouchKind::Label => t("Label"),
        TouchKind::Button => t("Button"),
        TouchKind::Fader => t("Fader"),
        TouchKind::Knob => t("Knob"),
        TouchKind::Color => t("Color wheel"),
        TouchKind::Xy => t("XY pad"),
        TouchKind::Tracking => t("Live tracking"),
    }
}

/// Target of an element as text.
fn item_target(show: &Show, item: &TouchItem) -> String {
    match (mapping_of(item), item.control) {
        (Some(m), Some(_)) => {
            let (cat, target) = crate::mapping::describe_mapping(show, &m);
            format!("{cat}: {target}")
        }
        _ => t("no target").to_string(),
    }
}

fn item_title(item: &TouchItem) -> String {
    if item.label.is_empty() {
        kind_name(item.kind).to_string()
    } else {
        item.label.clone()
    }
}

/// Label: own or from the target.
pub(crate) fn display_label(show: &Show, item: &TouchItem) -> String {
    // older shows: empty label = name of the target
    let text = if item.label.is_empty() && item.auto_label && item.control.is_some() {
        let full = item_target(show, item);
        full.split_once(": ")
            .map_or(full.clone(), |x| x.1.to_string())
    } else {
        item.label.clone()
    };
    // older shows: separate icon above the text
    match &item.icon {
        Some(icon) if text.is_empty() => format!(":{icon}:"),
        Some(icon) => format!(":{icon}:\n{text}"),
        None => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mapping::TouchPick;
    use dmxcraft_core::mapping::SceneTarget;
    use dmxcraft_core::Step;

    #[test]
    fn pick_adds_scene_button_and_assigns_to_selection() {
        let mut show = Show::new("T", 8);
        let z = show.add_zone("A");
        let a = show.add_scene("Intro", Some(z), vec![Step::new(Vec::new())]);
        let mut e = Engine::new(show);
        let mut st = AppState::new(String::new());
        let scene = Control::Scene {
            target: SceneTarget::Scene { id: a },
        };
        apply_pick(
            &mut e,
            &mut st,
            TouchPick {
                control: Some(scene),
                ..Default::default()
            },
        );
        let page = &e.show().touch.pages[0];
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].label, "Intro");
        assert_eq!(page.items[0].control, Some(scene));

        // the selected element in edit mode gets the target
        st.mode = crate::state::Mode::Touch;
        st.touch_edit = true;
        apply_pick(
            &mut e,
            &mut st,
            TouchPick {
                control: Some(Control::Blackout),
                ..Default::default()
            },
        );
        let page = &e.show().touch.pages[0];
        assert_eq!(page.items.len(), 1);
        assert_eq!(page.items[0].control, Some(Control::Blackout));
    }

    /// Press at `from`, move to `to`: last position the field reported.
    fn drag_in_field(
        field: Rect,
        from: Pos2,
        to: Pos2,
        pos_in: fn(&Ui, &egui::Response, Rect) -> Option<(f32, f32)>,
    ) -> Option<(f32, f32)> {
        let ctx = egui::Context::default();
        let mut got = None;
        let press = |pos| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: Default::default(),
        };
        let frames = [
            vec![egui::Event::PointerMoved(from)],
            vec![press(from)],
            vec![egui::Event::PointerMoved(from.lerp(to, 0.5))],
            vec![egui::Event::PointerMoved(to)],
        ];
        for events in frames {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400.0, 400.0))),
                events,
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let rect = field.expand(30.0);
                let resp = ui.interact(rect, egui::Id::unique("f"), Sense::click_and_drag());
                got = pos_in(ui, &resp, field).or(got);
            });
            out.textures_delta.clear();
        }
        got
    }

    #[test]
    fn dragging_past_the_edge_reaches_the_edge() {
        let field = Rect::from_min_max(pos2(100.0, 100.0), pos2(200.0, 200.0));
        let at = |from, to| drag_in_field(field, from, to, field_pos);
        assert_eq!(at(pos2(150.0, 150.0), pos2(390.0, 10.0)), Some((1.0, 0.0)));
        assert_eq!(at(pos2(150.0, 150.0), pos2(20.0, 390.0)), Some((0.0, 1.0)));
        // started on the label above the field: nothing happens
        assert_eq!(at(pos2(150.0, 80.0), pos2(150.0, 150.0)), None);
    }

    #[test]
    fn the_wheel_gives_hue_around_and_saturation_outwards() {
        let field = Rect::from_min_max(pos2(50.0, 100.0), pos2(250.0, 200.0));
        let c = field.center();
        let at = |to| drag_in_field(field, c + vec2(1.0, 0.0), to, wheel_pos).unwrap();
        let near = |(h, s): (f32, f32), (h2, s2): (f32, f32)| {
            assert!((h - h2).abs() < 0.01 && (s - s2).abs() < 0.01, "{h} {s}");
        };
        // red on the right, a quarter further on top; half way = half as strong
        near(at(c + vec2(25.0, 0.0)), (0.0, 0.5));
        near(at(c + vec2(0.0, -50.0)), (0.25, 1.0));
        near(at(c + vec2(-50.0, 0.0)), (0.5, 1.0));
        // past the rim: held there
        near(at(c + vec2(0.0, 140.0)), (0.75, 1.0));
        // started beside the wheel, but inside the element
        let beside = pos2(60.0, 150.0);
        assert_eq!(drag_in_field(field, beside, c, wheel_pos), None);
        // the marker sits where the color was picked
        for (h, s) in [(0.0, 1.0), (0.3, 0.4), (0.8, 0.9)] {
            near(at(wheel_point(field, h, s)), (h, s));
            near(wheel_hue(wheel_color(h, s)), (h, s));
        }
        assert_eq!(wheel_color(0.0, 1.0), [255, 0, 0]);
        assert_eq!(wheel_color(2.0 / 3.0, 1.0), [0, 0, 255]);
        assert_eq!(wheel_color(0.4, 0.0), [255; 3]);
    }

    #[test]
    fn color_fields_of_older_shows_stay() {
        assert!(TouchItem::new(TouchKind::Color).round);
        let old: TouchItem = serde_json::from_str(r#"{"id":1,"kind":"color"}"#).unwrap();
        assert!(!old.round);
    }

    #[test]
    fn height_bar_only_with_a_target_and_room() {
        let mut show = Show::new("T", 1);
        let field = Rect::from_min_size(Pos2::ZERO, vec2(400.0, 280.0));
        assert_eq!(tracking_parts(&show, field), (field, None));
        let id = show.add_tracker("A", Vec::new());
        let (map, bar) = tracking_parts(&show, field);
        assert!(map.right() < bar.unwrap().left());
        let small = Rect::from_min_size(Pos2::ZERO, vec2(150.0, 280.0));
        assert_eq!(tracking_parts(&show, small), (small, None));
        let ctx = egui::Context::default();
        assert_eq!(current_target(&ctx, &show, 1), Some(id));
        let b = show.add_tracker("B", Vec::new());
        set_current_target(&ctx, 1, b);
        assert_eq!(current_target(&ctx, &show, 1), Some(b));
        show.remove_tracker(b);
        assert_eq!(current_target(&ctx, &show, 1), Some(id));
    }

    /// The color swatches need two lines in the edit bar: they stay within
    /// their row and clear of the rows above and below.
    #[test]
    fn swatches_stay_in_their_row() {
        for (width, allow_none) in [(300.0, true), (300.0, false), (260.0, true), (700.0, true)] {
            let ctx = egui::Context::default();
            theme::apply(&ctx);
            let mut rows: Vec<Rect> = Vec::new();
            let mut drawn: Vec<Rect> = Vec::new();
            for _ in 0..3 {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 600.0))),
                    ..Default::default()
                };
                rows.clear();
                let mut out = ctx.run_ui(input, |ui| {
                    form(ui, "swatches", |f| {
                        for k in 0..4 {
                            if k == 1 || k == 2 {
                                f.tall_row("Row", |ui| {
                                    swatch_row(ui, &mut None, allow_none);
                                    rows.push(ui.min_rect());
                                });
                            } else {
                                f.row("Row", |ui| {
                                    icon_picker(ui, k, &mut None);
                                    rows.push(ui.min_rect());
                                });
                            }
                        }
                    });
                });
                out.textures_delta.clear();
                // the swatches themselves (16 × 16)
                drawn = out
                    .shapes
                    .iter()
                    .filter_map(|s| match &s.shape {
                        Shape::Rect(r) if r.rect.size() == vec2(16.0, 16.0) => Some(r.rect),
                        _ => None,
                    })
                    .collect();
            }
            for pair in rows.windows(2) {
                let gap = pair[1].top() - pair[0].bottom();
                assert!(gap >= 4.0, "gap of {gap} at a width of {width}");
                // no empty space around two lines (three in a narrow window)
                let most = if width < 300.0 { 54.0 } else { 36.0 };
                let height = pair[1].height();
                assert!(height <= most, "row of {height} at a width of {width}");
            }
            assert_eq!(
                drawn.len(),
                2 * (COLORS.len() + 1 + usize::from(allow_none))
            );
            for r in drawn {
                assert!(
                    rows[1..3]
                        .iter()
                        .any(|row| row.expand(0.5).contains_rect(r)),
                    "swatch outside its row at a width of {width}"
                );
                assert!(r.right() <= width);
            }
        }
    }

    #[test]
    fn programmer_fader_becomes_fixed_channels() {
        let mut e = Engine::new(Show::new("T", 8));
        let mut st = AppState::new(String::new());
        let ch = ChannelRef {
            fixture: FixtureId(3),
            channel: 1,
        };
        apply_pick(
            &mut e,
            &mut st,
            TouchPick {
                kind: TouchKind::Fader,
                control: Some(Control::Ui {
                    key: 1,
                    fader: true,
                }),
                name: Some(("Programmer".into(), "Dimmer".into())),
                channels: vec![ch],
                ..Default::default()
            },
        );
        let item = &e.show().touch.pages[0].items[0];
        assert_eq!(item.control, Some(Control::Channels));
        assert_eq!(item.channels, vec![ch]);
        assert_eq!(item.kind, TouchKind::Fader);
    }
}
