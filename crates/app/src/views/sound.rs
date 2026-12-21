//! SOUND tab: two players with waveform and playlist, crossfade and jingle
//! pads. Playback happens in [`crate::sound::SoundPlayer`].

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::Receiver;

use dmxcraft_core::mapping::Control;
use dmxcraft_core::sound::{Pad, SoundBoard, Track};
use dmxcraft_core::touch::ImageFit;
use eframe::egui::{
    self, pos2, vec2, Align2, Color32, CornerRadius, FontId, Rect, RichText, Sense, Stroke,
    StrokeKind, Ui,
};

use super::{View, ViewCtx};
use crate::audio::WaveState;
use crate::i18n::t;
use crate::sound::{DeckState, SoundPlayer};
use crate::ui::theme;
use crate::ui::widgets::color_picker::color_swatches;
use crate::ui::widgets::dialog::{form, Dialog};
use crate::ui::widgets::menu::{self, MenuItem};
use crate::ui::widgets::{Icon, IconButton, Segmented, Toggle};
use crate::views::touch::{
    icon_picker, icons_only, label_galley, on_look_rows, paint_contain, paint_cover, pick_image,
    prepare_image, push_icon, swatch_row, text_size_value, OffLook,
};

const AUDIO_EXT: [&str; 6] = ["mp3", "wav", "flac", "ogg", "m4a", "aac"];
const IMAGE_EXT: [&str; 3] = ["png", "jpg", "jpeg"];
/// Height of the status line at the bottom of a pad.
const PAD_BAND: f32 = 22.0;
const DECK_H: f32 = 236.0;
const BAR_H: f32 = 44.0;

#[derive(Default)]
pub struct SoundView {
    /// Selected track per player.
    sel: [Option<usize>; 2],
    /// Track currently being renamed: player, index, text, focus set.
    rename: Option<(usize, usize, String, bool)>,
    /// Pad images: (image ID, data address) → texture.
    textures: HashMap<(u32, usize), egui::TextureHandle>,
    /// Pad in the “Edit pad” dialog.
    edit_pad: Option<usize>,
    /// The dialog edits the look while playing.
    edit_playing: bool,
    /// Open image dialog: pad, playing look.
    image_dialog: Option<(usize, bool, Receiver<Option<PathBuf>>)>,
    /// Size of a pad in the grid (aspect of the preview).
    pad_size: egui::Vec2,
}

fn deck_color(d: usize) -> Color32 {
    theme::rgb(theme::ZONE_PALETTE[d % theme::ZONE_PALETTE.len()])
}

pub fn deck_name(d: usize) -> &'static str {
    ["A", "B", "C", "D"].get(d).copied().unwrap_or("?")
}

/// mm:ss.d
fn clock(ms: u64) -> String {
    format!("{:02}:{:02}.{}", ms / 60_000, ms / 1000 % 60, ms / 100 % 10)
}

/// m:ss
fn short(ms: u64) -> String {
    format!("{}:{:02}", ms / 60_000, ms / 1000 % 60)
}

fn label(text: &str, color: Color32) -> RichText {
    theme::heading_text(text).color(color)
}

impl View for SoundView {
    fn ui(&mut self, ui: &mut Ui, cx: &mut ViewCtx<'_>) {
        let mut board = cx.engine.show().sound.clone();
        board.normalize();
        let before = board.clone();
        let locked = cx.state.locked;
        let full = ui.available_rect_before_wrap();
        ui.allocate_rect(full, Sense::hover());
        let p = ui.painter().clone();
        p.rect_filled(full, 0.0, theme::surface());

        // Players at the top
        let decks = board.decks.len().min(2);
        let top = Rect::from_min_size(full.min, vec2(full.width(), DECK_H));
        let w = top.width() / decks as f32;
        for d in 0..decks {
            let r =
                Rect::from_min_size(pos2(top.left() + w * d as f32, top.top()), vec2(w, DECK_H));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
            deck_ui(&mut child, cx, &mut board, d, r);
            if d + 1 < decks {
                p.vline(r.right(), r.y_range(), Stroke::new(1.0, theme::border()));
            }
        }
        p.hline(
            full.x_range(),
            top.bottom(),
            Stroke::new(1.0, theme::border()),
        );

        // Crossfade + master
        let bar = Rect::from_min_size(pos2(full.left(), top.bottom()), vec2(full.width(), BAR_H));
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(bar.shrink2(vec2(12.0, 0.0))));
        crossfade_bar(&mut child, &mut cx.state.sound, &mut board);
        p.hline(
            full.x_range(),
            bar.bottom(),
            Stroke::new(1.0, theme::border()),
        );

        // Playlists + pads
        let bottom = Rect::from_min_max(pos2(full.left(), bar.bottom() + 1.0), full.max);
        // Columns with movable dividers (width shares stored in the show)
        let n = decks + 1;
        let weights: Vec<f32> = (0..n)
            .map(|k| {
                let k = if k == decks {
                    board.widths.len() - 1
                } else {
                    k
                };
                board.widths[k]
            })
            .collect();
        let total: f32 = weights.iter().sum();
        let px = bottom.width() / total;
        let mut x = bottom.left();
        let mut cols: Vec<Rect> = Vec::with_capacity(n);
        for w in &weights {
            let r = Rect::from_min_size(pos2(x, bottom.top()), vec2(w * px, bottom.height()));
            x = r.right();
            cols.push(r);
        }
        for (k, col) in cols.iter().enumerate().take(n - 1) {
            let edge = col.right();
            p.vline(edge, bottom.y_range(), Stroke::new(1.0, theme::border()));
            if locked {
                continue;
            }
            let hit =
                Rect::from_center_size(pos2(edge, bottom.center().y), vec2(8.0, bottom.height()));
            let resp = ui.interact(
                hit,
                ui.scope_id().with(("sound_split", k)),
                Sense::click_and_drag(),
            );
            if resp.hovered() || resp.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                p.vline(edge, bottom.y_range(), Stroke::new(2.0, theme::accent()));
            }
            let (a, b) = (
                k,
                if k + 1 == decks {
                    board.widths.len() - 1
                } else {
                    k + 1
                },
            );
            if resp.double_clicked() {
                board.widths = dmxcraft_core::sound::WIDTHS.to_vec();
            } else if resp.dragged() {
                let dw = resp.drag_delta().x / px;
                let min = dmxcraft_core::sound::MIN_WIDTH;
                let dw = dw.clamp(min - board.widths[a], board.widths[b] - min);
                board.widths[a] += dw;
                board.widths[b] -= dw;
            }
        }
        for (d, &r) in cols.iter().enumerate().take(decks) {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
            self.playlist_ui(&mut child, cx, &mut board, d, r, locked);
        }
        let pads = Rect::from_min_max(pos2(cols[decks].left() + 1.0, bottom.top()), bottom.max);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(pads));
        self.pads_ui(&mut child, cx, &mut board, pads, locked);
        self.poll_image(cx, &mut board);
        self.pad_dialog(ui.ctx(), &mut board, locked);

        if board != before {
            board.prune_images();
            cx.engine.show_mut().sound = board;
        }
        if cx.state.sound.any_running() {
            ui.ctx().request_repaint();
        }
    }
}

