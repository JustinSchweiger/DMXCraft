//! App frame: title bar, layout of the views, dialogs, output runtime.

use crate::i18n::t;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use dmxcraft_core::{Engine, SceneId, Show};
use dmxcraft_output::{OutputKind, OutputStatus, Runtime};
use eframe::egui;

use crate::demo;
use crate::file_dialog::{self, Purpose};
use crate::fullscreen::Fullscreen;
use crate::history::{History, Snapshot};
use crate::settings::Settings;
use crate::settings_window::{SettingsCx, SettingsWindow};
use crate::state::{AppState, Mode, ProgrammerMode};
use crate::titlebar::status::{Link, LinkState};
use crate::titlebar::{self, MenuAction, TitleInfo, UpdateBadge};
use crate::ui::theme;
use crate::ui::widgets::{form, text_field, Dialog, Toggle};
use crate::updater::{InstallKind, UpdateState, Updater};
use crate::views::control::{ProgrammerView, SceneGridView, ScenePropsView, StageView};
use crate::views::setup::SetupView;
use crate::views::windows::Windows;
use crate::views::{View, ViewCtx};

/// DMX refresh rate of the output thread.
pub const OUTPUT_HZ: u32 = 50;

/// Views in CONTROL.
#[derive(Default)]
struct ControlViews {
    grid: SceneGridView,
    stage: StageView,
    programmer: ProgrammerView,
    props: ScenePropsView,
    touch: crate::views::touch::TouchView,
}

/// Dialog for locking (set a password) or unlocking.
struct LockDialog {
    set_password: bool,
    pw: String,
    pw2: String,
    /// Also lock playback (scenes, touch, mappings).
    playback: bool,
    error: Option<String>,
}

pub struct DmxCraftApp {
    /// Share of the lower area (programmer + stage) in the height, and of the
    /// programmer in its width – kept when the window changes its size in
    /// points (other screen, other scaling).
    live_split: Option<[f32; 2]>,
    /// Size (points) the split was measured in, and the screen (scaling,
    /// monitor size) it was on.
    live_area: egui::Vec2,
    live_screen: (f32, Option<egui::Vec2>),
    /// Tab before the 3D tab, and whether the 3D window was open in the last
    /// frame: moving the visualizer into its own window returns to that tab.
    mode_before_viz: Mode,
    viz_window_was: bool,
    engine: Arc<Mutex<Engine>>,
    runtime: Runtime,
    output_kind: OutputKind,
    updater: Updater,
    started: bool,
    logo: Option<egui::TextureHandle>,
    settings: Settings,
    settings_open: bool,
    settings_window: SettingsWindow,
    about_open: bool,
    /// Changelog dialog: for the available update or of this version.
    changes_open: Option<Changes>,
    /// It was already shown in the last frame.
    changes_shown: bool,
    /// Version chosen in it.
    changes_version: usize,
    /// Open system dialog (Open / Save as).
    file_dialog: Option<file_dialog::Pending>,
    /// Open system dialog of “Export patch list”.
    patch_export: Option<crate::patch_export::Pending>,
    /// “Import scenes” dialog (File menu).
    scene_import: crate::scene_import::SceneImport,
    lock_dialog: Option<LockDialog>,
    /// Hash of the lock password – kept in memory only, forgotten after unlocking.
    lock_hash: Option<String>,
    state: AppState,
    control: ControlViews,
    setup: SetupView,
    sound: crate::views::sound::SoundView,
    windows: Windows,
    history: History,
    /// MCP server for AI assistants.
    mcp: crate::mcp::McpLink,
    remote: crate::remote::RemoteLink,
    mapper: crate::mapping::Mapper,
    /// Stream Decks showing the Stream Deck pages.
    decks: crate::stream_deck::Decks,
    /// OSC input, tempo and timecode sync.
    sync: crate::sync::Sync,
    /// Discord Rich Presence.
    discord: crate::discord::Discord,
    /// 3D visualizer.
    viz: crate::viz::VizView,
    /// Profile Builder (separate window).
    builder: crate::views::profile_builder::ProfileBuilder,
    fullscreen: Fullscreen,
    /// Window minimized or covered.
    hidden: bool,
    /// Keeps the layout meanwhile.
    steady: crate::steady::Steady,
    /// Toggle fullscreen in the next frame.
    toggle_fullscreen: bool,
    /// Last detected DMX interfaces (for the settings).
    usb_ports: Vec<dmxcraft_output::DmxDevice>,
    /// State of the show at the last load/save (for “unsaved”).
    saved_show: Show,
    /// Question “Save before closing?” open.
    close_dialog: bool,
    /// Close after saving successfully.
    close_after_save: bool,
    /// Allow closing without asking again.
    allow_close: bool,
    /// Close in the next frame.
    request_close: bool,
    /// Auto-save and crash recovery.
    autosave: crate::autosave::AutoSave,
    /// Auto-save running in the background: (saved show, result).
    autosave_job: Option<std::sync::mpsc::Receiver<(Show, Result<(), String>)>>,
    /// Recovery copy found at startup (question “Restore?” open).
    recovery: Option<crate::autosave::RecoveryInfo>,
}

/// Fill in missing data of the fixture types (library and custom profiles).
fn fill_types(s: &mut Show) {
    let own: Vec<dmxcraft_core::FixtureType> = crate::profiles::load_user()
        .into_iter()
        .flat_map(|u| u.types)
        .collect();
    dmxcraft_ofl::fill_details(s, &own);
    s.sync_heads();
}

