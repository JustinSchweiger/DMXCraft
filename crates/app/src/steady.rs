//! Keeps the layout while the window is minimized.
//!
//! The interface also runs in a minimized window (MIDI, remote, sound …),
//! which is only a few pixels large. Laid out in there, the resizable panels
//! would shrink to their minimum and stay that small after restoring.

use eframe::egui::{Rect, Ui, UiBuilder, Vec2};

/// No real window is smaller, even at the largest interface scale (see
/// `with_min_inner_size` in `main.rs`).
const SMALLEST: Vec2 = Vec2::new(300.0, 200.0);

/// Area of the last frame in a window of a usable size.
#[derive(Default)]
pub struct Steady(Option<Rect>);

impl Steady {
    /// `Some`: draw into this instead of `ui`, as large as the window was.
    pub fn area(&mut self, ui: &mut Ui, minimized: bool) -> Option<Ui> {
        let now = ui.max_rect();
        if !minimized && now.width() >= SMALLEST.x && now.height() >= SMALLEST.y {
            self.0 = Some(now);
            return None;
        }
        let last = self.0?;
        // the same ID: the areas are the ones of the visible window
        let id = ui.scope_id();
        Some(ui.new_child(UiBuilder::new().scope_id(id).max_rect(last)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::{self, pos2, Context, Panel, RawInput};

    /// The areas of the program use all their space.
    fn fill(ui: &mut Ui) {
        ui.allocate_space(ui.available_size());
    }

    /// Sizes of the lower area and of the programmer after `windows`.
    fn sizes(windows: &[(Vec2, bool)], keep: bool) -> [f32; 2] {
        let ctx = Context::default();
        let mut steady = Steady::default();
        let mut out = [0.0; 2];
        for (size, minimized) in windows {
            // a few frames each: the panels settle
            for _ in 0..3 {
                let input = RawInput {
                    screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), *size)),
                    ..Default::default()
                };
                let mut full = ctx.run_ui(input, |ui| {
                    let mut child = keep.then(|| steady.area(ui, *minimized)).flatten();
                    let ui = child.as_mut().unwrap_or(ui);
                    let bottom = Panel::bottom("bottom")
                        .resizable(true)
                        .default_size(400.0)
                        .min_size(220.0);
                    let lower = bottom.show(ui, |ui| {
                        let right = Panel::right("right")
                            .resizable(true)
                            .default_size(640.0)
                            .min_size(320.0);
                        out[1] = right.show(ui, fill).response.rect.width();
                        egui::CentralPanel::default().show(ui, fill);
                    });
                    out[0] = lower.response.rect.height();
                    egui::CentralPanel::default().show(ui, fill);
                });
                full.textures_delta.clear();
            }
        }
        out
    }

    #[test]
    fn panels_keep_their_size_when_the_window_is_minimized() {
        let window = (Vec2::new(1440.0, 900.0), false);
        let normal = sizes(&[window], true);
        assert!(normal[0] > 390.0 && normal[1] > 630.0, "{normal:?}");
        for tiny in [Vec2::new(160.0, 28.0), Vec2::new(1.0, 1.0)] {
            // also when the window is not reported as minimized (yet)
            for minimized in [true, false] {
                let steps = [window, (tiny, minimized), window];
                assert_eq!(sizes(&steps, true), normal, "{tiny:?}");
                // without this the panels stay small
                let squeezed = sizes(&steps, false);
                assert!(squeezed[0] < normal[0] - 100.0, "{squeezed:?}");
                assert!(squeezed[1] < normal[1] - 100.0, "{squeezed:?}");
            }
        }
    }

    #[test]
    fn a_smaller_window_is_followed() {
        let small = Vec2::new(900.0, 600.0);
        let steps = [(Vec2::new(1440.0, 900.0), false), (small, false)];
        assert_eq!(sizes(&steps, true), sizes(&steps, false));
    }
}
