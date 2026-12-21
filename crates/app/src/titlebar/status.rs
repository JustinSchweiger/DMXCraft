//! Status spot of the title bar: one dot for everything that runs in the
//! background. Its color shows the worst state; hovering lists the output,
//! its load and the connected features, a click keeps the list open (there a
//! row opens its settings).

use eframe::egui::{self, pos2, vec2, Align2, Color32, Rect, Sense, Ui};

use super::{MenuAction, TitleInfo};
use crate::i18n::t;
use crate::settings_window::Tab;
use crate::ui::theme;
use crate::ui::widgets::menu;

const WIDTH: f32 = 300.0;
const ROW: f32 = 24.0;
/// Load from which it is colored as a warning / as a problem.
const LOAD_HIGH: f32 = 0.6;
const LOAD_CRITICAL: f32 = 0.85;

/// How a feature is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkState {
    Ok,
    /// Connecting, or its counterpart is simply not there.
    Idle,
    /// Switched on, but does not work.
    Problem,
}

impl LinkState {
    fn color(self) -> Color32 {
        match self {
            LinkState::Ok => theme::OK,
            LinkState::Idle => theme::text_faint(),
            LinkState::Problem => theme::WARN,
        }
    }
}

/// A feature that is in use (OBS, Stream Deck, web remote …).
#[derive(Clone, Debug, PartialEq)]
pub struct Link {
    pub name: String,
    /// State in words.
    pub text: String,
    pub state: LinkState,
    /// Its settings.
    pub tab: Tab,
}

impl Link {
    pub fn new(
        name: impl Into<String>,
        text: impl Into<String>,
        state: LinkState,
        tab: Tab,
    ) -> Self {
        Self {
            name: name.into(),
            text: text.into(),
            state,
            tab,
        }
    }
}

fn load_color(load: f32) -> Color32 {
    if load > LOAD_CRITICAL {
        theme::DANGER
    } else if load > LOAD_HIGH {
        theme::WARN
    } else {
        theme::OK
    }
}

/// Color of the dot: the output first, then the load, then the features.
fn dot_color(output: Color32, load: f32, links: &[Link]) -> Color32 {
    let all = [output, load_color(load)];
    if all.contains(&theme::DANGER) {
        theme::DANGER
    } else if all.contains(&theme::WARN) || links.iter().any(|l| l.state == LinkState::Problem) {
        theme::WARN
    } else {
        output
    }
}

pub(super) fn show(ui: &mut Ui, info: &TitleInfo<'_>, actions: &mut Vec<MenuAction>) {
    let (rect, resp) = ui.allocate_exact_size(vec2(28.0, 28.0), Sense::click());
    let p = ui.painter();
    if resp.hovered() {
        p.rect_filled(rect, theme::R_S, theme::raised_hover());
    }
    let color = dot_color(info.status.1, info.load, info.links);
    p.circle_filled(rect.center(), 8.0, color.gamma_multiply(0.2));
    p.circle_filled(rect.center(), 4.5, color);
    menu::dropdown(&resp, |ui| {
        if let Some(tab) = panel(ui, info, !info.locked) {
            actions.push(MenuAction::SettingsTab(tab));
            ui.close();
        }
    });
    if !egui::Popup::is_id_open(ui.ctx(), egui::Popup::default_response_id(&resp)) {
        resp.on_hover_ui(|ui| {
            panel(ui, info, false);
        });
    }
}

