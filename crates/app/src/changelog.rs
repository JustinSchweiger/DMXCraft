//! The changelog (`CHANGELOG.md` in the repository root): reading its
//! sections and showing them – in the update dialog (what the new version
//! brings, fetched from GitHub) and under Help → “What's new” (the copy this
//! build was made with).
//!
//! Format: one `## v1.2.3 - 2026-01-31` heading per version (or
//! `## Unreleased`), below it optional `### Added` / `### Changed` /
//! `### Fixed` groups with `- ` list items. `scripts/release.ps1` and the
//! release notes on GitHub rely on the same headings.

use eframe::egui::{self, pos2, vec2, Color32, Pos2, Rect, Sense, Stroke, Ui, Vec2};

use crate::i18n::t;
use crate::ui::theme;

/// The changelog this build was made with.
pub const EMBEDDED: &str = include_str!("../../../CHANGELOG.md");

/// The changelog of this build. A developer build reads the file of the
/// repository again, so edits show up in the open dialog right away.
pub fn installed() -> Vec<Section> {
    #[cfg(debug_assertions)]
    {
        const FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../CHANGELOG.md");
        if let Ok(text) = std::fs::read_to_string(FILE) {
            return parse(&text);
        }
    }
    parse(EMBEDDED)
}

/// Heading of the section that collects changes until the next release.
pub const UNRELEASED: &str = "Unreleased";

/// One version of the changelog.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Section {
    /// Version without the `v` (`1.6.0`), or [`UNRELEASED`].
    pub version: String,
    /// Date as written in the heading (may be empty).
    pub date: String,
    pub groups: Vec<Group>,
}

/// Items under one `###` heading; the title is empty for items directly
/// below the version.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Group {
    pub title: String,
    pub items: Vec<String>,
}

impl Section {
    pub fn is_empty(&self) -> bool {
        self.groups.iter().all(|g| g.items.is_empty())
    }
}

/// Splits a changelog into its versions, in the order of the file.
pub fn parse(markdown: &str) -> Vec<Section> {
    let mut sections: Vec<Section> = Vec::new();
    // does the next text line continue the last item?
    let mut open_item = false;
    for line in markdown.lines() {
        let text = line.trim();
        if let Some(heading) = text.strip_prefix("## ") {
            let (version, date) = split_heading(heading);
            sections.push(Section {
                version,
                date,
                groups: Vec::new(),
            });
            open_item = false;
            continue;
        }
        // everything before the first version (title, intro) is skipped
        let Some(section) = sections.last_mut() else {
            continue;
        };
        if let Some(title) = text.strip_prefix("### ") {
            section.groups.push(Group {
                title: plain(title),
                items: Vec::new(),
            });
            open_item = false;
        } else if let Some(item) = text.strip_prefix("- ").or(text.strip_prefix("* ")) {
            if section.groups.is_empty() {
                section.groups.push(Group::default());
            }
            if let Some(g) = section.groups.last_mut() {
                g.items.push(plain(item));
            }
            open_item = true;
        } else if text.is_empty() || text.starts_with('#') {
            open_item = false;
        } else if open_item {
            // wrapped line of the item above
            if let Some(last) = section.groups.last_mut().and_then(|g| g.items.last_mut()) {
                last.push(' ');
                last.push_str(&plain(text));
            }
        }
        // other paragraphs (notes between the lists) are not shown
    }
    sections
}

/// `v1.6.0 - 2026-11-30`, `[1.6.0] - 2026-11-30` or `1.6.0 (2026-11-30)` →
/// (`1.6.0`, `2026-11-30`).
fn split_heading(heading: &str) -> (String, String) {
    let heading = heading.trim();
    let (version, rest) = match heading.split_once(char::is_whitespace) {
        Some((v, rest)) => (v, rest),
        None => (heading, ""),
    };
    let version = version.trim_matches(|c| c == '[' || c == ']');
    let version = version.strip_prefix('v').unwrap_or(version);
    let date = rest.trim_matches(|c: char| c.is_whitespace() || "-–—()".contains(c));
    (version.to_string(), date.to_string())
}