/// One player: header, waveform, times, controls, volume.
fn deck_ui(ui: &mut Ui, cx: &mut ViewCtx<'_>, board: &mut SoundBoard, d: usize, rect: Rect) {
    let color = deck_color(d);
    let sp = &mut cx.state.sound;
    let state = sp.state(d);
    // loaded track; also if it has been moved to another list in the meantime
    let track: Option<Track> = sp.current_path(d).map(|path| {
        board
            .decks
            .iter()
            .flat_map(|dk| dk.playlist.iter())
            .find(|t| t.path == path)
            .cloned()
            .unwrap_or_else(|| Track::new(path))
    });
    let wave = track
        .as_ref()
        .map(|t| cx.state.audio.wave(&t.path, ui.ctx()));
    let analysis = match &wave {
        Some(WaveState::Ready(a)) => Some(a.clone()),
        _ => None,
    };
    let len = track
        .as_ref()
        .map(|t| t.length_ms)
        .filter(|l| *l > 0)
        .or(analysis.as_ref().map(|a| a.duration_ms))
        .unwrap_or(0);
    let pos = sp.pos_ms(d);
    let p = ui.painter().clone();
    let vol_w = 52.0;
    // Volume towards the middle: on the right for A, on the left for B
    let vol_left = d % 2 == 1;
    let (main_l, main_r) = if vol_left {
        (rect.left() + vol_w, rect.right())
    } else {
        (rect.left(), rect.right() - vol_w)
    };
    let main = Rect::from_min_max(pos2(main_l, rect.top()), pos2(main_r, rect.bottom()))
        .shrink2(vec2(12.0, 8.0));
    let mut ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(main)
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    let ui = &mut ui;
    ui.spacing_mut().item_spacing = vec2(theme::SP_XS, theme::SP_S);

    // Header
    ui.horizontal(|ui| {
        ui.set_height(24.0);
        ui.label(label(&tr!("PLAYER {d}", d = deck_name(d)), color));
        ui.label(RichText::new("|").color(theme::border()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let deck = &mut board.decks[d];
            let r = ui
                .add(
                    IconButton::new(Icon::FollowRight)
                        .active(deck.auto_next)
                        .tint(color),
                )
                .on_hover_text(t("Auto advance"));
            if r.clicked() {
                deck.auto_next = !deck.auto_next;
            }
            let r = ui
                .add(
                    IconButton::new(Icon::Repeat)
                        .active(deck.repeat)
                        .tint(color),
                )
                .on_hover_text(t("Repeat track"));
            if r.clicked() {
                deck.repeat = !deck.repeat;
            }
            if let Some(g) = analysis.as_ref().and_then(|a| a.grid) {
                ui.label(
                    RichText::new(tr!("{bpm} BPM", bpm = format!("{:.1}", g.bpm)))
                        .font(theme::caption())
                        .color(theme::text_dim()),
                );
            }
            ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                let name = track.as_ref().map(|t| t.label()).unwrap_or_default();
                ui.add(egui::Label::new(RichText::new(name).size(14.0)).truncate());
            });
        });
    });

    // Waveform
    let (wr, resp) =
        ui.allocate_exact_size(vec2(ui.available_width(), 96.0), Sense::click_and_drag());
    p.rect_filled(wr, CornerRadius::same(theme::R_S), theme::bg());
    if let Some(a) = &analysis {
        let bars = ((wr.width() - 4.0) / 3.0).max(1.0) as usize;
        let n = a.peaks.len().max(1);
        let played = if len > 0 {
            pos as f32 / len as f32
        } else {
            0.0
        };
        for b in 0..bars {
            let s = b * n / bars;
            let e = ((b + 1) * n / bars).max(s + 1).min(n);
            let peak = a.peaks[s.min(n - 1)..e].iter().copied().max().unwrap_or(0) as f32 / 255.0;
            let h = (peak * (wr.height() - 8.0)).max(2.0);
            let x = wr.left() + 2.0 + b as f32 * 3.0;
            let c = if (b as f32 / bars as f32) < played {
                color
            } else {
                theme::fixture_bar()
            };
            p.rect_filled(
                Rect::from_center_size(pos2(x + 1.0, wr.center().y), vec2(2.0, h)),
                1.0,
                c,
            );
        }
    } else if matches!(wave, Some(WaveState::Loading)) {
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(200));
    }
    if len > 0 {
        let x = wr.left() + wr.width() * (pos as f32 / len as f32).clamp(0.0, 1.0);
        p.vline(x, wr.y_range(), Stroke::new(2.0, theme::text()));
        let cue = sp.cue_ms(d);
        if cue > 0 {
            let cx_ = wr.left() + wr.width() * (cue as f32 / len as f32).clamp(0.0, 1.0);
            p.add(egui::Shape::convex_polygon(
                vec![
                    pos2(cx_ - 5.0, wr.top()),
                    pos2(cx_ + 5.0, wr.top()),
                    pos2(cx_, wr.top() + 7.0),
                ],
                theme::WARN,
                Stroke::NONE,
            ));
        }
        if let Some(at) = resp.interact_pointer_pos() {
            if resp.clicked() || resp.dragged() {
                let f = ((at.x - wr.left()) / wr.width()).clamp(0.0, 1.0);
                sp.seek(d, (f * len as f32) as u64);
            }
        }
    }

    // Times
    ui.horizontal(|ui| {
        let elapsed_color = if state == DeckState::Ready || state == DeckState::Empty {
            theme::text_dim()
        } else {
            color
        };
        ui.label(RichText::new(clock(pos)).size(26.0).color(elapsed_color));
        let remain = len.saturating_sub(pos);
        let rc = if matches!(state, DeckState::Playing | DeckState::Fading)
            && len > 0
            && remain < 10_000
        {
            theme::WARN
        } else {
            theme::text_dim()
        };
        ui.label(
            RichText::new(format!("-{}", clock(remain)))
                .size(15.0)
                .color(rc),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (txt, c) = match state {
                DeckState::Empty => (String::new(), theme::text_dim()),
                DeckState::Ready => (t("READY").to_string(), theme::text_dim()),
                DeckState::Playing => (t("PLAYING").to_string(), color),
                DeckState::Paused => (t("PAUSED").to_string(), theme::text_dim()),
                DeckState::Ended => (t("END").to_string(), theme::text_dim()),
                DeckState::Fading => (
                    tr!(
                        "FADING · {s} s",
                        s = format!("{:.1}", sp.fade_left(d).unwrap_or(0.0))
                    ),
                    theme::WARN,
                ),
            };
            ui.label(label(&txt, c));
        });
    });

    // Controls
    ui.horizontal(|ui| {
        let key = |k: &str| format!("sound/deck/{d}/{k}");
        let name = |what: &str| {
            let what = what.to_string();
            move || {
                (
                    t("Sound").to_string(),
                    tr!("Player {d}: {what}", d = deck_name(d), what = what),
                )
            }
        };
        let r = ui
            .add(IconButton::new(Icon::Prev).size(40.0))
            .on_hover_text(t("Go to start"));
        if r.clicked()
            | crate::mapping::button(ui, &r, &key("start"), false, name(t("Go to start")))
        {
            sp.rewind(d);
        }
        let playing = matches!(state, DeckState::Playing | DeckState::Fading);
        let r = ui
            .add(
                IconButton::new(if playing { Icon::Pause } else { Icon::Play })
                    .size(40.0)
                    .active(playing)
                    .tint(color),
            )
            .on_hover_text(t("Play / pause"));
        if r.clicked()
            | crate::mapping::button(ui, &r, &key("play"), playing, name(t("Play / pause")))
        {
            sp.play_pause(board, d);
        }
        let r = ui
            .add(IconButton::new(Icon::Stop).size(40.0))
            .on_hover_text(t("Stop"));
        if r.clicked() | crate::mapping::button(ui, &r, &key("stop"), false, name(t("Stop"))) {
            sp.stop(d);
        }
        let r = ui
            .add_sized(
                vec2(52.0, 40.0),
                egui::Button::new(theme::heading_text("CUE")),
            )
            .on_hover_text(t("Set cue point or jump back to it"));
        if r.clicked() | crate::mapping::button(ui, &r, &key("cue"), false, name("CUE")) {
            sp.cue(d);
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let mut secs = board.decks[d].fade_ms as f32 / 1000.0;
            if ui
                .add(
                    egui::DragValue::new(&mut secs)
                        .range(0.1..=30.0)
                        .speed(0.1)
                        .max_decimals(1)
                        .suffix(" s"),
                )
                .changed()
            {
                board.decks[d].fade_ms = (secs * 1000.0) as u32;
            }
            let r = ui.add_sized(vec2(96.0, 40.0), egui::Button::new(t("Fade out")));
            if r.clicked()
                | crate::mapping::button(
                    ui,
                    &r,
                    &key("fade"),
                    state == DeckState::Fading,
                    name(t("Fade out")),
                )
            {
                sp.fade_out(board, d);
            }
        });
    });

    // Volume
    let vr = if vol_left {
        Rect::from_min_max(rect.min, pos2(rect.left() + vol_w, rect.bottom()))
    } else {
        Rect::from_min_max(pos2(rect.right() - vol_w, rect.top()), rect.max)
    };
    let edge = if vol_left { vr.right() } else { vr.left() };
    p.vline(edge, vr.y_range(), Stroke::new(1.0, theme::border()));
    let vol = &mut board.decks[d].volume;
    let db = if *vol <= 0.001 {
        t("off").to_string()
    } else {
        format!("{:.0} dB", 20.0 * vol.log10())
    };
    p.text(
        pos2(vr.center().x, vr.top() + 12.0),
        Align2::CENTER_CENTER,
        db,
        theme::caption(),
        theme::text_dim(),
    );
    p.text(
        pos2(vr.center().x, vr.bottom() - 12.0),
        Align2::CENTER_CENTER,
        deck_name(d),
        theme::heading_font(),
        color,
    );
    let track_r = Rect::from_min_max(
        pos2(vr.center().x - 11.0, vr.top() + 26.0),
        pos2(vr.center().x + 11.0, vr.bottom() - 26.0),
    );
    vertical_slider(
        ui,
        track_r,
        vol,
        color,
        ("sound/deck/vol", d),
        Control::SoundVolume {
            deck: Some(d as u8),
        },
    );
}

