//! Stream Deck: runs the Stream Deck pages of the show on the connected
//! devices. The pages are touch pages with a key grid
//! ([`dmxcraft_core::touch::DeckGrid`]), so a key does what a touch button
//! does. The USB part is `dmxcraft_output::streamdeck`.
//!
//! Every frame [`Decks::update`] takes the key presses, triggers their
//! targets and notes which keys look different than what the device shows;
//! [`Decks::flush`] draws them once the engine is released.

pub mod look;
mod render;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::time::{Duration, Instant};

use dmxcraft_core::mapping::{Control, Mapping};
use dmxcraft_core::touch::{DeckGrid, DeckSlot, DeckTarget, TouchLayout, TouchPage, LONG_PRESS_MS};
use dmxcraft_core::Engine;
use dmxcraft_output::streamdeck::{DeckInfo, DeckState, Event, Model, StreamDecks, Target};
use eframe::{egui, egui_wgpu};

use crate::settings::Settings;
use crate::state::AppState;
use crate::views::touch::{button_on, item_value, mapping_of};
use look::{shows_page, KeyLook};
use render::{Job, KeyRenderer, Picture};

/// Change per click of a dial; finer while it is pressed.
const DIAL_STEP: f32 = 0.03;
const DIAL_FINE: f32 = 1.0 / 127.0;
/// Color of the Neo's touch sensors when there are pages to change to.
const SENSOR_ON: [u8; 3] = [90, 90, 90];

/// A connected device, for the settings and the Touch tab.
#[derive(Clone, Debug, PartialEq)]
pub struct DeckStatus {
    pub info: DeckInfo,
    /// Page it shows.
    pub page: Option<u32>,
}

impl DeckStatus {
    pub fn connected(&self) -> bool {
        self.info.state == DeckState::Connected
    }
}

/// Key grid of a device.
pub fn grid_of(m: &Model) -> DeckGrid {
    DeckGrid::new(m.cols, m.rows, m.dials)
}

/// A key that is being held.
struct Held {
    mapping: Mapping,
    since: Instant,
    /// Triggers only after being held for a while.
    long: bool,
    fired: bool,
}

/// What a device shows and what is held on it.
#[derive(Default)]
struct Unit {
    page: Option<u32>,
    held: HashMap<u8, Held>,
    dials_down: HashSet<u8>,
    /// Pictures the device has (or that are on their way).
    sent: HashMap<Target, Picture>,
    brightness: Option<u8>,
    sensors: Option<[u8; 3]>,
}

#[derive(Default)]
pub struct Decks {
    hub: Option<StreamDecks>,
    units: HashMap<String, Unit>,
    renderer: Option<KeyRenderer>,
    /// Pictures waiting to be drawn (the newest per place).
    waiting: BTreeMap<(String, Target), Job>,
}

/// Pages that fit on a device.
fn fitting(touch: &TouchLayout, device: DeckGrid) -> impl Iterator<Item = &TouchPage> {
    touch
        .pages
        .iter()
        .filter(move |p| p.deck.is_some_and(|g| g.fits(device)))
}

/// The page a device starts with: best one with exactly its grid, and one no
/// other device shows yet.
fn first_page(touch: &TouchLayout, device: DeckGrid, taken: &[u32]) -> Option<u32> {
    let exact = |p: &&TouchPage| {
        p.deck
            .is_some_and(|g| (g.cols, g.rows) == (device.cols, device.rows))
    };
    let free = |p: &&TouchPage| !taken.contains(&p.id);
    fitting(touch, device)
        .find(|p| exact(p) && free(p))
        .or_else(|| fitting(touch, device).find(free))
        .or_else(|| fitting(touch, device).find(exact))
        .or_else(|| fitting(touch, device).next())
        .map(|p| p.id)
}

