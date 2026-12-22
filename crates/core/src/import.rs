//! Import selected scenes from another show into the current one.
//!
//! Two steps, so the interface can show the result of the first before the
//! second changes anything:
//!
//! 1. [`match_fixtures`] maps the fixtures of the other show to the current
//!    patch (the patch itself is never changed by an import).
//! 2. [`import_scenes`] copies the selected scenes with new IDs and rewrites
//!    every reference: channel values and effect fixtures through the fixture
//!    match, jump targets, the scenes and SCENE GROUPS inside a SUPER SCENE
//!    and the targets of audio triggers through the new IDs. Whatever a
//!    selected scene needs comes along – once, even if several scenes use it.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::fixture::{ChannelKind, FixtureType};
use crate::mapping::{Control, SceneTarget};
use crate::scene_group::{GroupMember, SceneGroup};
use crate::show::{
    BankScope, ChannelRef, ChannelValue, FixtureId, GroupId, Scene, SceneId, Show, ZoneId,
};
use crate::timeline::{ClipContent, Timeline};

/// Why a fixture of the other show belongs to a fixture of the current one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatchRule {
    /// Same universe and address, same fixture type and mode.
    Address,
    /// Same name, same fixture type and mode (patched elsewhere).
    Name,
    /// Same name, another type or mode with the same channel functions: the
    /// values move to the channels of the same kind.
    NameRemapped,
}

/// Fixture of the current show that takes over the values of a fixture of
/// the other show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixtureLink {
    /// Fixture in the current show.
    pub fixture: FixtureId,
    pub rule: MatchRule,
    /// Channel of the other fixture (index) → channel of this one. `None`:
    /// the channel numbers stay as they are (same type).
    pub channels: Option<Vec<Option<u16>>>,
}

impl FixtureLink {
    /// Channel number in the current show (`None`: no such function there).
    fn channel(&self, channel: u16) -> Option<u16> {
        match &self.channels {
            // the virtual dimmer exists on both sides (same channel functions)
            _ if channel == ChannelRef::VIRTUAL_DIMMER => Some(channel),
            None => Some(channel),
            Some(map) => map.get(usize::from(channel)).copied().flatten(),
        }
    }
}

/// One fixture of the other show and what it maps to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixtureMatchEntry {
    /// ID in the other show.
    pub source: FixtureId,
    pub name: String,
    /// `None`: no fixture of the current show fits – its values are dropped.
    pub link: Option<FixtureLink>,
}

/// Result of [`match_fixtures`]: every fixture of the other show, in patch
/// order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FixtureMatch {
    pub entries: Vec<FixtureMatchEntry>,
}

impl FixtureMatch {
    pub fn total(&self) -> usize {
        self.entries.len()
    }

    pub fn matched(&self) -> usize {
        self.entries.iter().filter(|e| e.link.is_some()).count()
    }

    /// Fixtures of the other show without a counterpart.
    pub fn unmatched(&self) -> impl Iterator<Item = &FixtureMatchEntry> {
        self.entries.iter().filter(|e| e.link.is_none())
    }

    pub fn link(&self, source: FixtureId) -> Option<&FixtureLink> {
        self.entries
            .iter()
            .find(|e| e.source == source)
            .and_then(|e| e.link.as_ref())
    }

    /// Fixture of the current show for a fixture of the other one.
    pub fn fixture(&self, source: FixtureId) -> Option<FixtureId> {
        self.link(source).map(|l| l.fixture)
    }
}

/// Same fixture type in the same mode: the channel numbers mean the same.
/// The key decides (or manufacturer, model and mode if the profile came from
/// another source); the channel count must agree in any case.
fn same_type(a: &FixtureType, b: &FixtureType) -> bool {
    let same = |x: &str, y: &str| x.trim().eq_ignore_ascii_case(y.trim());
    a.channels.len() == b.channels.len()
        && (a.key == b.key
            || (same(&a.manufacturer, &b.manufacturer)
                && same(&a.model, &b.model)
                && same(&a.mode, &b.mode)))
}

fn same_name(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

/// Channel map between two different types – only if it is trivial: both have
/// exactly the same channel functions (the same kinds equally often, unused
/// channels aside), merely in another order. The n-th channel of a kind goes
/// to the n-th channel of that kind.
///
/// Deliberately simple. A full channel mapper (fine channels, color mixing,
/// wheels) belongs to “replace fixture” (`core/src/replace.rs`); once that
/// exists this is the place to reuse it.
fn remap_by_kind(from: &FixtureType, to: &FixtureType) -> Option<Vec<Option<u16>>> {
    let positions = |ty: &FixtureType| {
        let mut by_kind: HashMap<ChannelKind, Vec<u16>> = HashMap::new();
        for (i, c) in ty.channels.iter().enumerate() {
            if c.kind != ChannelKind::NoFunction {
                by_kind.entry(c.kind).or_default().push(i as u16);
            }
        }
        by_kind
    };
    let (src, dst) = (positions(from), positions(to));
    let same_functions = src.len() == dst.len()
        && src
            .iter()
            .all(|(k, list)| dst.get(k).is_some_and(|d| d.len() == list.len()));
    if !same_functions {
        return None;
    }
    let mut map = vec![None; from.channels.len()];
    for (kind, list) in &src {
        for (n, &i) in list.iter().enumerate() {
            map[usize::from(i)] = Some(dst[kind][n]);
        }
    }
    Some(map)
}

/// Maps the fixtures of `other` to those of `current`. Rules in this order,
/// each fixture of the current show is used once at most:
///
/// 1. same universe and address and the same type/mode,
/// 2. same name and the same type/mode,
/// 3. same name with another type/mode whose channel functions are the same
///    (see [`MatchRule::NameRemapped`]).
///
/// Everything else stays unmatched.
pub fn match_fixtures(current: &Show, other: &Show) -> FixtureMatch {
    let mut links: Vec<Option<FixtureLink>> = vec![None; other.fixtures.len()];
    let mut taken: BTreeSet<FixtureId> = BTreeSet::new();
    for rule in [MatchRule::Address, MatchRule::Name, MatchRule::NameRemapped] {
        for (i, src) in other.fixtures.iter().enumerate() {
            if links[i].is_some() {
                continue;
            }
            let Some(src_ty) = other.type_of(src) else {
                continue;
            };
            let hit = current
                .fixtures
                .iter()
                .filter(|f| !taken.contains(&f.id))
                .find_map(|f| {
                    let ty = current.type_of(f)?;
                    let channels = match rule {
                        MatchRule::Address => {
                            let same_place = f.universe == src.universe && f.address == src.address;
                            (same_place && same_type(src_ty, ty)).then_some(None)
                        }
                        MatchRule::Name => {
                            (same_name(&f.name, &src.name) && same_type(src_ty, ty)).then_some(None)
                        }
                        MatchRule::NameRemapped => same_name(&f.name, &src.name)
                            .then(|| remap_by_kind(src_ty, ty))
                            .flatten()
                            .map(Some),
                    }?;
                    Some(FixtureLink {
                        fixture: f.id,
                        rule,
                        channels,
                    })
                });
            if let Some(link) = hit {
                taken.insert(link.fixture);
                links[i] = Some(link);
            }
        }
    }
    FixtureMatch {
        entries: other
            .fixtures
            .iter()
            .zip(links)
            .map(|(f, link)| FixtureMatchEntry {
                source: f.id,
                name: f.name.clone(),
                link,
            })
            .collect(),
    }
}

/// Where imported scenes go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ImportTarget {
    /// All into this bank of the current show.
    Bank(ZoneId),
    /// Into new banks named after the banks they come from.
    NewBank,
}

