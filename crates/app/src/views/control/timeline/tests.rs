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

    /// Two clicks in a row, after a pause so earlier clicks do not count in.
    fn double_click(&mut self, pos: Pos2) {
        self.time += 1.0;
        self.click(pos);
        self.click(pos);
        self.frame(Vec::new());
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

#[test]
fn double_click_renames_marker_and_track_with_the_whole_name_selected() {
    let mut r = Rig::new();
    r.tl_mut().add_marker(8_000, "Old");
    r.tl_mut().tracks[0].name = "Front".into();
    r.frame(Vec::new());
    // marker: typing replaces the old name (it was selected as a whole)
    let at = r.flag(8_000);
    r.double_click(at);
    r.frame(vec![Event::Text("Chorus".into())]);
    r.key(Key::Enter);
    assert_eq!(r.names(), ["Chorus"]);
    // Esc keeps the name. The field really is open: M goes into it instead
    // of dropping a marker at the play position
    r.double_click(at);
    r.st.timeline_cursor = 1_000.0;
    r.key(Key::M);
    r.frame(vec![Event::Text("Nope".into())]);
    r.key(Key::Escape);
    assert_eq!(r.names(), ["Chorus"]);
    r.key(Key::M);
    r.key(Key::Escape);
    assert_eq!(r.tl().markers.len(), 2, "field closed: M works again");

    // track header: the same, in the field of the design system
    let (area, lanes) = r.view.geom;
    let head = pos2(area.left() + 70.0, lanes.top() + TRACK_H / 2.0);
    r.double_click(head);
    r.frame(vec![Event::Text("Back".into())]);
    r.key(Key::Enter);
    assert_eq!(r.tl().tracks[0].name, "Back");
    r.double_click(head);
    r.frame(vec![Event::Text("Nope".into())]);
    r.key(Key::Escape);
    assert_eq!(r.tl().tracks[0].name, "Back");
}

#[test]
fn context_menus_add_rename_and_delete_markers() {
    let mut r = Rig::new();
    let (area, lanes) = r.view.geom;
    // right-click on the ruler at 10 s, first entry: “Add marker here”
    let at = pos2(
        r.view.x_at(10_000.0, lanes),
        area.top() + ZOOMBAR_H + RULER_H / 2.0,
    );
    r.time += 1.0;
    r.frame(vec![Event::PointerMoved(at)]);
    r.button(at, PointerButton::Secondary, true);
    r.button(at, PointerButton::Secondary, false);
    r.frame(Vec::new());
    r.time += 1.0;
    // entries are 28 px high, below the menu's small margin
    let entry = |k: f32| at + Vec2::new(40.0, 4.0 + menu::ITEM_H * (k + 0.5));
    r.click(entry(0.0));
    r.frame(Vec::new());
    assert_eq!(r.tl().markers.len(), 1);
    let m = r.tl().markers[0].clone();
    assert!(
        (9_900..=10_100).contains(&m.time_ms),
        "at the clicked time, not at the play position: {}",
        m.time_ms
    );
    // a new marker starts right in renaming
    r.frame(vec![Event::Text("Bridge".into())]);
    r.key(Key::Enter);
    assert_eq!(r.names(), ["Bridge"]);

    // right-click on the marker, first entry: “Rename”
    let flag = r.flag(m.time_ms);
    r.time += 1.0;
    r.frame(vec![Event::PointerMoved(flag)]);
    r.button(flag, PointerButton::Secondary, true);
    r.button(flag, PointerButton::Secondary, false);
    r.frame(Vec::new());
    r.time += 1.0;
    r.click(flag + Vec2::new(40.0, 4.0 + menu::ITEM_H * 0.5));
    r.frame(Vec::new());
    r.frame(vec![Event::Text("Outro".into())]);
    r.key(Key::Enter);
    assert_eq!(r.names(), ["Outro"]);
    // the right-click selected the marker: Del removes it
    r.key(Key::Delete);
    assert!(r.tl().markers.is_empty());
    // the lane is gone again, the tracks are back where they were
    r.frame(Vec::new());
    assert_eq!(r.view.geom.1.top(), lanes.top());
}

/// What OBS reports in the tests: two scenes, one of them with sources.
fn obs_catalog(connected: bool) -> crate::obs::Catalog {
    crate::obs::Catalog {
        connected,
        scenes: vec!["Live".into(), "Video".into()],
        inputs: vec!["camera".into(), "logo".into()],
        items: [(
            "Live".to_string(),
            vec!["camera".to_string(), "logo".into()],
        )]
        .into(),
    }
}

/// Click every few pixels down a freshly drawn “Add block” menu and collect
/// what its entries answer.
fn picks_of_menu(obs: &crate::obs::Catalog) -> Vec<AddBlock> {
    let ctx = egui::Context::default();
    theme::apply(&ctx);
    let mut time = 0.0;
    let mut picks: Vec<AddBlock> = Vec::new();
    let mut frame = |events: Vec<Event>, picks: &mut Vec<AddBlock>| {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(600.0, 400.0))),
            time: Some(time),
            events,
            ..Default::default()
        };
        time += 1.0 / 60.0;
        let mut out = ctx.run_ui(input, |ui| {
            menu::begin(ui);
            if let Some(p) = add_block_menu(ui, obs) {
                if !picks.contains(&p) {
                    picks.push(p);
                }
            }
        });
        out.textures_delta.clear();
    };
    frame(Vec::new(), &mut picks);
    for y in (4..260).step_by(6) {
        let pos = pos2(60.0, y as f32);
        let button = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        frame(vec![Event::PointerMoved(pos)], &mut picks);
        frame(vec![button(true)], &mut picks);
        frame(vec![button(false)], &mut picks);
    }
    picks
}

