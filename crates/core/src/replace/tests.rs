use super::*;
use crate::fixture::{ChannelRange, Physics};
use crate::mapping::MapKind;
use crate::show::{Effect, SceneId, Step};
use crate::touch::{TouchItem, TouchKind};

fn ty(key: &str, channels: &[(&str, K)]) -> FixtureType {
    FixtureType {
        key: key.into(),
        manufacturer: "Test".into(),
        model: key.into(),
        mode: format!("{} channel", channels.len()),
        channels: channels
            .iter()
            .map(|(n, k)| ChannelDef::new(*n, *k))
            .collect(),
        physical: None,
        heads: None,
    }
}

fn rgb() -> FixtureType {
    ty(
        "rgb",
        &[("Red", K::Red), ("Green", K::Green), ("Blue", K::Blue)],
    )
}

fn drgb() -> FixtureType {
    ty(
        "drgb",
        &[
            ("Dimmer", K::Dimmer),
            ("Red", K::Red),
            ("Green", K::Green),
            ("Blue", K::Blue),
        ],
    )
}

fn strobe() -> RangeEffect {
    RangeEffect::Strobe {
        from_hz: 1.0,
        to_hz: 20.0,
    }
}

fn rgbw() -> FixtureType {
    let mut t = ty(
        "rgbw",
        &[
            ("Dimmer", K::Dimmer),
            ("Red", K::Red),
            ("Green", K::Green),
            ("Blue", K::Blue),
            ("White", K::White),
            ("Strobe", K::Strobe),
        ],
    );
    t.channels[5].ranges = vec![
        ChannelRange::new(0, 9, RangeEffect::Open),
        ChannelRange::new(10, 255, strobe()),
    ];
    t
}

/// Spot with a color wheel: open, red, blue.
fn spot() -> FixtureType {
    let mut t = ty(
        "spot",
        &[("Dimmer", K::Dimmer), ("Color wheel", K::ColorWheel)],
    );
    t.channels[1].ranges = vec![
        ChannelRange::new(0, 9, RangeEffect::WheelOpen).label("Open"),
        ChannelRange::new(10, 19, RangeEffect::Color { rgb: [255, 0, 0] }).label("Red"),
        ChannelRange::new(20, 29, RangeEffect::Color { rgb: [0, 0, 255] }).label("Blue"),
    ];
    t
}

fn mover8() -> FixtureType {
    let mut t = ty(
        "mh8",
        &[("Pan", K::Pan), ("Tilt", K::Tilt), ("Dimmer", K::Dimmer)],
    );
    t.physical = Some(Physics {
        pan_range: 540.0,
        tilt_range: 270.0,
        ..Default::default()
    });
    t
}

fn mover16() -> FixtureType {
    let mut t = ty(
        "mh16",
        &[
            ("Pan", K::Pan),
            ("Pan fine", K::PanFine),
            ("Tilt", K::Tilt),
            ("Tilt fine", K::TiltFine),
            ("Dimmer", K::Dimmer),
        ],
    );
    t.physical = Some(Physics {
        pan_range: 360.0,
        tilt_range: 270.0,
        ..Default::default()
    });
    t
}

fn show_with(types: &[FixtureType]) -> Show {
    let mut show = Show::new("Test", 8);
    for t in types {
        show.upsert_fixture_type(t.clone());
    }
    show
}

fn scene(show: &mut Show, values: &[(FixtureId, u16, u8)]) -> SceneId {
    let values = values
        .iter()
        .map(|(fixture, channel, value)| ChannelValue {
            fixture: *fixture,
            channel: *channel,
            value: *value,
        })
        .collect();
    show.add_scene("Scene", None, vec![Step::new(values)])
}

/// Values of a fixture in the first step of a scene.
fn vals(show: &Show, scene: SceneId, f: FixtureId) -> Vec<(u16, u8)> {
    let mut v: Vec<(u16, u8)> = show.scene(scene).unwrap().steps[0]
        .values
        .iter()
        .filter(|v| v.fixture == f)
        .map(|v| (v.channel, v.value))
        .collect();
    v.sort();
    v
}

