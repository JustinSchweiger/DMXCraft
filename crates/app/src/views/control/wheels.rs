//! Programmer → Color/Gobo: buttons for the positions of a wheel and small
//! faders for its sections, from the value ranges of the fixture file.

use dmxcraft_core::wheel::RangeUse;
use dmxcraft_core::{ChannelDef, ChannelKind, ChannelRange, ChannelRef, Engine, RangeEffect};
use eframe::egui::{self, Color32, Sense, Vec2};

use super::programmer::{elide, range_title, FaderGroup};
use crate::i18n::t;
use crate::ui::theme;
use crate::ui::widgets::menu::{self, MenuItem};
use crate::ui::widgets::wheel::{SectionFader, SlotTile};
use crate::ui::widgets::Icon;
use crate::views::quick::Layer;

const HEAD_H: f32 = 22.0;
const GAP: f32 = 3.0;
const TILE_W: f32 = 96.0;
/// Smallest tile (still one line of text) and the height they grow to.
const TILE_H: [f32; 2] = [28.0, 52.0];
const SECTION_W: f32 = 64.0;

/// Tiles per column and their height for the available height.
fn grid(height: f32, tiles: usize) -> (usize, f32) {
    let fit = (((height + GAP) / (TILE_H[0] + GAP)) as usize).max(1);
    let rows = fit.min(tiles.max(1));
    // rather few tall columns than one with tiny tiles
    let comfortable = (((height + GAP) / (36.0 + GAP)) as usize).max(1);
    let rows = rows.min(comfortable);
    let h = (height + GAP) / rows as f32 - GAP;
    (rows, h.clamp(TILE_H[0], TILE_H[1]))
}

fn color_of(r: &ChannelRange) -> Option<[u8; 3]> {
    match r.effect {
        RangeEffect::Color { rgb } => Some(rgb),
        _ => None,
    }
}

/// Text on the control; without any name the DMX values.
fn title(def: &ChannelDef, r: &ChannelRange) -> String {
    let l = range_title(def, r);
    if l.is_empty() {
        format!("{}–{}", r.from, r.to)
    } else {
        l
    }
}

/// A value range with its text.
type Named = (String, ChannelRange);

/// One block per wheel of the selected fixtures (different fixture types and
/// a second wheel have their own positions).
pub fn wheel_blocks<'a>(
    ui: &mut egui::Ui,
    e: &mut Engine,
    layer: Layer,
    groups: impl Iterator<Item = &'a FaderGroup>,
    height: f32,
) {
    let wheels: Vec<&FaderGroup> = groups
        .filter(|g| matches!(g.kind, ChannelKind::ColorWheel | ChannelKind::Gobo))
        .collect();
    let types = wheels
        .iter()
        .map(|g| g.type_key.as_str())
        .collect::<std::collections::BTreeSet<_>>()
        .len();
    for g in wheels {
        let Some(ty) = e.show().fixture_type(&g.type_key) else {
            continue;
        };
        let Some(def) = ty.channels.get(usize::from(g.number).wrapping_sub(1)) else {
            continue;
        };
        let of = |usage: RangeUse| -> Vec<Named> {
            def.ranges
                .iter()
                .filter(|r| r.usage() == usage)
                .map(|r| (title(def, r), r.clone()))
                .collect()
        };
        let (slots, sections) = (of(RangeUse::Slot), of(RangeUse::Sweep));
        if slots.is_empty() && sections.is_empty() {
            continue;
        }
        let head = if types > 1 {
            format!("{} · {}", ty.model, g.name)
        } else {
            g.name.clone()
        };
        ui.add_space(theme::SP_S);
        ui.push_id(("wheel", &g.type_key, g.number), |ui| {
            // a head that is not selected: shown, but grayed out
            if !g.active() {
                ui.disable();
            }
            block(ui, e, layer, g, &head, &slots, &sections, height);
        });
    }
}

#[allow(clippy::too_many_arguments)]
fn block(
    ui: &mut egui::Ui,
    e: &mut Engine,
    layer: Layer,
    g: &FaderGroup,
    head: &str,
    slots: &[Named],
    sections: &[Named],
    height: f32,
) {
    let body = height - HEAD_H - GAP;
    let (rows, tile_h) = grid(body, slots.len());
    let columns = slots.len().div_ceil(rows);
    let width = columns as f32 * (TILE_W + GAP) + sections.len() as f32 * (SECTION_W + GAP) - GAP;
    let value = layer.get(e, g.preview);
    let mut set: Option<u8> = None;
    let mut release = false;
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(GAP);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, HEAD_H), Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, theme::R_S, theme::raised_hover());
        let text = elide(p, &head.to_uppercase(), theme::heading_font(), width - 10.0);
        p.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            text,
            theme::heading_font(),
            theme::text_dim(),
        );
        resp.on_hover_text(head);
        ui.horizontal_top(|ui| {
            for column in slots.chunks(rows) {
                ui.vertical(|ui| {
                    for (label, r) in column {
                        let tile = SlotTile {
                            label,
                            color: color_of(r).map(|c| Color32::from_rgb(c[0], c[1], c[2])),
                            on: value.is_some_and(|v| (r.from..=r.to).contains(&v)),
                            size: Vec2::new(TILE_W, tile_h),
                        };
                        let resp = ui
                            .add(tile)
                            .on_hover_text(format!("{label}\nDMX {}–{}", r.from, r.to));
                        if resp.clicked() {
                            set = Some(r.middle());
                        }
                        release |= release_menu(&resp);
                        target(ui, resp.rect, r, false, &g.channels);
                    }
                });
            }
            for (label, r) in sections {
                let fader = SectionFader {
                    label,
                    from: r.from,
                    to: r.to,
                    value: value.filter(|v| (r.from..=r.to).contains(v)),
                    size: Vec2::new(SECTION_W, body.max(110.0)),
                };
                let (resp, moved) = fader.show(ui);
                set = moved.or(set);
                let resp = resp.on_hover_text(format!("{label}\nDMX {}–{}", r.from, r.to));
                release |= release_menu(&resp);
                target(ui, resp.rect, r, true, &g.channels);
            }
        });
    });
    for ch in &g.channels {
        if release {
            layer.clear(e, *ch);
        } else if let Some(v) = set {
            layer.set(e, *ch, v);
        }
    }
}

fn release_menu(resp: &egui::Response) -> bool {
    let mut release = false;
    menu::context(resp, |ui| {
        menu::begin(ui);
        release = menu::item(ui, MenuItem::new(t("Release")).icon(Icon::Reset));
    });
    release
}

/// Mappable, and with Alt + click a control on the touch surface.
fn target(ui: &egui::Ui, rect: egui::Rect, r: &ChannelRange, fader: bool, channels: &[ChannelRef]) {
    if !channels.is_empty() {
        crate::mapping::range(ui, rect, (r.from, r.to), fader, channels, color_of(r));
    }
}

#[cfg(test)]
#[path = "wheels_tests.rs"]
mod tests;