/// Vertical volume slider (0–1).
/// `control`: target for keyboard/MIDI mapping and the touch surface.
fn vertical_slider(
    ui: &mut Ui,
    r: Rect,
    v: &mut f32,
    color: Color32,
    id: (&str, usize),
    control: Control,
) {
    let resp = ui.interact(
        r.expand(4.0),
        ui.scope_id().with(id),
        Sense::click_and_drag(),
    );
    let overlay = crate::mapping::target(ui, r.expand(4.0), control);
    if !overlay {
        if let Some(p) = resp.interact_pointer_pos() {
            if resp.dragged() || resp.clicked() {
                *v = ((r.bottom() - p.y) / r.height()).clamp(0.0, 1.0);
            }
        }
        if resp.double_clicked() {
            *v = 0.85;
        }
    }
    let painter = ui.painter();
    painter.rect_filled(r, CornerRadius::same(theme::R_S), theme::bg());
    let y = r.bottom() - r.height() * *v;
    painter.rect_filled(
        Rect::from_min_max(pos2(r.left(), y), r.max),
        CornerRadius::same(theme::R_S),
        color.gamma_multiply(0.35),
    );
    painter.rect_filled(
        Rect::from_center_size(pos2(r.center().x, y), vec2(r.width() + 6.0, 6.0)),
        2.0,
        theme::handle(),
    );
}

/// Horizontal slider (0–1).
fn horizontal_slider(
    ui: &mut Ui,
    width: f32,
    v: &mut f32,
    fill: Color32,
    center: bool,
) -> egui::Response {
    let (r, resp) = ui.allocate_exact_size(vec2(width, 24.0), Sense::click_and_drag());
    let track = Rect::from_center_size(r.center(), vec2(r.width() - 14.0, 6.0));
    if let Some(p) = resp.interact_pointer_pos() {
        if resp.dragged() || resp.clicked() {
            *v = ((p.x - track.left()) / track.width()).clamp(0.0, 1.0);
        }
    }
    let painter = ui.painter();
    painter.rect_filled(track, 3.0, theme::bg());
    let x = track.left() + track.width() * *v;
    let from = if center {
        track.center().x
    } else {
        track.left()
    };
    painter.rect_filled(
        Rect::from_min_max(
            pos2(from.min(x), track.top()),
            pos2(from.max(x), track.bottom()),
        ),
        3.0,
        fill,
    );
    painter.rect_filled(
        Rect::from_center_size(pos2(x, r.center().y), vec2(12.0, 22.0)),
        3.0,
        theme::handle(),
    );
    resp
}

fn crossfade_bar(ui: &mut Ui, sp: &mut SoundPlayer, board: &mut SoundBoard) {
    ui.horizontal_centered(|ui| {
        ui.spacing_mut().item_spacing.x = theme::SP_M;
        ui.label(label("A", deck_color(0)));
        let mut x = sp.xfade;
        let r = horizontal_slider(ui, 360.0, &mut x, theme::accent_dim(), true);
        if r.double_clicked() {
            x = 0.5;
        }
        if (x - sp.xfade).abs() > f32::EPSILON && !sp.xfading() {
            sp.xfade = x;
        }
        ui.label(label("B", deck_color(1)));
        let to = deck_name(sp.xfade_target());
        let r = ui.add_sized(
            vec2(170.0, 28.0),
            egui::Button::new(tr!("Crossfade to {dir}", dir = to)),
        );
        if r.clicked()
            | crate::mapping::button(ui, &r, "sound/xfade", sp.xfading(), || {
                (t("Sound").to_string(), t("Crossfade").to_string())
            })
        {
            sp.crossfade(board);
        }
        let mut secs = board.crossfade_ms as f32 / 1000.0;
        if ui
            .add(
                egui::DragValue::new(&mut secs)
                    .range(0.5..=30.0)
                    .speed(0.1)
                    .max_decimals(1)
                    .suffix(" s"),
            )
            .changed()
        {
            board.crossfade_ms = (secs * 1000.0) as u32;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // fixed width, otherwise the slider moves along while dragging
            ui.add_sized(
                vec2(40.0, 20.0),
                egui::Label::new(
                    RichText::new(format!("{:.0} %", board.master * 100.0))
                        .font(theme::caption())
                        .color(theme::text_dim()),
                ),
            );
            let mut v = board.master;
            let r = horizontal_slider(ui, 160.0, &mut v, theme::accent(), false);
            // mapping overlay / Alt + click: the overlay gets the click
            if !crate::mapping::target(ui, r.rect, Control::SoundVolume { deck: None }) {
                board.master = v;
            }
            ui.label(RichText::new(t("Master")).color(theme::text_dim()));
        });
    });
}

