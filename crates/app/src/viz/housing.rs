//! Which housing a fixture gets in the 3D view: its kind and its size, from
//! the name, the channels and the dimensions of the fixture file.
//!
//! In the room a fixture without rotation hangs with its mount at the origin
//! and shines down (−y); its long side lies along x.

use dmxcraft_core::fixture::ChannelKind as K;
use dmxcraft_core::{FixtureId, FixtureType, PlanShape, Show};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Round can, flat or long.
    Par,
    Moving,
    /// Fixed lamp with a moving mirror.
    Scanner,
    Bar,
    /// Bar that tilts as a whole.
    TiltBar,
    /// Surface with one or more fields (matrix, flood light).
    Panel,
    Strobe,
    Blinder,
    Fog,
    Laser,
}

/// Dimensions in meters (width, height, depth), if the fixture file has them.
fn size(t: &FixtureType) -> Option<[f32; 3]> {
    let s = t.physical?.size_mm.map(|v| v / 1000.0);
    s.iter().all(|v| *v > 0.01).then_some(s)
}

/// Sides of the housing from short to long.
fn sorted(s: [f32; 3]) -> [f32; 3] {
    let mut s = s;
    s.sort_by(f32::total_cmp);
    s
}

/// Fields that are controlled one by one.
pub fn cells(t: &FixtureType) -> usize {
    [K::Red, K::Green, K::Blue, K::White, K::Uv, K::Amber]
        .iter()
        .map(|k| t.channels.iter().filter(|c| c.kind == *k).count())
        .max()
        .unwrap_or(1)
        .max(1)
}

pub fn kind(show: &Show, id: FixtureId) -> Kind {
    let Some((f, t)) = show.fixture(id).and_then(|f| Some((f, show.type_of(f)?))) else {
        return Kind::Par;
    };
    of_type(t, &f.name, f.plan_shape)
}

/// `name` and `shape` (stage plan) are what the user chose for the fixture;
/// they only help where the fixture file says too little.
fn of_type(t: &FixtureType, name: &str, shape: Option<PlanShape>) -> Kind {
    let model = format!("{} {}", t.manufacturer, t.model).to_lowercase();
    let name = name.to_lowercase();
    let either = |words: &[&str]| words.iter().any(|w| model.contains(w) || name.contains(w));
    let is = |words: &[&str]| words.iter().any(|w| model.contains(w));
    let has = |k| t.has_kind(k);
    let colored = has(K::Red) || has(K::White) || has(K::Uv) || has(K::Amber);

    if has(K::Fog) || either(&["fog", "nebel", "haze", "hazer", "smoke"]) {
        return Kind::Fog;
    }
    if either(&["laser"]) {
        return Kind::Laser;
    }
    let size = size(t);
    if has(K::Pan) || has(K::Tilt) {
        let wide = size.is_some_and(|[w, h, d]| w > 2.2 * h.max(d));
        return if has(K::Pan) && has(K::Tilt) && is(&["scan"]) {
            Kind::Scanner
        } else if !has(K::Pan) && wide {
            Kind::TiltBar
        } else {
            Kind::Moving
        };
    }
    if either(&["blinder"]) {
        return Kind::Blinder;
    }
    let n = cells(t);
    let strobe = is(&["strob"]);
    let Some(size) = size else {
        // only the channels and the shape in the stage plan are known
        let square = (n as f32).sqrt().fract() == 0.0;
        return match shape {
            Some(PlanShape::Matrix) => Kind::Panel,
            Some(PlanShape::BarHorizontal | PlanShape::BarVertical) => Kind::Bar,
            _ if strobe => Kind::Strobe,
            _ if n >= 9 && square => Kind::Panel,
            // two whites are a cold and a warm one
            _ if n > 2 || (n == 2 && !has(K::White)) => Kind::Bar,
            _ if is(&["bar"]) || either(&["led bar", "led-bar", "ledbar"]) => Kind::Bar,
            _ => Kind::Par,
        };
    };
    let [short, mid, long] = sorted(size);
    let ratio = long / mid;
    // light comes out in front: a housing longest from front to back is a can
    let deep = size[2] >= long;
    if strobe
        || (!colored && has(K::Strobe) && has(K::Dimmer) && t.channels.len() <= 4 && ratio > 1.8)
    {
        return if n > 1 { Kind::Panel } else { Kind::Strobe };
    }
    let par = is(&["par ", "par-", "par6", "par5", "par3"]) || model.ends_with("par");
    if deep && n < 9 {
        return Kind::Par;
    }
    if ratio >= 2.4 || (ratio >= 1.5 && is(&["bar", "batten", "tube"])) {
        return Kind::Bar;
    }
    let flat = short < 0.6 * mid;
    if n >= 9 || (n >= 4 && !par) {
        return Kind::Panel;
    }
    if !par && (is(&["flood", "panel"]) || (flat && ratio >= 1.5)) {
        return Kind::Panel;
    }
    Kind::Par
}

