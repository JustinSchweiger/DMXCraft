use super::*;
use dmxcraft_core::mapping::SceneTarget;
use dmxcraft_core::touch::{TouchItem, TouchKind};
use dmxcraft_core::{SceneId, Show, Step};

const MK2: DeckGrid = DeckGrid {
    cols: 5,
    rows: 3,
    dials: 0,
};
const PLUS: DeckGrid = DeckGrid {
    cols: 4,
    rows: 2,
    dials: 4,
};

fn button(control: Control) -> TouchItem {
    let mut i = TouchItem::new(TouchKind::Button);
    i.control = Some(control);
    i
}

fn scene(id: SceneId) -> Control {
    Control::Scene {
        target: SceneTarget::Scene { id },
    }
}

/// Engine with a scene on key 0 of a page, and a device that shows it.
fn setup(edit: impl FnOnce(&mut TouchItem)) -> (Engine, AppState, Unit, u32) {
    let mut show = Show::new("T", 8);
    let z = show.add_zone("A");
    let s = show.add_scene("Intro", Some(z), vec![Step::new(Vec::new())]);
    let p = show.touch.add_deck_page("D", MK2);
    let mut i = button(scene(s));
    edit(&mut i);
    show.touch.add_item(p, i);
    let unit = Unit {
        page: Some(p),
        ..Default::default()
    };
    (Engine::new(show), AppState::new(String::new()), unit, p)
}

/// What was triggered: pressed or released.
fn fired(st: &mut AppState) -> Vec<bool> {
    std::mem::take(&mut st.touch_fire)
        .into_iter()
        .map(|f| f.1)
        .collect()
}

#[test]
fn pages_cycle_among_those_that_fit() {
    let mut t = TouchLayout::default();
    let a = t.add_deck_page("A", MK2);
    t.add_page("touch");
    let big = t.add_deck_page("XL", DeckGrid::new(8, 4, 0));
    let b = t.add_deck_page("B", DeckGrid::new(3, 2, 0));
    let go = |cur, target| go_to(&t, MK2, Some(cur), target).unwrap();
    assert_eq!(go(a, DeckTarget::Next), b);
    assert_eq!(go(b, DeckTarget::Next), a);
    assert_eq!(go(a, DeckTarget::Previous), b);
    assert_eq!(go(a, DeckTarget::Page { id: b }), b);
    // too large for the device: stays
    assert_eq!(go(a, DeckTarget::Page { id: big }), a);
    assert_eq!(
        go_to(&t, DeckGrid::new(1, 1, 0), None, DeckTarget::Next),
        None
    );
}

#[test]
fn devices_start_with_their_own_page() {
    let mut t = TouchLayout::default();
    let small = t.add_deck_page("small", DeckGrid::new(3, 2, 0));
    let a = t.add_deck_page("A", MK2);
    let b = t.add_deck_page("B", MK2);
    assert_eq!(first_page(&t, MK2, &[]), Some(a));
    // a second device of the same kind shows the next one
    assert_eq!(first_page(&t, MK2, &[a]), Some(b));
    assert_eq!(first_page(&t, MK2, &[a, b]), Some(small));
    assert_eq!(first_page(&t, MK2, &[a, b, small]), Some(a));
    assert_eq!(first_page(&t, DeckGrid::new(3, 1, 0), &[]), None);
}

#[test]
fn key_triggers_like_a_touch_button() {
    let (e, mut st, mut u, _) = setup(|_| {});
    u.key(&e, &mut st, MK2, 0, true);
    assert_eq!(fired(&mut st), [true]);
    u.key(&e, &mut st, MK2, 0, false);
    assert_eq!(fired(&mut st), [false]);
    // an empty key and one beyond the page
    u.key(&e, &mut st, MK2, 7, true);
    u.key(&e, &mut st, MK2, 99, true);
    assert!(fired(&mut st).is_empty());
}

#[test]
fn lock_blocks_presses_but_not_releases() {
    let (e, mut st, mut u, _) = setup(|i| i.flash = true);
    u.key(&e, &mut st, MK2, 0, true);
    st.locked = true;
    st.lock_playback = true;
    u.key(&e, &mut st, MK2, 0, false);
    assert_eq!(fired(&mut st), [true, false]);
    u.key(&e, &mut st, MK2, 0, true);
    assert!(fired(&mut st).is_empty());
}