impl SoundView {
    fn playlist_ui(
        &mut self,
        ui: &mut Ui,
        cx: &mut ViewCtx<'_>,
        board: &mut SoundBoard,
        d: usize,
        rect: Rect,
        locked: bool,
    ) {
        let color = deck_color(d);
        let p = ui.painter().clone();
        let head = Rect::from_min_size(rect.min, vec2(rect.width(), 32.0));
        p.hline(
            rect.x_range(),
            head.bottom(),
            Stroke::new(1.0, theme::border()),
        );
        let mut hui = ui.new_child(egui::UiBuilder::new().max_rect(head.shrink2(vec2(8.0, 0.0))));
        hui.horizontal_centered(|ui| {
            ui.label(label(&tr!("PLAYLIST {d}", d = deck_name(d)), color));
            let list = &board.decks[d].playlist;
            let total: u64 = list.iter().map(|t| track_len(cx, t, ui.ctx())).sum();
            ui.label(
                RichText::new(tr!(
                    "{n} tracks · {len}",
                    n = list.len(),
                    len = short(total)
                ))
                .font(theme::caption())
                .color(theme::text_dim()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui
                    .add(IconButton::new(Icon::Plus).flat().enabled(!locked))
                    .on_hover_text(t("Add files …"))
                    .clicked()
                {
                    if let Some(files) = rfd::FileDialog::new()
                        .add_filter("Audio", &AUDIO_EXT)
                        .pick_files()
                    {
                        for f in files {
                            board.decks[d]
                                .playlist
                                .push(Track::new(f.to_string_lossy().into_owned()));
                        }
                    }
                }
                if ui
                    .add(IconButton::new(Icon::FileOpen).flat().enabled(!locked))
                    .on_hover_text(t("Add folder …"))
                    .clicked()
                {
                    if let Some(dir) = rfd::FileDialog::new().pick_folder() {
                        board.decks[d].playlist.extend(audio_files(&dir));
                    }
                }
            });
        });

        let body = Rect::from_min_max(pos2(rect.left(), head.bottom() + 1.0), rect.max).shrink(4.0);
        // Files from Explorer/Finder: pointer position (not every system reports
        // movement during the drag, hence the last known one)
        let pointer = crate::ui::file_drop::pointer(ui.ctx());
        let hovering = crate::ui::file_drop::hovering(ui.ctx());
        let over = pointer.is_some_and(|q| rect.contains(q));
        if hovering && over && !locked {
            ui.painter().rect_stroke(
                rect.shrink(2.0),
                CornerRadius::same(theme::R_S),
                Stroke::new(2.0, color),
                StrokeKind::Inside,
            );
            ui.ctx().request_repaint();
        }
        // Drag files onto the list
        if !locked && over {
            let dropped = ui.input(|i| i.raw.dropped_files.clone());
            for f in dropped {
                let path = f.path().to_path_buf();
                if !path.as_os_str().is_empty() {
                    if path.is_dir() {
                        board.decks[d].playlist.extend(audio_files(&path));
                    } else {
                        board.decks[d]
                            .playlist
                            .push(Track::new(path.to_string_lossy().into_owned()));
                    }
                }
            }
        }
        let mut bui = ui.new_child(egui::UiBuilder::new().max_rect(body));
        let sp = &mut cx.state.sound;
        let current = sp.current(d);
        let next = if matches!(
            sp.state(d),
            DeckState::Playing | DeckState::Fading | DeckState::Paused
        ) {
            current.map(|c| c + 1)
        } else {
            None
        };
        let mut action: Option<(usize, &str)> = None;
        // Renaming finished: Some(new name) or None = cancelled
        let mut rename_done: Option<Option<String>> = None;
        // dropped track: source player, source index, insertion point
        let mut drop_track: Option<(usize, usize, usize)> = None;
        egui::ScrollArea::vertical()
            .id_salt(("playlist", d))
            .auto_shrink([false, false])
            .show(&mut bui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.0;
                let lens: Vec<u64> = board.decks[d]
                    .playlist
                    .iter()
                    .map(|t| track_len_audio(&cx.state.audio, t, ui.ctx()))
                    .collect();
                let dragging = egui::DragAndDrop::payload::<TrackDrag>(ui.ctx());
                let pointer = ui.input(|i| i.pointer.interact_pos());
                let mut rows: Vec<Rect> = Vec::new();
                for (i, tr_) in board.decks[d].playlist.iter().enumerate() {
                    let sense = if locked
                        || matches!(&self.rename, Some((rd, ri, _, _)) if *rd == d && *ri == i)
                    {
                        Sense::click()
                    } else {
                        Sense::click_and_drag()
                    };
                    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), sense);
                    rows.push(r);
                    resp.dnd_set_drag_payload(TrackDrag { deck: d, index: i });
                    let moving = dragging
                        .as_ref()
                        .is_some_and(|p| p.deck == d && p.index == i);
                    let now = current == Some(i);
                    let bg = if moving {
                        theme::surface()
                    } else if now {
                        color.gamma_multiply(0.18)
                    } else if resp.hovered() {
                        theme::raised_hover()
                    } else {
                        theme::raised()
                    };
                    let painter = ui.painter();
                    painter.rect_filled(r, CornerRadius::same(theme::R_S), bg);
                    if now {
                        painter.rect_stroke(
                            r,
                            CornerRadius::same(theme::R_S),
                            Stroke::new(1.5, color),
                            StrokeKind::Inside,
                        );
                    } else if next == Some(i) {
                        painter.rect_stroke(
                            r,
                            CornerRadius::same(theme::R_S),
                            Stroke::new(1.0, color.gamma_multiply(0.5)),
                            StrokeKind::Inside,
                        );
                    } else if self.sel[d] == Some(i) {
                        painter.rect_stroke(
                            r,
                            CornerRadius::same(theme::R_S),
                            Stroke::new(1.0, theme::accent()),
                            StrokeKind::Inside,
                        );
                    }
                    let fg = if sp.played(d, &tr_.path) && !now {
                        theme::text_faint()
                    } else {
                        theme::text()
                    };
                    painter.text(
                        pos2(r.left() + 26.0, r.center().y),
                        Align2::RIGHT_CENTER,
                        (i + 1).to_string(),
                        theme::caption(),
                        theme::text_dim(),
                    );
                    let len = if lens[i] > 0 {
                        short(lens[i])
                    } else {
                        String::new()
                    };
                    painter.text(
                        pos2(r.right() - 8.0, r.center().y),
                        Align2::RIGHT_CENTER,
                        len,
                        theme::body(),
                        fg,
                    );
                    let name_r = Rect::from_min_max(
                        pos2(r.left() + 34.0, r.top()),
                        pos2(r.right() - 56.0, r.bottom()),
                    );
                    let missing = !std::path::Path::new(&tr_.path).exists();
                    let name_c = if missing { theme::DANGER } else { fg };
                    let renaming =
                        matches!(&self.rename, Some((rd, ri, _, _)) if *rd == d && *ri == i);
                    if renaming {
                        if let Some((_, _, text, focused)) = &mut self.rename {
                            // own child layer so the field does not shift the rows below
                            let mut fui = ui.new_child(
                                egui::UiBuilder::new().max_rect(name_r.shrink2(vec2(0.0, 4.0))),
                            );
                            let id = egui::Id::unique(("sound_rename", d, i));
                            let te = fui.add_sized(
                                fui.available_size(),
                                egui::TextEdit::singleline(text)
                                    .id(id)
                                    .hint_text(tr_.file_name()),
                            );
                            // Keep requesting focus until the field has it (the closing context menu
                            // can take it away again in the first frame); then select everything so
                            // typing replaces the name.
                            if !*focused {
                                te.request_focus();
                                if te.has_focus() {
                                    *focused = true;
                                    if let Some(mut st) = egui::TextEdit::load_state(ui.ctx(), id) {
                                        let n = text.chars().count();
                                        st.cursor.set_char_range(Some(
                                            egui::text::CCursorRange::two(
                                                egui::text::CCursor::new(0),
                                                egui::text::CCursor::new(n),
                                            ),
                                        ));
                                        st.store(ui.ctx(), id);
                                    }
                                }
                            }
                            let (enter, esc) = ui.input(|i| {
                                (
                                    i.key_pressed(egui::Key::Enter),
                                    i.key_pressed(egui::Key::Escape),
                                )
                            });
                            if esc {
                                rename_done = Some(None);
                            } else if enter || te.lost_focus() {
                                rename_done = Some(Some(text.clone()));
                            }
                        }
                    } else {
                        let galley = painter.layout(
                            tr_.label(),
                            FontId::proportional(13.0),
                            name_c,
                            f32::INFINITY,
                        );
                        let clip = painter.with_clip_rect(name_r);
                        clip.galley(
                            pos2(name_r.left(), r.center().y - galley.size().y / 2.0),
                            galley,
                            name_c,
                        );
                    }
                    // File name stays visible on hover
                    let file = std::path::Path::new(&tr_.path)
                        .file_name()
                        .map_or(tr_.path.clone(), |n| n.to_string_lossy().into_owned());
                    let resp = if missing {
                        resp.on_hover_text(tr!("File missing: {file}", file = file))
                    } else {
                        resp.on_hover_text(file.clone())
                    };
                    if resp.clicked() {
                        // only one selection across both playlists so Delete hits exactly one
                        // track
                        self.sel = [None, None];
                        self.sel[d] = Some(i);
                    }
                    if resp.double_clicked() {
                        action = Some((i, "load"));
                    }
                    let has_name = !tr_.name.trim().is_empty();
                    menu::context(&resp, |ui| {
                        ui.horizontal(|ui| {
                            ui.add_space(theme::SP_S);
                            ui.label(
                                RichText::new(&file)
                                    .font(theme::caption())
                                    .color(theme::text_dim()),
                            );
                        });
                        menu::separator(ui);
                        if menu::item(ui, MenuItem::new(t("Load")).icon(Icon::FileOpen)) {
                            action = Some((i, "load"));
                        }
                        if menu::item(ui, MenuItem::new(t("Play")).icon(Icon::Play)) {
                            action = Some((i, "play"));
                        }
                        menu::separator(ui);
                        if menu::item(
                            ui,
                            MenuItem::new(t("Rename")).icon(Icon::Edit).enabled(!locked),
                        ) {
                            action = Some((i, "rename"));
                        }
                        if has_name
                            && menu::item(ui, MenuItem::new(t("Use file name")).enabled(!locked))
                        {
                            action = Some((i, "unname"));
                        }
                        menu::separator(ui);
                        if menu::item(
                            ui,
                            MenuItem::new(t("Move up"))
                                .icon(Icon::ChevronUp)
                                .enabled(!locked && i > 0),
                        ) {
                            action = Some((i, "up"));
                        }
                        if menu::item(
                            ui,
                            MenuItem::new(t("Move down"))
                                .icon(Icon::ChevronDown)
                                .enabled(!locked),
                        ) {
                            action = Some((i, "down"));
                        }
                        menu::separator(ui);
                        if menu::item(
                            ui,
                            MenuItem::new(t("Remove"))
                                .icon(Icon::Trash)
                                .danger()
                                .enabled(!locked),
                        ) {
                            action = Some((i, "remove"));
                        }
                    });
                }
                // Insertion point while dragging a track
                if let (Some(_), Some(q)) = (&dragging, pointer) {
                    let list_rect = body;
                    if list_rect.contains(q) {
                        let at = rows
                            .iter()
                            .position(|r| q.y < r.center().y)
                            .unwrap_or(rows.len());
                        let y = match rows.get(at) {
                            Some(r) => r.top() - 1.0,
                            None => rows
                                .last()
                                .map_or(list_rect.top() + 2.0, |r| r.bottom() + 1.0),
                        };
                        ui.painter().hline(
                            list_rect.x_range().shrink(4.0),
                            y,
                            Stroke::new(2.0, color),
                        );
                        if ui.input(|i| i.pointer.any_released()) {
                            if let Some(p) = egui::DragAndDrop::take_payload::<TrackDrag>(ui.ctx())
                            {
                                drop_track = Some((p.deck, p.index, at));
                            }
                        }
                    }
                }
            });
        // Delete removes the selected track (not while typing)
        if action.is_none() && !locked && self.rename.is_none() {
            if let Some(i) = self.sel[d] {
                let typing = ui.memory(|m| m.focused().is_some());
                if !typing
                    && i < board.decks[d].playlist.len()
                    && ui.input_mut(|inp| inp.consume_key(egui::Modifiers::NONE, egui::Key::Delete))
                {
                    action = Some((i, "remove"));
                }
            }
        }
        if let Some((from_d, from_i, mut at)) = drop_track {
            if from_d < board.decks.len() && from_i < board.decks[from_d].playlist.len() {
                let t = board.decks[from_d].playlist.remove(from_i);
                if from_d == d && from_i < at {
                    at -= 1;
                }
                let list = &mut board.decks[d].playlist;
                list.insert(at.min(list.len()), t);
                self.sel = [None, None];
                sp.sync(board);
            }
        }
        if let Some(done) = rename_done {
            if let (Some(name), Some((_, i, _, _))) = (done, &self.rename) {
                if let Some(t) = board.decks[d].playlist.get_mut(*i) {
                    t.name = if name.trim() == t.file_name() {
                        String::new()
                    } else {
                        name.trim().to_string()
                    };
                }
            }
            self.rename = None;
        }
        if let Some((i, what)) = action {
            let list = &mut board.decks[d].playlist;
            match what {
                "rename" => {
                    let text = list.get(i).map(|t| t.label()).unwrap_or_default();
                    self.rename = Some((d, i, text, false));
                }
                "unname" => {
                    if let Some(t) = list.get_mut(i) {
                        t.name.clear();
                    }
                }
                "load" => sp.load(board, d, i),
                "play" => sp.play_track(board, d, i),
                "up" if i > 0 => list.swap(i, i - 1),
                "down" if i + 1 < list.len() => list.swap(i, i + 1),
                "remove" => {
                    list.remove(i);
                    if current == Some(i) {
                        sp.stop(d);
                    }
                    self.sel[d] = None;
                }
                _ => {}
            }
        }
    }
}

