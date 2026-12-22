use super::*;
use eframe::egui::{Event, Modifiers, PointerButton, Pos2, RawInput};

struct Panel {
    ctx: egui::Context,
    tl: Timeline,
    ids: Vec<u32>,
    time: f64,
    texts: Vec<(String, Rect)>,
}

impl Panel {
    fn new(tl: Timeline, ids: Vec<u32>) -> Self {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut p = Self {
            ctx,
            tl,
            ids,
            time: 0.0,
            texts: Vec::new(),
        };
        p.frame(vec![]);
        p.frame(vec![]);
        p
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += 0.1;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(300.0, 700.0))),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let (tl, ids) = (&mut self.tl, &self.ids);
        let mut out = self.ctx.run_ui(input, |ui| {
            multi_block_props(ui, tl, ids, theme::accent(), true);
        });
        out.textures_delta.clear();
        self.texts = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => {
                    Some((t.galley.text().to_string(), t.visual_bounding_rect()))
                }
                _ => None,
            })
            .collect();
    }

    fn at(&self, text: &str) -> Pos2 {
        let hit = self.texts.iter().find(|(s, _)| s == text);
        hit.unwrap_or_else(|| panic!("“{text}” is not shown: {:?}", self.texts))
            .1
            .center()
    }

    fn click(&mut self, pos: Pos2) {
        self.frame(vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            self.frame(vec![Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            }]);
        }
        self.frame(vec![]);
        self.frame(vec![]);
    }

    /// Click the switch at the right end of a row.
    fn switch(&mut self, label: &str) {
        let y = self.at(label).y;
        // (inside the margin of the panel)
        self.click(pos2(275.0, y));
    }

    fn clip(&self, i: usize) -> &Clip {
        self.tl.clip(self.ids[i]).unwrap().1
    }
}

fn scenes(n: u32) -> (Timeline, Vec<u32>) {
    let mut tl = Timeline::default();
    let ids = (0..n)
        .map(|i| {
            let start = u64::from(i) * 5000;
            tl.add_clip(0, ClipContent::Scene(SceneId(i + 1)), start, 2000)
        })
        .collect();
    (tl, ids)
}

#[test]
fn layer_goes_to_all_even_if_the_first_already_has_it() {
    let (mut tl, ids) = scenes(3);
    tl.clip_mut(ids[0]).unwrap().layer = Layer::Cover;
    tl.clip_mut(ids[1]).unwrap().fade_in_ms = 300;
    let mut p = Panel::new(tl, ids);
    p.at("3 blocks");
    p.click(p.at("Mixed"));
    p.click(p.at("Cover lower tracks"));
    for i in 0..3 {
        assert_eq!(p.clip(i).layer, Layer::Cover);
    }
    // everything else stays per block
    assert_eq!((p.clip(0).fade_in_ms, p.clip(1).fade_in_ms), (0, 300));
    assert_eq!((p.clip(1).start_ms, p.clip(2).start_ms), (5000, 10_000));
}

#[test]
fn mixed_switch_turns_all_on_first() {
    let (mut tl, ids) = scenes(2);
    tl.clip_mut(ids[1]).unwrap().looped = false;
    let mut p = Panel::new(tl, ids);
    p.switch("Endless loop");
    assert!(p.clip(0).looped && p.clip(1).looped);
    p.switch("Endless loop");
    assert!(!p.clip(0).looped && !p.clip(1).looped);
}

#[test]
fn prepare_and_its_channels_for_all() {
    let (mut tl, ids) = scenes(2);
    let own = Prepare {
        lead_ms: 4000,
        ..Default::default()
    };
    tl.clip_mut(ids[0]).unwrap().prepare = Some(own);
    let mut p = Panel::new(tl, ids);
    p.switch("Pre-position");
    p.click(p.at("Gobo"));
    let (a, b) = (p.clip(0).prepare.unwrap(), p.clip(1).prepare.unwrap());
    assert!(a.gobo && b.gobo);
    assert_eq!((a.lead_ms, b.lead_ms), (4000, Prepare::default().lead_ms));
}

#[test]
fn light_settings_leave_media_blocks_alone() {
    let (mut tl, mut ids) = scenes(1);
    let audio: ClipContent =
        serde_json::from_value(serde_json::json!({ "Audio": { "path": "a.mp3" } })).unwrap();
    ids.push(tl.add_clip(1, audio, 0, 4000));
    let mut p = Panel::new(tl, ids);
    p.click(p.at("Blend over lower tracks"));
    p.click(p.at("Cover lower tracks"));
    p.switch("Pre-position");
    assert_eq!(p.clip(0).layer, Layer::Cover);
    assert!(p.clip(0).prepare.is_some());
    assert_eq!(p.clip(1).layer, Layer::Blend);
    assert!(p.clip(1).prepare.is_none());
}
