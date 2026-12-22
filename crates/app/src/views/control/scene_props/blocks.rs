//! BLOCK PROPERTIES of a SUPER SCENE for several selected blocks: every
//! change goes to all of them, everything else stays as it is per block.

use dmxcraft_core::timeline::{Clip, ClipContent, FadeCurve, Layer, Prepare, Timeline};

use super::*;

/// The selected blocks, a linked group (video and its sound) counted once –
/// as the video.
pub(super) fn selected_blocks(tl: &Timeline, sel: &std::collections::BTreeSet<u32>) -> Vec<u32> {
    let clips: Vec<&Clip> = sel
        .iter()
        .filter_map(|id| tl.clip(*id).map(|(_, c)| c))
        .collect();
    let rank = |c: &Clip| match c.content {
        ClipContent::Video { .. } => 0,
        ClipContent::Audio { .. } => 2,
        _ => 1,
    };
    clips
        .iter()
        .filter(|c| {
            // the leading block of its group
            c.link.is_none()
                || clips
                    .iter()
                    .filter(|o| o.link == c.link)
                    .min_by_key(|o| (rank(o), o.id))
                    .is_some_and(|o| o.id == c.id)
        })
        .map(|c| c.id)
        .collect()
}

/// A setting over several blocks.
struct Shared<T> {
    /// Value of the first block that has the setting.
    value: T,
    /// Not the same everywhere.
    mixed: bool,
}

fn shared<T: PartialEq>(
    tl: &Timeline,
    ids: &[u32],
    get: impl Fn(&Clip) -> Option<T>,
) -> Option<Shared<T>> {
    let mut values = ids
        .iter()
        .filter_map(|id| tl.clip(*id).and_then(|(_, c)| get(c)));
    let value = values.next()?;
    let mixed = values.any(|v| v != value);
    Some(Shared { value, mixed })
}

fn set_all(tl: &mut Timeline, ids: &[u32], mut set: impl FnMut(&mut Clip)) {
    for id in ids {
        if let Some(c) = tl.clip_mut(*id) {
            set(c);
        }
    }
}

/// Row of the panel; “mixed” next to the label when the blocks differ.
fn mixed_row(ui: &mut egui::Ui, label: &str, mixed: bool, add: impl FnOnce(&mut egui::Ui)) {
    ui.horizontal(|ui| {
        ui.set_min_height(32.0);
        ui.label(egui::RichText::new(label).color(theme::text_dim()));
        if mixed {
            ui.label(
                egui::RichText::new(t("mixed"))
                    .font(theme::caption())
                    .color(theme::text_faint()),
            )
            .on_hover_text(t("The selected blocks have different values"));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), add);
    });
}

/// Panel for the blocks `ids` (at least two). `true` on change.
pub(super) fn multi_block_props(
    ui: &mut egui::Ui,
    tl: &mut Timeline,
    ids: &[u32],
    accent: Color32,
    enabled: bool,
) -> bool {
    let before = tl.clone();
    ui.label(
        egui::RichText::new(tr!("{n} blocks", n = ids.len()))
            .color(accent)
            .strong(),
    );
    ui.add_space(theme::SP_XS);

    let time = |ui: &mut egui::Ui, label: &str, salt: &str, s: &Shared<u32>| -> Option<u32> {
        let mut v = s.value;
        mixed_row(ui, label, s.mixed, |ui| {
            time_field(ui, salt, &mut v, enabled, false, accent);
        });
        (v != s.value).then_some(v)
    };
    // mixed: shown as off, a click switches all of them on
    let toggle = |ui: &mut egui::Ui, label: &str, tip: &str, s: &Shared<bool>| -> Option<bool> {
        let shown = s.value && !s.mixed;
        let mut v = shown;
        mixed_row(ui, label, s.mixed, |ui| {
            let r = ui.add(Toggle::new(&mut v, "").enabled(enabled));
            if !tip.is_empty() {
                r.on_hover_text(tip);
            }
        });
        (v != shown).then_some(v)
    };

    // the longest one: it can still grow when a shorter one has hit its limit
    let longest = ids
        .iter()
        .filter_map(|id| tl.clip(*id).map(|(_, c)| c.duration_ms))
        .max()
        .unwrap_or(0);
    let duration = Shared {
        value: longest.min(u64::from(u32::MAX)) as u32,
        mixed: shared(tl, ids, |c| Some(c.duration_ms)).is_some_and(|s| s.mixed),
    };
    if let Some(v) = time(ui, t("Duration"), "blks_dur", &duration) {
        for id in ids {
            tl.set_clip_duration(*id, u64::from(v));
        }
    }
    if let Some(s) = shared(tl, ids, |c| Some(c.fade_in_ms)) {
        if let Some(v) = time(ui, t("Fade in"), "blks_fin", &s) {
            set_all(tl, ids, |c| c.fade_in_ms = v);
        }
    }
    if let Some(s) = shared(tl, ids, |c| Some(c.fade_out_ms)) {
        if let Some(v) = time(ui, t("Fade out"), "blks_fout", &s) {
            set_all(tl, ids, |c| c.fade_out_ms = v);
        }
    }
    let fades = |c: &Clip| c.fade_in_ms > 0 || c.fade_out_ms > 0;
    if let Some(s) = shared(tl, ids, |c| fades(c).then_some(c.fade_curve)) {
        let all = FadeCurve::ALL.map(|f| (f, f.label()));
        if let Some(v) = choice(ui, t("Fade curve"), "blks_curve", &s, &all, enabled) {
            set_all(tl, ids, |c| c.fade_curve = v);
        }
    }
    if let Some(s) = shared(tl, ids, |c| Timeline::is_light(c).then_some(c.layer)) {
        let all = Layer::ALL.map(|l| (l, l.label()));
        if let Some(v) = choice(ui, t("Layer"), "blks_layer", &s, &all, enabled) {
            set_all(tl, ids, |c| {
                if Timeline::is_light(c) {
                    c.layer = v;
                }
            });
        }
    }
    if let Some(s) = shared(tl, ids, |c| Some(c.tempo_sync)) {
        if let Some(v) = toggle(ui, t("Fit to tempo"), "", &s) {
            set_all(tl, ids, |c| c.tempo_sync = v);
            // rounds to whole beats
            for id in ids {
                if let Some(d) = tl.clip(*id).filter(|_| v).map(|(_, c)| c.duration_ms) {
                    tl.set_clip_duration(*id, d);
                }
            }
        }
    }
    if let Some(s) = shared(tl, ids, |c| Some(c.looped)) {
        if let Some(v) = toggle(ui, t("Endless loop"), "", &s) {
            set_all(tl, ids, |c| c.looped = v);
        }
    }

    if let Some(s) = shared(tl, ids, |c| {
        Timeline::is_light(c).then_some(c.prepare.is_some())
    }) {
        ui.add_space(theme::SP_S);
        ui.label(
            egui::RichText::new(t("Prepare").to_uppercase())
                .font(theme::caption())
                .color(theme::text_dim()),
        );
        let tip =
            t("Before the block the fixtures already move to its starting position (no light)");
        if let Some(on) = toggle(ui, t("Pre-position"), tip, &s) {
            set_all(tl, ids, |c| {
                if Timeline::is_light(c) {
                    c.prepare = on.then(|| c.prepare.unwrap_or_default());
                }
            });
        }
    }
    prepare_props(ui, tl, ids, accent, enabled, &time, &toggle);
    // a video takes its sound along
    tl.sync_links(&before);
    *tl != before
}

