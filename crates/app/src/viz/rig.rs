//! Fixtures in 3D space: housing, light beams and light sources from the
//! current DMX values.

use dmxcraft_core::fixture::ChannelKind as K;
use dmxcraft_core::venue::{rotation, Placement};
use dmxcraft_core::{ChannelRef, DmxFrame, Engine, FixtureId, Show};
use glam::{Mat3, Mat4, Quat, Vec3};

use super::housing::{self, kind, Kind};

/// Basic shape of a housing part.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Prim {
    Cube,
    Cylinder,
}

#[derive(Clone, Copy, Debug)]
pub struct Part {
    pub prim: Prim,
    pub matrix: Mat4,
    /// linear rgb
    pub color: Vec3,
    pub gloss: f32,
    /// Self-illumination (HDR, lens)
    pub emissive: f32,
}

#[derive(Clone, Copy, Debug)]
pub struct Beam {
    pub origin: Vec3,
    pub dir: Vec3,
    /// half the beam angle in degrees
    pub half_angle: f32,
    /// linear rgb · brightness
    pub color: Vec3,
    /// Radius of the lens (width of the beam at the start)
    pub lens: f32,
    /// Gobo pattern (0 = open, 1–6 approximated)
    pub gobo: f32,
    /// Focus channel 0–1 (near → far), if present
    pub focus: Option<f32>,
}

impl Beam {
    /// Sharpness of the light spot at `dist` meters (1 = sharp). Without a focus
    /// channel medium sharpness; otherwise sharp where the focus distance
    /// (1.5–20 m) hits.
    pub fn sharpness(&self, dist: f32) -> f32 {
        match self.focus {
            None => 0.55,
            Some(f) => {
                let d_focus = 1.5 + f * 18.5;
                (-(dist.max(0.1) / d_focus).ln().abs() * 2.2).exp()
            }
        }
    }
}

/// Color of a color wheel (approximated, without manufacturer data): open
/// (white) at the bottom, then eight typical color slots.
pub fn color_wheel(v: f32) -> Vec3 {
    const SLOTS: [[f32; 3]; 8] = [
        [1.0, 0.05, 0.03],
        [1.0, 0.35, 0.02],
        [1.0, 0.85, 0.05],
        [0.1, 1.0, 0.15],
        [0.05, 0.85, 1.0],
        [0.05, 0.15, 1.0],
        [1.0, 0.05, 0.75],
        [0.7, 0.55, 1.0],
    ];
    if v < 0.06 {
        return Vec3::new(1.0, 0.95, 0.9);
    }
    let k = (((v - 0.06) / 0.94) * SLOTS.len() as f32) as usize;
    Vec3::from(SLOTS[k.min(SLOTS.len() - 1)])
}

/// Color of a color wheel channel: from the value ranges of the fixture
/// file, otherwise approximated.
pub fn wheel_color(def: &dmxcraft_core::ChannelDef, v: u8) -> Vec3 {
    use dmxcraft_core::RangeEffect as E;
    match def.range_at(v).map(|r| r.effect) {
        Some(E::Color { rgb }) => linear(rgb),
        Some(E::WheelOpen | E::Open) => Vec3::new(1.0, 0.95, 0.9),
        _ if !def.ranges.is_empty() => Vec3::new(1.0, 0.95, 0.9),
        _ => color_wheel(f32::from(v) / 255.0),
    }
}

/// Gobo pattern of a gobo channel: from the value ranges, otherwise
/// approximated.
pub fn gobo_of(def: &dmxcraft_core::ChannelDef, v: u8) -> f32 {
    use dmxcraft_core::RangeEffect as E;
    match def.range_at(v).map(|r| r.effect) {
        Some(E::Gobo { slot }) => f32::from((slot.max(1) - 1) % 6 + 1),
        Some(_) => 0.0,
        None if !def.ranges.is_empty() => 0.0,
        None => gobo(f32::from(v) / 255.0),
    }
}

/// Gobo number from the channel value (approximated: open at the bottom,
/// then six patterns).
pub fn gobo(v: f32) -> f32 {
    if v < 0.05 {
        0.0
    } else {
        (1.0 + ((v - 0.05) / 0.95 * 6.0).floor()).min(6.0)
    }
}

#[derive(Clone, Debug)]
pub struct RigFixture {
    /// Fixture, or head that is drawn on its own.
    pub id: FixtureId,
    pub parts: Vec<Part>,
    pub beams: Vec<Beam>,
}

/// Placement in the room: saved or automatically from the stage plan.
pub fn placement(show: &Show, id: FixtureId) -> Placement {
    show.placement3d(id)
}

fn srgb_to_linear(c: [u8; 3]) -> Vec3 {
    let f = |v: u8| {
        let x = v as f32 / 255.0;
        if x <= 0.04045 {
            x / 12.92
        } else {
            ((x + 0.055) / 1.055).powf(2.4)
        }
    };
    Vec3::new(f(c[0]), f(c[1]), f(c[2]))
}

/// Color and brightness of a cell from the channel values (0–1).
fn cell_light(
    get: &dyn Fn(K, usize) -> Option<f32>,
    wheel: Option<Vec3>,
    cell: usize,
    cells: usize,
) -> Vec3 {
    let r = get(K::Red, cell);
    let g = get(K::Green, cell);
    let b = get(K::Blue, cell);
    let w = get(K::White, cell);
    let a = get(K::Amber, cell);
    let uv = get(K::Uv, cell);
    let any_color =
        r.is_some() || g.is_some() || b.is_some() || w.is_some() || a.is_some() || uv.is_some();
    let mut c = if any_color {
        Vec3::new(r.unwrap_or(0.0), g.unwrap_or(0.0), b.unwrap_or(0.0))
            + Vec3::new(1.0, 0.92, 0.82) * w.unwrap_or(0.0)
            + Vec3::new(1.0, 0.5, 0.05) * a.unwrap_or(0.0)
            + Vec3::new(0.32, 0.04, 1.0) * uv.unwrap_or(0.0) * 0.8
    } else if let Some(w) = wheel {
        w
    } else {
        // Halogen/dimmer: warm white
        Vec3::new(1.0, 0.78, 0.5)
    };
    // Dimmer: per cell, otherwise one for all; without a dimmer channel full
    let dim = get(K::Dimmer, cell)
        .or_else(|| (cells > 1).then(|| get(K::Dimmer, 0)).flatten())
        .unwrap_or(1.0);
    if !any_color && wheel.is_none() && get(K::Dimmer, 0).is_none() {
        c = Vec3::ZERO;
    }
    c * dim
}