fn replace(show: &mut Show, ids: &[FixtureId], new: &FixtureType) -> ReplacePlan {
    let plan = plan_replace(show, ids, new).unwrap();
    apply_replace(show, &plan);
    plan
}

fn line(plan: &ReplacePlan, f: Function) -> Option<(Status, Vec<Note>)> {
    plan.report
        .iter()
        .find(|r| r.function == f)
        .map(|r| (r.status, r.notes.clone()))
}

/// No two fixtures of a universe overlap and all lie within it.
fn patch_ok(show: &Show) -> bool {
    show.fixtures.iter().all(|f| {
        show.check_placement(&f.type_key, f.universe, f.address, Some(f.id))
            .is_ok()
    })
}

#[test]
fn same_model_other_mode() {
    let old = ty(
        "par/6ch",
        &[
            ("Dimmer", K::Dimmer),
            ("Red", K::Red),
            ("Green", K::Green),
            ("Blue", K::Blue),
            ("Macro", K::Program),
            ("Macro speed", K::Speed),
        ],
    );
    let new = ty(
        "par/8ch",
        &[
            ("Red", K::Red),
            ("Green", K::Green),
            ("Blue", K::Blue),
            ("White", K::White),
            ("Dimmer", K::Dimmer),
            ("Strobe", K::Strobe),
            ("Macro", K::Program),
            ("Macro Speed", K::Speed),
        ],
    );
    let mut show = show_with(std::slice::from_ref(&old));
    let a = show.add_fixture("PAR 1", "par/6ch", 0, 1).unwrap();
    show.add_fixture("PAR 2", "par/6ch", 0, 20).unwrap();
    let group = show.add_group("PARs", vec![a]);
    let sc = scene(
        &mut show,
        &[
            (a, 0, 200),
            (a, 1, 10),
            (a, 2, 20),
            (a, 3, 30),
            (a, 4, 77),
            (a, 5, 5),
        ],
    );
    let plan = replace(&mut show, &[a], &new);

    assert_eq!(
        vals(&show, sc, a),
        vec![(0, 10), (1, 20), (2, 30), (4, 200), (6, 77), (7, 5)]
    );
    let f = show.fixture(a).unwrap();
    assert_eq!(
        (f.type_key.as_str(), f.address, f.name.as_str()),
        ("par/8ch", 1, "PAR 1")
    );
    assert!(!plan.items[0].moved());
    assert_eq!(plan.scenes_affected, 1);
    let group = show.groups.iter().find(|g| g.id == group).unwrap();
    assert_eq!(group.fixtures, vec![a]);
    assert_eq!(
        line(&plan, Function::Intensity),
        Some((Status::Carried, vec![]))
    );
    assert_eq!(
        line(&plan, Function::Color),
        Some((Status::Carried, vec![Note::ExtraEmitters]))
    );
    assert_eq!(
        line(&plan, Function::Programs),
        Some((Status::Carried, vec![]))
    );
    assert_eq!(line(&plan, Function::Shutter), None);
    // the same type again: nothing to do
    assert_eq!(
        plan_replace(&show, &[a], &new),
        Err(ReplaceError::NothingToReplace)
    );
}

#[test]
fn rgb_par_to_rgbw_par() {
    let mut show = show_with(&[rgb()]);
    let a = show.add_fixture("PAR", "rgb", 0, 1).unwrap();
    let sc = scene(&mut show, &[(a, 0, 255), (a, 1, 128)]);
    let plan = replace(&mut show, &[a], &rgbw());
    // colors keep their emitter, white stays off (not set), and the new
    // dimmer is opened: the old fixture had none
    assert_eq!(vals(&show, sc, a), vec![(0, 255), (1, 255), (2, 128)]);
    assert_eq!(
        line(&plan, Function::Color),
        Some((Status::Carried, vec![Note::ExtraEmitters]))
    );
    assert_eq!(
        line(&plan, Function::Intensity),
        Some((Status::Carried, vec![Note::DimmerAdded]))
    );
}