#[test]
fn add_menu_without_obs_offers_the_settings_instead_of_empty_lists() {
    use dmxcraft_core::obs::ObsAction;
    let picks = picks_of_menu(&obs_catalog(false));
    assert_eq!(
        picks,
        [
            AddBlock::Audio,
            AddBlock::Video,
            AddBlock::ObsSettings,
            // preparing a show without OBS: an empty action, typed in later
            AddBlock::Obs(ObsAction::default()),
        ]
    );
}

#[test]
fn add_menu_with_obs_lists_scenes_and_sources_in_submenus() {
    // connected: the OBS entries are submenus (scene, source), a click on
    // their row adds nothing by itself; the settings entry is gone
    let picks = picks_of_menu(&obs_catalog(true));
    assert_eq!(picks, [AddBlock::Audio, AddBlock::Video]);
}

#[test]
fn obs_blocks_go_on_a_free_media_track_and_get_selected() {
    use dmxcraft_core::obs::ObsAction;
    let mut r = Rig::new();
    // a music block fills the only media track
    let music = ClipContent::Audio {
        path: "song.mp3".into(),
        offset_ms: 0,
        length_ms: 180_000,
        grid: None,
        segment_grids: Vec::new(),
        triggers: Vec::new(),
    };
    let mut tl = r.tl().clone();
    let media = tl.tracks.len();
    tl.add_track_of(None, TrackKind::Media);
    tl.add_clip(media, music, 0, 180_000);
    let tracks = tl.tracks.len();
    let action = ObsAction::Source {
        scene: "Live".into(),
        source: "logo".into(),
        visible: true,
    };
    // asked for a light track: the block still lands on media, beside the
    // music
    r.view.add_block(
        &mut tl,
        &mut r.st,
        AddBlock::Obs(action.clone()),
        Some(0),
        30_000,
    );
    assert_eq!(tl.tracks.len(), tracks + 1, "new media track");
    let (ti, c) = tl
        .tracks
        .iter()
        .enumerate()
        .find_map(|(i, tr)| {
            tr.clips
                .iter()
                .find(|c| matches!(c.content, ClipContent::Obs(_)))
                .map(|c| (i, c.clone()))
        })
        .unwrap();
    assert_eq!(tl.tracks[ti].kind, TrackKind::Media);
    assert_ne!(ti, media);
    assert_eq!(c.content, ClipContent::Obs(action));
    assert_eq!(c.start_ms, 30_000);
    assert_eq!(r.st.timeline_sel, [c.id].into());
    // the next one at another time shares that track
    r.view.add_block(
        &mut tl,
        &mut r.st,
        AddBlock::Obs(ObsAction::Scene("Video".into())),
        Some(media),
        60_000,
    );
    assert_eq!(tl.tracks.len(), tracks + 1);
    assert_eq!(tl.tracks[ti].clips.len(), 2);
    // with overlap allowed the clicked media track is taken as it is
    tl.allow_overlap = true;
    assert_eq!(free_media_track(&mut tl, media, 30_000, 1000), media);

    // no connection: the menu entry asks the app for the OBS settings
    assert!(!r.st.obs_settings_request);
    r.view
        .add_block(&mut tl, &mut r.st, AddBlock::ObsSettings, None, 0);
    assert!(r.st.obs_settings_request);
}

