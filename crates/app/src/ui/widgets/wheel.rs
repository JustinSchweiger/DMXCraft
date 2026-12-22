//! Controls for the value ranges of a wheel: a tile per position (color,
//! gobo) and a small fader per section (rotation, shake).

use eframe::egui::{
    self, pos2, text::LayoutJob, Align, Color32, Rect, Response, Sense, Stroke, StrokeKind, Ui,
    Vec2, Widget,
};

use crate::ui::theme;

/// Text in at most `rows` lines, shortened with “…”.
fn label(
    ui: &Ui,
    text: &str,
    width: f32,
    rows: usize,
    color: Color32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::simple(text.to_string(), theme::caption(), color, width);
    job.wrap.max_rows = rows;
    job.halign = Align::Center;
    ui.painter().layout_job(job)
}

/// Button for one position of a wheel.
pub struct SlotTile<'a> {
    pub label: &'a str,
    /// Color of the position (color wheel).
    pub color: Option<Color32>,
    /// The wheel is set to this position.
    pub on: bool,
    pub size: Vec2,
}

impl Widget for SlotTile<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let (rect, resp) = ui.allocate_exact_size(self.size, Sense::click());
        let p = ui.painter();
        let fill = if resp.hovered() {
            theme::raised_hover()
        } else {
            theme::raised()
        };
        p.rect_filled(rect, theme::R_S, fill);
        let mut text = rect.shrink(theme::SP_XS);
        if let Some(c) = self.color {
            let strip = Rect::from_min_size(rect.min, Vec2::new(18.0, rect.height()));
            let r = theme::R_S;
            let corner = egui::CornerRadius {
                nw: r,
                sw: r,
                ne: 0,
                se: 0,
            };
            p.rect_filled(strip, corner, c);
            text.min.x = strip.right() + theme::SP_XS;
        }
        let rows = ((text.height() / 13.0) as usize).clamp(1, 2);
        let fg = if self.on {
            theme::text()
        } else {
            theme::text_dim()
        };
        let g = label(ui, self.label, text.width(), rows, fg);
        let at = pos2(text.center().x, text.center().y - g.size().y * 0.5);
        p.galley(at, g, fg);
        let edge = if self.on {
            Stroke::new(2.0, theme::accent())
        } else {
            Stroke::new(1.0, theme::border())
        };
        p.rect_stroke(rect, theme::R_S, edge, StrokeKind::Inside);
        resp
    }
}

const LABEL_H: f32 = 30.0;
const VALUE_H: f32 = 18.0;
const HANDLE: Vec2 = Vec2::new(24.0, 20.0);

/// Fader that only moves within one section of a channel.
pub struct SectionFader<'a> {
    pub label: &'a str,
    pub from: u8,
    pub to: u8,
    /// Channel value while it lies in the section.
    pub value: Option<u8>,
    pub size: Vec2,
}

impl SectionFader<'_> {
    /// The fader and the channel value it was moved to.
    pub fn show(self, ui: &mut Ui) -> (Response, Option<u8>) {
        let (rect, resp) = ui.allocate_exact_size(self.size, Sense::click_and_drag());
        let p = ui.painter().clone();
        p.rect_filled(rect, theme::R_S, theme::raised());
        let on = self.value.is_some();
        let dim = if on { theme::text() } else { theme::text_dim() };
        let g = label(ui, self.label, rect.width() - 6.0, 2, dim);
        p.galley(pos2(rect.center().x, rect.top() + 4.0), g, dim);

        let travel = Rect::from_min_max(
            pos2(
                rect.left(),
                rect.top() + LABEL_H + VALUE_H + HANDLE.y * 0.5 + 4.0,
            ),
            pos2(rect.right(), rect.bottom() - HANDLE.y * 0.5 - 6.0),
        );
        let span = f32::from(self.to - self.from).max(1.0);
        let mut value = self.value;
        // the label and the value are no part of the track: a click there does
        // not make the section jump to its end
        let on_track = resp
            .ctx
            .input(|i| i.pointer.press_origin())
            .is_some_and(|o| o.y >= travel.top() - HANDLE.y * 0.5);
        if (resp.dragged() || resp.clicked()) && on_track {
            if let Some(pos) = resp.interact_pointer_pos() {
                let k = 1.0 - ((pos.y - travel.top()) / travel.height().max(1.0)).clamp(0.0, 1.0);
                value = Some(self.from + (k * span).round() as u8);
            }
        }
        if resp.hovered() {
            // one value per notch, without scrolling the area
            let notches = super::fader::wheel_notches(ui, resp.id);
            if notches != 0 {
                let v = i32::from(value.unwrap_or(self.from)) + notches;
                value = Some(v.clamp(i32::from(self.from), i32::from(self.to)) as u8);
            }
            ui.input_mut(|i| i.smooth_scroll_delta = Vec2::ZERO);
        }

        let (text, color) = match value {
            Some(v) => (v.to_string(), theme::text()),
            None => ("OFF".to_string(), theme::text_faint()),
        };
        p.text(
            pos2(rect.center().x, rect.top() + LABEL_H + VALUE_H * 0.5 + 2.0),
            egui::Align2::CENTER_CENTER,
            text,
            theme::caption(),
            color,
        );
        let slot = Rect::from_center_size(travel.center(), Vec2::new(6.0, travel.height() + 8.0));
        p.rect_filled(slot, 3.0, theme::bg());
        let k = value.map_or(0.0, |v| f32::from(v - self.from) / span);
        let handle = Rect::from_center_size(
            pos2(travel.center().x, travel.bottom() - travel.height() * k),
            HANDLE,
        );
        let hot = resp.hovered() || resp.dragged();
        p.rect_filled(handle, theme::R_S, theme::raised_hover());
        let edge = match (value.is_some(), hot) {
            (true, _) => theme::accent(),
            (false, true) => theme::text_dim(),
            (false, false) => theme::border(),
        };
        p.rect_stroke(
            handle,
            theme::R_S,
            Stroke::new(1.5, edge),
            StrokeKind::Inside,
        );
        p.rect_stroke(
            rect,
            theme::R_S,
            Stroke::new(1.0, theme::border()),
            StrokeKind::Inside,
        );
        let changed = value.filter(|_| value != self.value);
        (resp, changed)
    }
}
