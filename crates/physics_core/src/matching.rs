//! The matching lamp: chapter 1.2's side-machine (see "Side-machines" in the game design, and the
//! curriculum).
//!
//! Two small lamps side by side. One burns at a brightness the machine sets; the other is fed through
//! four sockets in the ground, each of which takes one block of stone from a pile of twelve, three each
//! of four kinds. How well each kind carries is drawn per save, and so is the one socket that isn't on
//! the lamp's path at all. The lamps match when the three sockets on the path add up to what the machine
//! has set, and nothing is ever said about how far off they were.

use crate::puzzle::Rng;
use serde::{Deserialize, Serialize};

pub const SOCKETS: usize = 4;
/// Blocks of each kind in the pile.
pub const OF_EACH: u32 = 3;
/// The brightnesses the machine sets, one after another.
pub const CASES: usize = 3;
/// How strongly the four kinds resist, in the machine's own units, before a save shuffles them.
const RESISTS: [u32; 4] = [1, 2, 4, 7];
/// The largest share of all the ways to fill the sockets that may match the last brightness.
pub const MOST_MATCHING: f64 = 0.10;

/// The four kinds of stone, told apart by their bands.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Stone {
    Rust,
    Violet,
    Pale,
    Black,
}

impl Stone {
    pub const ALL: [Stone; 4] = [Stone::Rust, Stone::Violet, Stone::Pale, Stone::Black];

    pub fn name(self) -> &'static str {
        match self {
            Stone::Rust => "rust-banded",
            Stone::Violet => "violet-banded",
            Stone::Pale => "pale-banded",
            Stone::Black => "black-banded",
        }
    }
}

/// What stands in the sockets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Filling(pub [Option<Stone>; SOCKETS]);

impl Filling {
    /// From the save's list: 0 for an empty socket, or a stone's number from 1. More of a kind than the
    /// pile holds are left out.
    pub fn from_saved(saved: &[u32]) -> Self {
        let mut filling = Filling::default();
        for (socket, &n) in saved.iter().take(SOCKETS).enumerate() {
            if let Some(stone) = (n as usize).checked_sub(1).and_then(|k| Stone::ALL.get(k)).copied()
                && filling.left(stone) > 0
            {
                filling.0[socket] = Some(stone);
            }
        }
        filling
    }

    pub fn to_saved(self) -> Vec<u32> {
        self.0.iter().map(|s| s.map_or(0, |s| s as u32 + 1)).collect()
    }

    /// Blocks of a kind left in the pile.
    pub fn left(&self, stone: Stone) -> u32 {
        OF_EACH - self.0.iter().filter(|s| **s == Some(stone)).count() as u32
    }

    pub fn full(&self) -> bool {
        self.0.iter().all(Option::is_some)
    }
}

/// What the second lamp did when its path was closed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Glow {
    Matched,
    Brighter,
    Dimmer,
}

impl Glow {
    /// The console's line for it. Which way, never how far.
    pub fn line(self) -> &'static str {
        match self {
            Glow::Matched => "The two lamps match.",
            Glow::Brighter => "Our lamp burned brighter than the other.",
            Glow::Dimmer => "Our lamp burned dimmer than the other.",
        }
    }
}

/// A save's matching lamp: which kind resists how strongly, the socket off the path, and the three
/// brightnesses, as the total resistance on the path that matches each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lamp {
    resists: [u32; 4],
    idle: usize,
    targets: [u32; CASES],
}

/// Every way to fill all four sockets from the pile.
fn every_filling() -> Vec<Filling> {
    (0..256usize)
        .map(|code| Filling(std::array::from_fn(|i| Some(Stone::ALL[code >> (2 * i) & 3]))))
        .filter(|f| Stone::ALL.iter().all(|s| f.0.iter().filter(|x| **x == Some(*s)).count() as u32 <= OF_EACH))
        .collect()
}

impl Lamp {
    /// Drawn from its own stream of numbers, so no layout changes with it.
    pub fn generate(seed: u64) -> Self {
        let mut rng = Rng::new(seed ^ 0x3A7C_4146_0000_0002);
        let mut resists = RESISTS;
        for i in (1..resists.len()).rev() {
            resists.swap(i, rng.int(0, i as u32) as usize);
        }
        let idle = rng.int(0, SOCKETS as u32 - 1) as usize;
        let all = every_filling();
        loop {
            let targets = [rng.int(3, 5), rng.int(6, 9), rng.int(11, 16)];
            let lamp = Lamp { resists, idle, targets };
            if lamp.is_fair(&all) {
                return lamp;
            }
        }
    }

    /// Whether every brightness can be matched, few fillings match the last one, and none of those is a
    /// single block away from a match of the one before.
    fn is_fair(&self, all: &[Filling]) -> bool {
        let matches = |case: usize| all.iter().filter(|f| self.on_path(f) == self.targets[case]).collect::<Vec<_>>();
        let (first, second, last) = (matches(0), matches(1), matches(2));
        !first.is_empty()
            && !second.is_empty()
            && !last.is_empty()
            && last.len() as f64 <= MOST_MATCHING * all.len() as f64
            && !second.iter().any(|a| last.iter().any(|b| a.0.iter().zip(&b.0).filter(|(x, y)| x != y).count() <= 1))
    }

