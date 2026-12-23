//! Fixtures with several heads or segments (multi-head moving bars, pixel
//! bars): the fixture type says which channels belong to which head and
//! where each head sits in a grid ([`HeadLayout`]). The show patches each
//! head as a fixture of its own ([`Show::heads`]) that shares the address
//! block of the whole fixture – so groups, effects, scenes and tracking work
//! on the single heads like on any other fixture. Channels that belong to no
//! head (master dimmer, strobe, macros) stay with the whole fixture.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::fixture::{ChannelDef, ChannelKind, FixtureType};
use crate::show::{Fixture, FixtureId, FixtureLimits, Show};

/// Heads of a fixture type, arranged in a grid of cells.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeadLayout {
    pub columns: u8,
    pub rows: u8,
    #[serde(default)]
    pub heads: Vec<HeadDef>,
}

/// One head: its channels and its cell in the grid.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HeadDef {
    /// Channels of the fixture type (0-based) that belong to the head.
    pub channels: Vec<u16>,
    /// Cell in the grid: column, row (0-based, row 0 at the top).
    pub cell: [u8; 2],
}

/// Which fixture a head belongs to and which of its heads it is (0-based).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct HeadOf {
    pub parent: FixtureId,
    pub index: u8,
}

/// Key of the fixture type of a head: `<type key>#head<n>`.
const HEAD_KEY: &str = "#head";

/// Size of a cell in the stage plan (plan units, at plan size 1) and the
/// widest a whole grid gets there.
const PLAN_CELL: f32 = 0.024;
const PLAN_GRID_MAX: f32 = 0.18;

impl HeadLayout {
    /// Layout that says “one head” (stops the recognition by channel names).
    pub fn single() -> Self {
        Self {
            columns: 1,
            rows: 1,
            heads: Vec::new(),
        }
    }

    /// The heads in one row, in order.
    pub fn in_a_row(heads: Vec<Vec<u16>>) -> Self {
        let n = heads.len().min(usize::from(u8::MAX));
        Self {
            columns: n.max(1) as u8,
            rows: 1,
            heads: heads
                .into_iter()
                .take(n)
                .enumerate()
                .map(|(i, channels)| HeadDef {
                    channels,
                    cell: [i as u8, 0],
                })
                .collect(),
        }
    }

    /// Does the layout split the fixture (at least two heads)?
    pub fn is_split(&self) -> bool {
        self.heads.len() >= 2
    }

    /// Head a channel of the fixture type belongs to.
    pub fn head_of_channel(&self, channel: u16) -> Option<usize> {
        self.heads
            .iter()
            .position(|h| h.channels.contains(&channel))
    }

    /// Center of a cell relative to the center of the grid, in cells
    /// (x to the right, y down).
    pub fn cell_offset(&self, cell: [u8; 2]) -> [f32; 2] {
        let (c, r) = (f32::from(self.columns.max(1)), f32::from(self.rows.max(1)));
        [
            f32::from(cell[0]) + 0.5 - c / 2.0,
            f32::from(cell[1]) + 0.5 - r / 2.0,
        ]
    }

    /// First free cell (row by row), if any.
    pub fn free_cell(&self) -> Option<[u8; 2]> {
        (0..self.rows)
            .flat_map(|r| (0..self.columns).map(move |c| [c, r]))
            .find(|cell| !self.heads.iter().any(|h| h.cell == *cell))
    }

    /// Keeps the grid big enough for all heads and the cells inside it.
    pub fn fit(&mut self) {
        self.columns = self.columns.max(1);
        self.rows = self.rows.max(1);
        let need = self.heads.len();
        while usize::from(self.columns) * usize::from(self.rows) < need {
            if self.columns <= self.rows {
                self.columns += 1;
            } else {
                self.rows += 1;
            }
        }
        // heads outside the grid or on a taken cell move to a free one
        for i in 0..self.heads.len() {
            let cell = self.heads[i].cell;
            let outside = cell[0] >= self.columns || cell[1] >= self.rows;
            let taken = self.heads[..i].iter().any(|h| h.cell == cell);
            if outside || taken {
                let free = (0..self.rows)
                    .flat_map(|r| (0..self.columns).map(move |c| [c, r]))
                    .find(|c| !self.heads.iter().any(|h| h.cell == *c));
                if let Some(free) = free {
                    self.heads[i].cell = free;
                }
            }
        }
    }
}

