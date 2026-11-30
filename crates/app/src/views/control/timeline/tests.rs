//! The timeline view driven without a window: real frames with key and
//! pointer events.

use super::*;
use dmxcraft_core::{Show, Step};
use eframe::egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput};

struct Rig {
    ctx: egui::Context,
    view: TimelineView,
    e: Engine,
    st: AppState,
    scene: SceneId,
    time: f64,
}

impl Rig {
    fn new() -> Self {
        let mut show = Show::new("T", 8);
        let bank = show.add_zone("A");
        let part = show.add_scene("Intro", Some(bank), vec![Step::new(Vec::new())]);
        let scene = show.create_super_scene(&[part], "Song").unwrap();
        let mut st = AppState::new(String::new());
        st.selected_scenes = [scene].into();
        st.programmer_mode = crate::state::ProgrammerMode::Edit;
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut rig = Self {
            ctx,
            view: TimelineView::default(),
            e: Engine::new(show),
            st,
            scene,
            time: 0.0,
        };
        // two frames: sizes settle
        rig.frame(Vec::new());
        rig.frame(Vec::new());
        rig
    }

    fn frame(&mut self, events: Vec<Event>) {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1200.0, 600.0))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        self.time += 1.0 / 60.0;
        let Self {
            ctx,
            view,
            e,
            st,
            scene,
            ..
        } = self;
        let mut out = ctx.run_ui(input, |ui| view.ui(ui, e, st, *scene));
        // nothing is drawn: the font atlas is not uploaded anywhere
        out.textures_delta.clear();
    }

    fn key(&mut self, key: Key) {
        let ev = |pressed| Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        self.frame(vec![ev(true)]);
        self.frame(vec![ev(false)]);
    }

    fn button(&mut self, pos: Pos2, button: PointerButton, pressed: bool) {
        self.frame(vec![Event::PointerButton {
            pos,
            button,
            pressed,
            modifiers: Modifiers::NONE,
        }]);
    }

    fn click(&mut self, pos: Pos2) {
        self.frame(vec![Event::PointerMoved(pos)]);
        self.button(pos, PointerButton::Primary, true);
        self.button(pos, PointerButton::Primary, false);
    }

    fn drag(&mut self, from: Pos2, to: Pos2) {
        self.frame(vec![Event::PointerMoved(from)]);
        self.button(from, PointerButton::Primary, true);
        for k in 1..=8 {
            let q = from + (to - from) * (k as f32 / 8.0);
            self.frame(vec![Event::PointerMoved(q)]);
        }
        self.button(to, PointerButton::Primary, false);
        self.frame(Vec::new());
    }

    fn tl(&self) -> &Timeline {
        self.e.show().scene(self.scene).unwrap().timeline().unwrap()
    }

    fn tl_mut(&mut self) -> &mut Timeline {
        self.e
            .show_mut()
            .scene_mut(self.scene)
            .unwrap()
            .timeline_mut()
            .unwrap()
    }

    /// Where the flag of the marker at `ms` is on screen.
    fn flag(&self, ms: u64) -> Pos2 {
        let (area, lanes) = self.view.geom;
        pos2(
            self.view.x_at(ms as f64, lanes) + 1.0,
            area.top() + ZOOMBAR_H + MARKER_H / 2.0,
        )
    }

    fn names(&self) -> Vec<String> {
        self.tl().markers.iter().map(|m| m.name.clone()).collect()
    }
}

