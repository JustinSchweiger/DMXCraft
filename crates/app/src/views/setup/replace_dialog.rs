//! SETUP → “Replace fixture”: choose another fixture type (or another mode)
//! in the library and see what happens to the programming before replacing.
//! The work is done by `dmxcraft_core::replace`; replacing is one undo step.

use dmxcraft_core::replace::{
    apply_to_engine, plan_replace, FunctionReport, ReplaceError, ReplacePlan, Status, Target,
};
use dmxcraft_core::{FixtureId, Show};
use eframe::egui::{self, vec2, Align, Layout, RichText};

use crate::i18n::t;
use crate::ui::theme;
use crate::ui::widgets::{fold_section, Dialog};
use crate::views::setup::library_panel::LibraryPanel;
use crate::views::ViewCtx;

/// Width of the library on the left.
const PICKER_W: f32 = 340.0;
/// Width of the function names in the summary.
const FUNCTION_W: f32 = 170.0;
/// At most this many address changes are listed.
const MAX_MOVES: usize = 6;

struct Open {
    ids: Vec<FixtureId>,
    /// The library of the SETUP page, as a picker with its own search.
    picker: LibraryPanel,
    /// Plan for the chosen type (its key).
    plan: Option<(String, Result<ReplacePlan, ReplaceError>)>,
}

#[derive(Default)]
pub struct ReplaceDialog {
    open: Option<Open>,
}

impl ReplaceDialog {
    pub fn ui(&mut self, ctx: &egui::Context, cx: &mut ViewCtx<'_>) {
        if let Some(ids) = cx.state.replace_request.take() {
            self.open = Some(Open {
                ids,
                picker: LibraryPanel::default(),
                plan: None,
            });
        }
        let Some(d) = &mut self.open else {
            return;
        };
        // fixtures deleted in the meantime (undo, MCP) drop out
        d.ids.retain(|id| cx.engine.show().fixture(*id).is_some());
        if cx.state.locked || d.ids.is_empty() {
            self.open = None;
            return;
        }

        let ready = matches!(&d.plan, Some((_, Ok(_))));
        let title = if d.ids.len() == 1 {
            t("Replace fixture")
        } else {
            t("Replace fixtures")
        };
        let mut open = true;
        let res = Dialog::new(title)
            .id("replace_fixture")
            .resizable([880.0, 540.0])
            // Enter belongs to the search field
            .keep_on_enter()
            .cancel(t("Cancel"))
            .primary_if(t("Replace"), ready)
            .show(ctx, &mut open, |ui, first| {
                let Open { ids, picker, plan } = &mut *d;
                let h = ui.available_height();
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = theme::SP_S;
                    ui.allocate_ui_with_layout(
                        vec2(PICKER_W, h),
                        Layout::top_down(Align::Min),
                        |ui| {
                            let chosen = picker.picker(ui, cx.engine, cx.state, first);
                            match chosen {
                                Some(ty) if plan.as_ref().is_none_or(|(key, _)| *key != ty.key) => {
                                    let p = plan_replace(cx.engine.show(), ids, ty);
                                    *plan = Some((ty.key.clone(), p));
                                }
                                Some(_) => {}
                                None => *plan = None,
                            }
                        },
                    );
                    ui.separator();
                    ui.allocate_ui_with_layout(
                        vec2(ui.available_width(), h),
                        Layout::top_down(Align::Min),
                        |ui| {
                            egui::ScrollArea::vertical()
                                .id_salt("replace_summary")
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    summary(
                                        ui,
                                        cx.engine.show(),
                                        ids,
                                        plan.as_ref().map(|(_, p)| p),
                                    );
                                });
                        },
                    );
                });
            });

        let mut close = !open;
        if res.clicked(1) {
            // plan again: the show may have changed while the dialog was open
            if let Some(ty) = d.picker.chosen() {
                match plan_replace(cx.engine.show(), &d.ids, ty) {
                    Ok(plan) => {
                        apply_to_engine(cx.engine, &plan);
                        // edit mode: load the translated step, not the old values
                        cx.state.edit_reload = true;
                        cx.state.info(tr!(
                            "{n} fixture(s) replaced by “{v}”",
                            n = plan.items.len(),
                            v = plan.new_type.display_name()
                        ));
                        close = true;
                    }
                    Err(e) => d.plan = Some((ty.key.clone(), Err(e))),
                }
            }
        }
        if close {
            self.open = None;
        }
    }
}

fn dim(text: impl Into<String>) -> RichText {
    RichText::new(text).color(theme::text_dim())
}

