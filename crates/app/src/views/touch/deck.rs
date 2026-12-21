//! Stream Deck pages in the Touch tab: the device with its keys, to operate
//! them and to arrange them (click an empty key to add one, drag to move or
//! swap).

use std::collections::HashMap;

use dmxcraft_core::mapping::{Control, SceneTarget};
use dmxcraft_core::touch::{DeckGrid, DeckSlot, TouchItem, TouchKind, TouchLayout};
use dmxcraft_core::{SceneId, Show, ZoneId};
use eframe::egui::{self, pos2, vec2, Rect, Sense, Stroke, StrokeKind, Ui};

use super::*;
use crate::stream_deck::look::{paint_dial, paint_key, shows_page, KeyLook};
use crate::stream_deck::{go_to, grid_of};

/// Grids of the known devices.
pub(crate) const GRIDS: [(DeckGrid, &str); 7] = [
    (grid(3, 2, 0), "Mini"),
    (grid(4, 2, 0), "Neo"),
    (grid(4, 2, 4), "+"),
    (grid(5, 3, 0), "MK.2"),
    (grid(8, 4, 0), "XL"),
    (grid(9, 4, 6), "+ XL"),
    (grid(3, 1, 0), "Pedal"),
];

const fn grid(cols: u8, rows: u8, dials: u8) -> DeckGrid {
    DeckGrid { cols, rows, dials }
}

/// Largest key on the screen (pixels at 100 %).
const KEY_MAX: f32 = 144.0;
/// Sizes relative to the key: gap, margin of the body, height of the dials.
const KEY_GAP: f32 = 0.14;
const BODY_PAD: f32 = 0.24;
const DIAL_H: f32 = 0.55;

/// “5 × 3”, rows first as printed on the box: “3 × 5 – MK.2”.
fn grid_name(g: DeckGrid) -> String {
    let size = format!("{} × {}", g.rows, g.cols);
    match GRIDS.iter().find(|(k, _)| *k == g) {
        Some((_, name)) => format!("{size}  –  {name}"),
        None if g.dials > 0 => {
            crate::tr!("{size}, {n} dials", size = size, n = g.dials)
        }
        None => size,
    }
}

