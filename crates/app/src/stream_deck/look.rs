//! How a Stream Deck key looks: a black key with a strip in its color while
//! it is off, filled with the color while it is on – easier to tell apart on
//! a small key in the dark than the frame of the touch buttons.
//!
//! The same code draws the keys in the Touch tab and for the device.

use dmxcraft_core::mapping::Control;
use dmxcraft_core::touch::{ButtonStyle, DeckTarget, ImageFit, TouchItem, TouchKind};
use dmxcraft_core::venue::model::Blob;
use dmxcraft_core::Show;
use eframe::egui::{self, pos2, vec2, Align2, Color32, Rect, Stroke, StrokeKind};

use crate::ui::theme;
use crate::ui::widgets::icon_library;
use crate::views::touch::{
    display_label, icons_only, label_galley, paint_contain, paint_cover, text_on, UNIT,
};

/// Everything that determines the picture of a key. Two equal looks give the
/// same picture, so an unchanged key is not sent again.
#[derive(Clone, Debug, PartialEq)]
pub struct KeyLook {
    pub label: String,
    pub color: [u8; 3],
    /// The color was chosen by the user (the style “Image only” fills with it).
    pub own_color: bool,
    pub text_color: Option<[u8; 3]>,
    /// Points on a key of [`UNIT`] pixels, 0 = automatic.
    pub text_size: f32,
    pub image: Option<Blob>,
    pub image_fit: ImageFit,
    /// Only color, image and text, no strip or frame.
    pub plain: bool,
    /// Works only while it is held.
    pub flash: bool,
    /// Changes the page: has no state.
    pub page_key: bool,
    pub on: bool,
    pub pressed: bool,
    /// Progress of a long press in steps of 5 %.
    pub hold: Option<u8>,
    /// Dial: value in percent.
    pub value: Option<u8>,
}

fn rgb(c: Color32) -> [u8; 3] {
    [c.r(), c.g(), c.b()]
}

impl KeyLook {
    /// Look of an element in a state. `value`: only for dials.
    pub fn of(show: &Show, item: &TouchItem, on: bool, value: f32) -> Self {
        let item = item.in_state(on);
        let page_key = matches!(item.control, Some(Control::DeckPage { .. }));
        let color = item.color.unwrap_or_else(|| match item.control {
            Some(Control::Blackout | Control::StopAll) => rgb(theme::DANGER),
            Some(Control::DeckPage { .. }) => rgb(theme::KEY_NEUTRAL),
            _ => rgb(theme::accent()),
        });
        let dial = item.kind == TouchKind::Knob;
        Self {
            label: display_label(show, &item),
            color,
            own_color: item.color.is_some(),
            text_color: item.text_color,
            text_size: item.text_size,
            image: item
                .image
                .and_then(|id| show.touch.image(id))
                .map(|i| i.data.clone()),
            image_fit: item.image_fit,
            plain: item.style == ButtonStyle::Image,
            flash: item.flash && !dial,
            page_key,
            on,
            pressed: false,
            hold: None,
            value: dial.then(|| (value * 100.0).round().clamp(0.0, 100.0) as u8),
        }
    }

    /// A key without an element: black.
    pub fn empty() -> Self {
        Self {
            label: String::new(),
            color: [0; 3],
            own_color: false,
            text_color: None,
            text_size: 0.0,
            image: None,
            image_fit: ImageFit::Fill,
            plain: true,
            flash: false,
            page_key: false,
            on: false,
            pressed: false,
            hold: None,
            value: None,
        }
    }

    pub fn pressed(mut self, pressed: bool, hold: Option<f32>) -> Self {
        self.pressed = pressed;
        self.hold = hold.map(|k| (k.clamp(0.0, 1.0) * 20.0) as u8);
        self
    }
}

/// Is the page a key switches to the one that is shown?
pub fn shows_page(item: &TouchItem, current: Option<u32>) -> Option<bool> {
    match item.control {
        Some(Control::DeckPage {
            target: DeckTarget::Page { id },
        }) => Some(current == Some(id)),
        Some(Control::DeckPage { .. }) => Some(false),
        _ => None,
    }
}

/// Text as large as it fits: no word is broken and all lines are visible.
fn fitted(
    p: &egui::Painter,
    label: &str,
    size: Option<f32>,
    color: Color32,
    room: egui::Vec2,
    key: f32,
) -> std::sync::Arc<egui::Galley> {
    if let Some(s) = size {
        return label_galley(p, label, s, color, room.x);
    }
    if icons_only(label) {
        return label_galley(p, label, key * 0.46, color, room.x);
    }
    const SIZES: [f32; 8] = [0.25, 0.22, 0.195, 0.175, 0.155, 0.14, 0.125, 0.11];
    let words = label.replace(' ', "\n");
    let mut last = None;
    for s in SIZES {
        let s = s * key;
        let widest = label_galley(p, &words, s, color, f32::INFINITY).size().x;
        let g = label_galley(p, label, s, color, room.x);
        if widest <= room.x && g.size().y <= room.y {
            return g;
        }
        last = Some(g);
    }
    last.unwrap_or_else(|| label_galley(p, label, key * 0.11, color, room.x))
}