/// Builds all fixtures from the show and the DMX output. `t` = time (s, for
/// strobe).
pub fn build(
    engine: &Engine,
    frame: &DmxFrame,
    selected: &std::collections::BTreeSet<FixtureId>,
    t: f32,
) -> (Vec<RigFixture>, f32) {
    let show = engine.show();
    let mut out = Vec::new();
    let mut fog_boost: f32 = 0.0;
    // Heads that move on their own are drawn as moving heads of their own
    // (instead of their fixture); other heads are cells of their fixture.
    let moves = |id: FixtureId| {
        show.fixture(id)
            .and_then(|f| show.type_of(f))
            .is_some_and(|t| t.has_kind(K::Pan) || t.has_kind(K::Tilt))
    };
    for f in show.all_fixtures() {
        let drawn_by_heads = show.heads_of(f.id).first().is_some_and(|h| moves(*h));
        if drawn_by_heads {
            out.push(head_carrier(show, f.id, selected.contains(&f.id)));
            continue;
        }
        if f.head.is_some() && !moves(f.id) {
            continue;
        }
        let Some(ty) = show.type_of(f) else {
            continue;
        };
        // heads: the master dimmer of their fixture
        let master = show.master_level(frame, f.id);
        let kind = kind(show, f.id);
        let p = placement(show, f.id);
        let rot = Mat3::from_cols_array_2d(&rotation(p.rotation));
        let base = Mat4::from_mat3(rot) * Mat4::IDENTITY;
        let base = Mat4::from_translation(Vec3::from(p.position)) * base;
        // Channel values by kind, in order (for cells)
        let value = |i: usize| {
            engine
                .output_value(
                    frame,
                    ChannelRef {
                        fixture: f.id,
                        channel: i as u16,
                    },
                )
                .unwrap_or(0) as f32
                / 255.0
        };
        let by_kind = |k: K| -> Vec<usize> {
            ty.channels
                .iter()
                .enumerate()
                .filter(|(_, c)| c.kind == k)
                .map(|(i, _)| i)
                .collect()
        };
        let cells = housing::cells(ty);
        let get = |k: K, cell: usize| -> Option<f32> {
            let list = by_kind(k);
            if list.is_empty() {
                return None;
            }
            Some(value(list[cell % list.len()]))
        };
        let raw = |i: usize| (value(i) * 255.0).round() as u8;
        // Shutter/strobe by the value ranges of the fixture file
        // (a head without a strobe flashes with its fixture)
        let shutter_on = match crate::ui::widgets::stage_canvas::strobe_hz(show, f.id, frame) {
            None => true,
            Some(hz) if hz <= 0.0 => false,
            Some(hz) => (t * hz).fract() < 0.25,
        };
        // Color wheel, gobo and focus
        let wheel_c = by_kind(K::ColorWheel)
            .first()
            .map(|i| wheel_color(&ty.channels[*i], raw(*i)));
        let focus = by_kind(K::Focus).first().map(|i| value(*i));
        // Beam angle from the fixture data (with a zoom channel between min and
        // max)
        // Wash lights without zoom and gobo often call their zoom “focus”.
        let zoom_ch = ty
            .channels
            .iter()
            .position(|c| c.kind == K::Zoom || c.name.to_lowercase().contains("zoom"))
            .or_else(|| {
                let range = ty
                    .physical
                    .is_some_and(|p| p.beam_angle[0] != p.beam_angle[1]);
                (range && by_kind(K::Gobo).is_empty())
                    .then(|| by_kind(K::Focus).first().copied())
                    .flatten()
            });
        let zoom = zoom_ch.map(value);
        let phys_half = ty.physical.map(|p| {
            let [a, b] = p.beam_angle;
            let z = zoom.unwrap_or(0.0);
            let z = if p.zoom_reversed { 1.0 - z } else { z };
            (a + (b - a) * z) * 0.5
        });
        // used as zoom: no focus effect on the spot
        let focus = if zoom_ch.is_some() && zoom_ch == by_kind(K::Focus).first().copied() {
            None
        } else {
            focus
        };
        let gobo_v = by_kind(K::Gobo)
            .first()
            .map_or(0.0, |i| gobo_of(&ty.channels[*i], raw(*i)));
        let sel = selected.contains(&f.id);
        let (body, trim) = colors(sel);
        let mut parts = Vec::new();
        let trs = |s: Vec3, r: Quat, tr: Vec3| Mat4::from_scale_rotation_translation(s, r, tr);
        // Brightness from the profile (lumens, otherwise power) relative to a
        // typical fixture of this kind
        let output = ty
            .physical
            .and_then(|p| p.light_output())
            .map_or(1.0, |lm| {
                let typical = match kind {
                    Kind::Moving | Kind::Scanner => 3000.0,
                    Kind::Bar | Kind::TiltBar => 800.0,
                    Kind::Blinder => 4000.0,
                    _ => 1500.0,
                };
                (lm / typical).clamp(0.2, 5.0)
            });
        let mut lamp = Lamp {
            parts: Vec::new(),
            beams: Vec::new(),
            shutter_on,
            output,
            gobo: gobo_v,
            focus,
        };
        let size = housing::dimensions(ty, kind);
        // tilt of the whole fixture or its head (see Kind::Moving)
        let fine = |coarse: K, fine: K| {
            let c = by_kind(coarse).first().map(|i| value(*i))?;
            let f = by_kind(fine).first().map(|i| value(*i)).unwrap_or(0.0);
            Some(c + f / 255.0)
        };
        let (pan_range, tilt_range) = ty
            .physical
            .map_or((540.0, 270.0), |p| (p.pan_range, p.tilt_range));
        let pan = (0.5 - fine(K::Pan, K::PanFine).unwrap_or(0.5)) * pan_range.to_radians();
        let tilt = (0.5 - fine(K::Tilt, K::TiltFine).unwrap_or(0.5)) * tilt_range.to_radians();
        let down = Vec3::NEG_Y;
        match kind {
            Kind::Blinder => {
                // lamps side by side, each with its own dimmer if it has one
                let [w, h, d] = size;
                let n = by_kind(K::Dimmer).len().max(cells).clamp(2, 16);
                let (cols, rows) = housing::grid(n, w, d);
                cube(
                    &mut parts,
                    base * at(Vec3::new(w, h, d), Vec3::new(0.0, -h * 0.5 - 0.02, 0.0)),
                    body,
                );
                bracket(&mut parts, base, w + 0.04, body);
                let half = phys_half.unwrap_or(30.0);
                let r = (w / cols as f32).min(d / rows as f32) * 0.44;
                for i in 0..n {
                    let light = master * cell_light(&get, wheel_c, i, n);
                    let x = ((i % cols) as f32 + 0.5) / cols as f32 * w - w * 0.5;
                    let z = ((i / cols) as f32 + 0.5) / rows as f32 * d - d * 0.5;
                    let y = -h - 0.02;
                    cylinder(
                        &mut parts,
                        base * at(Vec3::new(r, 0.03, r), Vec3::new(x, y - 0.012, z)),
                        trim,
                        0.7,
                    );
                    lamp.lens(
                        base * at(
                            Vec3::new(r * 0.86, 0.006, r * 0.86),
                            Vec3::new(x, y - 0.027, z),
                        ),
                        light * (1.0 / n as f32),
                        base.transform_point3(Vec3::new(x, y - 0.03, z)),
                        base.transform_vector3(down).normalize(),
                        half,
                        r * 0.86,
                        9.0,
                    );
                }
            }
            Kind::Strobe => {
                // reflector with a flash tube across
                let [w, h, d] = size;
                cube(
                    &mut parts,
                    base * at(Vec3::new(w, h, d), Vec3::new(0.0, -h * 0.5 - 0.02, 0.0)),
                    body,
                );
                bracket(&mut parts, base, w + 0.04, body);
                let y = -h - 0.02;
                cube(
                    &mut parts,
                    base * at(Vec3::new(w * 0.92, 0.008, d * 0.8), Vec3::new(0.0, y, 0.0)),
                    Vec3::splat(0.35),
                );
                let light = master * cell_light(&get, wheel_c, 0, 1);
                lamp.glow(
                    Prim::Cube,
                    base * at(
                        Vec3::new(w * 0.82, 0.012, (d * 0.16).max(0.015)),
                        Vec3::new(0.0, y - 0.006, 0.0),
                    ),
                    light,
                );
                lamp.beam(
                    light,
                    base.transform_point3(Vec3::new(0.0, y - 0.015, 0.0)),
                    base.transform_vector3(down).normalize(),
                    // floods, whatever the default beam angle says
                    phys_half.unwrap_or(45.0).max(35.0),
                    d * 0.4,
                    9.0,
                );
            }
            Kind::Par => {
                let name = ty.model.to_lowercase();
                let cob = name.contains("cob") || name.contains("revue");
                let half = phys_half.unwrap_or(if cob {
                    25.0
                } else if name.contains("wash") {
                    18.0
                } else {
                    13.0
                });
                let (r, len) = (size[0] * 0.5, size[1]);
                // Can: body, rear cap with cooling fins, front ring
                cylinder(
                    &mut parts,
                    base * at(Vec3::new(r, len, r), Vec3::new(0.0, -len * 0.5 - 0.02, 0.0)),
                    body,
                    0.5,
                );
                cylinder(
                    &mut parts,
                    base * at(
                        Vec3::new(r * 0.8, 0.04, r * 0.8),
                        Vec3::new(0.0, -0.01, 0.0),
                    ),
                    trim,
                    0.3,
                );
                cylinder(
                    &mut parts,
                    base * at(
                        Vec3::new(r * 1.08, 0.025, r * 1.08),
                        Vec3::new(0.0, -len - 0.02, 0.0),
                    ),
                    trim,
                    0.7,
                );
                // U-bracket with the side knobs
                bracket(&mut parts, base, r * 2.0 + 0.044, body);
                let arm = (len * 0.55).clamp(0.03, 0.2);
                for sx in [-1.0f32, 1.0] {
                    cube(
                        &mut parts,
                        base * at(
                            Vec3::new(0.012, arm + 0.03, 0.04),
                            Vec3::new(sx * (r + 0.02), -arm * 0.5, 0.0),
                        ),
                        body,
                    );
                    cylinder(
                        &mut parts,
                        base * Mat4::from_translation(Vec3::new(sx * (r + 0.035), -arm, 0.0))
                            * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2)
                            * at(Vec3::new(0.022, 0.02, 0.022), Vec3::ZERO),
                        trim,
                        0.6,
                    );
                }
                // cold and warm white and the like share the lens
                let light = (0..cells)
                    .map(|c| master * cell_light(&get, wheel_c, c, cells))
                    .sum::<Vec3>()
                    / cells as f32;
                let o = base.transform_point3(Vec3::new(0.0, -len - 0.035, 0.0));
                let d = base.transform_vector3(down).normalize();
                let lens_m = base
                    * at(
                        Vec3::new(r * 0.95, 0.006, r * 0.95),
                        Vec3::new(0.0, -len - 0.032, 0.0),
                    );
                lamp.lens(lens_m, light, o, d, half, r * 0.9, 9.0);
                if !cob {
                    led_dots(&mut parts, lens_m, &[light], shutter_on, 19);
                }
            }
            Kind::Bar | Kind::TiltBar | Kind::Panel => {
                let [w, h, d] = size;
                // the body: hangs on its bracket, a tilting one turns
                // between two arms
                let face = if kind == Kind::TiltBar {
                    let drop = d.max(h) * 0.5 + 0.06;
                    cube(
                        &mut parts,
                        base * at(Vec3::new(w + 0.1, 0.03, 0.08), Vec3::new(0.0, -0.015, 0.0)),
                        body,
                    );
                    for sx in [-1.0f32, 1.0] {
                        cube(
                            &mut parts,
                            base * at(
                                Vec3::new(0.03, drop + 0.04, 0.08),
                                Vec3::new(sx * (w * 0.5 + 0.035), -(drop + 0.04) * 0.5, 0.0),
                            ),
                            trim,
                        );
                    }
                    base * Mat4::from_translation(Vec3::new(0.0, -drop, 0.0))
                        * Mat4::from_rotation_x(tilt)
                        * Mat4::from_translation(Vec3::new(0.0, h * 0.5, 0.0))
                } else {
                    for sx in [-1.0f32, 1.0] {
                        cube(
                            &mut parts,
                            base * at(
                                Vec3::new(0.04, 0.012, d * 0.6),
                                Vec3::new(sx * w * 0.3, -0.004, 0.0),
                            ),
                            trim,
                        );
                    }
                    base * Mat4::from_translation(Vec3::new(0.0, -0.01, 0.0))
                };
                cube(
                    &mut parts,
                    face * at(Vec3::new(w, h, d), Vec3::new(0.0, -h * 0.5, 0.0)),
                    body,
                );
                if kind != Kind::Panel {
                    // end caps
                    for sx in [-1.0f32, 1.0] {
                        cube(
                            &mut parts,
                            face * at(
                                Vec3::new(0.012, h + 0.008, d + 0.008),
                                Vec3::new(sx * (w * 0.5 + 0.006), -h * 0.5, 0.0),
                            ),
                            trim,
                        );
                    }
                }

                // Fields: as arranged in the profile, otherwise in a row or
                // in a grid that fits the surface
                // (heads recognized by their names are only known as a row)
                let layout = show.head_layout_of(f.id).filter(|l| {
                    kind != Kind::Panel
                        || l.rows > 1
                        || dmxcraft_core::heads::detect_heads(&ty.channels).as_ref() != Some(*l)
                });
                let (cols, rows, places) = match &layout {
                    Some(l) => {
                        // which light of the fixture a head is
                        let light_of = |channels: &[u16]| {
                            channels.iter().find_map(|c| {
                                let k = ty.channels.get(usize::from(*c))?.kind;
                                [K::Red, K::White, K::Uv, K::Amber, K::Dimmer]
                                    .contains(&k)
                                    .then(|| by_kind(k).iter().position(|i| i == &usize::from(*c)))
                                    .flatten()
                            })
                        };
                        let places: Vec<_> = l
                            .heads
                            .iter()
                            .enumerate()
                            .map(|(i, h)| {
                                let [c, r] = h.cell.map(usize::from);
                                (c, r, light_of(&h.channels).unwrap_or(i))
                            })
                            .collect();
                        (
                            usize::from(l.columns.max(1)),
                            usize::from(l.rows.max(1)),
                            places,
                        )
                    }
                    None => {
                        let (cols, rows) = if kind == Kind::Panel {
                            housing::grid(cells, w, d)
                        } else {
                            (cells, 1)
                        };
                        let places = (0..cells).map(|i| (i % cols, i / cols, i)).collect();
                        (cols, rows, places)
                    }
                };
                let n = cells.max(places.len());
                let (px, pz) = (w * 0.96 / cols as f32, d * 0.9 / rows as f32);
                let y = -h - 0.002;
                let dir = face.transform_vector3(down).normalize();
                let half = phys_half.unwrap_or(17.0);
                // neighboring fields share a beam: enough to see the colors
                // without hundreds of beams
                let (gx, gz) = (cols.div_ceil(16), rows.div_ceil(4));
                let gx = if rows > 1 {
                    gx.max(cols.div_ceil(4))
                } else {
                    gx
                };
                let mut groups: std::collections::BTreeMap<(usize, usize), (Vec3, Vec3, f32)> =
                    Default::default();
                for (c, r, cell) in places {
                    let light = master * cell_light(&get, wheel_c, cell, n);
                    let pos = Vec3::new(
                        (c as f32 + 0.5 - cols as f32 * 0.5) * px,
                        y,
                        (r as f32 + 0.5 - rows as f32 * 0.5) * pz,
                    );
                    if kind == Kind::Panel || rows > 1 {
                        let gap = if n > 1 { 0.86 } else { 0.94 };
                        lamp.glow(
                            Prim::Cube,
                            face * at(Vec3::new(px * gap, 0.006, pz * gap), pos),
                            light,
                        );
                    } else {
                        // LEDs in a row, several per field on long ones
                        let dots = (px / 0.06).round().clamp(1.0, 24.0) as usize;
                        let step = px / dots as f32;
                        let rad = (step * 0.42).min(d * 0.38).min(0.04);
                        for k in 0..dots {
                            let x = pos.x + (k as f32 + 0.5 - dots as f32 * 0.5) * step;
                            lamp.glow(
                                Prim::Cylinder,
                                face * at(Vec3::new(rad, 0.006, rad), Vec3::new(x, y, 0.0)),
                                light,
                            );
                        }
                    }
                    let g = groups.entry((c / gx, r / gz)).or_default();
                    g.0 += light;
                    g.1 += pos;
                    g.2 += 1.0;
                }
                for (light, pos, count) in groups.into_values() {
                    // a long field shines along its whole length
                    let split = if n == 1 {
                        (w / 0.35).round().clamp(1.0, 4.0)
                    } else {
                        1.0
                    };
                    for k in 0..split as usize {
                        let x = (k as f32 + 0.5 - split * 0.5) * w / split;
                        let o = pos / count + Vec3::new(x, -0.004, 0.0);
                        lamp.beam(
                            light / count,
                            face.transform_point3(o),
                            dir,
                            half,
                            ((px * gx as f32).min(pz * gz as f32) * 0.45).max(0.02),
                            5.0 * (count / split).sqrt(),
                        );
                    }
                }
            }
            Kind::Scanner => {
                // fixed lamp, the mirror in front of it turns: it sits where a
                // moving head has its turning point
                let k = ty
                    .physical
                    .map(|p| p.size_mm[1])
                    .filter(|h| *h > 100.0)
                    .map_or(1.0, |h| (h / 420.0).clamp(0.6, 1.6));
                let mirror = Vec3::new(0.0, -0.33 * k, 0.0);
                let [a, b, len] = {
                    let mut s = size;
                    s.sort_by(f32::total_cmp);
                    [
                        s[0].clamp(0.1, 0.35),
                        s[1].clamp(0.1, 0.4),
                        s[2].clamp(0.25, 0.9),
                    ]
                };
                let back = -len * 0.5 - 0.12;
                cube(
                    &mut parts,
                    base * at(Vec3::new(b, a, len), mirror + Vec3::new(0.0, 0.0, back)),
                    body,
                );
                // hanger, and the arm that holds the mirror
                bracket(
                    &mut parts,
                    base * Mat4::from_translation(Vec3::new(0.0, 0.0, back)),
                    b + 0.04,
                    body,
                );
                for sx in [-1.0f32, 1.0] {
                    cube(
                        &mut parts,
                        base * at(
                            Vec3::new(0.012, 0.33 * k, 0.04),
                            Vec3::new(sx * (b * 0.5 + 0.014), -0.165 * k, back),
                        ),
                        body,
                    );
                }
                cube(
                    &mut parts,
                    base * at(
                        Vec3::new(0.03, 0.02, 0.16),
                        mirror + Vec3::new(0.0, a * 0.5 - 0.01, -0.06),
                    ),
                    trim,
                );
                let head = base
                    * Mat4::from_translation(mirror)
                    * Mat4::from_rotation_y(pan)
                    * Mat4::from_rotation_x(tilt);
                let dir = head.transform_vector3(down).normalize();
                // the mirror halves the angle between lamp and beam
                let from = base.transform_vector3(Vec3::Z).normalize();
                let normal = (dir - from).normalize_or(dir);
                let o = base.transform_point3(mirror);
                parts.push(Part {
                    prim: Prim::Cube,
                    matrix: Mat4::from_rotation_translation(
                        Quat::from_rotation_arc(Vec3::Y, normal),
                        o,
                    ) * at(Vec3::new(0.1, 0.008, 0.13), Vec3::ZERO),
                    color: Vec3::splat(0.5),
                    gloss: 1.0,
                    emissive: 0.0,
                });
                let light = master * cell_light(&get, wheel_c, 0, cells);
                // lamp opening
                lamp.glow(
                    Prim::Cylinder,
                    base * Mat4::from_translation(mirror + Vec3::new(0.0, 0.0, -0.118))
                        * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
                        * at(Vec3::new(a * 0.3, 0.006, a * 0.3), Vec3::ZERO),
                    light,
                );
                lamp.beam(light, o, dir, phys_half.unwrap_or(9.0), 0.04, 12.0);
            }
            Kind::Moving => {
                // Pan/tilt: center = 50 %. The DMX direction
                // of moving heads is defined for a standing fixture; hanging
                // (the default here) both axes turn the other way round.
                // Checked against real heads aimed at known points.
                // Size from the profile (height of the fixture), otherwise ~42 cm
                let k = ty
                    .physical
                    .map(|p| p.size_mm[1])
                    .filter(|h| *h > 100.0)
                    .map_or(1.0, |h| (h / 420.0).clamp(0.6, 1.6));
                // A head of a fixture with several: no larger than its place.
                // The turning point stays, tracking and aiming rely on it.
                let small = if f.head.is_some() {
                    (head_pitch(size) / 0.36).clamp(0.2, 1.0).min(k)
                } else {
                    k
                };
                let base = base * Mat4::from_translation(Vec3::new(0.0, -0.33 * (k - small), 0.0));
                let k = small;
                let wash = by_kind(K::Gobo).is_empty();
                let sc = |v: Vec3| v * k;
                // Base with display, turntable
                cube(
                    &mut parts,
                    base * trs(
                        sc(Vec3::new(0.34, 0.11, 0.26)),
                        Quat::IDENTITY,
                        sc(Vec3::new(0.0, -0.055, 0.0)),
                    ),
                    body,
                );
                cube(
                    &mut parts,
                    base * trs(
                        sc(Vec3::new(0.1, 0.05, 0.004)),
                        Quat::IDENTITY,
                        sc(Vec3::new(0.06, -0.055, 0.131)),
                    ),
                    Vec3::new(0.02, 0.05, 0.12),
                );
                cylinder(
                    &mut parts,
                    base * trs(
                        sc(Vec3::new(0.09, 0.03, 0.09)),
                        Quat::IDENTITY,
                        sc(Vec3::new(0.0, -0.125, 0.0)),
                    ),
                    trim,
                    0.5,
                );
                // Yoke: crossbar and two arms
                let yoke = base * Mat4::from_rotation_y(pan);
                cube(
                    &mut parts,
                    yoke * trs(
                        sc(Vec3::new(0.34, 0.035, 0.1)),
                        Quat::IDENTITY,
                        sc(Vec3::new(0.0, -0.157, 0.0)),
                    ),
                    body,
                );
                for sx in [-1.0f32, 1.0] {
                    cube(
                        &mut parts,
                        yoke * trs(
                            sc(Vec3::new(0.04, 0.2, 0.1)),
                            Quat::IDENTITY,
                            sc(Vec3::new(sx * 0.15, -0.27, 0.0)),
                        ),
                        body,
                    );
                    // tilt axle cover
                    cylinder(
                        &mut parts,
                        yoke * Mat4::from_translation(sc(Vec3::new(sx * 0.15, -0.33, 0.0)))
                            * Mat4::from_rotation_z(std::f32::consts::FRAC_PI_2)
                            * trs(
                                sc(Vec3::new(0.045, 0.05, 0.045)),
                                Quat::IDENTITY,
                                Vec3::ZERO,
                            ),
                        trim,
                        0.6,
                    );
                }
                // Head: wash = wide and short, spot = narrower and longer
                let head = yoke
                    * Mat4::from_translation(sc(Vec3::new(0.0, -0.33, 0.0)))
                    * Mat4::from_rotation_x(tilt);
                let (hr, hl) = if wash { (0.125, 0.2) } else { (0.1, 0.28) };
                cylinder(
                    &mut parts,
                    head * trs(sc(Vec3::new(hr, hl, hr)), Quat::IDENTITY, Vec3::ZERO),
                    body,
                    0.5,
                );
                // back cap and front bezel
                cylinder(
                    &mut parts,
                    head * trs(
                        sc(Vec3::new(hr * 0.75, 0.03, hr * 0.75)),
                        Quat::IDENTITY,
                        sc(Vec3::new(0.0, hl * 0.5 + 0.012, 0.0)),
                    ),
                    trim,
                    0.4,
                );
                cylinder(
                    &mut parts,
                    head * trs(
                        sc(Vec3::new(hr * 1.04, 0.02, hr * 1.04)),
                        Quat::IDENTITY,
                        sc(Vec3::new(0.0, -hl * 0.5 - 0.005, 0.0)),
                    ),
                    trim,
                    0.7,
                );
                // several fields are rings from the inside out
                let rings: Vec<Vec3> = (0..cells)
                    .map(|c| master * cell_light(&get, wheel_c, c, cells))
                    .collect();
                let light = rings.iter().sum::<Vec3>() / cells as f32;
                let o = head.transform_point3(sc(Vec3::new(0.0, -hl * 0.5 - 0.02, 0.0)));
                let d = head.transform_vector3(down).normalize();
                let lens_m = head
                    * trs(
                        sc(Vec3::new(hr * 0.92, 0.006, hr * 0.92)),
                        Quat::IDENTITY,
                        sc(Vec3::new(0.0, -hl * 0.5 - 0.016, 0.0)),
                    );
                lamp.lens(
                    lens_m,
                    light,
                    o,
                    d,
                    phys_half.unwrap_or(if wash { 15.0 } else { 9.0 }),
                    hr * 0.8 * k,
                    12.0,
                );
                if wash {
                    // LED wash: individual lenses in rings (1 + 6 + 12)
                    led_dots(&mut parts, lens_m, &rings, shutter_on, 19);
                }
            }
            Kind::Fog => {
                let [w, h, d] = size;
                cube(
                    &mut parts,
                    base * at(Vec3::new(w, h, d), Vec3::new(0.0, -h * 0.5, 0.0)),
                    body,
                );
                // handle and nozzle
                cube(
                    &mut parts,
                    base * at(Vec3::new(w * 0.7, 0.02, 0.04), Vec3::ZERO),
                    trim,
                );
                let r = (w.min(h) * 0.12).min(0.04);
                cylinder(
                    &mut parts,
                    base * Mat4::from_translation(Vec3::new(0.0, -h * 0.5, d * 0.5 + 0.02))
                        * Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
                        * at(Vec3::new(r, 0.05, r), Vec3::ZERO),
                    trim,
                    0.7,
                );
                // Fog channel (otherwise generic/dimmer): increases the haze
                // in the room
                let amount = by_kind(K::Fog)
                    .first()
                    .or(by_kind(K::Generic).first())
                    .map(|i| value(*i))
                    .or_else(|| get(K::Dimmer, 0))
                    .unwrap_or(0.0);
                fog_boost = fog_boost.max(amount);
            }
            Kind::Laser => {
                let [w, h, depth] = size;
                cube(
                    &mut parts,
                    base * at(Vec3::new(w, h, depth), Vec3::new(0.0, -h * 0.5, 0.0)),
                    body,
                );
                bracket(&mut parts, base, w * 1.05, trim);
                // window
                cube(
                    &mut parts,
                    base * at(
                        Vec3::new((w * 0.3).min(0.12), 0.004, depth * 0.35),
                        Vec3::new(0.0, -h, depth * 0.2),
                    ),
                    trim,
                );
                let light = master * cell_light(&get, wheel_c, 0, 1);
                let light = if light.max_element() < 0.01 {
                    // Laser without a color channel: green when any channel is active
                    let any = (0..ty.channels.len()).any(|i| value(i) > 0.05);
                    if any {
                        Vec3::new(0.05, 1.0, 0.1)
                    } else {
                        Vec3::ZERO
                    }
                } else {
                    light
                };
                for k in 0..5 {
                    let a = (k as f32 - 2.0) * 0.18;
                    let d = base
                        .transform_vector3(
                            Quat::from_rotation_z(a) * Quat::from_rotation_x(0.35) * down,
                        )
                        .normalize();
                    let o = base.transform_point3(Vec3::new(0.0, -h - 0.003, depth * 0.2));
                    lamp.lens(
                        base * trs(
                            Vec3::new(0.01, 0.004, 0.01),
                            Quat::IDENTITY,
                            Vec3::new(0.0, -h - 0.003, depth * 0.2),
                        ),
                        light,
                        o,
                        d,
                        0.25,
                        0.004,
                        40.0,
                    );
                }
            }
        }
        parts.extend(lamp.parts);
        out.push(RigFixture {
            id: f.id,
            parts,
            beams: lamp.beams,
        });
    }
    (out, fog_boost)
}

