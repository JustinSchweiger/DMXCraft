//! The two A4 layouts of the patch list: the designed sheet and the plain
//! table. Both use the same columns and the same column fitting; texts go
//! through `t()`/`tr!` like the interface, so the sheet has its language.

use super::pdf::{Color, Doc, FontId, A4};
use super::{PatchRow, PatchSheet, UniverseTable, Variant};
use crate::i18n::t;

/// Headings of the interface (SIL Open Font License).
const NOTO_SEMIBOLD: &[u8] = include_bytes!("../../assets/fonts/NotoSans-SemiBold.ttf");
/// Arrows, check marks, stars … in fixture names.
const SYMBOLS: &[u8] = include_bytes!("../../assets/fonts/DejaVuSans-Symbols.ttf");

/// One of egui's built-in fonts – the text and monospace fonts of the
/// interface, already part of the program.
fn builtin_font(name: &str) -> Option<Vec<u8>> {
    let fonts = eframe::egui::FontDefinitions::default();
    let data = fonts.font_data.get(name)?;
    let bytes: &[u8] = (*data.font).as_ref();
    Some(bytes.to_vec())
}

pub fn render(sheet: &PatchSheet, variant: Variant, date: &str) -> Result<Vec<u8>, String> {
    let body_data = builtin_font(match variant {
        Variant::Designed => "Ubuntu-Light",
        Variant::Plain => "Hack",
    });
    let mut doc = Doc::new(A4);
    let head = doc.add_font(NOTO_SEMIBOLD)?;
    let body = match &body_data {
        Some(data) => doc.add_font(data)?,
        None => head,
    };
    let symbols = doc.add_font(SYMBOLS)?;
    // characters the text font lacks (e.g. Greek in the monospace font)
    doc.add_fallback(head);
    doc.add_fallback(symbols);
    match variant {
        Variant::Designed => designed(&mut doc, head, body, sheet, date),
        Variant::Plain => plain(&mut doc, body, sheet, date),
    }
    doc.finish(&tr!("{name} – patch list", name = sheet.show_name))
}

// ----- Texts -----

fn fixtures_text(n: usize) -> String {
    if n == 1 {
        t("1 fixture").into()
    } else {
        tr!("{n} fixtures", n = n)
    }
}

/// “64 fixtures · 2 universes · 412 channels”
fn summary(sheet: &PatchSheet) -> String {
    let universes = match sheet.universes.len() {
        1 => t("1 universe").into(),
        n => tr!("{n} universes", n = n),
    };
    let channels = match sheet.channels {
        1 => t("1 channel").into(),
        n => tr!("{n} channels", n = n),
    };
    [fixtures_text(sheet.fixtures), universes, channels].join(" · ")
}

/// “38 fixtures · 289 of 512 channels”
fn universe_info(u: &UniverseTable) -> String {
    [
        fixtures_text(u.rows.len()),
        tr!("{used} of 512 channels", used = u.channels),
    ]
    .join(" · ")
}

fn universe_title(u: &UniverseTable, continued: bool) -> String {
    if continued {
        tr!("Universe {u_nr} (continued)", u_nr = u.number)
    } else {
        tr!("Universe {u_nr}", u_nr = u.number)
    }
}

fn page_text(page: usize, pages: usize) -> String {
    tr!("Page {n} of {m}", n = page + 1, m = pages)
}

// ----- Table -----

struct Column {
    title: String,
    right: bool,
    /// May be narrower than its content (which is then shortened).
    flexible: bool,
}

fn columns(groups: bool, upper: bool) -> Vec<Column> {
    let col = |title: &str, right: bool, flexible: bool| Column {
        title: if upper {
            title.to_uppercase()
        } else {
            title.to_string()
        },
        right,
        flexible,
    };
    let mut cols = vec![
        col(t("No."), true, false),
        col(t("Name"), false, true),
        col(t("Fixture"), false, true),
        col(t("DMX mode"), false, true),
        col(t("Ch."), true, false),
        col(t("Address"), false, false),
    ];
    if groups {
        cols.push(col(t("Groups"), false, true));
    }
    cols
}

