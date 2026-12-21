//! The Touch tab with Stream Deck pages, operated like by a user: texts are
//! looked up on the drawn page and clicked.

use super::*;
use dmxcraft_core::{DmxFrame, Engine, Step};
use egui::epaint::ClippedShape;
use egui::{Event, Modifiers, PointerButton};

const SIZE: egui::Vec2 = vec2(1200.0, 800.0);

struct Desk {
    ctx: egui::Context,
    e: Engine,
    st: AppState,
    view: TouchView,
    time: f64,
    shapes: Vec<ClippedShape>,
}

/// Position of a text on the page (the last drawn one, so menus win).
fn find(shapes: &[ClippedShape], text: &str) -> Option<Pos2> {
    fn walk(s: &Shape, text: &str, out: &mut Option<Pos2>) {
        match s {
            Shape::Vec(v) => v.iter().for_each(|s| walk(s, text, out)),
            Shape::Text(t) if t.galley.text() == text => {
                *out = Some(t.visual_bounding_rect().center());
            }
            _ => {}
        }
    }
    let mut out = None;
    for s in shapes {
        walk(&s.shape, text, &mut out);
    }
    out
}

impl Desk {
    fn new() -> Self {
        let mut show = Show::new("T", 8);
        let z = show.add_zone("Colors");
        for n in ["Red", "Blue"] {
            show.add_scene(n, Some(z), vec![Step::new(Vec::new())]);
        }
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut d = Self {
            ctx,
            e: Engine::new(show),
            st: AppState::new(String::new()),
            view: TouchView::default(),
            time: 0.0,
            shapes: Vec::new(),
        };
        d.frame(vec![]);
        d
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 0.1;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let frame = DmxFrame::new(1);
        let (e, st, view) = (&mut self.e, &mut self.st, &mut self.view);
        let mut out = self.ctx.run_ui(input, |ui| {
            let mut cx = ViewCtx {
                engine: e,
                state: st,
                frame: &frame,
            };
            view.ui(ui, &mut cx);
        });
        out.textures_delta.clear();
        self.shapes = out.shapes;
    }

    fn button(&mut self, pos: Pos2, pressed: bool) {
        self.frame(vec![Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }]);
    }

    fn click(&mut self, pos: Pos2) {
        self.frame(vec![Event::PointerMoved(pos)]);
        self.button(pos, true);
        self.button(pos, false);
        self.frame(vec![]);
        self.frame(vec![]);
    }

    fn click_text(&mut self, text: &str) {
        let pos = find(&self.shapes, text).unwrap_or_else(|| panic!("“{text}” is not shown"));
        self.click(pos);
    }

    fn drag(&mut self, from: Pos2, to: Pos2) {
        self.frame(vec![Event::PointerMoved(from)]);
        self.button(from, true);
        for k in 1..=4 {
            let p = from + (to - from) * (k as f32 / 4.0);
            self.frame(vec![Event::PointerMoved(p)]);
        }
        self.button(to, false);
        self.frame(vec![]);
    }

    fn page(&self) -> &dmxcraft_core::touch::TouchPage {
        self.e
            .show()
            .touch
            .page(self.st.touch_page.unwrap())
            .unwrap()
    }

    /// Center of a slot while the edit bar is open or closed.
    fn at(&self, slot: DeckSlot) -> Pos2 {
        let geo = self.view.deck_geometry.as_ref().unwrap();
        geo.rect(slot).center()
    }

    /// New page from the “Add page” menu.
    fn add_deck(&mut self, grid_text: &str) {
        self.click_text("Add page");
        let sub = find(&self.shapes, "Stream Deck page").unwrap();
        self.click(sub);
        self.click_text(grid_text);
    }
}

const K: fn(u8, u8) -> DeckSlot = DeckSlot::Key;

