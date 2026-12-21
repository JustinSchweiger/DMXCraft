use super::*;
use std::cell::RefCell;

fn model(name: &str) -> &'static Model {
    MODELS.iter().find(|m| m.name == name).unwrap()
}

/// Image with a white corner at the top left.
fn corner(px: u32) -> RgbImage {
    RgbImage::from_fn(px, px, |x, y| {
        image::Rgb([if x < px / 4 && y < px / 4 { 255 } else { 0 }; 3])
    })
}

#[test]
fn products_are_unique_and_known() {
    let all: Vec<u16> = MODELS.iter().flat_map(|m| m.products).copied().collect();
    let mut unique = all.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), all.len());
    assert_eq!(model_of(0x0080).unwrap().keys(), 15);
    assert!(model_of(0x1234).is_none());
}

#[test]
fn key_image_is_split_into_reports() {
    let m = model("Stream Deck XL");
    let data: Vec<u8> = (0..2500u32).map(|i| i as u8).collect();
    let r = key_reports(m, 9, &data);
    assert_eq!(r.len(), 3);
    assert!(r.iter().all(|r| r.len() == 1024));
    // report, command, key, last, length, page
    assert_eq!(r[0][..8], [0x02, 0x07, 9, 0, 0xF8, 0x03, 0, 0]);
    assert_eq!(r[2][..8], [0x02, 0x07, 9, 1, 0xD4, 0x01, 2, 0]);
    let joined: Vec<u8> = r
        .iter()
        .flat_map(|r| {
            let len = usize::from(u16::from_le_bytes([r[4], r[5]]));
            r[8..8 + len].to_vec()
        })
        .collect();
    assert_eq!(joined, data);
}

#[test]
fn older_devices_use_their_own_header() {
    let mini = model("Stream Deck Mini");
    let data = encode_image(mini, &corner(80));
    assert_eq!(&data[..2], b"BM");
    assert_eq!(data.len(), 54 + 80 * 80 * 3);
    let r = key_reports(mini, 5, &data);
    assert_eq!(r[0][..7], [0x02, 0x01, 0, 0, 0, 6, 0]);
    assert_eq!(r.last().unwrap()[4], 1);
    // the first one: two large reports, keys counted from the right
    let first = model("Stream Deck (2017)");
    let r = key_reports(first, 0, &encode_image(first, &corner(72)));
    assert_eq!(r.len(), 2);
    assert_eq!(r[0].len(), 8191);
    assert_eq!(r[0][..6], [0x02, 0x01, 1, 0, 0, 5]);
    assert_eq!(r[1][..6], [0x02, 0x01, 2, 0, 1, 5]);
}

#[test]
fn images_are_turned_for_the_panel() {
    // white corners: top left, top right, bottom left, bottom right
    let bright = |name: &str| {
        let m = model(name);
        let px = m.key_px;
        let img = image::load_from_memory(&encode_image(m, &corner(px)))
            .unwrap()
            .to_rgb8();
        let (a, b) = (px / 8, px - px / 8);
        [(a, a), (b, a), (a, b), (b, b)].map(|(x, y)| img.get_pixel(x, y)[0] > 128)
    };
    assert_eq!(bright("Stream Deck +"), [true, false, false, false]);
    assert_eq!(bright("Stream Deck XL"), [false, false, false, true]);
    assert_eq!(bright("Stream Deck + XL"), [false, false, true, false]);
    assert_eq!(bright("Stream Deck Mini"), [true, false, false, false]);
}

#[test]
fn strip_parts_carry_their_position() {
    let plus = model("Stream Deck +");
    let r = strip_reports(plus, 400, (200, 100), &[7; 1500]);
    assert_eq!(r.len(), 2);
    assert_eq!(
        r[1][..16],
        [0x02, 0x0C, 0x90, 0x01, 0, 0, 200, 0, 100, 0, 1, 1, 0, 0xEC, 0x01, 0]
    );
    let neo = strip_reports(model("Stream Deck Neo"), 0, (248, 58), &[1; 10]);
    assert_eq!(neo[0][..8], [0x02, 0x0B, 0, 1, 10, 0, 0, 0]);
}

