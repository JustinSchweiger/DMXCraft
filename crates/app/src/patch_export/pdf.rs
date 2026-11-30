//! Small PDF canvas for the patch list: pages, embedded TrueType fonts
//! (only the glyphs that are used), text, lines and filled rectangles – on
//! top of `pdf-writer`.
//!
//! Coordinates are points (1/72 inch) with the origin at the **top left** of
//! the page, y grows downwards; text is placed by its baseline. Text is set
//! glyph by glyph without kerning or shaping, which is enough for the Latin,
//! Greek and Cyrillic text of a patch list.

use std::io::Write;

use pdf_writer::types::{CidFontType, FontFlags, SystemInfo, UnicodeCmap};
use pdf_writer::{Content, Filter, Finish, Name, Pdf, Rect, Ref, Str, TextStr};
use subsetter::GlyphRemapper;
use ttf_parser::{Face, GlyphId};

/// A4 portrait in points.
pub const A4: (f32, f32) = (595.276, 841.89);

/// Shown for characters none of the fonts has.
const MISSING: char = '?';

/// RGB color, each part 0.0..=1.0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color(pub f32, pub f32, pub f32);

impl Color {
    pub const BLACK: Color = Color(0.0, 0.0, 0.0);

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Color(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
    }
}

/// Handle of a font added with [`Doc::add_font`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FontId(usize);

struct Font<'a> {
    data: &'a [u8],
    face: Face<'a>,
    /// Glyph ids of the font → ids in the embedded subset (in order of first
    /// use; 0 stays the “missing” glyph).
    remap: GlyphRemapper,
    /// Character of each subset glyph (index = subset id), for copy & search.
    chars: Vec<char>,
}

impl Font<'_> {
    /// Advance of a glyph in 1/1000 of the font size.
    fn advance(&self, glyph: GlyphId) -> f32 {
        f32::from(self.face.glyph_hor_advance(glyph).unwrap_or(0)) * 1000.0
            / f32::from(self.face.units_per_em())
    }

    /// Marks a glyph as used and returns its id in the subset.
    fn use_glyph(&mut self, glyph: GlyphId, ch: char) -> u16 {
        let id = self.remap.remap(glyph.0);
        if usize::from(id) >= self.chars.len() {
            self.chars.resize(usize::from(id) + 1, MISSING);
            self.chars[usize::from(id)] = ch;
        }
        id
    }
}

/// A document being drawn. Fonts borrow their file data from the caller.
pub struct Doc<'a> {
    size: (f32, f32),
    fonts: Vec<Font<'a>>,
    /// Fonts tried (in this order) for characters a font does not have.
    fallbacks: Vec<FontId>,
    pages: Vec<Content>,
    current: usize,
}

impl<'a> Doc<'a> {
    /// Empty document; add fonts, then [`Doc::new_page`].
    pub fn new(size: (f32, f32)) -> Self {
        Self {
            size,
            fonts: Vec::new(),
            fallbacks: Vec::new(),
            pages: Vec::new(),
            current: 0,
        }
    }

    pub fn width(&self) -> f32 {
        self.size.0
    }

    pub fn height(&self) -> f32 {
        self.size.1
    }

    /// Registers a TrueType font (`.ttf` with `glyf` outlines).
    pub fn add_font(&mut self, data: &'a [u8]) -> Result<FontId, String> {
        let face = Face::parse(data, 0).map_err(|e| e.to_string())?;
        if face.tables().glyf.is_none() {
            return Err("only TrueType outlines can be embedded".into());
        }
        self.fonts.push(Font {
            data,
            face,
            remap: GlyphRemapper::new(),
            chars: vec![MISSING],
        });
        Ok(FontId(self.fonts.len() - 1))
    }

    /// Adds a font that supplies characters the other fonts lack (symbols …).
    pub fn add_fallback(&mut self, font: FontId) {
        self.fallbacks.push(font);
    }

    /// Font and glyph for a character: the wanted font, then the fallbacks,
    /// then a question mark.
    fn glyph(&self, font: FontId, ch: char) -> (FontId, GlyphId, char) {
        let find = |c: char| {
            std::iter::once(font)
                .chain(self.fallbacks.iter().copied())
                .find_map(|f| self.fonts[f.0].face.glyph_index(c).map(|g| (f, g, c)))
        };
        find(ch)
            .or_else(|| find(MISSING))
            .unwrap_or((font, GlyphId(0), MISSING))
    }

    /// Whether the font itself (without fallbacks) has the character.
    #[cfg(test)]
    pub fn covers(&self, font: FontId, ch: char) -> bool {
        self.fonts[font.0].face.glyph_index(ch).is_some()
    }

    /// Width of a text in points.
    pub fn text_width(&self, font: FontId, size: f32, text: &str) -> f32 {
        text.chars()
            .map(|c| {
                let (f, g, _) = self.glyph(font, c);
                self.fonts[f.0].advance(g)
            })
            .sum::<f32>()
            * size
            / 1000.0
    }