/// Text without the Markdown marks the dialog does not render: `**bold**`,
/// `` `code` `` and `[text](link)` become their text.
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text.trim();
    while let Some(start) = rest.find('[') {
        let link = rest[start..]
            .find("](")
            .map(|mid| (start + mid, start + mid + 2))
            .and_then(|(mid, url)| rest[url..].find(')').map(|end| (mid, url + end + 1)));
        match link {
            Some((mid, end)) => {
                out.push_str(&rest[..start]);
                out.push_str(&rest[start + 1..mid]);
                rest = &rest[end..];
            }
            None => break,
        }
    }
    out.push_str(rest);
    out.replace("**", "").replace('`', "")
}

/// Title of a group in the language of the interface.
fn group_title(title: &str) -> &str {
    match title {
        "Added" => t("Added"),
        "Changed" => t("Changed"),
        "Fixed" => t("Fixed"),
        "Removed" => t("Removed"),
        other => other,
    }
}

/// Kind of a group: decides mark and color of its items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Added,
    Changed,
    Fixed,
    Removed,
    Other,
}

impl Kind {
    fn of(title: &str) -> Self {
        match title {
            "Added" => Kind::Added,
            "Changed" => Kind::Changed,
            "Fixed" => Kind::Fixed,
            "Removed" => Kind::Removed,
            _ => Kind::Other,
        }
    }

    /// Color, readable on the theme's background.
    fn color(self) -> Color32 {
        match self {
            Kind::Added => theme::ink(theme::OK),
            Kind::Changed => theme::ink(theme::WARN),
            Kind::Fixed => theme::ink(theme::INFO),
            Kind::Removed => theme::ink(theme::DANGER),
            Kind::Other => theme::text_dim(),
        }
    }

    /// Lines of the mark in a square from -1 to 1: + ~ # −.
    fn strokes(self) -> Vec<Vec<Pos2>> {
        let line = |a: (f32, f32), b: (f32, f32)| vec![pos2(a.0, a.1), pos2(b.0, b.1)];
        match self {
            Kind::Added => vec![line((-1.0, 0.0), (1.0, 0.0)), line((0.0, -1.0), (0.0, 1.0))],
            Kind::Removed => vec![line((-1.0, 0.0), (1.0, 0.0))],
            Kind::Fixed => vec![
                line((-0.25, -1.0), (-0.6, 1.0)),
                line((0.6, -1.0), (0.25, 1.0)),
                line((-1.0, -0.38), (1.0, -0.38)),
                line((-1.0, 0.38), (1.0, 0.38)),
            ],
            Kind::Changed => vec![(0..=12)
                .map(|i| {
                    let x = i as f32 / 6.0 - 1.0;
                    pos2(x, -0.42 * (x * std::f32::consts::PI).sin())
                })
                .collect()],
            Kind::Other => Vec::new(),
        }
    }

    /// Mark on a tinted badge; a plain dot for other groups.
    fn paint(self, p: &egui::Painter, rect: Rect) {
        let color = self.color();
        if self == Kind::Other {
            p.circle_filled(rect.center(), 2.0, color);
            return;
        }
        p.rect_filled(rect, theme::R_S, color.gamma_multiply(0.18));
        let r = rect.width() * 0.26;
        for s in self.strokes() {
            let points = s.iter().map(|q| rect.center() + q.to_vec2() * r).collect();
            p.add(egui::Shape::line(points, Stroke::new(1.6, color)));
        }
    }
}

/// Splits “Touch: buttons can …” into the area and the rest. Only a short
/// beginning counts, not any colon in a sentence.
fn split_area(item: &str) -> (&str, &str) {
    const LONGEST: usize = 28;
    match item.find(": ") {
        Some(i) if item[..i].chars().count() <= LONGEST => item.split_at(i + 1),
        _ => ("", item),
    }
}

impl Section {
    /// Name for display.
    fn name(&self) -> String {
        if self.version == UNRELEASED {
            t("Not released yet").to_string()
        } else {
            format!("v{}", self.version)
        }
    }
}

/// Width of the version list.
const SIDEBAR_W: f32 = 150.0;
const TAB_H: f32 = 42.0;