/// Outer dimensions of the drawn housing in meters: along x, along y (the
/// direction of the light) and along z.
pub fn dimensions(t: &FixtureType, kind: Kind) -> [f32; 3] {
    let known = size(t);
    let clamp = |v: f32, lo: f32, hi: f32| v.clamp(lo, hi);
    match kind {
        Kind::Par => {
            // diameter and length of the can
            let Some(s) = known else {
                return [0.22, 0.26, 0.22];
            };
            let [short, mid, _] = sorted(s);
            let (len, across) = if short < 0.6 * mid {
                (short, mid)
            } else {
                (s[2], s[0].min(s[1]))
            };
            let d = clamp(across, 0.08, 0.6);
            [d, clamp(len, 0.05, 0.8), d]
        }
        Kind::Bar | Kind::TiltBar => {
            let n = cells(t) as f32;
            let [short, mid, long] = known.map_or([0.07, 0.1, (n * 0.22).clamp(0.5, 1.3)], sorted);
            [
                clamp(long, 0.15, 3.0),
                clamp(short, 0.03, 0.2),
                clamp(mid, 0.03, 0.25),
            ]
        }
        Kind::Panel => {
            let [short, mid, long] = known.map_or([0.1, 0.5, 0.5], sorted);
            [
                clamp(long, 0.1, 2.5),
                clamp(short, 0.03, 0.25),
                clamp(mid, 0.08, 2.5),
            ]
        }
        Kind::Strobe | Kind::Blinder | Kind::Laser => {
            let default = match kind {
                Kind::Strobe => [0.12, 0.2, 0.45],
                Kind::Blinder => [0.14, 0.24, 0.46],
                _ => [0.1, 0.2, 0.35],
            };
            let [short, mid, long] = known.map_or(default, sorted);
            [
                clamp(long, 0.1, 1.2),
                clamp(short, 0.05, 0.35),
                clamp(mid, 0.06, 0.8),
            ]
        }
        // stands or hangs as in the data sheet
        Kind::Fog => known
            .unwrap_or([0.25, 0.25, 0.45])
            .map(|v| clamp(v, 0.1, 1.2)),
        Kind::Moving | Kind::Scanner => known.unwrap_or([0.34, 0.42, 0.26]),
    }
}

/// Columns and rows for `n` fields on a surface of `w` × `d`: the full grid
/// whose fields are closest to square.
pub fn grid(n: usize, w: f32, d: f32) -> (usize, usize) {
    let n = n.max(1);
    let want = (w / d.max(0.001)).ln();
    (1..=n)
        .filter(|rows| n.is_multiple_of(*rows))
        .map(|rows| (n / rows, rows))
        .min_by(|a, b| {
            let off = |(c, r): (usize, usize)| ((c as f32 / r as f32).ln() - want).abs();
            off(*a).total_cmp(&off(*b))
        })
        .unwrap_or((n, 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The library fixture with this name in its largest mode.
    fn library(name: &str) -> FixtureType {
        dmxcraft_ofl::Library::embedded()
            .fixtures
            .iter()
            .find(|f| f.name == name)
            .unwrap_or_else(|| panic!("{name} is not in the library"))
            .modes
            .iter()
            .max_by_key(|m| m.channels.len())
            .unwrap()
            .clone()
    }

    #[test]
    fn library_fixtures_get_the_right_housing() {
        for (name, want) in [
            ("LED PAR 56", Kind::Par),
            ("SlimPAR 64 RGBA", Kind::Par),
            ("RevueLED 120 COB RGBWW", Kind::Par),
            ("LED TL-3 RGB+UV", Kind::Par),
            ("LCB183 LED Bar 18x3W", Kind::Bar),
            ("LED PIX-12 HCL", Kind::Bar),
            ("FP1 Titan Tube", Kind::Bar),
            ("Show-Batten 100", Kind::TiltBar),
            ("PIXPAN16", Kind::Panel),
            ("KNV Cube", Kind::Panel),
            ("BUV 463 LED UV", Kind::Panel),
            ("PS 1500 DMX", Kind::Strobe),
            ("Stage Blinder Series", Kind::Blinder),
            ("Unique 2.1", Kind::Fog),
            ("LED Multi FX Laser Bar", Kind::Laser),
            ("Spica 250M", Kind::Moving),
            ("Gobo Scanner 80", Kind::Scanner),
        ] {
            assert_eq!(of_type(&library(name), name, None), want, "{name}");
        }
    }

    #[test]
    fn a_name_given_by_the_user_does_not_turn_a_par_into_a_bar() {
        // “Bar” is also the place where people buy drinks
        let t = library("LED PAR 56");
        assert_eq!(of_type(&t, "Bar left", None), Kind::Par);
    }

    #[test]
    fn housings_have_their_real_size() {
        let dim = |name| {
            let t = library(name);
            dimensions(&t, of_type(&t, "", None))
        };
        let [x, y, z] = dim("LCB183 LED Bar 18x3W");
        assert!((x - 1.09).abs() < 0.01 && y < 0.1 && z < 0.1);
        // a slim PAR is flat, a theater spot long
        let [d, len, _] = dim("SlimPAR 64 RGBA");
        assert!(len < d * 0.4, "{len} {d}");
        let [d, len, _] = dim("RevueLED 120 COB RGBWW");
        assert!(len > d * 2.0, "{len} {d}");
    }

    #[test]
    fn every_library_fixture_has_a_sensible_size() {
        for t in dmxcraft_ofl::Library::embedded()
            .fixtures
            .iter()
            .flat_map(|f| &f.modes)
        {
            let k = of_type(t, "", None);
            if matches!(k, Kind::Moving | Kind::Scanner) {
                continue;
            }
            let d = dimensions(t, k);
            assert!(
                d.iter().all(|v| (0.03..=3.0).contains(v)),
                "{} {d:?}",
                t.key
            );
        }
    }

    #[test]
    fn fields_fill_the_surface() {
        assert_eq!(grid(16, 0.46, 0.46), (4, 4));
        assert_eq!(grid(25, 0.25, 0.25), (5, 5));
        assert_eq!(grid(4, 0.31, 0.175), (2, 2));
        assert_eq!(grid(8, 1.0, 0.1), (8, 1));
        assert_eq!(grid(1, 0.5, 0.2), (1, 1));
    }
}