/// Light sources of a fixture while it is built.
struct Lamp {
    parts: Vec<Part>,
    beams: Vec<Beam>,
    shutter_on: bool,
    /// Brightness compared with a typical fixture of its kind.
    output: f32,
    gobo: f32,
    focus: Option<f32>,
}

impl Lamp {
    /// Glowing surface.
    fn glow(&mut self, prim: Prim, matrix: Mat4, light: Vec3) {
        let on = if self.shutter_on { light } else { Vec3::ZERO };
        self.parts.push(Part {
            prim,
            matrix,
            color: on.max(Vec3::splat(0.02)),
            gloss: 0.9,
            emissive: on.max_element().min(1.0) * 2.5,
        });
    }

    /// Light beam.
    fn beam(&mut self, light: Vec3, origin: Vec3, dir: Vec3, half: f32, lens: f32, power: f32) {
        if self.shutter_on && light.max_element() > 0.002 {
            self.beams.push(Beam {
                origin,
                dir,
                half_angle: half,
                color: light * power * self.output,
                lens,
                gobo: self.gobo,
                focus: self.focus,
            });
        }
    }

    /// Round lens with its beam.
    #[allow(clippy::too_many_arguments)]
    fn lens(
        &mut self,
        m: Mat4,
        light: Vec3,
        origin: Vec3,
        dir: Vec3,
        half: f32,
        lens: f32,
        power: f32,
    ) {
        self.glow(Prim::Cylinder, m, light);
        self.beam(light, origin, dir, half, lens, power);
    }
}

