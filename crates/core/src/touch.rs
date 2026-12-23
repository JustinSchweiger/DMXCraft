//! Touch surface: freely arranged controls on pages (grid), stored in the
//! show. The surface runs in the “Touch” tab and in the web app of the
//! touch remote.
//!
//! Buttons, faders and knobs trigger a [`Control`] like a keyboard/MIDI
//! mapping. Color wheel and XY pad set live values of the assigned fixtures
//! (color channels or pan/tilt).
//!
//! A page with a [`DeckGrid`] is a Stream Deck page: one button per key (and
//! a knob per dial) instead of freely placed elements. Its elements are
//! ordinary [`TouchItem`]s of one cell; the dials form the row below the keys.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};

use crate::mapping::Control;
use crate::show::ChannelRef;
use crate::venue::model::Blob;
use crate::FixtureId;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TouchLayout {
    pub pages: Vec<TouchPage>,
    pub next_id: u32,
    /// Edge length of a grid cell (pixels at 100 %).
    pub cell: f32,
    /// Snap to the grid when moving and resizing.
    pub snap: bool,
    /// Show grid cells.
    pub show_grid: bool,
    /// Images for backgrounds and buttons.
    pub images: Vec<TouchImage>,
}

impl Default for TouchLayout {
    fn default() -> Self {
        Self {
            pages: Vec::new(),
            next_id: 1,
            cell: 72.0,
            snap: true,
            show_grid: true,
            images: Vec::new(),
        }
    }
}

/// An image of the touch surface (PNG/JPEG).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TouchImage {
    pub id: u32,
    pub name: String,
    pub data: Blob,
}

impl TouchLayout {
    pub fn is_empty(&self) -> bool {
        self.pages.is_empty()
    }

    /// Add an image; returns its ID.
    pub fn add_image(&mut self, name: impl Into<String>, data: Vec<u8>) -> u32 {
        let id = self.new_id();
        self.images.push(TouchImage {
            id,
            name: name.into(),
            data: Blob(data.into()),
        });
        id
    }

    pub fn image(&self, id: u32) -> Option<&TouchImage> {
        self.images.iter().find(|i| i.id == id)
    }

    /// Remove images no longer used.
    pub fn prune_images(&mut self) {
        let used: Vec<u32> = self
            .pages
            .iter()
            .flat_map(|p| {
                p.background.into_iter().chain(
                    p.items
                        .iter()
                        .flat_map(|i| i.image.into_iter().chain(i.on.image)),
                )
            })
            .collect();
        self.images.retain(|i| used.contains(&i.id));
    }

