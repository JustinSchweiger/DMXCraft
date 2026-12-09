//! External control and sync (docs/SYNC.md):
//!
//! * OSC input – fixed `/dmxcraft/...` commands (scenes, blackout, master,
//!   banks, tempo), e.g. from TimecodeLink, Companion or TouchOSC.
//! * OSC output – the same state sent back as feedback ([`feedback`]).
//! * Tempo – Ableton Link (listening) or `/dmxcraft/tempo`; scenes and
//!   effects run at external BPM ÷ reference BPM.
//! * Timecode – MIDI Timecode (all MIDI inputs) and Art-Net timecode;
//!   SUPER SCENES with a timecode start chase it ([`dmxcraft_core::timecode`]).
//!
//! The listeners run in their own threads. Timecode and tempo are applied
//! by a chase thread directly on the engine (also while the window is
//! minimized); OSC commands go through the app frame because they touch
//! the interface state (banks, lock).

pub mod feedback;
pub mod link;
pub mod osc;

use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, OnceLock};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use dmxcraft_core::timecode::{self, Chase, Clock, ClockState, MtcDecoder, Timecode};
use dmxcraft_core::{Engine, SceneId};
use eframe::egui;

use crate::settings::Settings;
use crate::state::AppState;
use feedback::{FeedbackConfig, FeedbackStatus};
use osc::{Command, Target};

/// Default UDP port for OSC input.
pub const DEFAULT_OSC_PORT: u16 = 8000;

/// A Link peer counts as gone after this long without a message.
const LINK_PEER_TIMEOUT: Duration = Duration::from_secs(5);

/// Where the tempo came from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TempoSource {
    Link,
    Osc,
}

/// What the chase thread needs from the settings.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Config {
    timecode: bool,
    tempo_sync: bool,
    reference_bpm: f32,
    locked: bool,
}

#[derive(Default)]
struct Tempo {
    /// Link peers: last message and their tempo.
    peers: HashMap<[u8; 8], (Instant, Option<f64>)>,
    /// Last received tempo.
    last: Option<(f64, TempoSource)>,
}

impl Tempo {
    fn bpm(&mut self, now: Instant) -> Option<(f64, TempoSource)> {
        self.peers
            .retain(|_, (at, _)| now.duration_since(*at) < LINK_PEER_TIMEOUT);
        match self.last {
            Some((_, TempoSource::Link)) if self.peers.is_empty() => None,
            l => l,
        }
    }
}

#[derive(Default)]
struct Shared {
    clock: Mutex<Clock>,
    tempo: Mutex<Tempo>,
    config: Mutex<Config>,
    /// Accept MIDI Timecode.
    mtc: AtomicBool,
    /// Scenes currently driven by timecode (for the interface).
    driven: Mutex<Vec<SceneId>>,
    /// OSC output: settings, state, and a request to send everything again.
    feedback: Mutex<FeedbackConfig>,
    feedback_status: Mutex<FeedbackStatus>,
    feedback_refresh: AtomicBool,
}

static SHARED: LazyLock<Shared> = LazyLock::new(Shared::default);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// MIDI input (called from the MIDI threads): quarter frames and full
/// frames. Returns `true` if the message was timecode.
pub fn midi_timecode(decoder: &mut MtcDecoder, bytes: &[u8]) -> bool {
    if !matches!(bytes.first(), Some(0xf1)) && !bytes.starts_with(&[0xf0, 0x7f]) {
        return false;
    }
    if SHARED.mtc.load(Ordering::Relaxed) {
        if let Some(tc) = decoder.feed(bytes) {
            lock(&SHARED.clock).receive(tc, "MTC", Instant::now());
        }
    }
    true
}