type TimeRow<'a> = &'a dyn Fn(&mut egui::Ui, &str, &str, &Shared<u32>) -> Option<u32>;
type ToggleRow<'a> = &'a dyn Fn(&mut egui::Ui, &str, &str, &Shared<bool>) -> Option<bool>;

/// Settings of the pre-position, for the blocks that have one.
fn prepare_props(
    ui: &mut egui::Ui,
    tl: &mut Timeline,
    ids: &[u32],
    accent: Color32,
    enabled: bool,
    time: TimeRow<'_>,
    toggle: ToggleRow<'_>,
) {
    let set = |tl: &mut Timeline, f: &dyn Fn(&mut Prepare)| {
        set_all(tl, ids, |c| {
            if let Some(p) = c.prepare.as_mut() {
                f(p);
            }
        });
    };
    let Some(lead) = shared(tl, ids, |c| c.prepare.map(|p| p.lead_ms)) else {
        return;
    };
    if let Some(v) = time(ui, t("Lead time"), "blks_lead", &lead) {
        set(tl, &|p| p.lead_ms = v.clamp(100, 30_000));
    }
    if let Some(s) = shared(tl, ids, |c| c.prepare.map(|p| p.only_dark)) {
        if let Some(v) = toggle(ui, t("Only while dark"), "", &s) {
            set(tl, &|p| p.only_dark = v);
        }
    }
    ui.label(egui::RichText::new(t("Channels")).color(theme::text_dim()));
    type Part = fn(&mut Prepare) -> &mut bool;
    let parts: [(Part, &str); 4] = [
        (|p| &mut p.position, t("Pan/Tilt")),
        (|p| &mut p.beam, t("Focus/Zoom")),
        (|p| &mut p.gobo, t("Gobo")),
        (|p| &mut p.color_wheel, t("Color wheel")),
    ];
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = egui::vec2(theme::SP_XS, theme::SP_XS);
        for (part, label) in parts {
            // on = on in all of them
            let on = shared(tl, ids, |c| c.prepare.map(|mut p| *part(&mut p)))
                .is_some_and(|s| s.value && !s.mixed);
            if chip(ui, label, on, accent, enabled).clicked() {
                set(tl, &|p| *part(p) = !on);
            }
        }
    });
}

/// Dropdown; with different values none is chosen and every entry applies.
fn choice<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    label: &str,
    salt: &str,
    s: &Shared<T>,
    all: &[(T, &'static str)],
    enabled: bool,
) -> Option<T> {
    let mut picked = None;
    let current = all.iter().find(|(v, _)| *v == s.value && !s.mixed);
    row(ui, label, |ui| {
        ui.add_enabled_ui(enabled, |ui| {
            egui::ComboBox::from_id_salt(salt)
                .selected_text(current.map_or(t("Mixed"), |(_, l)| t(l)))
                .width(160.0)
                .show_ui(ui, |ui| {
                    for (v, l) in all {
                        let on = current.is_some_and(|(c, _)| c == v);
                        if ui.selectable_label(on, t(l)).clicked() {
                            picked = Some(*v);
                        }
                    }
                });
        });
    });
    picked
}

#[cfg(test)]
#[path = "blocks_tests.rs"]
mod tests;