    fn new_id(&mut self) -> u32 {
        self.next_id = self.next_id.max(1);
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    /// Append a new page; returns its ID.
    pub fn add_page(&mut self, name: impl Into<String>) -> u32 {
        let id = self.new_id();
        self.pages.push(TouchPage {
            id,
            name: name.into(),
            items: Vec::new(),
            background: None,
            background_color: None,
            deck: None,
            deck_in_remote: false,
        });
        id
    }

    /// Append a new Stream Deck page; returns its ID.
    pub fn add_deck_page(&mut self, name: impl Into<String>, grid: DeckGrid) -> u32 {
        let id = self.add_page(name);
        if let Some(p) = self.page_mut(id) {
            p.deck = Some(grid);
        }
        id
    }

    /// Delete a page; keys that switched to it lose their target.
    pub fn remove_page(&mut self, id: u32) {
        self.pages.retain(|p| p.id != id);
        for i in self.pages.iter_mut().flat_map(|p| &mut p.items) {
            if matches!(i.control, Some(Control::DeckPage { target: DeckTarget::Page { id: to } }) if to == id)
            {
                i.control = None;
            }
        }
        self.prune_images();
    }

    /// Move a page to position `to` (clamped).
    pub fn move_page(&mut self, id: u32, to: usize) {
        let Some(from) = self.pages.iter().position(|p| p.id == id) else {
            return;
        };
        let page = self.pages.remove(from);
        let to = to.min(self.pages.len());
        self.pages.insert(to, page);
    }

    pub fn page(&self, id: u32) -> Option<&TouchPage> {
        self.pages.iter().find(|p| p.id == id)
    }

    pub fn page_mut(&mut self, id: u32) -> Option<&mut TouchPage> {
        self.pages.iter_mut().find(|p| p.id == id)
    }

    /// Insert an element on a page at the first free position. On a Stream
    /// Deck page it goes to the first free key (a fader or knob to the first
    /// free dial); `None` if there is no room or the page cannot hold it.
    pub fn add_item(&mut self, page: u32, mut item: TouchItem) -> Option<u32> {
        let pg = self.page(page)?;
        if pg.deck.is_some() {
            let slot = pg.free_slot(item.kind)?;
            return self.add_deck_item(page, item, slot);
        }
        let id = self.new_id();
        let p = self.page_mut(page)?;
        item.id = id;
        let (x, y) = p.free_spot(item.w, item.h);
        item.x = x;
        item.y = y;
        p.items.push(item);
        Some(id)
    }

    /// Put an element on a free key or dial of a Stream Deck page.
    pub fn add_deck_item(&mut self, page: u32, mut item: TouchItem, slot: DeckSlot) -> Option<u32> {
        let pg = self.page(page)?;
        let grid = pg.deck?;
        if !grid.contains(slot) || pg.deck_item(slot).is_some() {
            return None;
        }
        item.kind = slot.kind();
        (item.w, item.h) = (1.0, 1.0);
        (item.x, item.y) = grid.position(slot);
        item.id = self.new_id();
        let id = item.id;
        self.page_mut(page)?.items.push(item);
        Some(id)
    }

    /// Move an element of a Stream Deck page to another key (or dial); what
    /// is there takes its place.
    pub fn move_deck_item(&mut self, page: u32, item: u32, to: DeckSlot) -> bool {
        let Some(pg) = self.page_mut(page) else {
            return false;
        };
        let Some(grid) = pg.deck.filter(|g| g.contains(to)) else {
            return false;
        };
        let Some(from) = pg
            .items
            .iter()
            .find(|i| i.id == item)
            .and_then(|i| grid.slot_of(i))
        else {
            return false;
        };
        // keys hold buttons, dials hold knobs
        if from.kind() != to.kind() {
            return false;
        }
        let other = pg.deck_item(to).map(|i| i.id);
        for i in &mut pg.items {
            if i.id == item {
                (i.x, i.y) = grid.position(to);
            } else if Some(i.id) == other {
                (i.x, i.y) = grid.position(from);
            }
        }
        true
    }

    /// Change the grid of a Stream Deck page. Keys beyond a smaller grid are
    /// kept and come back when it grows again; the dials stay dials.
    pub fn set_deck_grid(&mut self, page: u32, grid: DeckGrid) {
        let Some(pg) = self.page_mut(page) else {
            return;
        };
        for i in &mut pg.items {
            if i.kind == TouchKind::Knob {
                i.y = f32::from(grid.rows);
            }
        }
        pg.deck = Some(grid);
    }

    /// Insert an element on a page at a given position; returns its ID.
    pub fn add_item_at(&mut self, page: u32, mut item: TouchItem, x: f32, y: f32) -> Option<u32> {
        self.page(page)?;
        let id = self.new_id();
        item.id = id;
        item.x = x.max(0.0);
        item.y = y.max(0.0);
        self.page_mut(page)?.items.push(item);
        Some(id)
    }

    /// Copy an element with a new ID (next to the original).
    pub fn duplicate(&mut self, page: u32, item: u32) -> Option<u32> {
        let copy = self
            .page(page)?
            .items
            .iter()
            .find(|i| i.id == item)?
            .clone();
        self.add_item(page, copy)
    }

    /// Remove elements whose scenes or fixtures no longer exist.
    pub fn retain(
        &mut self,
        scene_exists: impl Fn(crate::SceneId) -> bool,
        fixture_exists: impl Fn(FixtureId) -> bool,
    ) {
        for p in &mut self.pages {
            for i in &mut p.items {
                i.fixtures.retain(|f| fixture_exists(*f));
                i.channels.retain(|c| fixture_exists(c.fixture));
                let gone = match i.control {
                    Some(Control::Scene {
                        target: crate::mapping::SceneTarget::Scene { id },
                    }) => !scene_exists(id),
                    Some(Control::Fixture { id }) => !fixture_exists(id),
                    Some(Control::Channel { channel }) => !fixture_exists(channel.fixture),
                    _ => false,
                };
                if gone {
                    i.control = None;
                }
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TouchPage {
    pub id: u32,
    pub name: String,
    pub items: Vec<TouchItem>,
    /// Background image ([`TouchLayout::images`]).
    #[serde(default)]
    pub background: Option<u32>,
    #[serde(default)]
    pub background_color: Option<[u8; 3]>,
    /// Stream Deck page: the grid of its keys.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deck: Option<DeckGrid>,
    /// Stream Deck page: also offer it in the web remote (off, so that the
    /// device and the pages of a tablet stay apart).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub deck_in_remote: bool,
}

/// Keys (and dials) of a Stream Deck page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeckGrid {
    pub cols: u8,
    pub rows: u8,
    /// Dials below the keys (Stream Deck +).
    #[serde(default)]
    pub dials: u8,
}

/// A place on a Stream Deck page.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeckSlot {
    /// Column and row.
    Key(u8, u8),
    /// Number from the left.
    Dial(u8),
}

impl DeckSlot {
    /// What the slot holds.
    pub fn kind(self) -> TouchKind {
        match self {
            DeckSlot::Key(..) => TouchKind::Button,
            DeckSlot::Dial(_) => TouchKind::Knob,
        }
    }
}

/// Which page a [`Control::DeckPage`] key shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DeckTarget {
    Next,
    Previous,
    Page { id: u32 },
}

impl DeckGrid {
    /// Largest grid that can be set by hand.
    pub const MAX: u8 = 12;

    pub fn new(cols: u8, rows: u8, dials: u8) -> Self {
        Self { cols, rows, dials }
    }

    /// All places: keys row by row, then the dials.
    pub fn slots(self) -> impl Iterator<Item = DeckSlot> {
        (0..self.rows)
            .flat_map(move |r| (0..self.cols).map(move |c| DeckSlot::Key(c, r)))
            .chain((0..self.dials).map(DeckSlot::Dial))
    }

    pub fn contains(self, slot: DeckSlot) -> bool {
        match slot {
            DeckSlot::Key(c, r) => c < self.cols && r < self.rows,
            DeckSlot::Dial(d) => d < self.dials,
        }
    }

    /// Do all keys of this grid exist on a device with `other`?
    pub fn fits(self, other: DeckGrid) -> bool {
        self.cols <= other.cols && self.rows <= other.rows
    }

    /// Position (cells) of an element in a slot.
    pub fn position(self, slot: DeckSlot) -> (f32, f32) {
        match slot {
            DeckSlot::Key(c, r) => (f32::from(c), f32::from(r)),
            DeckSlot::Dial(d) => (f32::from(d), f32::from(self.rows)),
        }
    }

    /// The slot an element is in; `None` = beyond the grid (hidden).
    pub fn slot_of(self, item: &TouchItem) -> Option<DeckSlot> {
        let (x, y) = (item.x.round() as u8, item.y.round() as u8);
        let slot = match item.kind {
            TouchKind::Button => DeckSlot::Key(x, y),
            TouchKind::Knob => DeckSlot::Dial(x),
            _ => return None,
        };
        self.contains(slot).then_some(slot)
    }
}

impl TouchPage {
    /// Element on a key or dial of a Stream Deck page.
    pub fn deck_item(&self, slot: DeckSlot) -> Option<&TouchItem> {
        let grid = self.deck?;
        self.items.iter().find(|i| grid.slot_of(i) == Some(slot))
    }

    /// First free place for an element on a Stream Deck page. Faders and
    /// knobs prefer a dial and otherwise become a key.
    pub fn free_slot(&self, kind: TouchKind) -> Option<DeckSlot> {
        let grid = self.deck?;
        let free = |want: TouchKind| {
            grid.slots()
                .find(|s| s.kind() == want && self.deck_item(*s).is_none())
        };
        match kind {
            TouchKind::Button => free(TouchKind::Button),
            TouchKind::Fader | TouchKind::Knob => {
                free(TouchKind::Knob).or_else(|| free(TouchKind::Button))
            }
            _ => None,
        }
    }

    /// Is the page offered in the web remote?
    pub fn in_remote(&self) -> bool {
        self.deck.is_none() || self.deck_in_remote
    }

    /// Elements shown on the page (without those beyond a smaller grid).
    pub fn visible_items(&self) -> impl Iterator<Item = &TouchItem> {
        let grid = self.deck;
        self.items
            .iter()
            .filter(move |i| grid.is_none_or(|g| g.slot_of(i).is_some()))
    }

    /// Is the area (in cells) free?
    pub fn is_free(&self, x: f32, y: f32, w: f32, h: f32, except: Option<u32>) -> bool {
        const EPS: f32 = 0.001;
        self.items.iter().filter(|i| Some(i.id) != except).all(|i| {
            x + w <= i.x + EPS || i.x + i.w <= x + EPS || y + h <= i.y + EPS || i.y + i.h <= y + EPS
        })
    }

    /// First free position (row by row, 16 columns wide, whole cells).
    pub fn free_spot(&self, w: f32, h: f32) -> (f32, f32) {
        const COLS: f32 = 16.0;
        for y in 0..200 {
            let mut x = 0.0;
            while x + w <= COLS.max(w) {
                if self.is_free(x, y as f32, w, h, None) {
                    return (x, y as f32);
                }
                x += 1.0;
            }
        }
        (0.0, 0.0)
    }
}

/// Kind of an element.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TouchKind {
    /// Text only (heading).
    Label,
    #[default]
    Button,
    Fader,
    Knob,
    /// Color wheel: sets the color of the assigned fixtures.
    Color,
    /// XY pad: sets pan/tilt of the assigned fixtures.
    Xy,
    /// LIVE TRACKING: the room from above with the targets to drag.
    Tracking,
}

impl TouchKind {
    /// Default size in grid cells.
    pub fn default_size(self) -> (f32, f32) {
        match self {
            TouchKind::Label => (4.0, 1.0),
            TouchKind::Button => (2.0, 2.0),
            TouchKind::Fader => (1.0, 4.0),
            TouchKind::Knob => (2.0, 2.0),
            TouchKind::Color | TouchKind::Xy => (4.0, 4.0),
            TouchKind::Tracking => (6.0, 4.0),
        }
    }

