//! Timecode (SMPTE hours:minutes:seconds:frames) and chasing: SUPER SCENES
//! with a timecode start follow an external clock – a DJ deck, a DAW or a
//! video player that sends MIDI Timecode or Art-Net timecode. No I/O: the
//! app feeds received messages into [`MtcDecoder`] / [`artnet_timecode`],
//! keeps the last position in a [`Clock`] and lets [`Chase`] move the
//! engine.

use std::collections::HashSet;
use std::fmt;
use std::time::{Duration, Instant};

use crate::{Engine, SceneId};

/// Frame rate of a timecode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FrameRate {
    Fps24,
    #[default]
    Fps25,
    /// 29.97 fps drop frame.
    Fps2997Drop,
    Fps30,
}

impl FrameRate {
    /// From the 2-bit rate code of MTC and Art-Net (0 = 24, 1 = 25,
    /// 2 = 29.97 drop frame, 3 = 30).
    pub fn from_code(code: u8) -> Self {
        match code & 3 {
            0 => FrameRate::Fps24,
            1 => FrameRate::Fps25,
            2 => FrameRate::Fps2997Drop,
            _ => FrameRate::Fps30,
        }
    }

    /// Frames per second as counted in the labels.
    pub fn nominal(self) -> u32 {
        match self {
            FrameRate::Fps24 => 24,
            FrameRate::Fps25 => 25,
            FrameRate::Fps2997Drop | FrameRate::Fps30 => 30,
        }
    }

    /// Duration of one frame in ms.
    pub fn frame_ms(self) -> f64 {
        match self {
            FrameRate::Fps2997Drop => 1001.0 / 30.0,
            r => 1000.0 / f64::from(r.nominal()),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            FrameRate::Fps24 => "24 fps",
            FrameRate::Fps25 => "25 fps",
            FrameRate::Fps2997Drop => "29.97 fps DF",
            FrameRate::Fps30 => "30 fps",
        }
    }
}

/// A timecode label.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Timecode {
    pub hours: u8,
    pub minutes: u8,
    pub seconds: u8,
    pub frames: u8,
    pub rate: FrameRate,
}

impl Timecode {
    /// Position in ms from 00:00:00:00 (drop frame counted correctly: the
    /// labels skip frames 0 and 1 in every minute except each tenth).
    pub fn to_ms(self) -> u64 {
        let h = u64::from(self.hours.min(23));
        let m = u64::from(self.minutes.min(59));
        let s = u64::from(self.seconds.min(59));
        let f = u64::from(self.frames);
        match self.rate {
            FrameRate::Fps2997Drop => {
                let minutes = h * 60 + m;
                let label = ((minutes * 60) + s) * 30 + f;
                let frames = label - 2 * (minutes - minutes / 10);
                frames * 1001 / 30
            }
            r => {
                let fps = u64::from(r.nominal());
                ((h * 60 + m) * 60 + s) * 1000 + f.min(fps - 1) * 1000 / fps
            }
        }
    }
}

impl fmt::Display for Timecode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let sep = if self.rate == FrameRate::Fps2997Drop {
            ';'
        } else {
            ':'
        };
        write!(
            f,
            "{:02}:{:02}:{:02}{sep}{:02}",
            self.hours, self.minutes, self.seconds, self.frames
        )
    }
}

/// Collects MIDI Timecode: quarter frames (`F1 xx`, eight make up a
/// position) and full frames (SysEx `F0 7F id 01 01 hh mm ss ff F7`, sent
/// when the source jumps).
#[derive(Clone, Debug, Default)]
pub struct MtcDecoder {
    pieces: [u8; 8],
    /// Received pieces since the last complete position (bit per piece).
    seen: u8,
}

