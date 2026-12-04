//! File › Import scenes …: pick scenes (or whole banks) of another show
//! file and copy them into the open show. The matching of the fixtures and
//! the copying live in `dmxcraft_core::import`; this is only the dialog.

use std::collections::BTreeSet;

use dmxcraft_core::import::{self, FixtureMatch, ImportTarget};
use dmxcraft_core::{Engine, Scene, SceneId, SceneKind, Show, ZoneId};
use eframe::egui::{self, pos2, vec2, Align, Align2, Layout, Rect, Sense, Stroke, Ui};

use crate::i18n::t;
use crate::state::{AppState, Focus, Mode};
use crate::ui::theme;
use crate::ui::widgets::dialog::INPUT_H;
use crate::ui::widgets::{text_field, Dialog, Icon, IconButton};

/// Height of a row in the scene list (banks and scenes alike).
const ROW_H: f32 = 26.0;
const MARK: f32 = 14.0;
const INDENT: f32 = 22.0;
/// Height of the list of unmatched fixtures.
const DETAILS_H: f32 = 64.0;

/// Selection state of a row.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Mark {
    Off,
    /// Bank: some of its scenes.
    Part,
    On,
}

/// The other show while the dialog is open.
struct Session {
    other: Show,
    matching: FixtureMatch,
    /// Selected scenes (IDs of the other show).
    chosen: BTreeSet<SceneId>,
    search: String,
    /// The search field has the keyboard (as of the last frame).
    search_focused: bool,
    collapsed: BTreeSet<ZoneId>,
    /// `None` = new banks named after the banks the scenes come from.
    target: Option<ZoneId>,
    unmatched_open: bool,
}

/// “Import scenes” dialog (closed while `session` is empty).
#[derive(Default)]
pub struct SceneImport {
    session: Option<Session>,
}

/// One line of the list.
enum Row<'a> {
    Bank {
        id: ZoneId,
        name: &'a str,
        color: egui::Color32,
        /// Its scenes that pass the search.
        scenes: Vec<SceneId>,
        total: usize,
    },
    Scene {
        scene: &'a Scene,
        color: egui::Color32,
    },
}

impl SceneImport {
    /// Reads the show file and opens the dialog.
    pub fn open(&mut self, path: &str, e: &Engine, state: &mut AppState) {
        if state.locked {
            return;
        }
        match Show::load(path) {
            Ok(mut other) => {
                // as the scene grid does for older files: every scene has a bank
                let name = other.name.clone();
                other.adopt_free_scenes(name);
                let matching = import::match_fixtures(e.show(), &other);
                self.session = Some(Session {
                    other,
                    matching,
                    chosen: BTreeSet::new(),
                    search: String::new(),
                    search_focused: false,
                    collapsed: BTreeSet::new(),
                    target: None,
                    unmatched_open: false,
                });
            }
            Err(err) => state.error(format!("{path}: {err}")),
        }
    }

    pub fn show(&mut self, ctx: &egui::Context, e: &mut Engine, state: &mut AppState) {
        let Some(s) = self.session.as_mut() else {
            return;
        };
        if state.locked {
            self.session = None;
            return;
        }
        // the chosen bank may have been deleted meanwhile (undo, MCP)
        if s.target.is_some_and(|z| e.show().zone(z).is_none()) {
            s.target = None;
        }
        // Enter while typing a search belongs to the field, not to “Import”
        if s.search_focused {
            ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Enter));
        }
        let mut open = true;
        let res = Dialog::new(t("Import scenes"))
            .id("import_scenes")
            .resizable([620.0, 560.0])
            .cancel(t("Cancel"))
            .primary_if(t("Import"), !s.chosen.is_empty())
            .show(ctx, &mut open, |ui, first| body(ui, s, e.show(), first));
        if res.clicked(1) && !s.chosen.is_empty() {
            // the patch may have changed since the file was read
            s.matching = import::match_fixtures(e.show(), &s.other);
            let selection: Vec<SceneId> = s.chosen.iter().copied().collect();
            let target = s.target.map_or(ImportTarget::NewBank, ImportTarget::Bank);
            let report =
                import::import_scenes(e.show_mut(), &s.other, &selection, &s.matching, target);
            finish(e.show(), state, &report);
            open = false;
        }
        if !open {
            self.session = None;
        }
    }
}