    /// Does this element control fixtures directly (instead of a [`Control`])?
    pub fn uses_fixtures(self) -> bool {
        matches!(self, TouchKind::Color | TouchKind::Xy)
    }
}

/// An element of the touch surface. Position and size in grid cells.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TouchItem {
    pub id: u32,
    pub kind: TouchKind,
    /// Position and size in grid cells (fractions too without snapping).
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub label: String,
    /// Background color (`None` = default).
    pub color: Option<[u8; 3]>,
    /// Text color (`None` = matching the background).
    pub text_color: Option<[u8; 3]>,
    /// Background image ([`TouchLayout::images`]).
    pub image: Option<u32>,
    /// Icon from the icon library (name).
    pub icon: Option<String>,
    /// What is triggered (button, fader, knob).
    pub control: Option<Control>,
    /// Fixed channels for [`Control::Channels`].
    pub channels: Vec<ChannelRef>,
    /// Fixtures for color wheel and XY pad.
    pub fixtures: Vec<FixtureId>,
    /// Button only active while it is pressed.
    pub flash: bool,
    /// Text size (points, 0 = automatic).
    pub text_size: f32,
    /// Look of a button.
    pub style: ButtonStyle,
    /// Button only triggers after being held for [`LONG_PRESS_MS`] (against
    /// accidental touches).
    pub long_press: bool,
    /// Older shows: an empty label shows the name of the target. New
    /// elements show exactly their label (empty = no text).
    #[serde(default = "auto_label_default")]
    pub auto_label: bool,
    /// Fader lying on its side (moves left/right).
    pub horizontal: bool,
    /// Color wheel as a round wheel; older shows have a color field instead.
    pub round: bool,
    /// How the image fills the element.
    pub image_fit: ImageFit,
    /// Look while a button is on; unset parts are taken from the off look
    /// (the fields above).
    pub on: StateLook,
}