/// Page after changing to `target` (stays if it does not fit).
pub fn go_to(
    touch: &TouchLayout,
    device: DeckGrid,
    current: Option<u32>,
    target: DeckTarget,
) -> Option<u32> {
    let ids: Vec<u32> = fitting(touch, device).map(|p| p.id).collect();
    let step = |d: usize| {
        let at = ids.iter().position(|i| Some(*i) == current)?;
        ids.get((at + d) % ids.len()).copied()
    };
    match target {
        DeckTarget::Next => step(1),
        DeckTarget::Previous => step(ids.len().saturating_sub(1)),
        DeckTarget::Page { id } => ids.contains(&id).then_some(id),
    }
    .or(current)
}

impl Unit {
    /// Release everything that is held (unplugged).
    fn release_all(&mut self, st: &mut AppState) {
        for h in self.held.drain().map(|(_, h)| h).filter(|h| h.fired) {
            st.touch_fire.push((h.mapping, false, 0, false));
        }
        self.dials_down.clear();
    }

    fn key(&mut self, e: &Engine, st: &mut AppState, grid: DeckGrid, index: u8, down: bool) {
        if !down {
            // also while locked: a flash scene must not get stuck
            if let Some(h) = self.held.remove(&index).filter(|h| h.fired) {
                st.touch_fire.push((h.mapping, false, 0, false));
            }
            return;
        }
        if st.playback_locked() || grid.cols == 0 {
            return;
        }
        let slot = DeckSlot::Key(index % grid.cols, index / grid.cols);
        let Some(item) = self
            .page
            .and_then(|p| e.show().touch.page(p))
            .and_then(|p| p.deck_item(slot))
        else {
            return;
        };
        let Some(mapping) = mapping_of(item) else {
            return;
        };
        let mut held = Held {
            mapping,
            since: Instant::now(),
            long: item.long_press,
            fired: false,
        };
        if !held.long {
            self.fire(e, st, grid, &mut held);
        }
        self.held.insert(index, held);
    }

    fn fire(&mut self, e: &Engine, st: &mut AppState, grid: DeckGrid, held: &mut Held) {
        held.fired = true;
        if let Control::DeckPage { target } = held.mapping.control {
            // changes the page of this device only
            self.page = go_to(&e.show().touch, grid, self.page, target);
            return;
        }
        st.touch_fire.push((held.mapping.clone(), true, 127, false));
    }

    /// Trigger keys that have been held long enough.
    fn long_presses(&mut self, e: &Engine, st: &mut AppState, grid: DeckGrid) {
        let due: Vec<u8> = self
            .held
            .iter()
            .filter(|(_, h)| h.long && !h.fired && held_for(h) >= 1.0)
            .map(|(k, _)| *k)
            .collect();
        for k in due {
            if let Some(mut h) = self.held.remove(&k) {
                self.fire(e, st, grid, &mut h);
                self.held.insert(k, h);
            }
        }
    }

    fn turn(&self, e: &Engine, st: &mut AppState, index: u8, ticks: i32) {
        if st.playback_locked() {
            return;
        }
        let Some(item) = self
            .page
            .and_then(|p| e.show().touch.page(p))
            .and_then(|p| p.deck_item(DeckSlot::Dial(index)))
        else {
            return;
        };
        let Some(m) = mapping_of(item) else {
            return;
        };
        let step = if self.dials_down.contains(&index) {
            DIAL_FINE
        } else {
            DIAL_STEP
        };
        let v = (item_value(e, st, item) + ticks as f32 * step).clamp(0.0, 1.0);
        st.touch_values.insert(item.id, v);
        let raw = (v * 127.0).round() as u8;
        st.touch_fire.push((m, raw > 0, raw, true));
    }
}

/// Share of the long press that is over.
fn held_for(h: &Held) -> f32 {
    h.since.elapsed().as_millis() as f32 / LONG_PRESS_MS as f32
}