#[test]
fn toolbar_adds_leave_the_upper_light_tracks_alone() {
    use dmxcraft_core::obs::ObsAction;
    let mut r = Rig::new();
    // a new SUPER SCENE: only light tracks, the first one holds a scene
    let mut tl = r.tl().clone();
    let n = tl.tracks.len();
    assert!(n > 1 && tl.tracks.iter().all(|t| t.kind == TrackKind::Light));
    // nothing clicked yet: the empty track at the bottom becomes the media
    // track, not track 1
    assert_eq!(default_media_track(&tl), n - 1);
    r.view.add_block(
        &mut tl,
        &mut r.st,
        AddBlock::Obs(ObsAction::Scene("Live".into())),
        None,
        0,
    );
    assert_eq!(tl.tracks.len(), n);
    assert_eq!(tl.tracks[n - 1].kind, TrackKind::Media);
    assert_eq!(tl.tracks[n - 1].clips.len(), 1);
    assert!(tl.tracks[..n - 1]
        .iter()
        .all(|t| t.kind == TrackKind::Light));
    // from now on the media track is the place
    assert_eq!(default_media_track(&tl), n - 1);
    // every track in use and no media track: a new one at the end
    let mut full = r.tl().clone();
    full.tracks.truncate(1);
    assert_eq!(default_media_track(&full), 1);
}
/// Block of a file that is long enough to be in the way.
fn music(tl: &mut Timeline, track: usize) -> u32 {
    let content = ClipContent::Audio {
        path: "song.mp3".into(),
        offset_ms: 0,
        length_ms: 180_000,
        grid: None,
        segment_grids: Vec::new(),
        triggers: Vec::new(),
    };
    tl.add_clip(track, content, 0, 180_000)
}

/// A file DMXCraft finds sound in (the name decides that it is a video).
fn sound_video(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(name);
    let data = vec![0u8; 8000 * 2];
    let mut f = b"RIFF".to_vec();
    f.extend((36 + data.len() as u32).to_le_bytes());
    f.extend(b"WAVEfmt ");
    f.extend(16u32.to_le_bytes());
    for v in [1u16, 1] {
        f.extend(v.to_le_bytes());
    }
    f.extend(8000u32.to_le_bytes());
    f.extend(16000u32.to_le_bytes());
    for v in [2u16, 16] {
        f.extend(v.to_le_bytes());
    }
    f.extend(b"data");
    f.extend((data.len() as u32).to_le_bytes());
    f.extend(data);
    std::fs::write(&path, f).unwrap();
    path
}

#[test]
fn a_video_next_to_music_gets_its_own_tracks() {
    let file = sound_video("dmxcraft_beside_music.mp4");
    let path = file.to_string_lossy();
    let mut tl = Rig::new().tl().clone();
    let m = tl.tracks.len();
    tl.add_track_of(None, TrackKind::Media);
    let song = music(&mut tl, m);
    // an empty media track below is not taken either
    let spare = tl.add_track_of(None, TrackKind::Media);

    // dropped right onto the music, twice
    for _ in 0..2 {
        let before = tl.tracks.len();
        let (video, _) = add_video(&mut tl, m, 1000, &path);
        assert_eq!(tl.tracks.len(), before + 2);
        let (ti, v) = tl.clip(video).unwrap();
        assert_eq!(ti, m + 1, "below the music");
        let sound = &tl.tracks[ti + 1];
        assert_eq!((sound.kind, sound.clips.len()), (TrackKind::Media, 1));
        assert!(
            matches!(&sound.clips[0].content, ClipContent::Audio { path: p, .. } if *p == path)
        );
        assert_eq!(sound.clips[0].link, v.link);
        assert!(v.link.is_some());
        assert_eq!(sound.clips[0].start_ms, 1000);
    }
    assert_eq!(tl.clip(song).unwrap().0, m, "the music stays");
    assert_eq!(tl.tracks[m].clips.len(), 1);
    let spare = tl.tracks.iter().find(|t| t.id == spare).unwrap();
    assert!(spare.clips.is_empty());
    let _ = std::fs::remove_file(file);
}

#[test]
fn a_video_without_playable_sound_says_so() {
    let file = std::env::temp_dir().join("dmxcraft_no_sound.mp4");
    std::fs::write(&file, b"no video at all").unwrap();
    let mut r = Rig::new();
    let mut tl = r.tl().clone();
    let (video, _) = add_video(&mut tl, 1, 0, &file.to_string_lossy());
    assert_eq!(tl.clip(video).unwrap().1.link, None);
    assert!(r.st.message.is_none());
    report_missing_sound(&tl, &mut r.st, video);
    assert!(r.st.message.is_some());
    let _ = std::fs::remove_file(file);
}
