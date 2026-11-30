//! The changelog (`CHANGELOG.md` in the repository root): reading its
//! sections and showing them – in the update dialog (what the new version
//! brings, fetched from GitHub) and under Help → “What's new” (the copy this
//! build was made with).
//!
//! Format: one `## v1.2.3 - 2026-01-31` heading per version (or
//! `## Unreleased`), below it optional `### Added` / `### Changed` /
//! `### Fixed` groups with `- ` list items. `scripts/release.ps1` and the
//! release notes on GitHub rely on the same headings.

use eframe::egui::{self, Sense, Ui, Vec2};

use crate::i18n::t;
use crate::ui::theme;

/// The changelog this build was made with.
pub const EMBEDDED: &str = include_str!("../../../CHANGELOG.md");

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

/// Draws the sections below each other (the caller provides the scrolling).
/// Empty sections are left out.
pub fn show(ui: &mut Ui, sections: &[Section]) {
    let mut first = true;
    for s in sections.iter().filter(|s| !s.is_empty()) {
        if !std::mem::take(&mut first) {
            ui.add_space(theme::SP_M);
        }
        ui.horizontal(|ui| {
            let name = if s.version == UNRELEASED {
                t("Not released yet").to_string()
            } else {
                format!("v{}", s.version)
            };
            ui.label(
                egui::RichText::new(name)
                    .font(theme::heading_font())
                    .strong(),
            );
            if !s.date.is_empty() {
                ui.label(egui::RichText::new(&s.date).color(theme::text_dim()));
            }
        });
        for g in s.groups.iter().filter(|g| !g.items.is_empty()) {
            if !g.title.is_empty() {
                ui.add_space(theme::SP_XS);
                ui.label(
                    egui::RichText::new(group_title(&g.title))
                        .font(theme::caption())
                        .color(theme::text_dim()),
                );
            }
            for item in &g.items {
                ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = theme::SP_XS;
                    // bullet: painted, on the first text line
                    let line = ui.text_style_height(&egui::TextStyle::Body);
                    let (dot, _) = ui.allocate_exact_size(Vec2::new(12.0, line), Sense::hover());
                    ui.painter()
                        .circle_filled(dot.center(), 2.0, theme::text_dim());
                    ui.add(egui::Label::new(item).wrap());
                });
            }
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
                show(ui, &sections);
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