#[test]
fn page_is_added_filled_and_arranged() {
    let mut d = Desk::new();
    d.add_deck("3 × 5  –  MK.2");
    assert_eq!(d.page().deck, Some(DeckGrid::new(5, 3, 0)));
    assert!(d.st.touch_edit, "a new surface starts in edit mode");
    // an empty key becomes a button, which is selected
    let p = d.at(K(1, 0));
    d.click(p);
    let id = d.page().deck_item(K(1, 0)).unwrap().id;
    assert_eq!(d.st.touch_sel, Some(id));
    assert!(find(&d.shapes, "Choose target …").is_some());
    // drag it to an empty key
    let (a, b) = (d.at(K(1, 0)), d.at(K(4, 2)));
    d.drag(a, b);
    assert_eq!(d.page().deck_item(K(4, 2)).unwrap().id, id);
    // nothing selected: the settings of the page
    d.click(pos2(4.0, 400.0));
    assert_eq!(d.st.touch_sel, None);
    d.click_text("Fill from bank");
    d.click_text("Colors");
    let label = |d: &Desk, s| d.page().deck_item(s).unwrap().label.clone();
    assert_eq!(label(&d, K(0, 0)), "Red");
    assert_eq!(label(&d, K(1, 0)), "Blue");
    // dropped on an occupied key: they swap
    let (a, b) = (d.at(K(0, 0)), d.at(K(1, 0)));
    d.drag(a, b);
    assert_eq!(label(&d, K(0, 0)), "Blue");
    assert_eq!(label(&d, K(1, 0)), "Red");
}

#[test]
fn keys_trigger_when_not_editing() {
    let mut d = Desk::new();
    d.add_deck("3 × 5  –  MK.2");
    let page = d.st.touch_page.unwrap();
    let scene = d.e.show().scenes[0].id;
    let b = scene_button(d.e.show(), scene).unwrap();
    d.e.show_mut().touch.add_item(page, b);
    d.click_text("Edit");
    assert!(!d.st.touch_edit);
    let (key, empty) = (d.at(K(0, 0)), d.at(K(3, 1)));
    d.click(key);
    let fired: Vec<bool> = d.st.touch_fire.drain(..).map(|f| f.1).collect();
    assert_eq!(fired, [true, false]);
    d.click(empty);
    assert!(d.st.touch_fire.is_empty());
    assert_eq!(d.page().items.len(), 1, "no new key outside edit mode");
}

#[test]
fn page_key_changes_the_page_shown() {
    use dmxcraft_core::touch::DeckTarget;
    let mut d = Desk::new();
    let t = &mut d.e.show_mut().touch;
    let a = t.add_deck_page("A", DeckGrid::new(3, 2, 0));
    let b = t.add_deck_page("B", DeckGrid::new(3, 2, 0));
    for p in [a, b] {
        let mut i = TouchItem::new(TouchKind::Button);
        i.control = Some(Control::DeckPage {
            target: DeckTarget::Next,
        });
        t.add_item(p, i);
    }
    d.frame(vec![]);
    d.frame(vec![]);
    assert_eq!(d.st.touch_page, Some(a));
    let pos = d.at(K(0, 0));
    d.click(pos);
    assert_eq!(d.st.touch_page, Some(b));
    assert_eq!(d.st.deck_goto, None, "the devices keep their page");
    let pos = d.at(K(0, 0));
    d.click(pos);
    assert_eq!(d.st.touch_page, Some(a));
}

#[test]
fn dial_follows_the_mouse() {
    let mut d = Desk::new();
    let t = &mut d.e.show_mut().touch;
    let p = t.add_deck_page("A", DeckGrid::new(4, 2, 4));
    let mut i = TouchItem::new(TouchKind::Knob);
    i.control = Some(Control::Master);
    t.add_item(p, i);
    d.frame(vec![]);
    d.frame(vec![]);
    let from = d.at(DeckSlot::Dial(0));
    d.drag(from, from - vec2(40.0, 0.0));
    let last = d.st.touch_fire.last().unwrap();
    assert!(last.3 && last.2 < 127, "turned down: {}", last.2);
}

#[test]
fn page_is_offered_in_the_web_remote_by_a_switch() {
    let mut d = Desk::new();
    d.add_deck("2 × 3  –  Mini");
    assert!(!d.page().in_remote());
    // the switch lies to the right of its label
    let label = find(&d.shapes, "In web remote").unwrap();
    for dx in [90.0, 100.0, 110.0, 120.0, 130.0, 140.0] {
        d.click(label + vec2(dx, 0.0));
        if d.page().in_remote() {
            return;
        }
    }
    panic!("switch not found");
}