#[test]
fn unplugging_releases_held_keys() {
    let (e, mut st, mut u, _) = setup(|i| i.flash = true);
    u.key(&e, &mut st, MK2, 0, true);
    fired(&mut st);
    u.release_all(&mut st);
    assert_eq!(fired(&mut st), [false]);
    u.release_all(&mut st);
    assert!(fired(&mut st).is_empty());
}

#[test]
fn long_press_waits() {
    let (e, mut st, mut u, _) = setup(|i| i.long_press = true);
    u.key(&e, &mut st, MK2, 0, true);
    u.long_presses(&e, &mut st, MK2);
    // let go too early: nothing happens
    u.key(&e, &mut st, MK2, 0, false);
    assert!(fired(&mut st).is_empty());
    u.key(&e, &mut st, MK2, 0, true);
    let long_ago = Instant::now().checked_sub(Duration::from_millis(LONG_PRESS_MS + 50));
    u.held.get_mut(&0).unwrap().since = long_ago.unwrap();
    u.long_presses(&e, &mut st, MK2);
    u.long_presses(&e, &mut st, MK2);
    assert_eq!(fired(&mut st), [true], "only once");
    u.key(&e, &mut st, MK2, 0, false);
    assert_eq!(fired(&mut st), [false]);
}

#[test]
fn page_key_changes_the_page_of_this_device() {
    let (mut e, mut st, mut u, first) = setup(|_| {});
    let second = e.show_mut().touch.add_deck_page("E", MK2);
    e.show_mut().touch.add_item(
        first,
        button(Control::DeckPage {
            target: DeckTarget::Next,
        }),
    );
    // a scene key held across the change is still released
    u.key(&e, &mut st, MK2, 0, true);
    u.key(&e, &mut st, MK2, 1, true);
    assert_eq!(u.page, Some(second));
    u.key(&e, &mut st, MK2, 1, false);
    u.key(&e, &mut st, MK2, 0, false);
    // (releasing a page key does nothing)
    assert_eq!(fired(&mut st).iter().filter(|p| **p).count(), 1);
}

#[test]
fn dial_turns_the_value_in_steps() {
    let mut show = Show::new("T", 8);
    let p = show.touch.add_deck_page("D", PLUS);
    let mut i = TouchItem::new(TouchKind::Knob);
    i.control = Some(Control::Master);
    show.touch.add_item(p, i);
    let mut e = Engine::new(show);
    e.set_master(0.5);
    let mut st = AppState::new(String::new());
    let mut u = Unit {
        page: Some(p),
        ..Default::default()
    };
    let mut value = |u: &Unit, ticks| {
        u.turn(&e, &mut st, 0, ticks);
        let (_, _, raw, cc) = st.touch_fire.pop().unwrap();
        assert!(cc);
        f32::from(raw) / 127.0
    };
    assert!((value(&u, 2) - 0.56).abs() < 0.01);
    assert_eq!(value(&u, -99), 0.0);
    // pressed: fine
    u.dials_down.insert(0);
    assert!((value(&u, 1) - 0.508).abs() < 0.01);
}

#[test]
fn looks_change_with_the_state_only() {
    let (e, _, _, p) = setup(|i| i.label = "Intro".into());
    let show = e.show();
    let item = &show.touch.page(p).unwrap().items[0];
    let off = KeyLook::of(show, item, false, 0.0);
    assert_eq!(off, KeyLook::of(show, item, false, 0.0));
    assert_ne!(off, KeyLook::of(show, item, true, 0.0));
    assert_ne!(off, off.clone().pressed(true, None));
    assert_eq!(off.value, None);
}

#[test]
fn every_key_and_strip_part_gets_a_picture() {
    let (e, st, u, _) = setup(|_| {});
    for m in &dmxcraft_output::streamdeck::MODELS {
        let list = pictures(&e, &st, &HashMap::new(), m, &u);
        let keys = if m.key_px > 0 { m.keys() } else { 0 };
        let strip = match m.strip {
            Some(_) => m.dials.max(1),
            None => 0,
        };
        assert_eq!(list.len(), usize::from(keys + strip), "{}", m.name);
    }
}