/// The changes of one version; with several versions a list on the left
/// chooses which. `selected` counts the versions with entries, `opened` = the
/// dialog was just opened: start at the newest version. `below` is drawn
/// under the changes.
pub fn browser(
    ui: &mut Ui,
    size: Vec2,
    sections: &[Section],
    selected: &mut usize,
    opened: bool,
    below: impl FnOnce(&mut Ui),
) {
    let sections: Vec<&Section> = sections.iter().filter(|s| !s.is_empty()).collect();
    if opened {
        *selected = 0;
    }
    let before = *selected;
    let (area, _) = ui.allocate_exact_size(size, Sense::hover());
    let mut content = area;
    if sections.len() > 1 {
        let side = area.with_max_x(area.left() + SIDEBAR_W);
        content.min.x = side.right();
        sidebar(ui, side, &sections, selected, opened);
    }
    *selected = (*selected).min(sections.len().saturating_sub(1));
    let inner = content.shrink2(vec2(theme::SP_L, theme::SP_M));
    let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(inner));
    let mut scroll = egui::ScrollArea::vertical()
        .id_salt("changes_content")
        .auto_shrink([false, false]);
    // every version starts at its top
    if opened || *selected != before {
        scroll = scroll.vertical_scroll_offset(0.0);
    }
    scroll.show(&mut ui, |ui| {
        match sections.get(*selected) {
            Some(s) => show(ui, s),
            None => {
                let text = t("No notes for this version.");
                ui.label(egui::RichText::new(text).color(theme::text_dim()));
            }
        }
        ui.add_space(theme::SP_M);
        below(ui);
    });
}

/// Version list, looking like the tab bar of the settings.
fn sidebar(ui: &mut Ui, rect: Rect, sections: &[&Section], selected: &mut usize, opened: bool) {
    let p = ui.painter();
    p.rect_filled(rect, 0.0, theme::bg());
    p.vline(
        rect.right() - 0.5,
        rect.y_range(),
        Stroke::new(1.0, theme::border()),
    );
    let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(rect.with_max_x(rect.right() - 1.0)));
    let mut scroll = egui::ScrollArea::vertical()
        .id_salt("changes_versions")
        .auto_shrink([false, false]);
    if opened {
        scroll = scroll.vertical_scroll_offset(0.0);
    }
    scroll.show(&mut ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.add_space(theme::SP_S);
        for (i, s) in sections.iter().enumerate() {
            let size = vec2(ui.available_width(), TAB_H);
            let (r, resp) = ui.allocate_exact_size(size, Sense::click());
            let active = *selected == i;
            let p = ui.painter();
            if active {
                p.rect_filled(r, 0.0, theme::surface());
                let strip = Rect::from_min_size(r.min, vec2(3.0, r.height()));
                p.rect_filled(strip, 0.0, theme::accent());
            } else if resp.hovered() {
                p.rect_filled(r, 0.0, theme::raised_hover());
            }
            let color = if active {
                theme::text()
            } else {
                theme::text_dim()
            };
            let left = r.left() + theme::SP_L;
            let center = r.center().y;
            let dated = !s.date.is_empty();
            let y = if dated { center - 8.0 } else { center };
            let align = egui::Align2::LEFT_CENTER;
            p.text(pos2(left, y), align, s.name(), theme::body(), color);
            if dated {
                let at = pos2(left, center + 9.0);
                p.text(at, align, &s.date, theme::caption(), theme::text_dim());
            }
            if resp.clicked() {
                *selected = i;
            }
        }
    });
}