/// After the import: show and select the new scenes, say what happened.
fn finish(show: &Show, state: &mut AppState, report: &import::ImportReport) {
    state.mode = Mode::Control;
    state.selected_scenes = report.scenes.iter().copied().collect();
    state.scene_anchor = report.scenes.first().copied();
    state.selected_group = None;
    state.focus = Focus::Scenes;
    // one bank: show it; several: show all
    let banks: BTreeSet<ZoneId> = report
        .scenes
        .iter()
        .filter_map(|id| show.scene(*id)?.zone)
        .collect();
    state.request_bank = Some(if banks.len() == 1 {
        banks.first().copied()
    } else {
        None
    });
    // missing media of imported SUPER SCENES: the title bar warns right away
    state.missing.check(show, true);

    let mut msg = if report.dependencies.is_empty() {
        tr!("Scenes imported: {n}", n = report.scenes.len())
    } else {
        tr!(
            "Scenes imported: {n}, used by them: {d}",
            n = report.scenes.len(),
            d = report.dependencies.len()
        )
    };
    let dropped = report.values_dropped + report.effect_fixtures_dropped;
    if dropped > 0 {
        msg = tr!(
            "{msg} · values without a matching fixture: {v}",
            msg = msg,
            v = dropped
        );
    }
    state.info(msg);
}

/// Rows of the list for the current search (banks without a hit drop out).
fn rows<'a>(s: &'a Session) -> Vec<Row<'a>> {
    let query = s.search.trim().to_lowercase();
    let searching = !query.is_empty();
    let other = &s.other;
    let mut out = Vec::new();
    for zone in &other.zones {
        let all: Vec<&Scene> = other
            .scenes
            .iter()
            .filter(|sc| sc.zone == Some(zone.id))
            .collect();
        // a hit on the bank name shows the whole bank
        let whole_bank = !searching || zone.name.to_lowercase().contains(&query);
        let shown: Vec<&Scene> = all
            .iter()
            .copied()
            .filter(|sc| whole_bank || sc.name.to_lowercase().contains(&query))
            .collect();
        if shown.is_empty() {
            continue;
        }
        let color = theme::zone_color(other, Some(zone.id));
        out.push(Row::Bank {
            id: zone.id,
            name: &zone.name,
            color,
            scenes: shown.iter().map(|sc| sc.id).collect(),
            total: all.len(),
        });
        if searching || !s.collapsed.contains(&zone.id) {
            out.extend(shown.into_iter().map(|scene| Row::Scene {
                scene,
                color: scene.color.map_or(color, theme::rgb),
            }));
        }
    }
    out
}

fn body(ui: &mut Ui, s: &mut Session, current: &Show, first: bool) {
    // Search on top, the number of selected scenes next to it
    ui.horizontal(|ui| {
        let count = tr!(
            "{n} of {m} scenes selected",
            n = s.chosen.len(),
            m = s.other.scenes.len()
        );
        let count_w = ui
            .painter()
            .layout_no_wrap(count.clone(), theme::body(), theme::text_dim())
            .size()
            .x;
        let field = ui.add(
            text_field(&mut s.search)
                .hint_text(t("Search"))
                .desired_width((ui.available_width() - count_w - theme::SP_M).max(80.0)),
        );
        if first {
            field.request_focus();
        }
        s.search_focused = field.has_focus();
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.label(egui::RichText::new(count).color(theme::text_dim()));
        });
    });
    ui.add_space(theme::SP_XS);

    // The list takes what is left above the two lines below it: the target
    // bank and the fixture match (with its details on demand)
    let gap = ui.spacing().item_spacing.y;
    let details = s.unmatched_open && s.matching.matched() < s.matching.total();
    let below = theme::SP_XS + 1.0 + gap + INPUT_H + gap + ROW_H + gap;
    let below = below + if details { DETAILS_H + gap } else { 0.0 };
    let list_h = (ui.available_height() - below).max(3.0 * ROW_H);
    ui.allocate_ui(vec2(ui.available_width(), list_h), |ui| list(ui, s));
    ui.add_space(theme::SP_XS);
    let (line, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.0), Sense::hover());
    ui.painter().hline(
        line.x_range(),
        line.center().y,
        Stroke::new(1.0, theme::border()),
    );
    target_row(ui, s, current);
    summary(ui, s);
}

