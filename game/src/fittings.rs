//! What chapter 1.2's machines are fitted with by hand: the ship's cable over the break, the pack and
//! the blocks of dark stone in the cradle, the copper bars and the fuse on the stand, and the banded
//! stones in the matching lamp's sockets.
//!
//! None of it is blocks of the world, so it all lives here instead of in `carry`: [`Fittings`] says where
//! everything is, [`move_for`] what `F` would do with it, and [`apply`] does it and keeps it in the save.
//! `carry` holds the item and asks this module first; `circuitry` shows every piece where
//! [`Fittings::pieces`] puts it. What is in a hand when the game stops goes back to its store.

use crate::carry::{Carry, HELD_AT, Item};
use crate::island::Sites;
use crate::state::Game;
use crate::voxel::VoxelWorld;
use bevy::prelude::*;
use physics_core::first_light::{COPPER_BARS, Cradle, FUSES, GAPS, MOST_RUNS, MOST_TRAY, Stand};
use physics_core::matching::{Filling, OF_EACH, SOCKETS, Stone};
use physics_core::puzzle::PuzzleKind;

/// The matching lamp's id in the chapter and the save.
pub const MATCHING_ID: &str = "1.2.s1";

/// The pack, as wide as the cradle's table.
pub const PACK_SIZE: Vec3 = Vec3::new(0.8, 0.5, 0.5);
/// A block of dark stone for the tray, and a banded one for a socket.
pub const DARK_SIZE: f32 = 0.8;
pub const STONE_SIZE: f32 = 0.5;

/// Where the hands reach: this far in front of the feet, and this far round that point.
const AHEAD: f32 = 1.1;
const REACH: f32 = 1.35;

/// What can be carried.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fitting {
    Pack,
    /// The end of a run of cable, still on its reel.
    Cable,
    Dark,
    Bar,
    /// One of the ship's fuses, by its place in `FUSES`.
    Fuse(usize),
    Stone(Stone),
}

impl Fitting {
    /// What the hints call it.
    pub fn name(self) -> String {
        match self {
            Fitting::Pack => "the pack".into(),
            Fitting::Cable => "cable".into(),
            Fitting::Dark => "dark stone".into(),
            Fitting::Bar => "copper bar".into(),
            Fitting::Fuse(i) => format!("{} A fuse", FUSES[i]),
            Fitting::Stone(stone) => format!("{} stone", stone.name()),
        }
    }
}

/// Where one goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Spot {
    FarPost,
    Cradle,
    Tray,
    /// A gap on the stand, by its place in `GAPS`.
    Gap(usize),
    Holder,
    Socket(usize),
}

/// What `F` does with them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// Take one from its store, or the pack from where it lies.
    Fetch(Fitting),
    /// Put it back in its store.
    Stow(Fitting),
    /// Put the pack down on the ground in this cell.
    PutDown(IVec3),
    Fix(Fitting, Spot),
    Unfix(Fitting, Spot),
}

/// Where everything is that isn't in a hand.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Fittings {
    /// Whether each machine's fittings can be moved: its puzzle is open and not yet passed.
    cable_open: bool,
    pack_open: bool,
    tray_open: bool,
    stand_open: bool,
    pub runs: u32,
    pub cradle: Cradle,
    pub stand: Stand,
    pub filling: Filling,
    /// The cell the pack was put down in; in the wreck otherwise, unless the cradle has it.
    pub pack_cell: Option<IVec3>,
}