impl FixtureType {
    /// Heads of the type: as set in the profile, otherwise recognized from
    /// the channel names. `None` = the fixture is one head.
    pub fn head_layout(&self) -> Option<HeadLayout> {
        match &self.heads {
            Some(l) => l.is_split().then(|| l.clone()),
            None if self.is_head_type() => None,
            None => detect_heads(&self.channels),
        }
    }

    /// Is this the type of a single head of another type?
    pub fn is_head_type(&self) -> bool {
        self.key.contains(HEAD_KEY)
    }

    /// Type of one head: its channels (names without the head number), the
    /// physical data of the whole fixture with the size of one cell.
    pub fn head_type(&self, layout: &HeadLayout, index: usize) -> Option<FixtureType> {
        let head = layout.heads.get(index)?;
        let channels = head
            .channels
            .iter()
            .filter_map(|&c| self.channels.get(usize::from(c)))
            .map(|c| ChannelDef {
                name: split_number(&c.name).map_or_else(|| c.name.clone(), |(base, _)| base),
                ..c.clone()
            })
            .collect();
        let physical = self.physical.map(|mut p| {
            let (along, across) = grid_axes(p.size_mm);
            p.size_mm[along] /= f32::from(layout.columns.max(1));
            p.size_mm[across] /= f32::from(layout.rows.max(1));
            p.lumens /= layout.heads.len() as f32;
            p.power /= layout.heads.len() as f32;
            p
        });
        Some(FixtureType {
            key: format!("{}{HEAD_KEY}{}", self.key, index + 1),
            manufacturer: self.manufacturer.clone(),
            model: self.model.clone(),
            mode: self.mode.clone(),
            channels,
            physical,
            heads: Some(HeadLayout::single()),
        })
    }
}

/// Axes of the housing (x = width, z = depth) the grid columns and rows run
/// along: the columns along the longer side.
fn grid_axes(size_mm: [f32; 3]) -> (usize, usize) {
    if size_mm[2] > size_mm[0] {
        (2, 0)
    } else {
        (0, 2)
    }
}

/// Splits a channel name into its name without the head number and the
/// number: “Red 3” → (“Red”, 3), “Pan 2 fine” → (“Pan fine”, 2),
/// “Pixel 4 Blue” → (“Blue”, 4).
fn split_number(name: &str) -> Option<(String, u32)> {
    let name = name.trim();
    // a trailing “fine” belongs to the name
    let lower = name.to_ascii_lowercase();
    if let Some(rest) = lower
        .strip_suffix("fine")
        .filter(|r| r.ends_with([' ', '-', '_']))
    {
        let rest = &name[..rest.len()];
        let (base, n) = split_number(rest.trim_end_matches([' ', '-', '_']))?;
        return Some((format!("{base} {}", &name[rest.len()..]), n));
    }
    const SEP: [char; 6] = [' ', '-', '_', '#', '.', ':'];
    const PARTS: [&str; 10] = [
        "head", "pixel", "segment", "section", "part", "cell", "zone", "beam", "led", "bar",
    ];
    // “Head 2”, “Pixel 4 Blue” → (number, rest)
    let part = |s: &str| -> Option<(u32, String)> {
        let lower = s.to_ascii_lowercase();
        let word = PARTS.iter().find(|w| lower.starts_with(*w))?;
        let rest = s[word.len()..].trim_start_matches(SEP);
        let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        if digits == 0 || digits > 3 {
            return None;
        }
        let n = rest[..digits].parse().ok()?;
        Some((n, rest[digits..].trim_start_matches(SEP).to_string()))
    };
    // part number in brackets: “Pan (Head 1)”
    if let Some(open) = name.strip_suffix(')').and_then(|n| n.rfind('(')) {
        let base = name[..open].trim_end();
        if let Some((n, rest)) = part(&name[open + 1..name.len() - 1]) {
            if rest.is_empty() && !base.is_empty() {
                return Some((base.to_string(), n));
            }
        }
        // anything else in brackets belongs to the name: “Pan 1 (Fine)”
        if !base.is_empty() {
            let (b, n) = split_number(base)?;
            return Some((format!("{b} {}", &name[open..]), n));
        }
    }
    // trailing number: “Red 3”, “Red03”
    let digits = name.len() - name.trim_end_matches(|c: char| c.is_ascii_digit()).len();
    if digits > 0 && digits <= 3 {
        let base = name[..name.len() - digits].trim_end_matches(SEP);
        let n: u32 = name[name.len() - digits..].parse().ok()?;
        if base.ends_with(|c: char| c.is_alphabetic() || c == ')') {
            return Some((base.to_string(), n));
        }
    }
    // leading part number: “Head 2 Pan”, “Pixel 4 Blue”
    let (n, base) = part(name)?;
    (!base.is_empty()).then_some((base, n))
}