/// Current state for the interface.
#[derive(Clone, Debug, Default)]
pub struct Info {
    /// Last timecode, its source and whether the signal is alive/running.
    pub timecode: Option<(Timecode, &'static str, Option<ClockState>)>,
    pub bpm: Option<(f64, TempoSource)>,
    pub link_peers: usize,
    pub driven: Vec<SceneId>,
}

pub fn info() -> Info {
    let now = Instant::now();
    let clock = lock(&SHARED.clock);
    let mut tempo = lock(&SHARED.tempo);
    Info {
        timecode: clock.last().map(|tc| (tc, clock.source, clock.state(now))),
        bpm: tempo.bpm(now),
        link_peers: tempo.peers.len(),
        driven: lock(&SHARED.driven).clone(),
    }
}

/// Start the chase thread (once at startup): applies timecode and tempo to
/// the engine.
pub fn start_chaser(engine: Arc<Mutex<Engine>>) {
    let _ = std::thread::Builder::new()
        .name("dmxcraft-sync".into())
        .spawn(move || {
            let mut chase = Chase::default();
            let mut chasing = false;
            let mut applied_tempo = 1.0_f32;
            loop {
                std::thread::sleep(Duration::from_millis(10));
                let cfg = *lock(&SHARED.config);
                let now = Instant::now();
                let tempo = if cfg.tempo_sync && cfg.reference_bpm > 0.0 {
                    lock(&SHARED.tempo)
                        .bpm(now)
                        .map_or(1.0, |(b, _)| (b / f64::from(cfg.reference_bpm)) as f32)
                } else {
                    1.0
                };
                let tc = cfg.timecode && !cfg.locked;
                if !tc && !chasing && (tempo - applied_tempo).abs() < 1e-4 {
                    continue;
                }
                let clock = lock(&SHARED.clock).state(now);
                let mut e = lock(&engine);
                if tc {
                    chase.apply(&mut e, clock);
                    chasing = true;
                } else if chasing {
                    // switched off or locked: let go, the scenes keep running
                    if !cfg.locked {
                        chase.reset(&mut e);
                    }
                    chasing = cfg.locked;
                }
                if (tempo - applied_tempo).abs() >= 1e-4 {
                    e.set_tempo(tempo);
                    applied_tempo = e.tempo();
                }
                drop(e);
                *lock(&SHARED.driven) = chase.driven().collect();
            }
        });
}

/// State of a listener.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum ListenStatus {
    #[default]
    Off,
    Listening(u16),
    Error(String),
}

/// A UDP receive thread; stops when dropped.
struct Listener {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

fn listen(
    name: &str,
    socket: UdpSocket,
    mut handle: impl FnMut(&[u8]) + Send + 'static,
) -> std::io::Result<Listener> {
    socket.set_read_timeout(Some(Duration::from_millis(200)))?;
    let stop = Arc::new(AtomicBool::new(false));
    let flag = stop.clone();
    let handle = std::thread::Builder::new()
        .name(name.into())
        .spawn(move || {
            let mut buf = vec![0u8; 65536];
            while !flag.load(Ordering::Relaxed) {
                if let Ok((n, _)) = socket.recv_from(&mut buf) {
                    handle(&buf[..n]);
                }
            }
        })?;
    Ok(Listener {
        stop,
        handle: Some(handle),
    })
}

/// UDP socket that shares its port with other programs on this computer
/// (Art-Net and Link are often used by several at once).
fn shared_socket(port: u16) -> std::io::Result<UdpSocket> {
    use socket2::{Domain, Protocol, Socket, Type};
    let s = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
    s.set_reuse_address(true)?;
    #[cfg(all(unix, not(any(target_os = "solaris", target_os = "illumos"))))]
    s.set_reuse_port(true)?;
    s.bind(&SocketAddr::from((Ipv4Addr::UNSPECIFIED, port)).into())?;
    Ok(s.into())
}

/// Listeners and OSC commands (lives in the app).
pub struct Sync {
    osc: Option<(u16, Listener)>,
    /// Port on which starting the OSC input failed.
    osc_failed: Option<u16>,
    artnet: Option<Listener>,
    link: Option<Listener>,
    tx: Sender<Command>,
    rx: Receiver<Command>,
    pub osc_status: ListenStatus,
    pub artnet_status: ListenStatus,
    pub link_status: ListenStatus,
    /// Wakes the interface on OSC input.
    waker: Arc<OnceLock<egui::Context>>,
    /// Retry failed listeners (button in the settings).
    retry: bool,
}

impl Default for Sync {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self {
            osc: None,
            osc_failed: None,
            artnet: None,
            link: None,
            tx,
            rx,
            osc_status: ListenStatus::Off,
            artnet_status: ListenStatus::Off,
            link_status: ListenStatus::Off,
            waker: Default::default(),
            retry: false,
        }
    }
}

