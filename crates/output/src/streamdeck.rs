//! Elgato Stream Deck: keys, dials, key images, brightness.
//!
//! Elgato documents the USB HID protocol of its devices
//! (<https://docs.elgato.com/streamdeck/hid/>), so no driver and no Elgato
//! software is needed. Three dialects exist: the main protocol of all current
//! devices, the one of the Mini family, and the one of the first Stream Deck
//! (2017), which Elgato does not document; its reports follow the open source
//! libraries.
//!
//! [`StreamDecks`] looks for devices in its own thread and runs one thread per
//! opened device: it reads keys and dials and sends the images. Only the
//! newest image per key is kept, so a slow device never lags behind.

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub use image::RgbImage;

use crate::hid;

/// USB vendor ID of Elgato.
pub const VENDOR_ID: u16 = 0x0FD9;

/// How often to look for new devices.
const SCAN: Duration = Duration::from_secs(2);
/// Longest wait for a key press while nothing has to be sent (also the
/// longest delay until a new image is noticed).
const READ_WAIT_MS: i32 = 8;
const JPEG_QUALITY: u8 = 92;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Protocol {
    /// Stream Deck from 2017.
    Original,
    /// Mini family.
    Mini,
    /// All others.
    Main,
}

/// How the panel is mounted: what has to be done with an image before it is
/// sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mounting {
    Upright,
    /// Turned by 180°.
    Half,
    /// Turned by 90° counterclockwise.
    Left,
    /// Rows and columns swapped. (Elgato's page for the Mini says “rotate 90°
    /// clockwise”; the open source libraries that run on real devices also
    /// mirror the image.)
    Swapped,
}

/// A kind of Stream Deck.
#[derive(Debug, PartialEq)]
pub struct Model {
    pub name: &'static str,
    products: &'static [u16],
    pub cols: u8,
    pub rows: u8,
    /// Rotary encoders.
    pub dials: u8,
    /// Touch sensors next to the keys (Neo), reported after the keys.
    pub sensors: u8,
    /// Edge length of a key image (0 = keys without a display).
    pub key_px: u32,
    /// Size of the display strip.
    pub strip: Option<(u32, u32)>,
    protocol: Protocol,
    mounting: Mounting,
}

impl Model {
    pub fn keys(&self) -> u8 {
        self.cols * self.rows
    }
}

const MAIN: Model = Model {
    name: "",
    products: &[],
    cols: 0,
    rows: 0,
    dials: 0,
    sensors: 0,
    key_px: 0,
    strip: None,
    protocol: Protocol::Main,
    mounting: Mounting::Half,
};

/// Known devices.
pub static MODELS: [Model; 8] = [
    Model {
        name: "Stream Deck",
        // 2019, Mk.2, Mk.2 with scissor keys, 15-key modules
        products: &[0x006D, 0x0080, 0x00A5, 0x00B9, 0x00E4],
        cols: 5,
        rows: 3,
        key_px: 72,
        ..MAIN
    },
    Model {
        name: "Stream Deck XL",
        products: &[0x006C, 0x008F, 0x00BA],
        cols: 8,
        rows: 4,
        key_px: 96,
        ..MAIN
    },
    Model {
        name: "Stream Deck Mini",
        products: &[0x0063, 0x0090, 0x00B3, 0x00B8],
        cols: 3,
        rows: 2,
        key_px: 80,
        protocol: Protocol::Mini,
        mounting: Mounting::Swapped,
        ..MAIN
    },
    Model {
        name: "Stream Deck Neo",
        products: &[0x009A],
        cols: 4,
        rows: 2,
        sensors: 2,
        key_px: 96,
        strip: Some((248, 58)),
        ..MAIN
    },
    Model {
        name: "Stream Deck +",
        products: &[0x0084],
        cols: 4,
        rows: 2,
        dials: 4,
        key_px: 120,
        strip: Some((800, 100)),
        mounting: Mounting::Upright,
        ..MAIN
    },
    Model {
        name: "Stream Deck + XL",
        products: &[0x00C6],
        cols: 9,
        rows: 4,
        dials: 6,
        key_px: 112,
        strip: Some((1200, 100)),
        mounting: Mounting::Left,
        ..MAIN
    },
    Model {
        name: "Stream Deck Pedal",
        products: &[0x0086],
        cols: 3,
        rows: 1,
        ..MAIN
    },
    Model {
        name: "Stream Deck (2017)",
        products: &[0x0060],
        cols: 5,
        rows: 3,
        key_px: 72,
        protocol: Protocol::Original,
        ..MAIN
    },
];