/// Scaled and moved, not turned.
fn at(scale: Vec3, pos: Vec3) -> Mat4 {
    Mat4::from_scale_rotation_translation(scale, Quat::IDENTITY, pos)
}

/// Colors of housing and metal parts (slightly lighter).
fn colors(selected: bool) -> (Vec3, Vec3) {
    if selected {
        let body = Vec3::new(0.0, 0.45, 0.5);
        (body, body * 1.4)
    } else {
        (Vec3::splat(0.03), Vec3::splat(0.07))
    }
}

/// Room a head has on its fixture (m), from the size of the head type.
fn head_pitch([w, _, d]: [f32; 3]) -> f32 {
    w.min(d).max(0.05)
}

/// Housing that carries the moving heads of a fixture.
fn head_carrier(show: &Show, id: FixtureId, selected: bool) -> RigFixture {
    let p = placement(show, id);
    let base = Mat4::from_translation(Vec3::from(p.position))
        * Mat4::from_mat3(Mat3::from_cols_array_2d(&rotation(p.rotation)));
    let back = base.inverse();
    // around the places of the heads
    let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
    let mut pitch: f32 = 0.15;
    for h in show.heads_of(id) {
        let at = back.transform_point3(Vec3::from(placement(show, h).position));
        lo = lo.min(at);
        hi = hi.max(at);
        if let Some(t) = show.fixture(h).and_then(|f| show.type_of(f)) {
            pitch = head_pitch(housing::dimensions(t, Kind::Moving));
        }
    }
    let (body, trim) = colors(selected);
    let mut parts = Vec::new();
    if lo.x <= hi.x {
        let mid = (lo + hi) * 0.5;
        let size = Vec3::new(hi.x - lo.x + pitch, 0.07, hi.z - lo.z + pitch.max(0.08));
        cube(
            &mut parts,
            base * at(size, Vec3::new(mid.x, -0.035, mid.z)),
            body,
        );
        for side in [-1.0f32, 1.0] {
            cube(
                &mut parts,
                base * at(
                    Vec3::new(0.02, 0.08, size.z * 1.05),
                    Vec3::new(mid.x + side * (size.x * 0.5 + 0.01), -0.035, mid.z),
                ),
                trim,
            );
        }
    }
    RigFixture {
        id,
        parts,
        beams: Vec::new(),
    }
}