impl DmxCraftApp {
    pub fn new(show_path: Option<String>, settings: Settings) -> Self {
        let mut message = None;
        let show = match &show_path {
            Some(p) => match Show::load(p) {
                Ok(mut s) => {
                    demo::ensure_builtin_types(&mut s);
                    fill_types(&mut s);
                    message = Some((tr!("Show “{v}” loaded", v = s.name), false));
                    s
                }
                Err(e) => {
                    message = Some((format!("{p}: {e} – demo show loaded"), true));
                    demo::demo_show()
                }
            },
            None => demo::demo_show(),
        };
        let saved_show = show.clone();
        let autosave = crate::autosave::AutoSave::start();
        let mut engine = Engine::new(show);
        // random jumps and step orders differ from start to start
        engine.seed_random(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_nanos() as u64),
        );
        let engine = Arc::new(Mutex::new(engine));
        crate::sync::start_chaser(engine.clone());
        crate::sync::feedback::start(engine.clone());
        let output_kind = settings.output_kind();
        let runtime = Runtime::start(
            engine.clone(),
            output_kind.create(&settings.output_config()),
            OUTPUT_HZ,
        );
        crate::crash::arm(engine.clone(), autosave.recovery_files());
        let mut state = AppState::new(show_path.unwrap_or_default());
        state.message = message;
        if let Some(msg) = crate::crash::take_last_crash() {
            let log = crate::crash::log_file()
                .map(|p| p.display().to_string())
                .unwrap_or_default();
            state.error(tr!(
                "DMXCraft was ended by an error ({msg}). Details: {log}",
                msg = msg,
                log = log
            ));
        }
        state.props_hidden = settings.hide_scene_props;
        state.programmer_hidden = settings.hide_programmer;
        state.subgroups_hidden = settings.hide_subgroups;
        state.stage_room = settings.stage_room;
        if settings.start_touch {
            state.mode = Mode::Touch;
        }
        Self {
            engine,
            runtime,
            output_kind,
            updater: Updater::default(),
            started: false,
            logo: None,
            settings,
            settings_open: false,
            settings_window: SettingsWindow::default(),
            about_open: false,
            changes_open: None,
            changes_shown: false,
            changes_version: 0,
            live_split: None,
            live_area: egui::Vec2::ZERO,
            live_screen: (0.0, None),
            mode_before_viz: Mode::Control,
            viz_window_was: false,
            file_dialog: None,
            patch_export: None,
            scene_import: Default::default(),
            lock_dialog: None,
            lock_hash: None,
            state,
            control: ControlViews::default(),
            setup: SetupView::default(),
            sound: Default::default(),
            windows: Windows::default(),
            history: History::default(),
            mcp: crate::mcp::McpLink::default(),
            remote: crate::remote::RemoteLink::default(),
            mapper: crate::mapping::Mapper::default(),
            decks: Default::default(),
            sync: crate::sync::Sync::default(),
            discord: crate::discord::Discord::default(),
            viz: crate::viz::VizView::default(),
            builder: Default::default(),
            usb_ports: Vec::new(),
            fullscreen: Fullscreen::default(),
            hidden: false,
            steady: Default::default(),
            toggle_fullscreen: false,
            saved_show,
            close_dialog: false,
            close_after_save: false,
            allow_close: false,
            request_close: false,
            recovery: autosave.pending(),
            autosave,
            autosave_job: None,
        }
    }

    /// Displayed name: the file name of the show (without extension), otherwise
    /// the name of the unsaved show.
    fn display_name(&self, e: &Engine) -> String {
        std::path::Path::new(&self.state.show_path)
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| e.show().name.clone())
    }

    /// Unsaved changes to the show?
    fn dirty(&self) -> bool {
        *Self::lock(&self.engine).show() != self.saved_show
    }

    /// Remember the current state as saved.
    /// Does the picture change by itself (redraw smoothly)?
    fn animating(&self) -> bool {
        Self::lock(&self.engine).is_moving()
            || self.state.sound.any_running()
            || self.state.mode == Mode::Visualizer
            || self.state.viz_window
    }

    fn mark_saved(&mut self) {
        let show = Self::lock(&self.engine).show().clone();
        self.mark_saved_as(show);
    }

    /// Saved state = `show` (the copy that was written).
    fn mark_saved_as(&mut self, show: Show) {
        self.saved_show = show;
        // saved, loaded or new: nothing left to recover
        self.autosave.clear();
    }

    fn lock(engine: &Arc<Mutex<Engine>>) -> MutexGuard<'_, Engine> {
        // A poisoned mutex means: the output thread crashed.
        // The data is still consistent enough to keep working.
        engine.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Restart the output with the current settings (e.g. after the cable
    /// assignment changed).
    fn restart_output(&mut self) {
        self.output_kind = self.settings.output_kind();
        self.settings.output = self.output_kind.key().into();
        self.runtime.stop();
        self.runtime = Runtime::start(
            self.engine.clone(),
            self.output_kind.create(&self.settings.output_config()),
            OUTPUT_HZ,
        );
    }

    fn save_settings(&mut self) {
        if let Err(e) = self.settings.save() {
            self.state.error(tr!("Settings not saved: {e}", e = e));
        }
    }

    fn open_show(&mut self, path: &str) {
        match Show::load(path) {
            Ok(mut s) => {
                demo::ensure_builtin_types(&mut s);
                fill_types(&mut s);
                let name = s.name.clone();
                Self::lock(&self.engine).replace_show(s);
                self.history.reset(&Snapshot::of(&Self::lock(&self.engine)));
                self.mark_saved();
                self.state.reset_for_new_show();
                self.state.show_path = path.to_string();
                self.state.info(tr!("Show “{name}” loaded", name = name));
                self.settings.remember(path);
                self.save_settings();
            }
            Err(err) => self.state.error(format!("{path}: {err}")),
        }
    }

    /// Recovery copy and auto-save (called every frame, the intervals are
    /// checked inside).
    fn autosave_tick(&mut self) {
        // do not overwrite the copy before the question about it is answered
        if self.recovery.is_some() {
            return;
        }
        let dirty = self.dirty();
        let path = self.state.show_path.clone();
        crate::crash::update(dirty, &path);
        self.autosave
            .recovery_tick(Self::lock(&self.engine).show(), dirty, &path);
        let has_path = !path.trim().is_empty();
        // result of a finished background auto-save
        if let Some(rx) = &self.autosave_job {
            match rx.try_recv() {
                Ok((show, Ok(()))) => {
                    self.autosave_job = None;
                    // only what was written counts as saved (later edits stay
                    // unsaved)
                    self.mark_saved_as(show);
                    self.state.info(t("Show saved automatically"));
                }
                Ok((_, Err(err))) => {
                    self.autosave_job = None;
                    self.state.error(tr!("Auto-save failed: {e}", e = err));
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => return,
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.autosave_job = None,
            }
        }
        if self
            .autosave
            .autosave_due(self.settings.autosave_minutes, dirty, has_path)
        {
            // copy under the lock (fast), write without it: the light keeps
            // running while a large show is written
            let show = Self::lock(&self.engine).show().clone();
            let (tx, rx) = std::sync::mpsc::channel();
            self.autosave_job = Some(rx);
            std::thread::spawn(move || {
                let result = show.save(&path).map_err(|e| e.to_string());
                let _ = tx.send((show, result));
            });
        }
    }

    /// Load the recovery copy; it counts as unsaved against its file.
    fn restore_recovery(&mut self, info: &crate::autosave::RecoveryInfo) {
        let Some(mut s) = self.autosave.load() else {
            self.state.error(t("The recovery copy could not be read"));
            return;
        };
        demo::ensure_builtin_types(&mut s);
        fill_types(&mut s);
        Self::lock(&self.engine).replace_show(s);
        self.history.reset(&Snapshot::of(&Self::lock(&self.engine)));
        self.state.reset_for_new_show();
        self.state.show_path = info.path.clone();
        // compared against the file on disk, so the title shows “*”
        self.saved_show = (!info.path.is_empty())
            .then(|| Show::load(&info.path).ok())
            .flatten()
            .unwrap_or_else(demo::empty_show);
        self.state.info(t("Unsaved changes restored"));
    }

    fn save_show(&mut self, path: &str) {
        // Name of the show = file name
        if let Some(stem) = std::path::Path::new(path).file_stem() {
            Self::lock(&self.engine).show_mut().name = stem.to_string_lossy().into_owned();
        }
        // copy under the lock, write without it (the output keeps running)
        let show = Self::lock(&self.engine).show().clone();
        let result = show.save(path);
        match result {
            Ok(()) => {
                self.mark_saved_as(show);
                self.state.show_path = path.to_string();
                self.state.info(tr!("Saved: {path}", path = path));
                self.settings.remember(path);
                self.save_settings();
                if std::mem::take(&mut self.close_after_save) {
                    self.allow_close = true;
                    self.request_close = true;
                }
            }
            Err(err) => {
                self.close_after_save = false;
                self.state.error(err.to_string());
            }
        }
    }

    fn start_file_dialog(&mut self, ctx: &egui::Context, purpose: Purpose) {
        // Only one dialog at a time
        if self.file_dialog.is_none() {
            self.file_dialog = Some(file_dialog::Pending::start(
                purpose,
                &self.state.show_path,
                ctx,
            ));
        }
    }

    fn apply_menu(&mut self, ctx: &egui::Context, action: MenuAction) {
        match action {
            MenuAction::NewShow => {
                Self::lock(&self.engine).replace_show(demo::empty_show());
                self.history.reset(&Snapshot::of(&Self::lock(&self.engine)));
                self.mark_saved();
                self.state.reset_for_new_show();
                // new file: the first save asks for the location
                self.state.show_path.clear();
                self.state.info(t("New, empty show"));
            }
            MenuAction::OpenShow => self.start_file_dialog(ctx, Purpose::OpenShow),
            MenuAction::SaveShow => {
                let p = self.state.show_path.clone();
                if p.trim().is_empty() {
                    self.start_file_dialog(ctx, Purpose::SaveShowAs);
                } else {
                    self.save_show(&p);
                }
            }
            MenuAction::SaveShowAs => self.start_file_dialog(ctx, Purpose::SaveShowAs),
            MenuAction::ExportPatchList(variant) => {
                let (name, empty) = {
                    let e = Self::lock(&self.engine);
                    (self.display_name(&e), e.show().fixtures.is_empty())
                };
                if empty {
                    self.state
                        .error(t("Nothing to export – no fixtures patched"));
                } else if self.patch_export.is_none() {
                    self.patch_export = Some(crate::patch_export::Pending::start(
                        variant,
                        &self.state.show_path,
                        &name,
                        ctx,
                    ));
                }
            }
            MenuAction::ImportScenes if self.state.locked => {}
            MenuAction::ImportScenes => self.start_file_dialog(ctx, Purpose::ImportScenes),
            MenuAction::OpenRecent(path) => {
                if std::path::Path::new(&path).exists() {
                    self.open_show(&path);
                } else {
                    self.settings.recent.retain(|p| *p != path);
                    self.save_settings();
                    self.state.error(tr!("Not found: {path}", path = path));
                }
            }
            MenuAction::Undo | MenuAction::Redo => {
                let mut e = Self::lock(&self.engine);
                let current = Snapshot::of(&e);
                let restored = if action == MenuAction::Undo {
                    self.history.undo(&current)
                } else {
                    self.history.redo(&current)
                };
                match restored {
                    Some(snap) => {
                        snap.restore(&mut e);
                        // Reload the edit values from the restored scene
                        self.state.edit_reload = true;
                        self.state
                            .selected
                            .retain(|id| e.show().fixture(*id).is_some());
                    }
                    None => {
                        drop(e);
                        self.state.info(t("Nothing to undo"));
                    }
                }
            }
            MenuAction::ShowTab(m, visible) => {
                if self.settings.set_tab_visible(m, visible) {
                    self.save_settings();
                    if visible {
                        self.state.mode = m;
                    }
                }
            }
            MenuAction::Visualizer if self.state.locked => {}
            MenuAction::ProfileBuilder if self.state.locked => {}
            MenuAction::Visualizer => {
                if self.settings.tab_visible(Mode::Visualizer) && !self.state.viz_window {
                    self.state.mode = Mode::Visualizer;
                } else {
                    self.state.viz_window = !self.state.viz_window;
                }
            }
            MenuAction::ProfileBuilder => {
                self.state.builder = Some(crate::views::profile_builder::BuilderRequest::Open);
            }
            MenuAction::DmxLevels => {
                self.state.mode = Mode::Setup;
                self.state.show_dmx_levels = true;
            }
            MenuAction::Quit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            MenuAction::ToggleFullscreen => self.toggle_fullscreen = true,
            MenuAction::Zoom(d) => {
                let z = if d == 0.0 {
                    1.0
                } else {
                    (ctx.zoom_factor() + d).clamp(0.6, 2.0)
                };
                ctx.set_zoom_factor(z);
                self.settings.ui_scale = z;
                self.save_settings();
            }
            MenuAction::ToggleBlackout => {
                let mut e = Self::lock(&self.engine);
                let bo = e.blackout();
                e.set_blackout(!bo);
            }
            MenuAction::Settings => {
                self.usb_ports = dmxcraft_output::list_devices();
                self.settings_open = true;
            }
            MenuAction::CheckUpdates => self.updater.check(ctx.clone(), true),
            MenuAction::About => self.about_open = true,
            MenuAction::ShowUpdate => self.changes_open = Some(Changes::Update),
            MenuAction::WhatsNew => self.changes_open = Some(Changes::Installed),
            MenuAction::Mapping(kind) => {
                let st = &mut self.state;
                st.mapping = if st.mapping == Some(kind) {
                    None
                } else {
                    Some(kind)
                };
                st.map_sel = None;
                st.map_learn = false;
            }
            MenuAction::AudioMaster(v) => self.state.audio.set_master(v),
            MenuAction::AudioMute => self.state.audio.mute = !self.state.audio.mute,
            MenuAction::MissingAudio => self.state.missing.open = true,
            MenuAction::SettingsTab(tab) => {
                self.usb_ports = dmxcraft_output::list_devices();
                self.settings_window.tab = tab;
                self.settings_open = true;
            }
            MenuAction::AudioFade => {
                let e = Self::lock(&self.engine);
                self.state.audio.start_fade(&e);
            }
            MenuAction::ToggleLock => {
                if self.state.locked {
                    self.lock_dialog = Some(LockDialog {
                        set_password: false,
                        pw: String::new(),
                        pw2: String::new(),
                        playback: false,
                        error: None,
                    });
                } else {
                    self.lock_dialog = Some(LockDialog {
                        set_password: true,
                        pw: String::new(),
                        pw2: String::new(),
                        playback: self.settings.lock_playback,
                        error: None,
                    });
                }
            }
        }
    }

    fn lock_ui(&mut self) {
        self.state.locked = true;
        self.state.mode = Mode::Control;
        self.state.zones_open = false;
        self.settings_open = false;
        self.state.info(t("Interface locked"));
    }

    fn unlock_ui(&mut self) {
        self.state.locked = false;
        self.state.lock_playback = false;
        // The password is only valid for one lock – set a new one next time.
        self.lock_hash = None;
        self.state.info(t("Interface unlocked"));
    }

    fn lock_window(&mut self, ctx: &egui::Context) {
        let Some(mut d) = self.lock_dialog.take() else {
            return;
        };
        let mut open = true;
        let title = if d.set_password {
            t("Lock interface")
        } else {
            t("Unlock interface")
        };
        let action = if d.set_password {
            t("Lock")
        } else {
            t("Unlock")
        };
        let res = Dialog::new(title)
            .id("lock")
            .width(340.0)
            .cancel(t("Cancel"))
            .primary(action)
            .show(ctx, &mut open, |ui, first| {
                form(ui, "lock_form", |f| {
                    let r = f.row(t("Password"), |ui| {
                        ui.add(
                            text_field(&mut d.pw)
                                .password(true)
                                .desired_width(f32::INFINITY),
                        )
                    });
                    if first {
                        r.request_focus();
                    }
                    if d.set_password {
                        f.row(t("Repeat"), |ui| {
                            ui.add(
                                text_field(&mut d.pw2)
                                    .password(true)
                                    .desired_width(f32::INFINITY),
                            )
                        });
                        f.row("", |ui| {
                            ui.add(Toggle::new(&mut d.playback, t("Also lock playback")))
                                .on_hover_text(t(
                                    "Scenes, touch view, web remote and keyboard/MIDI mappings do nothing while locked",
                                ))
                        });
                    }
                    if let Some(e) = &d.error {
                        f.note(|ui| {
                            ui.label(egui::RichText::new(e).color(theme::DANGER));
                        });
                    }
                });
            });
        let confirm = res.clicked(1);
        if confirm {
            if d.set_password {
                if d.pw.chars().count() < 4 {
                    d.error = Some(t("At least 4 characters").into());
                } else if d.pw != d.pw2 {
                    d.error = Some(t("Passwords do not match").into());
                } else {
                    self.lock_hash = Some(crate::lock::hash_password(&d.pw));
                    self.state.lock_playback = d.playback;
                    if self.settings.lock_playback != d.playback {
                        self.settings.lock_playback = d.playback;
                        self.save_settings();
                    }
                    self.lock_ui();
                    return;
                }
            } else if crate::lock::unlocks(self.lock_hash.as_deref(), &d.pw) {
                self.unlock_ui();
                return;
            } else {
                d.error = Some(t("Wrong password").into());
                d.pw.clear();
            }
        }
        if open {
            self.lock_dialog = Some(d);
        }
    }

    fn shortcuts(&mut self, ctx: &egui::Context) -> Vec<MenuAction> {
        use egui::{Key, Modifiers};
        let typing = ctx.memory(|m| m.focused().is_some());
        let free = !self.state.locked;
        let cmd = Modifiers::COMMAND;
        let cmd_shift = Modifiers::COMMAND | Modifiers::SHIFT;
        // Ctrl+D duplicates in the patch or in the timeline, otherwise DMX values
        let duplicate = (self.state.mode == Mode::Setup && !self.state.selected.is_empty())
            || (self.state.focus == crate::state::Focus::Timeline
                && !self.state.timeline_sel.is_empty());
        ctx.input_mut(|i| {
            let mut out = Vec::new();
            let mut key =
                |i: &mut egui::InputState, m: Modifiers, k: Key, ok: bool, a: MenuAction| {
                    if ok && i.consume_key(m, k) {
                        out.push(a);
                    }
                };
            // Shift variants first, otherwise Ctrl+S takes over
            key(i, cmd_shift, Key::S, free, MenuAction::SaveShowAs);
            key(i, cmd_shift, Key::Z, free && !typing, MenuAction::Redo);
            key(i, cmd, Key::N, free, MenuAction::NewShow);
            key(i, cmd, Key::O, free, MenuAction::OpenShow);
            key(i, cmd, Key::S, true, MenuAction::SaveShow);
            key(i, cmd, Key::Z, free && !typing, MenuAction::Undo);
            key(i, cmd, Key::Y, free && !typing, MenuAction::Redo);
            key(i, cmd, Key::L, true, MenuAction::ToggleLock);
            key(i, cmd, Key::Comma, free, MenuAction::Settings);
            key(i, cmd, Key::D, free && !duplicate, MenuAction::DmxLevels);
            key(i, cmd, Key::Plus, true, MenuAction::Zoom(0.1));
            key(i, cmd, Key::Equals, true, MenuAction::Zoom(0.1));
            key(i, cmd, Key::Minus, true, MenuAction::Zoom(-0.1));
            key(i, cmd, Key::Num0, true, MenuAction::Zoom(0.0));
            key(
                i,
                Modifiers::NONE,
                Key::F11,
                true,
                MenuAction::ToggleFullscreen,
            );
            key(
                i,
                Modifiers::NONE,
                Key::B,
                !typing,
                MenuAction::ToggleBlackout,
            );
            out
        })
    }

    fn title_info(&self) -> (String, f32, (String, egui::Color32), bool) {
        let e = Self::lock(&self.engine);
        let (fps, status) = match self.runtime.status() {
            OutputStatus::Running {
                fps, note: None, ..
            } => (fps, (t("Output active").to_string(), theme::OK)),
            OutputStatus::Running {
                fps, note: Some(n), ..
            } => (fps, (tr!("Output active, but: {n}", n = n), theme::WARN)),
            OutputStatus::Connecting => (0.0, (t("Output connecting").into(), theme::WARN)),
            OutputStatus::Error(msg) => (
                0.0,
                (tr!("Output: error – {msg}", msg = msg), theme::DANGER),
            ),
            OutputStatus::Stopped => (0.0, (t("Output stopped").into(), theme::text_dim())),
        };
        (self.display_name(&e), fps, status, e.blackout())
    }

    /// Features in use and how they are doing (status spot of the title
    /// bar). What is switched off is left out.
    fn links(&self) -> Vec<Link> {
        use crate::settings_window::Tab;
        use dmxcraft_output::streamdeck::DeckState;
        use LinkState::{Idle, Ok, Problem};
        let mut out = Vec::new();
        let connected = || t("Connected").to_string();
        let (obs, deck_pages) = {
            let e = Self::lock(&self.engine);
            let show = e.show();
            let pages = show.touch.pages.iter().any(|p| p.deck.is_some());
            (show.obs.enabled, pages)
        };
        if obs {
            let (text, state) = match self.state.obs.status() {
                crate::obs::Status::Connected => (connected(), Ok),
                crate::obs::Status::Failed(e) if !e.is_empty() => (e, Problem),
                _ => (t("not reachable").to_string(), Problem),
            };
            out.push(Link::new("OBS", text, state, Tab::Obs));
        }
        for d in &self.state.decks {
            let (text, state) = match &d.info.state {
                DeckState::Connected => (connected(), Ok),
                DeckState::Error(e) => (e.clone(), Problem),
                DeckState::Found if deck_pages => (t("Connecting …").to_string(), Idle),
                DeckState::Found => (t("not used").to_string(), Idle),
            };
            out.push(Link::new(d.info.model.name, text, state, Tab::StreamDeck));
        }
        let midi = &self.mapper.midi.input_names;
        for name in midi {
            out.push(Link::new(name.clone(), connected(), Ok, Tab::Midi));
        }
        for d in &self.settings.midi_devices {
            if !midi.contains(&d.input) {
                let text = t("Not connected");
                out.push(Link::new(d.input.clone(), text, Idle, Tab::Midi));
            }
        }
        match &self.remote.status {
            crate::remote::RemoteStatus::Off => {}
            crate::remote::RemoteStatus::Running(_) => {
                let text = match self.remote.clients {
                    0 => t("no device").to_string(),
                    1 => t("1 device").to_string(),
                    n => tr!("{n} devices", n = n),
                };
                out.push(Link::new(t("Touch remote"), text, Ok, Tab::Remote));
            }
            crate::remote::RemoteStatus::Error(e) => {
                out.push(Link::new(
                    t("Touch remote"),
                    e.clone(),
                    Problem,
                    Tab::Remote,
                ));
            }
        }
        for (name, status) in [
            ("OSC", &self.sync.osc_status),
            (t("Art-Net timecode"), &self.sync.artnet_status),
            ("Ableton Link", &self.sync.link_status),
        ] {
            let (text, state) = match status {
                crate::sync::ListenStatus::Off => continue,
                crate::sync::ListenStatus::Listening(_) => (t("ready").to_string(), Ok),
                crate::sync::ListenStatus::Error(e) => (e.clone(), Problem),
            };
            out.push(Link::new(name, text, state, Tab::Sync));
        }
        match &self.mcp.status {
            crate::mcp::McpStatus::Off => {}
            crate::mcp::McpStatus::Running(_) => {
                out.push(Link::new(t("AI assistant (MCP)"), t("ready"), Ok, Tab::Ai));
            }
            crate::mcp::McpStatus::Error(e) => {
                out.push(Link::new(
                    t("AI assistant (MCP)"),
                    e.clone(),
                    Problem,
                    Tab::Ai,
                ));
            }
        }
        {
            use crate::discord::Status;
            let (text, state) = match self.discord.status() {
                Status::Off => return out,
                Status::Connected(_) => (connected(), Ok),
                Status::Connecting => (t("Connecting …").to_string(), Idle),
                Status::NotRunning => (t("not running").to_string(), Idle),
                Status::Error(e) => (e, Idle),
            };
            out.push(Link::new("Discord", text, state, Tab::Discord));
        }
        out
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        // Result of a system dialog
        if let Some((purpose, result)) = self.file_dialog.as_ref().and_then(|d| d.poll()) {
            self.file_dialog = None;
            match result {
                Some(path) => {
                    let path = path.to_string_lossy().into_owned();
                    match purpose {
                        Purpose::OpenShow => self.open_show(&path),
                        Purpose::SaveShowAs => self.save_show(&path),
                        Purpose::ImportScenes => {
                            let e = Self::lock(&self.engine);
                            self.scene_import.open(&path, &e, &mut self.state);
                        }
                    }
                }
                // Saving cancelled: do not close
                None => self.close_after_save = false,
            }
        }
        // Patch list: file chosen
        if let Some((variant, result)) = self.patch_export.as_ref().and_then(|d| d.poll()) {
            self.patch_export = None;
            if let Some(path) = result {
                // copy under the lock, draw and write without it
                let (show, name) = {
                    let e = Self::lock(&self.engine);
                    (e.show().clone(), self.display_name(&e))
                };
                match crate::patch_export::export(&show, &name, variant, &path) {
                    Ok(()) => self
                        .state
                        .info(tr!("Exported: {path}", path = path.display())),
                    Err(e) => self.state.error(tr!("Patch list not exported: {e}", e = e)),
                }
            }
        }
        self.scene_import
            .show(ctx, &mut Self::lock(&self.engine), &mut self.state);

        // Before closing: unsaved changes?
        if self.close_dialog {
            let mut open = true;
            let name = {
                let e = Self::lock(&self.engine);
                self.display_name(&e)
            };
            let res = Dialog::new(t("Unsaved changes"))
                .id("close_unsaved")
                .width(380.0)
                .cancel(t("Cancel"))
                .secondary(t("Don't save"))
                .primary(t("Save"))
                .show(ctx, &mut open, |ui, _| {
                    ui.label(tr!(
                        "Do you want to save the changes to “{name}” before closing?",
                        name = name
                    ));
                });
            if res.clicked(1) {
                open = false;
                self.allow_close = true;
                self.request_close = true;
            } else if res.clicked(2) {
                open = false;
                self.close_after_save = true;
                let p = self.state.show_path.clone();
                if p.trim().is_empty() {
                    self.start_file_dialog(ctx, Purpose::SaveShowAs);
                } else {
                    self.save_show(&p);
                }
            }
            self.close_dialog = open;
        }

        // After a crash: restore the unsaved changes?
        if let Some(info) = self.recovery.clone() {
            let mut open = true;
            let res = Dialog::new(t("Restore unsaved changes?"))
                .id("recovery")
                .keep_on_escape()
                .width(420.0)
                .secondary(t("Discard"))
                .primary(t("Restore"))
                .show(ctx, &mut open, |ui, _| {
                    ui.label(t("DMXCraft was not closed properly last time."));
                    ui.add_space(theme::SP_S);
                    let name = if info.path.is_empty() {
                        info.name.clone()
                    } else {
                        info.path.clone()
                    };
                    ui.label(match info.minutes_ago() {
                        0 => tr!(
                            "Unsaved changes to “{name}” from just now can be restored.",
                            name = name
                        ),
                        n => tr!(
                            "Unsaved changes to “{name}” from {n} min ago can be restored.",
                            name = name,
                            n = n
                        ),
                    });
                });
            if res.clicked(0) {
                self.autosave.clear();
            } else if res.clicked(1) {
                self.restore_recovery(&info);
            } else if !open {
                // closed without a choice: keep the copy aside, do not lose it
                if let Some(p) = self.autosave.keep_aside() {
                    self.state
                        .info(tr!("Recovery copy kept: {path}", path = p.display()));
                }
            }
            if !open || res.clicked.is_some() {
                self.recovery = None;
            }
        }

        // Settings
        if self.settings_open {
            let mut open = true;
            let mut e = Self::lock(&self.engine);
            let ch = self.settings_window.show(
                ctx,
                &mut open,
                SettingsCx {
                    settings: &mut self.settings,
                    engine: &mut e,
                    usb_ports: &mut self.usb_ports,
                    show_path: &self.state.show_path,
                    mcp: &self.mcp.status,
                    remote: &self.remote,
                    midi_inputs: &self.mapper.midi.input_names,
                    midi_outputs: &self.mapper.midi.output_names,
                    decks: &self.state.decks,
                    obs: &self.state.obs,
                    sync: &self.sync,
                    discord: &self.discord,
                },
            );
            drop(e);
            if ch.mcp_retry {
                self.mcp.retry();
            }
            if ch.sync_retry {
                self.sync.retry();
            }
            if ch.remote_retry {
                self.remote.retry();
            }
            if let Some((out, model)) = ch.midi_clear {
                self.mapper.clear_now(&out, model);
            }
            if let Some(z) = ch.zoom {
                ctx.set_zoom_factor(z);
            }
            if ch.theme {
                theme::apply(ctx);
            }
            if ch.restart_output {
                self.restart_output();
            }
            if ch.save || !open {
                self.save_settings();
            }
            self.settings_open = open;
        }

        // About
        if self.about_open {
            let mut open = true;
            let logo = self.logo.clone();
            Dialog::new(t("About DMXCraft"))
                .id("about")
                .width(340.0)
                .cancel(t("Close"))
                .show(ctx, &mut open, |ui, _| {
                    ui.vertical_centered(|ui| {
                        if let Some(tex) = &logo {
                            ui.add(egui::Image::new(egui::load::SizedTexture::new(
                                tex.id(),
                                [72.0, 72.0],
                            )));
                            ui.add_space(theme::SP_S);
                        }
                        ui.label(
                            egui::RichText::new(format!("DMXCraft {}", Updater::current_version()))
                                .font(theme::heading_font())
                                .size(theme::FS_TITLE),
                        );
                        ui.add_space(theme::SP_XS);
                        ui.label(
                            egui::RichText::new(t(
                                "DMX lighting control for Linux, Windows and macOS.",
                            ))
                            .color(theme::text_dim()),
                        );
                        ui.add_space(theme::SP_S);
                        ui.label(
                            egui::RichText::new("© 2026 Justin Schweiger").color(theme::text_dim()),
                        );
                        ui.label(
                            egui::RichText::new(t("License: GPL-3.0, without any warranty"))
                                .color(theme::text_dim()),
                        );
                        ui.label(
                            egui::RichText::new(t(
                                "Fixture data: Open Fixture Library (MIT), QLC+ (Apache 2.0)",
                            ))
                            .color(theme::text_dim()),
                        );
                        ui.add_space(theme::SP_S);
                        ui.hyperlink_to(
                            "github.com/JustinSchweiger/DMXCraft",
                            "https://github.com/JustinSchweiger/DMXCraft",
                        );
                    });
                });
            self.about_open = open;
        }

        self.changes_dialog(ctx);
    }

    /// What changed: before installing an update (with the install button)
    /// or for the installed version (Help → “What's new”).
    fn changes_dialog(&mut self, ctx: &egui::Context) {
        let Some(kind) = self.changes_open else {
            self.changes_shown = false;
            return;
        };
        let release = match (kind, self.updater.state()) {
            (Changes::Update, UpdateState::Available(r)) => Some(r),
            // installed meanwhile, or the check ran again: nothing to offer
            (Changes::Update, _) => {
                self.changes_open = None;
                return;
            }
            (Changes::Installed, _) => None,
        };
        let installed;
        let (title, sections, page) = match &release {
            Some(r) => (
                tr!("Update to v{v}", v = r.version),
                r.notes.as_slice(),
                r.url.clone(),
            ),
            None => {
                installed = crate::changelog::installed();
                (
                    t("What's new").to_string(),
                    installed.as_slice(),
                    format!("{REPO_URL}/releases"),
                )
            }
        };
        let mut open = true;
        // large, the entries are long; smaller on small screens
        let room = ctx.content_rect().size() - egui::vec2(100.0, 180.0);
        let size = egui::vec2(980.0, 600.0)
            .min(room)
            .max(egui::vec2(360.0, 200.0));
        let mut dialog = Dialog::new(&title)
            .id("changes")
            .width(size.x)
            .height(size.y)
            .flush();
        dialog = match &release {
            Some(r) if r.install == InstallKind::Browser => {
                dialog.cancel(t("Later")).primary(t("Open download page"))
            }
            Some(_) => dialog.cancel(t("Later")).primary(t("Install")),
            None => dialog.cancel(t("Close")),
        };
        // always open at the newest version, not where it was scrolled last
        let opened = !std::mem::replace(&mut self.changes_shown, true);
        let selected = &mut self.changes_version;
        let result = dialog.show(ctx, &mut open, |ui, _| {
            crate::changelog::browser(ui, size, sections, selected, opened, |ui| {
                ui.hyperlink_to(t("All releases on GitHub"), &page);
            });
        });
        if result.clicked(1) {
            self.updater.install(ctx.clone());
            open = false;
        }
        if !open {
            self.changes_open = None;
        }
    }
}

/// Which changelog the dialog shows.
#[derive(Clone, Copy, PartialEq)]
enum Changes {
    /// What the available update brings.
    Update,
    /// What the installed version brought.
    Installed,
}

const REPO_URL: &str = "https://github.com/JustinSchweiger/DMXCraft";

/// Size of the window at the first start.
pub const WINDOW_SIZE: [f32; 2] = [1440.0, 900.0];

/// A window that opens with the size of a minimized one (remembered when the
/// program was closed while minimized) gets a usable size again. By hand it
/// cannot be made that small.
fn repair_window_size(ctx: &egui::Context) {
    let broken = ctx.input(|i| {
        let v = i.viewport();
        v.visible() != Some(false)
            && v.inner_rect
                .is_some_and(|r| r.width() < 300.0 && r.height() < 120.0)
    });
    if broken {
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(WINDOW_SIZE.into()));
    }
}