fn model_of(product: u16) -> Option<&'static Model> {
    MODELS.iter().find(|m| m.products.contains(&product))
}

/// What happened on a device.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Opened: its images have to be sent.
    Connected,
    /// Unplugged or released: nothing is held anymore.
    Gone,
    Key {
        index: u8,
        down: bool,
    },
    /// Touch sensor (Neo).
    Sensor {
        index: u8,
        down: bool,
    },
    DialPress {
        index: u8,
        down: bool,
    },
    /// Clicks of a dial, clockwise positive.
    DialTurn {
        index: u8,
        ticks: i8,
    },
    /// Swipe over the touch strip, +1 = to the left (next page).
    Swipe {
        direction: i32,
    },
}

/// Where an image goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Target {
    Key(u8),
    /// Part `n` of the display strip: one per dial, the Neo has only one.
    Strip(u8),
}

// ---------------------------------------------------------------- reports

/// Image as the device wants it: turned and encoded.
fn encode_image(model: &Model, img: &RgbImage) -> Vec<u8> {
    use image::imageops;
    let img = match model.mounting {
        Mounting::Upright => img.clone(),
        Mounting::Half => imageops::rotate180(img),
        Mounting::Left => imageops::rotate270(img),
        Mounting::Swapped => imageops::flip_horizontal(&imageops::rotate90(img)),
    };
    let (w, h) = img.dimensions();
    let mut out = Vec::new();
    let color = image::ExtendedColorType::Rgb8;
    // writing into memory cannot fail for these formats and sizes
    let _ = match model.protocol {
        Protocol::Main => {
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, JPEG_QUALITY)
                .encode(&img, w, h, color)
        }
        Protocol::Mini | Protocol::Original => {
            image::codecs::bmp::BmpEncoder::new(&mut out).encode(&img, w, h, color)
        }
    };
    out
}

/// Splits `data` into reports of `size` bytes with a header each
/// (page number, bytes in it, last page).
fn chunks(
    data: &[u8],
    size: usize,
    payload: usize,
    header: impl Fn(usize, usize, bool) -> Vec<u8>,
) -> Vec<Vec<u8>> {
    let count = data.len().div_ceil(payload).max(1);
    (0..count)
        .map(|n| {
            let part = &data[n * payload..data.len().min((n + 1) * payload)];
            let mut r = header(n, part.len(), n + 1 == count);
            r.extend_from_slice(part);
            r.resize(size, 0);
            r
        })
        .collect()
}

fn lo_hi(v: usize) -> [u8; 2] {
    (v as u16).to_le_bytes()
}

/// Reports that show an encoded image on a key.
fn key_reports(model: &Model, key: u8, data: &[u8]) -> Vec<Vec<u8>> {
    // 16-byte header of the older devices
    let old = |page: usize, last: bool, key: u8| {
        let mut h = vec![0x02, 0x01, page as u8, 0, u8::from(last), key + 1];
        h.resize(16, 0);
        h
    };
    match model.protocol {
        Protocol::Main => chunks(data, 1024, 1024 - 8, |n, len, last| {
            let ([l0, l1], [n0, n1]) = (lo_hi(len), lo_hi(n));
            vec![0x02, 0x07, key, u8::from(last), l0, l1, n0, n1]
        }),
        Protocol::Mini => chunks(data, 1024, 1024 - 16, |n, _, last| old(n, last, key)),
        // always two reports, counted from 1
        Protocol::Original => {
            let key = mirrored(model, key);
            chunks(data, 8191, data.len().div_ceil(2).max(1), |n, _, last| {
                old(n + 1, last, key)
            })
        }
    }
}

