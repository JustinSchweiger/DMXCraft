//! Replace patched fixtures by another fixture type (another model, or the
//! same model in another DMX mode) and keep what was programmed for them.
//!
//! The fixture keeps its ID, so everything that points at the fixture stays
//! valid without any work: groups, effects (they act on channel kinds),
//! trackers, the stage plan, the 3D placement, fixture folders, touch XY pads.
//! What stores **channel indices** is translated by function:
//!
//! * the values of every step of every scene ([`crate::Step::values`]),
//! * programmer and live values of the engine ([`apply_to_engine`]),
//! * single channels and fixed channel lists of keyboard/MIDI mappings,
//!   touch elements and audio triggers.
//!
//! [`plan_replace`] only reads the show and says what will happen (new
//! addresses, what is carried over, approximated or dropped – grouped by
//! function); [`apply_replace`] executes the plan.
//!
//! # Rules
//!
//! * **Dimmer**: dimmer to dimmer; a fixture without a dimmer channel uses
//!   its virtual dimmer, in both directions.
//! * **Color mixing**: red, green, blue, white, amber and UV go to the same
//!   emitter. Emitters the new fixture lacks are mixed from what it has
//!   (white into R+G+B, amber into R+G); emitters only the new fixture has
//!   stay off. A color wheel becomes the mixed color of its slot, a mixed
//!   color the nearest slot of a color wheel.
//! * **Cyan, magenta, yellow** (generic channels with these names on a
//!   fixture without additive mixing): converted from and to mixed colors;
//!   flags only take light away, so the brightness of a mixed color is lost
//!   unless it goes to the dimmer.
//! * **Pan/tilt**: 8 and 16 bit are converted; if both types declare their
//!   range the angle from the center is kept, otherwise the percentage.
//!   Movement limits of the fixture are converted instead of the values.
//! * **Shutter/strobe**: open, closed and the strobe rate, using the ranges.
//! * **Color and gobo wheels**: slots are matched by name, then by color or
//!   slot number, otherwise the wheel is opened.
//! * **Zoom**: by the declared beam angles, otherwise the percentage.
//!   Focus, fog and fan keep their percentage.
//! * **Speed, programs, control and other channels**: only carried over if
//!   the new type has a channel of the same kind with the same name and the
//!   same ranges (typically: the same model in another mode).
//! * **Cells** (several channels of one kind): cell i goes to cell i; cells
//!   only the new fixture has repeat the last one, cells only the old one
//!   had are dropped.
//!
//! A new fixture can need something the old one gave for free: a dimmer that
//! has to be opened (the old one had none), a color (the old one was white)
//! or an open shutter. These values are added to every step that lights the
//! fixture (and to the steps of scenes whose effects light it) – dimmer and
//! color only where the old fixture was never programmed for them, so
//! layered scenes (a color bank over a dimmer bank) do not override each
//! other; otherwise the summary says what needs attention.
//!
//! # Not carried over
//!
//! * Value ranges of effect features (`Feature::min`/`max`) and MOVE FX
//!   shapes are shared by all fixtures of an effect and stay as they are.
//! * Lime and other emitters, prism, iris and frost have no channel kind:
//!   they only survive as identical channels (same name and ranges).
//! * Fine channels other than pan/tilt fine.
//! * A range a fixture file does not give is the default of
//!   [`crate::fixture::Physics`] and counts as declared.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use thiserror::Error;

use crate::engine::Engine;
use crate::fixture::{ChannelDef, ChannelKind as K, FixtureType, RangeEffect};
use crate::look::{nearest_slot, slot_color};
use crate::mapping::{channels_key, range_element, Control};
use crate::show::{
    ChannelRef, ChannelValue, EffectKind, FixtureId, FixtureLimits, PlanShape, Show,
};
use crate::wheel::matching_range;

const VDIM: u16 = ChannelRef::VIRTUAL_DIMMER;
/// Emitters of color mixing.
const MIX: [K; 6] = [K::Red, K::Green, K::Blue, K::White, K::Amber, K::Uv];
/// Kinds that keep their value if the new type has them too.
const SAME: [K; 3] = [K::Focus, K::Fog, K::Fan];
/// Kinds whose values only mean the same on an identical channel.
const NAMED: [K; 5] = [K::Speed, K::Program, K::Control, K::Generic, K::Laser];

/// Functions of a fixture, as shown in the summary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Function {
    Intensity,
    Color,
    Position,
    Shutter,
    Gobo,
    Zoom,
    Focus,
    Cells,
    Fog,
    Programs,
    Other,
}

impl Function {
    pub const ALL: [Function; 11] = [
        Function::Intensity,
        Function::Color,
        Function::Position,
        Function::Shutter,
        Function::Gobo,
        Function::Zoom,
        Function::Focus,
        Function::Cells,
        Function::Fog,
        Function::Programs,
        Function::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Function::Intensity => "Dimmer",
            Function::Color => "Color",
            Function::Position => "Pan/Tilt",
            Function::Shutter => "Shutter / strobe",
            Function::Gobo => "Gobo",
            Function::Zoom => "Zoom",
            Function::Focus => "Focus",
            Function::Cells => "Color cells",
            Function::Fog => "Fog/fan",
            Function::Programs => "Speed, programs, settings",
            Function::Other => "Other channels",
        }
    }
}

/// How well a function survives the replacement (ordered: worst last).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Status {
    Carried,
    Approximated,
    Dropped,
}

/// Remark on a function in the summary.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Note {
    NoDimmer,
    DimmerAdded,
    DimmerNeeded,
    DimmerImplicit,
    BrightnessToDimmer,
    WhiteFolded,
    AmberFolded,
    UvDropped,
    ColorToWhite,
    ColorsPartly,
    ExtraEmitters,
    WheelToMix,
    MixToWheel,
    WheelMatched,
    WheelUnknown,
    WheelDropped,
    MixToCmy,
    CmyToMix,
    WhiteAdded,
    DefaultColorLost,
    NoColor,
    NoMovement,
    AnglesKept,
    AnglesClamped,
    RangeUnknown,
    LimitsMoved,
    MoveFxPercent,
    ShutterMatched,
    NoShutter,
    ShutterOpened,
    GoboMatched,
    NoGobo,
    ZoomScaled,
    NoZoom,
    NoFocus,
    CellsRepeated,
    CellsDropped,
    NoFog,
    OnlyIdentical,
}

impl Note {
    pub const ALL: [Note; 39] = [
        Note::NoDimmer,
        Note::DimmerAdded,
        Note::DimmerNeeded,
        Note::DimmerImplicit,
        Note::BrightnessToDimmer,
        Note::WhiteFolded,
        Note::AmberFolded,
        Note::UvDropped,
        Note::ColorToWhite,
        Note::ColorsPartly,
        Note::ExtraEmitters,
        Note::WheelToMix,
        Note::MixToWheel,
        Note::WheelMatched,
        Note::WheelUnknown,
        Note::WheelDropped,
        Note::MixToCmy,
        Note::CmyToMix,
        Note::WhiteAdded,
        Note::DefaultColorLost,
        Note::NoColor,
        Note::NoMovement,
        Note::AnglesKept,
        Note::AnglesClamped,
        Note::RangeUnknown,
        Note::LimitsMoved,
        Note::MoveFxPercent,
        Note::ShutterMatched,
        Note::NoShutter,
        Note::ShutterOpened,
        Note::GoboMatched,
        Note::NoGobo,
        Note::ZoomScaled,
        Note::NoZoom,
        Note::NoFocus,
        Note::CellsRepeated,
        Note::CellsDropped,
        Note::NoFog,
        Note::OnlyIdentical,
    ];