fn status_text(s: Status) -> (&'static str, egui::Color32) {
    match s {
        Status::Carried => (t("Carried over"), theme::OK),
        Status::Approximated => (t("Approximated"), theme::WARN),
        Status::Dropped => (t("Not carried over"), theme::DANGER),
    }
}

fn error_text(e: &ReplaceError) -> String {
    match e {
        ReplaceError::NothingToReplace => t("The fixtures already have this type").to_string(),
        ReplaceError::BadType => t("This fixture type has no usable channels").to_string(),
        ReplaceError::NoRoom { name, universe } => tr!(
            "No free range for “{name}” in universe {universe}",
            name = name,
            universe = universe
        ),
    }
}

/// Right side: what is replaced and, once a type is chosen, what happens.
fn summary(
    ui: &mut egui::Ui,
    show: &Show,
    ids: &[FixtureId],
    plan: Option<&Result<ReplacePlan, ReplaceError>>,
) {
    let fixtures: Vec<&dmxcraft_core::Fixture> =
        ids.iter().filter_map(|id| show.fixture(*id)).collect();
    let what = match fixtures.as_slice() {
        [f] => f.name.clone(),
        all => tr!("{n} fixtures", n = all.len()),
    };
    ui.label(RichText::new(what).strong());
    let mut types: Vec<String> = Vec::new();
    for f in &fixtures {
        let name = show
            .type_of(f)
            .map_or_else(|| f.type_key.clone(), |ty| ty.display_name());
        if !types.contains(&name) {
            types.push(name);
        }
    }
    ui.label(dim(types.join(" · ")));
    let Some(plan) = plan else {
        return;
    };
    ui.add_space(theme::SP_M);
    let plan = match plan {
        Ok(p) => p,
        Err(e) => {
            ui.label(RichText::new(error_text(e)).color(theme::DANGER));
            return;
        }
    };

    ui.label(theme::heading_text(t("New fixture")));
    ui.label(RichText::new(plan.new_type.display_name()).strong());
    ui.label(dim(tr!(
        "{n} fixtures, {m} scenes affected",
        n = plan.items.len(),
        m = plan.scenes_affected
    )));

    // addresses: a moved fixture has to be set to its new address
    ui.add_space(theme::SP_M);
    ui.label(theme::heading_text(t("Addresses")));
    let moved: Vec<_> = plan.items.iter().filter(|i| i.moved()).collect();
    if moved.is_empty() {
        ui.label(dim(t("The addresses stay as they are")));
    }
    for item in moved.iter().take(MAX_MOVES) {
        ui.label(
            RichText::new(tr!(
                "{name}: address {from} becomes {to}",
                name = item.name,
                from = item.address,
                to = item.new_address
            ))
            .color(theme::WARN),
        );
    }
    if moved.len() > MAX_MOVES {
        ui.label(dim(tr!("… and {n} more", n = moved.len() - MAX_MOVES)));
    }

    ui.add_space(theme::SP_M);
    ui.label(theme::heading_text(t("Programming")));
    for line in &plan.report {
        function_row(ui, line);
    }
    if plan.controls_lost > 0 {
        ui.add_space(theme::SP_XS);
        ui.label(
            RichText::new(tr!(
                "{n} mappings or touch controls lose their channel and are removed",
                n = plan.controls_lost
            ))
            .color(theme::WARN),
        );
    }

    ui.add_space(theme::SP_M);
    fold_section(ui, "replace_details", t("Details"), false, |ui| {
        for (i, ty) in plan.details.iter().enumerate() {
            if plan.details.len() > 1 {
                ui.label(dim(&ty.old_type));
            }
            egui::Grid::new(("replace_channels", i))
                .num_columns(2)
                .min_col_width(FUNCTION_W)
                .spacing(vec2(theme::SP_L, 2.0))
                .show(ui, |ui| {
                    ui.label(dim(t("Old channel")));
                    ui.label(dim(t("New channel")));
                    ui.end_row();
                    for row in &ty.rows {
                        ui.label(format!("{}  {}", row.number, row.name));
                        match &row.target {
                            Target::Channel(n, name) => ui.label(format!("{n}  {name}")),
                            Target::VirtualDimmer => ui.label(t("Dimmer (virtual)")),
                            Target::Converted => {
                                ui.label(RichText::new(t("converted")).color(theme::WARN))
                            }
                            Target::Dropped => {
                                ui.label(RichText::new(t("not carried over")).color(theme::DANGER))
                            }
                        };
                        ui.end_row();
                    }
                });
            ui.add_space(theme::SP_S);
        }
    });
}