#[test]
fn virtual_dimmer_becomes_the_dimmer() {
    let mut show = show_with(&[rgb()]);
    let a = show.add_fixture("PAR", "rgb", 0, 1).unwrap();
    let dimmed = scene(&mut show, &[(a, 0, 255), (a, VDIM, 100)]);
    let color = scene(&mut show, &[(a, 2, 255)]);
    let plan = replace(&mut show, &[a], &rgbw());
    assert_eq!(vals(&show, dimmed, a), vec![(0, 100), (1, 255)]);
    // the dimmer is programmed in its own scenes: a color scene must not
    // override it
    assert_eq!(vals(&show, color, a), vec![(3, 255)]);
    assert_eq!(
        line(&plan, Function::Intensity),
        Some((Status::Approximated, vec![Note::DimmerNeeded]))
    );
}

#[test]
fn rgbw_par_to_rgb_par_folds_white() {
    let mut show = show_with(&[rgbw()]);
    let a = show.add_fixture("PAR", "rgbw", 0, 1).unwrap();
    let sc = scene(
        &mut show,
        &[(a, 0, 200), (a, 1, 255), (a, 4, 100), (a, 5, 0)],
    );
    let only_red = scene(&mut show, &[(a, 1, 40)]);
    let plan = replace(&mut show, &[a], &rgb());
    assert_eq!(
        vals(&show, sc, a),
        vec![(0, 255), (1, 100), (2, 100), (VDIM, 200)]
    );
    // a step that sets no white stays as sparse as it was
    assert_eq!(vals(&show, only_red, a), vec![(0, 40)]);
    assert_eq!(
        line(&plan, Function::Color),
        Some((Status::Approximated, vec![Note::WhiteFolded]))
    );
    assert_eq!(
        line(&plan, Function::Intensity),
        Some((Status::Approximated, vec![Note::DimmerImplicit]))
    );
    assert_eq!(
        line(&plan, Function::Shutter),
        Some((Status::Dropped, vec![Note::NoShutter]))
    );
}

#[test]
fn mover_8_bit_to_16_bit_with_another_pan_range() {
    let mut show = show_with(&[mover8()]);
    let a = show.add_fixture("MH", "mh8", 0, 1).unwrap();
    let sc = scene(&mut show, &[(a, 0, 191), (a, 1, 128), (a, 2, 255)]);
    let far = scene(&mut show, &[(a, 0, 255)]);
    let plan = replace(&mut show, &[a], &mover16());

    let v: BTreeMap<u16, u8> = vals(&show, sc, a).into_iter().collect();
    // pan: the same angle from the center on the smaller range
    let old_angle = (191.0 / 255.0 - 0.5) * 540.0;
    let pan16 = f32::from(u16::from(v[&0]) << 8 | u16::from(v[&1]));
    let new_angle = (pan16 / 65535.0 - 0.5) * 360.0;
    assert!(
        (old_angle - new_angle).abs() < 0.05,
        "{old_angle} {new_angle}"
    );
    // tilt: same range, only finer
    assert_eq!((v[&2], v[&3]), (128, 128));
    assert_eq!(v[&4], 255);
    // beyond the new range: its end
    assert_eq!(vals(&show, far, a), vec![(0, 255), (1, 255)]);
    assert_eq!(
        line(&plan, Function::Position),
        Some((
            Status::Approximated,
            vec![Note::AnglesKept, Note::AnglesClamped]
        ))
    );
}

#[test]
fn movement_limits_keep_their_angles() {
    let mut show = show_with(&[mover8()]);
    let a = show.add_fixture("MH", "mh8", 0, 1).unwrap();
    let lim = &mut show.fixture_mut(a).unwrap().limits;
    (lim.pan_min, lim.pan_max) = (64, 191);
    let sc = scene(&mut show, &[(a, 0, 191)]);
    let plan = replace(&mut show, &[a], &mover16());
    let lim = show.fixture(a).unwrap().limits;
    // ±67.5° of 540° are ±67.5° of 360°
    assert_eq!((lim.pan_min, lim.pan_max), (32, 223));
    // the value is a place within the limits: it stays (now 16 bit)
    assert_eq!(vals(&show, sc, a), vec![(0, 191), (1, 191)]);
    assert_eq!(
        line(&plan, Function::Position),
        Some((Status::Carried, vec![Note::LimitsMoved]))
    );
}

