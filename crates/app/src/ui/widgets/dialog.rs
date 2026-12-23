//! Uniform dialog window: header with title and close icon, content, footer
//! with the action buttons at the bottom right.
//!
//! All windows of the app go through this (see docs/UI-GUIDELINES.md, 4.).

use eframe::egui::{
    self, vec2, Align, Align2, CornerRadius, Frame, Id, Layout, Rect, Response, Sense, Stroke,
    TextBuffer, Ui, UiBuilder, Vec2, Widget,
};

use crate::i18n::t;
use crate::ui::theme;
use crate::ui::widgets::{Icon, IconButton};

const HEADER_H: f32 = 36.0;
const FOOTER_H: f32 = 48.0;
/// Height of input fields in forms.
pub const INPUT_H: f32 = 28.0;
/// Width of the label column in forms.
pub const LABEL_W: f32 = 120.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Cancel,
    Secondary,
    Primary,
}

struct Button {
    label: String,
    kind: Kind,
    enabled: bool,
}

pub struct Dialog<'a> {
    title: &'a str,
    id: Id,
    width: f32,
    size: Option<Vec2>,
    /// Fixed content height (non-resizable dialogs), e.g. with tabs.
    height: Option<f32>,
    /// Content without inner padding (own layout such as a tab bar).
    flush: bool,
    buttons: Vec<Button>,
    top_right: Option<egui::Pos2>,
    escape: bool,
    enter: bool,
}

pub struct DialogResult {
    /// Index of the clicked button (in the order they were added).
    /// Primary buttons are also triggered by Enter.
    pub clicked: Option<usize>,
}

impl DialogResult {
    pub fn clicked(&self, index: usize) -> bool {
        self.clicked == Some(index)
    }
}