impl Decks {
    /// Every frame before the mappings are evaluated.
    pub fn update(
        &mut self,
        ctx: &egui::Context,
        e: &Engine,
        st: &mut AppState,
        settings: &Settings,
    ) {
        if !settings.stream_deck_enabled {
            for u in self.units.values_mut() {
                u.release_all(st);
            }
            // dropping the hub lets go of the devices
            *self = Self::default();
            st.decks.clear();
            st.deck_goto = None;
            st.deck_show = None;
            return;
        }
        let hub = self.hub.get_or_insert_with(|| {
            let ctx = ctx.clone();
            StreamDecks::start(move || ctx.request_repaint())
        });
        // without Stream Deck pages the devices stay with Elgato's program
        let touch = &e.show().touch;
        hub.set_active(touch.pages.iter().any(|p| p.deck.is_some()));
        let devices = hub.devices();
        let grids: HashMap<&str, DeckGrid> = devices
            .iter()
            .map(|d| (d.serial.as_str(), grid_of(d.model)))
            .collect();

        // ----- input -----
        let mut turns: BTreeMap<(String, u8), i32> = BTreeMap::new();
        let events = hub.events();
        let any = !events.is_empty();
        for (serial, ev) in events {
            let grid = grids.get(serial.as_str()).copied();
            let unit = self.units.entry(serial.clone()).or_default();
            let page = |unit: &mut Unit, target| {
                if let Some(g) = grid {
                    unit.page = go_to(touch, g, unit.page, target);
                }
            };
            match ev {
                Event::Connected => {
                    // the device shows its logo: send everything again
                    unit.sent.clear();
                    unit.brightness = None;
                    unit.sensors = None;
                }
                Event::Gone => unit.release_all(st),
                Event::Key { index, down } => {
                    if let Some(g) = grid {
                        unit.key(e, st, g, index, down);
                    }
                }
                Event::Sensor { index, down: true } => page(
                    unit,
                    if index == 0 {
                        DeckTarget::Previous
                    } else {
                        DeckTarget::Next
                    },
                ),
                Event::Sensor { .. } => {}
                Event::Swipe { direction } => page(
                    unit,
                    if direction > 0 {
                        DeckTarget::Next
                    } else {
                        DeckTarget::Previous
                    },
                ),
                Event::DialPress { index, down } => {
                    if down {
                        unit.dials_down.insert(index);
                    } else {
                        unit.dials_down.remove(&index);
                    }
                }
                // add up: the new value only counts from the next frame on
                Event::DialTurn { index, ticks } => {
                    *turns.entry((serial, index)).or_default() += i32::from(ticks);
                }
            }
        }
        for ((serial, index), ticks) in turns {
            if let Some(u) = self.units.get(&serial) {
                u.turn(e, st, index, ticks);
            }
        }

        // ----- pages -----
        self.units.retain(|s, _| grids.contains_key(s.as_str()));
        let goto = st.deck_goto.take();
        let show_on = st.deck_show.take();
        for d in &devices {
            let grid = grid_of(d.model);
            let taken: Vec<u32> = self
                .units
                .iter()
                .filter(|(s, _)| **s != d.serial)
                .filter_map(|(_, u)| u.page)
                .collect();
            let unit = self.units.entry(d.serial.clone()).or_default();
            unit.long_presses(e, st, grid);
            if let Some(target) = goto {
                unit.page = go_to(touch, grid, unit.page, target);
            }
            if let Some((_, id)) = show_on.as_ref().filter(|(s, _)| *s == d.serial) {
                unit.page = go_to(touch, grid, unit.page, DeckTarget::Page { id: *id });
            }
            if !fitting(touch, grid).any(|p| Some(p.id) == unit.page) {
                unit.page = first_page(touch, grid, &taken);
            }
        }
        st.decks = devices
            .iter()
            .map(|d| DeckStatus {
                info: d.clone(),
                page: self.units.get(&d.serial).and_then(|u| u.page),
            })
            .collect();

        // ----- output -----
        let states = crate::mapping::ui_states(ctx);
        let mut holding = false;
        for d in devices.iter().filter(|d| d.state == DeckState::Connected) {
            let Some(unit) = self.units.get_mut(&d.serial) else {
                continue;
            };
            let brightness = settings.stream_deck_brightness(&d.serial);
            if unit.brightness != Some(brightness) {
                unit.brightness = Some(brightness);
                hub.set_brightness(&d.serial, brightness);
            }
            if d.model.sensors > 0 {
                let many = fitting(touch, grid_of(d.model)).nth(1).is_some();
                let color = if many { SENSOR_ON } else { [0; 3] };
                if unit.sensors != Some(color) {
                    unit.sensors = Some(color);
                    hub.set_sensors(&d.serial, color);
                }
            }
            holding |= unit.held.values().any(|h| h.long && !h.fired);
            for (target, size, picture) in pictures(e, st, &states, d.model, unit) {
                if unit.sent.get(&target) == Some(&picture) {
                    continue;
                }
                unit.sent.insert(target, picture.clone());
                self.waiting.insert(
                    (d.serial.clone(), target),
                    Job {
                        serial: d.serial.clone(),
                        target,
                        size,
                        picture,
                    },
                );
            }
        }
        if let Some(r) = &mut self.renderer {
            r.keep_images(|b| touch.images.iter().any(|i| i.data == *b));
        }
        if any {
            // the key shows its new state in the next frame
            ctx.request_repaint();
        }
        if holding {
            ctx.request_repaint_after(Duration::from_millis(30));
        }
    }