/// The list. `clickable`: returns the settings of a clicked row.
fn panel(ui: &mut Ui, info: &TitleInfo<'_>, clickable: bool) -> Option<Tab> {
    let mut open = None;
    ui.set_width(WIDTH);
    ui.spacing_mut().item_spacing.y = 0.0;
    let output = format!("{} · {:.0} fps", t(info.output.label()), info.fps);
    if row(ui, t("Output"), &output, info.status.1, clickable) {
        open = Some(Tab::Outputs);
    }
    // in words when something is wrong
    if info.status.1 != theme::OK {
        ui.horizontal(|ui| {
            ui.add_space(24.0);
            let text = egui::RichText::new(&info.status.0).color(theme::ink(info.status.1));
            ui.add(egui::Label::new(text).wrap());
        });
        ui.add_space(theme::SP_XS);
    }
    load_row(ui, info.load);
    if !info.links.is_empty() {
        menu::separator(ui);
    }
    for l in info.links {
        if row(ui, &l.name, &l.text, l.state.color(), clickable) {
            open = Some(l.tab);
        }
    }
    open
}

/// Dot, name and state. `true` = clicked.
fn row(ui: &mut Ui, name: &str, text: &str, color: Color32, clickable: bool) -> bool {
    let sense = if clickable {
        Sense::click()
    } else {
        Sense::hover()
    };
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), sense);
    let p = ui.painter();
    if clickable && resp.hovered() {
        p.rect_filled(rect, theme::R_S, theme::raised_hover());
    }
    p.circle_filled(pos2(rect.left() + 12.0, rect.center().y), 4.0, color);
    let name = p.text(
        pos2(rect.left() + 24.0, rect.center().y),
        Align2::LEFT_CENTER,
        name,
        theme::body(),
        theme::text(),
    );
    // state on the right, shortened when it is long
    let room = rect.right() - theme::SP_S - name.right() - theme::SP_M;
    let mut job = egui::text::LayoutJob::simple_singleline(
        text.to_string(),
        theme::body(),
        theme::text_dim(),
    );
    job.wrap = egui::text::TextWrapping::truncate_at_width(room.max(20.0));
    let g = p.layout_job(job);
    let at = pos2(
        rect.right() - theme::SP_S - g.size().x,
        rect.center().y - g.size().y * 0.5,
    );
    let shortened = g.elided;
    p.galley(at, g, theme::text_dim());
    let clicked = resp.clicked();
    if clickable && shortened {
        resp.on_hover_text(text);
    }
    clicked
}

fn load_row(ui: &mut Ui, load: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::hover());
    let p = ui.painter();
    let y = rect.center().y;
    p.text(
        pos2(rect.left() + 24.0, y),
        Align2::LEFT_CENTER,
        t("Output load"),
        theme::body(),
        theme::text(),
    );
    p.text(
        pos2(rect.right() - theme::SP_S, y),
        Align2::RIGHT_CENTER,
        format!("{:.0} %", load * 100.0),
        theme::body(),
        theme::text_dim(),
    );
    let bar = Rect::from_min_max(
        pos2(rect.right() - 160.0, y - 3.0),
        pos2(rect.right() - 52.0, y + 3.0),
    );
    p.rect_filled(bar, 3.0, theme::bg());
    let l = load.clamp(0.0, 1.0);
    if l > 0.0 {
        let fill = Rect::from_min_size(bar.min, vec2((bar.width() * l).max(3.0), bar.height()));
        p.rect_filled(fill, 3.0, load_color(load));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dot_shows_the_worst_state() {
        let link = |state| vec![Link::new("OBS", "", state, Tab::Obs)];
        let ok = link(LinkState::Ok);
        let lost = link(LinkState::Problem);
        assert_eq!(dot_color(theme::OK, 0.1, &ok), theme::OK);
        assert_eq!(dot_color(theme::OK, 0.1, &link(LinkState::Idle)), theme::OK);
        assert_eq!(dot_color(theme::OK, 0.1, &lost), theme::WARN);
        assert_eq!(dot_color(theme::OK, 0.7, &ok), theme::WARN);
        assert_eq!(dot_color(theme::OK, 0.9, &ok), theme::DANGER);
        // an output error outweighs a lost feature
        assert_eq!(dot_color(theme::DANGER, 0.1, &lost), theme::DANGER);
        // stopped on purpose: gray
        let gray = theme::text_dim();
        assert_eq!(dot_color(gray, 0.0, &ok), gray);
    }
}