#[test]
fn color_wheel_to_rgb_and_back() {
    let mut show = show_with(&[spot()]);
    let a = show.add_fixture("Spot", "spot", 0, 1).unwrap();
    let red = scene(&mut show, &[(a, 0, 255), (a, 1, 15)]);
    let plan = replace(&mut show, &[a], &drgb());
    assert_eq!(
        vals(&show, red, a),
        vec![(0, 255), (1, 255), (2, 0), (3, 0)]
    );
    assert_eq!(
        line(&plan, Function::Color),
        Some((
            Status::Approximated,
            vec![Note::WheelToMix, Note::DefaultColorLost]
        ))
    );

    // and back: the nearest slot
    let blue = scene(&mut show, &[(a, 0, 255), (a, 2, 30), (a, 3, 200)]);
    let plan = replace(&mut show, &[a], &spot());
    assert_eq!(vals(&show, blue, a), vec![(0, 255), (1, 24)]);
    assert_eq!(vals(&show, red, a), vec![(0, 255), (1, 14)]);
    assert_eq!(
        line(&plan, Function::Color),
        Some((Status::Approximated, vec![Note::MixToWheel]))
    );
}

#[test]
fn white_fixture_gets_white_on_a_color_fixture() {
    let dimmer = ty("dim", &[("Dimmer", K::Dimmer)]);
    let mut show = show_with(&[dimmer, spot()]);
    let a = show.add_fixture("Flood", "dim", 0, 1).unwrap();
    let b = show.add_fixture("Spot", "spot", 0, 10).unwrap();
    let on = scene(&mut show, &[(a, 0, 255), (b, 0, 255)]);
    let off = scene(&mut show, &[(a, 0, 0)]);
    let plan = replace(&mut show, &[a, b], &drgb());
    // nothing ever set a color: wherever they are lit they are white
    for f in [a, b] {
        assert_eq!(
            vals(&show, on, f),
            vec![(0, 255), (1, 255), (2, 255), (3, 255)]
        );
    }
    assert_eq!(vals(&show, off, a), vec![(0, 0)]);
    let (_, notes) = line(&plan, Function::Color).unwrap();
    assert!(notes.contains(&Note::WhiteAdded));
}

#[test]
fn shutter_is_matched_and_opened() {
    let mut new = rgbw();
    new.key = "rgbw2".into();
    new.channels[5].ranges = vec![
        ChannelRange::new(0, 0, RangeEffect::Closed),
        ChannelRange::new(1, 100, strobe()),
        ChannelRange::new(101, 255, RangeEffect::Open),
    ];
    let mut show = show_with(&[rgbw()]);
    let a = show.add_fixture("PAR", "rgbw", 0, 1).unwrap();
    let fast = scene(&mut show, &[(a, 0, 255), (a, 5, 255)]);
    let open = scene(&mut show, &[(a, 0, 255), (a, 5, 0)]);
    let unset = scene(&mut show, &[(a, 0, 255)]);
    let plan = replace(&mut show, &[a], &new);
    assert_eq!(vals(&show, fast, a), vec![(0, 255), (5, 100)]);
    assert_eq!(vals(&show, open, a), vec![(0, 255), (5, 101)]);
    // the old shutter was open by default, the new one is closed
    assert_eq!(vals(&show, unset, a), vec![(0, 255), (5, 101)]);
    assert_eq!(
        line(&plan, Function::Shutter),
        Some((
            Status::Approximated,
            vec![Note::ShutterMatched, Note::ShutterOpened]
        ))
    );
}