/// What [`import_scenes`] did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ImportReport {
    /// New IDs of the selected scenes, in the order of the other show.
    pub scenes: Vec<SceneId>,
    /// New IDs of the scenes that came along because a selected scene uses
    /// them (jump targets, blocks of a SUPER SCENE, trigger targets).
    pub dependencies: Vec<SceneId>,
    /// Banks created for the import.
    pub new_banks: Vec<ZoneId>,
    /// SCENE GROUPS that came along (new IDs).
    pub scene_groups: Vec<u32>,
    /// Fixture groups created because an audio trigger selects them.
    pub fixture_groups: Vec<GroupId>,
    /// Channel values taken over.
    pub values_imported: usize,
    /// Channel values dropped because their fixture has no match.
    pub values_dropped: usize,
    /// Fixtures removed from effects because they have no match.
    pub effect_fixtures_dropped: usize,
    /// Other references that could not be resolved (trigger targets, banks
    /// in release/protect lists, blocks of scenes that no longer exist).
    pub references_dropped: usize,
    /// Media files (audio, video) of the imported SUPER SCENES. The paths
    /// are kept as they are; the caller checks which ones are missing.
    pub media: Vec<String>,
}

impl ImportReport {
    /// Everything that was added: selected scenes and what came along.
    pub fn all_scenes(&self) -> impl Iterator<Item = SceneId> + '_ {
        self.scenes.iter().chain(&self.dependencies).copied()
    }

    /// Media paths for which `exists` says no.
    pub fn missing_media(&self, exists: impl Fn(&str) -> bool) -> Vec<&str> {
        self.media
            .iter()
            .map(String::as_str)
            .filter(|p| !exists(p))
            .collect()
    }
}

/// Timelines of a scene (a SUPER SCENE has one).
fn timelines(scene: &Scene) -> impl Iterator<Item = &Timeline> {
    scene.effects.iter().filter_map(|e| e.timeline.as_ref())
}

/// What the selected scenes need from the other show.
#[derive(Default)]
struct Needed {
    scenes: BTreeSet<SceneId>,
    scene_groups: BTreeSet<u32>,
    fixture_groups: BTreeSet<GroupId>,
}

impl Needed {
    /// Follows jump targets, timeline blocks, SCENE GROUPS and trigger
    /// targets until nothing new turns up.
    fn collect(other: &Show, selected: &BTreeSet<SceneId>) -> Self {
        let mut n = Needed {
            scenes: selected.clone(),
            ..Default::default()
        };
        let mut queue: Vec<SceneId> = selected.iter().copied().collect();
        while let Some(id) = queue.pop() {
            let Some(scene) = other.scene(id) else {
                continue;
            };
            let mut refs = scene.settings.jump_to_scenes.clone();
            for clip in timelines(scene)
                .flat_map(|t| &t.tracks)
                .flat_map(|t| &t.clips)
            {
                match &clip.content {
                    ClipContent::Scene(s) => refs.push(*s),
                    ClipContent::Group { group, members } => {
                        if let Some(g) = other.scene_group(*group) {
                            n.scene_groups.insert(*group);
                            refs.extend(g.members.iter().map(|m| m.scene));
                        }
                        refs.extend(members.iter().flatten().map(|m| m.scene));
                    }
                    ClipContent::Audio { triggers, .. } => {
                        for trigger in triggers {
                            match trigger.control {
                                Some(Control::Scene {
                                    target: SceneTarget::Scene { id },
                                }) => refs.push(id),
                                Some(Control::Group { id: Some(g) }) => {
                                    n.fixture_groups.insert(g);
                                }
                                _ => {}
                            }
                        }
                    }
                    ClipContent::Video { .. } | ClipContent::Obs(_) => {}
                }
            }
            for r in refs {
                if other.scene(r).is_some() && n.scenes.insert(r) {
                    queue.push(r);
                }
            }
        }
        n
    }
}

/// ID translation from the other show to the current one.
#[derive(Default)]
struct Maps<'a> {
    fixtures: BTreeMap<FixtureId, &'a FixtureLink>,
    scenes: BTreeMap<SceneId, SceneId>,
    zones: BTreeMap<ZoneId, ZoneId>,
    scene_groups: BTreeMap<u32, u32>,
    fixture_groups: BTreeMap<GroupId, GroupId>,
}