/// A track is being dragged (within or between the playlists).
#[derive(Clone, Copy)]
struct TrackDrag {
    deck: usize,
    index: usize,
}

/// Length of a track: stored or from the (cached) analysis, which starts in
/// the background if needed.
fn track_len_audio(audio: &crate::audio::AudioPlayer, t: &Track, ctx: &egui::Context) -> u64 {
    if t.length_ms > 0 {
        return t.length_ms;
    }
    match audio.wave(&t.path, ctx) {
        WaveState::Ready(a) => a.duration_ms,
        _ => 0,
    }
}

fn track_len(cx: &ViewCtx<'_>, t: &Track, ctx: &egui::Context) -> u64 {
    track_len_audio(&cx.state.audio, t, ctx)
}

/// Audio files of a folder, sorted by name.
fn audio_files(dir: &std::path::Path) -> Vec<Track> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| AUDIO_EXT.contains(&e.to_lowercase().as_str()))
        })
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|p| Track::new(p.to_string_lossy().into_owned()))
        .collect()
}

/// Jingle pads (grid).
impl SoundView {
    fn pads_ui(
        &mut self,
        ui: &mut Ui,
        cx: &mut ViewCtx<'_>,
        board: &mut SoundBoard,
        rect: Rect,
        locked: bool,
    ) {
        let p = ui.painter().clone();
        let head = Rect::from_min_size(rect.min, vec2(rect.width(), 32.0));
        p.hline(
            rect.x_range(),
            head.bottom(),
            Stroke::new(1.0, theme::border()),
        );
        let mut hui = ui.new_child(egui::UiBuilder::new().max_rect(head.shrink2(vec2(8.0, 0.0))));
        hui.horizontal_centered(|ui| {
            ui.label(label(t("PADS"), theme::rgb(theme::ZONE_PALETTE[2])));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let r = ui
                    .add(IconButton::new(Icon::Stop).flat())
                    .on_hover_text(t("Stop all pads"));
                if r.clicked()
                    | crate::mapping::button(ui, &r, "sound/pads/stop", false, || {
                        (t("Sound").to_string(), t("Stop all pads").to_string())
                    })
                {
                    cx.state.sound.stop_pads();
                }
                ui.add_space(theme::SP_S);
                // Grid: columns × rows
                ui.add_enabled_ui(!locked, |ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    let mut rows = board.pad_rows;
                    ui.add(
                        egui::DragValue::new(&mut rows)
                            .speed(0.05)
                            .range(1..=dmxcraft_core::sound::PAD_GRID_MAX),
                    )
                    .on_hover_text(t("Rows"));
                    ui.label(RichText::new("x").color(theme::text_dim()));
                    let mut cols = board.pad_cols;
                    ui.add(
                        egui::DragValue::new(&mut cols)
                            .speed(0.05)
                            .range(1..=dmxcraft_core::sound::PAD_GRID_MAX),
                    )
                    .on_hover_text(t("Columns"));
                    if (cols, rows) != (board.pad_cols, board.pad_rows) {
                        board.pad_cols = cols;
                        board.pad_rows = rows;
                        board.normalize();
                    }
                });
            });
        });
        let body = Rect::from_min_max(pos2(rect.left(), head.bottom() + 1.0), rect.max).shrink(4.0);
        let (cols, rows) = (board.pad_cols as usize, board.pad_rows as usize);
        let gap = 4.0;
        let cw = (body.width() - gap * (cols as f32 - 1.0)) / cols as f32;
        let ch = (body.height() - gap * (rows as f32 - 1.0)) / rows as f32;
        let dropped = ui.input(|i| i.raw.dropped_files.clone());
        let hover = crate::ui::file_drop::pointer(ui.ctx());
        let hovering = crate::ui::file_drop::hovering(ui.ctx());
        if hovering {
            ui.ctx().request_repaint();
        }
        for i in 0..board.pad_count().min(board.pads.len()) {
            let (c, r_) = (i % cols, i / cols);
            let r = Rect::from_min_size(
                pos2(
                    body.left() + c as f32 * (cw + gap),
                    body.top() + r_ as f32 * (ch + gap),
                ),
                vec2(cw, ch),
            );
            let resp = ui.interact(r, ui.scope_id().with(("pad", i)), Sense::click());
            let pad = board.pads[i].clone();
            let empty = pad.path.is_empty();
            let missing = !empty && !std::path::Path::new(&pad.path).exists();
            let pad_len = if empty {
                0
            } else {
                track_len_audio(
                    &cx.state.audio,
                    &Track {
                        length_ms: pad.length_ms,
                        ..Track::new(pad.path.clone())
                    },
                    ui.ctx(),
                )
            };
            let progress = cx.state.sound.pad_progress(i, pad_len);
            self.pad_size = r.size();
            let shown = pad.in_state(progress.is_some());
            let tex = shown.image.and_then(|id| self.texture(ui.ctx(), board, id));
            paint_pad(
                ui.painter(),
                r,
                &PadFace {
                    index: i,
                    pad: &shown,
                    tex: tex.as_ref(),
                    progress,
                    missing,
                    hovered: resp.hovered(),
                    len: pad_len,
                },
            );
            let key = format!("sound/pad/{i}");
            let label_ = pad.label();
            let mapped = crate::mapping::button(ui, &resp, &key, progress.is_some(), || {
                (
                    t("Sound").to_string(),
                    tr!("Pad {n}: {name}", n = i + 1, name = label_),
                )
            });
            if resp.clicked() || mapped {
                if empty && !locked && resp.clicked() {
                    if let Some(f) = rfd::FileDialog::new()
                        .add_filter("Audio", &AUDIO_EXT)
                        .pick_file()
                    {
                        board.pads[i].path = f.to_string_lossy().into_owned();
                        board.pads[i].length_ms = 0;
                    }
                } else {
                    cx.state.sound.pad(board, i);
                }
            }
            // Drag a file onto a pad
            if !locked && hovering && hover.is_some_and(|h| r.contains(h)) {
                ui.painter().rect_stroke(
                    r,
                    CornerRadius::same(theme::R_S),
                    Stroke::new(2.0, theme::OK),
                    StrokeKind::Inside,
                );
            }
            if !locked && hover.is_some_and(|h| r.contains(h)) {
                if let Some(path) = dropped
                    .iter()
                    .map(|f| f.path().to_path_buf())
                    .find(|p| !p.as_os_str().is_empty())
                {
                    if is_image(&path) {
                        match prepare_image(&path) {
                            Ok(bytes) => {
                                let id = board.add_image(file_label(&path), bytes);
                                board.pads[i].image = Some(id);
                            }
                            Err(e) => cx.state.message = Some((e, true)),
                        }
                    } else {
                        board.pads[i].path = path.to_string_lossy().into_owned();
                        board.pads[i].length_ms = 0;
                    }
                }
            }
            let mut edit = None;
            menu::context(&resp, |ui| {
                let pad = &mut board.pads[i];
                if menu::item(
                    ui,
                    MenuItem::new(t("Choose file …"))
                        .icon(Icon::FileOpen)
                        .enabled(!locked),
                ) {
                    if let Some(f) = rfd::FileDialog::new()
                        .add_filter("Audio", &AUDIO_EXT)
                        .pick_file()
                    {
                        pad.path = f.to_string_lossy().into_owned();
                        pad.length_ms = 0;
                    }
                }
                if menu::item(
                    ui,
                    MenuItem::new(t("Edit pad …"))
                        .icon(Icon::Edit)
                        .enabled(!locked),
                ) {
                    edit = Some(i);
                }
                ui.add_enabled_ui(!locked, |ui| {
                    ui.horizontal(|ui| {
                        ui.add_space(theme::SP_S);
                        ui.label(RichText::new(t("Name")).color(theme::text_dim()));
                        ui.add(
                            egui::TextEdit::singleline(&mut pad.name)
                                .hint_text(dmxcraft_core::sound::file_name(&pad.path))
                                .desired_width(150.0),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.add_space(theme::SP_S);
                        ui.label(RichText::new(t("Level")).color(theme::text_dim()));
                        let mut v = pad.volume;
                        horizontal_slider(ui, 150.0, &mut v, theme::accent(), false);
                        pad.volume = v;
                        ui.label(
                            RichText::new(format!("{:.0} %", pad.volume * 100.0))
                                .font(theme::caption())
                                .color(theme::text_dim()),
                        );
                    });
                    if let Some(c) = color_swatches(
                        ui,
                        ui.make_persistent_id(("pad_color", i)),
                        pad.color,
                        t("Automatic"),
                    ) {
                        pad.color = c;
                    }
                });
                menu::separator(ui);
                if menu::item(
                    ui,
                    MenuItem::new(t("Repeat"))
                        .checked(pad.repeat)
                        .enabled(!locked),
                ) {
                    pad.repeat = !pad.repeat;
                }
                if menu::item(
                    ui,
                    MenuItem::new(t("Stop other pads"))
                        .checked(pad.exclusive)
                        .enabled(!locked),
                ) {
                    pad.exclusive = !pad.exclusive;
                }
                menu::separator(ui);
                if menu::item(
                    ui,
                    MenuItem::new(t("Clear"))
                        .icon(Icon::Trash)
                        .danger()
                        .enabled(!locked && pad.is_used()),
                ) {
                    *pad = dmxcraft_core::sound::Pad::default();
                }
            });
            if let Some(i) = edit {
                self.edit_pad = Some(i);
                self.edit_playing = false;
            }
        }
    }

    /// Texture of a pad image (cached).
    fn texture(
        &mut self,
        ctx: &egui::Context,
        board: &SoundBoard,
        id: u32,
    ) -> Option<egui::TextureHandle> {
        let img = board.image(id)?;
        let key = (id, img.data.0.as_ptr() as usize);
        if let Some(t) = self.textures.get(&key) {
            return Some(t.clone());
        }
        let rgba = image::load_from_memory(&img.data.0).ok()?.to_rgba8();
        let size = [rgba.width() as usize, rgba.height() as usize];
        let tex = ctx.load_texture(
            format!("pad_image_{id}"),
            egui::ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()),
            egui::TextureOptions::LINEAR,
        );
        self.textures.insert(key, tex.clone());
        Some(tex)
    }

    /// Take over the result of the image dialog.
    fn poll_image(&mut self, cx: &mut ViewCtx<'_>, board: &mut SoundBoard) {
        let Some((i, playing, rx)) = &self.image_dialog else {
            return;
        };
        let Ok(path) = rx.try_recv() else {
            return;
        };
        let (i, playing) = (*i, *playing);
        self.image_dialog = None;
        let Some(path) = path else {
            return;
        };
        match prepare_image(&path) {
            Ok(bytes) => {
                let id = board.add_image(file_label(&path), bytes);
                if let Some(pad) = board.pads.get_mut(i) {
                    if playing {
                        pad.playing.image = Some(id);
                    } else {
                        pad.image = Some(id);
                    }
                }
            }
            Err(e) => cx.state.message = Some((e, true)),
        }
    }

    /// “Edit pad” dialog: preview, look when ready and while playing, sound.
    fn pad_dialog(&mut self, ctx: &egui::Context, board: &mut SoundBoard, locked: bool) {
        let Some(i) = self.edit_pad else {
            return;
        };
        if locked || i >= board.pads.len() {
            self.edit_pad = None;
            return;
        }
        let mut playing = self.edit_playing;
        let tex = board.pads[i]
            .in_state(playing)
            .image
            .and_then(|id| self.texture(ctx, board, id));
        let aspect = if self.pad_size.x > 0.0 {
            (self.pad_size.y / self.pad_size.x).clamp(0.4, 1.5)
        } else {
            0.7
        };
        let title = tr!("Pad {n}", n = i + 1);
        let mut open = true;
        let mut pick_img = false;
        let res = Dialog::new(&title)
            .id("sound_pad_edit")
            .width(640.0)
            .primary(t("Close"))
            .show(ctx, &mut open, |ui, _first| {
                let pad = &mut board.pads[i];
                ui.horizontal_top(|ui| {
                    const PREVIEW_W: f32 = 200.0;
                    let (r, _) =
                        ui.allocate_exact_size(vec2(PREVIEW_W, PREVIEW_W * aspect), Sense::hover());
                    let shown = pad.in_state(playing);
                    paint_pad(
                        ui.painter(),
                        r,
                        &PadFace {
                            index: i,
                            pad: &shown,
                            tex: tex.as_ref(),
                            progress: playing.then_some(0.4),
                            missing: false,
                            hovered: false,
                            len: pad.length_ms,
                        },
                    );
                    ui.add_space(theme::SP_M);
                    ui.vertical(|ui| {
                        let items = [(false, t("Ready")), (true, t("Playing"))];
                        Segmented::new(&items).show(ui, &mut playing);
                        ui.add_space(theme::SP_XS);
                        form(ui, "pad_look", |f| {
                            if playing {
                                let label = pad.label();
                                let off = OffLook {
                                    label: &label,
                                    text_size: pad.text_size,
                                    text_color: pad.text_color,
                                    color: pad.color,
                                };
                                on_look_rows(f, off, &mut pad.playing, ("pad", i), &mut pick_img);
                            } else {
                                pad_look_rows(f, pad, i, &mut pick_img);
                            }
                            f.row(t("Image fit"), |ui| {
                                let items =
                                    [(ImageFit::Fill, t("Fill")), (ImageFit::Fit, t("Fit"))];
                                Segmented::new(&items).show(ui, &mut pad.image_fit);
                            });
                        });
                        ui.add_space(theme::SP_S);
                        ui.separator();
                        ui.add_space(theme::SP_S);
                        form(ui, "pad_sound", |f| {
                            f.row(t("File"), |ui| {
                                if ui.button(t("Choose file …")).clicked() {
                                    if let Some(f) = rfd::FileDialog::new()
                                        .add_filter("Audio", &AUDIO_EXT)
                                        .pick_file()
                                    {
                                        pad.path = f.to_string_lossy().into_owned();
                                        pad.length_ms = 0;
                                    }
                                }
                                ui.label(
                                    RichText::new(dmxcraft_core::sound::file_name(&pad.path))
                                        .color(theme::text_dim()),
                                );
                            });
                            f.row(t("Level"), |ui| {
                                let mut v = pad.volume;
                                horizontal_slider(ui, 160.0, &mut v, theme::accent(), false);
                                pad.volume = v;
                                ui.label(
                                    RichText::new(format!("{:.0} %", pad.volume * 100.0))
                                        .font(theme::caption())
                                        .color(theme::text_dim()),
                                );
                            });
                            f.row(t("Repeat"), |ui| {
                                ui.add(Toggle::new(&mut pad.repeat, ""));
                            });
                            f.row(t("Stop other pads"), |ui| {
                                ui.add(Toggle::new(&mut pad.exclusive, ""));
                            });
                        });
                    });
                });
            });
        self.edit_playing = playing;
        if pick_img {
            self.image_dialog = Some((i, playing, pick_image(ctx)));
        }
        if !open || res.clicked(0) {
            self.edit_pad = None;
        }
    }
}