/// How an image fills its element.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ImageFit {
    /// Covers the whole element, cropped.
    #[default]
    Fill,
    /// Whole image visible, centered.
    Fit,
}

/// Look of a button in one state. `None` = as in the off state.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StateLook {
    pub label: Option<String>,
    pub color: Option<[u8; 3]>,
    pub text_color: Option<[u8; 3]>,
    pub text_size: Option<f32>,
    pub image: Option<u32>,
}

impl StateLook {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

fn auto_label_default() -> bool {
    true
}

/// Icon tokens in labels: `:name:` (name from the icon library).
pub fn label_tokens(label: &str) -> Vec<LabelPart<'_>> {
    let mut parts = Vec::new();
    let mut rest = label;
    while let Some(start) = rest.find(':') {
        let after = &rest[start + 1..];
        let Some(len) = after.find(':') else {
            break;
        };
        let name = &after[..len];
        let valid = !name.is_empty()
            && name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if valid {
            if start > 0 {
                parts.push(LabelPart::Text(&rest[..start]));
            }
            parts.push(LabelPart::Icon(name));
            rest = &after[len + 1..];
        } else {
            // not a token: keep the colon as text
            parts.push(LabelPart::Text(&rest[..start + 1]));
            rest = after;
        }
    }
    if !rest.is_empty() {
        parts.push(LabelPart::Text(rest));
    }
    parts
}

