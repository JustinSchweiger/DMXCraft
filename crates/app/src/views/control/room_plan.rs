//! Room layout of the stage preview: the fixtures at their place in the 3D
//! view, seen from above. Shapes, colors and selection come from the
//! [`StageCanvas`](crate::ui::widgets::StageCanvas); this only computes where
//! the fixtures lie. Nothing can be moved here.

use std::collections::HashMap;

use dmxcraft_core::{ChannelKind, FixtureId, PlanShape, Show};
use eframe::egui::{Pos2, Rect, Vec2};

use super::tracking::RoomMap;
use crate::ui::widgets::stage_canvas::{fixture_rect, Places, BOX, WORLD};

/// Size of a normal fixture in the room (m) …
const FIXTURE_M: f32 = 0.4;
/// … limited to a zoom that stays readable and clickable in large rooms.
const ZOOM: std::ops::RangeInclusive<f32> = 0.5..=1.2;

/// Is there a room layout to show? Without a fixture placed in 3D it would
/// only repeat the stage plan.
pub fn available(show: &Show) -> bool {
    show.fixtures.iter().any(|f| f.place3d.is_some())
}

pub struct RoomPlan {
    pub map: RoomMap,
    pub places: Places,
}

impl RoomPlan {
    pub fn new(show: &Show, area: Rect) -> Self {
        let map = RoomMap::with_fixtures(show, area.shrink(BOX * 0.5));
        let zoom = (map.scale() * FIXTURE_M / BOX).clamp(*ZOOM.start(), *ZOOM.end());
        let mut at = HashMap::new();
        for f in &show.fixtures {
            place(show, &map, f.id, zoom, &mut at);
        }
        let axes = map.axes();
        Self {
            map,
            places: Places { at, axes },
        }
    }
}

/// Box and rotation of a fixture and its heads.
fn place(
    show: &Show,
    map: &RoomMap,
    id: FixtureId,
    zoom: f32,
    at: &mut HashMap<FixtureId, (Rect, f32)>,
) {
    let p = show.placement3d(id);
    let mut center = map.to_screen(p.position[0], p.position[2]);
    if show.fixture(id).is_some_and(|f| f.place3d.is_none()) {
        // only estimated from the stage plan, which has no borders: keep it
        // at the edge of the room
        center = map.room.clamp(center);
    }
    // the size factor belongs to the stage plan
    let zoom = zoom / show.plan_size(id).max(0.01);

    // sides of the housing as seen from above
    let r = dmxcraft_core::venue::rotation(p.rotation);
    let m = map.axes();
    let seen = |axis: usize| {
        let [x, _, z] = r[axis];
        Vec2::new(m[0][0] * x + m[0][1] * z, m[1][0] * x + m[1][1] * z)
    };
    // (drawn as in the 3D view: long side along x, moving heads on their grid)
    let heads = show.heads_of(id);
    let moving = heads.iter().any(|h| {
        show.fixture(*h)
            .and_then(|f| show.type_of(f))
            .is_some_and(|t| t.has_kind(ChannelKind::Pan) || t.has_kind(ChannelKind::Tilt))
    });
    let (long, short) = if moving {
        show.housing_axes(id)
    } else {
        (0, 2)
    };
    let side = seen(long);
    let mut deg = if side.length() > 0.2 {
        side.angle().to_degrees()
    } else {
        // the long side stands upright
        seen(short).angle().to_degrees() - 90.0
    };
    let mut rect = fixture_rect(show, id, center, zoom);
    if heads.is_empty() {
        // a bar is shorter the steeper it hangs
        let k = side.length().clamp(0.2, 1.0);
        match show.plan_shape(id) {
            PlanShape::BarHorizontal => {
                rect = Rect::from_center_size(center, Vec2::new(rect.width() * k, rect.height()));
            }
            PlanShape::BarVertical => {
                rect = Rect::from_center_size(center, Vec2::new(rect.width(), rect.height() * k));
                deg -= 90.0;
            }
            _ => {}
        }
    }
    let deg = deg.rem_euclid(360.0);
    at.insert(id, (rect, deg));

    // heads: same grid on the housing as in the stage plan
    let from = show.plan_position(id);
    let (s, c) = (deg - show.plan_rotation(id)).to_radians().sin_cos();
    for h in heads {
        let q = show.plan_position(h);
        let d = Vec2::new(q[0] - from[0], q[1] - from[1]) * WORLD * zoom;
        let pos: Pos2 = center + Vec2::new(d.x * c - d.y * s, d.x * s + d.y * c);
        at.insert(h, (fixture_rect(show, h, pos, zoom), deg));
    }
}

#[cfg(test)]
#[path = "room_plan_tests.rs"]
mod tests;