impl Maps<'_> {
    fn channel(&self, ch: ChannelRef) -> Option<ChannelRef> {
        let link = self.fixtures.get(&ch.fixture)?;
        Some(ChannelRef {
            fixture: link.fixture,
            channel: link.channel(ch.channel)?,
        })
    }

    fn members(&self, members: &[GroupMember]) -> Vec<GroupMember> {
        members
            .iter()
            .filter_map(|m| {
                Some(GroupMember {
                    scene: *self.scenes.get(&m.scene)?,
                    ..*m
                })
            })
            .collect()
    }

    /// Target of a trigger in the current show (`None`: it is not there).
    fn control(&self, c: Control) -> Option<Control> {
        Some(match c {
            Control::Scene {
                target: SceneTarget::Scene { id },
            } => Control::Scene {
                target: SceneTarget::Scene {
                    id: *self.scenes.get(&id)?,
                },
            },
            Control::Scene {
                target: SceneTarget::Index { zone, index },
            } => Control::Scene {
                target: SceneTarget::Index {
                    zone: *self.zones.get(&zone)?,
                    index,
                },
            },
            Control::ShowBank { zone: Some(z) } => Control::ShowBank {
                zone: Some(*self.zones.get(&z)?),
            },
            Control::ZonePause { zone } => Control::ZonePause {
                zone: *self.zones.get(&zone)?,
            },
            Control::ZoneStep { zone, delta } => Control::ZoneStep {
                zone: *self.zones.get(&zone)?,
                delta,
            },
            Control::Group { id: Some(g) } => Control::Group {
                id: Some(*self.fixture_groups.get(&g)?),
            },
            Control::Fixture { id } => Control::Fixture {
                id: self.fixtures.get(&id)?.fixture,
            },
            Control::Channel { channel } => Control::Channel {
                channel: self.channel(channel)?,
            },
            // nothing show-specific in the rest (blackout, master, sound …)
            other => other,
        })
    }

    fn scope(&self, scope: &BankScope, report: &mut ImportReport) -> BankScope {
        let BankScope::Banks(list) = scope else {
            return scope.clone();
        };
        let mut out = Vec::new();
        for z in list {
            match self.zones.get(z) {
                Some(n) if !out.contains(n) => out.push(*n),
                Some(_) => {}
                None => report.references_dropped += 1,
            }
        }
        BankScope::Banks(out)
    }

    fn timeline(&self, tl: &mut Timeline, report: &mut ImportReport) {
        for track in &mut tl.tracks {
            track.clips.retain_mut(|clip| {
                let keep = match &mut clip.content {
                    ClipContent::Scene(id) => match self.scenes.get(id) {
                        Some(new) => {
                            *id = *new;
                            true
                        }
                        // block of a scene that no longer exists
                        None => false,
                    },
                    ClipContent::Group { group, members } => {
                        let known = self.scene_groups.get(group).copied();
                        if let Some(m) = members {
                            *m = self.members(m);
                        }
                        // 0 is never a group: an own copy stays, labeled as
                        // before (“deleted”)
                        *group = known.unwrap_or(0);
                        known.is_some() || members.is_some()
                    }
                    ClipContent::Audio { path, triggers, .. } => {
                        if !report.media.contains(path) {
                            report.media.push(path.clone());
                        }
                        for trigger in triggers {
                            if let Some(c) = trigger.control {
                                trigger.control = self.control(c);
                                if trigger.control.is_none() {
                                    report.references_dropped += 1;
                                }
                            }
                            let before = trigger.channels.len();
                            // a value range only means the same on the same
                            // type and mode
                            let range = matches!(trigger.control, Some(Control::Range { .. }));
                            let same_type = |ch: &ChannelRef| {
                                self.fixtures
                                    .get(&ch.fixture)
                                    .is_some_and(|l| l.channels.is_none())
                            };
                            trigger.channels = trigger
                                .channels
                                .iter()
                                .filter(|ch| !range || same_type(ch))
                                .filter_map(|ch| self.channel(*ch))
                                .collect();
                            report.references_dropped += before - trigger.channels.len();
                            if range && trigger.channels.is_empty() {
                                trigger.control = None;
                            }
                        }
                        true
                    }
                    ClipContent::Video { path, .. } => {
                        if !report.media.contains(path) {
                            report.media.push(path.clone());
                        }
                        true
                    }
                    ClipContent::Obs(_) => true,
                };
                if !keep {
                    report.references_dropped += 1;
                }
                keep
            });
        }
    }

    /// Copy of a scene with all references rewritten (ID and bank are set by
    /// the caller).
    fn scene(&self, source: &Scene, report: &mut ImportReport) -> Scene {
        let mut scene = source.clone();
        for step in &mut scene.steps {
            let before = step.values.len();
            step.values = step
                .values
                .iter()
                .filter_map(|v| {
                    let ch = self.channel(v.channel_ref())?;
                    Some(ChannelValue {
                        fixture: ch.fixture,
                        channel: ch.channel,
                        value: v.value,
                    })
                })
                .collect();
            report.values_imported += step.values.len();
            report.values_dropped += before - step.values.len();
        }
        for effect in &mut scene.effects {
            let before = effect.fixtures.len();
            effect.fixtures = effect
                .fixtures
                .iter()
                .filter_map(|f| self.fixtures.get(f).map(|l| l.fixture))
                .collect();
            report.effect_fixtures_dropped += before - effect.fixtures.len();
            if let Some(tl) = effect.timeline.as_mut() {
                self.timeline(tl, report);
            }
        }
        let st = &mut scene.settings;
        st.jump_to_scenes = st
            .jump_to_scenes
            .iter()
            .filter_map(|id| self.scenes.get(id).copied())
            .collect();
        st.release_mode = self.scope(&st.release_mode, report);
        st.protect = self.scope(&st.protect, report);
        scene
    }
}

