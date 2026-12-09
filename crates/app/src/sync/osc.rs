//! OSC: decoding and encoding of OSC 1.0 packets (messages and bundles) and
//! the fixed DMXCraft address space (`/dmxcraft/...`, see docs/SYNC.md).

/// Argument of an OSC message.
#[derive(Clone, Debug, PartialEq)]
pub enum OscArg {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
    Nil,
}

impl OscArg {
    fn number(&self) -> Option<f64> {
        match self {
            OscArg::Int(i) => Some(*i as f64),
            OscArg::Float(f) => Some(*f),
            OscArg::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OscMessage {
    pub addr: String,
    pub args: Vec<OscArg>,
}

/// Packet → messages (bundles are flattened).
pub fn decode(packet: &[u8]) -> Vec<OscMessage> {
    let mut out = Vec::new();
    decode_into(packet, 0, &mut out);
    out
}

fn decode_into(buf: &[u8], depth: u8, out: &mut Vec<OscMessage>) {
    if depth > 8 {
        return;
    }
    if buf.starts_with(b"#bundle\0") {
        // 8 bytes “#bundle”, 8 bytes time tag, then size-prefixed elements
        let mut pos = 16;
        while pos + 4 <= buf.len() {
            let n = i32::from_be_bytes([buf[pos], buf[pos + 1], buf[pos + 2], buf[pos + 3]]);
            pos += 4;
            let Ok(n) = usize::try_from(n) else {
                return;
            };
            let Some(elem) = buf.get(pos..pos + n) else {
                return;
            };
            decode_into(elem, depth + 1, out);
            pos += n;
        }
    } else if let Some(m) = message(buf) {
        out.push(m);
    }
}

fn message(buf: &[u8]) -> Option<OscMessage> {
    let mut pos = 0;
    let addr = string(buf, &mut pos)?;
    if !addr.starts_with('/') {
        return None;
    }
    let mut args = Vec::new();
    // messages without a type tag string are allowed (no arguments)
    if pos >= buf.len() {
        return Some(OscMessage { addr, args });
    }
    let tags = string(buf, &mut pos)?;
    let tags = tags.strip_prefix(',')?;
    for tag in tags.chars() {
        let arg = match tag {
            'i' => OscArg::Int(i64::from(i32::from_be_bytes(take::<4>(buf, &mut pos)?))),
            'h' => OscArg::Int(i64::from_be_bytes(take::<8>(buf, &mut pos)?)),
            'f' => OscArg::Float(f64::from(f32::from_be_bytes(take::<4>(buf, &mut pos)?))),
            'd' => OscArg::Float(f64::from_be_bytes(take::<8>(buf, &mut pos)?)),
            's' | 'S' => OscArg::Str(string(buf, &mut pos)?),
            'T' => OscArg::Bool(true),
            'F' => OscArg::Bool(false),
            'N' | 'I' => OscArg::Nil,
            'b' => {
                let n = i32::from_be_bytes(take::<4>(buf, &mut pos)?);
                let n = usize::try_from(n).ok()?;
                pos = pad4(pos.checked_add(n)?);
                OscArg::Nil
            }
            'c' | 'r' | 'm' => {
                take::<4>(buf, &mut pos)?;
                OscArg::Nil
            }
            't' => {
                take::<8>(buf, &mut pos)?;
                OscArg::Nil
            }
            // arrays and unknown types: stop reading
            _ => break,
        };
        args.push(arg);
    }
    Some(OscMessage { addr, args })
}

fn pad4(n: usize) -> usize {
    n.div_ceil(4) * 4
}

/// Zero-terminated string padded to 4 bytes.
fn string(buf: &[u8], pos: &mut usize) -> Option<String> {
    let rest = buf.get(*pos..)?;
    let end = rest.iter().position(|&b| b == 0)?;
    let s = String::from_utf8_lossy(&rest[..end]).into_owned();
    *pos = pad4(*pos + end + 1);
    Some(s)
}

fn take<const N: usize>(buf: &[u8], pos: &mut usize) -> Option<[u8; N]> {
    let b: [u8; N] = buf.get(*pos..*pos + N)?.try_into().ok()?;
    *pos += N;
    Some(b)
}

/// Encode a message (OSC 1.0; floats and ints as 32 bit).
pub fn encode(addr: &str, args: &[OscArg]) -> Vec<u8> {
    fn push_str(b: &mut Vec<u8>, s: &str) {
        b.extend_from_slice(s.as_bytes());
        b.push(0);
        while !b.len().is_multiple_of(4) {
            b.push(0);
        }
    }
    let mut b = Vec::new();
    push_str(&mut b, addr);
    let mut tags = String::from(",");
    for a in args {
        tags.push(match a {
            OscArg::Int(_) => 'i',
            OscArg::Float(_) => 'f',
            OscArg::Str(_) => 's',
            OscArg::Bool(true) => 'T',
            OscArg::Bool(false) => 'F',
            OscArg::Nil => 'N',
        });
    }
    push_str(&mut b, &tags);
    for a in args {
        match a {
            OscArg::Int(i) => b.extend_from_slice(&(*i as i32).to_be_bytes()),
            OscArg::Float(f) => b.extend_from_slice(&(*f as f32).to_be_bytes()),
            OscArg::Str(s) => push_str(&mut b, s),
            _ => {}
        }
    }
    b
}

/// Scene or bank by ID or name.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Id(u32),
    Name(String),
}

impl Target {
    fn of(arg: &OscArg) -> Option<Target> {
        match arg {
            OscArg::Int(i) => u32::try_from(*i).ok().map(Target::Id),
            OscArg::Float(f) if f.fract() == 0.0 && *f >= 0.0 => Some(Target::Id(*f as u32)),
            OscArg::Str(s) => Some(Target::of_text(s)),
            _ => None,
        }
    }

    fn of_text(s: &str) -> Target {
        match s.trim().parse::<u32>() {
            Ok(n) => Target::Id(n),
            Err(_) => Target::Name(s.trim().to_string()),
        }
    }

    /// Matches an ID or name (names ignore case).
    pub fn matches(&self, id: u32, name: &str) -> bool {
        match self {
            Target::Id(n) => *n == id,
            Target::Name(n) => n.eq_ignore_ascii_case(name.trim()),
        }
    }
}

/// What an OSC message does.
#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    SceneGo(Target),
    SceneStop(Target),
    SceneToggle(Target),
    /// Start while the value is above 0, stop at 0 (buttons that send 1/0).
    SceneFlash(Target, bool),
    /// `None` = toggle.
    Blackout(Option<bool>),
    Master(f32),
    StopAll,
    /// External tempo in BPM.
    Tempo(f32),
    /// Show a bank (`None` = all).
    Bank(Option<Target>),
    BankStep(i32),
    /// Jump in a running scene: SUPER SCENE to seconds, others to the
    /// fraction × duration.
    Seek(Target, f64),
    /// Send the full state to the feedback targets again.
    Refresh,
}

/// Message → command. Addresses ignore case. A trailing number 0 on
/// triggering commands is the release of a button and is ignored.
pub fn command(m: &OscMessage) -> Option<Command> {
    let addr = m.addr.to_ascii_lowercase();
    let path = addr.strip_prefix("/dmxcraft/")?;
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    // original spelling for names in the address
    let orig: Vec<&str> = m.addr["/dmxcraft/".len()..]
        .split('/')
        .filter(|p| !p.is_empty())
        .collect();
    let num = |i: usize| m.args.get(i).and_then(OscArg::number);
    // the argument at `i` is a button release (0)
    let released = |i: usize| num(i).is_some_and(|v| v <= 0.0);
    let scene = |verb: &str, target: Target, rest: usize| -> Option<Command> {
        match verb {
            "flash" => Some(Command::SceneFlash(target, !released(rest))),
            _ if released(rest) => None,
            "go" | "start" => Some(Command::SceneGo(target)),
            "stop" | "release" => Some(Command::SceneStop(target)),
            "toggle" => Some(Command::SceneToggle(target)),
            _ => None,
        }
    };
    match parts.as_slice() {
        // /dmxcraft/scene/go "Name" | 12
        ["scene", verb] => scene(verb, Target::of(m.args.first()?)?, 1),
        // /dmxcraft/scene/<name or id>/go
        ["scene", _, verb] => scene(verb, Target::of_text(orig[1]), 0),
        ["blackout"] => Some(Command::Blackout(num(0).map(|v| v > 0.0))),
        ["master"] => Some(Command::Master(num(0)?.clamp(0.0, 1.0) as f32)),
        ["stopall"] | ["stop_all"] => (!released(0)).then_some(Command::StopAll),
        ["tempo"] | ["bpm"] => {
            let bpm = num(0)?;
            (bpm.is_finite() && (20.0..=999.0).contains(&bpm)).then_some(Command::Tempo(bpm as f32))
        }
        ["bank"] => match m.args.first() {
            Some(OscArg::Str(s)) if s.trim().eq_ignore_ascii_case("all") => {
                Some(Command::Bank(None))
            }
            Some(a) => Some(Command::Bank(Some(Target::of(a)?))),
            None => Some(Command::Bank(None)),
        },
        ["bank", "next"] => (!released(0)).then_some(Command::BankStep(1)),
        ["bank", "prev"] | ["bank", "previous"] => (!released(0)).then_some(Command::BankStep(-1)),
        ["refresh"] | ["feedback"] => Some(Command::Refresh),
        ["seek"] => Some(Command::Seek(Target::of(m.args.first()?)?, num(1)?)),
        _ => None,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    fn cmd(addr: &str, args: &[OscArg]) -> Option<Command> {
        let msgs = decode(&encode(addr, args));
        assert_eq!(msgs.len(), 1);
        command(&msgs[0])
    }

    #[test]
    fn decodes_messages_and_bundles() {
        let m = encode(
            "/dmxcraft/master",
            &[OscArg::Float(0.5), OscArg::Str("x".into()), OscArg::Int(-3)],
        );
        let d = decode(&m);
        assert_eq!(d[0].addr, "/dmxcraft/master");
        assert_eq!(
            d[0].args,
            vec![OscArg::Float(0.5), OscArg::Str("x".into()), OscArg::Int(-3)]
        );
        let mut bundle = b"#bundle\0".to_vec();
        bundle.extend_from_slice(&[0, 0, 0, 0, 0, 0, 0, 1]);
        for _ in 0..2 {
            bundle.extend_from_slice(&(m.len() as i32).to_be_bytes());
            bundle.extend_from_slice(&m);
        }
        assert_eq!(decode(&bundle).len(), 2);
        // garbage does not panic
        assert!(decode(b"#bundle\0\0\0\0\0\0\0\0\0\xff\xff\xff\xff").is_empty());
        assert!(decode(b"no slash\0\0\0\0").is_empty());
        assert!(decode(&m[..m.len() - 2]).iter().all(|m| m.args.len() < 3));
    }

    #[test]
    fn maps_addresses_to_commands() {
        assert_eq!(
            cmd("/dmxcraft/scene/go", &[OscArg::Str("Drop".into())]),
            Some(Command::SceneGo(Target::Name("Drop".into())))
        );
        assert_eq!(
            cmd("/DMXCraft/Scene/Toggle", &[OscArg::Int(4)]),
            Some(Command::SceneToggle(Target::Id(4)))
        );
        // path form, button release ignored
        assert_eq!(
            cmd("/dmxcraft/scene/Intro/go", &[OscArg::Float(1.0)]),
            Some(Command::SceneGo(Target::Name("Intro".into())))
        );
        assert_eq!(cmd("/dmxcraft/scene/Intro/go", &[OscArg::Float(0.0)]), None);
        assert_eq!(
            cmd("/dmxcraft/scene/7/flash", &[OscArg::Int(0)]),
            Some(Command::SceneFlash(Target::Id(7), false))
        );
        assert_eq!(
            cmd("/dmxcraft/blackout", &[]),
            Some(Command::Blackout(None))
        );
        assert_eq!(
            cmd("/dmxcraft/blackout", &[OscArg::Bool(true)]),
            Some(Command::Blackout(Some(true)))
        );
        assert_eq!(
            cmd("/dmxcraft/master", &[OscArg::Float(2.0)]),
            Some(Command::Master(1.0))
        );
        assert_eq!(
            cmd("/dmxcraft/tempo", &[OscArg::Float(128.0)]),
            Some(Command::Tempo(128.0))
        );
        assert_eq!(cmd("/dmxcraft/tempo", &[OscArg::Float(0.0)]), None);
        assert_eq!(
            cmd("/dmxcraft/bank", &[OscArg::Str("all".into())]),
            Some(Command::Bank(None))
        );
        assert_eq!(cmd("/dmxcraft/bank/next", &[]), Some(Command::BankStep(1)));
        assert_eq!(
            cmd(
                "/dmxcraft/seek",
                &[OscArg::Str("Song".into()), OscArg::Float(12.5)]
            ),
            Some(Command::Seek(Target::Name("Song".into()), 12.5))
        );
        assert_eq!(cmd("/other/scene/go", &[OscArg::Int(1)]), None);
        assert_eq!(cmd("/dmxcraft/stopall", &[]), Some(Command::StopAll));
    }
}