impl eframe::App for DmxCraftApp {
    /// Closed normally: no recovery copy needed (the changes were saved or
    /// deliberately discarded).
    fn on_exit(&mut self) {
        self.autosave.clear();
    }

    /// Minimized or covered, the window is normally not run at all. MIDI,
    /// Stream Deck, remote, OSC, sound and timeline are evaluated in
    /// [`Self::ui`] and have to keep working, so it is requested anyway
    /// (eframe limits it to about 10 times per second).
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.hidden = ctx.input(|i| i.viewport().visible()) == Some(false);
        if self.hidden {
            ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
            ctx.request_repaint_after(Duration::from_millis(100));
        }
    }

    /// Not while minimized: eframe would remember the size of the minimized
    /// window and open with it at the next start.
    fn auto_save_interval(&self) -> Duration {
        if self.hidden {
            Duration::MAX
        } else {
            Duration::from_secs(30)
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, frame_: &mut eframe::Frame) {
        repair_window_size(ui.ctx());
        // minimized: everything stays as large as it was
        let mut kept = self.steady.area(ui, self.hidden);
        let ui = kept.as_mut().unwrap_or(ui);
        let rs = frame_.wgpu_render_state().cloned();
        let ctx = ui.ctx().clone();
        crate::ui::keyboard_focus::keep();
        // Smooth while something moves; otherwise only a slow tick (clocks,
        // auto-save, messages) – input, MIDI, remote and MCP wake it at once.
        ctx.request_repaint_after(if self.animating() {
            Duration::from_millis(33)
        } else {
            Duration::from_millis(250)
        });
        if !self.started {
            self.started = true;
            theme::apply(&ctx);
            // Handle the zoom keys ourselves so the size is saved.
            ctx.options_mut(|o| o.zoom_with_keyboard = false);
            ctx.set_zoom_factor(self.settings.ui_scale.clamp(0.6, 2.0));
            self.logo = crate::icon::texture(&ctx);
            if self.settings.check_updates {
                self.updater.check(ctx.clone(), false);
            }
        }
        // 3D visualizer moved into its own window: back to the tab before
        if self.state.viz_window && !self.viz_window_was && self.state.mode == Mode::Visualizer {
            self.state.mode = self.mode_before_viz;
        }
        self.viz_window_was = self.state.viz_window;
        if self.state.mode != Mode::Visualizer {
            self.mode_before_viz = self.state.mode;
        }
        // MOVE FX point preview: what the effect editor set in the last frame
        {
            let hold = self.state.move_hold.take();
            Self::lock(&self.engine).set_move_hold(hold);
        }
        if let Some((msg, err)) = self.updater.take_notice() {
            if err {
                self.state.error(msg);
            } else {
                self.state.info(msg);
            }
        }

        // ----- Discord status -----
        {
            let e = Self::lock(&self.engine);
            let name = self.display_name(&e);
            let running = e.active_scenes().len();
            self.discord
                .update(&self.settings, self.state.mode, &name, running);
        }

        // ----- AI assistant (MCP) -----
        let events = self.mcp.update(
            &ctx,
            &self.engine,
            &self.settings,
            &self.state.show_path,
            self.state.locked,
        );
        for ev in events {
            match ev {
                dmxcraft_mcp::AppEvent::ToolCalled(name) => {
                    self.state.info(tr!("MCP: {name}", name = name));
                }
                dmxcraft_mcp::AppEvent::Saved(path) => {
                    self.mark_saved();
                    self.state.show_path = path.clone();
                    self.settings.remember(&path);
                    self.save_settings();
                }
                dmxcraft_mcp::AppEvent::SelectScene(id) => {
                    self.state.selected_scenes = [id].into();
                    self.state.focus = crate::state::Focus::Scenes;
                    self.state.mode = Mode::Control;
                }
                dmxcraft_mcp::AppEvent::ProfilesChanged => {
                    self.state.user_profiles = crate::profiles::load_user();
                }
            }
        }

        // ----- Closing: ask first when there are unsaved changes -----
        if std::mem::take(&mut self.request_close) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if ctx.input(|i| i.viewport().close_requested()) && !self.allow_close && self.dirty() {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            self.close_dialog = true;
        }

        // ----- Keyboard/MIDI mapping: overlay for this frame -----
        if self.state.locked {
            self.state.mapping = None;
            self.state.map_learn = false;
        }
        if self.mapper.devices != self.settings.midi_devices {
            self.mapper.devices = self.settings.midi_devices.clone();
        }
        self.mapper
            .begin_frame(&ctx, Self::lock(&self.engine).show(), &self.state);

        // ----- Title bar -----
        let (mut show_name, fps, status, blackout) = self.title_info();
        if self.dirty() {
            show_name.push_str(" *");
        }
        let update = match self.updater.state() {
            UpdateState::Available(r) => UpdateBadge::Available(r.version),
            UpdateState::Installing => UpdateBadge::Busy(t("installing update")),
            UpdateState::Installed(v) => UpdateBadge::Installed(v),
            UpdateState::InstallerStarted(v) => UpdateBadge::InstallerStarted(v),
            UpdateState::Error(e) => UpdateBadge::Error(e),
            _ => UpdateBadge::None,
        };
        let message = self
            .state
            .current_message()
            .map(|(m, e)| (m.to_string(), e));
        let links = self.links();
        let tabs: Vec<Mode> = Mode::TABS
            .into_iter()
            .filter(|&m| self.settings.tab_visible(m))
            .collect();
        let info = TitleInfo {
            show_name: &show_name,
            status,
            load: self.runtime.load(),
            fps,
            locked: self.state.locked,
            output: self.output_kind,
            blackout,
            recent: &self.settings.recent,
            can_undo: self.history.can_undo(),
            can_redo: self.history.can_redo(),
            message: message.as_ref().map(|(m, e)| (m.as_str(), *e)),
            update,
            mapping: self.state.mapping,
            tabs: &tabs,
            audio: titlebar::AudioInfo {
                master: self.state.audio.master,
                mute: self.state.audio.mute,
                pickup: self.state.audio.pickup,
                fading: self.state.audio.fading(),
                fade_ms: self.state.audio.fade_ms_for(&Self::lock(&self.engine)),
                limit: self.state.audio.limit,
            },
            missing_audio: self.state.missing.files.len(),
            links: &links,
        };
        let mut actions = Vec::new();
        egui::Panel::top("titlebar")
            .exact_size(titlebar::HEIGHT)
            .frame(egui::Frame::new().fill(theme::bg()))
            .show(ui, |ui| {
                actions = titlebar::show(ui, &info, &mut self.state.mode);
            });
        if !self.state.map_learn {
            actions.extend(self.shortcuts(&ctx));
        }
        for a in actions {
            self.apply_menu(&ctx, a);
        }
        if std::mem::take(&mut self.toggle_fullscreen) {
            self.fullscreen.toggle(&ctx);
        }
        self.fullscreen.update(&ctx);
        let settling = self.fullscreen.settling(&ctx);

        // ----- Content (borderless, areas separated only by divider lines) -----
        // Blind: stage and faders show the edit, not the output
        let frame = {
            let e = Self::lock(&self.engine);
            if e.is_blind() {
                e.render_monitor()
            } else {
                drop(e);
                self.runtime.last_frame()
            }
        };
        let engine = self.engine.clone();
        {
            let mut e = Self::lock(&engine);
            self.state.wrap_scenes = self.settings.wrap_scenes;
            self.state.fader_ranges = self.settings.fader_ranges;
            self.state.subgroups_in_live = self.settings.subgroups_in_live;
            self.state.viz_quality = crate::viz::Quality::from_key(self.settings.viz_quality);
            let mut cx = ViewCtx {
                engine: &mut e,
                state: &mut self.state,
                frame: &frame,
            };
            self.windows.show(&ctx, &mut cx);
            cx.state.missing.check(cx.engine.show(), false);
            cx.state.missing.publish(&ctx);
            crate::missing_audio::window(&ctx, &mut cx);
            let area = egui::Frame::new()
                .fill(theme::surface())
                .inner_margin(egui::Margin::same(6));
            // Hidden tab (or not available while locked): switch to the first
            // available one
            let usable = |m: Mode| !(cx.state.locked && m.needs_unlock());
            let mode = cx.state.mode;
            if !self.settings.tab_visible(mode) || !usable(mode) {
                cx.state.mode = Mode::TABS
                    .into_iter()
                    .find(|&m| self.settings.tab_visible(m) && usable(m))
                    .unwrap_or(Mode::Control);
            }
            if settling {
                // Window is changing size (fullscreen): keep the layout as it is
                // instead of squeezing the areas into the intermediate sizes.
                if cx.state.mode == Mode::Visualizer {
                    self.viz.mark_drawn(&ctx);
                }
                egui::CentralPanel::default_margins()
                    .frame(egui::Frame::new().fill(theme::surface()))
                    .show(ui, |_| {});
            } else {
                match cx.state.mode {
                    Mode::Visualizer => {
                        egui::CentralPanel::default_margins()
                            .frame(area)
                            .show(ui, |ui| {
                                if cx.state.viz_window {
                                    if moved_out(
                                        ui,
                                        t("The 3D visualizer is open in its own window."),
                                    ) {
                                        cx.state.viz_window = false;
                                    }
                                } else {
                                    self.viz.ui(ui, &mut cx, rs.as_ref(), false);
                                }
                            });
                    }
                    Mode::Builder => {
                        if self.builder.is_open() {
                            egui::CentralPanel::default_margins()
                                .frame(area)
                                .show(ui, |ui| {
                                    if moved_out(
                                        ui,
                                        t("The Profile Builder is open in its own window."),
                                    ) {
                                        self.builder.close();
                                    }
                                });
                        } else {
                            self.builder.embedded(ui, cx.engine, cx.state);
                        }
                    }
                    Mode::Sound => {
                        egui::CentralPanel::default_margins()
                            .frame(egui::Frame::new().fill(theme::surface()))
                            .show(ui, |ui| self.sound.ui(ui, &mut cx));
                    }
                    Mode::Setup => {
                        egui::CentralPanel::default_margins()
                            .frame(egui::Frame::new().fill(theme::surface()))
                            .show(ui, |ui| self.setup.ui(ui, &mut cx));
                    }
                    Mode::Control | Mode::Touch => {
                        let touch_mode = cx.state.mode == Mode::Touch;
                        let control = &mut self.control;
                        // Other size in points (screen with other scaling or
                        // resolution): keep the shares instead of the sizes
                        let full = ui.available_rect_before_wrap().size();
                        let screen = (
                            ctx.pixels_per_point(),
                            ctx.input(|i| i.viewport().monitor_size),
                        );
                        let (ppp, monitor) = self.live_screen;
                        let moved = (screen.0 - ppp).abs() > 0.001
                            || matches!((monitor, screen.1), (Some(a), Some(b)) if a != b);
                        let rescale = self.live_split.filter(|_| {
                            ppp > 0.0 && moved && (full - self.live_area).length() > 2.0
                        });
                        let mut bottom = egui::Panel::bottom("live_bottom")
                            .resizable(true)
                            .default_size(400.0)
                            .min_size(220.0)
                            .frame(egui::Frame::new().fill(theme::surface()));
                        if let Some([h, _]) = rescale {
                            bottom = bottom.exact_size((h * full.y).round());
                        }
                        let mut prog_w = None;
                        let lower = bottom.show(ui, |ui| {
                            let mut prog = egui::Panel::right("programmer_panel")
                                .resizable(true)
                                .default_size(640.0)
                                .min_size(320.0)
                                .frame(area);
                            if let Some([_, w]) = rescale {
                                prog = prog.exact_size((w * full.x).round());
                            }
                            // hidden: a narrow bar with the button to show it
                            let rail = egui::Panel::right("programmer_rail")
                                .resizable(false)
                                .exact_size(RAIL_W)
                                .frame(area);
                            let mut shown = !cx.state.programmer_hidden;
                            let was = shown;
                            let r = egui::Panel::show_switched(
                                ui,
                                &mut shown,
                                rail,
                                prog,
                                |ui, expanded| {
                                    if expanded {
                                        control.programmer.ui(ui, &mut cx);
                                    } else {
                                        programmer_rail(ui, cx.state);
                                    }
                                    expanded
                                },
                            );
                            // dragged closed past its minimum width
                            if was && !shown {
                                cx.state.programmer_hidden = true;
                            }
                            // only the open programmer gives its share
                            if r.inner && !cx.state.programmer_hidden {
                                prog_w = Some(r.response.rect.width());
                            }
                            egui::CentralPanel::default_margins()
                                .frame(area)
                                .show(ui, |ui| control.stage.ui(ui, &mut cx));
                        });
                        if full.x > 1.0 && full.y > 1.0 {
                            let w = prog_w.map_or_else(
                                || self.live_split.map_or(0.5, |[_, w]| w),
                                |w| w / full.x,
                            );
                            self.live_split = Some([lower.response.rect.height() / full.y, w]);
                            self.live_area = full;
                            self.live_screen = screen;
                        }
                        if touch_mode {
                            egui::CentralPanel::default_margins()
                                .frame(area)
                                .show(ui, |ui| {
                                    control.touch.ui(ui, &mut cx);
                                    block_input(ui, cx.state, "touch");
                                });
                        } else {
                            // Sidebar with the settings of the selected scene
                            let props = egui::Panel::right("scene_props")
                                .resizable(true)
                                .default_size(360.0)
                                .min_size(340.0)
                                .frame(area);
                            // hidden: only its tab bar
                            let rail = egui::Panel::right("scene_props_rail")
                                .resizable(false)
                                .exact_size(RAIL_W)
                                .frame(area);
                            let mut shown = !cx.state.props_hidden;
                            let was = shown;
                            egui::Panel::show_switched(
                                ui,
                                &mut shown,
                                rail,
                                props,
                                |ui, expanded| {
                                    if expanded {
                                        control.props.ui(ui, &mut cx);
                                    } else {
                                        control.props.rail(ui, &mut cx);
                                    }
                                },
                            );
                            // dragged closed past its minimum width
                            if was && !shown {
                                cx.state.props_hidden = true;
                            }
                            egui::CentralPanel::default_margins()
                                .frame(area)
                                .show(ui, |ui| {
                                    control.grid.ui(ui, &mut cx);
                                    block_input(ui, cx.state, "grid");
                                });
                        }
                    }
                }
            }
            crate::mapping::window::show(&ctx, cx.engine, cx.state, &mut self.mapper);
            // Evaluate the touch remote (web app) before the mappings
            self.remote
                .update(&ctx, cx.engine, cx.state, &self.settings);
            // Stream Decks: key presses, also before the mappings
            self.decks.update(&ctx, cx.engine, cx.state, &self.settings);
            // Audio triggers of running SUPER SCENES (before the mapping)
            let mut triggers = std::mem::take(&mut cx.state.triggers);
            triggers.update(&ctx, cx.engine, cx.state);
            cx.state.triggers = triggers;
            self.mapper.end_frame(&ctx, cx.engine, cx.state);
            self.sync.update(&ctx, &self.settings, cx.engine, cx.state);
            {
                let board = {
                    let mut b = cx.engine.show().sound.clone();
                    b.normalize();
                    b
                };
                crate::views::sound::poll(&ctx, &board, &mut cx.state.sound);
                if cx.state.sound.update(&board, cx.state.audio.gain()) {
                    ctx.request_repaint_after(std::time::Duration::from_millis(50));
                }
            }
            // Alt + click: element to the touch surface or as trigger target
            for p in crate::mapping::take_touch_picks(&ctx) {
                if cx.state.locked {
                    continue;
                }
                if let Some(target) = cx.state.trigger_pick.take() {
                    crate::views::control::audio_trigger_ui::apply_trigger_pick(
                        cx.engine, cx.state, target, p,
                    );
                } else {
                    crate::views::touch::apply_pick(cx.engine, cx.state, p);
                }
            }
            edit_preview(cx.engine, cx.state);
            cx.engine.set_timeline_cursor(cx.state.timeline_cursor);
            let scrubbing = cx.state.audio.scrubbing;
            cx.state.obs.update(cx.engine, scrubbing, &ctx);
            if cx.state.audio.update(cx.engine, &self.settings) {
                // faded out: the SOUND tab stops as well
                cx.state.sound.stop_playing();
            }
            if cx.state.audio.fading() {
                ctx.request_repaint();
            }
        }
        // engine released: now the 3D image is drawn on the graphics card
        self.viz.flush(rs.as_ref());
        self.decks.flush(&ctx, rs.as_ref());
        self.state.viewport_busy = false;
        // remember hidden panels and the layout of the stage preview
        if (
            self.state.props_hidden,
            self.state.programmer_hidden,
            self.state.subgroups_hidden,
            self.state.stage_room,
        ) != (
            self.settings.hide_scene_props,
            self.settings.hide_programmer,
            self.settings.hide_subgroups,
            self.settings.stage_room,
        ) {
            self.settings.hide_scene_props = self.state.props_hidden;
            self.settings.hide_programmer = self.state.programmer_hidden;
            self.settings.hide_subgroups = self.state.subgroups_hidden;
            self.settings.stage_room = self.state.stage_room;
            self.save_settings();
        }
        // Requests of the AI assistant to the visualizer (camera, image)
        let jobs = self.mcp.take_viz_jobs();
        if !jobs.is_empty() {
            let mut e = Self::lock(&self.engine);
            let mut cx = ViewCtx {
                engine: &mut e,
                state: &mut self.state,
                frame: &frame,
            };
            for job in jobs {
                let r = self.viz.mcp(&job.action, &job.args, &mut cx, rs.as_ref());
                let _ = job.reply.send(r);
            }
        }
        // 3D visualizer in its own window (e.g. on the second screen);
        // locked: not shown, it comes back after unlocking
        if self.state.viz_window && !self.state.locked {
            let engine = self.engine.clone();
            let viz = &mut self.viz;
            let state = &mut self.state;
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("dmxcraft_viz"),
                egui::ViewportBuilder::default()
                    .with_title("DMXCraft 3D")
                    .with_inner_size([1280.0, 760.0])
                    .with_min_inner_size([480.0, 320.0]),
                |vctx, _class| {
                    egui::CentralPanel::default()
                        .frame(
                            egui::Frame::new()
                                .fill(theme::surface())
                                .inner_margin(egui::Margin::same(6)),
                        )
                        .show(vctx, |ui| {
                            let mut e = Self::lock(&engine);
                            let mut cx = ViewCtx {
                                engine: &mut e,
                                state,
                                frame: &frame,
                            };
                            viz.ui(ui, &mut cx, rs.as_ref(), true);
                        });
                    // engine released: draw the image
                    viz.flush(rs.as_ref());
                    viewport_input(vctx, state, true);
                    if vctx.input(|i| i.viewport().close_requested()) {
                        state.viz_window = false;
                    }
                },
            );
        }
        // Profile Builder in its own window
        if let Some(req) = self.state.builder.take() {
            // as a tab: open there, unless the window is already open
            if self.settings.tab_visible(Mode::Builder) && !self.builder.is_open() {
                self.builder.request(req, false);
                self.state.mode = Mode::Builder;
            } else {
                self.builder.request(req, true);
            }
        }
        if self.state.locked {
            self.builder.close();
        }
        if self.builder.is_open() {
            let engine = self.engine.clone();
            let builder = &mut self.builder;
            let state = &mut self.state;
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("dmxcraft_profile_builder"),
                egui::ViewportBuilder::default()
                    .with_title(builder.title())
                    .with_inner_size([1240.0, 800.0])
                    .with_min_inner_size([900.0, 560.0]),
                |vctx, _class| {
                    let mut e = Self::lock(&engine);
                    builder.window(vctx, &mut e, state);
                    viewport_input(vctx, state, false);
                    if vctx.input(|i| i.viewport().close_requested()) {
                        builder.close();
                    }
                },
            );
        }
        if self.state.viz_quality.key() != self.settings.viz_quality {
            self.settings.viz_quality = self.state.viz_quality.key();
            self.save_settings();
        }
        if std::mem::take(&mut self.state.obs_settings_request) {
            let tab = crate::settings_window::Tab::Obs;
            self.apply_menu(&ctx, MenuAction::SettingsTab(tab));
        }
        if let Some(undo) = self.state.history_request.take() {
            self.apply_menu(
                &ctx,
                if undo {
                    MenuAction::Undo
                } else {
                    MenuAction::Redo
                },
            );
        }
        self.state.can_undo = self.history.can_undo();
        self.state.can_redo = self.history.can_redo();
        self.dialogs(&ctx);
        self.autosave_tick();
        self.lock_window(&ctx);
        titlebar::resize_handles(&ctx, self.fullscreen.is_on());

        // Undo: only take over changes once dragging/typing has finished.
        let busy = ctx.input(|i| i.pointer.any_down())
            || ctx.memory(|m| m.focused().is_some())
            || self.state.viewport_busy;
        self.history.track(&mut Self::lock(&self.engine), busy);
    }
}