fn cylinder(parts: &mut Vec<Part>, m: Mat4, c: Vec3, gloss: f32) {
    parts.push(Part {
        prim: Prim::Cylinder,
        matrix: m,
        color: c,
        gloss,
        emissive: 0.0,
    });
}

/// Mounting bracket (omega clamp plate) on top of a fixture.
fn bracket(parts: &mut Vec<Part>, base: Mat4, width: f32, c: Vec3) {
    cube(
        parts,
        base * Mat4::from_scale_rotation_translation(
            Vec3::new(width, 0.015, 0.05),
            Quat::IDENTITY,
            Vec3::new(0.0, 0.0, 0.0),
        ),
        c,
    );
}

/// Individual LED lenses on a lens disk (`lens` = matrix of the disk, unit
/// radius): 1 + 6 + 12 … in rings, glowing in the color of their ring.
fn led_dots(parts: &mut Vec<Part>, lens: Mat4, rings: &[Vec3], shutter_on: bool, count: usize) {
    let mut spots = vec![(0.0f32, 0.0f32, 0usize)];
    let mut ring = 1;
    while spots.len() < count {
        let n = ring * 6;
        let r = ring as f32 * 0.31;
        for i in 0..n {
            let a = std::f32::consts::TAU * i as f32 / n as f32;
            spots.push((r * a.cos(), r * a.sin(), ring));
        }
        ring += 1;
    }
    spots.truncate(count);
    for (x, z, ring) in spots {
        let light = rings[ring.min(rings.len() - 1)];
        let on = if shutter_on { light } else { Vec3::ZERO };
        parts.push(Part {
            prim: Prim::Cylinder,
            matrix: lens
                * Mat4::from_scale_rotation_translation(
                    Vec3::new(0.12, 1.4, 0.12),
                    Quat::IDENTITY,
                    Vec3::new(x, -0.8, z),
                ),
            color: on.max(Vec3::splat(0.04)),
            gloss: 0.9,
            emissive: on.max_element().min(1.0) * 3.0,
        });
    }
}