/// Draws real keys on the graphics card and writes them to a folder to look
/// at: `DMXCRAFT_KEYS=<folder> cargo test -p dmxcraft draw_keys -- --ignored`.
#[test]
#[ignore = "needs a graphics card"]
fn draw_keys() {
    use eframe::wgpu;
    let instance = wgpu::Instance::default();
    let adapter = pollster_block(instance.request_adapter(&Default::default())).unwrap();
    let (device, queue) = pollster_block(adapter.request_device(&Default::default())).unwrap();
    let mut show = Show::new("T", 8);
    let z = show.add_zone("A");
    let p = show.touch.add_deck_page("Main page", PLUS);
    let mut img = image::RgbImage::new(64, 32);
    for (x, _, px) in img.enumerate_pixels_mut() {
        px.0 = [(x * 4) as u8, 60, 160];
    }
    let mut png = std::io::Cursor::new(Vec::new());
    img.write_to(&mut png, image::ImageFormat::Png).unwrap();
    let image = show.touch.add_image("i", png.into_inner());
    let names = ["Red", "Warm white", "Opening act", "Übergang langsam"];
    let colors = [
        [230, 40, 50],
        [255, 210, 130],
        [139, 92, 246],
        [20, 184, 166],
    ];
    for (n, c) in names.iter().zip(colors) {
        let s = show.add_scene(*n, Some(z), vec![Step::new(Vec::new())]);
        let mut i = button(scene(s));
        i.label = (*n).into();
        i.color = Some(c);
        i.image = (*n == "Opening act").then_some(image);
        i.flash = *n == "Red";
        show.touch.add_item(p, i);
    }
    let mut b = button(Control::Blackout);
    b.label = ":power:\nBlackout".into();
    show.touch.add_item(p, b);
    let mut n = button(Control::DeckPage {
        target: DeckTarget::Next,
    });
    n.label = ":arrow-right:".into();
    show.touch.add_item(p, n);
    let mut d = TouchItem::new(TouchKind::Knob);
    d.control = Some(Control::Master);
    d.label = "Master".into();
    show.touch.add_item(p, d);

    let mut jobs = Vec::new();
    let page = show.touch.page(p).unwrap();
    for (row, on) in [false, true].into_iter().enumerate() {
        for (n, i) in page.items.iter().enumerate() {
            let look = Box::new(KeyLook::of(&show, i, on, 0.72));
            let dial = i.kind == TouchKind::Knob;
            jobs.push(Job {
                serial: format!("{row}-{n}"),
                target: Target::Key(0),
                size: if dial { [200, 100] } else { [96, 96] },
                picture: if dial {
                    Picture::Dial(look)
                } else {
                    Picture::Key(look)
                },
            });
        }
    }
    jobs.push(Job {
        serial: "name".into(),
        target: Target::Strip(0),
        size: [248, 58],
        picture: Picture::PageName("Main page".into()),
    });
    let count = jobs.len();
    let mut r = KeyRenderer::new(&device);
    r.start(&device, &queue, jobs);
    let start = Instant::now();
    let mut done = Vec::new();
    while done.is_empty() && start.elapsed() < Duration::from_secs(10) {
        done = r.finished(&device).unwrap();
        std::thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(done.len(), count);
    // the first key: black with a red strip when off, red when on
    let px = |name: &str, x, y| {
        let d = done.iter().find(|d| d.serial == name).unwrap();
        d.image.get_pixel(x, y).0
    };
    assert_eq!(px("0-0", 4, 4), [0, 0, 0]);
    assert_eq!(px("0-0", 4, 94), [230, 40, 50]);
    assert_eq!(px("1-0", 4, 4), [230, 40, 50]);
    if let Some(dir) = std::env::var_os("DMXCRAFT_KEYS") {
        let mut sheet = image::RgbImage::from_pixel(860, 330, image::Rgb([40, 44, 50]));
        for d in &done {
            let mut it = d.serial.split('-').map(|v| v.parse::<i64>().ok());
            let (row, col) = match (it.next().flatten(), it.next().flatten()) {
                (Some(r), Some(c)) => (r, c),
                _ => (2, 0),
            };
            image::imageops::overlay(&mut sheet, &d.image, 10 + col * 106, 10 + row * 110);
        }
        sheet
            .save(std::path::Path::new(&dir).join("keys.png"))
            .unwrap();
    }
}

/// Wait for a wgpu request.
fn pollster_block<T>(f: impl std::future::Future<Output = T>) -> T {
    let mut f = std::pin::pin!(f);
    let mut cx = std::task::Context::from_waker(std::task::Waker::noop());
    loop {
        if let std::task::Poll::Ready(v) = f.as_mut().poll(&mut cx) {
            return v;
        }
        std::thread::sleep(Duration::from_millis(1));
    }
}