#[test]
fn cells_map_one_to_one() {
    let cell = [("Red", K::Red), ("Green", K::Green), ("Blue", K::Blue)];
    let bar2 = ty("bar2", &[cell, cell].concat());
    let bar3 = ty("bar3", &[cell, cell, cell].concat());
    let mut show = show_with(&[bar2]);
    let a = show.add_fixture("Bar", "bar2", 0, 1).unwrap();
    let sc = scene(&mut show, &[(a, 0, 10), (a, 3, 20), (a, 5, 30)]);
    let plan = replace(&mut show, &[a], &bar3);
    // the third cell repeats the second
    assert_eq!(
        vals(&show, sc, a),
        vec![(0, 10), (3, 20), (5, 30), (6, 20), (8, 30)]
    );
    assert_eq!(
        line(&plan, Function::Cells),
        Some((Status::Approximated, vec![Note::CellsRepeated]))
    );
    // down to one cell: the others are dropped
    let plan = replace(&mut show, &[a], &rgb());
    assert_eq!(vals(&show, sc, a), vec![(0, 10)]);
    assert_eq!(
        line(&plan, Function::Cells),
        Some((Status::Approximated, vec![Note::CellsDropped]))
    );
}

#[test]
fn footprint_that_no_longer_fits_moves_to_a_free_address() {
    let mut show = show_with(&[rgb()]);
    let a = show.add_fixture("A", "rgb", 0, 1).unwrap();
    let b = show.add_fixture("B", "rgb", 0, 4).unwrap();
    let c = show.add_fixture("C", "rgb", 0, 7).unwrap();

    // one fixture: B is in the way
    let plan = plan_replace(&show, &[a], &rgbw()).unwrap();
    assert_eq!((plan.items[0].address, plan.items[0].new_address), (1, 10));
    assert!(plan.items[0].moved());

    // two fixtures: the first stays, the second moves behind C
    let plan = replace(&mut show, &[a, b], &rgbw());
    let moves: Vec<(u16, u16)> = plan
        .items
        .iter()
        .map(|i| (i.address, i.new_address))
        .collect();
    assert_eq!(moves, vec![(1, 1), (4, 10)]);
    assert_eq!(show.fixture(a).unwrap().address, 1);
    assert_eq!(show.fixture(b).unwrap().address, 10);
    assert_eq!(show.fixture(c).unwrap().address, 7);
    assert!(patch_ok(&show));
}

#[test]
fn no_room_fails_cleanly() {
    let big: Vec<(&str, K)> = (0..500).map(|_| ("Dimmer", K::Dimmer)).collect();
    let mut show = show_with(&[rgb(), ty("big", &big)]);
    let a = show.add_fixture("A", "rgb", 0, 1).unwrap();
    show.add_fixture("B", "rgb", 0, 4).unwrap();
    // leaves three gaps of three channels: at A, before and after the wall
    show.add_fixture("Wall", "big", 0, 10).unwrap();
    let before = show.clone();
    assert_eq!(
        plan_replace(&show, &[a], &rgbw()),
        Err(ReplaceError::NoRoom {
            name: "A".into(),
            universe: 1
        })
    );
    assert_eq!(show, before);
    assert_eq!(
        plan_replace(&show, &[a], &ty("none", &[])),
        Err(ReplaceError::BadType)
    );
    assert_eq!(
        plan_replace(&show, &[FixtureId(99)], &rgbw()),
        Err(ReplaceError::NothingToReplace)
    );
}

#[test]
fn other_fixtures_and_scenes_stay_untouched() {
    let mut show = show_with(&[rgb(), spot()]);
    let a = show.add_fixture("A", "rgb", 0, 1).unwrap();
    let b = show.add_fixture("B", "rgb", 0, 4).unwrap();
    let s = show.add_fixture("S", "spot", 0, 20).unwrap();
    let mixed = scene(&mut show, &[(b, 0, 1), (a, 0, 2), (s, 1, 15), (b, 2, 3)]);
    let other = scene(&mut show, &[(b, 1, 9), (s, 0, 200)]);
    let before = show.clone();
    let plan = replace(&mut show, &[a], &rgbw());

    assert_eq!(plan.scenes_affected, 1);
    assert_eq!(show.scene(other), before.scene(other));
    for f in [b, s] {
        assert_eq!(vals(&show, mixed, f), vals(&before, mixed, f));
        assert_eq!(show.fixture(f), before.fixture(f));
    }
    // their order within the step is kept
    let rest = |sh: &Show| -> Vec<ChannelValue> {
        sh.scene(mixed).unwrap().steps[0]
            .values
            .iter()
            .filter(|v| v.fixture != a)
            .copied()
            .collect()
    };
    assert_eq!(rest(&show), rest(&before));
    // the other fixture of the old type keeps that type
    assert_eq!(show.fixture(b).unwrap().type_key, "rgb");
    assert_eq!(show.fixture_type("rgb"), Some(&rgb()));
}