/// One function: name on the left, state and remarks on the right.
fn function_row(ui: &mut egui::Ui, line: &FunctionReport) {
    let (state, color) = status_text(line.status);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = theme::SP_M;
        ui.allocate_ui_with_layout(
            vec2(FUNCTION_W, 0.0),
            Layout::left_to_right(Align::Min),
            |ui| {
                ui.set_min_width(FUNCTION_W);
                ui.label(dim(t(line.function.label())));
            },
        );
        ui.vertical(|ui| {
            ui.label(RichText::new(state).color(color));
            for note in &line.notes {
                ui.label(dim(t(note.text())));
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::AppState;
    use dmxcraft_core::{DmxFrame, Engine};
    use eframe::egui::{pos2, Event, Id, Modifiers, PointerButton, Pos2, RawInput, Rect};

    struct Rig {
        ctx: egui::Context,
        dialog: ReplaceDialog,
        engine: Engine,
        state: AppState,
    }

    impl Rig {
        /// One frame without a window, with these input events.
        fn frame(&mut self, events: Vec<Event>) {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1440.0, 900.0))),
                events,
                ..Default::default()
            };
            let dmx = DmxFrame::new(8);
            let Rig {
                ctx,
                dialog,
                engine,
                state,
            } = self;
            let output = ctx.run_pass(input, |ctx| {
                let mut cx = ViewCtx {
                    engine,
                    state,
                    frame: &dmx,
                };
                dialog.ui(ctx, &mut cx);
            });
            // nothing is drawn here
            output.drop_without_applying_deltas();
        }

        fn frames(&mut self, n: usize) {
            for _ in 0..n {
                self.frame(Vec::new());
            }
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
            self.frames(2);
        }

        fn window(&self) -> Rect {
            self.ctx
                .memory(|m| m.area_rect(Id::unique(("dialog", "replace_fixture"))))
                .expect("dialog is open")
        }
    }

    #[test]
    fn dialog_keeps_its_size_and_replaces() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let engine = Engine::new(crate::demo::demo_show());
        let pars: Vec<FixtureId> = engine
            .show()
            .fixtures
            .iter()
            .filter(|f| f.type_key == "generic/rgbw-par-6ch")
            .map(|f| f.id)
            .collect();
        assert!(!pars.is_empty());
        let mut rig = Rig {
            ctx,
            dialog: ReplaceDialog::default(),
            engine,
            state: AppState::new(String::new()),
        };
        rig.state.replace_request = Some(pars.clone());
        rig.frames(4);
        let empty = rig.window();

        // choose a type as a click in the library does
        let new = dmxcraft_core::library::builtin_fixture_types()
            .into_iter()
            .find(|t| t.key == "generic/drgb-4ch")
            .unwrap();
        rig.dialog.open.as_mut().unwrap().picker.choose(new);
        rig.frames(4);
        let open = rig.dialog.open.as_ref().unwrap();
        let plan = open.plan.as_ref().unwrap().1.as_ref().unwrap();
        assert_eq!(plan.items.len(), pars.len());
        assert!(plan.items.iter().all(|i| !i.moved()));
        // the summary does not blow up the window
        let filled = rig.window();
        assert_eq!(empty.size(), filled.size());
        assert!(
            filled.width() < 960.0 && filled.height() < 680.0,
            "{filled:?}"
        );
        assert!(Rect::from_min_size(Pos2::ZERO, vec2(1440.0, 900.0)).contains_rect(filled));

        // “Replace” is the button at the bottom right
        let before = rig.engine.show().clone();
        rig.click(pos2(filled.right() - 60.0, filled.bottom() - 24.0));
        assert!(rig.dialog.open.is_none(), "replaced and closed");
        let show = rig.engine.show();
        assert_ne!(*show, before);
        for id in &pars {
            assert_eq!(show.fixture(*id).unwrap().type_key, "generic/drgb-4ch");
        }
        let (message, error) = rig.state.message.clone().unwrap();
        assert!(!error, "{message}");
    }

    #[test]
    fn locked_closes_the_dialog() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let engine = Engine::new(crate::demo::demo_show());
        let id = engine.show().fixtures[0].id;
        let mut rig = Rig {
            ctx,
            dialog: ReplaceDialog::default(),
            engine,
            state: AppState::new(String::new()),
        };
        rig.state.replace_request = Some(vec![id]);
        rig.frames(2);
        assert!(rig.dialog.open.is_some());
        rig.state.locked = true;
        rig.frames(1);
        assert!(rig.dialog.open.is_none());
    }
}