/// Input of a separate window: dragging/typing there counts as “busy” for
/// the history (otherwise every intermediate state of a drag would become
/// its own undo step), and Ctrl+Z / Ctrl+Y / Ctrl+Shift+Z work there too.
fn viewport_input(ui: &mut egui::Ui, state: &mut AppState, undo_keys: bool) {
    use egui::{Key, Modifiers};
    let typing = ui.memory(|m| m.focused().is_some());
    state.viewport_busy |= typing || ui.input(|i| i.pointer.any_down());
    if !undo_keys || typing || state.locked {
        return;
    }
    let cmd = Modifiers::COMMAND;
    let request = ui.input_mut(|i| {
        if i.consume_key(cmd | Modifiers::SHIFT, Key::Z) || i.consume_key(cmd, Key::Y) {
            Some(false)
        } else if i.consume_key(cmd, Key::Z) {
            Some(true)
        } else {
            None
        }
    });
    if request.is_some() {
        state.history_request = request;
    }
}

/// Edit mode: selected scenes are output (even when they are not running)
/// and their fixtures are selected when the scene is selected. Stage and
/// DMX output therefore show the scene being edited.
///
/// If exactly one scene is selected, it is the edit scene: when it is
/// selected its values are loaded into the programmer, and every change in
/// the programmer is saved immediately in its (first) step.
fn edit_preview(e: &mut Engine, st: &mut AppState) {
    st.sync_selection_order(e.show());
    let edit = st.programmer_mode.is_edit();
    e.set_blind(st.programmer_mode == ProgrammerMode::Blind);
    let preview: Vec<SceneId> = if edit {
        st.selected_scenes.iter().copied().collect()
    } else {
        Vec::new()
    };
    if e.preview() != preview.as_slice() {
        e.set_preview(preview);
    }
    // A SUPER SCENE is never an edit scene: it has no values of its own, its
    // light comes only from the timeline blocks
    let target = match (edit, st.selected_scenes.len()) {
        (true, 1) => st.selected_scenes.iter().next().copied(),
        _ => None,
    }
    .filter(|id| e.show().scene(*id).is_some_and(|s| s.timeline().is_none()));
    // keep the edited step within the scene
    let steps = target
        .and_then(|id| e.show().scene(id))
        .map_or(1, |s| s.steps.len().max(1));
    st.edit_step = st.edit_step.min(steps - 1);
    e.set_preview_step(st.edit_step);
    // Switching to edit mode loads the selected scene like a new selection
    if st.programmer_mode != st.programmer_mode_seen {
        let was_edit = st.programmer_mode_seen.is_edit();
        st.programmer_mode_seen = st.programmer_mode;
        if edit && !was_edit {
            st.scene_selection_seen.clear();
            st.scene_selection_seen.insert(SceneId(u32::MAX));
        } else if !edit && was_edit {
            // Edit values live in the scene; the programmer does not output them as well
            e.clear_programmer();
        }
    }
    // another step chosen: load its values
    if st.edit_step != st.edit_step_seen {
        st.edit_step_seen = st.edit_step;
        st.edit_reload = true;
    }
    if std::mem::take(&mut st.edit_reload) && edit {
        if !st.selected_scenes.is_empty() {
            e.clear_programmer();
            if let Some(id) = target {
                load_step(e, id, st.edit_step);
            }
        }
        st.edit_programmer = None;
        return;
    }
    if st.selected_scenes != st.scene_selection_seen {
        st.scene_selection_seen = st.selected_scenes.clone();
        // new scene: start at the first step, no effect as FX target
        st.edit_step = 0;
        st.fx_target = st
            .fx_target
            .filter(|(s, _)| st.selected_scenes.len() == 1 && st.selected_scenes.contains(s));
        st.edit_step_seen = 0;
        e.set_preview_step(0);
        if edit {
            if !st.selected_scenes.is_empty() {
                let show = e.show();
                // Effect fixtures first (their order matters), then the others
                let mut ids: Vec<dmxcraft_core::FixtureId> = Vec::new();
                for s in st.selected_scenes.iter().filter_map(|id| show.scene(*id)) {
                    let fx = s.effects.iter().flat_map(|e| e.fixtures.iter().copied());
                    let steps = s
                        .steps
                        .iter()
                        .flat_map(|step| step.values.iter().map(|v| v.fixture));
                    for f in fx.chain(steps) {
                        if show.fixture(f).is_some() && !ids.contains(&f) {
                            ids.push(f);
                        }
                    }
                }
                st.select_ordered(&ids);
            }
            // Load the values of the new edit scene into the programmer
            e.clear_programmer();
            if let Some(id) = target {
                load_step(e, id, 0);
            }
            st.edit_programmer = None;
            return;
        }
    }
    // Save programmer changes in the edited step
    let Some(id) = target else {
        return;
    };
    let values = crate::views::control::programmer::programmer_values(e);
    let Some(scene) = e.show_mut().scene_mut(id) else {
        return;
    };
    if scene.steps.is_empty() {
        scene.steps.push(dmxcraft_core::Step::new(Vec::new()));
    }
    let i = st.edit_step.min(scene.steps.len() - 1);
    let step = &mut scene.steps[i];
    let mut current = step.values.clone();
    current.sort_by_key(|c| (c.fixture, c.channel));
    if current == values {
        st.edit_programmer = Some(values);
        return;
    }
    let edited = st
        .edit_programmer
        .as_ref()
        .is_none_or(|seen| *seen != values);
    if edited {
        // the programmer was changed: save it in the step
        step.values = values.clone();
        st.edit_programmer = Some(values);
    } else {
        // the step was changed elsewhere (MCP, remote): reload the programmer
        e.clear_programmer();
        load_step(e, id, i);
        st.edit_programmer = Some(crate::views::control::programmer::programmer_values(e));
    }
}

