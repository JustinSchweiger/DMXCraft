//! Playing slower or faster like a turntable (the pitch changes too).
//!
//! rodio's own speed control counts the position in played time instead of
//! time in the file and scales every jump by the speed. A player that has to
//! follow a timeline then keeps jumping to the wrong place. [`Varispeed`]
//! resamples by itself: position and jumps are always times in the file, and
//! the speed can change at any moment without a click.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

use rodio::source::SeekError;
use rodio::Source;

/// Speed and position, shared with the audio thread.
#[derive(Debug)]
pub struct Control {
    /// `f32` bits of the speed.
    speed: AtomicU32,
    /// Position in the file in µs.
    pos: AtomicU64,
}

impl Control {
    pub fn set_speed(&self, v: f32) {
        self.speed.store(v.to_bits(), Ordering::Relaxed);
    }

    pub fn pos(&self) -> Duration {
        Duration::from_micros(self.pos.load(Ordering::Relaxed))
    }
}

pub struct Varispeed<S> {
    src: S,
    channels: usize,
    rate: u32,
    ctl: Arc<Control>,
    /// Four neighboring frames, one after the other; the output lies between
    /// the second and the third.
    frames: Vec<f32>,
    /// Share of the way from the second to the third frame.
    frac: f64,
    /// Next channel of the current output frame.
    channel: usize,
    /// Position of the second frame since `base`, in frames.
    index: u64,
    base: Duration,
    /// Frames after the end of the source (the last ones still sound).
    after_end: usize,
    primed: bool,
}

impl<S: Source> Varispeed<S> {
    /// `start`: where in the file `src` begins (skipped part).
    pub fn new(src: S, start: Duration) -> (Self, Arc<Control>) {
        let ctl = Arc::new(Control {
            speed: AtomicU32::new(1.0f32.to_bits()),
            pos: AtomicU64::new(start.as_micros() as u64),
        });
        let channels = usize::from(src.channels()).max(1);
        let s = Self {
            channels,
            rate: src.sample_rate().max(1),
            src,
            ctl: ctl.clone(),
            frames: vec![0.0; channels * 4],
            frac: 0.0,
            channel: 0,
            index: 0,
            base: start,
            after_end: 0,
            primed: false,
        };
        (s, ctl)
    }

    /// Move on by one frame of the source.
    fn advance(&mut self) {
        self.frames.copy_within(self.channels.., 0);
        let new = self.channels * 3;
        for c in 0..self.channels {
            let v = if self.after_end > 0 {
                None
            } else {
                self.src.next()
            };
            match v {
                Some(v) => self.frames[new + c] = v,
                None => {
                    self.frames[new + c] = 0.0;
                    if c == 0 {
                        self.after_end += 1;
                    }
                }
            }
        }
    }

    /// Fill the frames at the start and after a jump.
    fn prime(&mut self) {
        self.frames.fill(0.0);
        self.after_end = 0;
        for _ in 0..3 {
            self.advance();
        }
        // nothing before the first frame: repeat it
        self.frames.copy_within(self.channels..self.channels * 2, 0);
        self.frac = 0.0;
        self.primed = true;
    }

    fn step(&mut self) {
        let speed = f32::from_bits(self.ctl.speed.load(Ordering::Relaxed));
        self.frac += f64::from(speed.clamp(0.01, 16.0));
        while self.frac >= 1.0 {
            self.frac -= 1.0;
            self.index += 1;
            self.advance();
        }
        let pos = self.base.as_secs_f64() + (self.index as f64 + self.frac) / f64::from(self.rate);
        self.ctl.pos.store((pos * 1e6) as u64, Ordering::Relaxed);
    }
}

impl<S: Source> Iterator for Varispeed<S> {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if !self.primed {
            self.prime();
        }
        // the third-last frame was silence already
        if self.after_end >= 3 {
            return None;
        }
        let at = |k: usize| self.frames[k * self.channels + self.channel];
        let v = if self.frac == 0.0 {
            at(1)
        } else {
            cubic([at(0), at(1), at(2), at(3)], self.frac as f32)
        };
        self.channel += 1;
        if self.channel == self.channels {
            self.channel = 0;
            self.step();
        }
        Some(v)
    }
}