fn cube(parts: &mut Vec<Part>, m: Mat4, c: Vec3) {
    parts.push(Part {
        prim: Prim::Cube,
        matrix: m,
        color: c,
        gloss: 0.4,
        emissive: 0.0,
    });
}

/// Linear color from sRGB bytes (for materials).
pub fn linear(c: [u8; 3]) -> Vec3 {
    srgb_to_linear(c)
}

#[cfg(test)]
mod tests {
    use super::*;
    use dmxcraft_core::{ChannelRef, Show};

    /// Beam direction of a hanging moving head (rotation 0) for pan/tilt.
    fn beam(pan: u8, tilt: u8) -> Vec3 {
        let mut show = Show::new("t", 1);
        show.fixture_types = dmxcraft_core::library::builtin_fixture_types();
        let id = show
            .add_fixture("MH", "generic/moving-head-spot-11ch", 0, 1)
            .unwrap();
        show.fixture_mut(id).unwrap().place3d = Some(dmxcraft_core::venue::Placement {
            position: [0.0, 5.0, 0.0],
            rotation: [0.0; 3],
        });
        let mut e = Engine::new(show);
        for (ch, v) in [(0, pan), (2, tilt), (5, 255)] {
            e.set_programmer(
                ChannelRef {
                    fixture: id,
                    channel: ch,
                },
                v,
            );
        }
        let frame = e.render_monitor();
        let (rig, _) = build(&e, &frame, &Default::default(), 0.0);
        rig[0].beams[0].dir
    }