/// Locked including playback: a layer over the area takes every click and
/// drag, so nothing in it reacts.
fn block_input(ui: &mut egui::Ui, st: &AppState, key: &str) {
    if st.playback_locked() {
        let rect = ui.max_rect();
        ui.interact(
            rect,
            ui.scope_id().with(("lock_block", key)),
            egui::Sense::click_and_drag(),
        );
    }
}

/// Width of a hidden side area (scene sidebar, programmer): its narrow bar.
const RAIL_W: f32 = crate::views::control::scene_props::TABS_W + 12.0;

/// Hidden programmer: narrow bar with the button to show it again.
fn programmer_rail(ui: &mut egui::Ui, st: &mut AppState) {
    use crate::ui::widgets::{Icon, IconButton};
    let full = ui.available_rect_before_wrap();
    ui.allocate_rect(full, egui::Sense::hover());
    // at the height of the hide button in the programmer's top row
    let row = egui::Rect::from_min_size(full.min, egui::vec2(full.width(), 34.0));
    let mut bar = ui.new_child(egui::UiBuilder::new().max_rect(row).layout(
        egui::Layout::centered_and_justified(egui::Direction::TopDown),
    ));
    if bar
        .add(
            IconButton::new(Icon::ChevronLeft)
                .size(crate::views::control::scene_props::SIDE_BTN)
                .flat(),
        )
        .on_hover_text(t("Show programmer"))
        .clicked()
    {
        st.programmer_hidden = false;
    }
}

/// Load the values of a step of the scene into the programmer.
fn load_step(e: &mut Engine, id: SceneId, i: usize) {
    let Some(step) = e
        .show()
        .scene(id)
        .and_then(|s| s.steps.get(i).or(s.steps.first()))
        .cloned()
    else {
        return;
    };
    for v in step.values {
        e.set_programmer(
            dmxcraft_core::ChannelRef {
                fixture: v.fixture,
                channel: v.channel,
            },
            v.value,
        );
    }
}

/// Placeholder in the tab while the tool runs in its own window. `true` if
/// it should be brought back into the tab.
fn moved_out(ui: &mut egui::Ui, text: &str) -> bool {
    let mut back = false;
    ui.vertical_centered(|ui| {
        ui.add_space(ui.available_height() * 0.38);
        ui.label(
            egui::RichText::new(text)
                .color(theme::text_dim())
                .size(theme::FS_TITLE),
        );
        ui.add_space(theme::SP_M);
        back = ui.button(t("Show here")).clicked();
    });
    back
}
