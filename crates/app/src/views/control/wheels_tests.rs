use super::*;
use crate::state::AppState;
use crate::views::control::programmer::fader_groups;
use crate::views::touch::{apply_pick, mapping_of};
use dmxcraft_core::mapping::Control;
use dmxcraft_core::touch::TouchKind;
use dmxcraft_core::{FixtureId, FixtureType, Show};
use eframe::egui::{pos2, Event, Modifiers, PointerButton, Pos2, Rect};

/// Spot: dimmer and a gobo or color wheel with a rotation section.
pub(super) fn spot(key: &str) -> FixtureType {
    let mut wheel = ChannelDef::new("Color wheel", ChannelKind::ColorWheel);
    wheel.ranges = vec![
        ChannelRange::new(0, 9, RangeEffect::WheelOpen),
        ChannelRange::new(10, 19, RangeEffect::Color { rgb: [255, 0, 0] }).label("Red"),
        ChannelRange::new(20, 29, RangeEffect::Color { rgb: [0, 0, 255] }).label("Blue"),
        ChannelRange::new(30, 99, RangeEffect::Other).label("No function"),
        ChannelRange::new(100, 199, RangeEffect::Other).label("Wheel Rotation"),
    ];
    FixtureType {
        key: key.into(),
        manufacturer: "T".into(),
        model: key.into(),
        mode: String::new(),
        channels: vec![ChannelDef::new("Dimmer", ChannelKind::Dimmer), wheel],
        physical: None,
        heads: None,
    }
}

struct Desk {
    ctx: egui::Context,
    e: Engine,
    st: AppState,
    time: f64,
    texts: Vec<(String, Pos2)>,
    alt: bool,
}

impl Desk {
    fn new(types: &[&str]) -> Self {
        let mut show = Show::new("T", 8);
        let mut st = AppState::new(String::new());
        for (i, key) in types.iter().enumerate() {
            show.upsert_fixture_type(spot(key));
            let id = show.add_fixture(*key, key, 0, 1 + 10 * i as u16).unwrap();
            st.selected.insert(id);
        }
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut d = Self {
            ctx,
            e: Engine::new(show),
            st,
            time: 0.0,
            texts: Vec::new(),
            alt: false,
        };
        d.frame(vec![]);
        d
    }

    fn frame(&mut self, mut events: Vec<Event>) {
        self.time += 0.1;
        let modifiers = Modifiers {
            alt: self.alt,
            ..Default::default()
        };
        events.insert(0, Event::ModifiersChanged(modifiers));
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(900.0, 300.0))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        crate::mapping::Mapper::default().begin_frame(&self.ctx, self.e.show(), &self.st);
        let groups = fader_groups(&self.e, &self.st);
        let e = &mut self.e;
        let mut out = self.ctx.run_ui(input, |ui| {
            ui.horizontal_top(|ui| {
                wheel_blocks(ui, e, Layer::Programmer, groups.iter(), 280.0);
            });
        });
        out.textures_delta.clear();
        self.texts = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some((
                    t.galley.text().to_string(),
                    t.visual_bounding_rect().center(),
                )),
                _ => None,
            })
            .collect();
    }

    fn at(&self, text: &str) -> Pos2 {
        let hit = self.texts.iter().find(|(s, _)| s == text);
        hit.unwrap_or_else(|| panic!("“{text}” is not shown: {:?}", self.texts))
            .1
    }

    fn drag(&mut self, from: Pos2, to: Pos2) {
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![Event::PointerMoved(from)]);
        self.frame(vec![button(from, true)]);
        if to != from {
            self.frame(vec![Event::PointerMoved(from.lerp(to, 0.5))]);
            self.frame(vec![Event::PointerMoved(to)]);
        }
        self.frame(vec![button(to, false)]);
        self.frame(vec![]);
    }

    fn click(&mut self, text: &str) {
        let p = self.at(text);
        self.drag(p, p);
    }

    fn value(&self, fixture: u32) -> Option<u8> {
        let ch = ChannelRef {
            fixture: FixtureId(fixture),
            channel: 1,
        };
        self.e.programmer().get(&ch).copied()
    }
}

#[test]
fn a_tile_sets_the_wheel_and_unused_ranges_are_left_out() {
    let mut d = Desk::new(&["spot"]);
    assert!(d.texts.iter().all(|(s, _)| s != "No function"));
    d.click("Red");
    assert_eq!(d.value(1), Some(14));
    d.click("Blue");
    assert_eq!(d.value(1), Some(24));
    d.click("Open");
    assert_eq!(d.value(1), Some(4));
}

#[test]
fn a_section_fader_stays_within_its_section() {
    let mut d = Desk::new(&["spot"]);
    // a click on the name changes nothing
    d.click("Wheel Rotation");
    assert_eq!(d.value(1), None);
    let x = d.at("Wheel Rotation").x;
    d.drag(pos2(x, 200.0), pos2(x, 2.0));
    assert_eq!(d.value(1), Some(199));
    d.drag(pos2(x, 200.0), pos2(x, 299.0));
    assert_eq!(d.value(1), Some(100));
}

#[test]
fn different_types_get_their_own_buttons() {
    let mut d = Desk::new(&["spot", "wash"]);
    let reds: Vec<Pos2> = d
        .texts
        .iter()
        .filter(|(s, _)| s == "Red")
        .map(|t| t.1)
        .collect();
    assert_eq!(reds.len(), 2);
    d.drag(reds[1], reds[1]);
    assert_eq!((d.value(1), d.value(2)), (None, Some(14)));
}

#[test]
fn alt_click_makes_a_touch_button_in_the_color() {
    let mut d = Desk::new(&["spot"]);
    d.alt = true;
    d.frame(vec![]);
    d.click("Red");
    d.click("Wheel Rotation");
    assert_eq!(d.value(1), None, "Alt + click does not set the wheel");
    for p in crate::mapping::take_touch_picks(&d.ctx) {
        apply_pick(&mut d.e, &mut d.st, p);
    }
    let items = &d.e.show().touch.pages[0].items;
    assert_eq!(items.len(), 2);
    let range = |from, to, fader| Some(Control::Range { from, to, fader });
    assert_eq!(
        (items[0].kind, items[0].control),
        (TouchKind::Button, range(10, 19, false))
    );
    assert_eq!(
        (items[0].label.as_str(), items[0].color),
        ("Red", Some([255, 0, 0]))
    );
    assert_eq!(
        (items[1].kind, items[1].control),
        (TouchKind::Fader, range(100, 199, true))
    );
    let m = mapping_of(&items[0]).unwrap();
    let (_, name) = crate::mapping::describe_mapping(d.e.show(), &m);
    assert_eq!(name, "spot: Red");
}

#[test]
fn tiles_fill_the_height() {
    assert_eq!(grid(300.0, 40).0, 7);
    // few positions: one column, not stretched without limit
    assert_eq!(grid(300.0, 3), (3, 52.0));
    // very low area: still usable
    assert!(grid(20.0, 10).1 >= TILE_H[0]);
}

#[test]
fn sections_with_the_same_name_are_numbered() {
    let mut def = spot("spot").channels.remove(1);
    let shake = |from| ChannelRange::new(from, from + 9, RangeEffect::Other).label("Wheel Shake");
    def.ranges.extend([shake(200), shake(210)]);
    let names: Vec<String> = def.ranges.iter().map(|r| title(&def, r)).collect();
    assert_eq!(names[1], "Red");
    assert_eq!(
        names[4..],
        ["Wheel Rotation", "Wheel Shake 1", "Wheel Shake 2"]
    );
}
