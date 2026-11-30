//! Randomness in the engine: “Jump to” with one scene picked at random and
//! the random step order of a scene.
//!
//! The core has no I/O, so the engine carries its own small generator: the
//! same seed always gives the same sequence (tests), the app seeds it from
//! the clock at start ([`Engine::seed_random`]).

use super::{Engine, PlayingScene};
use crate::fasthash::FastMap as HashMap;
use crate::show::SceneId;

/// xorshift64* – small and good enough to pick scenes and steps.
#[derive(Clone, Debug)]
pub(super) struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Self {
        // spread the seed (splitmix64 step); the state must never be 0
        let mut x = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        Self((x ^ (x >> 31)).max(1))
    }

    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Index below `n` (0 for `n == 0`).
    fn below(&mut self, n: usize) -> usize {
        (((self.next() >> 32) * n as u64) >> 32) as usize
    }

    /// The numbers `0..len` in random order.
    fn shuffled(&mut self, len: usize) -> Vec<usize> {
        let mut order: Vec<usize> = (0..len).collect();
        for i in (1..len).rev() {
            order.swap(i, self.below(i + 1));
        }
        order
    }
}

/// Random state of the engine.
#[derive(Clone, Debug)]
pub(super) struct Random {
    rng: Rng,
    /// Last scene picked by “Jump to: random”, per scene that jumped – it is
    /// not picked again right away.
    last_jump: HashMap<SceneId, SceneId>,
}

impl Default for Random {
    fn default() -> Self {
        Self {
            rng: Rng::new(0),
            last_jump: HashMap::default(),
        }
    }
}

impl Random {
    /// Forget the picks (after loading another show); the generator runs on.
    pub(super) fn forget(&mut self) {
        self.last_jump.clear();
    }
}

/// Random step order of a running scene: the steps of the current cycle in
/// the order they are played.
#[derive(Clone, Debug)]
pub(super) struct Shuffle {
    order: Vec<usize>,
    /// Position of the current step in `order`.
    pos: usize,
    /// Step played before the current one (the crossfade starts there).
    prev: Option<usize>,
}

impl Shuffle {
    /// Order for a scene with `len` steps that starts now.
    pub(super) fn start(random: &mut Random, len: usize) -> Self {
        Self {
            order: random.rng.shuffled(len),
            pos: 0,
            prev: None,
        }
    }

    /// Order around a step that is already playing: `current` stays, the
    /// other steps follow shuffled.
    fn around(random: &mut Random, len: usize, current: usize, prev: Option<usize>) -> Self {
        let mut order = random.rng.shuffled(len);
        if let Some(at) = order.iter().position(|&s| s == current) {
            order.swap(0, at);
        }
        Self {
            order,
            pos: 0,
            prev,
        }
    }

    /// Does the order (still) belong to a scene with `len` steps?
    pub(super) fn fits(&self, len: usize) -> bool {
        self.order.len() == len && self.pos < len
    }

    pub(super) fn current(&self) -> usize {
        self.order.get(self.pos).copied().unwrap_or(0)
    }

    /// Step the current one fades in from.
    pub(super) fn prev(&self) -> Option<usize> {
        self.prev
    }

    /// All steps of the cycle in playing order.
    pub(super) fn order(&self) -> &[usize] {
        &self.order
    }

    /// Steps of this cycle that are already through.
    pub(super) fn played(&self) -> &[usize] {
        &self.order[..self.pos.min(self.order.len())]
    }

    /// Are steps of this cycle left after the current one?
    pub(super) fn has_next(&self) -> bool {
        self.pos + 1 < self.order.len()
    }

    /// Go to the next step of the cycle.
    pub(super) fn advance(&mut self) -> usize {
        self.prev = Some(self.current());
        self.pos += 1;
        self.current()
    }

    /// Start the next cycle: shuffled anew, and it does not begin with the
    /// step that just ended the last one.
    pub(super) fn next_cycle(&mut self, random: &mut Random) -> usize {
        let last = self.current();
        let len = self.order.len();
        self.order = random.rng.shuffled(len);
        if len > 1 && self.order[0] == last {
            self.order.swap(0, 1 + random.rng.below(len - 1));
        }
        self.pos = 0;
        self.prev = Some(last);
        self.current()
    }

    /// Jump to the step at position `pos` of the cycle (seek).
    pub(super) fn seek(&mut self, pos: usize) -> usize {
        self.pos = pos.min(self.order.len().saturating_sub(1));
        self.prev = self.pos.checked_sub(1).map(|i| self.order[i]);
        self.current()
    }

    /// Step forwards (into the next cycle if needed) or backwards within the
    /// cycle.
    pub(super) fn jump(&mut self, random: &mut Random, delta: i32) -> usize {
        let len = self.order.len();
        let from = self.current();
        if delta >= 0 {
            for _ in 0..(delta as usize).min(len) {
                if self.has_next() {
                    self.advance();
                } else {
                    self.next_cycle(random);
                }
            }
        } else if len > 0 {
            let back = delta.unsigned_abs() as usize % len;
            self.pos = (self.pos + len - back) % len;
        }
        self.prev = Some(from);
        self.current()
    }
}

impl PlayingScene {
    /// Keep the random step order in line with the scene: none without the
    /// option, a fresh one when the option was switched on while playing or
    /// the steps changed – the current step keeps playing.
    pub(super) fn sync_shuffle(
        &mut self,
        random: &mut Random,
        on: bool,
        reverse: bool,
        len: usize,
    ) {
        if !on {
            self.shuffle = None;
            return;
        }
        if self
            .shuffle
            .as_ref()
            .is_some_and(|s| s.fits(len) && s.current() == self.step)
        {
            return;
        }
        let prev = match self.shuffle.take() {
            Some(s) => s.prev,
            None if self.first_entry => None,
            None if reverse => Some((self.step + 1) % len),
            None => Some((self.step + len - 1) % len),
        };
        self.shuffle = Some(Shuffle::around(random, len, self.step, prev));
    }
}

impl Engine {
    /// Seed for the random picks (“Jump to: random”, random step order).
    /// Without it every program start gives the same sequence.
    pub fn seed_random(&mut self, seed: u64) {
        self.random.rng = Rng::new(seed);
    }

    /// One scene picked at random for “Jump to” of scene `id`: one of
    /// `targets`, without a selection another visible scene of the same
    /// bank. With several candidates the one picked last time is left out.
    pub(super) fn pick_jump(&mut self, id: SceneId, targets: &[SceneId]) -> Option<SceneId> {
        let show = &self.show;
        let own = show.scene(id)?;
        // scenes deleted since they were selected do not count
        let listed: Vec<_> = targets.iter().filter_map(|t| show.scene(*t)).collect();
        let mut pool: Vec<SceneId> = if listed.is_empty() {
            let bank = own.zone?;
            show.scenes
                .iter()
                .filter(|s| s.zone == Some(bank) && !s.hidden)
                .filter(|s| s.id != id && !s.steps.is_empty())
                .map(|s| s.id)
                .collect()
        } else {
            listed
                .into_iter()
                .filter(|s| s.id != id && !s.steps.is_empty())
                .map(|s| s.id)
                .collect()
        };
        pool.sort_unstable();
        pool.dedup();
        if pool.len() > 1 {
            if let Some(last) = self.random.last_jump.get(&id) {
                pool.retain(|s| s != last);
            }
        }
        let pick = *pool.get(self.random.rng.below(pool.len()))?;
        self.random.last_jump.insert(id, pick);
        Some(pick)
    }
}