    pub fn text(self) -> &'static str {
        match self {
            Note::NoDimmer => "The new fixture has no dimmer",
            Note::DimmerAdded => "Scenes that set a color also open the new dimmer",
            Note::DimmerNeeded => "Scenes that only set a color stay dark without a dimmer scene",
            Note::DimmerImplicit => "Without a dimmer channel, colors show without a dimmer scene",
            Note::BrightnessToDimmer => "The brightness of the color goes to the dimmer",
            Note::WhiteFolded => "White is mixed into red, green and blue",
            Note::AmberFolded => "Amber is mixed from red and green",
            Note::UvDropped => "UV is not carried over",
            Note::ColorToWhite => "Colors become the brightness of the white channel",
            Note::ColorsPartly => "Colors the new fixture cannot mix are not carried over",
            Note::ExtraEmitters => "Additional color channels of the new fixture stay off",
            Note::WheelToMix => "Color wheel colors become mixed colors",
            Note::MixToWheel => "Mixed colors become the nearest color of the color wheel",
            Note::WheelMatched => "Color wheel colors are matched by name and color",
            Note::WheelUnknown => "The colors of a color wheel are not known – check the colors",
            Note::WheelDropped => "The color wheel is not carried over",
            Note::WhiteAdded => "Scenes that light the fixture also set white",
            Note::MixToCmy => "Mixed colors become cyan, magenta and yellow",
            Note::CmyToMix => "Cyan, magenta and yellow become mixed colors",
            Note::DefaultColorLost => {
                "Scenes that relied on the color the fixture has by itself need a color"
            }
            Note::NoColor => "The new fixture has no color",
            Note::NoMovement => "The new fixture has no pan/tilt",
            Note::AnglesKept => "Angles are kept in the new pan/tilt range",
            Note::AnglesClamped => "Positions beyond the new pan/tilt range stop at its end",
            Note::RangeUnknown => "Pan/tilt range not known for both – the percentage is kept",
            Note::LimitsMoved => "Movement limits are converted to the new range",
            Note::MoveFxPercent => "MOVE FX shapes keep their percentage of the range",
            Note::ShutterMatched => "Open, closed and strobe rate are matched",
            Note::NoShutter => "The new fixture has no shutter or strobe",
            Note::ShutterOpened => "The shutter is opened wherever the fixture is lit",
            Note::GoboMatched => "Gobos are matched by name and slot number",
            Note::NoGobo => "The new fixture has no gobo wheel",
            Note::ZoomScaled => "Zoom is converted to the new beam angles",
            Note::NoZoom => "The new fixture has no zoom",
            Note::NoFocus => "The new fixture has no focus",
            Note::CellsRepeated => "Additional cells repeat the last one",
            Note::CellsDropped => "Cells beyond the new count are not carried over",
            Note::NoFog => "The new fixture has no matching fog or fan channel",
            Note::OnlyIdentical => "Only channels with the same name and values are carried over",
        }
    }
}

/// One line of the summary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FunctionReport {
    pub function: Function,
    pub status: Status,
    pub notes: Vec<Note>,
}

/// Where a channel of an old fixture type goes (for “Details”).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// Channel number (1-based) and name in the new type.
    Channel(u16, String),
    /// The virtual dimmer of the new type (it has no dimmer channel).
    VirtualDimmer,
    /// Converted into other channels (e.g. white mixed into R, G and B).
    Converted,
    /// Not carried over.
    Dropped,
}

/// What happens to one channel of an old fixture type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChannelRow {
    /// Channel number (1-based) in the old type.
    pub number: u16,
    pub name: String,
    pub target: Target,
}

/// Channel list of one replaced fixture type.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TypeDetails {
    /// Display name of the old type.
    pub old_type: String,
    pub rows: Vec<ChannelRow>,
}

/// One fixture of a plan.
#[derive(Clone, Debug, PartialEq)]
pub struct ReplaceItem {
    pub id: FixtureId,
    pub name: String,
    /// Key of the type the fixture has now.
    pub old_type: String,
    /// 0-based.
    pub universe: u8,
    pub address: u16,
    /// Start address after the replacement (same universe).
    pub new_address: u16,
    limits: FixtureLimits,
    /// The stored stage plan shape was the automatic one: follow the new type.
    shape_auto: bool,
    cx: Ctx,
}

impl ReplaceItem {
    pub fn moved(&self) -> bool {
        self.address != self.new_address
    }
}

/// Result of [`plan_replace`].
#[derive(Clone, Debug, PartialEq)]
pub struct ReplacePlan {
    /// Type all fixtures of the plan get.
    pub new_type: FixtureType,
    /// Fixtures that change, in patch order.
    pub items: Vec<ReplaceItem>,
    /// Summary by function (only functions the old fixtures have or that
    /// need attention), in the order of [`Function::ALL`].
    pub report: Vec<FunctionReport>,
    /// Scenes with values or effects for one of the fixtures.
    pub scenes_affected: usize,
    /// Mappings, touch elements and audio triggers that control a channel
    /// the new type no longer has (they are removed).
    pub controls_lost: usize,
    /// Channel by channel, per old fixture type.
    pub details: Vec<TypeDetails>,
    old_types: Vec<FixtureType>,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ReplaceError {
    /// No fixture given, or all of them already have this type.
    #[error("Nothing to replace")]
    NothingToReplace,
    #[error("The fixture type has no channels or more than a universe holds")]
    BadType,
    /// `universe` is 1-based.
    #[error("No free range for “{name}” in universe {universe}")]
    NoRoom { name: String, universe: u8 },
}

/// What differs per fixture (not only per pair of types).
#[derive(Clone, Debug, Default, PartialEq)]
struct Ctx {
    /// Factor for the angle from the center (old range / new range) of the
    /// values stored on the pan and tilt channels; 1 = keep the percentage.
    pan_k: f32,
    tilt_k: f32,
    /// Values that go along wherever the fixture is lit: channel of the new
    /// type and value.
    lit: Vec<(u16, u8)>,
    notes: Vec<(Function, Status, Note)>,
}

type Vals = BTreeMap<u16, u8>;

/// Channels of a fixture type by kind, in channel order.
struct Layout<'a> {
    ty: &'a FixtureType,
    by_kind: HashMap<K, Vec<u16>>,
    /// Color cells: the n-th red, green, blue … belong together.
    cells: usize,
    /// Cyan, magenta and yellow flags of a fixture without additive color
    /// mixing. The data model has no kind for them: they are generic
    /// channels found by their name.
    cmy: Option<[u16; 3]>,
    virtual_dimmer: bool,
}

impl<'a> Layout<'a> {
    fn new(ty: &'a FixtureType) -> Self {
        let mut by_kind: HashMap<K, Vec<u16>> = HashMap::new();
        for (i, c) in ty.channels.iter().enumerate() {
            by_kind.entry(c.kind).or_default().push(i as u16);
        }
        let cells = MIX
            .iter()
            .map(|k| by_kind.get(k).map_or(0, Vec::len))
            .max()
            .unwrap_or(0);
        let flag = |word: &str| {
            ty.channels.iter().position(|c| {
                let name = norm(&c.name);
                c.kind == K::Generic && name.starts_with(word) && !name.contains("fine")
            })
        };
        let cmy = match (flag("cyan"), flag("magenta"), flag("yellow")) {
            (Some(c), Some(m), Some(y)) if cells == 0 => Some([c as u16, m as u16, y as u16]),
            _ => None,
        };
        Self {
            ty,
            by_kind,
            cells,
            cmy,
            virtual_dimmer: ty.needs_virtual_dimmer(),
        }
    }

    fn is_cmy(&self, ch: u16) -> bool {
        self.cmy.is_some_and(|c| c.contains(&ch))
    }

    fn of(&self, k: K) -> &[u16] {
        self.by_kind.get(&k).map_or(&[], Vec::as_slice)
    }

    fn has(&self, k: K) -> bool {
        !self.of(k).is_empty()
    }

    fn first(&self, k: K) -> Option<u16> {
        self.of(k).first().copied()
    }

    fn def(&self, ch: u16) -> Option<&'a ChannelDef> {
        self.ty.channels.get(usize::from(ch))
    }

    fn rgb(&self) -> bool {
        self.has(K::Red) && self.has(K::Green) && self.has(K::Blue)
    }

    /// Channel of kind `k` in cell `c`; a kind with fewer channels than cells
    /// (e.g. one white for all) is shared.
    fn cell(&self, k: K, c: usize) -> Option<u16> {
        let l = self.of(k);
        l.get(c.min(l.len().saturating_sub(1))).copied()
    }
}

/// Translates the values of one fixture from its old type to the new one.
struct Tx<'a> {
    old: Layout<'a>,
    new: Layout<'a>,
    cx: &'a Ctx,
    /// Identical channels of the kinds in [`NAMED`]: old → new.
    named: Vec<(u16, u16)>,
}

