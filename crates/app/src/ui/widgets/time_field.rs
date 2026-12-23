//! Time field in the format `00h00m00s00` or without hours `00m00s00`
//! (minutes, seconds, hundredths). Each number can be changed by clicking
//! and dragging up/down, or typed: a click on a number opens it for typing
//! (Enter or a click elsewhere applies, Esc cancels, Tab goes to the next
//! number). Carries (100 hundredths = 1 s, 60 s = 1 min, 60 min = 1 h) happen
//! automatically because everything is calculated in milliseconds internally.

use eframe::egui::{self, pos2, Color32, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::ui::theme;

/// Largest value: 99:59:59.96.
pub const MAX_MS: u64 = 99 * 3_600_000 + 59 * 60_000 + 59_960;
/// Points of mouse travel per step.
const PX_PER_STEP: f32 = 3.0;
/// Hundredths change in steps of 4 (40 ms).
const FINE_STEP_MS: u64 = 40;

/// Step size per field: hours, minutes, seconds, hundredths.
const STEPS_MS: [u64; 4] = [3_600_000, 60_000, 1_000, FINE_STEP_MS];

/// Splits milliseconds into hours, minutes, seconds and hundredths.
pub fn split(ms: u64) -> [u64; 4] {
    [
        ms / 3_600_000,
        ms / 60_000 % 60,
        ms / 1_000 % 60,
        ms % 1_000 / 10,
    ]
}

/// Text as in the field, e.g. `01m01s24`; with `hours` also `00h…`.
pub fn format(ms: u64, hours: bool) -> String {
    let [h, m, s, cs] = split(ms);
    if hours {
        format!("{h:02}h{m:02}m{s:02}s{cs:02}")
    } else {
        // without an hours field the minutes keep counting
        format!("{:02}m{s:02}s{cs:02}", h * 60 + m)
    }
}

/// Value with the number of field `i` (0 = hours … 3 = hundredths) replaced
/// by a typed `value`. Typed numbers are taken exactly (hundredths are not
/// forced into the grid of the mouse), larger ones carry over: 75 in the
/// seconds gives 1 min 15 s. Without the hours field the minutes hold them.
pub fn with_part(ms: u32, i: usize, value: u64, hours: bool) -> u32 {
    let mut parts = split(u64::from(ms));
    if !hours {
        parts[1] += parts[0] * 60;
        parts[0] = 0;
    }
    parts[i] = value;
    let total = parts[0]
        .saturating_mul(3_600_000)
        .saturating_add(parts[1].saturating_mul(60_000))
        .saturating_add(parts[2].saturating_mul(1_000))
        .saturating_add(parts[3].saturating_mul(10));
    total.min(MAX_MS) as u32
}

/// A number of the field that is being typed.
#[derive(Clone)]
struct Typing {
    /// Field: 0 = hours … 3 = hundredths.
    field: usize,
    text: String,
    /// First frame: take the focus and select everything.
    fresh: bool,
}

/// Unit behind the number of field `i`, if another number follows.
fn paint_unit(p: &egui::Painter, i: usize, center: egui::Pos2, font: &egui::FontId) {
    p.text(
        center,
        egui::Align2::CENTER_CENTER,
        ["h", "m", "s"][i],
        font.clone(),
        theme::text_faint(),
    );
}

/// Draws the field; `true` if the value changed.
/// `hours` = show the hours field, `accent` = color of the number under the
/// mouse.
pub fn time_field(
    ui: &mut Ui,
    id_salt: &str,
    ms: &mut u32,
    enabled: bool,
    hours: bool,
    accent: Color32,
) -> bool {
    time_field_ex(ui, id_salt, ms, enabled, hours, accent, false)
}

/// Compact variant without a frame (for tables), width [`COMPACT_W`].
pub fn time_field_compact(
    ui: &mut Ui,
    id_salt: &str,
    ms: &mut u32,
    enabled: bool,
    accent: Color32,
) -> bool {
    time_field_ex(ui, id_salt, ms, enabled, false, accent, true)
}

/// Width of the compact variant (without hours).
pub const COMPACT_W: f32 = 3.0 * 17.0 + 2.0 * 9.0;

fn time_field_ex(
    ui: &mut Ui,
    id_salt: &str,
    ms: &mut u32,
    enabled: bool,
    hours: bool,
    accent: Color32,
    compact: bool,
) -> bool {
    let digits = egui::FontId::proportional(if compact {
        theme::FS_BODY
    } else {
        theme::FS_BODY + 2.0
    });
    let units_font = egui::FontId::proportional(theme::FS_CAPTION);
    let (pair_w, unit_w, pad, height) = if compact {
        (17.0, 9.0, 0.0, 22.0)
    } else {
        (22.0, 12.0, 8.0, 28.0)
    };
    let fields: &[usize] = if hours { &[0, 1, 2, 3] } else { &[1, 2, 3] };
    let w = pad * 2.0 + fields.len() as f32 * pair_w + (fields.len() - 1) as f32 * unit_w;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, height), Sense::hover());
    let id = ui.make_persistent_id(("time_field", id_salt));
    let p = ui.painter().clone();
    if !compact {
        p.rect_filled(rect, theme::R_S, theme::bg());
        p.rect_stroke(
            rect,
            theme::R_S,
            Stroke::new(1.0, theme::border()),
            StrokeKind::Inside,
        );
    }
    let inset = if compact { 1.0 } else { 3.0 };

    let mut changed = false;
    let mut parts = split(u64::from(*ms));
    if !hours {
        parts[1] += parts[0] * 60;
    }
    let typing_id = id.with("typing");
    let mut typing: Option<Typing> = ui.data(|d| d.get_temp(typing_id));
    if !enabled {
        typing = None;
    }
    // number that is opened for typing after this frame (click, Tab)
    let mut open: Option<usize> = None;
    let mut x = rect.left() + pad;
    for (n, &i) in fields.iter().enumerate() {
        let cell = Rect::from_min_size(
            pos2(x, rect.top() + inset),
            Vec2::new(pair_w, rect.height() - inset * 2.0),
        );
        x += pair_w;
        if let Some(ty) = typing.as_mut().filter(|ty| ty.field == i) {
            p.rect_filled(cell, 3.0, theme::raised_hover());
            let edit_id = id.with(("typing_text", i));
            // own child: the text field must not move the layout around
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(cell).layout(
                egui::Layout::centered_and_justified(egui::Direction::LeftToRight),
            ));
            // a taller minimum height would push the number down
            child.spacing_mut().interact_size.y = cell.height();
            let r = child.add(
                egui::TextEdit::singleline(&mut ty.text)
                    .id(edit_id)
                    .font(digits.clone())
                    .text_color(accent)
                    .frame(egui::Frame::NONE)
                    .margin(egui::Margin::ZERO)
                    .align(egui::Align2::CENTER_CENTER)
                    .char_limit(3),
            );
            ty.text.retain(|c| c.is_ascii_digit());
            let mut done = false;
            if ty.fresh {
                ty.fresh = false;
                r.request_focus();
                crate::ui::widgets::dialog::select_all(ui.ctx(), edit_id, &ty.text);
            } else if r.lost_focus() {
                done = true;
                let (esc, tab, back) = ui.input(|i| {
                    (
                        i.key_pressed(egui::Key::Escape),
                        i.key_pressed(egui::Key::Tab),
                        i.modifiers.shift,
                    )
                });
                if !esc {
                    if let Ok(value) = ty.text.parse::<u64>() {
                        let v = with_part(*ms, i, value, hours);
                        if v != *ms {
                            *ms = v;
                            changed = true;
                        }
                    }
                    if tab {
                        // Tab: on to the next number (Shift: the one before)
                        open = if back {
                            n.checked_sub(1).map(|n| fields[n])
                        } else {
                            fields.get(n + 1).copied()
                        };
                    }
                }
            } else if !r.has_focus() {
                // the field was hidden in between: nothing is typed any more
                done = true;
            }
            if done {
                typing = None;
            }
            if n + 1 < fields.len() {
                paint_unit(
                    &p,
                    i,
                    pos2(x + unit_w * 0.5, rect.center().y + 1.0),
                    &units_font,
                );
                x += unit_w;
            }
            continue;
        }
        let sense = if enabled {
            Sense::click_and_drag()
        } else {
            Sense::hover()
        };
        let resp = ui.interact(cell, id.with(i), sense);
        let hot = enabled && (resp.hovered() || resp.dragged());
        if hot {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
            p.rect_filled(cell, 3.0, theme::raised_hover());
        }
        let delta = crate::ui::widgets::drag::endless_delta(ui, &resp);
        if resp.dragged() {
            let acc_id = id.with(("acc", i));
            let mut acc: f32 = ui.data(|d| d.get_temp(acc_id)).unwrap_or(0.0);
            acc -= delta.y / PX_PER_STEP;
            let steps = acc.trunc();
            acc -= steps;
            ui.data_mut(|d| d.insert_temp(acc_id, acc));
            if steps != 0.0 {
                let delta = steps as i64 * STEPS_MS[i] as i64;
                let mut v = (i64::from(*ms) + delta).clamp(0, MAX_MS as i64) as u64;
                // Hundredths stay in the grid of 4
                v -= v % FINE_STEP_MS;
                if v as u32 != *ms {
                    *ms = v as u32;
                    changed = true;
                }
            }
        }
        if resp.drag_stopped() {
            ui.data_mut(|d| d.remove::<f32>(id.with(("acc", i))));
        }
        if enabled && resp.clicked() {
            open = Some(i);
        }
        p.text(
            cell.center(),
            egui::Align2::CENTER_CENTER,
            format!("{:02}", parts[i]),
            digits.clone(),
            if !enabled {
                theme::text_faint()
            } else if hot {
                accent
            } else {
                theme::text()
            },
        );
        if n + 1 < fields.len() {
            paint_unit(
                &p,
                i,
                pos2(x + unit_w * 0.5, rect.center().y + 1.0),
                &units_font,
            );
            x += unit_w;
        }
    }
    if let Some(field) = open {
        // the value may just have changed (Tab applies the number before)
        let mut parts = split(u64::from(*ms));
        if !hours {
            parts[1] += parts[0] * 60;
        }
        typing = Some(Typing {
            field,
            text: format!("{:02}", parts[field]),
            fresh: true,
        });
    }
    ui.data_mut(|d| match typing {
        Some(ty) => {
            d.insert_temp(typing_id, ty);
        }
        None => d.remove::<Typing>(typing_id),
    });
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_and_format_carry_over() {
        assert_eq!(format(0, true), "00h00m00s00");
        assert_eq!(format(1_000, true), "00h00m01s00");
        assert_eq!(format(61_240, false), "01m01s24");
        assert_eq!(format(3_600_000 + 120_000, true), "01h02m00s00");
        assert_eq!(format(3_600_000, false), "60m00s00");
        assert_eq!(split(999), [0, 0, 0, 99]);
    }

    #[test]
    fn typed_numbers_are_exact_and_carry() {
        // hundredths: exact, not in the grid of 4
        assert_eq!(with_part(1_000, 3, 37, false), 1_370);
        // seconds keep the other numbers, 75 s carry into the minutes
        assert_eq!(with_part(61_240, 2, 5, false), 65_240);
        assert_eq!(with_part(0, 2, 75, false), 75_000);
        // without the hours field the minutes hold the hours
        assert_eq!(with_part(3_600_000 + 1_000, 1, 2, false), 121_000);
        assert_eq!(with_part(3_600_000 + 1_000, 1, 2, true), 3_721_000);
        assert_eq!(with_part(0, 0, 999, true), MAX_MS as u32);
    }

    /// The field in frames without a window, driven by pointer and key events.
    struct Rig {
        ctx: egui::Context,
        ms: u32,
        rect: Rect,
        time: f64,
    }

    impl Rig {
        fn new(ms: u32) -> Self {
            let ctx = egui::Context::default();
            theme::apply(&ctx);
            let mut rig = Self {
                ctx,
                ms,
                rect: Rect::NOTHING,
                time: 0.0,
            };
            rig.frame(Vec::new());
            rig.frame(Vec::new());
            rig
        }

        /// One frame; `true` if the field reported a change.
        fn frame(&mut self, events: Vec<egui::Event>) -> bool {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), Vec2::new(400.0, 200.0))),
                time: Some(self.time),
                events,
                ..Default::default()
            };
            self.time += 1.0 / 60.0;
            let mut changed = false;
            let (ms, rect) = (&mut self.ms, &mut self.rect);
            let mut out = self.ctx.run_ui(input, |ui| {
                let at = ui.cursor().min;
                changed = time_field(ui, "t", ms, true, false, theme::accent());
                // pad 8, three numbers of 22, two units of 12, height 28
                *rect = Rect::from_min_size(at, Vec2::new(106.0, 28.0));
            });
            out.textures_delta.clear();
            changed
        }

        /// Middle of the seconds: pad 8, minutes 22, unit 12, half of 22.
        fn seconds(&self) -> egui::Pos2 {
            pos2(self.rect.left() + 53.0, self.rect.center().y)
        }

        fn button(&mut self, pos: egui::Pos2, pressed: bool) -> bool {
            self.frame(vec![egui::Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            }])
        }

        fn click_seconds(&mut self) {
            let pos = self.seconds();
            self.frame(vec![egui::Event::PointerMoved(pos)]);
            self.button(pos, true);
            self.button(pos, false);
            self.frame(Vec::new());
        }

        fn text(&mut self, text: &str) {
            self.frame(vec![egui::Event::Text(text.into())]);
        }

        /// Key press and release; `true` if one of the frames changed the value.
        fn key(&mut self, key: egui::Key) -> bool {
            let ev = |pressed| egui::Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            };
            let a = self.frame(vec![ev(true)]);
            let b = self.frame(vec![ev(false)]);
            a || b
        }

        fn typing(&self) -> bool {
            self.ctx.egui_wants_keyboard_input()
        }
    }

    #[test]
    fn click_opens_a_number_for_typing() {
        let mut rig = Rig::new(2_000);
        rig.click_seconds();
        assert!(rig.typing(), "the number is open for typing");
        // the old number is selected: typing replaces it
        rig.text("12");
        assert_eq!(rig.ms, 2_000, "nothing changes before Enter");
        assert!(rig.key(egui::Key::Enter));
        assert_eq!(rig.ms, 12_000);
        assert!(!rig.typing(), "Enter closes the number");
    }

    #[test]
    fn escape_leaves_the_value_alone() {
        let mut rig = Rig::new(12_000);
        rig.click_seconds();
        rig.text("45");
        assert!(!rig.key(egui::Key::Escape));
        assert_eq!(rig.ms, 12_000);
        assert!(!rig.typing());
    }

    #[test]
    fn tab_applies_and_opens_the_next_number() {
        let mut rig = Rig::new(12_000);
        rig.click_seconds();
        rig.text("3");
        rig.key(egui::Key::Tab);
        assert_eq!(rig.ms, 3_000);
        assert!(rig.typing(), "the hundredths are open");
        rig.text("37");
        rig.key(egui::Key::Enter);
        assert_eq!(rig.ms, 3_370, "typed hundredths are exact");
    }

    #[test]
    fn dragging_still_counts_and_opens_nothing() {
        let mut rig = Rig::new(3_000);
        let from = rig.seconds();
        let up = pos2(from.x, from.y - 30.0);
        rig.frame(vec![egui::Event::PointerMoved(from)]);
        rig.button(from, true);
        rig.frame(vec![egui::Event::PointerMoved(up)]);
        rig.frame(vec![egui::Event::PointerMoved(up)]);
        rig.button(up, false);
        rig.frame(Vec::new());
        assert!(rig.ms > 3_000, "drag changes the value: {}", rig.ms);
        assert!(!rig.typing());
    }
}