/// Channel kinds that make a numbered set of channels a head (light or
/// movement of its own) – not e.g. “Gobo 1”/“Gobo 2” of a spot.
fn makes_a_head(kind: ChannelKind) -> bool {
    kind.is_htp()
        || kind.is_color_intensity()
        || matches!(kind, ChannelKind::Pan | ChannelKind::Tilt)
}

/// Recognizes heads by numbered channel names (“Pan 1”, “Red 1” … “Pan 6”,
/// “Red 6”): the channels that are numbered the same way across the most
/// names, with light or movement in each head. In one row, in number order.
pub fn detect_heads(channels: &[ChannelDef]) -> Option<HeadLayout> {
    // name → number → channels
    let mut names: BTreeMap<String, BTreeMap<u32, Vec<u16>>> = BTreeMap::new();
    for (i, c) in channels.iter().enumerate() {
        if let Some((base, n)) = split_number(&c.name) {
            names
                .entry(base.to_lowercase())
                .or_default()
                .entry(n)
                .or_default()
                .push(i as u16);
        }
    }
    // numberings (consecutive, at least two) → names numbered that way
    let mut sets: BTreeMap<Vec<u32>, Vec<&BTreeMap<u32, Vec<u16>>>> = BTreeMap::new();
    for by_number in names.values() {
        let numbers: Vec<u32> = by_number.keys().copied().collect();
        let consecutive = numbers.windows(2).all(|w| w[1] == w[0] + 1);
        if numbers.len() >= 2 && consecutive {
            sets.entry(numbers).or_default().push(by_number);
        }
    }
    let (numbers, members) = sets
        .into_iter()
        .filter(|(_, m)| {
            m.iter().any(|by| {
                by.values()
                    .flatten()
                    .any(|&c| makes_a_head(channels[usize::from(c)].kind))
            })
        })
        .max_by_key(|(numbers, m)| (m.len(), numbers.len()))?;
    let heads: Vec<Vec<u16>> = numbers
        .iter()
        .map(|n| {
            let mut chans: Vec<u16> = members
                .iter()
                .flat_map(|by| by.get(n).into_iter().flatten().copied())
                .collect();
            chans.sort_unstable();
            chans
        })
        .collect();
    // every head the same kinds of channels
    let kinds = |h: &Vec<u16>| {
        let mut k: Vec<String> = h
            .iter()
            .map(|&c| format!("{:?}", channels[usize::from(c)].kind))
            .collect();
        k.sort();
        k
    };
    let first = kinds(&heads[0]);
    if heads.iter().any(|h| kinds(h) != first) {
        return None;
    }
    Some(HeadLayout::in_a_row(heads))
}

/// Splits channels into `n` heads by repeating blocks: the longest run of
/// `n` blocks in a row whose channels have the same kinds (e.g. pan, tilt,
/// red, green, blue six times). Channels before and after stay with the
/// fixture. Indices into `kinds`.
pub fn distribute_blocks(kinds: &[ChannelKind], n: usize) -> Option<Vec<Vec<usize>>> {
    if n < 2 || kinds.len() < n {
        return None;
    }
    let mut best: Option<(usize, usize)> = None; // (block size, start)
    for size in (1..=kinds.len() / n).rev() {
        for start in 0..=kinds.len() - size * n {
            let block = &kinds[start..start + size];
            if (1..n).all(|k| &kinds[start + k * size..start + (k + 1) * size] == block) {
                best = Some((size, start));
                break;
            }
        }
        if best.is_some() {
            break;
        }
    }
    let (size, start) = best?;
    Some(
        (0..n)
            .map(|k| (start + k * size..start + (k + 1) * size).collect())
            .collect(),
    )
}