    /// Rig of one library fixture with all channels of these kinds at full.
    fn library_rig(name: &str, on: &[K]) -> (Vec<RigFixture>, f32) {
        let ty = dmxcraft_ofl::Library::embedded()
            .fixtures
            .iter()
            .find(|f| f.name == name)
            .and_then(|f| f.modes.iter().max_by_key(|m| m.channels.len()))
            .unwrap()
            .clone();
        let mut show = Show::new("t", 1);
        let key = ty.key.clone();
        show.upsert_fixture_type(ty.clone());
        let id = show.add_fixture("F", &key, 0, 1).unwrap();
        let mut e = Engine::new(show);
        for (i, c) in ty.channels.iter().enumerate() {
            if on.contains(&c.kind) {
                let fixture = id;
                let channel = i as u16;
                e.set_live(ChannelRef { fixture, channel }, 255);
            }
        }
        let frame = e.render_monitor();
        build(&e, &frame, &Default::default(), 0.0)
    }

    #[test]
    fn a_matrix_shows_all_fields_with_few_beams() {
        for (name, side) in [("PIXPAN16", 4), ("KNV Cube", 5)] {
            let (rig, _) = library_rig(name, &[K::Red, K::Dimmer]);
            let lit: Vec<Vec3> = rig[0]
                .parts
                .iter()
                .filter(|p| p.emissive > 0.0)
                .map(|p| p.matrix.w_axis.truncate())
                .collect();
            assert_eq!(lit.len(), side * side, "{name}");
            // a square, not one long line
            let mut rows: Vec<i32> = lit.iter().map(|p| (p.z * 1000.0).round() as i32).collect();
            rows.sort_unstable();
            rows.dedup();
            assert_eq!(rows.len(), side, "{name}");
        }
        for name in ["PIXPAN16", "KNV Cube", "FP3 Hyperion Tube"] {
            let (rig, _) = library_rig(name, &[K::Red, K::Dimmer]);
            let n = rig[0].beams.len();
            assert!((1..=16).contains(&n), "{name}: {n} beams");
        }
    }