/// Copies the scenes `selection` (IDs in `other`) into `current`.
///
/// * The scenes get new IDs; `current` keeps everything it has. Names stay as
///   they are, also if a scene of that name exists already.
/// * Fixture references go through `fixtures` (from [`match_fixtures`]);
///   values and effect fixtures without a match are dropped and counted.
/// * Scenes a selected scene refers to (jump targets, blocks and SCENE GROUPS
///   of a SUPER SCENE, scene targets of audio triggers) come along, each
///   once. Media paths are kept and listed in the report.
/// * Fixtures and fixture types are never added.
/// * The order of the other show is preserved (banks, then scenes within).
pub fn import_scenes(
    current: &mut Show,
    other: &Show,
    selection: &[SceneId],
    fixtures: &FixtureMatch,
    target: ImportTarget,
) -> ImportReport {
    let mut report = ImportReport::default();
    let selected: BTreeSet<SceneId> = selection
        .iter()
        .copied()
        .filter(|id| other.scene(*id).is_some())
        .collect();
    if selected.is_empty() {
        return report;
    }
    let needed = Needed::collect(other, &selected);

    // Order of the other show: bank by bank, scenes as they lie in the bank
    let bank_pos = |z: Option<ZoneId>| {
        z.and_then(|z| other.zones.iter().position(|o| o.id == z))
            .unwrap_or(usize::MAX)
    };
    let mut order: Vec<&Scene> = other
        .scenes
        .iter()
        .filter(|s| needed.scenes.contains(&s.id))
        .collect();
    order.sort_by_key(|s| bank_pos(s.zone)); // stable: scene order stays

    let mut maps = Maps {
        fixtures: fixtures
            .entries
            .iter()
            .filter_map(|e| Some((e.source, e.link.as_ref()?)))
            .collect(),
        ..Default::default()
    };

    // Banks the imported scenes go to
    let target_bank = match target {
        ImportTarget::Bank(z) if current.zone(z).is_some() => Some(z),
        _ => None,
    };
    let mut placed: BTreeMap<ZoneId, ZoneId> = BTreeMap::new();
    // bank of scenes that have none in the other show (older files)
    let mut loose_bank = target_bank;
    for scene in &order {
        match scene.zone.and_then(|z| other.zone(z)) {
            Some(src) if !placed.contains_key(&src.id) => {
                let bank = match target_bank {
                    Some(bank) => bank,
                    None => {
                        let id = current.add_zone(src.name.clone());
                        if let Some(z) = current.zone_mut(id) {
                            z.color = src.color;
                            z.compact = src.compact;
                        }
                        report.new_banks.push(id);
                        id
                    }
                };
                placed.insert(src.id, bank);
            }
            None if loose_bank.is_none() => {
                let id = current.add_zone(other.name.clone());
                report.new_banks.push(id);
                loose_bank = Some(id);
            }
            _ => {}
        }
    }
    // References to banks (release/protect lists, trigger targets): the bank
    // the scenes went to, otherwise a bank of the same name if there is one
    for z in &other.zones {
        let known = placed.get(&z.id).copied().or_else(|| {
            current
                .zones
                .iter()
                .find(|c| c.name == z.name && !report.new_banks.contains(&c.id))
                .map(|c| c.id)
        });
        if let Some(id) = known {
            maps.zones.insert(z.id, id);
        }
    }

    // New IDs
    let mut next_scene = current.scenes.iter().map(|s| s.id.0).max().unwrap_or(0);
    for scene in &order {
        next_scene += 1;
        maps.scenes.insert(scene.id, SceneId(next_scene));
    }
    let mut next_group = current.scene_groups.iter().map(|g| g.id).max().unwrap_or(0);
    for g in &other.scene_groups {
        if needed.scene_groups.contains(&g.id) {
            next_group += 1;
            maps.scene_groups.insert(g.id, next_group);
        }
    }

    // Fixture groups that audio triggers select: one with the same name and
    // the same (matched) fixtures is used, otherwise it is created
    for g in &other.groups {
        if !needed.fixture_groups.contains(&g.id) {
            continue;
        }
        let members: Vec<FixtureId> = g
            .fixtures
            .iter()
            .filter_map(|f| maps.fixtures.get(f).map(|l| l.fixture))
            .collect();
        if members.is_empty() {
            continue;
        }
        let existing = current
            .groups
            .iter()
            .find(|c| c.name == g.name && c.fixtures == members)
            .map(|c| c.id);
        let id = existing.unwrap_or_else(|| {
            let id = current.add_group(g.name.clone(), members);
            report.fixture_groups.push(id);
            id
        });
        maps.fixture_groups.insert(g.id, id);
    }

    // SCENE GROUPS
    for g in &other.scene_groups {
        let Some(&id) = maps.scene_groups.get(&g.id) else {
            continue;
        };
        current.scene_groups.push(SceneGroup {
            id,
            name: g.name.clone(),
            color: g.color,
            members: maps.members(&g.members),
        });
        report.scene_groups.push(id);
    }

    // Scenes
    for source in order {
        let mut scene = maps.scene(source, &mut report);
        scene.id = maps.scenes[&source.id];
        scene.zone = source
            .zone
            .and_then(|z| placed.get(&z).copied())
            .or(loose_bank);
        if selected.contains(&source.id) {
            // a selected scene is meant to be seen
            scene.hidden = false;
            report.scenes.push(scene.id);
        } else {
            report.dependencies.push(scene.id);
        }
        current.scenes.push(scene);
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixture::ChannelDef;
    use crate::library::builtin_fixture_types;
    use crate::show::{EffectKind, Step};
    use crate::timeline::AudioTrigger;

    const PAR: &str = "generic/rgbw-par-6ch";
    const HEAD: &str = "generic/moving-head-spot-11ch";

    fn empty() -> Show {
        let mut s = Show::new("Other", 8);
        s.fixture_types = builtin_fixture_types();
        s
    }

    /// Two PARs and two moving heads; returns (show, PARs, heads).
    fn rig() -> (Show, Vec<FixtureId>, Vec<FixtureId>) {
        let mut s = empty();
        let pars = (0..2)
            .map(|i| {
                s.add_fixture(format!("PAR {}", i + 1), PAR, 0, 1 + i * 6)
                    .unwrap()
            })
            .collect();
        let heads = (0..2)
            .map(|i| {
                s.add_fixture(format!("Head {}", i + 1), HEAD, 0, 101 + i * 11)
                    .unwrap()
            })
            .collect();
        (s, pars, heads)
    }

    fn cv(fixture: FixtureId, channel: u16, value: u8) -> ChannelValue {
        ChannelValue {
            fixture,
            channel,
            value,
        }
    }

    /// A look for the whole rig: color on the PARs, position (pan, pan fine,
    /// tilt, tilt fine), dimmer and gobo on the heads.
    fn look(pars: &[FixtureId], heads: &[FixtureId]) -> Vec<ChannelValue> {
        let mut v = Vec::new();
        for (i, p) in pars.iter().enumerate() {
            v.extend([cv(*p, 0, 255), cv(*p, 1, 200), cv(*p, 3, 10 + i as u8)]);
        }
        for (i, h) in heads.iter().enumerate() {
            v.extend([
                cv(*h, 0, 97 + i as u8),
                cv(*h, 1, 33),
                cv(*h, 2, 181),
                cv(*h, 3, 250),
                cv(*h, 5, 255),
                cv(*h, 8, 64),
            ]);
        }
        v
    }

    /// Values as (fixture name, channel, value) so shows with different
    /// fixture IDs can be compared.
    fn named(show: &Show, values: &[ChannelValue]) -> Vec<(String, u16, u8)> {
        let mut v: Vec<_> = values
            .iter()
            .map(|c| {
                (
                    show.fixture(c.fixture).unwrap().name.trim().to_lowercase(),
                    c.channel,
                    c.value,
                )
            })
            .collect();
        v.sort();
        v
    }

    fn by_name(show: &Show, name: &str) -> SceneId {
        let hits: Vec<_> = show.scenes.iter().filter(|s| s.name == name).collect();
        assert_eq!(hits.len(), 1, "scene “{name}” exists once");
        hits[0].id
    }

    #[test]
    fn identical_patch_keeps_every_value_including_pan_tilt() {
        let (mut other, pars, heads) = rig();
        let bank = other.add_zone("Looks");
        let values = look(&pars, &heads);
        let id = other.add_scene("Look", Some(bank), vec![Step::new(values.clone())]);
        // the current show has the same patch, but other fixture IDs
        let mut current = empty();
        let spare = current.add_fixture("Spare", PAR, 1, 1).unwrap();
        let (rig_show, ..) = rig();
        for f in &rig_show.fixtures {
            current
                .add_fixture(f.name.clone(), &f.type_key, f.universe, f.address)
                .unwrap();
        }
        current.remove_fixture(spare);

        let m = match_fixtures(&current, &other);
        assert_eq!((m.matched(), m.total()), (4, 4));
        assert!(m
            .entries
            .iter()
            .all(|e| e.link.as_ref().unwrap().rule == MatchRule::Address));
        assert_ne!(m.fixture(heads[0]), Some(heads[0]), "IDs differ");

        let report = import_scenes(&mut current, &other, &[id], &m, ImportTarget::NewBank);
        assert_eq!(report.values_dropped, 0);
        assert_eq!(report.values_imported, values.len());
        let scene = current.scene(report.scenes[0]).unwrap();
        assert_eq!(
            named(&current, &scene.steps[0].values),
            named(&other, &values)
        );
        // pan/tilt of the first head, coarse and fine
        let head = m.fixture(heads[0]).unwrap();
        let map = scene.steps[0].value_map();
        let at = |channel| {
            map[&ChannelRef {
                fixture: head,
                channel,
            }]
        };
        assert_eq!((at(0), at(1), at(2), at(3)), (97, 33, 181, 250));
        // new bank named after the source bank
        let zone = current.zone(scene.zone.unwrap()).unwrap();
        assert_eq!(zone.name, "Looks");
        assert_eq!(report.new_banks, vec![zone.id]);
    }

    #[test]
    fn shifted_addresses_match_by_name() {
        let (mut other, pars, heads) = rig();
        let values = look(&pars, &heads);
        let id = other.add_scene("Look", None, vec![Step::new(values.clone())]);
        let mut current = empty();
        // other order, other universe, other addresses – same names
        for (i, name) in ["Head 2", "Head 1"].into_iter().enumerate() {
            current
                .add_fixture(name, HEAD, 2, 300 + i as u16 * 20)
                .unwrap();
        }
        for (i, name) in ["PAR 2", "par 1 "].into_iter().enumerate() {
            current
                .add_fixture(name, PAR, 2, 10 + i as u16 * 10)
                .unwrap();
        }
        let m = match_fixtures(&current, &other);
        assert_eq!(m.matched(), 4);
        assert!(m
            .entries
            .iter()
            .all(|e| e.link.as_ref().unwrap().rule == MatchRule::Name));
        let report = import_scenes(&mut current, &other, &[id], &m, ImportTarget::NewBank);
        assert_eq!(report.values_dropped, 0);
        let scene = current.scene(report.scenes[0]).unwrap();
        assert_eq!(
            named(&current, &scene.steps[0].values),
            named(&other, &values)
        );
    }

    #[test]
    fn address_wins_over_name_and_every_fixture_is_used_once() {
        let (other, pars, _) = rig();
        let mut current = empty();
        // “PAR 2” sits where the other show has “PAR 1”, and the other way round
        let a = current.add_fixture("PAR 2", PAR, 0, 1).unwrap();
        let b = current.add_fixture("PAR 1", PAR, 0, 7).unwrap();
        let m = match_fixtures(&current, &other);
        assert_eq!(m.fixture(pars[0]), Some(a));
        assert_eq!(m.fixture(pars[1]), Some(b));
        // the same name twice: paired in patch order, never the same fixture
        let mut other = empty();
        let o1 = other.add_fixture("Spot", PAR, 3, 1).unwrap();
        let o2 = other.add_fixture("Spot", PAR, 3, 7).unwrap();
        let mut current = empty();
        let c1 = current.add_fixture("Spot", PAR, 0, 1).unwrap();
        let m = match_fixtures(&current, &other);
        assert_eq!(m.fixture(o1), Some(c1));
        assert_eq!(m.fixture(o2), None);
        assert_eq!(
            m.unmatched().map(|e| e.source).collect::<Vec<_>>(),
            vec![o2]
        );
    }

    #[test]
    fn unmatched_fixture_is_dropped_and_reported() {
        let (mut other, pars, heads) = rig();
        let values = look(&pars, &heads);
        let id = other.add_scene("Look", None, vec![Step::new(values.clone())]);
        let scene = other.scene_mut(id).unwrap();
        scene.add_effect(EffectKind::MoveFx);
        scene.effects[0].fixtures = heads.clone();
        // the current show has the PARs only
        let mut current = empty();
        current.add_fixture("PAR 1", PAR, 0, 1).unwrap();
        current.add_fixture("PAR 2", PAR, 0, 7).unwrap();
        let types = current.fixture_types.clone();
        let patch = current.fixtures.clone();

        let m = match_fixtures(&current, &other);
        assert_eq!((m.matched(), m.total()), (2, 4));
        let names: Vec<&str> = m.unmatched().map(|e| e.name.as_str()).collect();
        assert_eq!(names, vec!["Head 1", "Head 2"]);

        let report = import_scenes(&mut current, &other, &[id], &m, ImportTarget::NewBank);
        assert_eq!(report.values_imported, 6);
        assert_eq!(report.values_dropped, 12);
        assert_eq!(report.effect_fixtures_dropped, 2);
        let scene = current.scene(report.scenes[0]).unwrap();
        assert!(scene.steps[0]
            .values
            .iter()
            .all(|v| current.fixture(v.fixture).is_some()));
        assert!(scene.effects[0].fixtures.is_empty());
        // the patch is never touched
        assert_eq!(current.fixture_types, types);
        assert_eq!(current.fixtures, patch);
    }

    #[test]
    fn other_mode_matches_only_with_the_same_functions() {
        use ChannelKind as K;
        let ty = |key: &str, mode: &str, kinds: &[ChannelKind]| FixtureType {
            key: key.into(),
            manufacturer: "Acme".into(),
            model: "Wash".into(),
            mode: mode.into(),
            channels: kinds
                .iter()
                .map(|k| ChannelDef::new(k.label(), *k))
                .collect(),
            physical: None,
            heads: None,
        };
        let a = ty("acme/wash-a", "A", &[K::Dimmer, K::Red, K::Green, K::Blue]);
        let b = ty(
            "acme/wash-b",
            "B",
            &[K::Red, K::Green, K::NoFunction, K::Blue, K::Dimmer],
        );
        let c = ty("acme/wash-c", "C", &[K::Dimmer, K::Red, K::Green, K::White]);

        let mut other = Show::new("Other", 8);
        other.fixture_types = vec![a];
        let wash = other.add_fixture("Wash", "acme/wash-a", 0, 1).unwrap();
        let id = other.add_scene(
            "Blue",
            None,
            vec![Step::new(vec![
                cv(wash, 0, 255),
                cv(wash, 1, 1),
                cv(wash, 2, 2),
                cv(wash, 3, 3),
            ])],
        );

        // same functions in another order: values follow the channel kinds
        let mut current = Show::new("Current", 8);
        current.fixture_types = vec![b];
        let target = current.add_fixture("Wash", "acme/wash-b", 0, 50).unwrap();
        let m = match_fixtures(&current, &other);
        assert_eq!(m.link(wash).unwrap().rule, MatchRule::NameRemapped);
        let report = import_scenes(&mut current, &other, &[id], &m, ImportTarget::NewBank);
        assert_eq!(report.values_dropped, 0);
        let mut values = current.scene(report.scenes[0]).unwrap().steps[0]
            .values
            .clone();
        values.sort_by_key(|v| v.channel);
        assert_eq!(
            values,
            vec![
                cv(target, 0, 1),
                cv(target, 1, 2),
                cv(target, 3, 3),
                cv(target, 4, 255)
            ]
        );

        // other functions (white instead of blue): not matched
        let mut current = Show::new("Current", 8);
        current.fixture_types = vec![c];
        current.add_fixture("Wash", "acme/wash-c", 0, 1).unwrap();
        let m = match_fixtures(&current, &other);
        assert_eq!(m.matched(), 0);
    }

    /// Other show with SUPER SCENES: two that share a scene, a SCENE GROUP,
    /// an audio block with triggers.
    fn super_show() -> (Show, Vec<FixtureId>, Vec<FixtureId>) {
        let (mut other, pars, heads) = rig();
        let looks = other.add_zone("Looks");
        let songs = other.add_zone("Songs");
        let values = look(&pars, &heads);
        let a = other.add_scene("A", Some(looks), vec![Step::new(values.clone())]);
        let b = other.add_scene("B", Some(looks), vec![Step::new(values.clone())]);
        let c = other.add_scene("C", Some(looks), vec![Step::new(values.clone())]);
        let hit = other.add_scene("Hit", Some(looks), vec![Step::new(values)]);
        other.add_scene("Unused", Some(looks), vec![Step::new(Vec::new())]);
        let group = other.add_scene_group("Chorus");
        other.scene_group_mut(group).unwrap().members =
            vec![GroupMember::new(b, 0), GroupMember::new(c, 500)];
        let pars_group = other.add_group("PARs", pars.clone());

        let s1 = other.create_super_scene(&[a, b], "Song 1").unwrap();
        let s2 = other.create_super_scene(&[a], "Song 2").unwrap();
        other.move_scenes(&[s1, s2], songs, None);
        let tl = other.scene_mut(s1).unwrap().timeline_mut().unwrap();
        tl.add_group_clip(1, group, 1500, 0);
        let mut to_scene = AudioTrigger::preset(1, crate::timeline::TriggerBand::Low);
        to_scene.control = Some(Control::Scene {
            target: SceneTarget::Scene { id: hit },
        });
        to_scene.channels = vec![
            ChannelRef {
                fixture: pars[0],
                channel: 0,
            },
            ChannelRef {
                fixture: heads[0],
                channel: 5,
            },
        ];
        let mut to_group = AudioTrigger::preset(2, crate::timeline::TriggerBand::High);
        to_group.control = Some(Control::Group {
            id: Some(pars_group),
        });
        tl.add_clip(
            2,
            ClipContent::Audio {
                path: "/music/song1.mp3".into(),
                offset_ms: 0,
                length_ms: 60_000,
                grid: None,
                segment_grids: Vec::new(),
                triggers: vec![to_scene, to_group],
            },
            0,
            60_000,
        );
        // as loaded from a file
        let other = Show::from_json(&other.to_json().unwrap()).unwrap();
        (other, pars, heads)
    }

    #[test]
    fn super_scene_pulls_in_its_scenes_once() {
        let (other, ..) = super_show();
        let (mut current, ..) = rig();
        current.add_scene("Mine", None, vec![Step::new(Vec::new())]);
        let m = match_fixtures(&current, &other);
        let sel = [by_name(&other, "Song 1"), by_name(&other, "Song 2")];
        let report = import_scenes(&mut current, &other, &sel, &m, ImportTarget::NewBank);

        assert_eq!(report.scenes.len(), 2);
        // A (shared), B, C (group) and Hit (trigger) – each once, not “Unused”
        assert_eq!(report.dependencies.len(), 4);
        for name in ["A", "B", "C", "Hit", "Song 1", "Song 2", "Mine"] {
            by_name(&current, name);
        }
        assert!(current.scenes.iter().all(|s| s.name != "Unused"));

        // both SUPER SCENES use the same copy of A
        let a = by_name(&current, "A");
        let uses_a = |name: &str| {
            let sc = current.scene(by_name(&current, name)).unwrap();
            sc.timeline()
                .unwrap()
                .tracks
                .iter()
                .flat_map(|t| &t.clips)
                .any(|c| c.scene() == Some(a))
        };
        assert!(uses_a("Song 1") && uses_a("Song 2"));

        // the SCENE GROUP came along once, with its members rewritten
        assert_eq!(report.scene_groups.len(), 1);
        let g = current.scene_group(report.scene_groups[0]).unwrap();
        assert_eq!(g.name, "Chorus");
        let members: Vec<SceneId> = g.members.iter().map(|m| m.scene).collect();
        assert_eq!(
            members,
            vec![by_name(&current, "B"), by_name(&current, "C")]
        );
        assert_eq!(g.members[1].offset_ms, 500);

        // every block points at something that exists
        let song = current.scene(by_name(&current, "Song 1")).unwrap();
        let mut seen = (0, 0, 0);
        for clip in song
            .timeline()
            .unwrap()
            .tracks
            .iter()
            .flat_map(|t| &t.clips)
        {
            match &clip.content {
                ClipContent::Scene(id) => {
                    assert!(report.dependencies.contains(id));
                    seen.0 += 1;
                }
                ClipContent::Group { group, .. } => {
                    assert_eq!(*group, g.id);
                    seen.1 += 1;
                }
                ClipContent::Audio { triggers, .. } => {
                    assert_eq!(
                        triggers[0].control,
                        Some(Control::Scene {
                            target: SceneTarget::Scene {
                                id: by_name(&current, "Hit")
                            }
                        })
                    );
                    assert_eq!(triggers[0].channels.len(), 2);
                    let Some(Control::Group { id: Some(gid) }) = triggers[1].control else {
                        panic!("group target kept");
                    };
                    let fg = current.groups.iter().find(|x| x.id == gid).unwrap();
                    assert_eq!(fg.name, "PARs");
                    assert_eq!(fg.fixtures.len(), 2);
                    seen.2 += 1;
                }
                _ => {}
            }
        }
        assert_eq!(seen, (2, 1, 1));
        assert_eq!(report.fixture_groups.len(), 1);
        assert_eq!(report.media, vec!["/music/song1.mp3".to_string()]);
        assert_eq!(report.missing_media(|_| false), vec!["/music/song1.mp3"]);
        assert!(report.missing_media(|_| true).is_empty());
        assert_eq!(report.references_dropped, 0);

        // new banks named after the source banks, in their order
        let banks: Vec<&str> = report
            .new_banks
            .iter()
            .map(|z| current.zone(*z).unwrap().name.as_str())
            .collect();
        assert_eq!(banks, vec!["Looks", "Songs"]);
        assert_eq!(
            current.scene(by_name(&current, "Song 2")).unwrap().zone,
            Some(report.new_banks[1])
        );
    }

    #[test]
    fn selected_scene_that_is_also_a_dependency_is_copied_once() {
        let (other, ..) = super_show();
        let (mut current, ..) = rig();
        let m = match_fixtures(&current, &other);
        let sel = [
            by_name(&other, "A"),
            by_name(&other, "Song 2"),
            by_name(&other, "A"),
        ];
        let report = import_scenes(&mut current, &other, &sel, &m, ImportTarget::NewBank);
        assert_eq!(report.scenes.len(), 2);
        assert!(report.dependencies.is_empty());
        by_name(&current, "A");
    }

    #[test]
    fn jump_targets_are_remapped_and_come_along() {
        let (mut other, pars, heads) = rig();
        let bank = other.add_zone("Bank");
        let end = other.add_scene("End", Some(bank), vec![Step::new(look(&pars, &heads))]);
        let mid = other.add_scene("Mid", Some(bank), vec![Step::new(Vec::new())]);
        let start = other.add_scene("Start", Some(bank), vec![Step::new(Vec::new())]);
        other.scene_mut(start).unwrap().settings.jump_to_scenes = vec![mid];
        // chain and a loop back
        other.scene_mut(mid).unwrap().settings.jump_to_scenes = vec![end, start];
        other.scene_mut(start).unwrap().settings.release_mode = BankScope::Banks(vec![bank]);

        let (mut current, ..) = rig();
        // existing scenes occupy the IDs the other show uses
        let own = current.add_zone("Own");
        for i in 0..5 {
            current.add_scene(format!("Own {i}"), Some(own), vec![Step::new(Vec::new())]);
        }
        let m = match_fixtures(&current, &other);
        let report = import_scenes(&mut current, &other, &[start], &m, ImportTarget::Bank(own));
        assert_eq!(report.scenes.len(), 1);
        assert_eq!(report.dependencies.len(), 2);
        assert!(report.new_banks.is_empty());

        let (start, mid, end) = (
            by_name(&current, "Start"),
            by_name(&current, "Mid"),
            by_name(&current, "End"),
        );
        let jumps = |id| current.scene(id).unwrap().settings.jump_to_scenes.clone();
        assert_eq!(jumps(start), vec![mid]);
        assert_eq!(jumps(mid), vec![end, start]);
        // all in the chosen bank, after the own ones, in the order of the other show
        let in_bank: Vec<&str> = current
            .scenes
            .iter()
            .filter(|s| s.zone == Some(own))
            .map(|s| s.name.as_str())
            .skip(5)
            .collect();
        assert_eq!(in_bank, vec!["End", "Mid", "Start"]);
        // the bank reference follows the scenes
        assert_eq!(
            current.scene(start).unwrap().settings.release_mode,
            BankScope::Banks(vec![own])
        );
    }

    #[test]
    fn ids_do_not_collide_and_existing_content_stays() {
        let (other, ..) = super_show();
        let (mut current, pars, heads) = rig();
        let own = current.add_zone("Looks");
        let keep = current.add_scene("A", Some(own), vec![Step::new(look(&pars, &heads))]);
        current.add_scene_group("Mine");
        let before = current.clone();

        let m = match_fixtures(&current, &other);
        let all: Vec<SceneId> = other.scenes.iter().map(|s| s.id).collect();
        let report = import_scenes(&mut current, &other, &all, &m, ImportTarget::NewBank);
        assert_eq!(report.scenes.len(), other.scenes.len());

        let unique = |ids: Vec<u32>| {
            let set: BTreeSet<u32> = ids.iter().copied().collect();
            set.len() == ids.len()
        };
        assert!(unique(current.scenes.iter().map(|s| s.id.0).collect()));
        assert!(unique(current.zones.iter().map(|z| z.id.0).collect()));
        assert!(unique(current.scene_groups.iter().map(|g| g.id).collect()));
        assert!(unique(current.groups.iter().map(|g| g.id.0).collect()));
        assert!(report.all_scenes().all(|id| before.scene(id).is_none()));
        // what was there is untouched; the name clash keeps both names
        assert_eq!(current.scene(keep), before.scene(keep));
        assert_eq!(current.scenes[..before.scenes.len()], before.scenes[..]);
        assert_eq!(current.zones[..before.zones.len()], before.zones[..]);
        assert_eq!(current.scenes.iter().filter(|s| s.name == "A").count(), 2);
        // a new bank although one of that name exists
        assert_eq!(
            current.zones.iter().filter(|z| z.name == "Looks").count(),
            2
        );
        // order of the other show within each new bank
        let names = |show: &Show, zone: ZoneId| -> Vec<String> {
            show.scenes
                .iter()
                .filter(|s| s.zone == Some(zone))
                .map(|s| s.name.clone())
                .collect()
        };
        for (new, old) in report.new_banks.iter().zip(&other.zones) {
            assert_eq!(names(&current, *new), names(&other, old.id));
        }
    }

    #[test]
    fn result_round_trips_through_serde() {
        let (other, ..) = super_show();
        let (mut current, pars, heads) = rig();
        let own = current.add_zone("Own");
        current.add_scene("Mine", Some(own), vec![Step::new(look(&pars, &heads))]);
        let m = match_fixtures(&current, &other);
        let all: Vec<SceneId> = other.scenes.iter().map(|s| s.id).collect();
        import_scenes(&mut current, &other, &all, &m, ImportTarget::NewBank);
        let json = current.to_json().unwrap();
        let loaded = Show::from_json(&json).unwrap();
        assert_eq!(loaded, current);
        assert_eq!(loaded.to_json().unwrap(), json);
    }

    #[test]
    fn nothing_selected_changes_nothing() {
        let (other, ..) = super_show();
        let (mut current, ..) = rig();
        let before = current.clone();
        let m = match_fixtures(&current, &other);
        let report = import_scenes(&mut current, &other, &[], &m, ImportTarget::NewBank);
        assert_eq!(report, ImportReport::default());
        // IDs that do not exist in the other show are ignored
        let report = import_scenes(
            &mut current,
            &other,
            &[SceneId(9999)],
            &m,
            ImportTarget::NewBank,
        );
        assert_eq!(report, ImportReport::default());
        assert_eq!(current, before);
    }

    #[test]
    fn hidden_selected_scenes_become_visible_and_loose_scenes_get_a_bank() {
        let (mut other, pars, heads) = rig();
        let id = other.add_scene("Loose", None, vec![Step::new(look(&pars, &heads))]);
        other.scene_mut(id).unwrap().hidden = true;
        let (mut current, ..) = rig();
        let m = match_fixtures(&current, &other);
        let report = import_scenes(&mut current, &other, &[id], &m, ImportTarget::NewBank);
        let scene = current.scene(report.scenes[0]).unwrap();
        assert!(!scene.hidden);
        assert_eq!(current.zone(scene.zone.unwrap()).unwrap().name, "Other");
    }
}