impl<'a> Dialog<'a> {
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            id: Id::unique(("dialog", title)),
            width: 380.0,
            size: None,
            height: None,
            flush: false,
            buttons: Vec::new(),
            top_right: None,
            escape: true,
            enter: true,
        }
    }

    pub fn id(mut self, id: &str) -> Self {
        self.id = Id::unique(("dialog", id));
        self
    }

    /// Fixed content width (non-resizable dialogs).
    pub fn width(mut self, w: f32) -> Self {
        self.width = w;
        self
    }

    /// Fixed content height – the window does not jump when the content changes.
    pub fn height(mut self, h: f32) -> Self {
        self.height = Some(h);
        self
    }

    /// Content without inner padding; `width`/`height` then apply to the whole
    /// area.
    pub fn flush(mut self) -> Self {
        self.flush = true;
        self
    }

    /// Resizable with a start size.
    pub fn resizable(mut self, size: impl Into<Vec2>) -> Self {
        self.size = Some(size.into());
        self
    }

    /// Closes the dialog without further action (e.g. “Cancel”).
    pub fn cancel(self, label: &str) -> Self {
        self.push(label, Kind::Cancel, true)
    }

    /// Further action without emphasis (e.g. “Don't save”).
    pub fn secondary(self, label: &str) -> Self {
        self.push(label, Kind::Secondary, true)
    }

    /// Main action, far right, also via Enter.
    pub fn primary(self, label: &str) -> Self {
        self.push(label, Kind::Primary, true)
    }

    /// Main action that is only available under a condition (e.g. once
    /// something is selected); otherwise shown disabled.
    pub fn primary_if(self, label: &str, enabled: bool) -> Self {
        self.push(label, Kind::Primary, enabled)
    }

    fn push(mut self, label: &str, kind: Kind, enabled: bool) -> Self {
        self.buttons.push(Button {
            label: label.to_owned(),
            kind,
            enabled,
        });
        self
    }

    /// Shows the dialog. `body` gets `true` in the first frames after opening
    /// (to focus the first field – only then, otherwise Tab does not work).
    /// Start position (top right corner) instead of the screen center.
    pub fn top_right(mut self, pos: egui::Pos2) -> Self {
        self.top_right = Some(pos);
        self
    }

    /// Esc does not close the dialog (e.g. when Esc cancels an input).
    pub fn keep_on_escape(mut self) -> Self {
        self.escape = false;
        self
    }

    /// Enter does not trigger the main action (dialogs with a search field,
    /// where Enter belongs to the search).
    pub fn keep_on_enter(mut self) -> Self {
        self.enter = false;
        self
    }

    pub fn show(
        self,
        ctx: &egui::Context,
        open: &mut bool,
        body: impl FnOnce(&mut Ui, bool),
    ) -> DialogResult {
        let frame_nr = ctx.cumulative_frame_nr();
        // (opening frame, last frame, focus before opening): newly opened if a
        // frame is missing.
        let key = self.id.with("frames");
        let last: Option<(u64, u64, Option<Id>)> = ctx.data(|d| d.get_temp(key));
        let focused = ctx.memory(|m| m.focused());
        let (opened, before) = match last {
            Some((o, l, b)) if l + 1 >= frame_nr => (o, b),
            _ => (frame_nr, focused),
        };
        ctx.data_mut(|d| d.insert_temp(key, (opened, frame_nr, before)));
        // egui only measures new windows at first and ignores focus requests
        // meanwhile. So keep requesting until the focus has changed.
        let first = frame_nr - opened <= 30 && focused == before;

        let mut clicked = None;
        let mut close = self.escape && ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let enter =
            self.enter && frame_nr > opened && ctx.input(|i| i.key_pressed(egui::Key::Enter));

        let frame = Frame::new()
            .fill(theme::surface())
            .stroke(Stroke::new(1.0, theme::border()))
            .corner_radius(CornerRadius::same(theme::R_M))
            .shadow(ctx.global_style().visuals.window_shadow);
        let mut window = egui::Window::new(self.title)
            .id(self.id)
            .title_bar(false)
            .collapsible(false)
            .frame(frame)
            .pivot(if self.top_right.is_some() {
                Align2::RIGHT_TOP
            } else {
                Align2::CENTER_CENTER
            })
            .default_pos(self.top_right.unwrap_or(ctx.content_rect().center()));
        window = match self.size {
            Some(s) => window
                .resizable(true)
                .default_size(s)
                .min_size(vec2(320.0, 200.0)),
            None => window.resizable(false),
        };

        let title = self.title;
        let width = self.width;
        let resizable = self.size.is_some();
        let buttons = &self.buttons;
        let fixed_height = self.height;
        let flush = self.flush;
        window.show(ctx, |ui| {
            let spacing = ui.spacing().item_spacing;
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let w = if resizable {
                ui.available_width()
            } else if flush {
                width
            } else {
                width + 2.0 * theme::SP_L
            };
            ui.set_width(w);

            // Header
            let (head, _) = ui.allocate_exact_size(vec2(w, HEADER_H), Sense::hover());
            let r = theme::R_M;
            ui.painter().rect_filled(
                head,
                CornerRadius {
                    nw: r,
                    ne: r,
                    sw: 0,
                    se: 0,
                },
                theme::bg(),
            );
            ui.painter().hline(
                head.x_range(),
                head.bottom() - 0.5,
                Stroke::new(1.0, theme::border()),
            );
            ui.painter().text(
                head.center(),
                Align2::CENTER_CENTER,
                title.to_uppercase(),
                theme::heading_font(),
                theme::text(),
            );
            let close_rect = Rect::from_center_size(
                head.right_center() - vec2(HEADER_H / 2.0, 0.0),
                Vec2::splat(24.0),
            );
            if ui
                .put(close_rect, IconButton::new(Icon::Close).flat().danger())
                .on_hover_text(t("Close"))
                .clicked()
            {
                close = true;
            }

            // Content
            let footer_h = if buttons.is_empty() { 0.0 } else { FOOTER_H };
            let body_rect = if resizable {
                let h = (ui.available_height() - footer_h).max(60.0);
                Some(Rect::from_min_size(ui.cursor().min, vec2(w, h)))
            } else {
                None
            };
            let margin = if flush {
                0.0
            } else if resizable {
                theme::SP_S
            } else {
                theme::SP_L
            };
            match body_rect {
                Some(rect) => {
                    ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
                        ui.set_min_size(rect.size());
                        ui.spacing_mut().item_spacing = spacing;
                        Frame::new().inner_margin(margin).show(ui, |ui| {
                            ui.set_min_size(rect.size() - Vec2::splat(2.0 * margin));
                            body(ui, first)
                        });
                    });
                }
                None => {
                    Frame::new().inner_margin(margin).show(ui, |ui| {
                        ui.spacing_mut().item_spacing = spacing;
                        ui.set_width(width);
                        if let Some(h) = fixed_height {
                            ui.set_height(h);
                        }
                        body(ui, first)
                    });
                }
            }

            // Footer
            if !buttons.is_empty() {
                let (foot, _) = ui.allocate_exact_size(vec2(w, FOOTER_H), Sense::hover());
                ui.painter().rect_filled(
                    foot,
                    CornerRadius {
                        nw: 0,
                        ne: 0,
                        sw: r,
                        se: r,
                    },
                    theme::bg(),
                );
                ui.painter().hline(
                    foot.x_range(),
                    foot.top() + 0.5,
                    Stroke::new(1.0, theme::border()),
                );
                let mut row = ui.new_child(
                    UiBuilder::new()
                        .max_rect(foot.shrink2(vec2(theme::SP_M, 0.0)))
                        .layout(Layout::right_to_left(Align::Center)),
                );
                row.spacing_mut().item_spacing = vec2(theme::SP_S, 0.0);
                for (i, b) in buttons.iter().enumerate().rev() {
                    let resp = row.add(FooterButton {
                        label: &b.label,
                        primary: b.kind == Kind::Primary,
                        enabled: b.enabled,
                    });
                    let hit = resp.clicked() || (enter && b.kind == Kind::Primary && b.enabled);
                    if hit {
                        if b.kind == Kind::Cancel {
                            close = true;
                        } else {
                            clicked = Some(i);
                        }
                    }
                }
            }
        });
        if close {
            *open = false;
        }
        DialogResult { clicked }
    }
}

/// Footer button: fixed minimum width, heading font.
/// Also for custom windows with a dialog footer (Profile Builder).
pub struct FooterButton<'a> {
    label: &'a str,
    primary: bool,
    enabled: bool,
}