impl Show {
    /// All fixtures and heads.
    pub fn all_fixtures(&self) -> impl Iterator<Item = &Fixture> {
        self.fixtures.iter().chain(self.heads.iter())
    }

    /// Heads of a fixture in head order (empty for a fixture with one head).
    pub fn heads_of(&self, parent: FixtureId) -> Vec<FixtureId> {
        let mut out: Vec<(u8, FixtureId)> = self
            .heads
            .iter()
            .filter_map(|h| {
                let of = h.head?;
                (of.parent == parent).then_some((of.index, h.id))
            })
            .collect();
        out.sort_unstable();
        out.into_iter().map(|(_, id)| id).collect()
    }

    /// The fixture a head belongs to.
    pub fn parent_of(&self, id: FixtureId) -> Option<FixtureId> {
        self.fixture(id)?.head.map(|h| h.parent)
    }

    /// Head layout of a patched fixture (not of a head).
    pub fn head_layout_of(&self, id: FixtureId) -> Option<&HeadLayout> {
        let f = self.fixture(id)?;
        if f.head.is_some() {
            return None;
        }
        self.type_of(f)?.heads.as_ref().filter(|l| l.is_split())
    }

    /// Does this channel of a fixture belong to one of its heads (so it is
    /// controlled through the head)?
    pub fn is_head_channel(&self, id: FixtureId, channel: u16) -> bool {
        self.head_layout_of(id)
            .is_some_and(|l| l.head_of_channel(channel).is_some())
    }

    /// Where a channel of a fixture is set: on the head it belongs to (the
    /// head's own channel), otherwise on the fixture itself. So the whole
    /// fixture and its single heads program the same values.
    pub fn channel_owner(&self, id: FixtureId, channel: u16) -> crate::show::ChannelRef {
        let own = crate::show::ChannelRef {
            fixture: id,
            channel,
        };
        let Some(layout) = self.head_layout_of(id) else {
            return own;
        };
        let Some(index) = layout.head_of_channel(channel) else {
            return own;
        };
        let Some(head) = self.heads_of(id).get(index).copied() else {
            return own;
        };
        layout.heads[index]
            .channels
            .iter()
            .position(|c| *c == channel)
            .map_or(own, |i| crate::show::ChannelRef {
                fixture: head,
                channel: i as u16,
            })
    }

    /// DMX address of a channel of a fixture or head.
    pub fn dmx_address(&self, f: &Fixture, channel: u16) -> Option<u16> {
        let Some(of) = f.head else {
            return Some(f.address + channel);
        };
        let parent = self.fixture(of.parent)?;
        let layout = self.type_of(parent)?.heads.as_ref()?;
        let c = *layout
            .heads
            .get(usize::from(of.index))?
            .channels
            .get(usize::from(channel))?;
        Some(parent.address + c)
    }

    /// Output level of the fixture a head belongs to (0–1): its own dimmer
    /// channel (master dimmer), 1 without one or for other fixtures.
    pub fn master_level(&self, frame: &crate::DmxFrame, id: FixtureId) -> f32 {
        let Some(parent) = self.parent_of(id).and_then(|p| self.fixture(p)) else {
            return 1.0;
        };
        let Some(ty) = self.type_of(parent) else {
            return 1.0;
        };
        ty.channels
            .iter()
            .enumerate()
            .find(|(i, c)| c.kind.is_htp() && !self.is_head_channel(parent.id, *i as u16))
            .and_then(|(i, _)| frame.get(usize::from(parent.universe), parent.address + i as u16))
            .map_or(1.0, |v| f32::from(v) / 255.0)
    }