impl Fittings {
    /// As the save has them, with the pack where it was put down.
    pub fn read(game: &Game, pack_cell: Option<IVec3>) -> Self {
        let puzzle = |kind: PuzzleKind| game.puzzle_of(kind);
        let open = |kind: PuzzleKind| game.unlocked(puzzle(kind));
        let passed = |kind: PuzzleKind| game.solved(puzzle(kind));
        let placed = |kind: PuzzleKind| game.placed(puzzle(kind));
        Fittings {
            cable_open: open(PuzzleKind::Break) && !passed(PuzzleKind::Break),
            pack_open: open(PuzzleKind::Cells) && !passed(PuzzleKind::Cells),
            tray_open: open(PuzzleKind::Cells),
            stand_open: open(PuzzleKind::Stand) && !passed(PuzzleKind::Stand),
            runs: placed(PuzzleKind::Break).min(MOST_RUNS),
            cradle: Cradle::from_saved(placed(PuzzleKind::Cells)),
            stand: Stand::from_saved(placed(PuzzleKind::Stand)),
            filling: Filling::from_saved(&game.save.side(MATCHING_ID).placed),
            pack_cell,
        }
    }

    /// Where the pack lies while nobody has it: the middle of its underside.
    pub fn pack_at(&self, sites: &Sites) -> Vec3 {
        match self.pack_cell {
            _ if self.cradle.pack => sites.branch.cradle,
            Some(cell) => cell.as_vec3() + Vec3::new(0.5, 0.0, 0.5),
            None => sites.branch.pack_home,
        }
    }

    /// How many of a thing are left in its store, with one in the hand counted out.
    fn stored(&self, fitting: Fitting, holding: Option<Fitting>) -> u32 {
        let held = (holding == Some(fitting)) as u32;
        let all = match fitting {
            Fitting::Pack => !self.cradle.pack as u32,
            Fitting::Cable => MOST_RUNS - self.runs,
            Fitting::Dark => MOST_TRAY - self.cradle.blocks,
            Fitting::Bar => COPPER_BARS - self.stand.bars.count_ones(),
            Fitting::Fuse(i) => (self.stand.fuse != Some(i)) as u32,
            Fitting::Stone(stone) => self.filling.left(stone),
        };
        all.saturating_sub(held)
    }
}

/// Where a store is, for the hand that reaches for it.
fn store(fitting: Fitting, fittings: &Fittings, sites: &Sites) -> Vec3 {
    let b = &sites.branch;
    match fitting {
        Fitting::Pack => fittings.pack_at(sites),
        Fitting::Cable => b.reel,
        Fitting::Dark => b.stack,
        Fitting::Bar => b.bars,
        Fitting::Fuse(i) => fuse_at(b.fuses, i),
        Fitting::Stone(stone) => b.matching.stacks[stone as usize],
    }
}

/// Where each fuse lies: in a row beside the stand, far enough apart to choose one.
fn fuse_at(row: Vec3, i: usize) -> Vec3 {
    row + Vec3::Z * (i as f32 * 0.9)
}

/// The point of a place that a hand reaches for.
pub fn spot_at(spot: Spot, fittings: &Fittings, sites: &Sites) -> Vec3 {
    let b = &sites.branch;
    match spot {
        Spot::FarPost => b.far_post,
        Spot::Cradle => b.cradle - Vec3::Y,
        Spot::Tray => b.tray[(fittings.cradle.blocks as usize).min(b.tray.len() - 1)],
        Spot::Gap(gap) => b.gap_middle(gap),
        Spot::Holder => b.holder,
        Spot::Socket(i) => b.matching.sockets[i],
    }
}

/// Every place a thing goes that has room for it.
fn spots_for(fitting: Fitting, f: &Fittings) -> Vec<Spot> {
    match fitting {
        Fitting::Pack => vec![Spot::Cradle],
        Fitting::Cable => vec![Spot::FarPost],
        Fitting::Dark if f.cradle.blocks < MOST_TRAY => vec![Spot::Tray],
        Fitting::Dark => Vec::new(),
        Fitting::Bar => (0..GAPS.len()).filter(|g| !f.stand.laid(*g)).map(Spot::Gap).collect(),
        Fitting::Fuse(_) => vec![Spot::Holder],
        Fitting::Stone(_) => (0..SOCKETS).filter(|i| f.filling.0[*i].is_none()).map(Spot::Socket).collect(),
    }
}