fn cells(row: &PatchRow, groups: bool) -> Vec<String> {
    let mut cells = vec![
        row.number.to_string(),
        row.name.clone(),
        row.fixture.clone(),
        row.mode.clone(),
        row.channels.to_string(),
        row.address.clone(),
    ];
    if groups {
        cells.push(row.groups.clone());
    }
    cells
}

/// Column widths that add up to `total`. Fixed columns keep their natural
/// width. If everything fits, the flexible columns share the rest in
/// proportion; otherwise the widest flexible columns are cut down to equal
/// shares (narrow ones stay complete).
fn fit_widths(natural: &[f32], flexible: &[bool], total: f32) -> Vec<f32> {
    let mut widths = natural.to_vec();
    let fixed: f32 = (0..widths.len())
        .filter(|i| !flexible[*i])
        .map(|i| natural[i])
        .sum();
    let mut flex: Vec<usize> = (0..widths.len()).filter(|i| flexible[*i]).collect();
    let wanted: f32 = flex.iter().map(|i| natural[*i]).sum();
    let mut room = (total - fixed).max(0.0);
    if wanted <= room {
        if wanted > 0.0 {
            for i in flex {
                widths[i] = natural[i] * room / wanted;
            }
        }
        return widths;
    }
    flex.sort_by(|a, b| natural[*a].total_cmp(&natural[*b]));
    let mut left = flex.len();
    for i in flex {
        widths[i] = natural[i].min(room / left as f32);
        room -= widths[i];
        left -= 1;
    }
    widths
}

#[derive(Clone, Copy)]
struct Style {
    font: FontId,
    size: f32,
    color: Color,
}

struct Table {
    cols: Vec<Column>,
    widths: Vec<f32>,
    groups: bool,
    x: f32,
    /// Inner padding left and right of every cell.
    pad: f32,
}

impl Table {
    /// Table from `x`, `width` wide, with columns fitted to the content of
    /// all universes (so every universe gets the same columns).
    fn new(
        doc: &Doc<'_>,
        sheet: &PatchSheet,
        (x, width, pad): (f32, f32, f32),
        body: Style,
        head: Style,
        upper: bool,
    ) -> Self {
        let cols = columns(sheet.has_groups, upper);
        let mut natural: Vec<f32> = cols
            .iter()
            .map(|c| doc.text_width(head.font, head.size, &c.title))
            .collect();
        for row in sheet.universes.iter().flat_map(|u| &u.rows) {
            for (w, cell) in natural.iter_mut().zip(cells(row, sheet.has_groups)) {
                *w = w.max(doc.text_width(body.font, body.size, &cell));
            }
        }
        for w in &mut natural {
            *w += 2.0 * pad;
        }
        let flexible: Vec<bool> = cols.iter().map(|c| c.flexible).collect();
        Self {
            widths: fit_widths(&natural, &flexible, width),
            cols,
            groups: sheet.has_groups,
            x,
            pad,
        }
    }

    /// One line of cells with the baseline at `y`; texts that are too wide
    /// for their column end in an ellipsis. `first` is the color of the
    /// first column (the running number).
    fn line(&self, doc: &mut Doc<'_>, style: Style, first: Color, y: f32, texts: &[String]) {
        let mut x = self.x;
        for (i, ((col, w), text)) in self.cols.iter().zip(&self.widths).zip(texts).enumerate() {
            // small tolerance: a column exactly as wide as its text must not shorten it
            let text = doc.fit(style.font, style.size, text, *w - 2.0 * self.pad + 0.01);
            let color = if i == 0 { first } else { style.color };
            if col.right {
                doc.text_right(style.font, style.size, color, x + w - self.pad, y, &text);
            } else {
                doc.text(style.font, style.size, color, x + self.pad, y, &text);
            }
            x += w;
        }
    }