#[test]
fn a_type_the_show_already_uses_is_not_overwritten() {
    let mut show = show_with(&[rgb(), drgb()]);
    let a = show.add_fixture("A", "rgb", 0, 1).unwrap();
    show.add_fixture("B", "drgb", 0, 10).unwrap();
    // another definition under the same key (e.g. a newer library)
    let mut other = drgb();
    other.channels.swap(0, 3);
    let plan = replace(&mut show, &[a], &other);
    assert_eq!(plan.new_type, drgb());
    assert_eq!(show.fixture_type("drgb"), Some(&drgb()));
}

#[test]
fn show_round_trips_through_serde() {
    let mut show = show_with(&[rgb(), mover8()]);
    let a = show.add_fixture("A", "rgb", 0, 1).unwrap();
    let m = show.add_fixture("M", "mh8", 0, 30).unwrap();
    show.fixture_mut(m).unwrap().limits.pan_min = 20;
    scene(
        &mut show,
        &[(a, 0, 255), (a, VDIM, 90), (m, 0, 10), (m, 2, 255)],
    );
    show.mappings.add(
        MapKind::Midi,
        Control::Channel {
            channel: ChannelRef {
                fixture: a,
                channel: 1,
            },
        },
    );
    replace(&mut show, &[a], &rgbw());
    replace(&mut show, &[m], &mover16());
    let back = Show::from_json(&show.to_json().unwrap()).unwrap();
    assert_eq!(back, show);
    assert!(patch_ok(&back));
}

#[test]
fn mappings_touch_and_live_values_follow() {
    let ch = |fixture, channel| ChannelRef { fixture, channel };
    let mut show = show_with(&[rgbw()]);
    let a = show.add_fixture("A", "rgbw", 0, 1).unwrap();
    let b = show.add_fixture("B", "rgbw", 0, 10).unwrap();
    let maps = &mut show.mappings;
    let red = maps.add(MapKind::Midi, Control::Channel { channel: ch(a, 1) });
    let white = maps.add(MapKind::Midi, Control::Channel { channel: ch(a, 4) });
    let other = maps.add(MapKind::Midi, Control::Channel { channel: ch(b, 4) });
    // programmer fader fixed to the red channels of both fixtures
    let fixed = maps.add(MapKind::Midi, Control::Channels);
    let before = vec![ch(a, 1), ch(b, 1)];
    let base = 0x1234u64;
    let m = maps.find_mut(MapKind::Midi, fixed).unwrap();
    m.channels = before.clone();
    m.element = Some(Control::Ui {
        key: base ^ channels_key(&before),
        fader: true,
    });
    let page = show.touch.add_page("Page");
    let mut item = TouchItem::new(TouchKind::default());
    item.control = Some(Control::Channel { channel: ch(a, 3) });
    item.channels = vec![ch(a, 2), ch(a, 4)];
    show.touch.add_item(page, item).unwrap();

    let mut e = Engine::new(show);
    e.set_programmer(ch(a, 1), 200);
    e.set_programmer(ch(b, 1), 50);
    e.set_live(ch(a, 3), 77);
    let plan = plan_replace(e.show(), &[a], &rgb()).unwrap();
    assert_eq!(plan.controls_lost, 1);
    apply_to_engine(&mut e, &plan);

    let maps = &e.show().mappings.midi;
    let control = |id: u32| maps.iter().find(|m| m.id == id).map(|m| m.control);
    assert_eq!(control(red), Some(Control::Channel { channel: ch(a, 0) }));
    assert_eq!(control(white), None, "the new fixture has no white");
    assert_eq!(control(other), Some(Control::Channel { channel: ch(b, 4) }));
    let m = maps.iter().find(|m| m.id == fixed).unwrap();
    assert_eq!(m.channels, vec![ch(a, 0), ch(b, 1)]);
    assert_eq!(
        m.element,
        Some(Control::Ui {
            key: base ^ channels_key(&m.channels),
            fader: true
        })
    );
    let item = &e.show().touch.page(page).unwrap().items[0];
    assert_eq!(item.control, Some(Control::Channel { channel: ch(a, 2) }));
    assert_eq!(item.channels, vec![ch(a, 1)]);
    assert_eq!(e.programmer().get(&ch(a, 0)), Some(&200));
    assert_eq!(e.programmer().get(&ch(b, 1)), Some(&50));
    assert_eq!(e.programmer().len(), 2);
    assert_eq!(e.live().get(&ch(a, 2)), Some(&77));
}

