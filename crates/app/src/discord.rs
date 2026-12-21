//! Discord Rich Presence: shows in the user's Discord status what DMXCraft is
//! doing (docs/DISCORD.md). Off by default.
//!
//! The Discord client on this computer listens on a named pipe (Windows) or a
//! Unix socket called `discord-ipc-<n>`. Every message is an opcode and a
//! length (u32, little endian) followed by JSON. Nothing goes over the network
//! from here. The connection lives in its own thread; closing it removes the
//! status.

use std::io::{self, Read, Write};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};

use crate::i18n::t;
use crate::settings::Settings;
use crate::state::Mode;

/// Application ID from <https://discord.com/developers/applications> (public,
/// not a secret). The name and icon of that application are what Discord shows.
const APPLICATION_ID: &str = "1584507541457735744";

/// Discord accepts five updates in 20 seconds.
const MIN_GAP: Duration = Duration::from_secs(5);
/// Unchanged status is sent again, which notices a restarted Discord.
const REFRESH: Duration = Duration::from_secs(30);
/// Pause between attempts while Discord is not reachable.
const RETRY: Duration = Duration::from_secs(15);

/// Longest text Discord accepts per line (characters).
const TEXT_MAX: usize = 128;
/// Upper limit for a received message.
const FRAME_MAX: u32 = 1 << 20;

const OP_HANDSHAKE: u32 = 0;
const OP_FRAME: u32 = 1;
const OP_CLOSE: u32 = 2;
const OP_PING: u32 = 3;
const OP_PONG: u32 = 4;

/// The two lines under the program name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Activity {
    pub details: String,
    pub state: Option<String>,
}

impl Activity {
    fn new(mode: Mode, show_name: Option<&str>, running: usize) -> Self {
        let details = match mode {
            Mode::Setup => t("Setting up fixtures"),
            Mode::Control => t("Controlling lights"),
            Mode::Touch => t("Playing on the touch surface"),
            Mode::Sound => t("Using the sound player"),
            Mode::Visualizer => t("In the 3D visualizer"),
            Mode::Builder => t("Building a fixture profile"),
        };
        let scenes = match running {
            0 => None,
            1 => Some(t("1 scene running").to_string()),
            n => Some(tr!("{n} scenes running", n = n)),
        };
        let show = show_name
            .map(str::trim)
            .filter(|n| !n.is_empty())
            .map(|n| tr!("Show: {name}", name = n));
        // the number first: a long show name is cut at the end
        let state: Vec<String> = scenes.into_iter().chain(show).collect();
        Self {
            details: shorten(details),
            state: (!state.is_empty()).then(|| shorten(&state.join(" · "))),
        }
    }

    fn to_json(&self, since: u64) -> Value {
        let mut a = json!({
            "details": self.details,
            "timestamps": { "start": since },
        });
        if let Some(s) = &self.state {
            a["state"] = json!(s);
        }
        a
    }
}

fn shorten(text: &str) -> String {
    if text.chars().count() <= TEXT_MAX {
        return text.to_string();
    }
    let mut s: String = text.chars().take(TEXT_MAX - 1).collect();
    s.push('…');
    s
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Off,
    Connecting,
    /// No Discord client found on this computer.
    NotRunning,
    /// Shown in the status of this user.
    Connected(String),
    Error(String),
}

/// Running connection thread; it ends when the sender is dropped.
struct Worker {
    tx: Sender<Activity>,
    status: Arc<Mutex<Status>>,
    last: Activity,
}

pub struct Discord {
    worker: Option<Worker>,
    /// Program start (Unix seconds), shown by Discord as elapsed time.
    since: u64,
}

impl Default for Discord {
    fn default() -> Self {
        Self {
            worker: None,
            since: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs()),
        }
    }
}

impl Discord {
    /// Once per frame: start or stop the connection according to the settings
    /// and pass on what changed.
    pub fn update(&mut self, settings: &Settings, mode: Mode, show_name: &str, running: usize) {
        if !settings.discord_enabled {
            self.worker = None;
            return;
        }
        let name = settings.discord_show_name.then_some(show_name);
        let activity = Activity::new(mode, name, running);
        match &mut self.worker {
            Some(w) => {
                if w.last != activity {
                    let _ = w.tx.send(activity.clone());
                    w.last = activity;
                }
            }
            None => {
                let (tx, rx) = channel();
                let status = Arc::new(Mutex::new(Status::Connecting));
                let (st, first, since) = (status.clone(), activity.clone(), self.since);
                std::thread::spawn(move || run(&rx, &st, first, since));
                self.worker = Some(Worker {
                    tx,
                    status,
                    last: activity,
                });
            }
        }
    }

    pub fn status(&self) -> Status {
        self.worker.as_ref().map_or(Status::Off, |w| {
            w.status.lock().unwrap_or_else(|p| p.into_inner()).clone()
        })
    }