    fn titles(&self, doc: &mut Doc<'_>, style: Style, y: f32) {
        let titles: Vec<String> = self.cols.iter().map(|c| c.title.clone()).collect();
        self.line(doc, style, style.color, y, &titles);
    }

    fn row(&self, doc: &mut Doc<'_>, style: Style, first: Color, y: f32, row: &PatchRow) {
        self.line(doc, style, first, y, &cells(row, self.groups));
    }
}

// ----- Designed sheet -----

/// The one accent: the cyan of the logo, darkened for paper.
const ACCENT: Color = Color::rgb(0x0a, 0x84, 0x94);
const INK: Color = Color::rgb(0x1c, 0x1f, 0x24);
const MUTED: Color = Color::rgb(0x6b, 0x72, 0x80);
const RULE: Color = Color::rgb(0xd5, 0xd9, 0xde);
const ZEBRA: Color = Color::rgb(0xf3, 0xf5, 0xf7);

struct Designed<'d, 'a> {
    doc: &'d mut Doc<'a>,
    sheet: &'d PatchSheet,
    head: FontId,
    body: FontId,
    table: Table,
    /// Top of the next element.
    y: f32,
}

impl Designed<'_, '_> {
    /// 15 mm on the left and right.
    const MARGIN: f32 = 42.5;
    const TOP: f32 = 42.5;
    /// Room for the footer below the content.
    const FOOT: f32 = 54.0;
    const HEADING_H: f32 = 20.0;
    const TITLES_H: f32 = 17.0;
    const ROW_H: f32 = 15.5;
    const TEXT: f32 = 8.5;

    fn left(&self) -> f32 {
        Self::MARGIN
    }

    fn right(&self) -> f32 {
        self.doc.width() - Self::MARGIN
    }

    fn bottom(&self) -> f32 {
        self.doc.height() - Self::FOOT
    }

    fn wordmark(&mut self, baseline: f32, size: f32) -> f32 {
        let craft = self.doc.text_width(self.head, size, "Craft");
        let dmx = self.doc.text_width(self.head, size, "DMX");
        let x = self.right() - craft - dmx;
        self.doc.text(self.head, size, ACCENT, x, baseline, "DMX");
        self.doc
            .text(self.head, size, INK, x + dmx, baseline, "Craft");
        craft + dmx
    }

    /// First page: show name, date, summary.
    fn first_page(&mut self, date: &str) {
        self.doc.new_page();
        let (left, right) = (self.left(), self.right());
        let base = Self::TOP + 17.0;
        let mark = self.wordmark(base, 12.0);
        let name = self.doc.fit(
            self.head,
            20.0,
            &self.sheet.show_name,
            right - left - mark - 24.0,
        );
        self.doc.text(self.head, 20.0, INK, left, base, &name);
        let sub = format!("{} · {date}", t("Patch list"));
        self.doc
            .text(self.body, 10.5, MUTED, left, base + 17.0, &sub);
        self.doc.hline(left, right, base + 28.0, 1.5, ACCENT);
        let summary = summary(self.sheet);
        self.doc
            .text(self.body, 9.5, INK, left, base + 46.0, &summary);
        self.y = base + 68.0;
    }

    /// Following pages: a slim line with the show name.
    fn next_page(&mut self) {
        self.doc.new_page();
        let (left, right) = (self.left(), self.right());
        let base = Self::TOP + 7.0;
        let mark = self.wordmark(base, 8.5);
        let name = self.doc.fit(
            self.head,
            8.5,
            &self.sheet.show_name,
            (right - left - mark) * 0.7,
        );
        self.doc.text(self.head, 8.5, INK, left, base, &name);
        let w = self.doc.text_width(self.head, 8.5, &name);
        let sub = format!("  ·  {}", t("Patch list"));
        self.doc.text(self.body, 8.5, MUTED, left + w, base, &sub);
        self.doc.hline(left, right, base + 8.0, 0.5, RULE);
        self.y = base + 28.0;
    }