impl Sync {
    /// Try failed listeners again.
    pub fn retry(&mut self) {
        self.retry = true;
    }

    /// Every frame: follow the settings, run received OSC commands.
    pub fn update(&mut self, ctx: &egui::Context, s: &Settings, e: &mut Engine, st: &mut AppState) {
        let _ = self.waker.set(ctx.clone());
        *lock(&SHARED.config) = Config {
            timecode: s.timecode_mtc || s.timecode_artnet,
            tempo_sync: s.tempo_sync,
            reference_bpm: s.tempo_reference_bpm,
            locked: st.playback_locked(),
        };
        SHARED.mtc.store(s.timecode_mtc, Ordering::Relaxed);
        let bank = st
            .shown_bank
            .and_then(|id| e.show().zones.iter().find(|z| z.id == id))
            .map_or_else(|| "all".to_string(), |z| z.name.clone());
        let fb = FeedbackConfig {
            enabled: s.osc_feedback,
            targets: s.osc_feedback_targets.clone(),
            bank,
        };
        {
            let mut cur = lock(&SHARED.feedback);
            if *cur != fb {
                *cur = fb;
            }
        }
        let retry = std::mem::take(&mut self.retry);
        self.reconcile_osc(s, retry);
        self.reconcile_artnet(s.timecode_artnet, retry);
        self.reconcile_link(s.tempo_sync, retry);
        let cmds: Vec<Command> = self.rx.try_iter().collect();
        if st.playback_locked() {
            return;
        }
        for c in cmds {
            run(c, e, st);
        }
        // keep the time display moving while timecode drives scenes
        if !lock(&SHARED.driven).is_empty() {
            ctx.request_repaint_after(Duration::from_millis(40));
        }
    }

    fn reconcile_osc(&mut self, s: &Settings, retry: bool) {
        let Some(port) = s.osc_enabled.then_some(s.osc_port) else {
            self.osc = None;
            self.osc_failed = None;
            self.osc_status = ListenStatus::Off;
            return;
        };
        if self.osc.as_ref().is_some_and(|(p, _)| *p == port) {
            return;
        }
        // a port that failed is only tried again on request
        if self.osc_failed == Some(port) && !retry {
            return;
        }
        self.osc = None;
        let tx = self.tx.clone();
        let waker = self.waker.clone();
        let started = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, port)).and_then(|sock| {
            listen("dmxcraft-osc", sock, move |buf| {
                let mut any = false;
                for m in osc::decode(buf) {
                    if let Some(c) = osc::command(&m) {
                        if let Command::Tempo(bpm) = c {
                            set_osc_tempo(bpm);
                        } else if c == Command::Refresh {
                            SHARED.feedback_refresh.store(true, Ordering::Relaxed);
                        } else {
                            let _ = tx.send(c);
                            any = true;
                        }
                    }
                }
                if any {
                    if let Some(ctx) = waker.get() {
                        ctx.request_repaint();
                    }
                }
            })
        });
        match started {
            Ok(l) => {
                self.osc = Some((port, l));
                self.osc_failed = None;
                self.osc_status = ListenStatus::Listening(port);
            }
            Err(err) => {
                self.osc_failed = Some(port);
                self.osc_status = ListenStatus::Error(err.to_string());
            }
        }
    }

    fn reconcile_artnet(&mut self, on: bool, retry: bool) {
        if !on {
            self.artnet = None;
            self.artnet_status = ListenStatus::Off;
            return;
        }
        if self.artnet.is_some() || (matches!(self.artnet_status, ListenStatus::Error(_)) && !retry)
        {
            return;
        }
        let started = shared_socket(timecode::ARTNET_PORT).and_then(|sock| {
            listen("dmxcraft-artnet-tc", sock, |buf| {
                if let Some(tc) = timecode::artnet_timecode(buf) {
                    lock(&SHARED.clock).receive(tc, "Art-Net", Instant::now());
                }
            })
        });
        match started {
            Ok(l) => {
                self.artnet = Some(l);
                self.artnet_status = ListenStatus::Listening(timecode::ARTNET_PORT);
            }
            Err(err) => self.artnet_status = ListenStatus::Error(err.to_string()),
        }
    }

    fn reconcile_link(&mut self, on: bool, retry: bool) {
        if !on {
            self.link = None;
            self.link_status = ListenStatus::Off;
            return;
        }
        if self.link.is_some() || (matches!(self.link_status, ListenStatus::Error(_)) && !retry) {
            return;
        }
        let started = shared_socket(link::PORT).and_then(|sock| {
            sock.join_multicast_v4(&link::GROUP, &Ipv4Addr::UNSPECIFIED)?;
            // also peers on this computer
            let _ = sock.set_multicast_loop_v4(true);
            listen("dmxcraft-link", sock, |buf| {
                let now = Instant::now();
                let mut t = lock(&SHARED.tempo);
                match link::parse(buf) {
                    Some(link::LinkMessage::Alive { node, bpm }) => {
                        t.peers.insert(node, (now, bpm));
                        if let Some(b) = bpm {
                            t.last = Some((b, TempoSource::Link));
                        }
                    }
                    Some(link::LinkMessage::ByeBye { node }) => {
                        t.peers.remove(&node);
                    }
                    None => {}
                }
            })
        });
        match started {
            Ok(l) => {
                self.link = Some(l);
                self.link_status = ListenStatus::Listening(link::PORT);
            }
            Err(err) => self.link_status = ListenStatus::Error(err.to_string()),
        }
    }
}