impl<'a> FooterButton<'a> {
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            primary: false,
            enabled: true,
        }
    }

    pub fn primary(mut self, primary: bool) -> Self {
        self.primary = primary;
        self
    }

    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }
}

impl Widget for FooterButton<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let galley = ui.painter().layout_no_wrap(
            self.label.to_uppercase(),
            theme::heading_font(),
            theme::text(),
        );
        let w = (galley.size().x + 2.0 * theme::SP_L).max(96.0);
        let sense = if self.enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let (rect, resp) = ui.allocate_exact_size(vec2(w, 30.0), sense);
        let hovered = resp.hovered() && self.enabled;
        let (fill, stroke, text) = match (self.primary, self.enabled, hovered) {
            (_, false, _) => (theme::raised(), theme::border(), theme::text_faint()),
            (true, true, false) => (theme::accent(), theme::accent(), theme::bg()),
            (true, true, true) => (theme::accent_hover(), theme::accent_hover(), theme::bg()),
            (false, true, false) => (theme::raised(), theme::border(), theme::text()),
            (false, true, true) => (theme::raised_hover(), theme::accent_dim(), theme::text()),
        };
        let p = ui.painter();
        p.rect(
            rect,
            theme::R_S as f32,
            fill,
            Stroke::new(1.0, stroke),
            egui::StrokeKind::Inside,
        );
        p.text(
            rect.center(),
            Align2::CENTER_CENTER,
            self.label.to_uppercase(),
            theme::heading_font(),
            text,
        );
        resp
    }
}

/// Single-line input field in app style: text vertically centered, fixed
/// height.
pub fn text_field<'t>(text: &'t mut dyn TextBuffer) -> egui::TextEdit<'t> {
    egui::TextEdit::singleline(text)
        .align(Align2::LEFT_CENTER)
        .min_size(vec2(0.0, INPUT_H))
        .margin(vec2(theme::SP_S, 0.0))
        .background_color(theme::bg())
}

/// Typing in a small value in its place (sliders, faders), in the look of the
/// time field: highlighted cell, number centered in `color`.
pub fn value_input(
    ui: &mut Ui,
    cell: Rect,
    text: &mut String,
    color: egui::Color32,
) -> egui::Response {
    ui.painter()
        .rect_filled(cell, theme::R_S, theme::raised_hover());
    // own child: the text field must not move the layout around
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(cell)
            .layout(Layout::centered_and_justified(egui::Direction::LeftToRight)),
    );
    // the usual minimum height is taller than the cell and would push the text down
    child.spacing_mut().interact_size.y = cell.height();
    let r = child.add(
        egui::TextEdit::singleline(text)
            .font(theme::caption())
            .text_color(color)
            .frame(egui::Frame::NONE)
            .margin(egui::Margin::ZERO)
            .align(Align2::CENTER_CENTER),
    );
    if !r.has_focus() && !r.lost_focus() {
        r.request_focus();
        select_all(ui.ctx(), r.id, text);
    }
    r
}

/// Form: label on the left, control on the right, rows aligned.
pub fn form(ui: &mut Ui, id: &str, rows: impl FnOnce(&mut Form<'_>)) {
    egui::Grid::new(id)
        .num_columns(2)
        .min_col_width(LABEL_W)
        .min_row_height(INPUT_H)
        .spacing(vec2(theme::SP_M, theme::SP_S))
        .show(ui, |ui| rows(&mut Form { ui }));
}

pub struct Form<'u> {
    ui: &'u mut Ui,
}

impl Form<'_> {
    /// One row; the control fills the remaining width.
    pub fn row<R>(&mut self, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
        self.ui
            .label(egui::RichText::new(label).color(theme::text_dim()));
        let r = self
            .ui
            .with_layout(Layout::left_to_right(Align::Center), |ui| add(ui))
            .inner;
        self.ui.end_row();
        r
    }

    /// Row for content of several lines: it starts at the top and the row
    /// gets exactly its height. (Centered as in [`Self::row`] it would be
    /// placed like a single line and run into the next row.)
    pub fn tall_row<R>(&mut self, label: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
        self.ui
            .label(egui::RichText::new(label).color(theme::text_dim()));
        let r = self
            .ui
            .with_layout(Layout::left_to_right(Align::Min), |ui| add(ui))
            .inner;
        self.ui.end_row();
        r
    }

    /// Row without a label (e.g. error message below the fields).
    pub fn note(&mut self, add: impl FnOnce(&mut Ui)) {
        self.ui.label("");
        self.ui
            .with_layout(Layout::left_to_right(Align::Center), add);
        self.ui.end_row();
    }
}

/// Select the whole text of an input field so you can type right away.
pub fn select_all(ctx: &egui::Context, id: egui::Id, text: &str) {
    let mut st = egui::TextEdit::load_state(ctx, id).unwrap_or_default();
    st.cursor.set_char_range(Some(egui::text::CCursorRange::two(
        egui::text::CCursor::new(0),
        egui::text::CCursor::new(text.chars().count()),
    )));
    st.store(ctx, id);
}