/// Everything that is in a place and can be taken out of it, with the point to reach for.
fn fixed(f: &Fittings, sites: &Sites) -> Vec<(Fitting, Spot, Vec3)> {
    let mut out = Vec::new();
    if f.cable_open && f.runs > 0 {
        out.push((Fitting::Cable, Spot::FarPost));
    }
    if f.pack_open && f.cradle.pack {
        out.push((Fitting::Pack, Spot::Cradle));
    }
    if f.stand_open {
        out.extend((0..GAPS.len()).filter(|g| f.stand.laid(*g)).map(|g| (Fitting::Bar, Spot::Gap(g))));
        out.extend(f.stand.fuse.map(|i| (Fitting::Fuse(i), Spot::Holder)));
    }
    out.extend(f.filling.0.iter().enumerate().filter_map(|(i, s)| s.map(|s| (Fitting::Stone(s), Spot::Socket(i)))));
    let mut out: Vec<_> = out.into_iter().map(|(fitting, spot)| (fitting, spot, spot_at(spot, f, sites))).collect();
    if f.tray_open && f.cradle.blocks > 0 {
        out.push((Fitting::Dark, Spot::Tray, sites.branch.tray[f.cradle.blocks as usize - 1]));
    }
    out
}

/// What can be taken from a store now.
fn fetchable(f: &Fittings) -> Vec<Fitting> {
    let mut out = Vec::new();
    if f.cable_open {
        out.push(Fitting::Cable);
    }
    if f.pack_open {
        out.push(Fitting::Pack);
    }
    if f.tray_open {
        out.push(Fitting::Dark);
    }
    if f.stand_open {
        out.push(Fitting::Bar);
        out.extend((0..FUSES.len()).map(Fitting::Fuse));
    }
    out.extend(Stone::ALL.map(Fitting::Stone));
    out.retain(|x| f.stored(*x, None) > 0);
    out
}

/// What `F` would do with these for an avatar at `feet` facing along `forward`, carrying `holding`:
/// whichever is nearest the hands.
pub fn move_for(world: &VoxelWorld, sites: &Sites, f: &Fittings, holding: Option<Fitting>, feet: Vec3, forward: Vec3) -> Option<Move> {
    let hands = feet + forward * AHEAD;
    let away = |at: Vec3| {
        let near = (at - hands).with_y(0.0).length();
        (near < REACH && (at.y - feet.y).abs() < 1.3).then_some(near)
    };
    let mut options: Vec<(f32, Move)> = Vec::new();
    match holding {
        None => {
            options.extend(fixed(f, sites).into_iter().filter_map(|(fitting, spot, at)| Some((away(at)?, Move::Unfix(fitting, spot)))));
            options.extend(fetchable(f).into_iter().filter_map(|fitting| Some((away(store(fitting, f, sites))?, Move::Fetch(fitting)))));
        }
        Some(fitting) => {
            options.extend(spots_for(fitting, f).into_iter().filter_map(|spot| Some((away(spot_at(spot, f, sites))?, Move::Fix(fitting, spot)))));
            if fitting != Fitting::Pack {
                options.extend(away(store(fitting, f, sites)).map(|d| (d, Move::Stow(fitting))));
            }
        }
    }
    let nearest = options.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, m)| m);
    if nearest.is_none() && holding == Some(Fitting::Pack) {
        return level_ground(world, feet, hands).map(Move::PutDown);
    }
    nearest
}

/// The cell in front of the feet where the pack could be put down: open, and on something solid.
fn level_ground(world: &VoxelWorld, feet: Vec3, hands: Vec3) -> Option<IVec3> {
    let level = (feet.y + 0.01).floor() as i32;
    [level, level + 1, level - 1]
        .into_iter()
        .map(|y| IVec3::new(hands.x.floor() as i32, y, hands.z.floor() as i32))
        .find(|cell| !world.is_solid(*cell) && world.is_solid(*cell - IVec3::Y) && cell.y as f32 > crate::island::SEA_LEVEL)
}