/// Draws the changes of a version (the caller provides the scrolling).
fn show(ui: &mut Ui, s: &Section) {
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(s.name())
                .font(theme::heading_font())
                .size(theme::FS_TITLE)
                .strong(),
        );
        if !s.date.is_empty() {
            ui.label(egui::RichText::new(&s.date).color(theme::text_dim()));
        }
    });
    for g in s.groups.iter().filter(|g| !g.items.is_empty()) {
        let kind = Kind::of(&g.title);
        if !g.title.is_empty() {
            ui.add_space(theme::SP_XS);
            ui.label(
                egui::RichText::new(group_title(&g.title).to_uppercase())
                    .font(theme::heading_font())
                    .size(theme::FS_CAPTION)
                    .color(kind.color()),
            );
        }
        for item in &g.items {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = theme::SP_S;
                // mark: on the first text line
                const BADGE: f32 = 16.0;
                let bold = egui::FontId::new(theme::FS_BODY, theme::heading_font().family);
                let (area, rest) = split_area(item);
                let line = ui.fonts_mut(|f| {
                    let text = f.row_height(&theme::body());
                    if area.is_empty() {
                        text
                    } else {
                        text.max(f.row_height(&bold))
                    }
                });
                let (at, _) = ui.allocate_exact_size(Vec2::new(BADGE, line), Sense::hover());
                let badge = Rect::from_center_size(at.center(), Vec2::splat(BADGE));
                kind.paint(ui.painter(), badge);
                // the area of the program stands out
                let format = |font, color| egui::TextFormat::simple(font, color);
                let mut job = egui::text::LayoutJob::default();
                job.append(area, 0.0, format(bold, theme::text()));
                job.append(rest, 0.0, format(theme::body(), theme::text()));
                ui.add(egui::Label::new(job).wrap());
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "# Changelog\n\nIntro text.\n\n## Unreleased\n\n## v1.7.0 - 2026-12-01\n\n\
        ### Added\n- First **thing** with `code`\n  wrapped onto a second line.\n- See [the docs](https://example.org/x) for more\n\n\
        ### Fixed\n* A crash\n\nA note that is not shown.\n\n## [1.6.0] (2026-11-30)\n- Plain item\n";

    #[test]
    fn sections_groups_and_items() {
        let s = parse(SAMPLE);
        assert_eq!(s.len(), 3);
        assert_eq!((s[0].version.as_str(), s[0].is_empty()), (UNRELEASED, true));
        assert_eq!(
            (s[1].version.as_str(), s[1].date.as_str()),
            ("1.7.0", "2026-12-01")
        );
        assert_eq!(s[1].groups.len(), 2);
        assert_eq!(s[1].groups[0].title, "Added");
        assert_eq!(
            s[1].groups[0].items,
            [
                "First thing with code wrapped onto a second line.",
                "See the docs for more"
            ]
        );
        assert_eq!(s[1].groups[1].items, ["A crash"]);
        // bracket and parenthesis style, items without a group
        assert_eq!(
            (s[2].version.as_str(), s[2].date.as_str()),
            ("1.6.0", "2026-11-30")
        );
        assert_eq!(s[2].groups[0].title, "");
        assert_eq!(s[2].groups[0].items, ["Plain item"]);
    }

    #[test]
    fn every_known_group_has_its_own_mark_and_color() {
        let kinds = ["Added", "Changed", "Fixed", "Removed"].map(Kind::of);
        for (i, a) in kinds.iter().enumerate() {
            assert!(!a.strokes().is_empty());
            assert!(a
                .strokes()
                .iter()
                .flatten()
                .all(|q| q.x.abs() <= 1.0 && q.y.abs() <= 1.0));
            for b in &kinds[i + 1..] {
                assert_ne!(a.color(), b.color());
            }
        }
        assert_eq!(Kind::of("Notes"), Kind::Other);
        // the groups in use are all known
        for g in parse(EMBEDDED).iter().flat_map(|s| &s.groups) {
            assert!(
                g.title.is_empty() || Kind::of(&g.title) != Kind::Other,
                "{}",
                g.title
            );
        }
    }

    /// The newest version is shown first; a click in the list on the left
    /// shows another one, and reopening goes back to the newest.
    #[test]
    fn versions_are_chosen_on_the_left() {
        fn texts(shape: &egui::Shape, out: &mut Vec<(String, Rect)>) {
            match shape {
                egui::Shape::Vec(v) => v.iter().for_each(|s| texts(s, out)),
                egui::Shape::Text(t) => {
                    out.push((t.galley.text().to_string(), t.visual_bounding_rect()));
                }
                _ => {}
            }
        }
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let sections = parse(SAMPLE);
        let mut selected = 7;
        let frame = |sections: &[Section], selected: &mut usize, opened, events| {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 500.0))),
                events,
                ..Default::default()
            };
            let mut found = Vec::new();
            let mut out = ctx.run_ui(input, |ui| {
                browser(ui, vec2(800.0, 500.0), sections, selected, opened, |_| {});
            });
            out.textures_delta.clear();
            out.shapes.iter().for_each(|s| texts(&s.shape, &mut found));
            found
        };
        let has = |t: &[(String, Rect)], text: &str| t.iter().any(|x| x.0 == text);
        let t = frame(&sections, &mut selected, true, vec![]);
        // the empty “Unreleased” is left out
        assert_eq!(selected, 0);
        assert!(!has(&t, "Not released yet"));
        assert!(has(&t, "A crash") && !has(&t, "Plain item"));
        let old = t.iter().find(|x| x.0 == "v1.6.0").unwrap().1.center();
        assert!(old.x < SIDEBAR_W);
        let click = |pressed| egui::Event::PointerButton {
            pos: old,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        };
        let moved = egui::Event::PointerMoved(old);
        frame(&sections, &mut selected, false, vec![moved]);
        frame(&sections, &mut selected, false, vec![click(true)]);
        frame(&sections, &mut selected, false, vec![click(false)]);
        let t = frame(&sections, &mut selected, false, vec![]);
        assert_eq!(selected, 1);
        assert!(has(&t, "Plain item") && !has(&t, "A crash"));
        frame(&sections, &mut selected, true, vec![]);
        assert_eq!(selected, 0);
        // a single version needs no list
        let t = frame(&sections[2..], &mut selected, true, vec![]);
        assert_eq!(t.iter().filter(|x| x.0 == "v1.6.0").count(), 1);
    }

    #[test]
    fn area_at_the_start_is_split_off() {
        assert_eq!(split_area("Touch: new"), ("Touch:", " new"));
        assert_eq!(split_area("No area here"), ("", "No area here"));
        assert_eq!(split_area("Zeit 12:30"), ("", "Zeit 12:30"));
        let long = "A whole sentence that lists something: this";
        assert_eq!(split_area(long), ("", long));
    }

    #[test]
    fn marks_are_removed_but_brackets_stay() {
        assert_eq!(plain("a [b] c"), "a [b] c");
        assert_eq!(plain("[x](y) and [z](w)"), "x and z");
        assert_eq!(plain("**bold** `code`"), "bold code");
    }

    /// The sections are laid out in a frame without a window (narrow, so the
    /// items wrap).
    #[test]
    fn sections_are_drawn() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let sections = parse(EMBEDDED);
        let mut height = 0.0;
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(360.0, 4000.0),
                )),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                let top = ui.cursor().top();
                sections.iter().for_each(|s| show(ui, s));
                height = ui.cursor().top() - top;
            });
            out.textures_delta.clear();
        }
        let items: usize = sections
            .iter()
            .flat_map(|s| &s.groups)
            .map(|g| g.items.len())
            .sum();
        let line = 14.0;
        assert!(
            height > items as f32 * line,
            "every item takes at least a line: {height} for {items} items"
        );
    }

    /// The file in the repository keeps the format the release script, the
    /// release notes and the app rely on.
    #[test]
    fn the_changelog_of_the_repository_is_well_formed() {
        let sections = parse(EMBEDDED);
        assert_eq!(
            sections.first().map(|s| s.version.as_str()),
            Some(UNRELEASED),
            "the first section collects the unreleased changes"
        );
        assert!(sections.len() > 1, "released versions follow");
        let mut seen = std::collections::BTreeSet::new();
        for s in &sections[1..] {
            let parts: Vec<&str> = s.version.split('.').collect();
            assert!(
                parts.len() == 3
                    && parts[..2].iter().all(|p| p.parse::<u32>().is_ok())
                    && parts[2]
                        .split('-')
                        .next()
                        .is_some_and(|p| p.parse::<u32>().is_ok()),
                "not a version: {:?}",
                s.version
            );
            assert!(seen.insert(s.version.clone()), "twice: {}", s.version);
            assert!(!s.date.is_empty(), "{} has no date", s.version);
            assert!(!s.is_empty(), "{} has no entries", s.version);
        }
        // headings one level too deep or too high would be lost silently
        for line in EMBEDDED.lines().filter(|l| l.starts_with('#')) {
            assert!(
                line.starts_with("# ") || line.starts_with("## ") || line.starts_with("### "),
                "unexpected heading: {line}"
            );
        }
    }
}