    /// Position of a head in the stage plan: its cell on the fixture,
    /// turned with the fixture.
    pub(crate) fn head_plan_position(&self, head: &Fixture) -> Option<[f32; 2]> {
        let of = head.head?;
        let layout = self.head_layout_of(of.parent)?;
        let cell = layout.heads.get(usize::from(of.index))?.cell;
        let [dx, dy] = layout.cell_offset(cell);
        let size = self.head_cell_size(of.parent);
        let (s, c) = self.plan_rotation(of.parent).to_radians().sin_cos();
        let (x, y) = (dx * size, dy * size);
        let [px, py] = self.plan_position(of.parent);
        Some([px + x * c - y * s, py + x * s + y * c])
    }

    /// Size of a head cell of a fixture in the stage plan (plan units).
    pub fn head_cell_size(&self, parent: FixtureId) -> f32 {
        let n = self
            .head_layout_of(parent)
            .map_or(1, |l| l.columns.max(l.rows));
        PLAN_CELL.min(PLAN_GRID_MAX / f32::from(n.max(1))) * self.plan_size(parent)
    }

    /// Axes of the housing of a fixture (0 = x, 2 = z) that lie horizontally
    /// and vertically in its stage plan symbol: the longer side first.
    pub fn housing_axes(&self, id: FixtureId) -> (usize, usize) {
        grid_axes(
            self.fixture(id)
                .and_then(|f| self.type_of(f))
                .and_then(|t| t.physical)
                .map_or([0.0; 3], |p| p.size_mm),
        )
    }

    /// Placement of a head in 3D space: its cell on the fixture (by the size
    /// of the fixture), turned with the fixture.
    pub(crate) fn head_placement3d(&self, head: &Fixture) -> Option<crate::venue::Placement> {
        let of = head.head?;
        let layout = self.head_layout_of(of.parent)?;
        let cell = layout.heads.get(usize::from(of.index))?.cell;
        let parent = self.placement3d(of.parent);
        let size = self
            .fixture(of.parent)
            .and_then(|f| self.type_of(f))
            .and_then(|t| t.physical)
            .map_or([0.0; 3], |p| p.size_mm);
        // columns along the longer side of the housing; without a size
        // 15 cm per head
        let (along, across) = grid_axes(size);
        let length = |axis: usize, cells: u8| {
            if size[axis] > 1.0 {
                size[axis] / 1000.0
            } else {
                0.15 * f32::from(cells)
            }
        };
        let [dx, dy] = layout.cell_offset(cell);
        let mut local = [0.0; 3];
        local[along] = dx * length(along, layout.columns) / f32::from(layout.columns.max(1));
        local[across] = dy * length(across, layout.rows) / f32::from(layout.rows.max(1));
        let r = crate::venue::rotation(parent.rotation);
        let offset =
            [0, 1, 2].map(|i| r[0][i] * local[0] + r[1][i] * local[1] + r[2][i] * local[2]);
        Some(crate::venue::Placement {
            position: [0, 1, 2].map(|i| parent.position[i] + offset[i]),
            rotation: parent.rotation,
        })
    }