/// Why nothing can be done here with what is carried.
pub fn blocked(fitting: Fitting) -> &'static str {
    match fitting {
        Fitting::Pack => "Set it in the cradle, or put it down on level ground.",
        Fitting::Cable => "Walk it over the slip to the far post, or wind it back on the reel.",
        Fitting::Dark => "Set it in the cradle's tray, or put it back on its stack.",
        Fitting::Bar => "Lay it in a gap on the stand, or put it back by the others.",
        Fitting::Fuse(_) => "Put it in the holder on the stand, or back where it lay.",
        Fitting::Stone(_) => "Set it in an empty socket, or put it back on its pile.",
    }
}

/// The hints bar's line for a move.
pub fn hint(m: Move, f: &Fittings) -> String {
    match m {
        Move::Fetch(Fitting::Cable) => "F: take a cable end from the reel".into(),
        Move::Fetch(Fitting::Pack) => "F: lift the pack".into(),
        Move::Fetch(fitting) => format!("F: pick up {}", fitting.name()),
        Move::Stow(Fitting::Cable) => "F: wind the cable back".into(),
        Move::Stow(fitting) => format!("F: put back {}", fitting.name()),
        Move::PutDown(_) => "F: put the pack down".into(),
        Move::Fix(Fitting::Cable, _) => format!("F: fix the cable (run {})", f.runs + 1),
        Move::Fix(Fitting::Pack, _) => "F: set the pack in the cradle".into(),
        Move::Fix(Fitting::Dark, _) => format!("F: set it in the tray (block {})", f.cradle.blocks + 1),
        Move::Fix(Fitting::Bar, _) => "F: lay the bar".into(),
        Move::Fix(Fitting::Fuse(i), _) if f.stand.fuse.is_some() => format!("F: swap in the {} A fuse", FUSES[i]),
        Move::Fix(Fitting::Fuse(i), _) => format!("F: fit the {} A fuse", FUSES[i]),
        Move::Fix(Fitting::Stone(_), _) => "F: set it in the socket".into(),
        Move::Unfix(Fitting::Cable, _) => "F: take a run off".into(),
        Move::Unfix(fitting, _) => format!("F: take out {}", fitting.name()),
    }
}

/// Where a move happens, for its outline, its badge and its sound.
pub fn move_at(m: Move, f: &Fittings, sites: &Sites) -> Vec3 {
    match m {
        Move::Fetch(fitting) | Move::Stow(fitting) => store(fitting, f, sites),
        Move::PutDown(cell) => cell.as_vec3() + Vec3::new(0.5, 0.0, 0.5),
        Move::Unfix(Fitting::Dark, _) => sites.branch.tray[(f.cradle.blocks as usize).clamp(1, MOST_TRAY as usize) - 1],
        Move::Fix(_, spot) | Move::Unfix(_, spot) => spot_at(spot, f, sites),
    }
}

/// The middle and size of the outline drawn round a move, and whether it puts something down.
pub fn outline(m: Move, f: &Fittings, sites: &Sites) -> (Vec3, Vec3, bool) {
    let at = move_at(m, f, sites);
    let (fitting, puts) = match m {
        Move::Fetch(x) | Move::Unfix(x, _) => (x, false),
        Move::Stow(x) | Move::Fix(x, _) => (x, true),
        Move::PutDown(_) => (Fitting::Pack, true),
    };
    let spot = match m {
        Move::Fix(_, spot) | Move::Unfix(_, spot) => Some(spot),
        _ => None,
    };
    let (size, base) = match (fitting, spot) {
        (Fitting::Pack, Some(_)) => (PACK_SIZE, Vec3::Y),
        (Fitting::Pack, None) => (PACK_SIZE, Vec3::ZERO),
        (Fitting::Cable, Some(_)) => (Vec3::new(1.1, 3.1, 1.1), Vec3::ZERO),
        (Fitting::Cable, None) => (Vec3::splat(1.0), Vec3::ZERO),
        (Fitting::Dark, _) => (Vec3::splat(DARK_SIZE), Vec3::ZERO),
        (Fitting::Bar, Some(Spot::Gap(gap))) => {
            let [a, b] = sites.branch.gap(gap);
            ((b - a).abs() + Vec3::splat(0.24), Vec3::ZERO)
        }
        (Fitting::Bar, _) => (Vec3::new(2.0, 0.6, 1.2), Vec3::ZERO),
        (Fitting::Fuse(_), _) => (Vec3::new(0.7, 0.3, 0.3), Vec3::ZERO),
        (Fitting::Stone(_), Some(_)) => (Vec3::splat(STONE_SIZE), Vec3::ZERO),
        (Fitting::Stone(_), None) => (Vec3::new(0.7, OF_EACH as f32 * STONE_SIZE, 0.7), Vec3::ZERO),
    };
    (at + base + Vec3::Y * size.y / 2.0, size + Vec3::splat(0.04), puts)
}