/// “12 of 14 fixtures matched”, with the unmatched ones on demand.
fn summary(ui: &mut Ui, s: &mut Session) {
    let unmatched: Vec<&str> = s.matching.unmatched().map(|e| e.name.as_str()).collect();
    ui.horizontal(|ui| {
        ui.set_height(ROW_H);
        let text = tr!(
            "{n} of {m} fixtures matched",
            n = s.matching.matched(),
            m = s.matching.total()
        );
        if unmatched.is_empty() {
            ui.add_space(INDENT);
            ui.label(egui::RichText::new(text).color(theme::text_dim()));
            return;
        }
        let icon = if s.unmatched_open {
            Icon::ChevronDown
        } else {
            Icon::ChevronRight
        };
        ui.spacing_mut().item_spacing.x = INDENT - 18.0;
        let a = ui.add(IconButton::new(icon).size(18.0).flat());
        let b = ui
            .add(
                egui::Label::new(egui::RichText::new(text).color(theme::text_dim()))
                    .sense(Sense::click()),
            )
            .on_hover_text(t("Values of fixtures without a match are not imported"));
        if a.clicked() || b.clicked() {
            s.unmatched_open = !s.unmatched_open;
        }
    });
    if s.unmatched_open && !unmatched.is_empty() {
        egui::ScrollArea::vertical()
            .id_salt("import_unmatched")
            .max_height(DETAILS_H)
            .auto_shrink([false, false])
            .show(ui, |ui| {
                let names = egui::RichText::new(unmatched.join(", ")).color(theme::text_dim());
                ui.horizontal_wrapped(|ui| {
                    ui.add_space(INDENT);
                    ui.label(names);
                });
            });
    }
}

/// “Into bank: [New bank / existing bank]”.
fn target_row(ui: &mut Ui, s: &mut Session, current: &Show) {
    ui.horizontal(|ui| {
        ui.set_height(INPUT_H);
        ui.add_space(INDENT);
        ui.label(egui::RichText::new(t("Into bank")).color(theme::text_dim()));
        let selected = s
            .target
            .and_then(|z| current.zone(z))
            .map_or_else(|| t("New bank").to_string(), |z| z.name.clone());
        egui::ComboBox::from_id_salt("import_target_bank")
            .selected_text(selected)
            .width(220.0)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut s.target, None, t("New bank"));
                // hidden banks would hide the imported scenes too
                for z in current.zones.iter().filter(|z| !z.hidden) {
                    ui.selectable_value(&mut s.target, Some(z.id), &z.name);
                }
            })
            .response
            .on_hover_text(t(
                "New bank: one per bank the scenes come from, with the same name",
            ));
    });
}

/// The banks of the other show with their scenes.
fn list(ui: &mut Ui, s: &mut Session) {
    // (bank to fold, scenes to switch, switch on)
    let mut fold = None;
    let mut switch: Option<(Vec<SceneId>, bool)> = None;
    {
        let rows = rows(s);
        let searching = !s.search.trim().is_empty();
        egui::ScrollArea::vertical()
            .id_salt("import_scene_list")
            .auto_shrink([false, false])
            .show_rows(ui, ROW_H, rows.len(), |ui, range| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for row in &rows[range] {
                    match row {
                        Row::Bank {
                            id,
                            name,
                            color,
                            scenes,
                            total,
                        } => {
                            let on = scenes.iter().filter(|x| s.chosen.contains(x)).count();
                            let mark = match on {
                                0 => Mark::Off,
                                n if n == scenes.len() => Mark::On,
                                _ => Mark::Part,
                            };
                            let open = searching || !s.collapsed.contains(id);
                            let (clicked, folded) =
                                bank_row(ui, name, *color, mark, open, !searching, on, *total);
                            if folded {
                                fold = Some(*id);
                            }
                            if clicked {
                                switch = Some((scenes.clone(), mark != Mark::On));
                            }
                        }
                        Row::Scene { scene, color } => {
                            let on = s.chosen.contains(&scene.id);
                            if scene_row(ui, scene, *color, on) {
                                switch = Some((vec![scene.id], !on));
                            }
                        }
                    }
                }
            });
    }
    if let Some(id) = fold {
        if !s.collapsed.remove(&id) {
            s.collapsed.insert(id);
        }
    }
    if let Some((ids, on)) = switch {
        for id in ids {
            if on {
                s.chosen.insert(id);
            } else {
                s.chosen.remove(&id);
            }
        }
    }
}