    /// The text itself if it fits into `max_width`, otherwise shortened with
    /// an ellipsis at the end.
    pub fn fit(&self, font: FontId, size: f32, text: &str, max_width: f32) -> String {
        if self.text_width(font, size, text) <= max_width {
            return text.to_string();
        }
        let chars: Vec<char> = text.chars().collect();
        // longest beginning that still fits together with the ellipsis
        for keep in (1..chars.len()).rev() {
            let mut short: String = chars[..keep].iter().collect();
            short.truncate(short.trim_end().len());
            short.push('…');
            if self.text_width(font, size, &short) <= max_width {
                return short;
            }
        }
        String::new()
    }

    /// Starts a new page and makes it the current one.
    pub fn new_page(&mut self) {
        self.pages.push(Content::new());
        self.current = self.pages.len() - 1;
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    /// Continues drawing on an earlier page (e.g. footers with the page
    /// total once all pages exist).
    pub fn select_page(&mut self, index: usize) {
        self.current = index.min(self.pages.len().saturating_sub(1));
    }

    /// Text with its left end at `x` and its baseline at `y`.
    pub fn text(&mut self, font: FontId, size: f32, color: Color, x: f32, y: f32, text: &str) {
        if self.pages.is_empty() || text.is_empty() {
            return;
        }
        // split into runs of the same font (fallback for missing characters)
        let mut runs: Vec<(FontId, Vec<u8>, f32)> = Vec::new();
        for ch in text.chars() {
            let (f, glyph, ch) = self.glyph(font, ch);
            let advance = self.fonts[f.0].advance(glyph) * size / 1000.0;
            let id = self.fonts[f.0].use_glyph(glyph, ch);
            match runs.last_mut() {
                Some((rf, codes, w)) if *rf == f => {
                    codes.extend(id.to_be_bytes());
                    *w += advance;
                }
                _ => runs.push((f, id.to_be_bytes().to_vec(), advance)),
            }
        }
        let page_h = self.size.1;
        let content = &mut self.pages[self.current];
        content.set_fill_rgb(color.0, color.1, color.2);
        content.begin_text();
        let mut pen = x;
        for (f, codes, w) in &runs {
            content.set_font(Name(font_name(*f).as_bytes()), size);
            content.set_text_matrix([1.0, 0.0, 0.0, 1.0, pen, page_h - y]);
            content.show(Str(codes));
            pen += w;
        }
        content.end_text();
    }

    /// Text with its right end at `x`.
    pub fn text_right(
        &mut self,
        font: FontId,
        size: f32,
        color: Color,
        x: f32,
        y: f32,
        text: &str,
    ) {
        let w = self.text_width(font, size, text);
        self.text(font, size, color, x - w, y, text);
    }

    /// Filled rectangle, `y` is its top edge.
    pub fn rect(&mut self, x: f32, y: f32, w: f32, h: f32, color: Color) {
        let page_h = self.size.1;
        if let Some(content) = self.pages.get_mut(self.current) {
            content.set_fill_rgb(color.0, color.1, color.2);
            content.rect(x, page_h - y - h, w, h);
            content.fill_nonzero();
        }
    }

    /// Horizontal line from `x1` to `x2`, `y` is its center.
    pub fn hline(&mut self, x1: f32, x2: f32, y: f32, thickness: f32, color: Color) {
        let page_h = self.size.1;
        if let Some(content) = self.pages.get_mut(self.current) {
            content.set_stroke_rgb(color.0, color.1, color.2);
            content.set_line_width(thickness);
            content.move_to(x1, page_h - y);
            content.line_to(x2, page_h - y);
            content.stroke();
        }
    }

    /// Writes the PDF file. `title` goes into the document properties.
    pub fn finish(self, title: &str) -> Result<Vec<u8>, String> {
        let mut next = 1;
        let mut alloc = || {
            let r = Ref::new(next);
            next += 1;
            r
        };
        let catalog_id = alloc();
        let tree_id = alloc();
        let info_id = alloc();
        let mut pdf = Pdf::new();
        pdf.catalog(catalog_id).pages(tree_id);
        pdf.document_info(info_id)
            .title(TextStr(title))
            .creator(TextStr("DMXCraft"))
            .producer(TextStr("DMXCraft"));

        // Fonts that were used, each reduced to its used glyphs
        let mut font_refs: Vec<(String, Ref)> = Vec::new();
        for (i, font) in self.fonts.iter().enumerate() {
            if font.remap.num_gids() <= 1 {
                continue;
            }
            let id = alloc();
            let ids = [alloc(), alloc(), alloc(), alloc()];
            write_font(&mut pdf, font, id, ids)?;
            font_refs.push((font_name(FontId(i)), id));
        }

        let page_ids: Vec<Ref> = self.pages.iter().map(|_| alloc()).collect();
        pdf.pages(tree_id)
            .kids(page_ids.iter().copied())
            .count(page_ids.len() as i32);
        for (content, page_id) in self.pages.into_iter().zip(&page_ids) {
            let content_id = alloc();
            let mut page = pdf.page(*page_id);
            page.media_box(Rect::new(0.0, 0.0, self.size.0, self.size.1));
            page.parent(tree_id);
            page.contents(content_id);
            {
                let mut resources = page.resources();
                let mut fonts = resources.fonts();
                for (name, id) in &font_refs {
                    fonts.pair(Name(name.as_bytes()), *id);
                }
            }
            page.finish();
            let data = deflate(content.finish().as_slice());
            pdf.stream(content_id, &data).filter(Filter::FlateDecode);
        }
        Ok(pdf.finish())
    }
}

/// Resource name of a font on the pages.
fn font_name(font: FontId) -> String {
    format!("F{}", font.0 + 1)
}

const SYSTEM_INFO: SystemInfo<'static> = SystemInfo {
    registry: Str(b"Adobe"),
    ordering: Str(b"Identity"),
    supplement: 0,
};