/// Do a move, and keep it.
pub fn apply(carry: &mut Carry, game: &mut Game, m: Move) {
    let mut f = Fittings::read(game, carry.fittings.pack_cell);
    let mut holding = None;
    match m {
        Move::Fetch(fitting) => {
            if fitting == Fitting::Pack {
                f.pack_cell = None;
            }
            holding = Some(fitting);
        }
        Move::Stow(_) => {}
        Move::PutDown(cell) => f.pack_cell = Some(cell),
        Move::Fix(fitting, spot) => match (fitting, spot) {
            (Fitting::Cable, _) => f.runs += 1,
            (Fitting::Pack, _) => (f.cradle.pack, f.pack_cell) = (true, None),
            (Fitting::Dark, _) => f.cradle.blocks += 1,
            (Fitting::Bar, Spot::Gap(gap)) => f.stand.bars |= 1 << gap,
            // One already in the holder goes back where it lay.
            (Fitting::Fuse(i), _) => f.stand.fuse = Some(i),
            (Fitting::Stone(stone), Spot::Socket(i)) => f.filling.0[i] = Some(stone),
            _ => return,
        },
        Move::Unfix(fitting, spot) => {
            holding = Some(fitting);
            match (fitting, spot) {
                (Fitting::Cable, _) => f.runs = f.runs.saturating_sub(1),
                (Fitting::Pack, _) => f.cradle.pack = false,
                (Fitting::Dark, _) => f.cradle.blocks = f.cradle.blocks.saturating_sub(1),
                (Fitting::Bar, Spot::Gap(gap)) => f.stand.bars &= !(1 << gap),
                (Fitting::Fuse(_), _) => f.stand.fuse = None,
                (Fitting::Stone(_), Spot::Socket(i)) => f.filling.0[i] = None,
                _ => return,
            }
        }
    }
    let kept = Fittings::read(game, f.pack_cell);
    for (kind, before, now) in [
        (PuzzleKind::Break, kept.runs, f.runs),
        (PuzzleKind::Cells, kept.cradle.to_saved(), f.cradle.to_saved()),
        (PuzzleKind::Stand, kept.stand.to_saved(), f.stand.to_saved()),
    ] {
        if before != now {
            let id = game.def(game.puzzle_of(kind)).id.clone();
            game.save.placed.insert(id, now);
        }
    }
    if kept.filling != f.filling {
        game.save.sides.entry(MATCHING_ID.to_string()).or_default().placed = f.filling.to_saved();
    }
    if kept != f {
        game.persist();
    }
    carry.fittings = f;
    carry.holding = holding.map(Item::Fitting);
}