/// What a pad shows.
struct PadFace<'a> {
    index: usize,
    /// In the look of its state ([`Pad::in_state`]).
    pad: &'a Pad,
    tex: Option<&'a egui::TextureHandle>,
    /// Playing: share played (0–1).
    progress: Option<f32>,
    missing: bool,
    hovered: bool,
    /// Length (0 = unknown).
    len: u64,
}

/// Draw a pad: color or image, label in the middle, status line at the
/// bottom.
fn paint_pad(painter: &egui::Painter, r: Rect, f: &PadFace<'_>) {
    let pad = f.pad;
    let radius = CornerRadius::same(theme::R_S);
    if pad.path.is_empty() && f.tex.is_none() {
        painter.rect_filled(r, radius, theme::surface());
        painter.rect_stroke(
            r,
            radius,
            Stroke::new(1.0, theme::border()),
            StrokeKind::Inside,
        );
        painter.text(
            r.left_top() + vec2(8.0, 8.0),
            Align2::LEFT_TOP,
            t("Empty"),
            theme::body(),
            theme::text_faint(),
        );
        return;
    }
    let pc = pad.color.map_or_else(
        || theme::rgb(theme::ZONE_PALETTE[(f.index + 2) % 8]),
        theme::rgb,
    );
    let bg = if f.hovered {
        theme::raised_hover()
    } else {
        theme::raised()
    };
    painter.rect_filled(r, radius, bg);
    if let Some(tex) = f.tex {
        let alpha = if f.hovered { 0.85 } else { 1.0 };
        match pad.image_fit {
            ImageFit::Fill => paint_cover(painter, r.shrink(1.0), tex, alpha),
            ImageFit::Fit => paint_contain(painter, r.shrink(1.0), tex, alpha),
        }
    }
    if let Some(k) = f.progress {
        painter.rect_filled(
            Rect::from_min_size(r.min, vec2(r.width() * k, r.height())),
            radius,
            pc.gamma_multiply(0.25),
        );
        painter.rect_stroke(r, radius, Stroke::new(1.5, pc), StrokeKind::Inside);
    } else if f.missing {
        painter.rect_stroke(
            r,
            radius,
            Stroke::new(1.0, theme::DANGER),
            StrokeKind::Inside,
        );
    }
    painter.rect_filled(
        Rect::from_min_size(r.left_top() + vec2(8.0, 8.0), vec2(8.0, 8.0)),
        2.0,
        pc,
    );
    // Label in the middle
    let area = Rect::from_min_max(
        r.left_top() + vec2(6.0, 4.0),
        pos2(r.right() - 6.0, r.bottom() - PAD_BAND),
    );
    let label = pad.label();
    let size = if pad.text_size > 0.0 {
        pad.text_size
    } else if icons_only(&label) {
        (area.height().min(area.width()) * 0.5).max(14.0)
    } else {
        (area.height().min(area.width()) * 0.2).clamp(12.0, 26.0)
    };
    let text_color = pad.text_color.map(theme::rgb).unwrap_or_else(|| {
        if f.tex.is_some() {
            Color32::WHITE
        } else {
            theme::text()
        }
    });
    if !label.is_empty() && area.height() > 4.0 {
        let p = painter.with_clip_rect(painter.clip_rect().intersect(area));
        let galley = label_galley(&p, &label, size, text_color, area.width());
        // halign center: the galley is laid out around x = 0
        let pos = pos2(area.center().x, area.center().y - galley.size().y * 0.5);
        if f.tex.is_some() && pad.text_color.is_none() {
            p.galley(
                pos + vec2(1.0, 1.0),
                galley.clone(),
                Color32::from_black_alpha(200),
            );
        }
        p.galley(pos, galley, text_color);
    }
    // Status line; on images on a dark band
    let band = Rect::from_min_max(pos2(r.left(), r.bottom() - PAD_BAND), r.max);
    if f.tex.is_some() {
        painter.rect_filled(
            band.shrink(1.0),
            CornerRadius {
                nw: 0,
                ne: 0,
                sw: theme::R_S,
                se: theme::R_S,
            },
            Color32::from_black_alpha(150),
        );
    }
    let dim = if f.tex.is_some() {
        Color32::from_gray(210)
    } else {
        theme::text_dim()
    };
    let (status, sc) = if pad.path.is_empty() {
        (t("Empty").to_string(), dim)
    } else if f.missing {
        (t("File missing").to_string(), theme::DANGER)
    } else if f.progress.is_some() {
        (t("PLAYING").to_string(), pc)
    } else if pad.repeat {
        (t("Loop").to_string(), dim)
    } else {
        (String::new(), dim)
    };
    painter.text(
        pos2(band.left() + 8.0, band.center().y),
        Align2::LEFT_CENTER,
        status,
        theme::caption(),
        sc,
    );
    if f.len > 0 {
        painter.text(
            pos2(band.right() - 8.0, band.center().y),
            Align2::RIGHT_CENTER,
            short(f.len),
            theme::caption(),
            dim,
        );
    }
}