    /// What is currently shown (for the settings).
    pub fn activity(&self) -> Option<&Activity> {
        self.worker.as_ref().map(|w| &w.last)
    }
}

/// Connection thread: connects, sends the newest status, waits for changes.
fn run(rx: &Receiver<Activity>, status: &Mutex<Status>, first: Activity, since: u64) {
    let mut wanted = first;
    let mut link: Option<Link<Pipe>> = None;
    loop {
        let result = send(&mut link, &wanted, since);
        let ok = matches!(result, Status::Connected(_));
        if !ok {
            link = None;
        }
        *status.lock().unwrap_or_else(|p| p.into_inner()) = result;
        let done = Instant::now();
        let shown = wanted.clone();
        loop {
            let pause = if !ok {
                RETRY
            } else if wanted != shown {
                MIN_GAP
            } else {
                REFRESH
            };
            let left = pause.saturating_sub(done.elapsed());
            if left.is_zero() {
                break;
            }
            match rx.recv_timeout(left) {
                Ok(a) => wanted = a,
                Err(RecvTimeoutError::Timeout) => break,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }
}

/// Send the status, connecting first if necessary.
fn send(link: &mut Option<Link<Pipe>>, activity: &Activity, since: u64) -> Status {
    if link.is_none() {
        let Some(pipe) = open_pipe() else {
            return Status::NotRunning;
        };
        match Link::handshake(pipe) {
            Ok(l) => *link = Some(l),
            Err(e) => return Status::Error(e.to_string()),
        }
    }
    let Some(l) = link else {
        return Status::NotRunning;
    };
    match l.set_activity(&activity.to_json(since)) {
        Ok(()) => Status::Connected(l.user.clone()),
        Err(e) => Status::Error(e.to_string()),
    }
}

/// Connection after a successful handshake.
struct Link<S> {
    stream: S,
    user: String,
    nonce: u64,
}

impl<S: Read + Write> Link<S> {
    fn handshake(mut stream: S) -> io::Result<Self> {
        let hello = json!({ "v": 1, "client_id": APPLICATION_ID });
        write_frame(&mut stream, OP_HANDSHAKE, &hello)?;
        let ready = read_reply(&mut stream)?;
        Ok(Self {
            stream,
            user: ready["data"]["user"]["username"]
                .as_str()
                .unwrap_or_default()
                .to_string(),
            nonce: 0,
        })
    }

    fn set_activity(&mut self, activity: &Value) -> io::Result<()> {
        self.nonce += 1;
        let msg = json!({
            "cmd": "SET_ACTIVITY",
            "args": { "pid": std::process::id(), "activity": activity },
            "nonce": self.nonce.to_string(),
        });
        write_frame(&mut self.stream, OP_FRAME, &msg)?;
        read_reply(&mut self.stream).map(|_| ())
    }
}

fn write_frame(w: &mut impl Write, op: u32, msg: &Value) -> io::Result<()> {
    let body = msg.to_string();
    let len = u32::try_from(body.len()).map_err(io::Error::other)?;
    // in one piece: Discord reads header and body as one pipe message
    let mut buf = Vec::with_capacity(8 + body.len());
    buf.extend_from_slice(&op.to_le_bytes());
    buf.extend_from_slice(&len.to_le_bytes());
    buf.extend_from_slice(body.as_bytes());
    w.write_all(&buf)?;
    w.flush()
}

fn read_frame(r: &mut impl Read) -> io::Result<(u32, Value)> {
    let mut word = [0u8; 4];
    r.read_exact(&mut word)?;
    let op = u32::from_le_bytes(word);
    r.read_exact(&mut word)?;
    let len = u32::from_le_bytes(word);
    if len > FRAME_MAX {
        return Err(io::Error::other("message too long"));
    }
    let mut body = vec![0u8; len as usize];
    r.read_exact(&mut body)?;
    Ok((op, serde_json::from_slice(&body)?))
}

/// Next answer of Discord; refusals become errors with Discord's own text.
fn read_reply<S: Read + Write>(s: &mut S) -> io::Result<Value> {
    let refused = |m: &Value| io::Error::other(m.as_str().unwrap_or("refused").to_string());
    loop {
        let (op, msg) = read_frame(s)?;
        match op {
            OP_PING => write_frame(s, OP_PONG, &msg)?,
            OP_CLOSE => return Err(refused(&msg["message"])),
            OP_FRAME if msg["evt"] == "ERROR" => return Err(refused(&msg["data"]["message"])),
            OP_FRAME => return Ok(msg),
            _ => {}
        }
    }
}

/// Several Discord clients (Stable, PTB, Canary) count the number up; the
/// first one that answers is used.
#[cfg(windows)]
type Pipe = std::fs::File;

#[cfg(windows)]
fn open_pipe() -> Option<Pipe> {
    (0..10).find_map(|i| {
        std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(format!(r"\\.\pipe\discord-ipc-{i}"))
            .ok()
    })
}

#[cfg(unix)]
type Pipe = std::os::unix::net::UnixStream;

#[cfg(unix)]
fn open_pipe() -> Option<Pipe> {
    // the socket is in the runtime or temp folder; sandboxed clients
    // (Flatpak, Snap) have their own folder below it
    let base = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"]
        .iter()
        .find_map(std::env::var_os)
        .map_or_else(|| "/tmp".into(), std::path::PathBuf::from);
    let folders = [
        "",
        "app/com.discordapp.Discord",
        "app/com.discordapp.DiscordCanary",
        "app/dev.vencord.Vesktop",
        "snap.discord",
    ];
    let stream = folders.iter().find_map(|f| {
        (0..10).find_map(|i| {
            let path = base.join(f).join(format!("discord-ipc-{i}"));
            Pipe::connect(path).ok()
        })
    })?;
    let limit = Some(Duration::from_secs(10));
    stream.set_read_timeout(limit).ok()?;
    stream.set_write_timeout(limit).ok()?;
    Some(stream)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Discord's side: prepared answers, and what was sent to it.
    struct Fake {
        answers: io::Cursor<Vec<u8>>,
        sent: Vec<u8>,
    }

    impl Fake {
        fn new(answers: &[(u32, Value)]) -> Self {
            let mut buf = Vec::new();
            for (op, v) in answers {
                write_frame(&mut buf, *op, v).unwrap();
            }
            Self {
                answers: io::Cursor::new(buf),
                sent: Vec::new(),
            }
        }
    }

    impl Read for Fake {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.answers.read(buf)
        }
    }

    impl Write for Fake {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.sent.write(buf)
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn ready() -> (u32, Value) {
        let user = json!({ "username": "lights" });
        (
            OP_FRAME,
            json!({ "evt": "READY", "data": { "user": user } }),
        )
    }

    #[test]
    fn handshake_and_activity() {
        let fake = Fake::new(&[
            ready(),
            (OP_PING, json!({ "x": 1 })),
            (OP_FRAME, json!({ "cmd": "SET_ACTIVITY", "evt": null })),
        ]);
        let mut link = Link::handshake(fake).unwrap();
        assert_eq!(link.user, "lights");
        let a = Activity {
            details: "Controlling lights".into(),
            state: None,
        };
        link.set_activity(&a.to_json(1000)).unwrap();

        let mut sent = io::Cursor::new(link.stream.sent);
        let (op, hello) = read_frame(&mut sent).unwrap();
        assert_eq!((op, &hello["v"]), (OP_HANDSHAKE, &json!(1)));
        assert_eq!(hello["client_id"], APPLICATION_ID);
        let (op, msg) = read_frame(&mut sent).unwrap();
        assert_eq!((op, &msg["cmd"]), (OP_FRAME, &json!("SET_ACTIVITY")));
        assert_eq!(msg["args"]["pid"], std::process::id());
        let activity = &msg["args"]["activity"];
        assert_eq!(activity["details"], "Controlling lights");
        assert_eq!(activity["timestamps"]["start"], 1000);
        assert!(activity.get("state").is_none(), "Discord refuses null");
        // the ping was answered with its own content
        assert_eq!(read_frame(&mut sent).unwrap(), (OP_PONG, json!({ "x": 1 })));
    }

    #[test]
    fn refusals_are_errors() {
        let close = (
            OP_CLOSE,
            json!({ "code": 4000, "message": "Invalid Client ID" }),
        );
        let e = Link::handshake(Fake::new(&[close])).err().unwrap();
        assert_eq!(e.to_string(), "Invalid Client ID");

        let error = json!({ "evt": "ERROR", "data": { "message": "too short" } });
        let mut link = Link::handshake(Fake::new(&[ready(), (OP_FRAME, error)])).unwrap();
        let e = link.set_activity(&json!({})).unwrap_err();
        assert_eq!(e.to_string(), "too short");
        // connection gone
        assert!(link.set_activity(&json!({})).is_err());
    }

    #[test]
    fn show_name_only_when_allowed() {
        let mut d = Discord::default();
        let mut s = Settings::default();
        d.update(&s, Mode::Control, "Secret gig", 0);
        assert!(d.activity().is_none(), "off by default");
        assert_eq!(d.status(), Status::Off);
        assert!(!s.discord_show_name, "the name has its own switch");

        let hidden = Activity::new(Mode::Control, None, 2);
        assert!(!hidden.state.unwrap().contains("Show"));
        s.discord_show_name = true;
        d.update(&s, Mode::Control, "Secret gig", 0);
        assert!(d.activity().is_none(), "the name alone switches nothing on");
    }

    #[test]
    fn long_text_is_cut() {
        let a = Activity::new(Mode::Control, Some(&"ä".repeat(300)), 1);
        assert_eq!(a.state.unwrap().chars().count(), TEXT_MAX);
        assert_eq!(Activity::new(Mode::Setup, Some("  "), 0).state, None);
    }
}