/// State of the OSC output (for the settings).
pub fn feedback_status() -> FeedbackStatus {
    feedback::status()
}

fn set_osc_tempo(bpm: f32) {
    lock(&SHARED.tempo).last = Some((f64::from(bpm), TempoSource::Osc));
}

fn find_scene(e: &Engine, t: &Target) -> Option<SceneId> {
    e.show()
        .scenes
        .iter()
        .find(|s| t.matches(s.id.0, &s.name))
        .map(|s| s.id)
}

/// Execute an OSC command.
fn run(c: Command, e: &mut Engine, st: &mut AppState) {
    match c {
        Command::SceneGo(t) => {
            if let Some(id) = find_scene(e, &t).filter(|id| !e.is_active(*id)) {
                e.activate(id);
            }
        }
        Command::SceneStop(t) => {
            if let Some(id) = find_scene(e, &t) {
                e.release(id);
            }
        }
        Command::SceneToggle(t) => {
            if let Some(id) = find_scene(e, &t) {
                e.toggle(id);
            }
        }
        Command::SceneFlash(t, on) => {
            if let Some(id) = find_scene(e, &t) {
                if on && !e.is_active(id) {
                    e.activate(id);
                } else if !on && e.is_active(id) {
                    e.release(id);
                }
            }
        }
        Command::Blackout(on) => {
            let b = on.unwrap_or(!e.blackout());
            e.set_blackout(b);
        }
        Command::Master(v) => e.set_master(v),
        Command::StopAll => e.release_all(),
        Command::Tempo(bpm) => set_osc_tempo(bpm),
        Command::Refresh => SHARED.feedback_refresh.store(true, Ordering::Relaxed),
        Command::Bank(None) => st.request_bank = Some(None),
        Command::Bank(Some(t)) => {
            if let Some(z) = e.show().zones.iter().find(|z| t.matches(z.id.0, &z.name)) {
                st.request_bank = Some(Some(z.id));
            }
        }
        Command::BankStep(d) => crate::mapping::step_bank(e.show(), st, d),
        Command::Seek(t, v) => {
            let Some(id) = find_scene(e, &t) else {
                return;
            };
            if e.show().scene(id).is_some_and(|s| s.timeline().is_some()) {
                e.seek_timeline(id, (v * 1000.0).max(0.0));
            } else {
                e.seek(id, v as f32);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dmxcraft_core::{Show, Step};

    #[test]
    fn osc_commands_drive_the_engine() {
        let mut show = Show::new("Test", 1);
        let a = show.add_scene("Intro", None, vec![Step::new(Vec::new())]);
        let mut e = Engine::new(show);
        let mut st = AppState::new(String::new());
        run(
            Command::SceneGo(Target::Name("intro".into())),
            &mut e,
            &mut st,
        );
        assert!(e.is_active(a));
        run(Command::SceneToggle(Target::Id(a.0)), &mut e, &mut st);
        assert!(!e.is_active(a));
        run(Command::Blackout(None), &mut e, &mut st);
        assert!(e.blackout());
        run(Command::Master(0.25), &mut e, &mut st);
        assert_eq!(e.master(), 0.25);
        run(Command::Bank(None), &mut e, &mut st);
        assert_eq!(st.request_bank, Some(None));
        // unknown scenes do nothing
        run(
            Command::SceneGo(Target::Name("nope".into())),
            &mut e,
            &mut st,
        );
    }

    #[test]
    fn link_tempo_expires_with_its_peers() {
        let now = Instant::now();
        let mut t = Tempo::default();
        t.peers.insert([1; 8], (now, Some(126.0)));
        t.last = Some((126.0, TempoSource::Link));
        assert_eq!(t.bpm(now), Some((126.0, TempoSource::Link)));
        assert_eq!(t.bpm(now + LINK_PEER_TIMEOUT * 2), None);
        // an OSC tempo stays
        t.last = Some((90.0, TempoSource::Osc));
        assert_eq!(
            t.bpm(now + LINK_PEER_TIMEOUT * 3),
            Some((90.0, TempoSource::Osc))
        );
    }

    fn wait_for(mut f: impl FnMut() -> bool) -> bool {
        let until = Instant::now() + Duration::from_secs(3);
        while Instant::now() < until {
            if f() {
                return true;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        false
    }

    #[test]
    fn osc_arrives_over_udp() {
        let port = UdpSocket::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let mut sync = Sync::default();
        let s = Settings {
            osc_enabled: true,
            osc_port: port,
            ..Settings::default()
        };
        sync.reconcile_osc(&s, false);
        assert_eq!(sync.osc_status, ListenStatus::Listening(port));
        let tx = UdpSocket::bind("127.0.0.1:0").unwrap();
        let msg = osc::encode("/dmxcraft/scene/go", &[osc::OscArg::Str("Drop".into())]);
        let mut got = None;
        assert!(wait_for(|| {
            let _ = tx.send_to(&msg, ("127.0.0.1", port));
            got = sync.rx.try_recv().ok();
            got.is_some()
        }));
        assert_eq!(got, Some(Command::SceneGo(Target::Name("Drop".into()))));
        // switched off: the port is free again
        sync.reconcile_osc(&Settings::default(), false);
        assert_eq!(sync.osc_status, ListenStatus::Off);
        assert!(UdpSocket::bind(("0.0.0.0", port)).is_ok());
    }

    #[test]
    fn artnet_timecode_arrives_over_udp() {
        let mut sync = Sync::default();
        sync.reconcile_artnet(true, false);
        if let ListenStatus::Error(e) = &sync.artnet_status {
            // port taken by a program without shared use – nothing to test
            eprintln!("Art-Net port not available: {e}");
            return;
        }
        let mut p = b"Art-Net ".to_vec();
        p.extend_from_slice(&[0x00, 0x97, 0, 14, 0, 0, 5, 4, 3, 2, 1]);
        let tx = UdpSocket::bind("127.0.0.1:0").unwrap();
        assert!(wait_for(|| {
            let _ = tx.send_to(&p, ("127.0.0.1", timecode::ARTNET_PORT));
            lock(&SHARED.clock)
                .last()
                .is_some_and(|tc| tc.hours == 2 && tc.frames == 5)
        }));
    }
}