/// Part of a label: text or an icon (by name).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LabelPart<'a> {
    Text(&'a str),
    Icon(&'a str),
}

/// How long a long-press button has to be held (ms).
pub const LONG_PRESS_MS: u64 = 600;

/// Look of a touch button.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ButtonStyle {
    /// Filled surface, white frame when on.
    #[default]
    Normal,
    /// Only a frame in the element color, filled when on.
    Outline,
    /// Label with an on/off switch.
    Switch,
    /// Surface with a status light in the corner.
    Led,
    /// Round button.
    Round,
    /// Only the look of the state (color, image, text), no frame or marks.
    Image,
}

impl ButtonStyle {
    pub const ALL: [ButtonStyle; 6] = [
        ButtonStyle::Normal,
        ButtonStyle::Outline,
        ButtonStyle::Switch,
        ButtonStyle::Led,
        ButtonStyle::Round,
        ButtonStyle::Image,
    ];
}

impl Default for TouchItem {
    fn default() -> Self {
        Self::new(TouchKind::Button)
    }
}

impl TouchItem {
    pub fn new(kind: TouchKind) -> Self {
        let (w, h) = kind.default_size();
        Self {
            id: 0,
            kind,
            x: 0.0,
            y: 0.0,
            w,
            h,
            label: String::new(),
            color: None,
            text_color: None,
            image: None,
            icon: None,
            control: None,
            channels: Vec::new(),
            fixtures: Vec::new(),
            flash: false,
            text_size: 0.0,
            style: ButtonStyle::Normal,
            long_press: false,
            auto_label: false,
            horizontal: false,
            round: kind == TouchKind::Color,
            image_fit: ImageFit::Fill,
            on: StateLook::default(),
        }
    }

    /// The element as it looks in a state: when `on`, the parts of the on
    /// look replace those of the off look.
    pub fn in_state(&self, on: bool) -> Cow<'_, TouchItem> {
        if !on || self.kind != TouchKind::Button || self.on.is_empty() {
            return Cow::Borrowed(self);
        }
        let mut i = self.clone();
        let o = &self.on;
        if let Some(l) = &o.label {
            i.label = l.clone();
            i.auto_label = false;
            i.icon = None;
        }
        i.color = o.color.or(i.color);
        i.text_color = o.text_color.or(i.text_color);
        i.text_size = o.text_size.unwrap_or(i.text_size);
        i.image = o.image.or(i.image);
        Cow::Owned(i)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_look_falls_back_to_off_look() {
        let mut b = TouchItem::new(TouchKind::Button);
        b.label = "PLAY".into();
        b.color = Some([1, 2, 3]);
        b.image = Some(7);
        // no on look: the same element
        assert!(matches!(b.in_state(true), Cow::Borrowed(_)));
        b.on.label = Some("STOP".into());
        b.on.image = Some(8);
        let on = b.in_state(true);
        assert_eq!(on.label, "STOP");
        assert_eq!(on.image, Some(8));
        assert_eq!(on.color, Some([1, 2, 3]));
        assert_eq!(b.in_state(false).label, "PLAY");
        // other kinds have no states
        b.kind = TouchKind::Label;
        assert_eq!(b.in_state(true).label, "PLAY");
    }

