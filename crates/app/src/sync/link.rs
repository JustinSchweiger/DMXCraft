//! Ableton Link, listening only: peers (Rekordbox, Traktor, Ableton Live,
//! TimecodeLink …) announce their session timeline by UDP multicast; the
//! tempo is read from it. DMXCraft does not join the session as a peer
//! (it never changes the tempo of the others).
//!
//! Message layout (network byte order): 8-byte protocol header
//! `_asdp_v\x01`, message type (1 = alive, 2 = response, 3 = bye-bye),
//! TTL, session group (u16), node ID (8 bytes), then entries of
//! `key: u32, size: u32, value`. The timeline entry `tmln` starts with the
//! tempo as microseconds per beat (i64).

/// Multicast group and port of the Link discovery.
pub const GROUP: std::net::Ipv4Addr = std::net::Ipv4Addr::new(224, 76, 78, 75);
pub const PORT: u16 = 20808;

const HEADER: &[u8; 8] = b"_asdp_v\x01";
const KEY_TIMELINE: u32 = u32::from_be_bytes(*b"tmln");

/// What a Link message says.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LinkMessage {
    /// A peer with its tempo (BPM) – `None` if the message carries no
    /// timeline.
    Alive { node: [u8; 8], bpm: Option<f64> },
    /// The peer leaves.
    ByeBye { node: [u8; 8] },
}

pub fn parse(buf: &[u8]) -> Option<LinkMessage> {
    if buf.len() < 20 || &buf[..8] != HEADER {
        return None;
    }
    let kind = buf[8];
    let node: [u8; 8] = buf[12..20].try_into().ok()?;
    match kind {
        1 | 2 => {
            let mut pos = 20;
            let mut bpm = None;
            while pos + 8 <= buf.len() {
                let key = u32::from_be_bytes(buf[pos..pos + 4].try_into().ok()?);
                let size = u32::from_be_bytes(buf[pos + 4..pos + 8].try_into().ok()?) as usize;
                pos += 8;
                let value = buf.get(pos..pos.checked_add(size)?)?;
                if key == KEY_TIMELINE && size >= 8 {
                    let micros = i64::from_be_bytes(value[..8].try_into().ok()?);
                    if micros > 0 {
                        let b = 60_000_000.0 / micros as f64;
                        bpm = (20.0..=999.0).contains(&b).then_some(b);
                    }
                }
                pos += size;
            }
            Some(LinkMessage::Alive { node, bpm })
        }
        3 => Some(LinkMessage::ByeBye { node }),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alive(bpm: f64) -> Vec<u8> {
        let mut b = HEADER.to_vec();
        b.extend_from_slice(&[1, 5, 0, 0]);
        b.extend_from_slice(&[1, 2, 3, 4, 5, 6, 7, 8]);
        // session membership (ignored)
        b.extend_from_slice(b"sess");
        b.extend_from_slice(&8u32.to_be_bytes());
        b.extend_from_slice(&[9; 8]);
        // timeline: tempo, beat origin, time origin
        b.extend_from_slice(b"tmln");
        b.extend_from_slice(&24u32.to_be_bytes());
        b.extend_from_slice(&((60_000_000.0 / bpm).round() as i64).to_be_bytes());
        b.extend_from_slice(&0i64.to_be_bytes());
        b.extend_from_slice(&0i64.to_be_bytes());
        b
    }

    #[test]
    fn reads_tempo_of_alive_messages() {
        let Some(LinkMessage::Alive { node, bpm }) = parse(&alive(128.0)) else {
            panic!("no alive message");
        };
        assert_eq!(node, [1, 2, 3, 4, 5, 6, 7, 8]);
        assert!((bpm.unwrap() - 128.0).abs() < 0.001);
        let mut bye = alive(120.0);
        bye[8] = 3;
        assert!(matches!(parse(&bye), Some(LinkMessage::ByeBye { .. })));
        // truncated entries and other packets
        let a = alive(120.0);
        assert!(matches!(
            parse(&a[..a.len() - 4]),
            None | Some(LinkMessage::Alive { bpm: None, .. })
        ));
        assert!(parse(b"Art-Net\0........................").is_none());
    }
}