/// Reports that show an encoded image on the display strip; `x` and `size`
/// in its upright coordinates.
fn strip_reports(model: &Model, x: u32, size: (u32, u32), data: &[u8]) -> Vec<Vec<u8>> {
    if model.dials == 0 {
        // Neo: only the whole window
        return chunks(data, 1024, 1024 - 8, |n, len, last| {
            let ([l0, l1], [n0, n1]) = (lo_hi(len), lo_hi(n));
            vec![0x02, 0x0B, 0, u8::from(last), l0, l1, n0, n1]
        });
    }
    chunks(data, 1024, 1024 - 16, |n, len, last| {
        let mut h = vec![0x02, 0x0C];
        for v in [x as usize, 0, size.0 as usize, size.1 as usize] {
            h.extend(lo_hi(v));
        }
        h.push(u8::from(last));
        h.extend(lo_hi(n));
        h.extend(lo_hi(len));
        h.push(0);
        h
    })
}

/// The first Stream Deck counts its keys from right to left.
fn mirrored(model: &Model, key: u8) -> u8 {
    let col = key % model.cols;
    key - col + (model.cols - 1 - col)
}

fn feature(model: &Model, bytes: &[u8]) -> Vec<u8> {
    let mut r = bytes.to_vec();
    r.resize(
        match model.protocol {
            Protocol::Main => 32,
            _ => 17,
        },
        0,
    );
    r
}

fn brightness_report(model: &Model, percent: u8) -> Vec<u8> {
    let p = percent.min(100);
    match model.protocol {
        Protocol::Main => feature(model, &[0x03, 0x08, p]),
        _ => feature(model, &[0x05, 0x55, 0xAA, 0xD1, 0x01, p]),
    }
}

/// Back to the logo (when DMXCraft lets go of the device).
fn logo_report(model: &Model) -> Vec<u8> {
    match model.protocol {
        Protocol::Main => feature(model, &[0x03, 0x02]),
        _ => feature(model, &[0x0B, 0x63]),
    }
}

/// Light of a touch sensor (Neo).
fn sensor_report(model: &Model, sensor: u8, rgb: [u8; 3]) -> Vec<u8> {
    let [r, g, b] = rgb;
    feature(model, &[0x03, 0x06, model.keys() + sensor, r, g, b])
}

/// Last known state, to turn the reports into events.
#[derive(Default)]
struct Inputs {
    keys: Vec<bool>,
    dials: Vec<bool>,
}

/// Compares the reported states with the last ones.
fn changes(old: &mut Vec<bool>, new: Vec<bool>, mut event: impl FnMut(u8, bool)) {
    for (i, now) in new.iter().enumerate() {
        if old.get(i).copied().unwrap_or(false) != *now {
            event(i as u8, *now);
        }
    }
    *old = new;
}

impl Inputs {
    /// Events in an input report.
    fn read(&mut self, model: &Model, r: &[u8]) -> Vec<Event> {
        let mut out = Vec::new();
        if r.first() != Some(&0x01) {
            return out;
        }
        let keys = usize::from(model.keys());
        let on = |b: &[u8], n: usize| -> Option<Vec<bool>> {
            Some(b.get(..n)?.iter().map(|v| *v != 0).collect())
        };
        if model.protocol != Protocol::Main {
            if let Some(mut now) = on(&r[1..], keys) {
                if model.protocol == Protocol::Original {
                    now = (0..model.keys())
                        .map(|k| now[usize::from(mirrored(model, k))])
                        .collect();
                }
                changes(&mut self.keys, now, |index, down| {
                    out.push(Event::Key { index, down });
                });
            }
            return out;
        }
        let Some((command, body)) = r.get(1).zip(r.get(4..)) else {
            return out;
        };
        let dials = usize::from(model.dials);
        match command {
            0x00 => {
                if let Some(now) = on(body, keys + usize::from(model.sensors)) {
                    changes(&mut self.keys, now, |i, down| {
                        out.push(match i.checked_sub(model.keys()) {
                            Some(index) => Event::Sensor { index, down },
                            None => Event::Key { index: i, down },
                        });
                    });
                }
            }
            // touch strip: only the flick (kind 3) is used
            0x02 if body.first() == Some(&3) && body.len() >= 10 => {
                let x = |i: usize| i32::from(u16::from_le_bytes([body[i], body[i + 1]]));
                let (from, to) = (x(2), x(6));
                if (from - to).abs() > 40 {
                    out.push(Event::Swipe {
                        direction: (from - to).signum(),
                    });
                }
            }
            0x03 => match (body.first(), body.get(1..=dials)) {
                (Some(0), Some(b)) => {
                    let now = b.iter().map(|v| *v != 0).collect();
                    changes(&mut self.dials, now, |index, down| {
                        out.push(Event::DialPress { index, down });
                    });
                }
                (Some(1), Some(b)) => {
                    for (i, v) in b.iter().enumerate().filter(|(_, v)| **v != 0) {
                        out.push(Event::DialTurn {
                            index: i as u8,
                            ticks: *v as i8,
                        });
                    }
                }
                _ => {}
            },
            _ => {}
        }
        out
    }
}