/// Background of a row and its response.
fn row_base(ui: &mut Ui, on: bool) -> (Rect, egui::Response) {
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
    let fill = if resp.hovered() {
        Some(theme::raised_hover())
    } else if on {
        Some(theme::raised())
    } else {
        None
    };
    if let Some(fill) = fill {
        ui.painter()
            .rect_filled(rect.shrink2(vec2(0.0, 1.0)), theme::R_S, fill);
    }
    (rect, resp)
}

/// Selection mark: empty, partly (bank) or selected.
fn paint_mark(ui: &Ui, center: egui::Pos2, mark: Mark, hovered: bool) {
    let rect = Rect::from_center_size(center, egui::Vec2::splat(MARK));
    let p = ui.painter();
    match mark {
        Mark::Off => {
            p.rect_filled(rect, 3.0, theme::bg());
            let edge = if hovered {
                theme::text_dim()
            } else {
                theme::text_faint()
            };
            p.rect_stroke(rect, 3.0, Stroke::new(1.0, edge), egui::StrokeKind::Inside);
        }
        Mark::Part => {
            p.rect_filled(rect, 3.0, theme::accent_dim());
            p.line_segment(
                [
                    pos2(rect.left() + 3.5, center.y),
                    pos2(rect.right() - 3.5, center.y),
                ],
                Stroke::new(1.8, theme::accent()),
            );
        }
        Mark::On => {
            p.rect_filled(rect, 3.0, theme::accent());
            let s = MARK * 0.5;
            p.add(egui::Shape::line(
                vec![
                    pos2(center.x - s * 0.5, center.y),
                    pos2(center.x - s * 0.12, center.y + s * 0.4),
                    pos2(center.x + s * 0.55, center.y - s * 0.45),
                ],
                Stroke::new(1.8, theme::bg()),
            ));
        }
    }
}

/// Bank line: fold arrow, mark, name, “selected / all”. Returns (clicked,
/// fold arrow clicked).
#[allow(clippy::too_many_arguments)]
fn bank_row(
    ui: &mut Ui,
    name: &str,
    color: egui::Color32,
    mark: Mark,
    open: bool,
    can_fold: bool,
    on: usize,
    total: usize,
) -> (bool, bool) {
    let (rect, resp) = row_base(ui, false);
    let arrow_rect = Rect::from_center_size(
        pos2(rect.left() + INDENT / 2.0, rect.center().y),
        egui::Vec2::splat(18.0),
    );
    // above the row, so the arrow gets its own click
    let arrow = ui.interact(arrow_rect, resp.id.with("fold"), Sense::click());
    let icon = if open {
        Icon::ChevronDown
    } else {
        Icon::ChevronRight
    };
    let arrow_color = if !can_fold {
        theme::text_faint()
    } else if arrow.hovered() {
        theme::text()
    } else {
        theme::text_dim()
    };
    // same size as the arrows of the folding sections elsewhere
    icon.paint(ui.painter(), arrow_rect.shrink(6.0), arrow_color);
    let x = rect.left() + INDENT + MARK / 2.0;
    paint_mark(ui, pos2(x, rect.center().y), mark, resp.hovered());
    let count = ui.painter().text(
        pos2(rect.right() - theme::SP_S, rect.center().y),
        Align2::RIGHT_CENTER,
        format!("{on} / {total}"),
        theme::caption(),
        theme::text_dim(),
    );
    let name_clip = Rect::from_min_max(
        pos2(x + MARK / 2.0 + theme::SP_S, rect.top()),
        pos2(count.left() - theme::SP_S, rect.bottom()),
    );
    ui.painter().with_clip_rect(name_clip).text(
        name_clip.left_center(),
        Align2::LEFT_CENTER,
        name.to_uppercase(),
        theme::heading_font(),
        theme::ink(color),
    );
    let folded = can_fold && arrow.clicked();
    (resp.clicked() && !folded, folded)
}