#[test]
fn effect_scenes_open_the_new_dimmer() {
    let mut show = show_with(&[rgb()]);
    let a = show.add_fixture("A", "rgb", 0, 1).unwrap();
    let sc = show.add_scene("Rainbow", None, vec![Step::new(Vec::new())]);
    let mut fx = Effect::new(1, EffectKind::ColorFx);
    fx.fixtures = vec![a];
    show.scene_mut(sc).unwrap().effects.push(fx);
    let plan = replace(&mut show, &[a], &drgb());
    // the effect only writes colors: without the dimmer it would be dark
    assert_eq!(vals(&show, sc, a), vec![(0, 255)]);
    assert_eq!(plan.scenes_affected, 1);
    assert_eq!(show.scene(sc).unwrap().effects[0].fixtures, vec![a]);
}

#[test]
fn stage_plan_shape_follows_the_new_type() {
    let cell = [("Red", K::Red), ("Green", K::Green), ("Blue", K::Blue)];
    let bar = ty("bar", &[cell, cell, cell].concat());
    let mut show = show_with(&[rgb()]);
    let a = show.add_fixture("A", "rgb", 0, 1).unwrap();
    let b = show.add_fixture("B", "rgb", 0, 4).unwrap();
    // A: stored, but what the type gives anyway; B: chosen by the user
    show.fixture_mut(a).unwrap().plan_shape = Some(PlanShape::Round);
    show.fixture_mut(b).unwrap().plan_shape = Some(PlanShape::Square);
    show.fixture_mut(a).unwrap().plan_pos = Some([0.2, 0.3]);
    replace(&mut show, &[a, b], &bar);
    assert_eq!(show.plan_shape(a), PlanShape::BarHorizontal);
    assert_eq!(show.plan_shape(b), PlanShape::Square);
    assert_eq!(show.fixture(a).unwrap().plan_pos, Some([0.2, 0.3]));
}

#[test]
fn details_list_every_channel() {
    let mut show = show_with(&[rgbw()]);
    let a = show.add_fixture("A", "rgbw", 0, 1).unwrap();
    let plan = plan_replace(&show, &[a], &rgb()).unwrap();
    let targets: Vec<Target> = plan.details[0]
        .rows
        .iter()
        .map(|r| r.target.clone())
        .collect();
    assert_eq!(
        targets,
        vec![
            Target::VirtualDimmer,
            Target::Channel(1, "Red".into()),
            Target::Channel(2, "Green".into()),
            Target::Channel(3, "Blue".into()),
            Target::Converted,
            Target::Dropped,
        ]
    );
}

#[test]
fn every_note_and_function_has_its_own_text() {
    let mut seen = HashSet::new();
    for n in Note::ALL {
        assert!(seen.insert(n.text()), "duplicate: {}", n.text());
    }
    for f in Function::ALL {
        assert!(seen.insert(f.label()), "duplicate: {}", f.label());
    }
}

/// Spot with color flags (the model knows them only by name).
fn cmy() -> FixtureType {
    ty(
        "cmy",
        &[
            ("Dimmer", K::Dimmer),
            ("Cyan", K::Generic),
            ("Magenta", K::Generic),
            ("Yellow", K::Generic),
            ("Frost", K::Generic),
        ],
    )
}