// ---------------------------------------------------------------- device

/// The USB side of a device (replaced in the tests).
trait Port {
    /// Next input report; 0 = nothing within the time.
    fn read(&mut self, buf: &mut [u8], timeout_ms: i32) -> Result<usize, String>;
    fn write(&mut self, report: &[u8]) -> Result<(), String>;
    fn feature(&mut self, report: &[u8]) -> Result<(), String>;
}

impl Port for hidapi::HidDevice {
    fn read(&mut self, buf: &mut [u8], timeout_ms: i32) -> Result<usize, String> {
        self.read_timeout(buf, timeout_ms)
            .map_err(|e| e.to_string())
    }
    fn write(&mut self, report: &[u8]) -> Result<(), String> {
        hidapi::HidDevice::write(self, report)
            .map(|_| ())
            .map_err(|e| e.to_string())
    }
    fn feature(&mut self, report: &[u8]) -> Result<(), String> {
        self.send_feature_report(report).map_err(|e| e.to_string())
    }
}

/// What still has to be sent to a device.
#[derive(Default)]
struct Pending {
    images: BTreeMap<Target, RgbImage>,
    brightness: Option<u8>,
    sensors: Option<[u8; 3]>,
}

#[derive(Default)]
struct Unit {
    stop: AtomicBool,
    pending: Mutex<Pending>,
}

fn locked<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// Send one waiting thing. `false` = nothing was waiting.
fn send_next(port: &mut dyn Port, model: &Model, unit: &Unit) -> Result<bool, String> {
    enum Next {
        Brightness(u8),
        Sensors([u8; 3]),
        Image(Target, RgbImage),
    }
    let next = {
        let mut p = locked(&unit.pending);
        if let Some(b) = p.brightness.take() {
            Next::Brightness(b)
        } else if let Some(c) = p.sensors.take() {
            Next::Sensors(c)
        } else if let Some((t, img)) = p.images.pop_first() {
            Next::Image(t, img)
        } else {
            return Ok(false);
        }
    };
    match next {
        Next::Brightness(b) if model.key_px > 0 => port.feature(&brightness_report(model, b))?,
        Next::Sensors(c) => {
            for s in 0..model.sensors {
                port.feature(&sensor_report(model, s, c))?;
            }
        }
        Next::Image(Target::Key(k), img) if k < model.keys() && model.key_px > 0 => {
            for r in key_reports(model, k, &encode_image(model, &img)) {
                port.write(&r)?;
            }
        }
        Next::Image(Target::Strip(n), img) if model.strip.is_some() => {
            let size = img.dimensions();
            let x = u32::from(n) * size.0;
            for r in strip_reports(model, x, size, &encode_image(model, &img)) {
                port.write(&r)?;
            }
        }
        _ => {}
    }
    Ok(true)
}

