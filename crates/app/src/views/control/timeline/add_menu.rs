//! The “Add block” menu of the timeline: one menu for everything that is
//! put on a track from here – media files and what the connected OBS offers
//! (its scenes and sources as ready-made blocks). Scenes and SCENE GROUPS
//! are dragged in from the banks.

#[allow(unused_imports)]
use super::*;
use crate::obs::Catalog;
use dmxcraft_core::obs::ObsAction;

/// Length of a new OBS block (the action fires when the block is reached).
const OBS_CLIP_MS: u64 = 1000;

/// What was picked in the “Add block” menu.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum AddBlock {
    /// Audio file (system dialog).
    Audio,
    /// Video file (system dialog).
    Video,
    Obs(ObsAction),
    /// OBS is not connected: open its settings.
    ObsSettings,
}

/// The entries of the menu (the toolbar button and “Add block” in the track
/// menu show the same); returns what was picked.
pub(crate) fn add_block_menu(ui: &mut egui::Ui, obs: &Catalog) -> Option<AddBlock> {
    let mut picked = None;
    menu::title(ui, t("Media"));
    if menu::item(ui, MenuItem::new(t("Audio…")).icon(Icon::Music)) {
        picked = Some(AddBlock::Audio);
    }
    if menu::item(ui, MenuItem::new(t("Video…")).icon(Icon::Camera)) {
        picked = Some(AddBlock::Video);
    }
    menu::separator(ui);
    menu::title(ui, t("OBS"));
    if !obs.connected {
        // one entry instead of lists that would be empty; the block for
        // preparing a show without OBS stays (names are typed in its
        // properties)
        if menu::item(
            ui,
            MenuItem::new(t("OBS is not connected – settings…"))
                .icon(Icon::Settings)
                .muted(),
        ) {
            picked = Some(AddBlock::ObsSettings);
        }
        if menu::item(ui, MenuItem::new(t("OBS action")).icon(Icon::Camera)) {
            picked = Some(AddBlock::Obs(ObsAction::default()));
        }
        return picked;
    }
    menu::sub(
        ui,
        MenuItem::new(t("Switch scene"))
            .icon(Icon::Camera)
            .enabled(!obs.scenes.is_empty()),
        |ui| {
            for scene in &obs.scenes {
                if menu::item(ui, MenuItem::new(scene)) {
                    picked = Some(AddBlock::Obs(ObsAction::Scene(scene.clone())));
                }
            }
        },
    );
    let with_sources = obs.scenes_with_sources();
    for (visible, label, icon) in [
        (true, t("Show source"), Icon::Eye),
        (false, t("Hide source"), Icon::EyeOff),
    ] {
        menu::sub(
            ui,
            MenuItem::new(label)
                .icon(icon)
                .enabled(!with_sources.is_empty()),
            |ui| {
                for (scene, sources) in &with_sources {
                    menu::sub(ui, MenuItem::new(scene), |ui| {
                        for source in *sources {
                            if menu::item(ui, MenuItem::new(source)) {
                                picked = Some(AddBlock::Obs(ObsAction::Source {
                                    scene: (*scene).clone(),
                                    source: source.clone(),
                                    visible,
                                }));
                            }
                        }
                    });
                }
            },
        );
    }
    picked
}

/// Media track for a short block at `at`: the wanted track if it is free
/// there, otherwise the first media track that is, otherwise a new one –
/// so an OBS action does not land on top of the music.
pub(crate) fn free_media_track(tl: &mut Timeline, ti: usize, at: u64, dur: u64) -> usize {
    let ti = media_track(tl, ti);
    if tl.allow_overlap || !tl.overlaps(ti, at, at + dur, 0) {
        return ti;
    }
    let free = (0..tl.tracks.len())
        .find(|i| tl.tracks[*i].kind == TrackKind::Media && !tl.overlaps(*i, at, at + dur, 0));
    free.unwrap_or_else(|| {
        tl.add_track_of(None, TrackKind::Media);
        tl.tracks.len() - 1
    })
}

/// Where a media block goes when no track was clicked: the first media
/// track, otherwise an empty track at the bottom, otherwise a new one – the
/// upper light tracks stay what they are.
pub(crate) fn default_media_track(tl: &Timeline) -> usize {
    let last = tl.tracks.len().saturating_sub(1);
    tl.tracks
        .iter()
        .position(|t| t.kind == TrackKind::Media)
        .or_else(|| (tl.tracks.get(last)?.clips.is_empty() && last > 0).then_some(last))
        .unwrap_or(tl.tracks.len())
}

impl TimelineView {
    /// Put the picked block on the timeline at `at` ms: near the clicked
    /// track, without one (toolbar, nothing clicked yet) on the media tracks.
    pub(crate) fn add_block(
        &mut self,
        tl: &mut Timeline,
        st: &mut AppState,
        what: AddBlock,
        track: Option<usize>,
        at: u64,
    ) {
        let track = track.unwrap_or_else(|| default_media_track(tl));
        match what {
            AddBlock::Audio => {
                let first = !has_audio(tl);
                let track = media_track(tl, track);
                if let Some(id) = add_audio_dialog(tl, track, at) {
                    if first {
                        self.pending_grid = Some(id);
                    }
                    st.timeline_sel = [id].into();
                }
            }
            AddBlock::Video => {
                if let Some(path) = rfd::FileDialog::new()
                    .add_filter(t("Video"), &VIDEO_EXT)
                    .pick_file()
                {
                    let track = media_track(tl, track);
                    let id = add_video(tl, track, at, &path.to_string_lossy()).0;
                    report_missing_sound(tl, st, id);
                    st.timeline_sel = [id].into();
                }
            }
            AddBlock::Obs(action) => {
                let track = free_media_track(tl, track, at, OBS_CLIP_MS);
                let id = tl.add_clip(track, ClipContent::Obs(action), at, OBS_CLIP_MS);
                st.timeline_sel = [id].into();
            }
            AddBlock::ObsSettings => st.obs_settings_request = true,
        }
    }
}