    #[test]
    fn prune_keeps_on_images_and_old_items_load() {
        let mut t = TouchLayout::default();
        let page = t.add_page("A");
        let off = t.add_image("off", vec![1]);
        let on = t.add_image("on", vec![2]);
        let _unused = t.add_image("x", vec![3]);
        let mut b = TouchItem::new(TouchKind::Button);
        b.image = Some(off);
        b.on.image = Some(on);
        t.add_item(page, b);
        t.prune_images();
        assert_eq!(
            t.images.iter().map(|i| i.id).collect::<Vec<_>>(),
            vec![off, on]
        );
        let old: TouchItem = serde_json::from_str(r#"{"kind":"button","label":"A"}"#).unwrap();
        assert!(old.on.is_empty());
        assert_eq!(old.image_fit, ImageFit::Fill);
    }

    #[test]
    fn label_tokens_split_icons_and_text() {
        use super::LabelPart::{Icon, Text};
        assert_eq!(
            super::label_tokens(":sun: Licht: an :fire:"),
            vec![Icon("sun"), Text(" Licht:"), Text(" an "), Icon("fire")]
        );
        assert_eq!(super::label_tokens("12:30"), vec![Text("12:30")]);
        assert!(super::label_tokens("").is_empty());
    }

    #[test]
    fn old_items_keep_their_automatic_label() {
        let old: super::TouchItem = serde_json::from_str(r#"{"id":1,"kind":"button"}"#).unwrap();
        assert!(old.auto_label);
        assert!(!super::TouchItem::new(super::TouchKind::Button).auto_label);
    }

    #[test]
    fn pages_can_be_reordered() {
        let mut t = TouchLayout::default();
        let a = t.add_page("A");
        let b = t.add_page("B");
        let c = t.add_page("C");
        t.move_page(c, 0);
        assert_eq!(t.pages.iter().map(|p| p.id).collect::<Vec<_>>(), [c, a, b]);
        t.move_page(c, 99);
        assert_eq!(t.pages.iter().map(|p| p.id).collect::<Vec<_>>(), [a, b, c]);
    }

    #[test]
    fn deck_page_holds_one_element_per_key() {
        let mut t = TouchLayout::default();
        let p = t.add_deck_page("Deck", DeckGrid::new(3, 2, 1));
        for _ in 0..6 {
            assert!(t.add_item(p, TouchItem::new(TouchKind::Button)).is_some());
        }
        assert!(t.add_item(p, TouchItem::new(TouchKind::Button)).is_none());
        // no color wheel on a deck, a fader becomes the dial
        assert!(t.add_item(p, TouchItem::new(TouchKind::Color)).is_none());
        let dial = t.add_item(p, TouchItem::new(TouchKind::Fader)).unwrap();
        let page = t.page(p).unwrap();
        assert_eq!(page.deck_item(DeckSlot::Dial(0)).unwrap().id, dial);
        assert_eq!(
            page.deck_item(DeckSlot::Dial(0)).unwrap().kind,
            TouchKind::Knob
        );
        let k = |c, r| page.deck_item(DeckSlot::Key(c, r)).unwrap();
        assert_eq!((k(2, 1).w, k(2, 1).h), (1.0, 1.0));
        // moving swaps, a key never lands on a dial
        let (a, b) = (k(0, 0).id, k(2, 1).id);
        assert!(t.move_deck_item(p, a, DeckSlot::Key(2, 1)));
        assert!(!t.move_deck_item(p, a, DeckSlot::Dial(0)));
        assert!(!t.move_deck_item(p, a, DeckSlot::Key(3, 0)));
        let page = t.page(p).unwrap();
        assert_eq!(page.deck_item(DeckSlot::Key(2, 1)).unwrap().id, a);
        assert_eq!(page.deck_item(DeckSlot::Key(0, 0)).unwrap().id, b);
    }

    #[test]
    fn smaller_deck_grid_keeps_the_keys_beyond_it() {
        let mut t = TouchLayout::default();
        let p = t.add_deck_page("Deck", DeckGrid::new(5, 3, 2));
        let far = t
            .add_deck_item(p, TouchItem::default(), DeckSlot::Key(4, 2))
            .unwrap();
        let dial = t
            .add_deck_item(p, TouchItem::default(), DeckSlot::Dial(1))
            .unwrap();
        t.set_deck_grid(p, DeckGrid::new(3, 2, 2));
        let page = t.page(p).unwrap();
        assert_eq!(
            page.visible_items().map(|i| i.id).collect::<Vec<_>>(),
            [dial]
        );
        assert_eq!(page.deck_item(DeckSlot::Dial(1)).unwrap().id, dial);
        t.set_deck_grid(p, DeckGrid::new(5, 3, 2));
        let page = t.page(p).unwrap();
        assert_eq!(page.deck_item(DeckSlot::Key(4, 2)).unwrap().id, far);
    }

    #[test]
    fn deck_pages_load_and_deleted_pages_leave_no_target() {
        let mut t = TouchLayout::default();
        let a = t.add_deck_page("A", DeckGrid::new(5, 3, 0));
        let b = t.add_page("B");
        let mut i = TouchItem::new(TouchKind::Button);
        i.control = Some(Control::DeckPage {
            target: DeckTarget::Page { id: b },
        });
        t.add_item(a, i);
        let s = serde_json::to_string(&t).unwrap();
        let back: TouchLayout = serde_json::from_str(&s).unwrap();
        assert_eq!(back, t);
        // the web remote only offers a deck page when that is switched on
        assert!(!back.page(a).unwrap().in_remote());
        assert!(back.page(b).unwrap().in_remote());
        // ordinary pages are saved as before
        assert!(!serde_json::to_string(back.page(b).unwrap())
            .unwrap()
            .contains("deck"));
        t.remove_page(b);
        assert_eq!(t.pages[0].items[0].control, None);
    }

    #[test]
    fn items_find_free_spots() {
        let mut t = TouchLayout::default();
        let p = t.add_page("Page 1");
        let a = t.add_item(p, TouchItem::new(TouchKind::Button)).unwrap();
        let b = t.add_item(p, TouchItem::new(TouchKind::Button)).unwrap();
        let page = t.page(p).unwrap();
        let (ia, ib) = (&page.items[0], &page.items[1]);
        assert_ne!(a, b);
        assert_eq!((ia.x, ia.y), (0.0, 0.0));
        assert_eq!((ib.x, ib.y), (2.0, 0.0));
        assert!(!page.is_free(1.0, 1.0, 1.0, 1.0, None));
        assert!(page.is_free(1.0, 1.0, 1.0, 1.0, Some(a)));
        assert!(page.is_free(4.0, 0.0, 0.5, 0.5, None));
        let d = t.duplicate(p, a).unwrap();
        assert_eq!(t.page(p).unwrap().items.len(), 3);
        assert_ne!(d, a);
    }

    #[test]
    fn json_roundtrip_and_cleanup() {
        let mut t = TouchLayout::default();
        let p = t.add_page("A");
        let mut i = TouchItem::new(TouchKind::Button);
        i.control = Some(Control::Fixture { id: FixtureId(4) });
        i.color = Some([255, 0, 0]);
        t.add_item(p, i);
        let s = serde_json::to_string(&t).unwrap();
        let back: TouchLayout = serde_json::from_str(&s).unwrap();
        assert_eq!(back, t);
        let mut t2 = back;
        t2.retain(|_| true, |f| f != FixtureId(4));
        assert_eq!(t2.pages[0].items[0].control, None);
    }

    #[test]
    fn images_are_pruned_and_old_integer_positions_load() {
        let mut t = TouchLayout::default();
        let p = t.add_page("A");
        let img = t.add_image("bg.png", vec![1, 2, 3]);
        t.add_image("unused.png", vec![4]);
        t.page_mut(p).unwrap().background = Some(img);
        t.prune_images();
        assert_eq!(t.images.len(), 1);
        // older files: whole numbers
        let json = r#"{"pages":[{"id":1,"name":"A","items":[{"id":2,"kind":"button","x":1,"y":2,"w":2,"h":2}]}]}"#;
        let old: TouchLayout = serde_json::from_str(json).unwrap();
        assert_eq!(old.pages[0].items[0].x, 1.0);
        assert!(old.snap);
    }
}