/// Runs a device until it is stopped (`Ok`) or lost (`Err`).
fn run_device(
    port: &mut dyn Port,
    model: &Model,
    unit: &Unit,
    event: &dyn Fn(Event),
) -> Result<(), String> {
    let mut inputs = Inputs::default();
    let mut buf = [0u8; 512];
    let mut busy = false;
    event(Event::Connected);
    while !unit.stop.load(Ordering::Relaxed) {
        // key presses come first, also while images are being sent
        let n = port.read(&mut buf, if busy { 0 } else { READ_WAIT_MS })?;
        for e in inputs.read(model, &buf[..n]) {
            event(e);
        }
        busy = send_next(port, model, unit)?;
    }
    if model.key_px > 0 {
        let _ = port.feature(&logo_report(model));
    }
    Ok(())
}

// ---------------------------------------------------------------- hub

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeckState {
    /// Plugged in, but not used.
    Found,
    Connected,
    Error(String),
}

/// A device for display and for assigning pages.
#[derive(Clone, Debug, PartialEq)]
pub struct DeckInfo {
    /// Serial number (identifies the device).
    pub serial: String,
    pub model: &'static Model,
    pub state: DeckState,
}

struct Entry {
    model: &'static Model,
    state: DeckState,
    unit: Arc<Unit>,
    thread: Option<JoinHandle<()>>,
}

impl Entry {
    fn running(&self) -> bool {
        self.thread.as_ref().is_some_and(|t| !t.is_finished())
    }
}

struct Shared {
    stop: AtomicBool,
    /// Open the devices (otherwise they are only listed).
    active: AtomicBool,
    entries: Mutex<HashMap<String, Entry>>,
    events: Mutex<Vec<(String, Event)>>,
    wake: Box<dyn Fn() + Send + Sync>,
}

/// All Stream Decks of this computer.
pub struct StreamDecks {
    shared: Arc<Shared>,
    thread: Option<JoinHandle<()>>,
}

impl StreamDecks {
    /// Start looking for devices. `wake` is called when an event is waiting.
    pub fn start(wake: impl Fn() + Send + Sync + 'static) -> Self {
        let shared = Arc::new(Shared {
            stop: AtomicBool::new(false),
            active: AtomicBool::new(false),
            entries: Mutex::default(),
            events: Mutex::default(),
            wake: Box::new(wake),
        });
        let s = shared.clone();
        let thread = std::thread::Builder::new()
            .name("dmxcraft-streamdeck".into())
            .spawn(move || scan_loop(&s))
            .ok();
        Self { shared, thread }
    }

    /// Use the devices or let go of them (they show their logo again).
    pub fn set_active(&self, on: bool) {
        self.shared.active.store(on, Ordering::Relaxed);
    }

    /// Plugged-in devices, sorted by serial number.
    pub fn devices(&self) -> Vec<DeckInfo> {
        let mut v: Vec<DeckInfo> = locked(&self.shared.entries)
            .iter()
            .map(|(serial, e)| DeckInfo {
                serial: serial.clone(),
                model: e.model,
                state: e.state.clone(),
            })
            .collect();
        v.sort_by(|a, b| a.serial.cmp(&b.serial));
        v
    }

    /// Events since the last call: (serial number, event).
    pub fn events(&self) -> Vec<(String, Event)> {
        std::mem::take(&mut *locked(&self.shared.events))
    }

    fn pending(&self, serial: &str, f: impl FnOnce(&mut Pending)) {
        let unit = locked(&self.shared.entries)
            .get(serial)
            .map(|e| e.unit.clone());
        if let Some(u) = unit {
            f(&mut locked(&u.pending));
        }
    }

    /// Show an image (upright, in the size of the key or strip part).
    pub fn set_image(&self, serial: &str, target: Target, img: RgbImage) {
        self.pending(serial, |p| {
            p.images.insert(target, img);
        });
    }

    /// Brightness of the display in percent.
    pub fn set_brightness(&self, serial: &str, percent: u8) {
        self.pending(serial, |p| p.brightness = Some(percent));
    }

    /// Color of the touch sensors (Neo).
    pub fn set_sensors(&self, serial: &str, rgb: [u8; 3]) {
        self.pending(serial, |p| p.sensors = Some(rgb));
    }
}