impl MtcDecoder {
    /// Feed a raw MIDI message; returns the position once it is known.
    /// Quarter frames describe the moment piece 0 arrived, two frames ago –
    /// that is added.
    pub fn feed(&mut self, bytes: &[u8]) -> Option<Timecode> {
        match *bytes {
            [0xf1, d, ..] => {
                let piece = usize::from((d >> 4) & 7);
                self.pieces[piece] = d & 0x0f;
                self.seen |= 1 << piece;
                if piece != 7 || self.seen != 0xff {
                    return None;
                }
                self.seen = 0;
                let p = &self.pieces;
                let tc = Timecode {
                    frames: p[0] | ((p[1] & 1) << 4),
                    seconds: p[2] | ((p[3] & 3) << 4),
                    minutes: p[4] | ((p[5] & 3) << 4),
                    hours: p[6] | ((p[7] & 1) << 4),
                    rate: FrameRate::from_code(p[7] >> 1),
                };
                Some(add_frames(tc, 2))
            }
            [0xf0, 0x7f, _, 0x01, 0x01, hr, mn, sc, fr, ..] => {
                self.seen = 0;
                Some(Timecode {
                    hours: hr & 0x1f,
                    minutes: mn & 0x3f,
                    seconds: sc & 0x3f,
                    frames: fr & 0x1f,
                    rate: FrameRate::from_code(hr >> 5),
                })
            }
            _ => None,
        }
    }
}

/// `n` frames later (with carry; drop frame labels are skipped).
fn add_frames(mut tc: Timecode, n: u8) -> Timecode {
    let fps = tc.rate.nominal() as u8;
    for _ in 0..n {
        tc.frames += 1;
        if tc.frames < fps {
            continue;
        }
        tc.frames = 0;
        tc.seconds += 1;
        if tc.seconds < 60 {
            continue;
        }
        tc.seconds = 0;
        tc.minutes += 1;
        if tc.minutes >= 60 {
            tc.minutes = 0;
            tc.hours = (tc.hours + 1) % 24;
        }
        // drop frame: frames 0 and 1 do not exist at the start of a minute
        // that is not a multiple of ten
        if tc.rate == FrameRate::Fps2997Drop && !tc.minutes.is_multiple_of(10) {
            tc.frames = 2;
        }
    }
    tc
}

/// UDP port of Art-Net.
pub const ARTNET_PORT: u16 = 6454;

/// Art-Net timecode packet (OpTimeCode 0x9700) → position.
pub fn artnet_timecode(packet: &[u8]) -> Option<Timecode> {
    if packet.len() < 19 || &packet[..8] != b"Art-Net\0" {
        return None;
    }
    if u16::from_le_bytes([packet[8], packet[9]]) != 0x9700 {
        return None;
    }
    Some(Timecode {
        frames: packet[14],
        seconds: packet[15],
        minutes: packet[16],
        hours: packet[17],
        rate: FrameRate::from_code(packet[18]),
    })
}

/// Position of the clock at a moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ClockState {
    /// Position in ms.
    pub ms: u64,
    /// The source is running (the position advances); otherwise it stands
    /// still (paused deck).
    pub running: bool,
}

/// Last received position of the external clock. Between messages it
/// runs on by itself (“freewheel”); after `dropout` without messages the
/// signal counts as lost.
#[derive(Clone, Debug, Default)]
pub struct Clock {
    last: Option<(Timecode, Instant)>,
    /// The last two messages carried the same position (the source holds).
    still: bool,
    /// Where the position came from (e.g. “MTC”, “Art-Net”).
    pub source: &'static str,
}

/// Messages may stop for this long before the signal counts as lost.
pub const DROPOUT: Duration = Duration::from_millis(300);

impl Clock {
    pub fn receive(&mut self, tc: Timecode, source: &'static str, now: Instant) {
        self.still = self.last.is_some_and(|(prev, _)| prev == tc);
        // a holding source still keeps the time of its first message
        if !(self.still && self.source == source) {
            self.last = Some((tc, now));
        } else if let Some((_, at)) = &mut self.last {
            // same position again: keep it alive without advancing
            if now.duration_since(*at) > DROPOUT / 2 {
                *at = now - DROPOUT / 2;
            }
        }
        self.source = source;
    }

    /// Current position (`None` = no signal).
    pub fn state(&self, now: Instant) -> Option<ClockState> {
        let (tc, at) = self.last?;
        let age = now.saturating_duration_since(at);
        if age > DROPOUT {
            return None;
        }
        let ms = if self.still {
            tc.to_ms()
        } else {
            tc.to_ms() + age.as_millis() as u64
        };
        Some(ClockState {
            ms,
            running: !self.still,
        })
    }

    /// Last received label.
    pub fn last(&self) -> Option<Timecode> {
        self.last.map(|(tc, _)| tc)
    }
}

/// Larger deviations between scene and clock are corrected with a jump.
pub const CHASE_TOLERANCE_MS: f64 = 80.0;

