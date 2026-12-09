//! OSC output (feedback): sends the state of DMXCraft to controllers such as
//! TouchOSC or Bitfocus Companion, so their buttons and faders follow it
//! (docs/SYNC.md). Only changes are sent; the full state on start, when the
//! targets change and on `/dmxcraft/refresh`.

use std::collections::HashMap;
use std::net::{Ipv4Addr, SocketAddr, ToSocketAddrs, UdpSocket};
use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use dmxcraft_core::Engine;

use super::osc::{encode, OscArg};
use super::{lock, SHARED};

/// How often the state is compared and changes are sent.
const PERIOD: Duration = Duration::from_millis(40);

/// What the feedback thread needs from the settings and the interface.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct FeedbackConfig {
    pub enabled: bool,
    /// One or more `host:port`, separated by commas or spaces.
    pub targets: String,
    /// Name of the bank shown in CONTROL (`all` for all scenes).
    pub bank: String,
}

/// State of the OSC output.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum FeedbackStatus {
    #[default]
    Off,
    /// Sending to these addresses.
    Sending(Vec<SocketAddr>),
    /// No target given yet.
    NoTarget,
    /// This entry is not a valid `host:port`.
    BadTarget(String),
    Error(String),
}

/// State that is sent.
#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct Snapshot {
    /// ID, name and whether the scene runs.
    pub scenes: Vec<(u32, String, bool)>,
    pub blackout: bool,
    pub master: f32,
    /// External tempo, if there is one.
    pub bpm: Option<f32>,
    pub bank: String,
}

impl Snapshot {
    fn of(e: &Engine, bpm: Option<f32>, bank: &str) -> Self {
        Self {
            scenes: e
                .show()
                .scenes
                .iter()
                .map(|s| (s.id.0, s.name.clone(), e.is_active(s.id)))
                .collect(),
            blackout: e.blackout(),
            master: e.master(),
            bpm,
            bank: bank.to_string(),
        }
    }
}

fn flag(on: bool) -> OscArg {
    OscArg::Float(if on { 1.0 } else { 0.0 })
}

fn scene_messages(out: &mut Vec<Vec<u8>>, id: u32, name: &str, on: bool) {
    out.push(encode(&format!("/dmxcraft/scene/{id}/active"), &[flag(on)]));
    let name = name.trim();
    // a name that is a number or contains a slash cannot be an address part
    if !name.is_empty() && !name.contains('/') && name.parse::<u32>().is_err() {
        out.push(encode(
            &format!("/dmxcraft/scene/{name}/active"),
            &[flag(on)],
        ));
    }
    out.push(encode(
        "/dmxcraft/scene/active",
        &[
            OscArg::Int(i64::from(id)),
            OscArg::Str(name.to_string()),
            OscArg::Int(i64::from(on)),
        ],
    ));
}

/// Messages for everything that changed since `prev` (`None` = all).
pub(super) fn diff(prev: Option<&Snapshot>, now: &Snapshot) -> Vec<Vec<u8>> {
    let mut out = Vec::new();
    let before: HashMap<u32, (&str, bool)> = prev
        .map(|p| {
            p.scenes
                .iter()
                .map(|(id, n, on)| (*id, (n.as_str(), *on)))
                .collect()
        })
        .unwrap_or_default();
    for (id, name, on) in &now.scenes {
        if before.get(id) != Some(&(name.as_str(), *on)) {
            scene_messages(&mut out, *id, name, *on);
        }
    }
    if prev.is_none_or(|p| p.blackout != now.blackout) {
        out.push(encode("/dmxcraft/blackout", &[flag(now.blackout)]));
    }
    if prev.is_none_or(|p| p.master != now.master) {
        out.push(encode(
            "/dmxcraft/master",
            &[OscArg::Float(f64::from(now.master))],
        ));
    }
    if let Some(bpm) = now.bpm.filter(|_| prev.is_none_or(|p| p.bpm != now.bpm)) {
        out.push(encode("/dmxcraft/tempo", &[OscArg::Float(f64::from(bpm))]));
    }
    if prev.is_none_or(|p| p.bank != now.bank) {
        out.push(encode("/dmxcraft/bank", &[OscArg::Str(now.bank.clone())]));
    }
    out
}

/// `host:port` entries, separated by commas, semicolons or spaces.
pub(super) fn parse_targets(text: &str) -> Result<Vec<SocketAddr>, FeedbackStatus> {
    let mut out = Vec::new();
    for entry in text
        .split(|c: char| c == ',' || c == ';' || c.is_whitespace())
        .filter(|e| !e.is_empty())
    {
        let addr = entry
            .to_socket_addrs()
            .ok()
            .and_then(|mut a| a.find(SocketAddr::is_ipv4))
            .filter(|a| a.port() != 0)
            .ok_or_else(|| FeedbackStatus::BadTarget(entry.to_string()))?;
        if !out.contains(&addr) {
            out.push(addr);
        }
    }
    if out.is_empty() {
        return Err(FeedbackStatus::NoTarget);
    }
    Ok(out)
}

pub(super) fn status() -> FeedbackStatus {
    lock(&SHARED.feedback_status).clone()
}