    /// Makes the heads follow the patch: every fixture whose type has
    /// several heads gets one head fixture per head (with the address,
    /// universe, limits and name of the fixture: “Bar 1.3”), heads of
    /// fixtures that are gone or have fewer heads now are removed along
    /// with their scene values. Heads keep their IDs. Cheap when nothing
    /// changed.
    pub fn sync_heads(&mut self) {
        // recognized layouts are stored with the type: the output looks them up
        for ty in &mut self.fixture_types {
            if ty.heads.is_none() && !ty.is_head_type() {
                if let Some(l) = detect_heads(&ty.channels) {
                    ty.heads = Some(l);
                }
            }
        }
        struct Want {
            of: HeadOf,
            name: String,
            type_key: String,
            universe: u8,
            address: u16,
            limits: FixtureLimits,
        }
        let mut wanted = Vec::new();
        let mut types: Vec<FixtureType> = Vec::new();
        for f in &self.fixtures {
            let Some(ty) = self.type_of(f) else {
                continue;
            };
            let Some(layout) = ty.heads.as_ref().filter(|l| l.is_split()) else {
                continue;
            };
            // heads with the same channels share a type (one fader for all)
            let mut own: Vec<FixtureType> = Vec::new();
            for i in 0..layout.heads.len().min(usize::from(u8::MAX)) {
                let Some(mut ht) = ty.head_type(layout, i) else {
                    continue;
                };
                match own.iter().find(|t| t.channels == ht.channels) {
                    Some(same) => ht.key.clone_from(&same.key),
                    None => own.push(ht.clone()),
                }
                wanted.push(Want {
                    of: HeadOf {
                        parent: f.id,
                        index: i as u8,
                    },
                    name: format!("{}.{}", f.name, i + 1),
                    type_key: ht.key.clone(),
                    universe: f.universe,
                    address: f.address,
                    limits: f.limits,
                });
                if !types.iter().any(|t| t.key == ht.key) {
                    types.push(ht);
                }
            }
        }
        for t in types {
            if self.fixture_type(&t.key) != Some(&t) {
                self.upsert_fixture_type(t);
            }
        }
        let mut next = self.all_fixtures().map(|f| f.id.0).max().unwrap_or(0) + 1;
        let mut heads = Vec::with_capacity(wanted.len());
        for w in wanted {
            let mut h = match self.heads.iter().find(|h| h.head == Some(w.of)) {
                Some(h) => h.clone(),
                None => {
                    let id = FixtureId(next);
                    next += 1;
                    Fixture {
                        id,
                        name: String::new(),
                        type_key: String::new(),
                        universe: 0,
                        address: 0,
                        plan_pos: None,
                        plan_shape: None,
                        plan_size: None,
                        plan_rotation: None,
                        limits: FixtureLimits::default(),
                        place3d: None,
                        head: Some(w.of),
                    }
                }
            };
            h.name = w.name;
            h.type_key = w.type_key;
            h.universe = w.universe;
            h.address = w.address;
            h.limits = w.limits;
            heads.push(h);
        }
        heads.sort_by_key(|h| h.id);
        if heads != self.heads {
            let gone: Vec<FixtureId> = self
                .heads
                .iter()
                .filter(|h| !heads.iter().any(|n| n.id == h.id))
                .map(|h| h.id)
                .collect();
            self.heads = heads;
            for id in gone {
                self.forget_fixture(id);
            }
        }
        // types of heads that are no longer patched
        if self
            .fixture_types
            .iter()
            .any(|t| t.is_head_type() && !self.heads.iter().any(|h| h.type_key == t.key))
        {
            let used: Vec<String> = self.heads.iter().map(|h| h.type_key.clone()).collect();
            self.fixture_types
                .retain(|t| !t.is_head_type() || used.contains(&t.key));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::ChannelKind as K;
    use crate::show::{ChannelRef, ChannelValue, Step};
    use crate::{DmxFrame, Engine};

    fn ch(name: &str, kind: K) -> ChannelDef {
        ChannelDef::new(name, kind)
    }

    /// Bar with a master dimmer and three heads with pan, tilt and RGB.
    fn bar() -> FixtureType {
        let mut channels = vec![ch("Master Dimmer", K::Dimmer), ch("Strobe", K::Strobe)];
        for n in 1..=3 {
            channels.push(ch(&format!("Pan {n}"), K::Pan));
            channels.push(ch(&format!("Tilt {n}"), K::Tilt));
            channels.push(ch(&format!("Red {n}"), K::Red));
            channels.push(ch(&format!("Green {n}"), K::Green));
            channels.push(ch(&format!("Blue {n}"), K::Blue));
        }
        channels.push(ch("Auto Program 2", K::Program));
        FixtureType {
            key: "test/bar".into(),
            manufacturer: "Test".into(),
            model: "Bar".into(),
            mode: "17ch".into(),
            channels,
            physical: None,
            heads: None,
        }
    }

    #[test]
    fn names_split_into_name_and_number() {
        let s = |n: &str| split_number(n);
        assert_eq!(s("Red 3"), Some(("Red".into(), 3)));
        assert_eq!(s("Red03"), Some(("Red".into(), 3)));
        assert_eq!(s("Pan 2 fine"), Some(("Pan fine".into(), 2)));
        assert_eq!(s("Pixel 4 Blue"), Some(("Blue".into(), 4)));
        assert_eq!(s("Head 1 Tilt"), Some(("Tilt".into(), 1)));
        assert_eq!(s("Pan"), None);
        assert_eq!(s("Pan fine"), None);
        assert_eq!(s("Pan (Head 2)"), Some(("Pan".into(), 2)));
        assert_eq!(s("Pan 3 (Fine)"), Some(("Pan (Fine)".into(), 3)));
        assert_eq!(s("Red Every third +1"), None);
    }

    #[test]
    fn heads_are_recognized_by_numbered_names() {
        let l = bar().head_layout().expect("three heads");
        assert_eq!((l.columns, l.rows), (3, 1));
        assert_eq!(l.heads.len(), 3);
        assert_eq!(l.heads[0].channels, vec![2, 3, 4, 5, 6]);
        assert_eq!(l.heads[2].channels, vec![12, 13, 14, 15, 16]);
        // master channels and the lone numbered program stay with the fixture
        assert_eq!(l.head_of_channel(0), None);
        assert_eq!(l.head_of_channel(17), None);
    }

    #[test]
    fn numbered_wheels_are_no_heads() {
        let ty = FixtureType {
            channels: vec![
                ch("Pan", K::Pan),
                ch("Tilt", K::Tilt),
                ch("Gobo 1", K::Gobo),
                ch("Gobo 2", K::Gobo),
                ch("Dimmer", K::Dimmer),
            ],
            ..bar()
        };
        assert_eq!(ty.head_layout(), None);
    }

    #[test]
    fn a_layout_without_heads_turns_recognition_off() {
        let ty = FixtureType {
            heads: Some(HeadLayout::single()),
            ..bar()
        };
        assert_eq!(ty.head_layout(), None);
    }

    #[test]
    fn head_types_have_plain_channel_names() {
        let ty = bar();
        let l = ty.head_layout().unwrap();
        let h = ty.head_type(&l, 1).unwrap();
        assert_eq!(h.key, "test/bar#head2");
        let names: Vec<&str> = h.channels.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Pan", "Tilt", "Red", "Green", "Blue"]);
        assert!(h.head_layout().is_none(), "a head has no heads");
    }

    fn show_with_bar() -> (Show, FixtureId) {
        let mut s = Show::new("T", 1);
        s.upsert_fixture_type(bar());
        let id = s.add_fixture("Bar 1", "test/bar", 0, 10).unwrap();
        (s, id)
    }

    #[test]
    fn patching_creates_the_heads() {
        let (s, id) = show_with_bar();
        let heads = s.heads_of(id);
        assert_eq!(heads.len(), 3);
        let h = s.fixture(heads[1]).unwrap();
        assert_eq!(h.name, "Bar 1.2");
        assert_eq!(s.parent_of(heads[1]), Some(id));
        assert_eq!(s.type_of(h).unwrap().channels.len(), 5);
        // the same channels on every head: one type for all
        assert!(heads
            .iter()
            .all(|x| s.fixture(*x).unwrap().type_key == "test/bar#head1"));
        // red of head 2 = channel 9 of the bar = address 19
        assert_eq!(s.dmx_address(h, 2), Some(19));
        assert!(s.is_head_channel(id, 9));
        assert!(!s.is_head_channel(id, 0));
        // the heads do not occupy addresses of their own
        assert!(s.check_placement("test/bar", 0, 30, None).is_ok());
        assert_eq!(s.address_map(0)[9], Some(id));
    }

    #[test]
    fn channels_of_the_fixture_are_set_on_their_head() {
        let (s, id) = show_with_bar();
        let heads = s.heads_of(id);
        // “Red 2” (channel 9) is the red of head 2
        let ch = s.channel_owner(id, 9);
        assert_eq!((ch.fixture, ch.channel), (heads[1], 2));
        // the master dimmer stays with the bar
        let ch = s.channel_owner(id, 0);
        assert_eq!((ch.fixture, ch.channel), (id, 0));
    }

    #[test]
    fn heads_keep_their_ids_and_follow_the_fixture() {
        let (mut s, id) = show_with_bar();
        let before = s.heads_of(id);
        s.fixture_mut(id).unwrap().name = "Left".into();
        s.repatch_fixture(id, 0, 100).unwrap();
        assert_eq!(s.heads_of(id), before);
        let h = s.fixture(before[0]).unwrap();
        assert_eq!((h.name.as_str(), h.address), ("Left.1", 100));
        // a later fixture gets an ID no head has
        let other = s.add_fixture("Bar 2", "test/bar", 0, 200).unwrap();
        assert!(!before.contains(&other));
        assert_eq!(s.heads.len(), 6);
    }

    #[test]
    fn removing_the_fixture_removes_its_heads_and_their_values() {
        let (mut s, id) = show_with_bar();
        let heads = s.heads_of(id);
        let g = s.add_group("Heads", heads.clone());
        let scene = s.add_scene(
            "Look",
            None,
            vec![Step::new(vec![ChannelValue {
                fixture: heads[0],
                channel: 2,
                value: 255,
            }])],
        );
        s.remove_fixture(id);
        assert!(s.heads.is_empty());
        assert!(s.fixture_types.iter().all(|t| !t.is_head_type()));
        assert!(s
            .groups
            .iter()
            .find(|x| x.id == g)
            .unwrap()
            .fixtures
            .is_empty());
        assert!(s.scene(scene).unwrap().steps[0].values.is_empty());
    }

    #[test]
    fn heads_survive_saving_and_loading() {
        let (s, id) = show_with_bar();
        let loaded = Show::from_json(&s.to_json().unwrap()).unwrap();
        assert_eq!(loaded.heads_of(id), s.heads_of(id));
        assert_eq!(loaded, s);
    }

    #[test]
    fn head_values_reach_the_output_and_win_over_the_fixture() {
        let (s, id) = show_with_bar();
        let heads = s.heads_of(id);
        let mut e = Engine::new(s);
        // the bar's own “Red 2” and the head's red
        e.set_live(
            ChannelRef {
                fixture: id,
                channel: 9,
            },
            10,
        );
        e.set_live(
            ChannelRef {
                fixture: heads[1],
                channel: 2,
            },
            200,
        );
        // head 3 untouched: the bar's value stays
        e.set_live(
            ChannelRef {
                fixture: id,
                channel: 14,
            },
            77,
        );
        let mut frame = DmxFrame::new(1);
        e.render(&mut frame);
        assert_eq!(frame.get(0, 19), Some(200));
        assert_eq!(frame.get(0, 24), Some(77));
    }

    #[test]
    fn heads_sit_side_by_side_in_the_plan() {
        let (mut s, id) = show_with_bar();
        s.fixture_mut(id).unwrap().plan_pos = Some([0.5, 0.5]);
        let heads = s.heads_of(id);
        let x: Vec<f32> = heads.iter().map(|h| s.plan_position(*h)[0]).collect();
        assert!(x[0] < 0.5 && (x[1] - 0.5).abs() < 1e-6 && x[2] > 0.5);
        let p: Vec<[f32; 3]> = heads.iter().map(|h| s.placement3d(*h).position).collect();
        assert!(p[0][0] < p[1][0] && p[1][0] < p[2][0]);
    }

    #[test]
    fn blocks_are_found_between_master_channels() {
        let mut kinds = vec![K::Dimmer, K::Strobe];
        for _ in 0..6 {
            kinds.extend([K::Pan, K::Tilt, K::Red, K::Green, K::Blue, K::White]);
        }
        kinds.push(K::Program);
        let heads = distribute_blocks(&kinds, 6).unwrap();
        assert_eq!(heads.len(), 6);
        assert_eq!(heads[0], (2..8).collect::<Vec<_>>());
        assert_eq!(heads[5], (32..38).collect::<Vec<_>>());
        // no repeating pattern for that many heads
        assert_eq!(distribute_blocks(&[K::Pan, K::Tilt, K::Dimmer], 2), None);
    }

    #[test]
    fn grid_grows_for_all_heads() {
        let mut l = HeadLayout::in_a_row(vec![vec![0], vec![1], vec![2]]);
        l.columns = 1;
        l.fit();
        assert!(usize::from(l.columns) * usize::from(l.rows) >= 3);
        let mut cells: Vec<[u8; 2]> = l.heads.iter().map(|h| h.cell).collect();
        cells.sort_unstable();
        cells.dedup();
        assert_eq!(cells.len(), 3);
    }
}
