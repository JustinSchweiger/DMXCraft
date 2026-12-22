//! Value ranges of wheels (color, gobo) as controls: positions become
//! buttons, sections with a course (rotation, shake, rainbow) become faders.

use crate::fixture::{ChannelDef, ChannelRange, RangeEffect};
use crate::look::nearest_slot;

/// How a value range is operated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RangeUse {
    /// One position (color, gobo, open): every value does the same.
    Slot,
    /// The value within the range matters (rotation speed, shake, index).
    Sweep,
    /// Does nothing.
    Unused,
}

/// Ranges narrower than this are always a position.
const MIN_SWEEP: u8 = 4;
/// “Rainbow” is also the name of multicolored slots: only a wide range is
/// the effect.
const MIN_RAINBOW: u8 = 10;

impl ChannelRange {
    /// Value for a position: the middle, away from the neighboring ranges.
    pub fn middle(&self) -> u8 {
        self.from + (self.to - self.from) / 2
    }

    /// Button or fader? The fixture files give no uniform answer, so the
    /// label decides (“Wheel Rotation”, “Gobo 3 shake slow to fast”).
    pub fn usage(&self) -> RangeUse {
        let l = self.label.to_lowercase();
        let any = |list: &[&str]| list.iter().any(|x| l.contains(x));
        let words: Vec<&str> = l
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| !w.is_empty())
            .collect();
        let word = |w: &str| words.contains(&w);
        if self.effect == RangeEffect::Other
            && any(&[
                "no function",
                "nofunction",
                "not used",
                "unused",
                "reserved",
            ])
        {
            return RangeUse::Unused;
        }
        let width = (self.to - self.from).saturating_add(1);
        if width < MIN_SWEEP {
            return RangeUse::Slot;
        }
        let course = word("slow") && word("fast") || any(&["speed", "dim to bright"]);
        // “Stop”, “No rotation”
        if !course && (word("stop") || words.first() == Some(&"no")) {
            return RangeUse::Slot;
        }
        let shakes = any(&["shake", "shaking"]);
        let turns = any(&["rotation", "rotate", "spin", "scroll", "indexing", "indexed"])
            || word("cw")
            || word("ccw")
            // “Rotating gobo 2” is a position on the wheel of rotating gobos
            || (word("rotating") && !l.contains("gobo"))
            || (l.contains("rainbow") && width >= MIN_RAINBOW);
        let sweep = match self.effect {
            RangeEffect::Strobe { .. } => true,
            RangeEffect::Color { .. } | RangeEffect::Gobo { .. } => course || shakes,
            RangeEffect::Other => course || shakes || turns,
            RangeEffect::Open | RangeEffect::Closed | RangeEffect::WheelOpen => false,
        };
        if sweep {
            RangeUse::Sweep
        } else {
            RangeUse::Slot
        }
    }
}

/// The range of another channel that does the same as `old` (after replacing
/// a fixture); `None` = there is none.
pub fn matching_range<'a>(old: &ChannelRange, new: &'a ChannelDef) -> Option<&'a ChannelRange> {
    if let Some(r) = new.ranges.iter().find(|r| *r == old) {
        return Some(r);
    }
    let usage = old.usage();
    let same = || new.ranges.iter().filter(|r| r.usage() == usage);
    if !old.label.is_empty() {
        if let Some(r) = same().find(|r| r.label.eq_ignore_ascii_case(&old.label)) {
            return Some(r);
        }
    }
    if usage != RangeUse::Slot {
        return None;
    }
    let open = |r: &&ChannelRange| matches!(r.effect, RangeEffect::Open | RangeEffect::WheelOpen);
    match old.effect {
        RangeEffect::Color { rgb } => {
            nearest_slot(new, rgb.map(|c| f32::from(c) / 255.0)).and_then(|v| new.range_at(v))
        }
        RangeEffect::Gobo { .. } => same().find(|r| r.effect == old.effect),
        RangeEffect::Open | RangeEffect::WheelOpen => same().find(open),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ChannelKind;

    fn usage(width: u8, label: &str, effect: RangeEffect) -> RangeUse {
        ChannelRange::new(10, 10 + width - 1, effect)
            .label(label)
            .usage()
    }

    #[test]
    fn positions_and_sections_are_told_apart() {
        use RangeEffect as E;
        use RangeUse::{Slot, Sweep, Unused};
        let red = E::Color { rgb: [255, 0, 0] };
        let gobo = E::Gobo { slot: 2 };
        for (width, label, effect, want) in [
            (8, "Red", red, Slot),
            (40, "Red", red, Slot),
            (8, "", E::WheelOpen, Slot),
            (10, "Gobo 2", gobo, Slot),
            (10, "Rotating gobo 2", gobo, Slot),
            (10, "Rotating Gobo 2", E::Other, Slot),
            (10, "Gobo 2 shake slow to fast", gobo, Sweep),
            (10, "Shaking Gobo 6", gobo, Sweep),
            (60, "Wheel Rotation", E::Other, Sweep),
            (60, "CCW rotation fast to slow", E::Other, Sweep),
            (60, "Scroll CW", E::Other, Sweep),
            (
                64,
                "Forwards rainbow effect from fast to slow",
                E::Other,
                Sweep,
            ),
            (6, "Rainbow", E::Other, Slot),
            (2, "Rotation", E::Other, Slot),
            (6, "Stop", E::Other, Slot),
            (6, "No rotation", E::Other, Slot),
            (20, "No function", E::Other, Unused),
            (20, "Reserved", E::Other, Unused),
        ] {
            assert_eq!(usage(width, label, effect), want, "{label} ({width})");
        }
    }

    #[test]
    fn whole_channel_range_does_not_overflow() {
        let r = ChannelRange::new(0, 255, RangeEffect::Other).label("Wheel Rotation");
        assert_eq!(r.usage(), RangeUse::Sweep);
        assert_eq!(r.middle(), 127);
    }

    #[test]
    fn finds_the_same_position_on_another_wheel() {
        use RangeEffect as E;
        let mut new = ChannelDef::new("Wheel", ChannelKind::ColorWheel);
        new.ranges = vec![
            ChannelRange::new(0, 9, E::Open),
            ChannelRange::new(10, 19, E::Color { rgb: [0, 0, 255] }).label("Congo"),
            ChannelRange::new(20, 29, E::Color { rgb: [250, 10, 0] }).label("Fire"),
            ChannelRange::new(128, 255, E::Other).label("Wheel rotation"),
        ];
        let from = |r: ChannelRange| matching_range(&r, &new).map(|r| r.from);
        let red = E::Color { rgb: [255, 0, 0] };
        assert_eq!(from(ChannelRange::new(50, 60, red).label("Red")), Some(20));
        assert_eq!(from(ChannelRange::new(0, 5, E::WheelOpen)), Some(0));
        assert_eq!(
            from(ChannelRange::new(200, 255, E::Other).label("Wheel Rotation")),
            Some(128)
        );
        assert_eq!(from(ChannelRange::new(3, 9, E::Gobo { slot: 1 })), None);
    }
}