    /// Universe heading and column titles.
    fn heading(&mut self, u: &UniverseTable, continued: bool) {
        let (left, right) = (self.left(), self.right());
        let title = universe_title(u, continued).to_uppercase();
        self.doc
            .text(self.head, 10.5, ACCENT, left, self.y + 10.0, &title);
        if !continued {
            self.doc.text_right(
                self.body,
                Self::TEXT,
                MUTED,
                right,
                self.y + 10.0,
                &universe_info(u),
            );
        }
        self.y += Self::HEADING_H;
        let style = Style {
            font: self.head,
            size: 7.0,
            color: MUTED,
        };
        self.table.titles(self.doc, style, self.y + 11.0);
        self.y += Self::TITLES_H;
        self.doc.hline(left, right, self.y, 0.8, INK);
    }

    fn universe(&mut self, u: &UniverseTable) {
        let (left, right) = (self.left(), self.right());
        // never a heading alone at the bottom of a page
        let keep = u.rows.len().min(3) as f32 * Self::ROW_H;
        if self.y + Self::HEADING_H + Self::TITLES_H + keep > self.bottom() {
            self.next_page();
        }
        self.heading(u, false);
        let style = Style {
            font: self.body,
            size: Self::TEXT,
            color: INK,
        };
        for (i, row) in u.rows.iter().enumerate() {
            if self.y + Self::ROW_H > self.bottom() {
                self.doc.hline(left, right, self.y, 0.5, RULE);
                self.next_page();
                self.heading(u, true);
            }
            if i % 2 == 1 {
                self.doc
                    .rect(left, self.y, right - left, Self::ROW_H, ZEBRA);
            }
            self.table.row(self.doc, style, MUTED, self.y + 10.7, row);
            self.y += Self::ROW_H;
        }
        self.doc.hline(left, right, self.y, 0.5, RULE);
        self.y += 22.0;
    }

    /// Date and page number on every page.
    fn footers(&mut self, date: &str) {
        let (left, right) = (self.left(), self.right());
        let pages = self.doc.page_count();
        let base = self.doc.height() - 31.0;
        for page in 0..pages {
            self.doc.select_page(page);
            self.doc.hline(left, right, base - 13.0, 0.5, RULE);
            self.doc.text(self.body, 8.0, MUTED, left, base, date);
            self.doc
                .text_right(self.body, 8.0, MUTED, right, base, &page_text(page, pages));
        }
    }
}

fn designed(doc: &mut Doc<'_>, head: FontId, body: FontId, sheet: &PatchSheet, date: &str) {
    let table = Table::new(
        doc,
        sheet,
        (Designed::MARGIN, doc.width() - 2.0 * Designed::MARGIN, 5.0),
        Style {
            font: body,
            size: Designed::TEXT,
            color: INK,
        },
        Style {
            font: head,
            size: 7.0,
            color: MUTED,
        },
        true,
    );
    let mut page = Designed {
        doc,
        sheet,
        head,
        body,
        table,
        y: 0.0,
    };
    page.first_page(date);
    for u in &sheet.universes {
        page.universe(u);
    }
    page.footers(date);
}

// ----- Plain table -----