fn to_u8(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

/// Name without spaces, punctuation and case.
fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

impl<'a> Tx<'a> {
    fn new(old: &'a FixtureType, new: &'a FixtureType, cx: &'a Ctx) -> Self {
        let (old, new) = (Layout::new(old), Layout::new(new));
        let mut named = Vec::new();
        for k in NAMED {
            // cyan, magenta and yellow are color, not “other channels”
            let mut free: Vec<u16> = new.of(k).to_vec();
            free.retain(|b| !new.is_cmy(*b));
            for &a in old.of(k).iter().filter(|a| !old.is_cmy(**a)) {
                let Some(d) = old.def(a) else { continue };
                let same = |b: &u16| {
                    new.def(*b)
                        .is_some_and(|n| norm(&n.name) == norm(&d.name) && n.ranges == d.ranges)
                };
                if let Some(p) = free.iter().position(same) {
                    named.push((a, free.remove(p)));
                }
            }
        }
        Self {
            old,
            new,
            cx,
            named,
        }
    }

    /// Values of the new type for the values `src` of the old type (one
    /// step, the programmer …). Only what `src` sets is set.
    fn step(&self, src: &Vals) -> Vals {
        let mut out = Vals::new();
        self.intensity(src, &mut out);
        self.color(src, &mut out);
        self.axis(src, &mut out, K::Pan, K::PanFine, self.cx.pan_k);
        self.axis(src, &mut out, K::Tilt, K::TiltFine, self.cx.tilt_k);
        for k in [K::Strobe, K::ColorWheel, K::Gobo] {
            for (from, to) in self.old.of(k).iter().zip(self.new.of(k)) {
                let (Some(v), Some(a), Some(b)) =
                    (src.get(from), self.old.def(*from), self.new.def(*to))
                else {
                    continue;
                };
                out.insert(*to, ranged(k, a, b, *v));
            }
        }
        if let (Some(a), Some(b)) = (self.old.first(K::Zoom), self.new.first(K::Zoom)) {
            if let Some(v) = src.get(&a) {
                out.insert(b, zoom_value(self.old.ty, self.new.ty, *v));
            }
        }
        for k in SAME {
            for (from, to) in self.old.of(k).iter().zip(self.new.of(k)) {
                if let Some(v) = src.get(from) {
                    out.insert(*to, *v);
                }
            }
        }
        for (from, to) in &self.named {
            if let Some(v) = src.get(from) {
                out.insert(*to, *v);
            }
        }
        if self.lit(&out) {
            self.add_light(&mut out);
        }
        out
    }

    /// Do these values (of the new type) give light?
    fn lit(&self, vals: &Vals) -> bool {
        vals.iter().any(|(ch, v)| {
            *v > 0
                && (*ch == VDIM
                    || self
                        .new
                        .def(*ch)
                        .is_some_and(|d| d.kind.is_htp() || d.kind.is_color_intensity()))
        })
    }

    /// What the new fixture needs in addition to give that light.
    fn add_light(&self, vals: &mut Vals) {
        for (ch, v) in &self.cx.lit {
            vals.entry(*ch).or_insert(*v);
        }
    }

    fn intensity(&self, src: &Vals, out: &mut Vals) {
        let (od, nd) = (self.old.of(K::Dimmer), self.new.of(K::Dimmer));
        if let Some(last) = od.len().checked_sub(1) {
            if nd.is_empty() {
                if self.new.virtual_dimmer {
                    if let Some(v) = od.iter().find_map(|c| src.get(c)) {
                        out.insert(VDIM, *v);
                    }
                }
                return;
            }
            for (j, to) in nd.iter().enumerate() {
                if let Some(v) = src.get(&od[j.min(last)]) {
                    out.insert(*to, *v);
                }
            }
        } else if self.old.virtual_dimmer {
            let Some(v) = src.get(&VDIM) else { return };
            if self.new.virtual_dimmer {
                out.insert(VDIM, *v);
            }
            for to in nd {
                out.insert(*to, *v);
            }
        }
    }

    /// Value (0–1) of emitter `k` in cell `c` of the old fixture and whether
    /// `src` sets it; `None` if the old type has no such emitter.
    fn emitter(&self, src: &Vals, k: K, c: usize) -> Option<(f32, bool)> {
        let ch = self.old.cell(k, c)?;
        let set = src.get(&ch);
        let v = set.copied().or(self.old.def(ch).map(|d| d.default))?;
        Some((f32::from(v) / 255.0, set.is_some()))
    }

    /// Value of emitter `k` of the new fixture from cell `c` of the old one;
    /// `None` if `src` sets nothing that goes into it.
    fn mix_value(&self, src: &Vals, k: K, c: usize) -> Option<u8> {
        let n = &self.new;
        let mut parts = vec![(k, 1.0)];
        // emitters the new fixture lacks are mixed from red, green and blue
        if !n.has(K::White) && matches!(k, K::Red | K::Green | K::Blue) {
            parts.push((K::White, 1.0));
        }
        if !n.has(K::Amber) {
            match k {
                K::Red => parts.push((K::Amber, 1.0)),
                K::Green => parts.push((K::Amber, 0.75)),
                _ => {}
            }
        }
        let (mut v, mut set) = (0.0f32, false);
        for (q, w) in parts {
            if let Some((x, s)) = self.emitter(src, q, c) {
                v += x * w;
                set |= s;
            }
        }
        // colors the new fixture cannot mix: their brightness goes to white
        if k == K::White && !n.rgb() {
            for q in [K::Red, K::Green, K::Blue] {
                if n.has(q) {
                    continue;
                }
                if let Some((x, s)) = self.emitter(src, q, c) {
                    v = v.max(x);
                    set |= s;
                }
            }
        }
        set.then(|| to_u8(v))
    }

    /// Color of cell `c` of the old fixture as RGB (white and amber mixed
    /// in); `None` if `src` sets no color of the cell.
    fn cell_rgb(&self, src: &Vals, c: usize) -> Option<[f32; 3]> {
        let mut rgb = [0.0f32; 3];
        let mut set = false;
        for (q, w) in [
            (K::Red, [1.0, 0.0, 0.0]),
            (K::Green, [0.0, 1.0, 0.0]),
            (K::Blue, [0.0, 0.0, 1.0]),
            (K::White, [1.0, 1.0, 1.0]),
            (K::Amber, [1.0, 0.75, 0.0]),
        ] {
            if let Some((x, s)) = self.emitter(src, q, c) {
                for i in 0..3 {
                    rgb[i] += x * w[i];
                }
                set |= s;
            }
        }
        set.then(|| rgb.map(|v| v.min(1.0)))
    }

    /// Color the flags `cmy` of the old fixture let through, as RGB; `None`
    /// if `src` sets none of them.
    fn cmy_rgb(&self, src: &Vals, cmy: [u16; 3]) -> Option<[f32; 3]> {
        if !cmy.iter().any(|ch| src.contains_key(ch)) {
            return None;
        }
        Some(cmy.map(|ch| {
            let v = src
                .get(&ch)
                .copied()
                .or(self.old.def(ch).map(|d| d.default));
            1.0 - f32::from(v.unwrap_or(0)) / 255.0
        }))
    }

    fn color(&self, src: &Vals, out: &mut Vals) {
        let (o, n) = (&self.old, &self.new);
        // the same kind of color on both sides
        if o.cells > 0 && n.cells > 0 {
            for k in MIX {
                for (j, to) in n.of(k).iter().enumerate() {
                    // cells only the new fixture has repeat the last one
                    if let Some(v) = self.mix_value(src, k, j.min(o.cells - 1)) {
                        out.insert(*to, v);
                    }
                }
            }
            return;
        }
        if let (Some(a), Some(b)) = (o.cmy, n.cmy) {
            for (from, to) in a.iter().zip(b) {
                if let Some(v) = src.get(from) {
                    out.insert(to, *v);
                }
            }
            return;
        }
        // otherwise through the color the step sets, as RGB: mixed, from the
        // flags or the slot of the color wheel (wheel to wheel goes by slot)
        let rgb = if o.cells > 0 {
            self.cell_rgb(src, 0)
        } else if let Some(cmy) = o.cmy {
            self.cmy_rgb(src, cmy)
        } else if !n.has(K::ColorWheel) {
            o.first(K::ColorWheel).and_then(|w| {
                let v = src.get(&w)?;
                slot_color(o.def(w)?, *v)
            })
        } else {
            None
        };
        let Some(rgb) = rgb else {
            return;
        };
        let max = rgb[0].max(rgb[1]).max(rgb[2]);
        if n.cells > 0 {
            out.extend(rgb_channels(n, rgb));
        } else if let Some(cmy) = n.cmy {
            // flags take light away: the brightest part passes unfiltered
            if max > 0.0 {
                for (ch, v) in cmy.iter().zip(rgb) {
                    out.insert(*ch, to_u8(1.0 - v / max));
                }
            }
        } else if !o.has(K::ColorWheel) {
            let slot = n
                .first(K::ColorWheel)
                .and_then(|w| Some((w, nearest_slot(n.def(w)?, rgb)?)));
            if let Some((w, v)) = slot {
                out.insert(w, v);
            }
        }
        // without a dimmer the brightness was in the color
        if o.virtual_dimmer && n.cells == 0 {
            let dim = f32::from(src.get(&VDIM).copied().unwrap_or(255)) / 255.0;
            for to in n.of(K::Dimmer) {
                out.insert(*to, to_u8(dim * max));
            }
        }
    }

    /// Pan or tilt: coarse and fine channel, angle factor `k`.
    fn axis(&self, src: &Vals, out: &mut Vals, coarse: K, fine: K, k: f32) {
        let (o, n) = (&self.old, &self.new);
        for (j, (sc, dc)) in o.of(coarse).iter().zip(n.of(coarse)).enumerate() {
            let (sf, df) = (o.of(fine).get(j), n.of(fine).get(j));
            if (k - 1.0).abs() < 1e-4 && sf.is_some() == df.is_some() {
                for (from, to) in [(Some(sc), Some(dc)), (sf, df)] {
                    if let (Some(from), Some(to)) = (from, to) {
                        if let Some(v) = src.get(from) {
                            out.insert(*to, *v);
                        }
                    }
                }
                continue;
            }
            let Some(c) = src.get(sc).copied() else {
                continue;
            };
            let frac = match sf {
                Some(f) => {
                    let fv = src
                        .get(f)
                        .copied()
                        .or(o.def(*f).map(|d| d.default))
                        .unwrap_or(0);
                    f32::from(u16::from(c) << 8 | u16::from(fv)) / 65535.0
                }
                None => f32::from(c) / 255.0,
            };
            let t = (0.5 + (frac - 0.5) * k).clamp(0.0, 1.0);
            match df {
                Some(df) => {
                    let v = (t * 65535.0).round() as u16;
                    out.insert(*dc, (v >> 8) as u8);
                    out.insert(*df, (v & 0xFF) as u8);
                }
                None => {
                    out.insert(*dc, to_u8(t));
                }
            }
        }
    }

    /// Channel of the new type with the function of channel `ch` of the old
    /// one (for mappings and the channel list); `None` = there is none.
    fn channel(&self, ch: u16) -> Option<u16> {
        let (o, n) = (&self.old, &self.new);
        if ch == VDIM {
            return if n.virtual_dimmer {
                Some(VDIM)
            } else {
                n.first(K::Dimmer)
            };
        }
        if let Some(i) = o.cmy.and_then(|c| c.iter().position(|c| *c == ch)) {
            return n.cmy.map(|c| c[i]);
        }
        let k = o.def(ch)?.kind;
        let j = o.of(k).iter().position(|c| *c == ch)?;
        let same = n.of(k);
        match k {
            K::Dimmer => match same.len().checked_sub(1) {
                Some(last) => Some(same[j.min(last)]),
                None => n.virtual_dimmer.then_some(VDIM),
            },
            K::NoFunction => None,
            k if NAMED.contains(&k) => self.named.iter().find(|(a, _)| *a == ch).map(|(_, b)| *b),
            K::Zoom => (j == 0).then(|| same.first().copied()).flatten(),
            _ => same.get(j).copied(),
        }
    }

    /// Channel of the old type without a counterpart: is it converted into
    /// other channels (instead of lost)?
    fn converted(&self, ch: u16) -> bool {
        let (o, n) = (&self.old, &self.new);
        let Some(k) = o.def(ch).map(|d| d.kind) else {
            return false;
        };
        let to_wheel = n.has(K::ColorWheel) && !o.has(K::ColorWheel);
        if o.is_cmy(ch) {
            return n.cells > 0 || to_wheel;
        }
        let cell = o.of(k).iter().position(|c| *c == ch).unwrap_or(0);
        if cell >= n.cells.max(1) {
            return false;
        }
        match k {
            K::White => n.has(K::Red) || n.has(K::Green) || n.has(K::Blue),
            K::Amber => n.has(K::Red) || n.has(K::Green),
            K::Red | K::Green | K::Blue => {
                n.has(K::White)
                    || (n.cells == 0
                        && (n.cmy.is_some() || to_wheel || (o.virtual_dimmer && n.has(K::Dimmer))))
            }
            K::ColorWheel => {
                o.cells == 0
                    && o.cmy.is_none()
                    && !n.has(K::ColorWheel)
                    && (n.cells > 0 || n.cmy.is_some())
            }
            _ => false,
        }
    }

    fn rows(&self) -> Vec<ChannelRow> {
        let (o, n) = (&self.old, &self.new);
        (0..o.ty.channel_count())
            .filter_map(|ch| {
                let def = o.def(ch).filter(|d| d.kind != K::NoFunction)?;
                let target = match self.channel(ch) {
                    Some(VDIM) => Target::VirtualDimmer,
                    Some(c) => {
                        Target::Channel(c + 1, n.def(c).map_or(String::new(), |d| d.name.clone()))
                    }
                    None if self.converted(ch) => Target::Converted,
                    None => Target::Dropped,
                };
                Some(ChannelRow {
                    number: ch + 1,
                    name: def.name.clone(),
                    target,
                })
            })
            .collect()
    }

    /// What follows from the two types alone.
    fn report(&self) -> Vec<(Function, Status, Option<Note>)> {
        use Function as F;
        use Status::{Approximated, Carried, Dropped};
        let (o, n) = (&self.old, &self.new);
        let mut out: Vec<(Function, Status, Option<Note>)> = Vec::new();
        let mut add = |f: Function, s: Status, note: Option<Note>| out.push((f, s, note));

        // dimmer
        let o_dim = o.has(K::Dimmer) || o.virtual_dimmer;
        let n_dim = n.has(K::Dimmer) || n.virtual_dimmer;
        if o_dim && !n_dim {
            add(F::Intensity, Dropped, Some(Note::NoDimmer));
        } else if o.has(K::Dimmer) && !n.has(K::Dimmer) {
            add(F::Intensity, Approximated, Some(Note::DimmerImplicit));
        } else if o_dim {
            add(F::Intensity, Carried, None);
        }

        // color
        let (o_wheel, n_wheel) = (o.first(K::ColorWheel), n.first(K::ColorWheel));
        let wheels = |add: &mut dyn FnMut(Function, Status, Option<Note>)| {
            let (Some(a), Some(b)) = (
                o_wheel.and_then(|c| o.def(c)),
                n_wheel.and_then(|c| n.def(c)),
            ) else {
                return;
            };
            if a.ranges == b.ranges {
                add(F::Color, Carried, None);
            } else if a.ranges.is_empty() || b.ranges.is_empty() {
                add(F::Color, Approximated, Some(Note::WheelUnknown));
            } else {
                add(F::Color, Approximated, Some(Note::WheelMatched));
            }
        };
        if o.cells > 0 && n.cells > 0 {
            add(F::Color, Carried, None);
            let any_rgb = n.has(K::Red) || n.has(K::Green) || n.has(K::Blue);
            if o.has(K::White) && !n.has(K::White) {
                let note = if any_rgb {
                    Note::WhiteFolded
                } else {
                    Note::ColorsPartly
                };
                add(F::Color, Approximated, Some(note));
            }
            if o.has(K::Amber) && !n.has(K::Amber) {
                let note = if n.has(K::Red) || n.has(K::Green) {
                    Note::AmberFolded
                } else {
                    Note::ColorsPartly
                };
                add(F::Color, Approximated, Some(note));
            }
            if o.has(K::Uv) && !n.has(K::Uv) {
                add(F::Color, Approximated, Some(Note::UvDropped));
            }
            if [K::Red, K::Green, K::Blue]
                .iter()
                .any(|k| o.has(*k) && !n.has(*k))
            {
                let note = if n.has(K::White) {
                    Note::ColorToWhite
                } else {
                    Note::ColorsPartly
                };
                add(F::Color, Approximated, Some(note));
            }
            if MIX.iter().any(|k| n.has(*k) && !o.has(*k)) {
                add(F::Color, Carried, Some(Note::ExtraEmitters));
            }
            if o_wheel.is_some() && n_wheel.is_none() {
                add(F::Color, Approximated, Some(Note::WheelDropped));
            }
            wheels(&mut add);
        } else if o.cells > 0 || o.cmy.is_some() {
            // a color the new fixture has to show in another way
            let sink = n.cells > 0 || n.cmy.is_some();
            if o.cmy.is_some() && n.cmy.is_some() {
                add(F::Color, Carried, None);
            } else if n.cells > 0 {
                add(F::Color, Carried, Some(Note::CmyToMix));
            } else if n.cmy.is_some() {
                add(F::Color, Approximated, Some(Note::MixToCmy));
            } else if o_wheel.is_none() && n_wheel.is_some() {
                add(F::Color, Approximated, Some(Note::MixToWheel));
            } else if n_wheel.is_some() {
                add(F::Color, Approximated, Some(Note::ColorsPartly));
            } else {
                add(F::Color, Dropped, Some(Note::NoColor));
            }
            if sink && o_wheel.is_some() && n_wheel.is_none() {
                add(F::Color, Approximated, Some(Note::WheelDropped));
            }
            wheels(&mut add);
            if o.virtual_dimmer && n.has(K::Dimmer) {
                add(F::Intensity, Carried, Some(Note::BrightnessToDimmer));
            }
        } else if let Some(w) = o_wheel {
            if n_wheel.is_some() {
                wheels(&mut add);
            } else if n.cells > 0 || n.cmy.is_some() {
                if o.def(w).is_some_and(|d| d.ranges.is_empty()) {
                    add(F::Color, Approximated, Some(Note::WheelUnknown));
                } else {
                    add(F::Color, Carried, Some(Note::WheelToMix));
                }
            } else {
                add(F::Color, Dropped, Some(Note::NoColor));
            }
        }

        // pan/tilt
        let (o_pan, o_tilt) = (o.has(K::Pan), o.has(K::Tilt));
        if o_pan || o_tilt {
            let (lost_pan, lost_tilt) = (o_pan && !n.has(K::Pan), o_tilt && !n.has(K::Tilt));
            if (lost_pan || !o_pan) && (lost_tilt || !o_tilt) {
                add(F::Position, Dropped, Some(Note::NoMovement));
            } else if lost_pan || lost_tilt {
                add(F::Position, Approximated, Some(Note::NoMovement));
            } else {
                add(F::Position, Carried, None);
            }
        }

        // shutter and gobo
        for (k, f, none, matched) in [
            (K::Strobe, F::Shutter, Note::NoShutter, Note::ShutterMatched),
            (K::Gobo, F::Gobo, Note::NoGobo, Note::GoboMatched),
        ] {
            let Some(a) = o.first(k).and_then(|c| o.def(c)) else {
                continue;
            };
            match n.first(k).and_then(|c| n.def(c)) {
                None => add(f, Dropped, Some(none)),
                Some(b) if a.ranges == b.ranges => add(f, Carried, None),
                Some(_) => add(f, Approximated, Some(matched)),
            }
        }

        // zoom and focus
        if o.has(K::Zoom) {
            if !n.has(K::Zoom) {
                add(F::Zoom, Dropped, Some(Note::NoZoom));
            } else {
                let scaled = matches!(
                    (zoom_range(o.ty), zoom_range(n.ty)),
                    (Some(a), Some(b)) if a != b
                );
                add(F::Zoom, Carried, scaled.then_some(Note::ZoomScaled));
            }
        }
        if o.has(K::Focus) {
            if n.has(K::Focus) {
                add(F::Focus, Carried, None);
            } else {
                add(F::Focus, Dropped, Some(Note::NoFocus));
            }
        }

        // cells
        if o.cells > 0 && n.cells > o.cells {
            add(F::Cells, Approximated, Some(Note::CellsRepeated));
        } else if n.cells > 0 && n.cells < o.cells {
            add(F::Cells, Approximated, Some(Note::CellsDropped));
        }

        // fog and fan
        let fog = [K::Fog, K::Fan];
        if fog.iter().any(|k| o.has(*k)) {
            let lost = fog.iter().filter(|k| o.has(**k) && !n.has(**k)).count();
            let kept = fog.iter().filter(|k| o.has(**k) && n.has(**k)).count();
            match (kept, lost) {
                (_, 0) => add(F::Fog, Carried, None),
                (0, _) => add(F::Fog, Dropped, Some(Note::NoFog)),
                _ => add(F::Fog, Approximated, Some(Note::NoFog)),
            }
        }

        // channels that only mean the same on an identical channel
        for (f, kinds) in [
            (F::Programs, &[K::Speed, K::Program, K::Control][..]),
            (F::Other, &[K::Generic, K::Laser][..]),
        ] {
            let all: Vec<u16> = kinds
                .iter()
                .flat_map(|k| o.of(*k))
                .copied()
                .filter(|c| !o.is_cmy(*c))
                .collect();
            if all.is_empty() {
                continue;
            }
            let kept = all
                .iter()
                .filter(|c| self.named.iter().any(|(a, _)| a == *c))
                .count();
            if kept == all.len() {
                add(f, Carried, None);
            } else if kept == 0 {
                add(f, Dropped, Some(Note::OnlyIdentical));
            } else {
                add(f, Approximated, Some(Note::OnlyIdentical));
            }
        }
        out
    }
}

/// Channels and values of the new fixture that show `rgb` in every cell.
fn rgb_channels(n: &Layout<'_>, rgb: [f32; 3]) -> Vec<(u16, u8)> {
    let mut out = Vec::new();
    for (i, k) in [K::Red, K::Green, K::Blue].into_iter().enumerate() {
        out.extend(n.of(k).iter().map(|ch| (*ch, to_u8(rgb[i]))));
    }
    if !n.rgb() {
        let max = rgb[0].max(rgb[1]).max(rgb[2]);
        out.extend(n.of(K::White).iter().map(|ch| (*ch, to_u8(max))));
    }
    out
}

/// Beam angles of a zoom (min, max, reversed), if the type declares a range.
fn zoom_range(ty: &FixtureType) -> Option<(f32, f32, bool)> {
    ty.physical
        .filter(|p| p.beam_angle[1] > p.beam_angle[0])
        .map(|p| (p.beam_angle[0], p.beam_angle[1], p.zoom_reversed))
}

fn zoom_value(old: &FixtureType, new: &FixtureType, v: u8) -> u8 {
    match (zoom_range(old), zoom_range(new)) {
        (Some(o), Some(n)) if o != n => {
            let z = f32::from(v) / 255.0;
            let z = if o.2 { 1.0 - z } else { z };
            let angle = o.0 + (o.1 - o.0) * z;
            let z = ((angle - n.0) / (n.1 - n.0)).clamp(0.0, 1.0);
            to_u8(if n.2 { 1.0 - z } else { z })
        }
        _ => v,
    }
}

/// Value of a shutter, color wheel or gobo channel on another definition of
/// that channel.
fn ranged(kind: K, from: &ChannelDef, to: &ChannelDef, v: u8) -> u8 {
    if from.ranges == to.ranges {
        return v;
    }
    let src = from.range_at(v);
    // the same named range (“Red”, “Gobo 3”, “Pulse”): same place within it
    let by_label = || {
        let r = src?;
        let label = r.label.trim();
        if label.is_empty() {
            return None;
        }
        let t = to
            .ranges
            .iter()
            .find(|t| t.label.trim().eq_ignore_ascii_case(label))?;
        Some(t.from + (r.fraction(v) * f32::from(t.to - t.from)).round() as u8)
    };
    let mid = |r: &crate::fixture::ChannelRange| r.from + (r.to - r.from) / 2;
    let open = || {
        to.ranges
            .iter()
            .find(|r| matches!(r.effect, RangeEffect::WheelOpen | RangeEffect::Open))
            .map_or(0, |r| r.from)
    };
    if kind == K::Strobe {
        // by meaning; ranges without one (pulse, random …) by their name
        if src.is_some_and(|r| r.effect == RangeEffect::Other) {
            if let Some(x) = by_label() {
                return x;
            }
        }
        return shutter_value(to, from.strobe(v));
    }
    if let Some(x) = by_label() {
        return x;
    }
    match src.map(|r| r.effect) {
        Some(RangeEffect::Color { rgb }) => {
            nearest_slot(to, rgb.map(|c| f32::from(c) / 255.0)).unwrap_or_else(open)
        }
        Some(RangeEffect::Gobo { slot }) => to
            .ranges
            .iter()
            .find(|r| r.effect == RangeEffect::Gobo { slot })
            .map_or_else(open, mid),
        _ => open(),
    }
}

/// Value of a shutter channel for a state: `None` open, `Some(0.0)` closed,
/// `Some(hz)` strobe (the nearest rate the channel has).
fn shutter_value(def: &ChannelDef, state: Option<f32>) -> u8 {
    let has_open = def
        .ranges
        .iter()
        .any(|r| matches!(r.effect, RangeEffect::Open | RangeEffect::WheelOpen));
    match state {
        None => def.open_value(),
        Some(hz) if hz <= 0.0 => def
            .ranges
            .iter()
            // without an “open” range “closed” means “no strobe” (light on)
            .find(|r| has_open && r.effect == RangeEffect::Closed)
            .map_or_else(|| def.open_value(), |r| r.from),
        Some(hz) if def.ranges.is_empty() => (10.0 + (hz - 1.0) / 19.0 * 245.0)
            .round()
            .clamp(10.0, 255.0) as u8,
        Some(hz) => def
            .ranges
            .iter()
            .filter_map(|r| match r.effect {
                RangeEffect::Strobe { from_hz, to_hz } => {
                    let (lo, hi) = (from_hz.min(to_hz), from_hz.max(to_hz));
                    let near = hz.clamp(lo, hi);
                    let k = if (to_hz - from_hz).abs() < 1e-3 {
                        0.0
                    } else {
                        (near - from_hz) / (to_hz - from_hz)
                    };
                    let v = (f32::from(r.from) + k * f32::from(r.to - r.from)).round() as u8;
                    Some(((hz - near).abs(), v))
                }
                _ => None,
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or_else(|| def.open_value(), |(_, v)| v),
    }
}

/// Declared range of an axis in degrees.
fn axis_range(ty: &FixtureType, pan: bool) -> Option<f32> {
    ty.physical
        .map(|p| if pan { p.pan_range } else { p.tilt_range })
        .filter(|r| *r > 0.0)
}

/// What is programmed for the fixtures of a plan (one pass over the scenes).
#[derive(Default)]
struct Usage {
    /// Channels with a value in any step.
    used: HashSet<(FixtureId, u16)>,
    /// Fixtures whose dimmer an effect drives.
    fx_dimmer: BTreeSet<FixtureId>,
    /// Fixtures a MOVE FX moves.
    move_fx: BTreeSet<FixtureId>,
    scenes: usize,
}

impl Usage {
    fn of(show: &Show, ids: &BTreeSet<FixtureId>) -> Self {
        let mut u = Usage::default();
        for sc in &show.scenes {
            let mut hit = false;
            for v in sc.steps.iter().flat_map(|s| &s.values) {
                if ids.contains(&v.fixture) {
                    u.used.insert((v.fixture, v.channel));
                    hit = true;
                }
            }
            for fx in &sc.effects {
                for f in fx.fixtures.iter().filter(|f| ids.contains(f)) {
                    hit = true;
                    if fx.kind.uses_features() && fx.features.iter().any(|x| x.kind == K::Dimmer) {
                        u.fx_dimmer.insert(*f);
                    }
                    if fx.kind == EffectKind::MoveFx {
                        u.move_fx.insert(*f);
                    }
                }
            }
            u.scenes += usize::from(hit);
        }
        u
    }
}

/// Does the effect give the fixture light (so the scene needs what the new
/// fixture requires for light)?
fn effect_lights(fx: &crate::show::Effect, id: FixtureId) -> bool {
    fx.fixtures.contains(&id)
        && (matches!(fx.kind, EffectKind::ColorFx | EffectKind::ColorMappings)
            || (fx.kind.uses_features()
                && fx
                    .features
                    .iter()
                    .any(|f| f.kind.is_htp() || f.kind.is_color_intensity())))
}

/// Limits and per-fixture facts for one fixture.
fn context(
    f: &crate::show::Fixture,
    old: &FixtureType,
    new: &FixtureType,
    usage: &Usage,
) -> (Ctx, FixtureLimits) {
    use Function as F;
    use Status::{Approximated, Carried};
    let (o, n) = (Layout::new(old), Layout::new(new));
    let mut cx = Ctx {
        pan_k: 1.0,
        tilt_k: 1.0,
        ..Default::default()
    };
    let mut lim = f.limits;
    let note = |cx: &mut Ctx, f: Function, s: Status, n: Note| cx.notes.push((f, s, n));

    // ---- pan/tilt: the motor an axis drives has a range and limits ----
    let mut motor_k = [1.0f32; 2];
    for (m, (kind, pan)) in [(K::Pan, true), (K::Tilt, false)].into_iter().enumerate() {
        if !o.has(kind) || !n.has(kind) {
            continue;
        }
        let k = match (axis_range(old, pan), axis_range(new, pan)) {
            (Some(a), Some(b)) => a / b,
            (None, None) => 1.0,
            _ => {
                note(&mut cx, F::Position, Approximated, Note::RangeUnknown);
                1.0
            }
        };
        if (k - 1.0).abs() < 1e-4 {
            continue;
        }
        let (min, max) = if pan {
            (&mut lim.pan_min, &mut lim.pan_max)
        } else {
            (&mut lim.tilt_min, &mut lim.tilt_max)
        };
        if *min != 0 || *max != 255 {
            // the limit window keeps its angles, the values in it stay
            let conv = |v: u8| to_u8(0.5 + (f32::from(v) / 255.0 - 0.5) * k);
            (*min, *max) = (conv(*min), conv(*max));
            note(&mut cx, F::Position, Carried, Note::LimitsMoved);
        } else {
            motor_k[m] = k;
            note(&mut cx, F::Position, Carried, Note::AnglesKept);
            if k > 1.0 {
                note(&mut cx, F::Position, Approximated, Note::AnglesClamped);
            }
            if usage.move_fx.contains(&f.id) {
                note(&mut cx, F::Position, Approximated, Note::MoveFxPercent);
            }
        }
    }
    // with swapped axes the pan channel drives the tilt motor
    (cx.pan_k, cx.tilt_k) = if lim.swap_pan_tilt {
        (motor_k[1], motor_k[0])
    } else {
        (motor_k[0], motor_k[1])
    };

    // ---- what the new fixture needs for light and the old one gave ----
    let used = |ch: u16| usage.used.contains(&(f.id, ch));
    // a dimmer that has to be opened
    if o.virtual_dimmer && n.has(K::Dimmer) {
        if used(VDIM) || usage.fx_dimmer.contains(&f.id) {
            note(&mut cx, F::Intensity, Approximated, Note::DimmerNeeded);
        } else {
            let closed: Vec<u16> = n
                .of(K::Dimmer)
                .iter()
                .copied()
                .filter(|c| n.def(*c).is_some_and(|d| d.default < 255))
                .collect();
            if !closed.is_empty() {
                cx.lit.extend(closed.into_iter().map(|c| (c, 255)));
                note(&mut cx, F::Intensity, Carried, Note::DimmerAdded);
            }
        }
    }
    // a color: the old fixture was white, stood on a wheel slot or let
    // everything through its color flags
    if o.cells == 0 && n.cells > 0 {
        let wheel = o.first(K::ColorWheel).filter(|_| !n.has(K::ColorWheel));
        let programmed =
            wheel.is_some_and(used) || o.cmy.is_some_and(|c| c.iter().any(|ch| used(*ch)));
        if programmed {
            // its colors become mixed colors; adding the default color to
            // the other scenes would override them when scenes are layered
            note(&mut cx, F::Color, Approximated, Note::DefaultColorLost);
        } else {
            let default = |ch: u16| o.def(ch).map_or(0, |d| d.default);
            let rgb = match (o.cmy, wheel) {
                (Some(c), _) => c.map(|ch| 1.0 - f32::from(default(ch)) / 255.0),
                (None, Some(w)) => o
                    .def(w)
                    .and_then(|d| slot_color(d, d.default))
                    .unwrap_or([1.0; 3]),
                // also wheel to wheel: the mixed color has to let the light out
                (None, None) => [1.0; 3],
            };
            cx.lit.extend(rgb_channels(&n, rgb));
            note(&mut cx, F::Color, Carried, Note::WhiteAdded);
        }
    }
    // an open shutter
    let was_open = o
        .first(K::Strobe)
        .and_then(|c| o.def(c))
        .is_none_or(|d| d.strobe(d.default).is_none());
    if was_open {
        let mut opened = false;
        for c in n.of(K::Strobe) {
            let Some(d) = n.def(*c) else { continue };
            if d.strobe(d.default).is_some() && d.strobe(d.open_value()).is_none() {
                cx.lit.push((*c, d.open_value()));
                opened = true;
            }
        }
        if opened {
            note(&mut cx, F::Shutter, Carried, Note::ShutterOpened);
        }
    }
    (cx, lim)
}

/// Plans replacing `fixtures` by `new_type` (a fixture type is one model in
/// one DMX mode). Fixtures that already have exactly this type are left out.
///
/// If the show already uses a type with the key of `new_type` for other
/// fixtures, that copy is used, so the other fixtures do not change.
///
/// Addresses: a fixture stays where it is if the new footprint fits there;
/// otherwise it moves to the first free range of its universe
/// ([`Show::next_free_address`]). [`ReplaceError::NoRoom`] if there is none.
pub fn plan_replace(
    show: &Show,
    fixtures: &[FixtureId],
    new_type: &FixtureType,
) -> Result<ReplacePlan, ReplaceError> {
    let channels = new_type.channel_count();
    if channels == 0 || usize::from(channels) > crate::UNIVERSE_SIZE {
        return Err(ReplaceError::BadType);
    }
    let wanted: BTreeSet<FixtureId> = fixtures.iter().copied().collect();
    let elsewhere = show
        .fixtures
        .iter()
        .any(|f| f.type_key == new_type.key && !wanted.contains(&f.id));
    let new = match show.fixture_type(&new_type.key) {
        Some(t) if elsewhere => t.clone(),
        _ => new_type.clone(),
    };
    let empty = FixtureType {
        key: String::new(),
        manufacturer: String::new(),
        model: String::new(),
        mode: String::new(),
        channels: Vec::new(),
        physical: None,
        heads: None,
    };
    let targets: Vec<&crate::show::Fixture> = show
        .fixtures
        .iter()
        .filter(|f| wanted.contains(&f.id) && show.type_of(f) != Some(&new))
        .collect();
    if targets.is_empty() {
        return Err(ReplaceError::NothingToReplace);
    }
    let ids: BTreeSet<FixtureId> = targets.iter().map(|f| f.id).collect();
    let usage = Usage::of(show, &ids);

    // ---- addresses: on a copy of the patch without the fixtures ----
    let mut patch = Show::new("", 0);
    patch.fixture_types = show.fixture_types.clone();
    patch.upsert_fixture_type(new.clone());
    patch.fixtures = show
        .fixtures
        .iter()
        .filter(|f| !ids.contains(&f.id))
        .cloned()
        .collect();
    let mut address: HashMap<FixtureId, u16> = HashMap::new();
    let mut place = |patch: &mut Show, f: &crate::show::Fixture, a: u16| {
        let mut moved = f.clone();
        moved.type_key = new.key.clone();
        moved.address = a;
        patch.fixtures.push(moved);
        address.insert(f.id, a);
    };
    let mut homeless = Vec::new();
    for f in &targets {
        if patch
            .check_placement(&new.key, f.universe, f.address, None)
            .is_ok()
        {
            place(&mut patch, f, f.address);
        } else {
            homeless.push(*f);
        }
    }
    for f in homeless {
        match patch.next_free_address(f.universe, channels) {
            Some(a) => place(&mut patch, f, a),
            None => {
                return Err(ReplaceError::NoRoom {
                    name: f.name.clone(),
                    universe: f.universe + 1,
                })
            }
        }
    }

    // ---- per fixture ----
    let mut old_types: Vec<FixtureType> = Vec::new();
    let mut items = Vec::new();
    let mut lines: Vec<(Function, Status, Option<Note>)> = Vec::new();
    let mut details = Vec::new();
    let mut lost: HashSet<ChannelRef> = HashSet::new();
    for f in &targets {
        let old = show.type_of(f).unwrap_or(&empty);
        let (cx, limits) = context(f, old, &new, &usage);
        let tx = Tx::new(old, &new, &cx);
        if !old_types.iter().any(|t| t.key == old.key) {
            old_types.push(old.clone());
            details.push(TypeDetails {
                old_type: old.display_name(),
                rows: tx.rows(),
            });
            lines.extend(tx.report());
        }
        lines.extend(cx.notes.iter().map(|(f, s, n)| (*f, *s, Some(*n))));
        lost.extend(
            (0..old.channel_count())
                .chain([VDIM])
                .filter(|ch| tx.channel(*ch).is_none())
                .map(|channel| ChannelRef {
                    fixture: f.id,
                    channel,
                }),
        );
        items.push(ReplaceItem {
            id: f.id,
            name: f.name.clone(),
            old_type: f.type_key.clone(),
            universe: f.universe,
            address: f.address,
            new_address: address.get(&f.id).copied().unwrap_or(f.address),
            limits,
            shape_auto: f.plan_shape == Some(PlanShape::guess(old)),
            cx,
        });
    }
    let report = Function::ALL
        .into_iter()
        .filter_map(|function| {
            let mine: Vec<_> = lines.iter().filter(|l| l.0 == function).collect();
            let status = mine.iter().map(|l| l.1).max()?;
            let mut notes: Vec<Note> = Vec::new();
            for n in mine.iter().filter_map(|l| l.2) {
                if !notes.contains(&n) {
                    notes.push(n);
                }
            }
            Some(FunctionReport {
                function,
                status,
                notes,
            })
        })
        .collect();
    let mut plan = ReplacePlan {
        new_type: new,
        items,
        report,
        scenes_affected: usage.scenes,
        controls_lost: count_controls(show, &lost),
        details,
        old_types,
    };
    plan.controls_lost += plan.lost_ranges(show);
    Ok(plan)
}

/// Mappings, touch elements and audio triggers that control one of the
/// channels in `lost`.
fn count_controls(show: &Show, lost: &HashSet<ChannelRef>) -> usize {
    use crate::timeline::ClipContent;
    let hit = |c: &Control| matches!(c, Control::Channel { channel } if lost.contains(channel));
    let mappings = show
        .mappings
        .keyboard
        .iter()
        .chain(&show.mappings.midi)
        .filter(|m| hit(&m.control) || m.element.as_ref().is_some_and(hit))
        .count();
    let touch = show
        .touch
        .pages
        .iter()
        .flat_map(|p| &p.items)
        .filter(|i| i.control.as_ref().is_some_and(hit))
        .count();
    let triggers = show
        .scenes
        .iter()
        .filter_map(|s| s.timeline())
        .flat_map(|t| t.tracks.iter().flat_map(|t| &t.clips))
        .filter_map(|c| match &c.content {
            ClipContent::Audio { triggers, .. } => Some(triggers),
            _ => None,
        })
        .flatten()
        .filter(|t| t.control.as_ref().is_some_and(hit))
        .count();
    mappings + touch + triggers
}

/// Calls `f` for every control of the show that can point at a channel;
/// `false` removes the control (a mapping is deleted, a touch element or
/// trigger loses its target).
fn for_controls(show: &mut Show, f: &mut dyn FnMut(&mut Control) -> bool) {
    for list in [&mut show.mappings.keyboard, &mut show.mappings.midi] {
        list.retain_mut(|m| {
            let element = m.element.as_mut().is_none_or(&mut *f);
            f(&mut m.control) && element
        });
    }
    for item in show.touch.pages.iter_mut().flat_map(|p| &mut p.items) {
        if item.control.as_mut().is_some_and(|c| !f(c)) {
            item.control = None;
        }
    }
    for_triggers(show, &mut |t| {
        if t.control.as_mut().is_some_and(|c| !f(c)) {
            t.control = None;
        }
    });
}

/// Calls `f` for every [`Control::Range`] with its channels; `false` removes
/// it like in [`for_controls`].
fn for_ranges(show: &mut Show, f: &mut dyn FnMut(&mut Control, &mut Vec<ChannelRef>) -> bool) {
    let is_range = |c: &Control| matches!(c, Control::Range { .. });
    for list in [&mut show.mappings.keyboard, &mut show.mappings.midi] {
        list.retain_mut(|m| {
            if !is_range(&m.control) {
                return true;
            }
            let keep = f(&mut m.control, &mut m.channels);
            if let Control::Range { from, to, fader } = m.control {
                m.element = Some(range_element(from, to, fader, &m.channels));
            }
            keep
        });
    }
    let mut follow = |control: &mut Option<Control>, channels: &mut Vec<ChannelRef>| {
        if let Some(c) = control.as_mut().filter(|c| is_range(c)) {
            if !f(c, channels) {
                *control = None;
                channels.clear();
            }
        }
    };
    for item in show.touch.pages.iter_mut().flat_map(|p| &mut p.items) {
        follow(&mut item.control, &mut item.channels);
    }
    for_triggers(show, &mut |t| follow(&mut t.control, &mut t.channels));
}

fn for_triggers(show: &mut Show, f: &mut dyn FnMut(&mut crate::timeline::AudioTrigger)) {
    use crate::timeline::ClipContent;
    let timelines = show.scenes.iter_mut().filter_map(|s| s.timeline_mut());
    for clip in timelines.flat_map(|t| t.tracks.iter_mut().flat_map(|t| &mut t.clips)) {
        if let ClipContent::Audio { triggers, .. } = &mut clip.content {
            triggers.iter_mut().for_each(&mut *f);
        }
    }
}

impl ReplacePlan {
    fn item(&self, id: FixtureId) -> Option<&ReplaceItem> {
        self.items.iter().find(|i| i.id == id)
    }

    fn tx<'a>(&'a self, item: &'a ReplaceItem) -> Option<Tx<'a>> {
        let old = self.old_types.iter().find(|t| t.key == item.old_type)?;
        Some(Tx::new(old, &self.new_type, &item.cx))
    }

    /// Moves a [`Control::Range`] to the range with the same function on the
    /// new type. One range serves all its channels: those that would need
    /// another one are dropped. `false` = nothing is left.
    fn follow_range(&self, control: &mut Control, channels: &mut Vec<ChannelRef>) -> bool {
        let Control::Range { from, to, .. } = control else {
            return true;
        };
        if channels.iter().all(|c| self.item(c.fixture).is_none()) {
            return true;
        }
        let moved: Vec<(ChannelRef, (u8, u8))> = channels
            .iter()
            .filter_map(|c| {
                let Some(item) = self.item(c.fixture) else {
                    return Some((*c, (*from, *to)));
                };
                let tx = self.tx(item)?;
                let channel = tx.channel(c.channel)?;
                let (old, new) = (tx.old.def(c.channel)?, tx.new.def(channel)?);
                let range = old.ranges.iter().find(|r| (r.from, r.to) == (*from, *to))?;
                let r = matching_range(range, new)?;
                let fixture = c.fixture;
                Some((ChannelRef { fixture, channel }, (r.from, r.to)))
            })
            .collect();
        // fixtures that stay keep their range
        let Some(keep) = moved
            .iter()
            .find(|(c, _)| self.item(c.fixture).is_none())
            .or(moved.first())
            .map(|m| m.1)
        else {
            return false;
        };
        (*from, *to) = keep;
        *channels = moved
            .into_iter()
            .filter(|m| m.1 == keep)
            .map(|m| m.0)
            .collect();
        true
    }

    /// Mappings, touch elements and audio triggers with a value range the
    /// new type does not have.
    fn lost_ranges(&self, show: &Show) -> usize {
        use crate::timeline::ClipContent;
        let gone = |control: Option<Control>, channels: &[ChannelRef]| match control {
            Some(mut c @ Control::Range { .. }) => {
                !self.follow_range(&mut c, &mut channels.to_vec())
            }
            _ => false,
        };
        let maps = &show.mappings;
        let mappings = maps.keyboard.iter().chain(&maps.midi);
        let touch = show.touch.pages.iter().flat_map(|p| &p.items);
        let triggers = show
            .scenes
            .iter()
            .filter_map(|s| s.timeline())
            .flat_map(|t| t.tracks.iter().flat_map(|t| &t.clips))
            .filter_map(|c| match &c.content {
                ClipContent::Audio { triggers, .. } => Some(triggers),
                _ => None,
            })
            .flatten();
        mappings
            .filter(|m| gone(Some(m.control), &m.channels))
            .count()
            + touch.filter(|i| gone(i.control, &i.channels)).count()
            + triggers.filter(|t| gone(t.control, &t.channels)).count()
    }

    /// Values (programmer, live values …) translated to the new type; values
    /// of other fixtures stay as they are.
    pub fn translate_values(&self, values: &[(ChannelRef, u8)]) -> Vec<(ChannelRef, u8)> {
        let mut out = Vec::new();
        let mut mine: BTreeMap<FixtureId, Vals> = BTreeMap::new();
        for (ch, v) in values {
            if self.item(ch.fixture).is_some() {
                mine.entry(ch.fixture).or_default().insert(ch.channel, *v);
            } else {
                out.push((*ch, *v));
            }
        }
        for (fixture, vals) in mine {
            let Some(tx) = self.item(fixture).and_then(|i| self.tx(i)) else {
                continue;
            };
            out.extend(
                tx.step(&vals)
                    .into_iter()
                    .map(|(channel, v)| (ChannelRef { fixture, channel }, v)),
            );
        }
        out
    }

    /// Channel with the same function after the replacement; `None` = the
    /// new type has none. Channels of other fixtures stay as they are.
    pub fn translate_channel(&self, ch: ChannelRef) -> Option<ChannelRef> {
        let Some(item) = self.item(ch.fixture) else {
            return Some(ch);
        };
        let channel = self.tx(item)?.channel(ch.channel)?;
        Some(ChannelRef {
            fixture: ch.fixture,
            channel,
        })
    }
}

/// Executes a plan: types, addresses, scene values, mappings, touch
/// elements and audio triggers. Fixtures that no longer exist are skipped.
///
/// Programmer and live values belong to the engine – use
/// [`apply_to_engine`] when there is one.
pub fn apply_replace(show: &mut Show, plan: &ReplacePlan) {
    let items: Vec<(&ReplaceItem, Tx<'_>)> = plan
        .items
        .iter()
        .filter(|i| show.fixture(i.id).is_some())
        .filter_map(|i| Some((i, plan.tx(i)?)))
        .collect();
    let find = |id: FixtureId| items.iter().find(|(i, _)| i.id == id);

    // ---- scenes ----
    for scene in &mut show.scenes {
        // fixtures an effect of the scene lights: every step gives what the
        // new fixture needs for light
        let by_fx: Vec<usize> = (0..items.len())
            .filter(|i| {
                let id = items[*i].0.id;
                !items[*i].0.cx.lit.is_empty() && scene.effects.iter().any(|e| effect_lights(e, id))
            })
            .collect();
        for step in &mut scene.steps {
            let mut mine: BTreeMap<FixtureId, Vals> = BTreeMap::new();
            step.values.retain(|v| {
                let hit = find(v.fixture).is_some();
                if hit {
                    mine.entry(v.fixture)
                        .or_default()
                        .insert(v.channel, v.value);
                }
                !hit
            });
            for i in &by_fx {
                mine.entry(items[*i].0.id).or_default();
            }
            for (fixture, vals) in mine {
                let Some((item, tx)) = find(fixture) else {
                    continue;
                };
                let mut new = tx.step(&vals);
                if by_fx.iter().any(|i| items[*i].0.id == item.id) {
                    tx.add_light(&mut new);
                }
                step.values
                    .extend(new.into_iter().map(|(channel, value)| ChannelValue {
                        fixture,
                        channel,
                        value,
                    }));
            }
        }
    }

    // ---- mappings, touch elements, audio triggers ----
    let map = |ch: ChannelRef| match find(ch.fixture) {
        Some((_, tx)) => tx.channel(ch.channel).map(|channel| ChannelRef {
            fixture: ch.fixture,
            channel,
        }),
        None => Some(ch),
    };
    let list = |channels: &mut Vec<ChannelRef>| {
        let mut new: Vec<ChannelRef> = Vec::with_capacity(channels.len());
        for c in channels.iter().filter_map(|c| map(*c)) {
            if !new.contains(&c) {
                new.push(c);
            }
        }
        *channels = new;
    };
    for_controls(show, &mut |c| {
        if let Control::Channel { channel } = c {
            match map(*channel) {
                Some(new) => *channel = new,
                None => return false,
            }
        }
        true
    });
    for_ranges(show, &mut |c, channels| plan.follow_range(c, channels));
    let is_range = |c: Option<Control>| matches!(c, Some(Control::Range { .. }));
    for lists in [&mut show.mappings.keyboard, &mut show.mappings.midi] {
        lists.retain_mut(|m| {
            // (ranges are done, with their channels)
            if m.channels.is_empty() || is_range(Some(m.control)) {
                return true;
            }
            let before = channels_key(&m.channels);
            list(&mut m.channels);
            // the element is “the fader with exactly these channels”
            if let Some(Control::Ui { key, fader: true }) = &mut m.element {
                *key ^= before ^ channels_key(&m.channels);
            }
            !(m.channels.is_empty() && m.control == Control::Channels)
        });
    }
    for item in show.touch.pages.iter_mut().flat_map(|p| &mut p.items) {
        if !is_range(item.control) {
            list(&mut item.channels);
        }
    }
    for_triggers(show, &mut |t| {
        if !is_range(t.control) {
            list(&mut t.channels);
        }
    });

    // ---- patch ----
    let changes: Vec<&ReplaceItem> = items.iter().map(|(i, _)| *i).collect();
    show.upsert_fixture_type(plan.new_type.clone());
    for item in changes {
        if let Some(f) = show.fixture_mut(item.id) {
            f.type_key = plan.new_type.key.clone();
            f.address = item.new_address;
            f.limits = item.limits;
            if item.shape_auto {
                f.plan_shape = None;
            }
        }
    }
    show.sync_heads();
}

/// [`apply_replace`] on the show of an engine; programmer and live values of
/// the fixtures are translated too.
pub fn apply_to_engine(e: &mut Engine, plan: &ReplacePlan) {
    let collect = |m: &crate::fasthash::FastMap<ChannelRef, u8>| -> Vec<(ChannelRef, u8)> {
        m.iter().map(|(c, v)| (*c, *v)).collect()
    };
    let (programmer, live) = (collect(e.programmer()), collect(e.live()));
    apply_replace(e.show_mut(), plan);
    e.clear_programmer();
    for (ch, v) in plan.translate_values(&programmer) {
        e.set_programmer(ch, v);
    }
    e.replace_live(plan.translate_values(&live).into_iter().collect());
    e.sync();
}

#[cfg(test)]
mod tests;
