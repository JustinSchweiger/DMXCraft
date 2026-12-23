use super::*;
use crate::state::AppState;
use crate::ui::theme;
use crate::views::control::StageView;
use crate::views::{View, ViewCtx};
use dmxcraft_core::fixture::Physics;
use dmxcraft_core::venue::Placement;
use dmxcraft_core::{ChannelDef, ChannelKind, Engine, FixtureType};
use eframe::egui::{self, pos2, vec2, Event, Modifiers, PointerButton, RawInput};

const SIZE: Vec2 = vec2(800.0, 500.0);

/// Show with two PARs and a bar, nothing placed in 3D yet.
fn show() -> (Show, [FixtureId; 3]) {
    let mut show = Show::new("T", 8);
    for (key, w) in [("par", 250.0), ("bar", 1000.0)] {
        show.upsert_fixture_type(FixtureType {
            key: key.into(),
            manufacturer: "T".into(),
            model: key.into(),
            mode: String::new(),
            channels: vec![ChannelDef::new("Dimmer", ChannelKind::Dimmer)],
            physical: Some(Physics {
                size_mm: [w, 100.0, 90.0],
                ..Default::default()
            }),
            heads: None,
        });
    }
    let a = show.add_fixture("A", "par", 0, 1).unwrap();
    let b = show.add_fixture("B", "par", 0, 11).unwrap();
    let bar = show.add_fixture("Bar", "bar", 0, 21).unwrap();
    show.fixture_mut(bar).unwrap().plan_shape = Some(PlanShape::BarHorizontal);
    show.venue.size = [8.0, 4.0, 6.0];
    (show, [a, b, bar])
}

fn put(show: &mut Show, id: FixtureId, position: [f32; 3], rotation: [f32; 3]) {
    show.fixture_mut(id).unwrap().place3d = Some(Placement { position, rotation });
}

fn area(w: f32, h: f32) -> Rect {
    Rect::from_min_size(Pos2::ZERO, vec2(w, h))
}

#[test]
fn fixtures_lie_where_they_hang() {
    let (mut show, [a, b, bar]) = show();
    assert!(!available(&show), "nothing placed in 3D");
    put(&mut show, a, [-2.0, 3.0, -2.0], [0.0; 3]);
    assert!(available(&show));
    put(&mut show, b, [2.0, 3.0, 2.0], [0.0; 3]);
    put(&mut show, bar, [0.0, 3.0, 0.0], [0.0; 3]);

    // left/back is top left, the bar lies along the room
    let plan = RoomPlan::new(&show, area(400.0, 300.0));
    let at = |p: &RoomPlan, id| p.places.at[&id];
    let (pa, pb) = (at(&plan, a).0.center(), at(&plan, b).0.center());
    assert!(pa.x < pb.x && pa.y < pb.y);
    let d = (pb - pa) / plan.map.scale();
    assert!((d - vec2(4.0, 4.0)).length() < 0.01, "to scale: {d:?}");
    assert_eq!(at(&plan, bar).1, 0.0);

    // turned in the room: turned on the screen; the plan layout is unused
    show.fixture_mut(bar).unwrap().plan_rotation = Some(45.0);
    put(&mut show, bar, [0.0, 3.0, 0.0], [0.0, 90.0, 0.0]);
    let plan = RoomPlan::new(&show, area(400.0, 300.0));
    let (flat, deg) = at(&plan, bar);
    assert!((deg.rem_euclid(180.0) - 90.0).abs() < 0.1, "{deg}");

    // hanging upright: short from above
    put(&mut show, bar, [0.0, 2.0, 0.0], [0.0, 0.0, 90.0]);
    let plan = RoomPlan::new(&show, area(400.0, 300.0));
    assert!(at(&plan, bar).0.width() < flat.width() * 0.3);

    // a wide area turns the room: bar and room turn together
    put(&mut show, bar, [0.0, 3.0, 0.0], [0.0; 3]);
    show.venue.size = [4.0, 4.0, 12.0];
    let plan = RoomPlan::new(&show, area(900.0, 300.0));
    let deg = at(&plan, bar).1;
    assert!((deg.rem_euclid(180.0) - 90.0).abs() < 0.1, "{deg}");
}