    /// The total on the lamp's path.
    fn on_path(&self, filling: &Filling) -> u32 {
        filling.0.iter().enumerate().filter(|(i, _)| *i != self.idle).filter_map(|(_, s)| *s).map(|s| self.resists[s as usize]).sum()
    }

    fn target(&self, held: u32) -> u32 {
        self.targets[(held as usize).min(CASES - 1)]
    }

    /// Close the path with `held` brightnesses already matched. `None` while a socket is empty, which
    /// leaves the path open.
    pub fn close(&self, held: u32, filling: &Filling) -> Option<Glow> {
        if !filling.full() {
            return None;
        }
        // More resistance in the way, less light.
        Some(match self.on_path(filling).cmp(&self.target(held)) {
            std::cmp::Ordering::Equal => Glow::Matched,
            std::cmp::Ordering::Less => Glow::Brighter,
            std::cmp::Ordering::Greater => Glow::Dimmer,
        })
    }

    /// How brightly the machine's own lamp burns for a case, 0 to 1.
    pub fn set_brightness(&self, held: u32) -> f64 {
        brightness(self.target(held))
    }

    /// How brightly the player's lamp burns with the path closed. Dark while a socket is empty.
    pub fn brightness(&self, filling: &Filling) -> f64 {
        if filling.full() { brightness(self.on_path(filling)) } else { 0.0 }
    }

    /// A filling that matches a case, for tests and scripts.
    pub fn answer(&self, held: u32) -> Filling {
        *every_filling().iter().find(|f| self.on_path(f) == self.target(held)).expect("every case has an answer")
    }
}

/// The lamp's own resistance is worth three of the units.
fn brightness(on_path: u32) -> f64 {
    (6.0 / (3.0 + on_path as f64)).powi(2).min(1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEEDS: u64 = 500;

    #[test]
    fn every_save_has_a_fair_lamp() {
        let all = every_filling();
        assert_eq!(all.len(), 252);
        for seed in 0..SEEDS {
            let lamp = Lamp::generate(seed);
            assert_eq!(lamp, Lamp::generate(seed));
            assert!(lamp.is_fair(&all), "seed {seed}");
            let mut kinds = lamp.resists;
            kinds.sort();
            assert_eq!(kinds, RESISTS);
            for held in 0..CASES as u32 {
                assert_eq!(lamp.close(held, &lamp.answer(held)), Some(Glow::Matched), "seed {seed}");
            }
            assert!(lamp.set_brightness(0) > lamp.set_brightness(1) && lamp.set_brightness(1) > lamp.set_brightness(2));
        }
    }

    #[test]
    fn no_single_swap_leads_from_the_second_answer_to_the_last() {
        let all = every_filling();
        for seed in 0..SEEDS {
            let lamp = Lamp::generate(seed);
            for a in all.iter().filter(|f| lamp.close(1, f) == Some(Glow::Matched)) {
                for socket in 0..SOCKETS {
                    for stone in Stone::ALL {
                        let mut b = *a;
                        b.0[socket] = Some(stone);
                        assert_ne!(lamp.close(2, &b), Some(Glow::Matched), "seed {seed}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_idle_socket_makes_no_difference_and_the_others_do() {
        for seed in 0..SEEDS {
            let lamp = Lamp::generate(seed);
            let base = lamp.answer(1);
            for socket in 0..SOCKETS {
                let glows: Vec<f64> = Stone::ALL
                    .iter()
                    .map(|s| {
                        let mut f = base;
                        f.0[socket] = Some(*s);
                        lamp.brightness(&f)
                    })
                    .collect();
                assert_eq!(glows.iter().all(|g| *g == glows[0]), socket == lamp.idle, "seed {seed}, socket {socket}");
            }
        }
    }

    #[test]
    fn which_way_is_the_way_the_light_goes() {
        let lamp = Lamp::generate(9);
        for f in every_filling() {
            let (ours, theirs) = (lamp.brightness(&f), lamp.set_brightness(2));
            match lamp.close(2, &f).unwrap() {
                Glow::Brighter => assert!(ours > theirs),
                Glow::Dimmer => assert!(ours < theirs),
                Glow::Matched => assert_eq!(ours, theirs),
            }
        }
        assert_eq!(lamp.close(0, &Filling::default()), None, "an empty socket leaves the path open");
    }

    #[test]
    fn fillings_survive_the_save() {
        for f in every_filling() {
            assert_eq!(Filling::from_saved(&f.to_saved()), f);
        }
        assert_eq!(Filling::from_saved(&[]), Filling::default());
        // Four of one kind: the pile only has three.
        assert_eq!(Filling::from_saved(&[2, 2, 2, 2]).0[3], None);
        assert_eq!(Filling::from_saved(&[9, 1, 0, 0]).0, [None, Some(Stone::Rust), None, None]);
    }
}