/// Draw a key.
pub fn paint_key(
    p: &egui::Painter,
    rect: Rect,
    radius: f32,
    l: &KeyLook,
    tex: Option<&egui::TextureHandle>,
) {
    let s = rect.width().min(rect.height());
    let p = &p.with_clip_rect(p.clip_rect().intersect(rect));
    let color = theme::rgb(l.color);
    p.rect_filled(rect, radius, theme::KEY_BG);
    let filled = if l.plain { l.own_color } else { l.on };
    let fill = match (filled, l.pressed) {
        (true, false) => Some(color),
        (true, true) => Some(color.gamma_multiply(0.7)),
        (false, true) => Some(color.gamma_multiply(0.35)),
        (false, false) => None,
    };
    if let Some(c) = fill {
        p.rect_filled(rect, radius, c);
    }
    let bar = (s * 0.07).max(3.0);
    if let Some(tex) = tex {
        let alpha = if l.pressed { 0.7 } else { 1.0 };
        match l.image_fit {
            ImageFit::Fill => paint_cover(p, rect, tex, alpha),
            ImageFit::Fit => paint_contain(p, rect, tex, alpha),
        }
        // the image covers the filled key: a frame shows that it is on
        if l.on && !l.plain {
            p.rect_stroke(rect, radius, Stroke::new(bar, color), StrokeKind::Inside);
        }
    }
    let strip = !l.on && !l.plain && !l.page_key;
    if strip {
        let r = Rect::from_min_max(pos2(rect.left(), rect.bottom() - bar), rect.max);
        p.rect_filled(r, 0.0, color);
    }
    let text = l.text_color.map(theme::rgb).unwrap_or_else(|| {
        if tex.is_none() && filled {
            text_on(color)
        } else {
            theme::KEY_TEXT
        }
    });
    if !l.label.is_empty() {
        let margin = s * 0.06;
        let area = Rect::from_min_max(
            rect.min + vec2(margin, margin),
            // room for the strip also while on: the text stays in its place
            rect.max - vec2(margin, margin + if l.plain { 0.0 } else { bar }),
        );
        let size = (l.text_size > 0.0).then(|| l.text_size * s / UNIT);
        let g = fitted(p, &l.label, size, text, area.size(), s);
        // halign center: the galley is laid out around x = 0
        let pos = pos2(area.center().x, area.center().y - g.size().y * 0.5);
        if tex.is_some() {
            // readable on any image
            p.galley(pos + vec2(1.0, 1.0), g.clone(), Color32::BLACK);
        }
        p.galley(pos, g, text);
    }
    if l.flash && !l.plain {
        let c = if l.on && tex.is_none() { text } else { color };
        let at = rect.right_top() + vec2(-s * 0.14, s * 0.14);
        icon_library::paint(p, at, "lightning", s * 0.2, c);
    }
    if let Some(h) = l.hold {
        let w = rect.width() * f32::from(h) / 20.0;
        let r = Rect::from_min_size(pos2(rect.left(), rect.bottom() - bar), vec2(w, bar));
        p.rect_filled(r, 0.0, Color32::WHITE);
    }
}

/// Draw a dial's part of the display strip: name, value and a bar.
pub fn paint_dial(p: &egui::Painter, rect: Rect, radius: f32, l: &KeyLook) {
    let p = &p.with_clip_rect(p.clip_rect().intersect(rect));
    p.rect_filled(rect, radius, theme::KEY_BG);
    let h = rect.height();
    let text = l.text_color.map_or(theme::KEY_TEXT, theme::rgb);
    let inner = rect.shrink2(vec2(h * 0.14, h * 0.1));
    let value = l.value.unwrap_or(0);
    let room = vec2(inner.width(), h * 0.34);
    let g = fitted(p, &l.label, None, text, room, h * 1.1);
    p.galley(pos2(inner.center().x, inner.top()), g, text);
    p.text(
        pos2(inner.center().x, rect.top() + h * 0.58),
        Align2::CENTER_CENTER,
        format!("{value} %"),
        egui::FontId::proportional(h * 0.22),
        text,
    );
    let track = Rect::from_min_max(
        pos2(inner.left(), inner.bottom() - h * 0.12),
        inner.right_bottom(),
    );
    p.rect_filled(track, h * 0.06, theme::KEY_TRACK);
    let level = Rect::from_min_size(
        track.min,
        vec2(track.width() * f32::from(value) / 100.0, track.height()),
    );
    p.rect_filled(level, h * 0.06, theme::rgb(l.color));
}

/// Name of the page (window of the Neo).
pub fn paint_page_name(p: &egui::Painter, rect: Rect, name: &str) {
    p.rect_filled(rect, 0.0, theme::KEY_BG);
    let g = fitted(
        p,
        name,
        None,
        theme::KEY_TEXT,
        rect.size() * 0.9,
        rect.height() * 1.8,
    );
    p.galley(
        pos2(rect.center().x, rect.center().y - g.size().y * 0.5),
        g,
        theme::KEY_TEXT,
    );
}