/// Moves SUPER SCENES with a timecode start ([`crate::SceneSettings::timecode_start`])
/// along with the clock: start when the position enters their range, follow
/// it (jumps included), hold while the source holds or the signal is lost,
/// stop when the position leaves the range.
#[derive(Clone, Debug, Default)]
pub struct Chase {
    /// Scenes whose range contains the position.
    inside: HashSet<SceneId>,
    /// Scenes the clock currently drives (stopping one by hand ends that
    /// until its range is entered again).
    driven: HashSet<SceneId>,
}

impl Chase {
    /// Scenes currently driven by the clock.
    pub fn driven(&self) -> impl Iterator<Item = SceneId> + '_ {
        self.driven.iter().copied()
    }

    /// Let go of all scenes (timecode switched off); they keep running.
    pub fn reset(&mut self, e: &mut Engine) {
        for id in self.driven.drain() {
            e.set_paused(id, false);
        }
        self.inside.clear();
    }

    pub fn apply(&mut self, e: &mut Engine, clock: Option<ClockState>) {
        let targets: Vec<(SceneId, u64, u64)> = e
            .show()
            .scenes
            .iter()
            .filter_map(|s| {
                let start = u64::from(s.settings.timecode_start?);
                let len = s.timeline()?.length_ms();
                (len > 0).then_some((s.id, start, len))
            })
            .collect();
        self.inside.retain(|id| targets.iter().any(|t| t.0 == *id));
        self.driven.retain(|id| targets.iter().any(|t| t.0 == *id));
        for (id, start, len) in targets {
            let local = clock.and_then(|c| {
                (c.ms >= start && c.ms < start + len).then(|| (c.ms - start, c.running))
            });
            let Some((pos, running)) = local else {
                self.inside.remove(&id);
                if self.driven.contains(&id) {
                    if clock.is_none() {
                        // signal lost: hold where it is
                        e.set_paused(id, true);
                    } else {
                        e.release(id);
                        self.driven.remove(&id);
                    }
                }
                continue;
            };
            if self.inside.insert(id) {
                if !e.is_active(id) {
                    e.activate(id);
                    e.seek_timeline(id, pos as f64);
                }
                self.driven.insert(id);
            }
            if !self.driven.contains(&id) {
                continue;
            }
            if !e.is_active(id) {
                // stopped by hand
                self.driven.remove(&id);
                continue;
            }
            e.set_paused(id, !running);
            let now = e.timeline_time(id).unwrap_or(0.0);
            if (now - pos as f64).abs() > CHASE_TOLERANCE_MS {
                e.seek_timeline(id, pos as f64);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::timeline::ClipContent;
    use crate::{Show, Step};

    fn tc(h: u8, m: u8, s: u8, f: u8, rate: FrameRate) -> Timecode {
        Timecode {
            hours: h,
            minutes: m,
            seconds: s,
            frames: f,
            rate,
        }
    }

    #[test]
    fn timecode_to_ms() {
        assert_eq!(tc(0, 0, 1, 0, FrameRate::Fps25).to_ms(), 1000);
        assert_eq!(tc(1, 2, 3, 12, FrameRate::Fps25).to_ms(), 3_723_480);
        assert_eq!(tc(0, 0, 0, 12, FrameRate::Fps24).to_ms(), 500);
        // drop frame: 00:01:00;02 is frame 1800 → 60.06 s
        assert_eq!(tc(0, 1, 0, 2, FrameRate::Fps2997Drop).to_ms(), 60_060);
        // ten minutes are exactly 17982 frames
        assert_eq!(
            tc(0, 10, 0, 0, FrameRate::Fps2997Drop).to_ms(),
            17982 * 1001 / 30
        );
        assert_eq!(
            tc(1, 2, 3, 4, FrameRate::Fps2997Drop).to_string(),
            "01:02:03;04"
        );
    }

    #[test]
    fn mtc_quarter_frames() {
        // 01:02:03:04 at 25 fps
        let t = tc(1, 2, 3, 4, FrameRate::Fps25);
        let pieces = [
            t.frames & 0xf,
            t.frames >> 4,
            t.seconds & 0xf,
            t.seconds >> 4,
            t.minutes & 0xf,
            t.minutes >> 4,
            t.hours & 0xf,
            (t.hours >> 4) | (1 << 1),
        ];
        let mut d = MtcDecoder::default();
        let mut out = None;
        for (i, p) in pieces.iter().enumerate() {
            out = d.feed(&[0xf1, ((i as u8) << 4) | p]);
            if i < 7 {
                assert!(out.is_none());
            }
        }
        // two frames later than the encoded position
        assert_eq!(out, Some(tc(1, 2, 3, 6, FrameRate::Fps25)));
        // a full frame jumps directly
        let full = [0xf0, 0x7f, 0x7f, 0x01, 0x01, (3 << 5) | 2, 30, 0, 29, 0xf7];
        assert_eq!(d.feed(&full), Some(tc(2, 30, 0, 29, FrameRate::Fps30)));
        assert!(d.feed(&[0x90, 60, 100]).is_none());
    }

    #[test]
    fn frame_carry() {
        let t = add_frames(tc(0, 0, 59, 24, FrameRate::Fps25), 2);
        assert_eq!(t, tc(0, 1, 0, 1, FrameRate::Fps25));
        let d = add_frames(tc(0, 0, 59, 29, FrameRate::Fps2997Drop), 1);
        assert_eq!(d, tc(0, 1, 0, 2, FrameRate::Fps2997Drop));
    }

    #[test]
    fn artnet_packet() {
        let mut p = b"Art-Net\0".to_vec();
        p.extend_from_slice(&[0x00, 0x97, 0, 14, 0, 0, 10, 20, 30, 1, 1]);
        assert_eq!(
            artnet_timecode(&p),
            Some(tc(1, 30, 20, 10, FrameRate::Fps25))
        );
        p[8] = 0x00;
        p[9] = 0x50; // ArtDmx
        assert!(artnet_timecode(&p).is_none());
    }

    #[test]
    fn clock_freewheels_and_holds() {
        let t0 = Instant::now();
        let mut c = Clock::default();
        assert!(c.state(t0).is_none());
        c.receive(tc(0, 0, 10, 0, FrameRate::Fps25), "MTC", t0);
        let s = c.state(t0 + Duration::from_millis(100)).unwrap();
        assert_eq!((s.ms, s.running), (10_100, true));
        assert!(c.state(t0 + Duration::from_millis(400)).is_none());
        // the same position again: the source holds
        c.receive(tc(0, 0, 10, 0, FrameRate::Fps25), "MTC", t0);
        let s = c.state(t0 + Duration::from_millis(100)).unwrap();
        assert_eq!((s.ms, s.running), (10_000, false));
    }

    fn show_with_timeline(start: u32) -> (Engine, SceneId) {
        let mut show = Show::new("Test", 1);
        let inner = show.add_scene("A", None, vec![Step::new(Vec::new())]);
        let id = show.add_scene("Song", None, vec![Step::new(Vec::new())]);
        let sc = show.scene_mut(id).unwrap();
        sc.add_effect(crate::show::EffectKind::SuperScene);
        sc.timeline_mut()
            .unwrap()
            .add_clip(0, ClipContent::Scene(inner), 0, 60_000);
        sc.sync_timeline_length();
        sc.settings.timecode_start = Some(start);
        (Engine::new(show), id)
    }

    #[test]
    fn chase_starts_follows_and_stops() {
        let (mut e, id) = show_with_timeline(3_600_000);
        let mut chase = Chase::default();
        let at = |ms| Some(ClockState { ms, running: true });
        chase.apply(&mut e, at(10_000));
        assert!(!e.is_active(id));
        chase.apply(&mut e, at(3_610_000));
        assert!(e.is_active(id));
        assert_eq!(e.timeline_time(id), Some(10_000.0));
        // jump within the song
        chase.apply(&mut e, at(3_630_000));
        assert_eq!(e.timeline_time(id), Some(30_000.0));
        // signal lost: hold
        chase.apply(&mut e, None);
        assert!(e.is_active(id) && !e.timeline_running(id));
        chase.apply(&mut e, at(3_631_000));
        assert!(e.timeline_running(id));
        // stopped by hand: not restarted while inside
        e.release(id);
        chase.apply(&mut e, at(3_632_000));
        assert!(!e.is_active(id));
        // past the end: released
        chase.apply(&mut e, at(3_700_000));
        chase.apply(&mut e, at(3_601_000));
        assert!(e.is_active(id));
        chase.apply(&mut e, at(3_700_000));
        assert!(!e.is_active(id));
    }
}