#[test]
fn cmy_flags_and_mixed_colors() {
    let mut show = show_with(&[drgb()]);
    let a = show.add_fixture("A", "drgb", 0, 1).unwrap();
    let orange = scene(&mut show, &[(a, 0, 255), (a, 1, 255), (a, 2, 128)]);
    let dark_red = scene(&mut show, &[(a, 1, 100)]);
    let plan = replace(&mut show, &[a], &cmy());
    // red passes, half of the green, no blue
    assert_eq!(
        vals(&show, orange, a),
        vec![(0, 255), (1, 0), (2, 127), (3, 255)]
    );
    // flags only take away: a dark red is a red, the dimmer does the rest
    assert_eq!(vals(&show, dark_red, a), vec![(1, 0), (2, 255), (3, 255)]);
    assert_eq!(
        line(&plan, Function::Color),
        Some((Status::Approximated, vec![Note::MixToCmy]))
    );
    assert_eq!(line(&plan, Function::Other), None);

    // and back
    let plan = replace(&mut show, &[a], &drgb());
    assert_eq!(
        vals(&show, orange, a),
        vec![(0, 255), (1, 255), (2, 128), (3, 0)]
    );
    assert_eq!(
        line(&plan, Function::Color),
        Some((
            Status::Approximated,
            vec![Note::CmyToMix, Note::DefaultColorLost]
        ))
    );
    // frost is not color and has no counterpart
    assert_eq!(
        line(&plan, Function::Other),
        Some((Status::Dropped, vec![Note::OnlyIdentical]))
    );
}

#[test]
fn wheel_buttons_follow_to_the_same_color() {
    let ch = |fixture, channel| ChannelRef { fixture, channel };
    let range = |from, to| Control::Range {
        from,
        to,
        fader: false,
    };
    // another wheel: red sits elsewhere, there is no blue
    let mut other = ty(
        "other",
        &[("Color wheel", K::ColorWheel), ("Dimmer", K::Dimmer)],
    );
    other.channels[0].ranges = vec![
        ChannelRange::new(0, 4, RangeEffect::Open),
        ChannelRange::new(40, 49, RangeEffect::Color { rgb: [250, 0, 0] }).label("Red"),
    ];
    let mut show = show_with(&[spot()]);
    let a = show.add_fixture("A", "spot", 0, 1).unwrap();
    let b = show.add_fixture("B", "spot", 0, 10).unwrap();
    let red = show.mappings.add(MapKind::Midi, range(10, 19));
    show.mappings.find_mut(MapKind::Midi, red).unwrap().channels = vec![ch(a, 1)];
    let page = show.touch.add_page("Page");
    for channels in [vec![ch(a, 1)], vec![ch(a, 1), ch(b, 1)]] {
        let mut item = TouchItem::new(TouchKind::default());
        item.control = Some(range(10, 19));
        item.channels = channels;
        show.touch.add_item(page, item).unwrap();
    }
    // a range the new wheel does not have at all
    let mut item = TouchItem::new(TouchKind::default());
    item.control = Some(range(100, 200));
    item.channels = vec![ch(a, 1)];
    show.touch.add_item(page, item).unwrap();

    let plan = replace(&mut show, &[a], &other);
    assert_eq!(plan.controls_lost, 1);
    let m = &show.mappings.midi[0];
    assert_eq!((m.control, &m.channels), (range(40, 49), &vec![ch(a, 0)]));
    assert_eq!(m.element, Some(range_element(40, 49, false, &m.channels)));
    let items = &show.touch.page(page).unwrap().items;
    assert_eq!(items[0].control, Some(range(40, 49)));
    assert_eq!(items[0].channels, vec![ch(a, 0)]);
    // one button, two different wheels now: the fixture that stayed keeps it
    assert_eq!(items[1].control, Some(range(10, 19)));
    assert_eq!(items[1].channels, vec![ch(b, 1)]);
    assert_eq!(items[2].control, None);
}