/// Smooth curve through the two middle values (Hermite).
fn cubic([a, b, c, d]: [f32; 4], t: f32) -> f32 {
    let k1 = 0.5 * (c - a);
    let k2 = a - 2.5 * b + 2.0 * c - 0.5 * d;
    let k3 = 0.5 * (d - a) + 1.5 * (b - c);
    ((k3 * t + k2) * t + k1) * t + b
}

impl<S: Source> Source for Varispeed<S> {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> rodio::ChannelCount {
        self.channels as rodio::ChannelCount
    }

    fn sample_rate(&self) -> rodio::SampleRate {
        self.rate
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }

    /// `pos` is a time in the file, whatever the speed.
    fn try_seek(&mut self, pos: Duration) -> Result<(), SeekError> {
        self.src.try_seek(pos)?;
        self.base = pos;
        self.index = 0;
        self.channel = 0;
        self.primed = false;
        self.ctl
            .pos
            .store(pos.as_micros() as u64, Ordering::Relaxed);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rodio::buffer::SamplesBuffer;

    const HZ: u32 = 8000;

    /// Stereo: left the time in seconds, right its negative.
    fn ramp(seconds: u32) -> SamplesBuffer {
        let data: Vec<f32> = (0..HZ * seconds)
            .map(|i| i as f32 / HZ as f32)
            .flat_map(|t| [t, -t])
            .collect();
        SamplesBuffer::new(2, HZ, data)
    }

    #[test]
    fn normal_speed_changes_nothing() {
        let (v, _) = Varispeed::new(ramp(1), Duration::ZERO);
        assert!(v.eq(ramp(1)));
    }

    #[test]
    fn position_is_the_place_in_the_file_at_any_speed() {
        for speed in [0.7f32, 0.9, 1.0, 1.37, 2.0] {
            let (mut v, ctl) = Varispeed::new(ramp(20), Duration::ZERO);
            ctl.set_speed(speed);
            let mut last = [0.0; 2];
            // five seconds of output, frame by frame
            for _ in 0..HZ * 5 {
                last = [v.next().unwrap(), v.next().unwrap()];
            }
            let want = 5.0 * speed;
            assert!((last[0] - want).abs() < 0.01, "{speed}: {last:?}");
            assert_eq!(last[0], -last[1], "channels stay apart");
            assert!((ctl.pos().as_secs_f32() - want).abs() < 0.01);
            // a jump goes where it is told to
            v.try_seek(Duration::from_secs(12)).unwrap();
            assert_eq!(ctl.pos(), Duration::from_secs(12));
            assert!((v.next().unwrap() - 12.0).abs() < 0.01);
        }
    }

    #[test]
    fn changing_the_speed_makes_no_jump() {
        let (mut v, ctl) = Varispeed::new(ramp(10), Duration::ZERO);
        let mut before = 0.0;
        for i in 0..HZ * 4 {
            // like a hand on the speed knob
            ctl.set_speed(1.0 + 0.4 * (i as f32 / 900.0).sin());
            let (l, _) = (v.next().unwrap(), v.next().unwrap());
            let step = l - before;
            assert!((0.0..2.0 / HZ as f32).contains(&step), "{step} at {i}");
            before = l;
        }
    }

    #[test]
    fn a_tone_stays_a_clean_tone() {
        // 440 Hz at 90 %: a sine of 396 Hz, without crackle
        let sine = |hz: f32, i: u32| (std::f32::consts::TAU * hz * i as f32 / 44_100.0).sin();
        let data: Vec<f32> = (0..44_100).map(|i| sine(440.0, i)).collect();
        let (v, ctl) = Varispeed::new(SamplesBuffer::new(1, 44_100, data), Duration::ZERO);
        ctl.set_speed(0.9);
        let worst = v
            .take(40_000)
            .enumerate()
            .map(|(i, s)| (s - sine(396.0, i as u32)).abs())
            .fold(0.0, f32::max);
        assert!(worst < 0.01, "{worst}");
    }

    #[test]
    fn ends_and_starts_later() {
        let (v, ctl) = Varispeed::new(ramp(2), Duration::from_secs(30));
        assert_eq!(ctl.pos(), Duration::from_secs(30));
        ctl.set_speed(0.5);
        let n = v.count() as u32 / 2;
        assert!(n.abs_diff(HZ * 4) < 8, "{n}");
        assert!((ctl.pos().as_secs_f32() - 32.0).abs() < 0.01);
    }
}