/// Rows of the ready look of a pad.
fn pad_look_rows(
    f: &mut crate::ui::widgets::dialog::Form<'_>,
    pad: &mut Pad,
    i: usize,
    pick_img: &mut bool,
) {
    f.row(t("Label"), |ui| {
        ui.add(
            egui::TextEdit::multiline(&mut pad.name)
                .desired_rows(1)
                .desired_width(ui.available_width())
                .hint_text(dmxcraft_core::sound::file_name(&pad.path)),
        );
    });
    f.row(t("Text size"), |ui| {
        ui.add(text_size_value(&mut pad.text_size));
    });
    f.tall_row(t("Text colour"), |ui| {
        swatch_row(ui, &mut pad.text_color, true);
    });
    f.tall_row(t("Color"), |ui| {
        swatch_row(ui, &mut pad.color, true);
    });
    f.row(t("Icon"), |ui| {
        let mut pick = None;
        icon_picker(ui, ("pad_icon", i), &mut pick);
        if let Some(name) = pick {
            // the file name becomes text, so it is not lost
            if pad.name.is_empty() {
                pad.name = pad.label();
            }
            push_icon(&mut pad.name, &name);
        }
    });
    f.row(t("Image"), |ui| {
        if ui.button(t("Load …")).clicked() {
            *pick_img = true;
        }
        if pad.image.is_some() && ui.button(t("Remove")).clicked() {
            pad.image = None;
        }
    });
}