#[test]
fn input_reports_become_events() {
    let key = |index, down| Event::Key { index, down };
    let m = model("Stream Deck Neo");
    let mut i = Inputs::default();
    let mut r = vec![0u8; 512];
    r[0] = 1;
    r[2] = 10;
    r[4 + 3] = 1;
    r[4 + 9] = 1;
    let sensor = Event::Sensor {
        index: 1,
        down: true,
    };
    assert_eq!(i.read(m, &r), [key(3, true), sensor]);
    assert!(i.read(m, &r).is_empty(), "nothing changed");
    r[4 + 3] = 0;
    assert_eq!(i.read(m, &r), [key(3, false)]);
    // nothing received, unknown or cut-off reports
    assert!(i.read(m, &[]).is_empty());
    assert!(i.read(m, &[1, 0, 10]).is_empty());
    assert!(i.read(m, &[1, 0, 10, 0, 1]).is_empty());
    assert!(i.read(m, &[9; 64]).is_empty());
}

#[test]
fn dials_and_swipes() {
    let turn = |index, ticks| Event::DialTurn { index, ticks };
    let m = model("Stream Deck +");
    let mut i = Inputs::default();
    assert_eq!(
        i.read(m, &[1, 3, 5, 0, 1, 0, 254, 3, 0]),
        [turn(1, -2), turn(2, 3)]
    );
    assert_eq!(
        i.read(m, &[1, 3, 5, 0, 0, 1, 0, 0, 0]),
        [Event::DialPress {
            index: 0,
            down: true
        }]
    );
    // flick from x = 700 to x = 100: next page
    let flick = [1, 2, 14, 0, 3, 0, 0xBC, 0x02, 10, 0, 100, 0, 12, 0];
    assert_eq!(i.read(m, &flick), [Event::Swipe { direction: 1 }]);
    assert!(i.read(m, &[1, 2, 10, 0, 1, 0, 5, 0, 5, 0]).is_empty());
}

#[test]
fn first_model_mirrors_its_keys() {
    let mut r = vec![0u8; 17];
    r[0] = 1;
    r[1] = 1; // first reported = top right
    assert_eq!(
        Inputs::default().read(model("Stream Deck (2017)"), &r),
        [Event::Key {
            index: 4,
            down: true
        }]
    );
}

/// Device that delivers prepared reports, then fails.
#[derive(Default)]
struct Fake {
    reads: Vec<Vec<u8>>,
    written: Vec<Vec<u8>>,
    features: Vec<Vec<u8>>,
}

impl Port for Fake {
    fn read(&mut self, buf: &mut [u8], _: i32) -> Result<usize, String> {
        if self.reads.is_empty() {
            return Err("unplugged".into());
        }
        let r = self.reads.remove(0);
        buf[..r.len()].copy_from_slice(&r);
        Ok(r.len())
    }
    fn write(&mut self, r: &[u8]) -> Result<(), String> {
        self.written.push(r.to_vec());
        Ok(())
    }
    fn feature(&mut self, r: &[u8]) -> Result<(), String> {
        self.features.push(r.to_vec());
        Ok(())
    }
}

#[test]
fn device_loop_sends_the_newest_image_and_reports_the_loss() {
    let unit = Unit::default();
    {
        let mut p = locked(&unit.pending);
        p.brightness = Some(70);
        p.images.insert(Target::Key(2), corner(72));
        // replaces the one before
        p.images.insert(Target::Key(2), RgbImage::new(72, 72));
    }
    let mut press = vec![0u8; 512];
    press[0] = 1;
    press[4] = 1;
    let mut dev = Fake {
        reads: vec![vec![], press, vec![], vec![]],
        ..Default::default()
    };
    let events = RefCell::new(Vec::new());
    let r = run_device(&mut dev, model("Stream Deck"), &unit, &|e| {
        events.borrow_mut().push(e);
    });
    assert_eq!(r, Err("unplugged".into()));
    assert_eq!(
        *events.borrow(),
        [
            Event::Connected,
            Event::Key {
                index: 0,
                down: true
            }
        ]
    );
    assert_eq!(dev.features[0][..3], [0x03, 0x08, 70]);
    assert_eq!(dev.features[0].len(), 32);
    assert_eq!(dev.written.len(), 1, "only one, black image");
    assert_eq!(dev.written[0][..4], [0x02, 0x07, 2, 1]);
}

#[test]
fn stopping_shows_the_logo() {
    let unit = Unit::default();
    unit.stop.store(true, Ordering::Relaxed);
    let mut dev = Fake::default();
    run_device(&mut dev, model("Stream Deck Mini"), &unit, &|_| {}).unwrap();
    assert_eq!(dev.features[0][..2], [0x0B, 0x63]);
}

/// Starting and stopping without a device ends quickly.
#[test]
fn hub_starts_and_stops() {
    let hub = StreamDecks::start(|| {});
    hub.set_brightness("none", 50);
    assert!(hub.events().is_empty());
    drop(hub);
}