/// Embeds a font as a composite font whose character codes are the glyph ids
/// of the subset (Identity-H), with the widths and a table back to Unicode.
/// `ids`: descendant font, descriptor, font file, Unicode map.
fn write_font(pdf: &mut Pdf, font: &Font<'_>, id: Ref, ids: [Ref; 4]) -> Result<(), String> {
    let [cid_id, descriptor_id, file_id, cmap_id] = ids;
    let face = &font.face;
    let subset = subsetter::subset(font.data, 0, &font.remap).map_err(|e| e.to_string())?;
    let glyphs: Vec<u16> = font.remap.remapped_gids().collect();

    // Subsets are marked with six letters in front of the name
    let seed = glyphs.iter().fold(0x811c_9dc5_u32, |h, g| {
        (h ^ u32::from(*g)).wrapping_mul(0x0100_0193)
    });
    let tag: String = (0..6)
        .map(|i| char::from(b'A' + ((seed >> (i * 5)) % 26) as u8))
        .collect();
    let ps_name = face
        .names()
        .into_iter()
        .filter(|n| n.name_id == ttf_parser::name_id::POST_SCRIPT_NAME)
        .find_map(|n| n.to_string())
        .map(|n| {
            n.chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
                .collect::<String>()
        })
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "Font".into());
    let base_font = format!("{tag}+{ps_name}");
    let base_font = Name(base_font.as_bytes());

    pdf.type0_font(id)
        .base_font(base_font)
        .encoding_predefined(Name(b"Identity-H"))
        .descendant_font(cid_id)
        .to_unicode(cmap_id);

    let mut cid = pdf.cid_font(cid_id);
    cid.subtype(CidFontType::Type2);
    cid.base_font(base_font);
    cid.system_info(SYSTEM_INFO);
    cid.font_descriptor(descriptor_id);
    cid.default_width(0.0);
    cid.cid_to_gid_map_predefined(Name(b"Identity"));
    cid.widths()
        .consecutive(0, glyphs.iter().map(|g| font.advance(GlyphId(*g))));
    cid.finish();

    let scale = 1000.0 / f32::from(face.units_per_em());
    let bbox = face.global_bounding_box();
    let mut flags = FontFlags::NON_SYMBOLIC;
    if face.is_monospaced() {
        flags |= FontFlags::FIXED_PITCH;
    }
    let ascent = f32::from(face.ascender()) * scale;
    pdf.font_descriptor(descriptor_id)
        .name(base_font)
        .flags(flags)
        .bbox(Rect::new(
            f32::from(bbox.x_min) * scale,
            f32::from(bbox.y_min) * scale,
            f32::from(bbox.x_max) * scale,
            f32::from(bbox.y_max) * scale,
        ))
        .italic_angle(face.italic_angle())
        .ascent(ascent)
        .descent(f32::from(face.descender()) * scale)
        .cap_height(
            face.capital_height()
                .map_or(ascent, |h| f32::from(h) * scale),
        )
        // usual estimate from the weight, the value is only a hint for viewers
        .stem_v(10.0 + 0.244 * (f32::from(face.weight().to_number()) - 50.0))
        .font_file2(file_id);

    let data = deflate(&subset);
    pdf.stream(file_id, &data)
        .filter(Filter::FlateDecode)
        .pair(Name(b"Length1"), subset.len() as i32);

    let mut cmap = UnicodeCmap::<u16>::new(Name(b"Custom"), SYSTEM_INFO);
    for (glyph, ch) in font.chars.iter().enumerate().skip(1) {
        cmap.pair(glyph as u16, *ch);
    }
    let cmap = cmap.finish();
    pdf.cmap(cmap_id, cmap.as_slice())
        .name(Name(b"Custom"))
        .system_info(SYSTEM_INFO);
    Ok(())
}

fn deflate(data: &[u8]) -> Vec<u8> {
    let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    // writing into a Vec cannot fail
    let _ = enc.write_all(data);
    enc.finish().unwrap_or_default()
}