/// Black on white, one small monospace font, as many rows per page as stay
/// readable.
fn plain(doc: &mut Doc<'_>, font: FontId, sheet: &PatchSheet, date: &str) {
    /// 12 mm all around.
    const MARGIN: f32 = 34.0;
    const SIZE: f32 = 7.5;
    const LINE: f32 = 9.2;
    /// Baseline within a line.
    const BASE: f32 = 6.8;
    let style = Style {
        font,
        size: SIZE,
        color: Color::BLACK,
    };
    let (left, right) = (MARGIN, doc.width() - MARGIN);
    // the last line is the footer
    let bottom = doc.height() - MARGIN - 1.5 * LINE;
    let table = Table::new(doc, sheet, (left, right - left, 3.0), style, style, false);
    let text = |doc: &mut Doc<'_>, y: f32, text: &str| {
        let text = doc.fit(font, SIZE, text, right - left - 6.0);
        doc.text(font, SIZE, Color::BLACK, left + 3.0, y + BASE, &text);
    };
    let heading = |doc: &mut Doc<'_>, y: &mut f32, u: &UniverseTable, continued: bool| {
        let title = if continued {
            universe_title(u, true)
        } else {
            format!("{} · {}", universe_title(u, false), universe_info(u))
        };
        text(doc, *y, &title);
        *y += LINE * 1.2;
        table.titles(doc, style, *y + BASE);
        *y += LINE;
        doc.hline(left, right, *y + 0.5, 0.5, Color::BLACK);
        *y += 2.5;
    };

    doc.new_page();
    let mut y = MARGIN;
    let title = [
        sheet.show_name.clone(),
        t("Patch list").to_string(),
        date.to_string(),
        summary(sheet),
    ]
    .join(" · ");
    text(doc, y, &title);
    y += 2.0 * LINE;
    for u in &sheet.universes {
        let keep = u.rows.len().min(3) as f32 * LINE;
        if y + 2.2 * LINE + 2.5 + keep > bottom {
            doc.new_page();
            y = MARGIN;
        }
        heading(doc, &mut y, u, false);
        for row in &u.rows {
            if y + LINE > bottom {
                doc.new_page();
                y = MARGIN;
                heading(doc, &mut y, u, true);
            }
            table.row(doc, style, Color::BLACK, y + BASE, row);
            y += LINE;
        }
        y += LINE;
    }

    let pages = doc.page_count();
    let base = doc.height() - MARGIN;
    let name = format!("{} · {}", sheet.show_name, t("Patch list"));
    for page in 0..pages {
        doc.select_page(page);
        let number = page_text(page, pages);
        let room = right - left - 6.0 - doc.text_width(font, SIZE, &number) - 12.0;
        let name = doc.fit(font, SIZE, &name, room);
        doc.text(font, SIZE, Color::BLACK, left + 3.0, base, &name);
        doc.text_right(font, SIZE, Color::BLACK, right - 3.0, base, &number);
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::sample_show;
    use super::super::{prepare, render};
    use super::*;

    /// Number of page objects in a PDF written by `pdf-writer`.
    fn page_count(pdf: &[u8]) -> usize {
        let key = b"/Type /Page";
        pdf.windows(key.len() + 1)
            .filter(|w| w.starts_with(key) && w[key.len()] != b's')
            .count()
    }

    fn contains(pdf: &[u8], needle: &[u8]) -> bool {
        pdf.windows(needle.len()).any(|w| w == needle)
    }

    #[test]
    fn both_variants_render_as_pdf_with_several_pages() {
        let sheet = prepare(&sample_show(), "Sample show");
        assert!(sheet.fixtures > 60 && sheet.universes.len() == 2);
        for variant in [Variant::Designed, Variant::Plain] {
            let pdf = render(&sheet, variant, "2026-11-30").unwrap();
            assert!(pdf.starts_with(b"%PDF"), "{variant:?}");
            assert!(contains(&pdf, b"%%EOF"), "{variant:?}");
            assert!(page_count(&pdf) > 1, "{variant:?}: {}", page_count(&pdf));
            // umlauts were found in the fonts: “ü” and “ß” are in the table
            // that maps the embedded glyphs back to text
            assert!(contains(&pdf, b"<00FC>"), "{variant:?}");
            assert!(contains(&pdf, b"<00DF>"), "{variant:?}");
            // only the used glyphs are embedded, not the whole fonts
            assert!(pdf.len() < 200_000, "{variant:?}: {} bytes", pdf.len());
        }
    }

    #[test]
    fn plain_is_more_compact() {
        let sheet = prepare(&sample_show(), "Sample show");
        let pages = |v| page_count(&render(&sheet, v, "2026-11-30").unwrap());
        assert!(pages(Variant::Plain) < pages(Variant::Designed));
    }

    #[test]
    fn short_and_empty_lists_are_one_page() {
        let mut show = sample_show();
        show.fixtures.truncate(5);
        for show in [show, dmxcraft_core::Show::new("Empty", 2)] {
            let sheet = prepare(&show, "S");
            for variant in [Variant::Designed, Variant::Plain] {
                let pdf = render(&sheet, variant, "2026-11-30").unwrap();
                assert_eq!(page_count(&pdf), 1, "{variant:?}");
            }
        }
    }

    #[test]
    fn widths_fill_the_table() {
        // everything fits: fixed column stays, flexible ones share the rest
        let w = fit_widths(&[20.0, 30.0, 60.0], &[false, true, true], 200.0);
        assert_eq!(w[0], 20.0);
        assert!((w[1] - 60.0).abs() < 0.01 && (w[2] - 120.0).abs() < 0.01);
        // too wide: the narrow flexible column stays complete, the wide ones
        // share what is left
        let w = fit_widths(
            &[20.0, 30.0, 300.0, 200.0],
            &[false, true, true, true],
            200.0,
        );
        assert_eq!((w[0], w[1]), (20.0, 30.0));
        assert!((w[2] - 75.0).abs() < 0.01 && (w[3] - 75.0).abs() < 0.01);
        assert!((w.iter().sum::<f32>() - 200.0).abs() < 0.01);
    }

    #[test]
    fn long_texts_end_in_an_ellipsis() {
        let mut doc = Doc::new(A4);
        let font = doc.add_font(NOTO_SEMIBOLD).unwrap();
        assert_eq!(doc.fit(font, 10.0, "PAR 1", 100.0), "PAR 1");
        let short = doc.fit(font, 10.0, "A fixture name that is far too long", 60.0);
        assert!(
            short.ends_with('…') && short.starts_with("A fixture"),
            "{short}"
        );
        assert!(doc.text_width(font, 10.0, &short) <= 60.0);
        // no blank before the ellipsis
        assert!(!short.contains(" …"));
    }

    #[test]
    fn bundled_fonts_have_the_needed_characters() {
        let fonts = [
            ("Noto Sans", Some(NOTO_SEMIBOLD.to_vec())),
            ("Ubuntu-Light", builtin_font("Ubuntu-Light")),
            ("Hack", builtin_font("Hack")),
        ];
        for (name, data) in fonts {
            let data = data.unwrap_or_else(|| panic!("{name} missing"));
            let mut doc = Doc::new(A4);
            let font = doc.add_font(&data).unwrap();
            // umlauts and the punctuation the sheets use, without a fallback
            for ch in "ÄÖÜäöüßéèñç·–…„“”".chars() {
                assert!(doc.covers(font, ch), "{name}: {ch}");
            }
        }
    }

    /// Writes one sample of each variant (German, like a German interface)
    /// for a look at the layout:
    /// `PATCH_SAMPLE_DIR=… cargo test -p dmxcraft -- --ignored patch_samples`
    #[test]
    #[ignore = "writes sample PDFs for a visual check"]
    fn patch_samples() {
        let dir = std::env::var("PATCH_SAMPLE_DIR").unwrap_or_else(|_| ".".into());
        let lang = std::env::var("PATCH_SAMPLE_LANG").unwrap_or_else(|_| "de".into());
        crate::i18n::set_lang(crate::i18n::Lang::from_key(&lang));
        let sheet = prepare(&sample_show(), "Stadthalle Görlitz – Frühjahrstour");
        for (variant, name) in [
            (Variant::Designed, "patch-designed-sample.pdf"),
            (Variant::Plain, "patch-plain-sample.pdf"),
        ] {
            let pdf = render(&sheet, variant, &crate::profiles::today()).unwrap();
            std::fs::write(std::path::Path::new(&dir).join(name), pdf).unwrap();
        }
    }
}