#[test]
fn m_drops_a_marker_and_its_name_is_typed_in_place() {
    let mut r = Rig::new();
    let ruler_before = r.view.geom.1.top();
    r.st.timeline_cursor = 12_000.0;
    r.key(Key::M);
    assert_eq!(r.tl().markers.len(), 1);
    assert_eq!(r.tl().markers[0].time_ms, 12_000);
    // the ruler grew by the marker lane, nothing else moved
    assert_eq!(r.view.geom.1.top(), ruler_before + MARKER_H);
    // not playing: the name is being typed – keys go into the field
    r.frame(vec![Event::Text("Drom".into())]);
    r.key(Key::Backspace);
    r.frame(vec![Event::Text("p".into())]);
    assert_eq!(r.tl().markers.len(), 1, "typing M must not drop markers");
    r.key(Key::Enter);
    assert_eq!(r.names(), ["Drop"]);
    // the same key again at the same place: no second marker
    r.key(Key::M);
    r.key(Key::Escape);
    assert_eq!(r.names(), ["Drop"]);
}

#[test]
fn keys_jump_between_markers_and_clicks_select_them() {
    let mut r = Rig::new();
    let verse = r.tl_mut().add_marker(4_000, "Verse");
    let drop = r.tl_mut().add_marker(12_000, "Drop");
    r.frame(Vec::new());
    r.st.timeline_cursor = 6_000.0;
    r.key(Key::Period);
    assert_eq!(r.st.timeline_cursor, 12_000.0);
    r.key(Key::Period);
    assert_eq!(r.st.timeline_cursor, 12_000.0, "no marker after the last");
    r.key(Key::Comma);
    assert_eq!(r.st.timeline_cursor, 4_000.0);
    r.key(Key::Comma);
    assert_eq!(r.st.timeline_cursor, 0.0, "before the first: the start");

    // a click on the flag sets the play position there …
    let at = r.flag(12_000);
    r.click(at);
    assert_eq!(r.st.timeline_cursor, 12_000.0);
    assert_eq!(r.st.focus, crate::state::Focus::Timeline);
    // … and Del removes the marker that was clicked last
    r.key(Key::Delete);
    assert!(r.tl().marker(drop).is_none());
    assert!(r.tl().marker(verse).is_some());
    // nothing selected any more: Del leaves the other marker alone
    r.key(Key::Delete);
    assert_eq!(r.names(), ["Verse"]);
}

#[test]
fn dragging_moves_a_marker_past_another_and_keeps_which_is_which() {
    let mut r = Rig::new();
    let a = r.tl_mut().add_marker(2_000, "A");
    let b = r.tl_mut().add_marker(6_000, "B");
    r.frame(Vec::new());
    let (from, to) = (r.flag(2_000), r.flag(10_000));
    r.drag(from, to);
    assert_eq!(r.names(), ["B", "A"]);
    let moved = r.tl().marker(a).unwrap().time_ms;
    assert!((9_900..=10_100).contains(&moved), "moved to {moved}");
    assert_eq!(r.tl().marker(b).unwrap().time_ms, 6_000);
    // the play position did not follow: dragging is not a click
    assert_eq!(r.st.timeline_cursor, 0.0);
}

#[test]
fn blocks_and_the_play_position_snap_to_markers() {
    let mut r = Rig::new();
    r.tl_mut().snap = true;
    r.tl_mut().add_marker(7_130, "Odd");
    r.frame(Vec::new());
    // a click into the ruler a few pixels beside the marker lands on it
    // (the grid alone would give a round time)
    let (area, lanes) = r.view.geom;
    let x = r.view.x_at(7_130.0, lanes) + 5.0;
    r.click(pos2(x, area.top() + ZOOMBAR_H + MARKER_H + RULER_H / 2.0));
    assert_eq!(r.st.timeline_cursor, 7_130.0);
}

#[test]
fn live_mode_can_jump_but_not_edit() {
    let mut r = Rig::new();
    r.tl_mut().add_marker(5_000, "Keep");
    r.st.programmer_mode = crate::state::ProgrammerMode::Live;
    r.frame(Vec::new());
    r.key(Key::M);
    assert_eq!(r.tl().markers.len(), 1);
    let (from, to) = (r.flag(5_000), r.flag(9_000));
    r.drag(from, to);
    assert_eq!(r.tl().markers[0].time_ms, 5_000);
    r.key(Key::Period);
    assert_eq!(r.st.timeline_cursor, 5_000.0);
}