    #[test]
    fn the_fog_channel_makes_the_haze() {
        assert_eq!(library_rig("Unique 2.1", &[K::Fog]).1, 1.0);
        assert_eq!(library_rig("Unique 2.1", &[K::Fan]).1, 0.0);
    }

    #[test]
    fn hanging_moving_head_directions() {
        // center: straight down
        let d = beam(128, 128);
        assert!(d.y < -0.99, "{d}");
        // higher tilt: towards +z (front of the hanging fixture)
        let d = beam(128, 200);
        assert!(d.z > 0.5 && d.x.abs() < 0.05, "{d}");
        // pan a quarter turn further (540° range: 255/6): the tilt direction
        // turns clockwise seen from above (+z towards -x)
        let d = beam(128 + 43, 200);
        assert!(d.x < -0.5 && d.z.abs() < 0.1, "{d}");
    }

    #[test]
    fn core_direction_matches_visualizer() {
        for (pan, tilt) in [(128u8, 128u8), (128, 200), (171, 200), (30, 60), (240, 10)] {
            let d = beam(pan, tilt);
            let c = dmxcraft_core::venue::moving_head_direction(
                [0.0; 3],
                f32::from(pan) / 255.0,
                f32::from(tilt) / 255.0,
                540.0,
                270.0,
            );
            assert!(
                d.distance(Vec3::from(c)) < 0.02,
                "{pan}/{tilt}: {d} vs {c:?}"
            );
        }
    }
}