/// Scene line: mark, name in the scene color, kind as in the scene grid.
fn scene_row(ui: &mut Ui, scene: &Scene, color: egui::Color32, on: bool) -> bool {
    let (rect, resp) = row_base(ui, on);
    let x = rect.left() + 2.0 * INDENT + MARK / 2.0;
    let mark = if on { Mark::On } else { Mark::Off };
    paint_mark(ui, pos2(x, rect.center().y), mark, resp.hovered());

    // right: kind in upper case, before it the icons of the scene card
    let kind = match scene.kind() {
        SceneKind::Super => t("SUPER SCENE").to_string(),
        SceneKind::Fx => t("FX").to_string(),
        SceneKind::Static if scene.steps.len() > 1 => {
            tr!("SEQUENCE · {n} STEPS", n = scene.steps.len())
        }
        SceneKind::Static => t("STATIC").to_string(),
    };
    let p = ui.painter();
    let kind_rect = p.text(
        pos2(rect.right() - theme::SP_S, rect.center().y),
        Align2::RIGHT_CENTER,
        kind,
        theme::heading_font(),
        theme::text_dim(),
    );
    let mut icon_x = kind_rect.left() - theme::SP_S - 6.5;
    let mut icon = |i: Icon, c: egui::Color32| {
        i.paint(
            p,
            Rect::from_center_size(pos2(icon_x, rect.center().y), egui::Vec2::splat(13.0)),
            c,
        );
        icon_x -= 18.0;
    };
    if scene.kind() == SceneKind::Super {
        icon(Icon::Music, color);
    } else if scene.steps.len() > 1 {
        icon(Icon::Reset, theme::text_faint());
    }
    if scene.settings.flash {
        icon(Icon::Lightning, theme::WARN);
    }
    let name_clip = Rect::from_min_max(
        pos2(x + MARK / 2.0 + theme::SP_S, rect.top()),
        pos2(icon_x + 6.5 - theme::SP_XS, rect.bottom()),
    );
    p.with_clip_rect(name_clip).text(
        name_clip.left_center(),
        Align2::LEFT_CENTER,
        &scene.name,
        theme::body(),
        theme::ink(color),
    );
    resp.clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use dmxcraft_core::Step;

    fn session() -> Session {
        let mut other = Show::new("Other", 8);
        let colors = other.add_zone("Colors");
        let moves = other.add_zone("Moves");
        for name in ["Red", "Blue", "Dark blue"] {
            other.add_scene(name, Some(colors), vec![Step::new(Vec::new())]);
        }
        other.add_scene("Circle", Some(moves), vec![Step::new(Vec::new())]);
        other.add_zone("Empty");
        Session {
            matching: import::match_fixtures(&Show::default(), &other),
            other,
            chosen: BTreeSet::new(),
            search: String::new(),
            search_focused: false,
            collapsed: BTreeSet::new(),
            target: None,
            unmatched_open: false,
        }
    }

    fn labels(s: &Session) -> Vec<String> {
        rows(s)
            .iter()
            .map(|r| match r {
                Row::Bank { name, scenes, .. } => format!("[{name} {}]", scenes.len()),
                Row::Scene { scene, .. } => scene.name.clone(),
            })
            .collect()
    }

    /// Headless run of the dialog: frames with pointer events, the painted
    /// texts with their rectangles as the “screenshot”.
    struct Desk {
        ctx: egui::Context,
        time: f64,
        engine: Engine,
        state: AppState,
        dialog: SceneImport,
    }

    impl Desk {
        fn frame(&mut self, events: Vec<egui::Event>) -> Vec<(String, Rect)> {
            self.time += 1.0 / 60.0;
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1280.0, 800.0))),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            let (dialog, engine, state) = (&mut self.dialog, &mut self.engine, &mut self.state);
            let out = self
                .ctx
                .run_pass(input, |ctx| dialog.show(ctx, engine, state));
            fn walk(shape: &egui::Shape, clip: Rect, out: &mut Vec<(String, Rect)>) {
                match shape {
                    egui::Shape::Vec(list) => list.iter().for_each(|s| walk(s, clip, out)),
                    egui::Shape::Text(text) => {
                        let rect = text.visual_bounding_rect().intersect(clip);
                        if rect.is_positive() {
                            out.push((text.galley.text().to_string(), rect));
                        }
                    }
                    _ => {}
                }
            }
            let mut texts = Vec::new();
            for clipped in &out.shapes {
                walk(&clipped.shape, clipped.clip_rect, &mut texts);
            }
            // nothing is rendered here
            out.drop_without_applying_deltas();
            texts
        }

        /// Frames until the window has its size.
        fn settle(&mut self) -> Vec<(String, Rect)> {
            for _ in 0..4 {
                self.frame(Vec::new());
            }
            self.frame(Vec::new())
        }

        fn click(&mut self, pos: egui::Pos2) -> Vec<(String, Rect)> {
            let button = |pressed| egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            };
            self.frame(vec![egui::Event::PointerMoved(pos)]);
            self.frame(vec![button(true)]);
            self.frame(vec![button(false)]);
            self.settle()
        }
    }

    fn find(texts: &[(String, Rect)], text: &str) -> Rect {
        let hits: Vec<Rect> = texts
            .iter()
            .filter(|(s, _)| s == text)
            .map(|(_, r)| *r)
            .collect();
        assert_eq!(hits.len(), 1, "“{text}” once in {texts:#?}");
        hits[0]
    }

    #[test]
    fn dialog_selects_imports_and_is_one_undo_step() {
        use crate::history::{History, Snapshot};
        use dmxcraft_core::ChannelValue;

        let value = |fixture, value| ChannelValue {
            fixture,
            channel: 0,
            value,
        };
        // the other show: two PARs and a laser the open show does not have
        let mut other = Show::new("Other", 8);
        other.fixture_types = dmxcraft_core::library::builtin_fixture_types();
        let par1 = other.add_fixture("PAR 1", "generic/rgb-3ch", 0, 1).unwrap();
        let par2 = other.add_fixture("PAR 2", "generic/rgb-3ch", 0, 4).unwrap();
        let laser = other
            .add_fixture("Laser", "generic/dimmer-1ch", 0, 100)
            .unwrap();
        let colors = other.add_zone("Colors");
        let moves = other.add_zone("Moves");
        for (name, v) in [("Red", 255), ("Blue", 100), ("Dark blue", 30)] {
            let values = vec![value(par1, v), value(par2, v), value(laser, v)];
            other.add_scene(name, Some(colors), vec![Step::new(values)]);
        }
        let seq = other.add_scene(
            "Circle",
            Some(moves),
            vec![Step::new(vec![value(par1, 1)]), Step::new(Vec::new())],
        );
        other.scene_mut(seq).unwrap().settings.flash = true;
        let path = std::env::temp_dir().join("dmxcraft_scene_import_ui.dmxcraft");
        other.save(&path).unwrap();

        // the open show: the PARs at the same addresses, one own scene
        let mut show = Show::new("Mine", 8);
        show.fixture_types = dmxcraft_core::library::builtin_fixture_types();
        show.add_fixture("Left", "generic/rgb-3ch", 0, 1).unwrap();
        show.add_fixture("Right", "generic/rgb-3ch", 0, 4).unwrap();
        let own = show.add_zone("Own");
        show.add_scene("Mine", Some(own), vec![Step::new(Vec::new())]);
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut desk = Desk {
            ctx,
            time: 0.0,
            engine: Engine::new(show),
            state: AppState::new(String::new()),
            dialog: SceneImport::default(),
        };
        let mut history = History::default();
        history.reset(&Snapshot::of(&desk.engine));

        desk.dialog
            .open(&path.to_string_lossy(), &desk.engine, &mut desk.state);
        let _ = std::fs::remove_file(&path);
        let texts = desk.settle();
        if std::env::var_os("DMXCRAFT_DUMP_UI").is_some() {
            for (text, rect) in &texts {
                println!("{rect:?}  {text:?}");
            }
        }

        // everything is there, from top to bottom, inside the window
        let title = find(&texts, "IMPORT SCENES");
        let count = find(&texts, "0 of 4 scenes selected");
        let bank = find(&texts, "COLORS");
        let red = find(&texts, "Red");
        let circle = find(&texts, "Circle");
        // a sequence is labeled as in the scene grid
        find(&texts, "FX");
        find(&texts, "0 / 3");
        let into = find(&texts, "Into bank");
        find(&texts, "New bank");
        let matched = find(&texts, "2 of 3 fixtures matched");
        let import = find(&texts, "IMPORT");
        let cancel = find(&texts, "CANCEL");
        let order = [title, count, bank, red, circle, into, matched, import];
        for pair in order.windows(2) {
            assert!(
                pair[0].bottom() <= pair[1].top(),
                "{:?} above {:?}",
                pair[0],
                pair[1]
            );
        }
        assert!(cancel.right() < import.left(), "main action far right");
        assert!(bank.left() < red.left(), "scenes are indented");
        assert!(
            !texts.iter().any(|(s, _)| s == "Laser"),
            "unmatched fixtures only on demand"
        );

        // “Import” does nothing while nothing is selected
        desk.click(import.center());
        assert!(desk.dialog.session.is_some());
        assert_eq!(desk.engine.show().scenes.len(), 1);

        // the bank row selects all its scenes, a scene row switches one
        let texts = desk.click(bank.center());
        find(&texts, "3 of 4 scenes selected");
        find(&texts, "3 / 3");
        let texts = desk.click(find(&texts, "Dark blue").center());
        find(&texts, "2 of 4 scenes selected");
        find(&texts, "2 / 3");

        // the unmatched fixtures open below their line, above the footer
        let texts = desk.click(matched.center());
        let laser_text = find(&texts, "Laser");
        let matched = find(&texts, "2 of 3 fixtures matched");
        let import = find(&texts, "IMPORT");
        assert!(matched.bottom() <= laser_text.top() && laser_text.bottom() <= import.top());
        assert!(find(&texts, "Into bank").bottom() <= matched.top());
        find(&texts, "Circle");

        // import: dialog closes, scenes are there, selected and shown
        desk.click(import.center());
        assert!(desk.dialog.session.is_none());
        let show = desk.engine.show();
        let names: Vec<&str> = show.scenes.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Mine", "Red", "Blue"]);
        let new_bank = show.scenes[1].zone.unwrap();
        assert_eq!(show.zone(new_bank).unwrap().name, "Colors");
        assert_eq!(
            desk.state.selected_scenes,
            show.scenes[1..].iter().map(|s| s.id).collect()
        );
        assert_eq!(desk.state.request_bank, Some(Some(new_bank)));
        assert_eq!(desk.state.mode, Mode::Control);
        // PAR values arrive on the fixtures at the same addresses, the laser's are gone
        assert_eq!(show.scenes[1].steps[0].values.len(), 2);
        assert_eq!(
            desk.state.current_message(),
            Some((
                "Scenes imported: 2 · values without a matching fixture: 2",
                false
            ))
        );

        // one step back removes the whole import
        history.track(&mut desk.engine, false);
        let before = history.undo(&Snapshot::of(&desk.engine)).unwrap();
        before.restore(&mut desk.engine);
        assert_eq!(desk.engine.show().scenes.len(), 1);
        assert_eq!(desk.engine.show().zones.len(), 1);
        assert!(!history.can_undo());
    }

    #[test]
    fn list_follows_search_and_folding() {
        let mut s = session();
        // banks without scenes are left out
        assert_eq!(
            labels(&s),
            [
                "[Colors 3]",
                "Red",
                "Blue",
                "Dark blue",
                "[Moves 1]",
                "Circle"
            ]
        );
        let colors = s.other.zones[0].id;
        s.collapsed.insert(colors);
        assert_eq!(labels(&s), ["[Colors 3]", "[Moves 1]", "Circle"]);
        // searching ignores folding; the bank row covers the hits only
        s.search = " BLUE".into();
        assert_eq!(labels(&s), ["[Colors 2]", "Blue", "Dark blue"]);
        // a bank name shows the whole bank
        s.search = "moves".into();
        assert_eq!(labels(&s), ["[Moves 1]", "Circle"]);
        s.search = "nothing".into();
        assert!(labels(&s).is_empty());
    }
}