#[test]
fn fixtures_outside_the_room_stay_visible() {
    let (mut show, [a, b, _]) = show();
    let area = area(600.0, 300.0);
    put(&mut show, a, [0.0, 3.0, 0.0], [0.0; 3]);
    let scale = RoomPlan::new(&show, area).map.scale();
    // not placed in 3D and far away in the stage plan: at the edge, the room
    // does not get smaller for it
    show.fixture_mut(b).unwrap().plan_pos = Some([6.0, 0.5]);
    let plan = RoomPlan::new(&show, area);
    assert!(area.contains_rect(plan.places.at[&b].0));
    assert_eq!(plan.map.scale(), scale);
    // placed outside: the picture grows
    put(&mut show, a, [-20.0, 3.0, 15.0], [0.0; 3]);
    let plan = RoomPlan::new(&show, area);
    for (r, _) in plan.places.at.values() {
        assert!(area.contains_rect(*r), "{r:?}");
    }
}

/// Stage view with a mouse.
struct Desk {
    ctx: egui::Context,
    view: StageView,
    e: Engine,
    st: AppState,
    time: f64,
}

impl Desk {
    fn new(show: Show) -> Self {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        Self {
            ctx,
            view: StageView::default(),
            e: Engine::new(show),
            st: AppState::new(String::new()),
            time: 0.0,
        }
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 0.1;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let frame = self.e.render_monitor();
        let (view, engine, state) = (&mut self.view, &mut self.e, &mut self.st);
        let mut out = self.ctx.run_ui(input, |ui| {
            let mut cx = ViewCtx {
                engine,
                state,
                frame: &frame,
            };
            view.ui(ui, &mut cx);
        });
        out.textures_delta.clear();
    }

    fn click(&mut self, pos: Pos2) {
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(pos)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
        self.frame(vec![]);
    }
}

/// Middle of the room and of the tracking button.
fn room_button() -> Pos2 {
    pos2(SIZE.x - 14.0 - 28.0 - theme::SP_S, 14.0)
}
fn tracking_button() -> Pos2 {
    pos2(SIZE.x - 14.0, 14.0)
}

#[test]
fn the_button_switches_to_the_room_and_back() {
    let (mut show, [a, b, bar]) = show();
    let mut desk = Desk::new(show.clone());
    desk.click(room_button());
    assert!(!desk.st.stage_room, "no button without a fixture in 3D");

    put(&mut show, a, [-3.0, 3.0, 2.0], [0.0; 3]);
    put(&mut show, b, [3.0, 3.0, 2.0], [0.0; 3]);
    put(&mut show, bar, [0.0, 3.0, -2.0], [0.0; 3]);
    let before = show.clone();
    let mut desk = Desk::new(show);
    desk.click(room_button());
    assert!(desk.st.stage_room);

    // a click selects the fixture at its place in the room
    let top = 28.0 + theme::SP_S;
    let side = if desk.st.programmer_mode.is_edit() || desk.st.subgroups_in_live {
        190.0
    } else {
        0.0
    };
    let field = Rect::from_min_max(pos2(0.0, top), pos2(SIZE.x - side - theme::SP_XS, SIZE.y));
    let plan = RoomPlan::new(&before, field);
    for id in [a, b, bar] {
        desk.click(plan.places.at[&id].0.center());
        assert_eq!(desk.st.selected, [id].into());
    }
    assert!(*desk.e.show() == before, "nothing was moved");

    // over live tracking the button leads to the room, not to the plan
    desk.click(tracking_button());
    desk.click(room_button());
    assert!(desk.st.stage_room);
    desk.click(room_button());
    assert!(!desk.st.stage_room);
}