fn is_image(path: &std::path::Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| IMAGE_EXT.contains(&e.to_ascii_lowercase().as_str()))
}

fn file_label(path: &std::path::Path) -> String {
    path.file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned())
}

/// Evaluate mapped keys/MIDI even when the tab is not open.
pub fn poll(ctx: &egui::Context, board: &SoundBoard, sp: &mut SoundPlayer) {
    use crate::mapping::poll as fired;
    for d in 0..board.decks.len().min(2) {
        let state = sp.state(d);
        let playing = matches!(state, DeckState::Playing | DeckState::Fading);
        if fired(ctx, &format!("sound/deck/{d}/play"), playing) {
            sp.play_pause(board, d);
        }
        if fired(ctx, &format!("sound/deck/{d}/stop"), false) {
            sp.stop(d);
        }
        if fired(ctx, &format!("sound/deck/{d}/start"), false) {
            sp.rewind(d);
        }
        if fired(ctx, &format!("sound/deck/{d}/cue"), false) {
            sp.cue(d);
        }
        if fired(
            ctx,
            &format!("sound/deck/{d}/fade"),
            state == DeckState::Fading,
        ) {
            sp.fade_out(board, d);
        }
    }
    if fired(ctx, "sound/xfade", sp.xfading()) {
        sp.crossfade(board);
    }
    if fired(ctx, "sound/pads/stop", false) {
        sp.stop_pads();
    }
    for i in 0..board.pad_count().min(board.pads.len()) {
        let running = sp.pad_progress(i, 1).is_some();
        if fired(ctx, &format!("sound/pad/{i}"), running) {
            sp.pad(board, i);
        }
    }
}