/// Start the feedback thread (once at startup).
pub fn start(engine: Arc<Mutex<Engine>>) {
    let _ = std::thread::Builder::new()
        .name("dmxcraft-osc-out".into())
        .spawn(move || {
            let mut socket: Option<UdpSocket> = None;
            // targets text and its addresses
            let mut resolved: Option<(String, Vec<SocketAddr>)> = None;
            let mut prev: Option<Snapshot> = None;
            loop {
                std::thread::sleep(PERIOD);
                let cfg = lock(&SHARED.feedback).clone();
                let set_status = |s: FeedbackStatus| *lock(&SHARED.feedback_status) = s;
                if !cfg.enabled {
                    socket = None;
                    resolved = None;
                    prev = None;
                    set_status(FeedbackStatus::Off);
                    continue;
                }
                if resolved.as_ref().is_none_or(|(t, _)| *t != cfg.targets) {
                    prev = None;
                    match parse_targets(&cfg.targets) {
                        Ok(a) => {
                            set_status(FeedbackStatus::Sending(a.clone()));
                            resolved = Some((cfg.targets.clone(), a));
                        }
                        Err(s) => {
                            set_status(s);
                            resolved = Some((cfg.targets.clone(), Vec::new()));
                        }
                    }
                }
                let Some((_, targets)) = resolved.as_ref().filter(|(_, a)| !a.is_empty()) else {
                    continue;
                };
                if socket.is_none() {
                    match UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)) {
                        Ok(s) => {
                            // targets may be broadcast addresses
                            let _ = s.set_broadcast(true);
                            socket = Some(s);
                        }
                        Err(err) => {
                            set_status(FeedbackStatus::Error(err.to_string()));
                            continue;
                        }
                    }
                }
                if SHARED.feedback_refresh.swap(false, Ordering::Relaxed) {
                    prev = None;
                }
                let bpm = if lock(&SHARED.config).tempo_sync {
                    lock(&SHARED.tempo)
                        .bpm(Instant::now())
                        .map(|(b, _)| b as f32)
                } else {
                    None
                };
                let now = Snapshot::of(&lock(&engine), bpm, &cfg.bank);
                let msgs = diff(prev.as_ref(), &now);
                prev = Some(now);
                let Some(sock) = socket.as_ref() else {
                    continue;
                };
                for m in &msgs {
                    for t in targets {
                        // a target that is not reachable must not stop the others
                        let _ = sock.send_to(m, t);
                    }
                }
            }
        });
}

#[cfg(test)]
mod tests {
    use super::super::osc::{decode, OscMessage};
    use super::*;

    fn decoded(msgs: &[Vec<u8>]) -> Vec<OscMessage> {
        msgs.iter().flat_map(|m| decode(m)).collect()
    }

    fn snap() -> Snapshot {
        Snapshot {
            scenes: vec![(1, "Intro".into(), false), (2, "Drop".into(), true)],
            blackout: false,
            master: 1.0,
            bpm: None,
            bank: "all".into(),
        }
    }

    #[test]
    fn sends_everything_first_then_changes() {
        let a = snap();
        let all = decoded(&diff(None, &a));
        let addrs: Vec<&str> = all.iter().map(|m| m.addr.as_str()).collect();
        assert!(addrs.contains(&"/dmxcraft/scene/1/active"));
        assert!(addrs.contains(&"/dmxcraft/scene/Drop/active"));
        assert!(addrs.contains(&"/dmxcraft/blackout"));
        assert!(addrs.contains(&"/dmxcraft/master"));
        assert!(addrs.contains(&"/dmxcraft/bank"));
        // no external tempo, nothing sent for it
        assert!(!addrs.contains(&"/dmxcraft/tempo"));
        assert!(diff(Some(&a), &a).is_empty());

        let mut b = a.clone();
        b.scenes[0].2 = true;
        b.master = 0.5;
        let ch = decoded(&diff(Some(&a), &b));
        let addrs: Vec<&str> = ch.iter().map(|m| m.addr.as_str()).collect();
        assert_eq!(
            addrs,
            [
                "/dmxcraft/scene/1/active",
                "/dmxcraft/scene/Intro/active",
                "/dmxcraft/scene/active",
                "/dmxcraft/master"
            ]
        );
        assert_eq!(ch[0].args, vec![OscArg::Float(1.0)]);
        assert_eq!(
            ch[2].args,
            vec![OscArg::Int(1), OscArg::Str("Intro".into()), OscArg::Int(1)]
        );
    }

    #[test]
    fn names_that_cannot_be_addresses_are_skipped() {
        let mut out = Vec::new();
        scene_messages(&mut out, 3, "A/B", true);
        scene_messages(&mut out, 4, "12", true);
        let addrs: Vec<String> = decoded(&out).into_iter().map(|m| m.addr).collect();
        assert!(!addrs
            .iter()
            .any(|a| a.contains("A/B") || a.contains("/12/")));
    }

    #[test]
    fn parses_targets() {
        let a = parse_targets("127.0.0.1:9000, 10.0.0.5:8001;127.0.0.1:9000").unwrap();
        assert_eq!(a.len(), 2);
        assert_eq!(a[1].port(), 8001);
        assert_eq!(parse_targets("  "), Err(FeedbackStatus::NoTarget));
        assert_eq!(
            parse_targets("127.0.0.1"),
            Err(FeedbackStatus::BadTarget("127.0.0.1".into()))
        );
        assert_eq!(
            parse_targets("127.0.0.1:0"),
            Err(FeedbackStatus::BadTarget("127.0.0.1:0".into()))
        );
    }
}