impl Drop for StreamDecks {
    fn drop(&mut self) {
        self.shared.stop.store(true, Ordering::Relaxed);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

fn scan_loop(shared: &Arc<Shared>) {
    let mut last: Option<Instant> = None;
    let mut was_active = false;
    while !shared.stop.load(Ordering::Relaxed) {
        let active = shared.active.load(Ordering::Relaxed);
        if was_active && !active {
            close_all(shared);
        }
        let changed = was_active != active;
        was_active = active;
        if changed || last.is_none_or(|t| t.elapsed() >= SCAN) {
            // failed listing (e.g. no HID access): keep what is known
            if let Ok(found) = list() {
                update_entries(shared, &found, active);
            }
            last = Some(Instant::now());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    close_all(shared);
}

/// Connected devices: (serial number, model).
fn list() -> Result<Vec<(String, &'static Model)>, String> {
    hid::with(&[(VENDOR_ID, 0)], |api| {
        let mut out: Vec<(String, &'static Model)> = Vec::new();
        for d in api.device_list() {
            let Some(model) = model_of(d.product_id()) else {
                continue;
            };
            let key = key_of(d);
            // some systems list a device once per HID collection
            if !out.iter().any(|(k, _)| *k == key) {
                out.push((key, model));
            }
        }
        out
    })
}

fn key_of(d: &hidapi::DeviceInfo) -> String {
    d.serial_number()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map_or_else(|| d.path().to_string_lossy().into_owned(), str::to_string)
}

fn open(serial: &str) -> Result<hidapi::HidDevice, String> {
    hid::with(&[(VENDOR_ID, 0)], |api| {
        api.device_list()
            .find(|d| model_of(d.product_id()).is_some() && key_of(d) == serial)
            .ok_or_else(|| "not found".to_string())?
            .open_device(api)
            .map_err(|e| e.to_string())
    })
    .and_then(|r| r)
}

/// Take over the list of devices and open the ones that are not open yet.
fn update_entries(shared: &Arc<Shared>, found: &[(String, &'static Model)], active: bool) {
    let mut entries = locked(&shared.entries);
    // unplugged: its thread has ended or ends with the next transfer
    entries.retain(|serial, e| found.iter().any(|(s, _)| s == serial) || e.running());
    for (serial, model) in found {
        let e = entries.entry(serial.clone()).or_insert_with(|| Entry {
            model,
            state: DeckState::Found,
            unit: Arc::default(),
            thread: None,
        });
        if !active || e.running() {
            continue;
        }
        e.unit = Arc::default();
        let (unit, shared, serial, model) =
            (e.unit.clone(), shared.clone(), serial.clone(), *model);
        e.thread = std::thread::Builder::new()
            .name("dmxcraft-deck".into())
            .spawn(move || device_thread(&shared, &serial, model, &unit))
            .ok();
    }
}

fn device_thread(shared: &Shared, serial: &str, model: &'static Model, unit: &Unit) {
    let set_state = |s: DeckState| {
        if let Some(e) = locked(&shared.entries).get_mut(serial) {
            e.state = s;
        }
        (shared.wake)();
    };
    let event = |e: Event| {
        locked(&shared.events).push((serial.to_string(), e));
        (shared.wake)();
    };
    let mut device = match open(serial) {
        Ok(d) => d,
        Err(e) => return set_state(DeckState::Error(e)),
    };
    set_state(DeckState::Connected);
    let result = run_device(&mut device, model, unit, &event);
    {
        let _guard = hid::lock();
        drop(device);
    }
    event(Event::Gone);
    set_state(match result {
        Ok(()) => DeckState::Found,
        Err(e) => DeckState::Error(e),
    });
}

fn close_all(shared: &Shared) {
    let threads: Vec<JoinHandle<()>> = locked(&shared.entries)
        .values_mut()
        .filter_map(|e| {
            e.unit.stop.store(true, Ordering::Relaxed);
            e.thread.take()
        })
        .collect();
    // the threads still set their state: join without holding the lock
    for t in threads {
        let _ = t.join();
    }
}

#[cfg(test)]
mod tests;