    /// Draw the changed keys and send finished ones (engine released).
    pub fn flush(&mut self, ctx: &egui::Context, rs: Option<&egui_wgpu::RenderState>) {
        let (Some(rs), Some(hub)) = (rs, &self.hub) else {
            return;
        };
        if self.waiting.is_empty() && self.renderer.as_ref().is_none_or(|r| !r.busy()) {
            return;
        }
        let renderer = self
            .renderer
            .get_or_insert_with(|| KeyRenderer::new(&rs.device));
        match renderer.finished(&rs.device) {
            Some(list) => {
                for done in list {
                    hub.set_image(&done.serial, done.target, done.image);
                }
            }
            None => {
                for u in self.units.values_mut() {
                    u.sent.clear();
                }
            }
        }
        if !renderer.busy() {
            let jobs = std::mem::take(&mut self.waiting).into_values().collect();
            renderer.start(&rs.device, &rs.queue, jobs);
        }
        if renderer.busy() {
            ctx.request_repaint_after(Duration::from_millis(5));
        }
    }
}

/// All pictures of a device with the page it shows.
fn pictures(
    e: &Engine,
    st: &AppState,
    states: &HashMap<u64, bool>,
    model: &Model,
    unit: &Unit,
) -> Vec<(Target, [u32; 2], Picture)> {
    let mut out = Vec::new();
    let show = e.show();
    let page = unit.page.and_then(|p| show.touch.page(p));
    let empty = || Box::new(KeyLook::empty());
    if model.key_px > 0 {
        for index in 0..model.keys() {
            let slot = DeckSlot::Key(index % model.cols, index / model.cols);
            let look = page.and_then(|p| p.deck_item(slot)).map(|item| {
                let on =
                    shows_page(item, unit.page).unwrap_or_else(|| button_on(e, st, states, item));
                let held = unit.held.get(&index);
                let hold = held.filter(|h| h.long && !h.fired).map(held_for);
                Box::new(KeyLook::of(show, item, on, 0.0).pressed(held.is_some(), hold))
            });
            out.push((
                Target::Key(index),
                [model.key_px; 2],
                Picture::Key(look.unwrap_or_else(empty)),
            ));
        }
    }
    let Some((w, h)) = model.strip else {
        return out;
    };
    if model.dials == 0 {
        let name = page.map_or_else(String::new, |p| p.name.clone());
        out.push((Target::Strip(0), [w, h], Picture::PageName(name)));
        return out;
    }
    let part = [w / u32::from(model.dials), h];
    for n in 0..model.dials {
        let picture = match page.and_then(|p| p.deck_item(DeckSlot::Dial(n))) {
            Some(item) => Picture::Dial(Box::new(KeyLook::of(
                show,
                item,
                false,
                item_value(e, st, item),
            ))),
            None => Picture::Key(empty()),
        };
        out.push((Target::Strip(n), part, picture));
    }
    out
}

#[cfg(test)]
mod tests;