/// Every single thing there is, for `circuitry` to give a body to: the pack, then the blocks for the
/// tray, the copper bars, the fuses and the banded stones.
pub fn all_pieces() -> Vec<Fitting> {
    let mut out = vec![Fitting::Pack];
    out.extend([Fitting::Dark; MOST_TRAY as usize]);
    out.extend([Fitting::Bar; COPPER_BARS as usize]);
    out.extend((0..FUSES.len()).map(Fitting::Fuse));
    out.extend(Stone::ALL.into_iter().flat_map(|s| [Fitting::Stone(s); OF_EACH as usize]));
    out
}

/// Where every piece of [`all_pieces`] is, in the same order: the middle of its underside, and which way
/// it lies. `hands` is the avatar's pose.
pub fn pieces(f: &Fittings, holding: Option<Fitting>, sites: &Sites, hands: &Transform) -> Vec<Transform> {
    let b = &sites.branch;
    let held = Transform::from_translation(hands.translation + hands.rotation * (HELD_AT - Vec3::Y * 0.25)).with_rotation(hands.rotation);
    let mut out = Vec::new();
    let quarter = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
    // The pack.
    out.push(if holding == Some(Fitting::Pack) { held } else { Transform::from_translation(f.pack_at(sites)) });
    // Each other kind: those in their places, one in the hand, the rest in the store.
    let mut kind = |fitting: Fitting, count: u32, placed: Vec<Transform>, stored: &dyn Fn(usize) -> Transform| {
        let mut poses = placed;
        if holding == Some(fitting) {
            poses.push(held);
        }
        let left = count as usize - poses.len().min(count as usize);
        poses.extend((0..left).map(stored));
        poses.truncate(count as usize);
        out.extend(poses);
    };
    let tray = b.tray[..f.cradle.blocks as usize].iter().map(|at| Transform::from_translation(*at)).collect();
    kind(Fitting::Dark, MOST_TRAY, tray, &|i| {
        Transform::from_translation(b.stack + Vec3::new([-0.42, 0.42, 0.0, 0.0][i], [0.0, 0.0, DARK_SIZE, 0.0][i], [0.0, 0.0, 0.0, 0.88][i]))
    });
    let laid = (0..GAPS.len())
        .filter(|g| f.stand.laid(*g))
        .map(|g| {
            let [from, to] = b.gap(g);
            let along_x = (to - from).x.abs() > (to - from).z.abs();
            Transform::from_translation((from + to) / 2.0 + Vec3::Y * 0.1).with_rotation(if along_x { Quat::IDENTITY } else { quarter })
        })
        .collect();
    kind(Fitting::Bar, COPPER_BARS, laid, &|i| Transform::from_translation(b.bars + Vec3::new(0.0, 0.12 * (i / 3) as f32, 0.24 * (i % 3) as f32 - 0.24)));
    for i in 0..FUSES.len() {
        let placed = if f.stand.fuse == Some(i) { vec![Transform::from_translation(b.holder + Vec3::Y * 0.12)] } else { Vec::new() };
        kind(Fitting::Fuse(i), 1, placed, &|_| Transform::from_translation(fuse_at(b.fuses, i)));
    }
    for stone in Stone::ALL {
        let placed =
            f.filling.0.iter().enumerate().filter(|(_, s)| **s == Some(stone)).map(|(i, _)| Transform::from_translation(b.matching.sockets[i])).collect();
        kind(Fitting::Stone(stone), OF_EACH, placed, &|i| {
            Transform::from_translation(b.matching.stacks[stone as usize] + Vec3::Y * STONE_SIZE * i as f32)
                .with_rotation(Quat::from_rotation_y(0.12 * i as f32 - 0.1))
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use physics_core::first_light::LADDER;

    /// A game with chapter 1.2 passed up to `kind`, which is open.
    fn open_at(seed: u64, kind: PuzzleKind) -> Game {
        let mut game = Game::for_test(seed);
        for p in std::iter::once(0).chain(crate::state::PER_CHAPTER..game.puzzle_of(kind)) {
            game.solve_for_test(p);
        }
        game
    }

    struct Yard {
        world: VoxelWorld,
        sites: Sites,
        carry: Carry,
        game: Game,
    }

    impl Yard {
        fn new(kind: PuzzleKind) -> Self {
            let game = open_at(4, kind);
            let (world, sites) = crate::island::build(&game.layout, &game.light);
            Yard { world, sites, carry: Carry::default(), game }
        }

        fn holding(&self) -> Option<Fitting> {
            match self.carry.holding {
                Some(Item::Fitting(f)) => Some(f),
                _ => None,
            }
        }

        /// Stand a step to the south of a point, facing it, and press F.
        fn press_at(&mut self, at: Vec3) -> Option<Move> {
            self.carry.fittings = Fittings::read(&self.game, self.carry.fittings.pack_cell);
            let m = move_for(&self.world, &self.sites, &self.carry.fittings, self.holding(), at + Vec3::Z * AHEAD, Vec3::NEG_Z)?;
            apply(&mut self.carry, &mut self.game, m);
            Some(m)
        }
    }

    #[test]
    fn a_run_of_cable_is_walked_over_and_kept() {
        let mut yard = Yard::new(PuzzleKind::Break);
        let (reel, far) = (yard.sites.branch.reel, yard.sites.branch.far_post);
        for run in 1..=MOST_RUNS {
            assert_eq!(yard.press_at(reel), Some(Move::Fetch(Fitting::Cable)));
            assert_eq!(yard.press_at(far), Some(Move::Fix(Fitting::Cable, Spot::FarPost)));
            assert_eq!(yard.game.placed(yard.game.puzzle_of(PuzzleKind::Break)), run);
        }
        assert_eq!(yard.press_at(reel), None, "the reel is empty");
        // One can come off again, and be wound back.
        assert_eq!(yard.press_at(far), Some(Move::Unfix(Fitting::Cable, Spot::FarPost)));
        assert_eq!(yard.press_at(reel), Some(Move::Stow(Fitting::Cable)));
        assert_eq!((yard.holding(), yard.carry.fittings.runs), (None, MOST_RUNS - 1));
        // Once the break is passed the cable stays.
        yard.game.solve_for_test(yard.game.puzzle_of(PuzzleKind::Break));
        assert_eq!(yard.press_at(far), None);
    }

    #[test]
    fn the_pack_goes_from_the_wreck_to_the_cradle() {
        let mut yard = Yard::new(PuzzleKind::Cells);
        let home = yard.sites.branch.pack_home;
        assert_eq!(yard.press_at(home), Some(Move::Fetch(Fitting::Pack)));
        // It can be put down on the way, and picked up again.
        let somewhere = yard.sites.spawn.with_y(crate::island::GROUND as f32) + Vec3::new(0.0, 0.0, 2.0);
        let Some(Move::PutDown(cell)) = yard.press_at(somewhere) else { panic!("level ground takes it") };
        assert_eq!(yard.press_at(cell.as_vec3() + Vec3::new(0.5, 0.0, 0.5)), Some(Move::Fetch(Fitting::Pack)));
        let cradle = yard.sites.branch.cradle - Vec3::Y;
        assert_eq!(yard.press_at(cradle), Some(Move::Fix(Fitting::Pack, Spot::Cradle)));
        assert!(yard.carry.fittings.cradle.pack && yard.carry.fittings.pack_cell.is_none());
        // Four blocks go in the tray and no more.
        let (stack, tray) = (yard.sites.branch.stack, yard.sites.branch.tray);
        for (i, at) in tray.into_iter().enumerate() {
            assert_eq!(yard.press_at(stack), Some(Move::Fetch(Fitting::Dark)));
            assert_eq!(yard.press_at(at), Some(Move::Fix(Fitting::Dark, Spot::Tray)), "block {i}");
        }
        assert_eq!(yard.press_at(stack), None);
        // Once the numbers are known the pack stays where it is, and the tray can still be used.
        yard.game.solve_for_test(yard.game.puzzle_of(PuzzleKind::Cells));
        assert_eq!(yard.press_at(cradle - Vec3::X * 0.4), None);
        assert_eq!(yard.press_at(tray[3]), Some(Move::Unfix(Fitting::Dark, Spot::Tray)));
    }

    #[test]
    fn every_gap_and_every_fuse_can_be_reached() {
        for gap in 0..GAPS.len() {
            let mut yard = Yard::new(PuzzleKind::Stand);
            let at = yard.sites.branch.gap_middle(gap);
            let bars = yard.sites.branch.bars;
            assert_eq!(yard.press_at(bars), Some(Move::Fetch(Fitting::Bar)));
            assert_eq!(yard.press_at(at), Some(Move::Fix(Fitting::Bar, Spot::Gap(gap))));
            assert_eq!(yard.press_at(at), Some(Move::Unfix(Fitting::Bar, Spot::Gap(gap))));
        }
        let mut yard = Yard::new(PuzzleKind::Stand);
        let (row, holder) = (yard.sites.branch.fuses, yard.sites.branch.holder);
        for i in 0..FUSES.len() {
            // Putting one in with another there swaps them.
            assert_eq!(yard.press_at(fuse_at(row, i)), Some(Move::Fetch(Fitting::Fuse(i))));
            assert_eq!(yard.press_at(holder), Some(Move::Fix(Fitting::Fuse(i), Spot::Holder)));
            assert_eq!(yard.carry.fittings.stand.fuse, Some(i));
        }
    }

    #[test]
    fn stones_go_in_the_sockets_and_come_out() {
        let mut yard = Yard::new(PuzzleKind::LongBar);
        let matching = yard.sites.branch.matching.clone();
        for (i, socket) in matching.sockets.into_iter().enumerate() {
            assert_eq!(yard.press_at(matching.stacks[i]), Some(Move::Fetch(Fitting::Stone(Stone::ALL[i]))));
            assert_eq!(yard.press_at(socket), Some(Move::Fix(Fitting::Stone(Stone::ALL[i]), Spot::Socket(i))));
        }
        assert!(Filling::from_saved(&yard.game.save.side(MATCHING_ID).placed).full());
        assert_eq!(yard.press_at(matching.sockets[2]), Some(Move::Unfix(Fitting::Stone(Stone::ALL[2]), Spot::Socket(2))));
    }

    #[test]
    fn nothing_can_be_moved_before_its_machine_is_open() {
        let mut yard = Yard::new(PuzzleKind::LongBar);
        let b = yard.sites.branch.clone();
        for at in [b.reel, b.pack_home, b.stack, b.bars, b.fuses, b.far_post] {
            assert_eq!(yard.press_at(at), None);
        }
    }

    #[test]
    fn every_piece_is_in_one_place() {
        let (_, sites) = crate::island::build(&Game::for_test(4).layout, &Game::for_test(4).light);
        let full = Fittings {
            runs: 2,
            cradle: Cradle { blocks: 3, pack: true },
            stand: Stand { bars: LADDER, fuse: Some(1) },
            filling: Filling([Some(Stone::Rust), Some(Stone::Rust), None, Some(Stone::Black)]),
            ..default()
        };
        for f in [Fittings::default(), full] {
            for holding in [None, Some(Fitting::Dark), Some(Fitting::Stone(Stone::Rust)), Some(Fitting::Fuse(2))] {
                let hands = Transform::from_xyz(20.0, 24.0, 40.0);
                let poses = pieces(&f, holding, &sites, &hands);
                assert_eq!(poses.len(), all_pieces().len());
                for (i, a) in poses.iter().enumerate() {
                    for (j, b) in poses.iter().enumerate().skip(i + 1) {
                        assert!(a.translation.distance(b.translation) > 0.1, "{:?} and {:?} are in one place", all_pieces()[i], all_pieces()[j]);
                    }
                }
                let in_hand = poses.iter().filter(|p| p.translation.distance(hands.translation) < 2.0).count();
                assert_eq!(in_hand, holding.is_some() as usize);
            }
        }
    }
}