/// Menu entries for a new page.
pub(crate) fn new_page_menu(ui: &mut Ui, cx: &mut ViewCtx<'_>) {
    menu::begin(ui);
    if menu::item(ui, MenuItem::new(t("Free page")).icon(Icon::ArrangeGrid)) {
        add_page(cx);
    }
    menu::sub(
        ui,
        MenuItem::new(t("Stream Deck page")).icon(Icon::StreamDeck),
        |ui| {
            // connected devices first
            let mut own: Vec<(DeckGrid, &'static str)> = Vec::new();
            for d in &cx.state.decks {
                let g = (grid_of(d.info.model), d.info.model.name);
                if !own.contains(&g) {
                    own.push(g);
                }
            }
            let mut pick = None;
            for (g, name) in &own {
                if menu::item(ui, MenuItem::new(name)) {
                    pick = Some(*g);
                }
            }
            if !own.is_empty() {
                menu::separator(ui);
            }
            for (g, _) in GRIDS {
                if menu::item(ui, MenuItem::new(&grid_name(g))) {
                    pick = Some(g);
                }
            }
            if let Some(g) = pick {
                add_deck_page(cx, g);
            }
        },
    );
}

fn add_deck_page(cx: &mut ViewCtx<'_>, g: DeckGrid) {
    let touch = &mut cx.engine.show_mut().touch;
    let n = 1 + touch.pages.iter().filter(|p| p.deck.is_some()).count();
    let id = touch.add_deck_page(crate::tr!("Deck {n}", n = n), g);
    cx.state.touch_page = Some(id);
    cx.state.touch_sel = None;
}

/// A button for a scene, named and colored like it.
pub(crate) fn scene_button(show: &Show, id: SceneId) -> Option<TouchItem> {
    let s = show.scene(id)?;
    let mut item = TouchItem::new(TouchKind::Button);
    item.control = Some(Control::Scene {
        target: SceneTarget::Scene { id },
    });
    item.label = s.name.clone();
    item.color = s.color;
    item.flash = s.settings.flash;
    Some(item)
}

/// Put the scenes of a bank on the free keys, in order. Scenes that already
/// have a key on the page are left out. Returns how many found no key.
fn fill_from_bank(show: &mut Show, page: u32, bank: ZoneId) -> usize {
    let on_page: Vec<Option<Control>> = show
        .touch
        .page(page)
        .map(|p| p.items.iter().map(|i| i.control).collect())
        .unwrap_or_default();
    let items: Vec<TouchItem> = show
        .scenes
        .iter()
        .filter(|s| s.zone == Some(bank) && !s.hidden)
        .filter_map(|s| scene_button(show, s.id))
        .filter(|i| !on_page.contains(&i.control))
        .collect();
    items
        .into_iter()
        .filter(|i| show.touch.add_item(page, i.clone()).is_none())
        .count()
}

/// Where the keys are on the screen.
pub(super) struct Geometry {
    grid: DeckGrid,
    body: Rect,
    key: f32,
}

impl Geometry {
    fn new(area: Rect, grid: DeckGrid, zoom: f32) -> Self {
        let (c, r) = (f32::from(grid.cols), f32::from(grid.rows));
        let w = c + (c - 1.0) * KEY_GAP + 2.0 * BODY_PAD;
        let mut h = r + (r - 1.0) * KEY_GAP + 2.0 * BODY_PAD;
        if grid.dials > 0 {
            h += KEY_GAP + DIAL_H;
        }
        let key = (area.width() / w)
            .min(area.height() / h)
            .min(KEY_MAX * zoom)
            .max(24.0);
        Self {
            grid,
            body: Rect::from_center_size(area.center(), vec2(w, h) * key),
            key,
        }
    }

    fn rect(&self, slot: DeckSlot) -> Rect {
        let k = self.key;
        let origin = self.body.min + vec2(BODY_PAD, BODY_PAD) * k;
        let step = k * (1.0 + KEY_GAP);
        match slot {
            DeckSlot::Key(c, r) => {
                Rect::from_min_size(origin + vec2(f32::from(c), f32::from(r)) * step, vec2(k, k))
            }
            DeckSlot::Dial(d) => {
                let n = f32::from(self.grid.dials);
                let gap = k * KEY_GAP;
                let w = (self.body.width() - 2.0 * BODY_PAD * k - (n - 1.0) * gap) / n;
                Rect::from_min_size(
                    pos2(
                        origin.x + f32::from(d) * (w + gap),
                        origin.y + f32::from(self.grid.rows) * step,
                    ),
                    vec2(w, k * DIAL_H),
                )
            }
        }
    }

    fn radius(&self) -> f32 {
        self.key * 0.11
    }

    fn slot_at(&self, pos: Pos2) -> Option<DeckSlot> {
        let half = self.key * KEY_GAP * 0.5;
        self.grid
            .slots()
            .find(|s| self.rect(*s).expand(half).contains(pos))
    }
}

/// Neighbor key for the arrow keys.
fn neighbor(g: DeckGrid, slot: DeckSlot, dx: i32, dy: i32) -> Option<DeckSlot> {
    let add = |v: u8, d: i32| u8::try_from(i32::from(v) + d).ok();
    let to = match slot {
        DeckSlot::Key(c, r) => DeckSlot::Key(add(c, dx)?, add(r, dy)?),
        DeckSlot::Dial(d) if dy == 0 => DeckSlot::Dial(add(d, dx)?),
        DeckSlot::Dial(_) => return None,
    };
    g.contains(to).then_some(to)
}

fn deck_grid_of(touch: &TouchLayout, page: Option<u32>) -> Option<DeckGrid> {
    touch.page(page?)?.deck
}

impl TouchView {
    /// Is a Stream Deck page shown? Then its grid.
    pub(super) fn shown_deck(cx: &ViewCtx<'_>) -> Option<DeckGrid> {
        deck_grid_of(&cx.engine.show().touch, cx.state.touch_page)
    }

    /// The keys of a Stream Deck page.
    pub(super) fn deck_page(
        &mut self,
        ui: &mut Ui,
        cx: &mut ViewCtx<'_>,
        page_id: u32,
        area: Rect,
        editing: bool,
    ) {
        let Some(page) = cx.engine.show().touch.page(page_id).cloned() else {
            return;
        };
        let Some(grid) = page.deck else {
            return;
        };
        let geo = Geometry::new(area.shrink(theme::SP_S), grid, self.zoom);
        let p = ui.painter().with_clip_rect(area);
        let bg = ui.interact(area, ui.scope_id().with("deck_background"), Sense::click());
        if let Some(c) = page.background_color {
            p.rect_filled(area, 0.0, theme::rgb(c));
        }
        p.rect_filled(geo.body, geo.key * 0.2, theme::KEY_BODY);

        // the selection only holds keys that are shown
        {
            let st = &mut *cx.state;
            st.touch_multi
                .retain(|id| page.visible_items().any(|i| i.id == *id));
            match st.touch_sel {
                Some(s) if !page.visible_items().any(|i| i.id == s) => {
                    st.touch_sel = st.touch_multi.first().copied();
                }
                Some(s) if !st.touch_multi.contains(&s) => st.touch_multi = vec![s],
                None => st.touch_multi.clear(),
                _ => {}
            }
        }
        if editing && bg.clicked() {
            cx.state.touch_sel = None;
            cx.state.touch_multi.clear();
        }
        let additive = ui.input(|i| i.modifiers.shift || i.modifiers.command);
        let states: HashMap<u64, bool> = crate::mapping::ui_states(ui.ctx());
        let multi = cx.state.touch_multi.clone();
        let mut edit = Edit::default();
        for slot in grid.slots() {
            let rect = geo.rect(slot);
            let id = ui.make_persistent_id(("deck_slot", page_id, slot));
            let Some(item) = page.deck_item(slot) else {
                self.empty_slot(ui, &p, &geo, rect, id, editing.then_some(slot), &mut edit);
                continue;
            };
            let preview = editing && self.edit_on && cx.state.touch_sel == Some(item.id);
            let on = preview
                || shows_page(item, Some(page_id))
                    .unwrap_or_else(|| button_on(cx.engine, cx.state, &states, item));
            let value = item_value(cx.engine, cx.state, item);
            let mut look = KeyLook::of(cx.engine.show(), item, on, value);
            let tex = item
                .in_state(on)
                .image
                .and_then(|i| self.texture(ui.ctx(), cx.engine.show(), i));
            let resp = ui.interact(rect, id, Sense::click_and_drag());
            if !editing {
                match slot {
                    DeckSlot::Key(..) => {
                        let (pressed, hold) = self.press_button(ui, cx, item, &resp);
                        look = look.pressed(pressed, hold);
                    }
                    DeckSlot::Dial(_) => turn_dial(cx, item, value, &resp),
                }
            }
            match slot {
                DeckSlot::Key(..) => paint_key(&p, rect, geo.radius(), &look, tex.as_ref()),
                DeckSlot::Dial(_) => paint_dial(&p, rect, geo.radius(), &look),
            }
            if !editing {
                continue;
            }
            if item.control.is_none() {
                let r = geo.key * 0.05;
                p.circle_filled(rect.right_top() + vec2(-2.6 * r, 2.6 * r), r, theme::DANGER);
            }
            let sel = multi.contains(&item.id);
            if sel || resp.hovered() {
                p.rect_stroke(
                    rect.expand(2.0),
                    geo.radius() + 2.0,
                    Stroke::new(if sel { 2.0 } else { 1.0 }, theme::accent()),
                    StrokeKind::Outside,
                );
            }
            if resp.drag_started() {
                self.deck_drag = Some(item.id);
                select_only(cx.state, item.id);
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
            let group = if sel && multi.len() > 1 {
                multi.clone()
            } else {
                vec![item.id]
            };
            menu::context(&resp, |ui| edit.menu(ui, cx, item, group));
        }
        if editing {
            self.drag_key(ui, &p, cx, &geo, &page, &mut edit);
            if !ui.ctx().egui_wants_keyboard_input() {
                edit.keyboard(ui, cx, grid, &page);
            }
        } else {
            self.deck_drag = None;
        }
        edit.apply(cx, page_id);
        #[cfg(test)]
        {
            self.deck_geometry = Some(geo);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn empty_slot(
        &self,
        ui: &Ui,
        p: &egui::Painter,
        geo: &Geometry,
        rect: Rect,
        id: egui::Id,
        editing: Option<DeckSlot>,
        edit: &mut Edit,
    ) {
        p.rect_filled(rect, geo.radius(), theme::KEY_BG);
        let Some(slot) = editing else {
            return;
        };
        let resp = ui.interact(rect, id, Sense::click());
        let idle = self.deck_drag.is_none();
        if resp.hovered() && idle {
            let c = rect.center();
            icon_library::paint(p, c, "plus", geo.key * 0.3, theme::KEY_NEUTRAL);
            p.rect_stroke(
                rect,
                geo.radius(),
                Stroke::new(1.0, theme::KEY_NEUTRAL),
                StrokeKind::Inside,
            );
        }
        if resp.clicked() {
            edit.add = Some(slot);
        }
        resp.on_hover_text(match slot {
            DeckSlot::Key(..) => t("Add a button"),
            DeckSlot::Dial(_) => t("Add a dial"),
        });
    }

    /// Key being dragged: outline of the target, moved when released.
    fn drag_key(
        &mut self,
        ui: &Ui,
        p: &egui::Painter,
        cx: &ViewCtx<'_>,
        geo: &Geometry,
        page: &dmxcraft_core::touch::TouchPage,
        edit: &mut Edit,
    ) {
        let Some(item) = self
            .deck_drag
            .and_then(|id| page.items.iter().find(|i| i.id == id))
        else {
            self.deck_drag = None;
            return;
        };
        let (pos, down) = ui.input(|i| (i.pointer.interact_pos(), i.pointer.primary_down()));
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
        let target = pos.and_then(|pos| geo.slot_at(pos));
        if let Some(slot) = target {
            let ok = slot.kind() == item.kind;
            p.rect_stroke(
                geo.rect(slot),
                geo.radius(),
                Stroke::new(2.0, if ok { theme::OK } else { theme::DANGER }),
                StrokeKind::Outside,
            );
            if !down && ok {
                edit.moved = Some((item.id, slot));
            }
        }
        if let Some(pos) = pos {
            // the key hangs on the pointer
            let r = Rect::from_center_size(pos, vec2(geo.key, geo.key) * 0.7);
            let look = KeyLook::of(cx.engine.show(), item, false, 0.0);
            let top = ui.ctx().layer_painter(egui::LayerId::new(
                egui::Order::Tooltip,
                egui::Id::unique("deck_drag"),
            ));
            paint_key(&top, r, geo.radius() * 0.7, &look, None);
        }
        if !down {
            self.deck_drag = None;
        }
    }

    /// Settings of a Stream Deck page (nothing selected).
    pub(super) fn deck_panel(&mut self, ui: &mut Ui, cx: &mut ViewCtx<'_>, page: u32) {
        let Some(before) = deck_grid_of(&cx.engine.show().touch, Some(page)) else {
            return;
        };
        let mut g = before;
        let remote_before = cx
            .engine
            .show()
            .touch
            .page(page)
            .is_some_and(|p| p.deck_in_remote);
        let mut in_remote = remote_before;
        section_header(ui, t("Stream Deck"), |_| {});
        form(ui, "deck_page", |f| {
            f.row(t("Keys"), |ui| {
                egui::ComboBox::from_id_salt("deck_grid")
                    .selected_text(grid_name(g))
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        for (k, _) in GRIDS {
                            ui.selectable_value(&mut g, k, grid_name(k));
                        }
                    });
            });
            f.row(t("Rows × columns"), |ui| {
                ui.add(egui::DragValue::new(&mut g.rows).range(1..=DeckGrid::MAX));
                ui.label("×");
                ui.add(egui::DragValue::new(&mut g.cols).range(1..=DeckGrid::MAX));
            });
            f.row(t("Dials"), |ui| {
                ui.add(egui::DragValue::new(&mut g.dials).range(0..=DeckGrid::MAX));
            });
            f.row(t("In web remote"), |ui| {
                ui.add(Toggle::new(&mut in_remote, "")).on_hover_text(t(
                    "Also offer this page on phones and tablets (touch remote)",
                ));
            });
        });
        if in_remote != remote_before {
            if let Some(p) = cx.engine.show_mut().touch.page_mut(page) {
                p.deck_in_remote = in_remote;
            }
        }
        if g != before {
            cx.engine.show_mut().touch.set_deck_grid(page, g);
        }
        ui.add_space(theme::SP_S);
        let banks: Vec<(ZoneId, String)> = {
            let show = cx.engine.show();
            show.zones
                .iter()
                .filter(|z| {
                    show.scenes
                        .iter()
                        .any(|s| s.zone == Some(z.id) && !s.hidden)
                })
                .map(|z| (z.id, z.name.clone()))
                .collect()
        };
        let fill = ui
            .add_enabled(
                !banks.is_empty(),
                egui::Button::new(t("Fill from bank")).min_size(vec2(ui.available_width(), 0.0)),
            )
            .on_hover_text(t("Puts the scenes of a bank on the free keys"));
        menu::dropdown(&fill, |ui| {
            menu::begin(ui);
            for (id, name) in &banks {
                if menu::item(ui, MenuItem::new(name)) {
                    let left = fill_from_bank(cx.engine.show_mut(), page, *id);
                    if left > 0 {
                        cx.state
                            .info(tr!("No free key for {n} more scenes", n = left));
                    }
                }
            }
        });
        // ----- connected devices the page fits on -----
        let decks: Vec<_> = cx
            .state
            .decks
            .iter()
            .filter(|d| d.connected() && g.fits(grid_of(d.info.model)))
            .cloned()
            .collect();
        if decks.is_empty() {
            return;
        }
        ui.add_space(theme::SP_M);
        section_header(ui, t("Show on"), |_| {});
        for d in decks {
            let shown = d.page == Some(page);
            let r = ui.add(
                egui::Button::new(d.info.model.name)
                    .selected(shown)
                    .min_size(vec2(ui.available_width(), 0.0)),
            );
            if r.on_hover_text(&d.info.serial).clicked() {
                cx.state.deck_show = Some((d.info.serial.clone(), page));
            }
        }
    }

    /// A page key in the Touch tab changes the page shown here.
    pub(super) fn go_to_page(cx: &mut ViewCtx<'_>, target: dmxcraft_core::touch::DeckTarget) {
        // no device: all Stream Deck pages count
        let any = DeckGrid::new(u8::MAX, u8::MAX, 0);
        cx.state.touch_page = go_to(&cx.engine.show().touch, any, cx.state.touch_page, target);
    }
}

/// Turn a dial with the mouse (up or right = more).
fn turn_dial(cx: &mut ViewCtx<'_>, item: &TouchItem, value: f32, resp: &egui::Response) {
    let mut v = value;
    if resp.dragged() {
        let d = resp.drag_delta();
        v = (value + (d.x - d.y) / 160.0).clamp(0.0, 1.0);
    }
    if resp.double_clicked() {
        v = if value > 0.0 { 0.0 } else { 1.0 };
    }
    if (v - value).abs() <= f32::EPSILON {
        return;
    }
    cx.state.touch_values.insert(item.id, v);
    if let Some(m) = mapping_of(item) {
        let raw = (v * 127.0).round() as u8;
        cx.state.touch_fire.push((m, raw > 0, raw, true));
    }
}

/// Changes to a page, applied after drawing.
#[derive(Default)]
struct Edit {
    add: Option<DeckSlot>,
    moved: Option<(u32, DeckSlot)>,
    remove: Vec<u32>,
    duplicate: Vec<u32>,
    color: Option<(Vec<u32>, Option<[u8; 3]>)>,
}

impl Edit {
    fn menu(&mut self, ui: &mut Ui, cx: &ViewCtx<'_>, item: &TouchItem, group: Vec<u32>) {
        menu::begin(ui);
        if group.len() > 1 {
            menu::title(ui, &tr!("{n} items", n = group.len()));
        } else {
            menu::title(ui, &item_title(item));
            target_entry(ui, cx.engine.show(), item);
        }
        menu::separator(ui);
        if menu::item(ui, MenuItem::new(t("Duplicate")).icon(Icon::Copy)) {
            self.duplicate = group.clone();
        }
        if menu::item(ui, MenuItem::new(t("Delete")).icon(Icon::Trash)) {
            self.remove = group.clone();
        }
        menu::separator(ui);
        let mut c = item.color;
        if swatch_row(ui, &mut c, true) {
            self.color = Some((group, c));
            ui.close();
        }
    }

    /// Delete, Ctrl+A, arrow keys.
    fn keyboard(
        &mut self,
        ui: &Ui,
        cx: &mut ViewCtx<'_>,
        grid: DeckGrid,
        page: &dmxcraft_core::touch::TouchPage,
    ) {
        use egui::Key;
        let pressed = |k: Key| ui.input(|i| i.key_pressed(k));
        if self.remove.is_empty() && (pressed(Key::Delete) || pressed(Key::Backspace)) {
            self.remove = cx.state.touch_multi.clone();
        }
        if ui.input(|i| i.modifiers.command && i.key_pressed(Key::A)) {
            cx.state.touch_multi = page.visible_items().map(|i| i.id).collect();
            cx.state.touch_sel = cx.state.touch_multi.first().copied();
        }
        let dx = i32::from(pressed(Key::ArrowRight)) - i32::from(pressed(Key::ArrowLeft));
        let dy = i32::from(pressed(Key::ArrowDown)) - i32::from(pressed(Key::ArrowUp));
        let single = (cx.state.touch_multi.len() == 1)
            .then_some(cx.state.touch_sel)
            .flatten();
        if let (Some(id), true) = (single, dx != 0 || dy != 0) {
            self.moved = page
                .items
                .iter()
                .find(|i| i.id == id)
                .and_then(|i| grid.slot_of(i))
                .and_then(|s| neighbor(grid, s, dx, dy))
                .map(|to| (id, to));
        }
    }

    fn apply(self, cx: &mut ViewCtx<'_>, page: u32) {
        let st = &mut *cx.state;
        if let Some(slot) = self.add {
            let touch = &mut cx.engine.show_mut().touch;
            if let Some(id) = touch.add_deck_item(page, TouchItem::new(slot.kind()), slot) {
                select_only(st, id);
            }
        }
        if let Some((id, to)) = self.moved {
            cx.engine.show_mut().touch.move_deck_item(page, id, to);
        }
        if let Some((ids, c)) = self.color {
            if let Some(p) = cx.engine.show_mut().touch.page_mut(page) {
                for i in p.items.iter_mut().filter(|i| ids.contains(&i.id)) {
                    i.color = c;
                }
            }
        }
        if !self.remove.is_empty() {
            let touch = &mut cx.engine.show_mut().touch;
            if let Some(p) = touch.page_mut(page) {
                p.items.retain(|i| !self.remove.contains(&i.id));
            }
            touch.prune_images();
            st.touch_multi.retain(|i| !self.remove.contains(i));
            st.touch_sel = st.touch_multi.first().copied();
        }
        if !self.duplicate.is_empty() {
            let touch = &mut cx.engine.show_mut().touch;
            let copies: Vec<u32> = self
                .duplicate
                .iter()
                .filter_map(|id| touch.duplicate(page, *id))
                .collect();
            if copies.len() < self.duplicate.len() {
                st.error(t("No free key on this page"));
            }
            if !copies.is_empty() {
                st.touch_sel = copies.first().copied();
                st.touch_multi = copies;
            }
        }
    }
}

#[cfg(test)]
mod ui_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use dmxcraft_core::Step;

    #[test]
    fn bank_fills_the_free_keys_once() {
        let mut show = Show::new("T", 8);
        let z = show.add_zone("A");
        for n in 0..5 {
            show.add_scene(format!("S{n}"), Some(z), vec![Step::new(Vec::new())]);
        }
        let p = show.touch.add_deck_page("D", grid(3, 2, 0));
        show.touch
            .add_deck_item(p, TouchItem::default(), DeckSlot::Key(1, 0));
        assert_eq!(fill_from_bank(&mut show, p, z), 0);
        let page = show.touch.page(p).unwrap();
        assert_eq!(page.items.len(), 6);
        assert_eq!(page.deck_item(DeckSlot::Key(0, 0)).unwrap().label, "S0");
        assert_eq!(page.deck_item(DeckSlot::Key(2, 0)).unwrap().label, "S1");
        // again: every scene has its key already
        assert_eq!(fill_from_bank(&mut show, p, z), 0);
        assert_eq!(show.touch.page(p).unwrap().items.len(), 6);
        // a full page
        let small = show.touch.add_deck_page("E", grid(3, 1, 0));
        assert_eq!(fill_from_bank(&mut show, small, z), 2);
    }

    #[test]
    fn keys_fit_into_the_body_without_overlap() {
        for (g, _) in GRIDS {
            let area = Rect::from_min_size(pos2(10.0, 10.0), vec2(900.0, 500.0));
            let geo = Geometry::new(area, g, 1.0);
            assert!(area.expand(0.5).contains_rect(geo.body));
            let rects: Vec<Rect> = g.slots().map(|s| geo.rect(s)).collect();
            for (i, a) in rects.iter().enumerate() {
                assert!(geo.body.contains_rect(*a));
                assert!(rects[i + 1..].iter().all(|b| !a.intersects(*b)));
            }
            for s in g.slots() {
                assert_eq!(geo.slot_at(geo.rect(s).center()), Some(s));
            }
        }
    }

    #[test]
    fn arrow_keys_stay_on_the_grid() {
        let g = grid(3, 2, 2);
        let k = DeckSlot::Key;
        assert_eq!(neighbor(g, k(0, 0), 1, 0), Some(k(1, 0)));
        assert_eq!(neighbor(g, k(0, 0), -1, 0), None);
        assert_eq!(neighbor(g, k(2, 1), 0, 1), None);
        assert_eq!(
            neighbor(g, DeckSlot::Dial(0), 1, 0),
            Some(DeckSlot::Dial(1))
        );
        assert_eq!(neighbor(g, DeckSlot::Dial(0), 0, -1), None);
    }
}
