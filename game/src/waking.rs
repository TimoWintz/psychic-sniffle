//! The way wakes: the ancient road's machines sleep at the start and wake one by one as the
//! chapter's puzzles pass.
//!
//! Everything follows from one number for each chapter, its **stage**: how many of its puzzles are solved
//! (they open in order, so that is also the place of the next one in it). At stage `k` of chapter 1.1:
//!
//! - machine `i` along its road (its five stations, then the north gate) has woken when `1 ≤ i ≤ k`: the
//!   light has run to it, its **wake** quartz is lit and its moving quartz glows;
//! - its job is done when `i < k`: its **done** quartz is lit (the marker's studs, the crane, the
//!   tower to the top, both rims, the landing circle);
//! - the stretch of inlay from machine `i` to the next is lit when `i < k`;
//! - console `i` (each machine has its own, a stone of the builders' with a quartz face) and the
//!   lamps beside it are awake when `i ≤ k`: the first is the only one awake at the start;
//! - the stone gate's leaf is down from stage 1, the ramp onto the outcrop stands from stage 3, the
//!   bridge over the channel stands from stage 4, and at stage 5, when the skiff takes its helm, the
//!   seal in the pass through the spine is down and the north gate's beam shines;
//! - the launchers' sight is off the crawler and at the crane's foot from stage 2, and set on the
//!   ledge launcher from stage 3.
//!
//! Chapter 1.2's road follows the same rules, with two differences. Its first machine, the pile, wakes
//! with 1.1's first pass: from the supply rail the light runs two ways, on to the haul track and back
//! past the wreck along the fork. And the sun goes down with its stage (see `scenery`). A wake of one
//! chapter changes nothing of the other's.
//!
//! The island is built awake (`island::build`); [`settle`] puts it to the stages the save is at
//! before anything is meshed or collides. The world shows the stages in [`Waking::shown`], which
//! trail the save's while a wake plays.

use crate::carry::DirtyCells;
use crate::companion::Landmarks;
use crate::island::{Cable, Inlay, MACHINES, Sites, Stonework, Way, along_the_way, machine_at};
use crate::player::{OrbitCamera, back, follow_blend, reach};
use crate::ruler::Ruler;
use crate::sim::{Sim, TerrainReshaped};
use crate::state::{BuildWorld, CHAPTERS, FIRST_LIGHT, Game, HELM, Mode, PER_CHAPTER, Stages, Ui, WorldEntity, not_paused};
use crate::vessel::{SIGHT_SIZE, Sight};
use crate::voxel::{DARK_QUARTZ, VoxelWorld};
use bevy::prelude::*;
use bevy_egui::input::EguiWantsInput;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use physics_core::materials::Material;

/// Whether the light has reached a machine and it has woken.
pub fn wake_lit(machine: usize, stages: Stages) -> bool {
    match along_the_way(machine) {
        (HELM, 0) => false,
        // The pile wakes with 1.1's first pass, which sends the light both ways.
        (_, 0) => stages[HELM] >= 1,
        (chapter, place) => place <= stages[chapter],
    }
}

/// Whether a machine's own job has been done.
pub fn done_lit(machine: usize, stages: Stages) -> bool {
    let (chapter, place) = along_the_way(machine);
    place < stages[chapter]
}

/// Whether the stretch of road on from a puzzle's machine is lit.
pub fn run_lit(run: usize, stages: Stages) -> bool {
    done_lit(run, stages)
}

/// Whether the second branch's first stretch is lit, back past the wreck to the pile.
pub fn fork_lit(stages: Stages) -> bool {
    stages[HELM] >= 1
}

/// Whether a machine's console and lamps are awake (the north gate's lamps for its machine).
pub fn console_awake(machine: usize, stages: Stages) -> bool {
    machine == 0 || wake_lit(machine, stages)
}

/// Whether the north gate's beam shines: the skiff has its helm.
pub fn beam_shines(stages: Stages) -> bool {
    stages[HELM] >= PER_CHAPTER
}

/// Whether the skiff's lamps burn.
pub fn skiff_lit(stages: Stages) -> bool {
    stages[FIRST_LIGHT] >= PER_CHAPTER
}

/// Whether the crane has lifted the sight off the crawler, and whether it is set on the ledge
/// launcher.
pub fn sight_lifted(stages: Stages) -> bool {
    stages[HELM] >= 2
}

pub fn sight_fitted(stages: Stages) -> bool {
    stages[HELM] >= 3
}

/// What changed in the world: cells to mesh again, and whether any block came or went (rather than
/// just lighting), so the physics engine's view of the island must be built again.
#[derive(Default, Debug)]
pub struct Changes {
    pub cells: Vec<IVec3>,
    pub reshaped: bool,
}

/// Light or put out blocks of the way's quartz, listing the ones that change.
pub fn light(world: &mut VoxelWorld, cells: impl IntoIterator<Item = IVec3>, lit: bool, changes: &mut Changes) {
    for cell in cells {
        if world.is_dark(cell) == lit {
            world.set_dark(cell, !lit);
            changes.cells.push(cell);
        }
    }
}

/// Stand the first `steps` steps of stonework and take away the rest.
fn stand_steps(world: &mut VoxelWorld, work: &Stonework, steps: i32, changes: &mut Changes) {
    for (i, &(cell, material)) in work.cells.iter().enumerate() {
        let want = if work.step(i) < steps { material } else { Material::Air };
        if world.get(cell) != want {
            world.set(cell, want);
            changes.cells.push(cell);
            changes.reshaped = true;
        }
    }
}

/// How many of its steps stonework stands `moved` of the way through its move (0 as it was, 1 done).
fn standing_steps(work: &Stonework, moved: f32) -> i32 {
    let all = work.step_count();
    let gone = (moved.clamp(0.0, 1.0) * all as f32).ceil() as i32;
    if work.rises { gone } else { all - gone }
}

/// Stonework `moved` of the way through its move (0 as it was, 1 done): rising step by step (layer
/// by layer from the ground, unless it says otherwise), or sinking from the top.
pub fn shape(world: &mut VoxelWorld, work: &Stonework, moved: f32, changes: &mut Changes) {
    stand_steps(world, work, standing_steps(work, moved), changes);
}

/// Put the world in the state of the chapters' stages at once: the quartz lit or dark, the stonework standing or
/// sunk.
pub fn settle(world: &mut VoxelWorld, way: &Way, stages: Stages) -> Changes {
    let mut changes = Changes::default();
    for machine in 0..MACHINES {
        light(world, way.wake[machine].iter().copied(), wake_lit(machine, stages), &mut changes);
        light(world, way.done[machine].iter().copied(), done_lit(machine, stages), &mut changes);
    }
    for (run, inlay) in way.runs.iter().enumerate() {
        light(world, inlay.cells.iter().map(|&(c, _)| c), run_lit(run, stages), &mut changes);
    }
    light(world, way.fork.cells.iter().map(|&(c, _)| c), fork_lit(stages), &mut changes);
    for work in way.stonework() {
        stand_steps(world, work, if work.stands(stages) { work.step_count() } else { 0 }, &mut changes);
    }
    changes
}

/// The parts of one wake, in order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    /// The machine whose job was just done lights up (and the crane lifts the sight off, the bridge
    /// rises, or the seal sinks).
    Glow,
    /// The light runs up the road to the next machine.
    Run,
    /// The next machine wakes: its quartz lights and its parts move (the gate's leaf sinks, the
    /// ramp rises, the north gate's beam reaches out).
    Wake,
    /// Its console has lit with it; the camera glides back to the player's own view.
    Home,
    Done,
}

const GLOW: f32 = 1.0;
/// At the crawler's pass, the crane lifts the sight off while its quartz lights.
const GLOW_LIFT: f32 = 3.2;
/// At the casket's pass the bridge over the channel rises while both banks light, and at the
/// tiller's the seal in the pass sinks while the landing circle lights.
const GLOW_MOVE: f32 = 4.0;
/// How fast the light runs, and the shortest and longest a run may take.
const RUN_SPEED: f32 = 14.0;
const RUN_TIME: (f32, f32) = (2.0, 5.0);
/// The longest the light takes from the stand to the skiff, under the bay.
const RUN_UNDER_THE_BAY: f32 = 8.0;
const WAKE: f32 = 2.5;
/// At the first wake the cart rolls on through the opened gate before the camera goes home.
const WAKE_FIRST: f32 = 4.6;
/// At 1.2's last wake the skiff's lamps come on, then the light goes round it.
const WAKE_SKIFF: f32 = 5.0;
/// How far into its wake a machine's console lights.
const CONSOLE_LIGHTS: f32 = 0.45;
/// How long the camera takes to glide back to the player's view.
const HOME: f32 = 1.2;
/// How long the letterbox bars take to come in, and to go.
const BARS: f32 = 0.6;
/// How long a pass's result may be read at its console before the wake starts anyway; stepping away
/// from the console starts it at once.
const READ_RESULT: f32 = 8.0;
/// How far into its wake the stone gate's leaf is down far enough for the cart to roll through.
const GATE_CLEAR: f32 = 0.35;

fn ease(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// When everything happens in the wake to one stage of a chapter, in seconds from the moment it starts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Timeline {
    pub chapter: usize,
    pub stage: usize,
    run_length: f32,
    glow: f32,
    run: f32,
    wake: f32,
    home: f32,
}

impl Timeline {
    pub fn new(chapter: usize, stage: usize, way: &Way) -> Self {
        assert!((1..=PER_CHAPTER).contains(&stage), "there is no wake to stage {stage}");
        let run_length = way.runs[machine_at(chapter, stage - 1)].length();
        let last_light = (chapter, stage) == (FIRST_LIGHT, PER_CHAPTER);
        Timeline {
            chapter,
            stage,
            run_length,
            glow: if (chapter, stage) == (HELM, 2) {
                GLOW_LIFT
            } else if way.stonework().into_iter().any(|work| work.with_glow && (work.chapter, work.stage) == (chapter, stage)) {
                GLOW_MOVE
            } else {
                GLOW
            },
            run: (run_length / RUN_SPEED).clamp(RUN_TIME.0, if last_light { RUN_UNDER_THE_BAY } else { RUN_TIME.1 }),
            wake: match (chapter, stage) {
                (HELM, 1) => WAKE_FIRST,
                _ if last_light => WAKE_SKIFF,
                _ => WAKE,
            },
            home: HOME,
        }
    }

    /// The machine that wakes, and the one whose job was just done.
    pub fn machine(&self) -> usize {
        machine_at(self.chapter, self.stage)
    }

    pub fn from(&self) -> usize {
        machine_at(self.chapter, self.stage - 1)
    }

    /// Whether this wake sends the light along the fork as well, and wakes the pile at its end.
    pub fn forks(&self) -> bool {
        (self.chapter, self.stage) == (HELM, 1)
    }

    /// Whether a machine wakes in this wake.
    pub fn wakes(&self, machine: usize) -> bool {
        machine == self.machine() || (self.forks() && machine == machine_at(FIRST_LIGHT, 0))
    }

    /// Whether stonework moves in this wake.
    pub fn moves(&self, work: &Stonework) -> bool {
        (work.chapter, work.stage) == (self.chapter, self.stage)
    }

    pub fn length(&self) -> f32 {
        self.glow + self.run + self.wake + self.home
    }

    /// When the light starts up the road, once the machine whose job was done has lit.
    pub fn run_starts(&self) -> f32 {
        self.glow
    }

    /// When the machine starts to wake, once the light has run.
    pub fn wake_starts(&self) -> f32 {
        self.glow + self.run
    }

    /// When the waking machine's console lights.
    pub fn console_lights(&self) -> f32 {
        self.wake_starts() + CONSOLE_LIGHTS * self.wake
    }

    /// When the machine has woken and the camera starts home.
    fn home_starts(&self) -> f32 {
        self.glow + self.run + self.wake
    }

    /// The phase at `t`, and how far through it (0 to 1).
    pub fn phase(&self, t: f32) -> (Phase, f32) {
        let mut start = 0.0;
        for (phase, length) in [(Phase::Glow, self.glow), (Phase::Run, self.run), (Phase::Wake, self.wake), (Phase::Home, self.home)] {
            if t < start + length {
                return (phase, ((t - start) / length).clamp(0.0, 1.0));
            }
            start += length;
        }
        (Phase::Done, 1.0)
    }

    /// How far the machine whose job was done has lit, from 0 to 1.
    pub fn glowed(&self, t: f32) -> f32 {
        (t / self.glow).clamp(0.0, 1.0)
    }

    /// How far along its stretch of inlay the light has run, in metres.
    pub fn lit_to(&self, t: f32) -> f32 {
        ease((t - self.glow) / self.run) * self.run_length
    }

    /// How far the waking machine has come, from 0 to 1.
    pub fn woken(&self, t: f32) -> f32 {
        ((t - self.glow - self.run) / self.wake).clamp(0.0, 1.0)
    }

    /// Whether the machine has woken and the world shows its stage: from the moment the camera
    /// starts home.
    pub fn woke(&self, t: f32) -> bool {
        t >= self.home_starts()
    }

    /// How far the letterbox bars are in, from 0 to 1.
    pub fn bars(&self, t: f32) -> f32 {
        (t / BARS).min((self.length() - t) / BARS).clamp(0.0, 1.0)
    }
}

/// A wake as it plays.
#[derive(Clone, Copy, Debug)]
pub struct Play {
    pub timeline: Timeline,
    pub t: f32,
}

impl Play {
    /// How far through the whole wake it is, from 0 to 1, up to the moment the camera starts home: the
    /// sky moves with it (see `scenery`).
    pub fn progress(&self) -> f32 {
        (self.t / self.timeline.home_starts()).clamp(0.0, 1.0)
    }
}

/// What the world shows of the way.
#[derive(Resource, Debug)]
pub struct Waking {
    /// The stage of each chapter that the world shows: up to the machine that is waking, until it has
    /// woken.
    pub shown: Stages,
    /// The wake playing now, if one is.
    pub play: Option<Play>,
    /// Seconds a wake has been due while the player read the result at the console.
    waited: f32,
    /// Where the sight was on the crawler when the crane began to lift it.
    lift_from: Option<Vec3>,
}

impl Waking {
    pub fn new(shown: Stages) -> Self {
        Waking { shown, play: None, waited: 0.0, lift_from: None }
    }

    pub fn playing(&self) -> bool {
        self.play.is_some()
    }

    /// The stages the world will show once the wake playing is over.
    pub fn coming(&self) -> Stages {
        let mut stages = self.shown;
        if let Some(play) = self.play {
            stages[play.timeline.chapter] = play.timeline.stage;
        }
        stages
    }

    /// Whether the wake playing is the one in which a rule of the stages comes true, such as
    /// [`beam_shines`].
    fn brings(&self, rule: impl Fn(Stages) -> bool) -> bool {
        self.play.is_some() && rule(self.coming()) && !rule(self.shown)
    }

    /// Whether machine `i`'s console and lamps are awake: once the world shows its stage, or as its
    /// wake reaches them.
    pub fn console_awake(&self, machine: usize) -> bool {
        console_awake(machine, self.shown) || self.play.is_some_and(|p| p.timeline.wakes(machine) && p.t >= p.timeline.console_lights())
    }

    /// How far stonework has come through its move: 1 once the world shows it moved, and during the
    /// wake that moves it, as far as it has got.
    pub fn moved(&self, work: &Stonework) -> f32 {
        let before = (work.stands(self.shown) != work.stands([0; CHAPTERS])) as u8 as f32;
        match self.play {
            Some(play) if play.timeline.moves(work) && before == 0.0 && work.with_glow => ease(play.timeline.glowed(play.t) / 0.9),
            Some(play) if play.timeline.moves(work) && before == 0.0 => {
                let reach = if work.rises {
                    0.8
                } else if play.timeline.forks() {
                    GATE_CLEAR
                } else {
                    0.6
                };
                ease(play.timeline.woken(play.t) / reach)
            }
            _ => before,
        }
    }

    /// Whether the stone gate is open, or opening far enough for the cart to roll through it.
    pub fn gate_is_open(&self, way: &Way) -> bool {
        self.moved(&way.leaf) >= 1.0
    }

    #[cfg(test)]
    fn woke_now(&self) -> bool {
        self.play.is_some_and(|p| p.timeline.woke(p.t))
    }

    /// Whether a machine's moving quartz glows: once it has woken, or as the wake reaches it.
    pub fn glows(&self, machine: usize) -> bool {
        if wake_lit(machine, self.shown) {
            return true;
        }
        self.play.is_some_and(|p| p.timeline.wakes(machine) && !matches!(p.timeline.phase(p.t).0, Phase::Glow | Phase::Run))
    }

    /// Whether the light is on its way up the road.
    pub fn light_running(&self) -> bool {
        self.play.is_some_and(|p| matches!(p.timeline.phase(p.t).0, Phase::Glow | Phase::Run))
    }

    /// Where the light is on the road, while it runs: just over the quartz it has reached. (The top
    /// of the column it is in may be something standing on the road, such as the crane's mast.)
    pub fn head(&self, way: &Way) -> Option<Vec3> {
        let play = self.play?;
        if !matches!(play.timeline.phase(play.t).0, Phase::Glow | Phase::Run) {
            return None;
        }
        let run = &way.runs[play.timeline.from()];
        let s = play.timeline.lit_to(play.t);
        let at = run.at(s);
        let quartz = run.cells.iter().min_by(|a, b| (a.1 - s).abs().total_cmp(&(b.1 - s).abs()))?.0;
        // Over the water, where the light runs along the bed of the bay.
        let y = (quartz.y as f32 + 1.0).max(crate::island::SEA_LEVEL);
        Some(Vec3::new(at.x, y + 0.6, at.y))
    }

    /// How far through lifting the sight off the crawler the crane is, while it does.
    pub fn lift(&self) -> Option<f32> {
        let play = self.play?;
        (self.brings(sight_lifted) && play.timeline.phase(play.t).0 == Phase::Glow).then(|| play.timeline.glowed(play.t))
    }

    /// Where the sight is: on the crawler (`None`), or where it rests off it.
    pub fn sight(&self, sites: &Sites) -> Option<Vec3> {
        if let (Some(u), Some(from)) = (self.lift(), self.lift_from) {
            return Some(lift_pose(u, from, sites.way.crane_pivot, rest_on(sites.crane_foot)).1);
        }
        let past_lift = self.brings(sight_lifted) && self.lift().is_none();
        if sight_fitted(self.shown) {
            Some(rest_on(crate::vessel::fitted_at(sites)))
        } else if sight_lifted(self.shown) || past_lift {
            Some(rest_on(sites.crane_foot))
        } else {
            None
        }
    }

    /// How far the north gate's beam reaches, from 0 to 1.
    fn beam(&self) -> f32 {
        match self.play {
            Some(play) if self.brings(beam_shines) => ease(play.timeline.woken(play.t) / 0.85),
            _ => beam_shines(self.shown) as u8 as f32,
        }
    }

    /// How far the skiff's lamps and its power loop have come on, from 0 to 1.
    pub fn skiff_light(&self) -> f32 {
        match self.play {
            Some(play) if self.brings(skiff_lit) => play.timeline.woken(play.t),
            _ => skiff_lit(self.shown) as u8 as f32,
        }
    }

    /// The crane's arm: how far it has turned from over the track towards the sight's resting place.
    fn crane_turn(&self) -> f32 {
        match (self.lift(), self.lift_from) {
            (Some(u), Some(from)) => lift_pose(u, from, Vec3::ZERO, Vec3::NEG_Z).0,
            _ if self.sight_is_off() => std::f32::consts::PI,
            _ => 0.0,
        }
    }

    /// Light the way's quartz and move its stonework as far as the wake playing has come: the
    /// machine whose job was done from the bottom up, the road as far as the light has run, then
    /// the machine that wakes.
    fn light_and_move(&self, world: &mut VoxelWorld, way: &Way) -> Changes {
        let mut changes = Changes::default();
        let Some(Play { timeline, t }) = self.play else { return changes };
        let done = &way.done[timeline.from()];
        let glowed = (timeline.glowed(t) * done.len() as f32).ceil() as usize;
        light(world, done.iter().take(glowed).copied(), true, &mut changes);
        let reach = timeline.lit_to(t);
        let mut run_to = |inlay: &Inlay, reach: f32| light(world, inlay.cells.iter().filter(|(_, s)| *s <= reach).map(|&(c, _)| c), true, &mut changes);
        run_to(&way.runs[timeline.from()], reach);
        if timeline.forks() {
            // Along the fork it keeps pace, and gets to the pile as it gets to the haul track.
            run_to(&way.fork, reach / timeline.run_length.max(0.1) * way.fork.length());
        }
        let waking_now = !matches!(timeline.phase(t).0, Phase::Glow | Phase::Run);
        if waking_now {
            for machine in (0..MACHINES).filter(|&m| timeline.wakes(m)) {
                light(world, way.wake[machine].iter().copied(), true, &mut changes);
            }
        }
        for work in way.stonework() {
            if timeline.moves(work) && (waking_now || work.with_glow) {
                shape(world, work, self.moved(work), &mut changes);
            }
        }
        changes
    }

    /// What the camera watches while the wake plays: the crane lifting the sight, or the stonework
    /// that moves as the machine whose job was done lights; the light on the road; the machine that
    /// wakes. `None` once it goes home.
    fn watch(&self, sites: &Sites) -> Option<Vec3> {
        let play = self.play?;
        let way = &sites.way;
        let building = way.stonework().into_iter().find(|work| work.with_glow && play.timeline.moves(work));
        match play.timeline.phase(play.t).0 {
            Phase::Glow if self.lift().is_some() => Some(way.crane_pivot - Vec3::Y * 1.5),
            Phase::Glow if building.is_some() => building.map(Stonework::centre),
            Phase::Glow | Phase::Run => self.head(way),
            Phase::Wake => Some(wake_focus(play.timeline.machine(), sites)),
            Phase::Home | Phase::Done => None,
        }
    }

    pub fn sight_is_off(&self) -> bool {
        sight_lifted(self.shown) || (self.brings(sight_lifted) && self.lift().is_none())
    }
}

/// A sight's centre resting on the ground at `foot`.
fn rest_on(foot: Vec3) -> Vec3 {
    foot + Vec3::Y * SIGHT_SIZE.y / 2.0
}

/// How far below the crane's arm the sight hangs on its hook.
const HANG: f32 = 1.0;

/// The crane lifting the sight, `u` of the way through (0 to 1): how far its arm has turned (0 over
/// the track, π over the sight's resting place, behind the mast), and where the sight is. It rises
/// from the crawler to the hook, the arm swings round with it, and it is let down to `to`.
pub fn lift_pose(u: f32, from: Vec3, pivot: Vec3, to: Vec3) -> (f32, Vec3) {
    use std::f32::consts::PI;
    let reach_from = (from - pivot).with_y(0.0).length().max(0.5);
    let reach_to = (to - pivot).with_y(0.0).length().max(0.5);
    let hook = |turn: f32, reach: f32| pivot + Quat::from_rotation_y(turn) * Vec3::Z * reach - Vec3::Y * HANG;
    if u < 0.3 {
        let k = ease(u / 0.3);
        (0.0, from.lerp(hook(0.0, reach_from), k))
    } else if u < 0.7 {
        let k = ease((u - 0.3) / 0.4);
        (PI * k, hook(PI * k, reach_from + (reach_to - reach_from) * k))
    } else {
        let k = ease((u - 0.7) / 0.3);
        (PI, hook(PI, reach_to).lerp(to, k))
    }
}

/// The way's parts that move rather than light or stand as blocks: the north gate's beam, which
/// shines across the strait, the transfer crane's arm and the line of its hook, and the bridge's
/// cables.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum Part {
    NorthBeam,
    CraneArm,
    HookLine,
    /// A segment of one of the bridge's cables.
    Cable {
        cable: usize,
        segment: usize,
    },
}

/// How thick the bridge's cables are.
const CABLE_RADIUS: f32 = 0.12;

/// How far the north gate's beam reaches towards the main hull.
const BEAM_LENGTH: f32 = 260.0;
/// The crane's arm: how far it reaches from the mast's middle, and how far behind it.
const ARM_REACH: f32 = 2.3;
const ARM_TAIL: f32 = 0.3;

/// The builders' pale stone, for the parts of their machines that are not blocks.
pub fn stone(materials: &mut Assets<StandardMaterial>) -> Handle<StandardMaterial> {
    let c = Material::Limestone.properties().colour;
    materials.add(StandardMaterial { base_color: Color::srgb(c[0], c[1], c[2]), perceptual_roughness: 0.85, ..default() })
}

/// The quartz set into each machine's moving parts (the carts, the launchers): one material per
/// machine, dark while it sleeps and lit once it wakes.
#[derive(Resource, Clone)]
pub struct MachineTrim(pub [Handle<StandardMaterial>; MACHINES]);

impl MachineTrim {
    pub fn look(lit: bool) -> StandardMaterial {
        Self::look_at(lit as u8 as f32)
    }

    /// Quartz part of the way from dark (0) to fully lit (1), as it fades in when its machine wakes.
    pub fn look_at(lit: f32) -> StandardMaterial {
        let dark = Color::srgb(DARK_QUARTZ[0], DARK_QUARTZ[1], DARK_QUARTZ[2]);
        if lit <= 0.0 {
            return StandardMaterial { base_color: dark, perceptual_roughness: 0.5, ..default() };
        }
        let q = Material::Quartz.properties().colour;
        let glowing = crate::graphics::glowing(q, crate::graphics::glow::WAY).to_linear();
        let colour = dark.to_linear().mix(&glowing, ease(lit));
        StandardMaterial { base_color: Color::LinearRgba(colour), unlit: true, ..default() }
    }
}

/// How long a machine's quartz takes to fade in as it wakes, in seconds.
pub const FADE_IN: f32 = 0.7;

/// Move each machine's quartz a step towards lit or dark, fading in as it wakes and going dark at
/// once (only a new game puts it out). Returns the machines whose look changed. The first call
/// shows the world as it is, without fading.
pub fn fade_towards(shown: &mut Option<[f32; MACHINES]>, lit: [bool; MACHINES], dt: f32) -> Vec<(usize, f32)> {
    let mut changed = Vec::new();
    let first = shown.is_none();
    let now = shown.get_or_insert([0.0; MACHINES]);
    for machine in 0..MACHINES {
        let target = lit[machine] as u8 as f32;
        let next = if first || target < now[machine] { target } else { (now[machine] + dt / FADE_IN).min(target) };
        if first || next != now[machine] {
            now[machine] = next;
            changed.push((machine, next));
        }
    }
    changed
}

/// Quartz on a moving part that is always lit (the crawler, which never slept).
pub fn lit_quartz(materials: &mut Assets<StandardMaterial>) -> Handle<StandardMaterial> {
    materials.add(MachineTrim::look(true))
}

/// The place Vernier's eye follows while the light runs (a landmark that moves).
pub const LIGHT_ON_THE_ROAD: &str = "The light on the road";

/// Fade state for each machine's quartz trim, stored as a resource so world reloads reset it.
#[derive(Resource, Default)]
pub struct TrimFade(pub Option<[f32; MACHINES]>);

/// Reset `Waking`, `MachineTrim`, and `TrimFade` for a newly loaded save's stages.
pub fn reset_resources(world: &mut World, shown: Stages) {
    let trim = {
        let mut materials = world.resource_mut::<Assets<StandardMaterial>>();
        MachineTrim(std::array::from_fn(|machine| materials.add(MachineTrim::look(wake_lit(machine, shown)))))
    };
    world.insert_resource(Waking::new(shown));
    world.insert_resource(trim);
    world.insert_resource(TrimFade::default());
}

pub struct WakingPlugin;

impl Plugin for WakingPlugin {
    fn build(&self, app: &mut App) {
        let shown = app.world().resource::<Game>().stages();
        let trim = {
            let mut materials = app.world_mut().resource_mut::<Assets<StandardMaterial>>();
            MachineTrim(std::array::from_fn(|machine| materials.add(MachineTrim::look(wake_lit(machine, shown)))))
        };
        app.insert_resource(Waking::new(shown))
            .insert_resource(trim)
            .init_resource::<TrimFade>()
            .add_systems(BuildWorld, spawn)
            .add_systems(
                Update,
                (
                    play.after(crate::ui::hotkeys)
                        .after(crate::stations::frame_station)
                        .after(crate::beam::frame)
                        .run_if(in_state(Mode::Playing))
                        .run_if(not_paused),
                    pose_parts,
                    light_trim.run_if(not_paused),
                )
                    .chain(),
            )
            .add_systems(EguiPrimaryContextPass, letterbox.after(crate::ui::style).run_if(in_state(Mode::Playing)));
    }
}

fn spawn(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, sites: Res<Sites>) {
    let way = &sites.way;
    let stone = stone(&mut materials);
    let quartz = Material::Quartz.properties().colour;
    let light = materials.add(StandardMaterial {
        base_color: crate::graphics::glowing(quartz, crate::graphics::glow::WAY).with_alpha(0.55),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        ..default()
    });
    // The north gate's beam, from its keystone out over the strait towards the main hull.
    let towards = (crate::intro::Mainland::wreck() - way.keystone).with_y(0.0).normalize() + Vec3::Y * 0.08;
    let rotation = Quat::from_rotation_arc(Vec3::Y, towards.normalize());
    commands.spawn((
        WorldEntity,
        Part::NorthBeam,
        Mesh3d(meshes.add(Cylinder::new(0.35, BEAM_LENGTH))),
        MeshMaterial3d(light),
        Transform::from_translation(way.keystone + towards.normalize() * BEAM_LENGTH / 2.0).with_rotation(rotation),
        bevy::light::NotShadowCaster,
    ));
    // The transfer crane's arm: a stone boom on the mast's top, which turns about the mast.
    let arm = Mesh::from(Cuboid::new(0.3, 0.3, ARM_REACH + ARM_TAIL)).translated_by(Vec3::Z * (ARM_REACH - ARM_TAIL) / 2.0);
    commands.spawn((WorldEntity, Part::CraneArm, Mesh3d(meshes.add(arm)), MeshMaterial3d(stone.clone()), Transform::from_translation(way.crane_pivot)));
    // The line from the arm down to the sight while it hangs there.
    commands.spawn((
        WorldEntity,
        Part::HookLine,
        Mesh3d(meshes.add(Cylinder::new(0.02, 1.0))),
        MeshMaterial3d(stone),
        Transform::default(),
        Visibility::Hidden,
    ));
    // The bridge's cables, a chain of glowing segments each, which come with the deck.
    let glowing = lit_quartz(&mut materials);
    let segment = meshes.add(Cylinder::new(CABLE_RADIUS, 1.0));
    for (c, cable) in way.cables.iter().enumerate() {
        for (i, ends) in cable.points.windows(2).enumerate() {
            commands.spawn((
                WorldEntity,
                Part::Cable { cable: c, segment: i },
                Mesh3d(segment.clone()),
                MeshMaterial3d(glowing.clone()),
                segment_between(ends[0], ends[1]),
                Visibility::Hidden,
                bevy::light::NotShadowCaster,
            ));
        }
    }
}

/// A unit cylinder stretched from `a` to `b`, overlapping a little at each end so a chain of them
/// reads as one line.
fn segment_between(a: Vec3, b: Vec3) -> Transform {
    let along = b - a;
    Transform::from_translation((a + b) / 2.0).with_rotation(Quat::from_rotation_arc(Vec3::Y, along.normalize())).with_scale(Vec3::new(
        1.0,
        along.length() + CABLE_RADIUS,
        1.0,
    ))
}

/// Whether a segment of one of the bridge's cables is there: once the bridge stands far enough.
fn cable_shown(cable: &Cable, segment: usize, bridge: &Stonework, moved: f32) -> bool {
    moved > 0.0 && cable.steps[segment] < standing_steps(bridge, moved)
}

/// Where the camera looks while a machine wakes: what moves there.
fn wake_focus(machine: usize, sites: &Sites) -> Vec3 {
    let way = &sites.way;
    match machine {
        // Over the gate's lintel, so the camera is not drawn in between its posts.
        1 => way.stone_gate + Vec3::Y * 4.5,
        3 => way.ramp.centre(),
        // The middle of the arch, keystone and all: rising to the keystone itself, the camera's
        // focus would come up under the lintel, which then stands between it and the camera.
        crate::island::NORTH_GATE => way.north_gate.with_y((way.north_gate.y + way.keystone.y) / 2.0),
        // The lamp's light, and the whole of the stand.
        6 => sites.branch.lamp.with_y((sites.branch.lamp.y + sites.branch.lamp_light.y) / 2.0),
        9 => sites.branch.stand + Vec3::Y * 1.5,
        m => way.machines[m] + Vec3::Y * 1.5,
    }
}

/// How far back the wake's camera stands, and the pitches it may look down at, the shallowest
/// first (see [`watch_view`]).
const WATCH_DISTANCE: f32 = 28.0;
const WATCH_PITCHES: [f32; 3] = [0.55, 0.8, 1.05];
/// How many directions round the compass the wake's camera may watch from.
const WATCH_YAWS: usize = 16;

/// The yaw and pitch the camera watches a wake from. The camera keeps its distance while it does
/// (`OrbitCamera::borrow`), unless it would stand inside a block, and the light should not hide
/// behind one. From the player's own yaw it often would: the light runs past the stone gate's
/// posts, the crane's mast and the bridge's pylons. So the wake is played ahead as the game plays
/// it, at 60 frames a second (the world lighting and moving, what [`Waking::watch`] names, the
/// camera's focus trailing it from `focus`), until the camera goes home. The view is the one with
/// the fewest frames standing in a block, then the fewest frames with a block between the camera and
/// its focus, then the shallowest pitch, then the yaw nearest `yaw`.
fn watch_view(world: &VoxelWorld, sites: &Sites, waking: &Waking, focus: Vec3, yaw: f32) -> (f32, f32) {
    let Some(play) = waking.play else { return (yaw, WATCH_PITCHES[0]) };
    let views: Vec<(f32, f32)> = WATCH_PITCHES
        .iter()
        .flat_map(|&pitch| {
            // Nearest first: no turn, then a step either way, and so on round to the far side.
            (0..WATCH_YAWS).map(move |i| {
                let steps = i.div_ceil(2) as f32 * if i % 2 == 1 { 1.0 } else { -1.0 };
                (yaw + steps * std::f32::consts::TAU / WATCH_YAWS as f32, pitch)
            })
        })
        .collect();
    let backs: Vec<Vec3> = views.iter().map(|&(yaw, pitch)| back(yaw, pitch)).collect();
    // For each view, frames standing in a block and frames with a block in the way.
    let mut faults = vec![(0usize, 0usize); views.len()];
    let mut world = world.clone();
    let mut ahead = Waking { shown: waking.shown, play: Some(play), waited: 0.0, lift_from: waking.lift_from };
    let (mut focus, mut watch) = (focus, focus);
    let dt = 1.0 / 60.0;
    let mut t = play.t;
    while t < play.timeline.home_starts() {
        t += dt;
        ahead.play = Some(Play { t, ..play });
        ahead.light_and_move(&mut world, &sites.way);
        watch = ahead.watch(sites).unwrap_or(watch);
        focus = focus.lerp(watch, follow_blend(dt));
        for ((inside, hidden), &back) in faults.iter_mut().zip(&backs) {
            *inside += world.is_solid((focus + back * WATCH_DISTANCE).floor().as_ivec3()) as usize;
            *hidden += (reach(&world, focus, back, WATCH_DISTANCE) < WATCH_DISTANCE) as usize;
        }
    }
    let best = (0..views.len()).min_by_key(|&i| faults[i]).unwrap_or(0);
    views[best]
}

#[derive(Default)]
pub(crate) struct WakeAudioState {
    wake: (usize, usize),
    phase: Option<Phase>,
    last_lit_to: f32,
    stone_cooldown: f32,
    console_lit: bool,
}

/// Play the wake to the save's stages, one stage at a time, once a pass has been watched.
#[allow(clippy::too_many_arguments)]
pub(crate) fn play(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    wants: Res<EguiWantsInput>,
    game: Res<Game>,
    sim: Res<Sim>,
    sites: Res<Sites>,
    sights: Query<(&Sight, &GlobalTransform)>,
    mut waking: ResMut<Waking>,
    mut world: ResMut<VoxelWorld>,
    (mut dirty, mut reshaped): (ResMut<DirtyCells>, ResMut<TerrainReshaped>),
    (mut orbit, mut ui, mut ruler, mut landmarks): (ResMut<OrbitCamera>, ResMut<Ui>, ResMut<Ruler>, ResMut<Landmarks>),
    camera: Single<&Transform, With<Camera3d>>,
    mut cues: Option<ResMut<Messages<crate::audio::Sound>>>,
    mut wake_audio: Local<WakeAudioState>,
) {
    let way = &sites.way;
    let saved = game.stages();
    if waking.play.is_none() {
        if (0..CHAPTERS).any(|c| saved[c] < waking.shown[c]) {
            // The save went back (a new game): no wake for that.
            let changes = settle(&mut world, way, saved);
            reshaped.0 |= changes.reshaped;
            dirty.0.extend(changes.cells);
            waking.shown = saved;
        }
        let due = (0..CHAPTERS).find(|&c| saved[c] > waking.shown[c]).filter(|_| !sim.busy() && !sim.watching());
        let Some(chapter) = due else {
            if waking.waited != 0.0 {
                waking.waited = 0.0;
            }
            return;
        };
        // The result can be read first: the wake starts once the player steps away from the console,
        // or after a while.
        waking.waited += time.delta_secs();
        if ui.station.is_some() && waking.waited < READ_RESULT {
            return;
        }
        waking.waited = 0.0;
        let timeline = Timeline::new(chapter, waking.shown[chapter] + 1, way);
        waking.play = Some(Play { timeline, t: 0.0 });
        *wake_audio = WakeAudioState { wake: (timeline.chapter, timeline.stage), ..WakeAudioState::default() };
        // The crane lifts the sight from wherever the crawler left it.
        waking.lift_from = sights.iter().find(|(sight, _)| sight.riding).map(|(_, at)| at.translation());
        // The panel and ruler step aside and the camera goes to watch. Nothing more this frame:
        // the key that closed the console (E or Esc) must not also skip the wake it starts.
        ui.station = None;
        ruler.put_away();
        let (yaw, pitch) = watch_view(&world, &sites, &waking, orbit.focus(), orbit.yaw);
        orbit.borrow(yaw, pitch, WATCH_DISTANCE);
        return;
    }
    let Some(mut now) = waking.play else { return };
    // Typing in a panel (the chat with Vernier) is not a skip.
    let skip = !wants.wants_any_keyboard_input() && (keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyE));
    let dt = time.delta_secs().min(0.25);
    now.t = if skip { now.timeline.length() } else { now.t + dt };
    let (timeline, t, k) = (now.timeline, now.t, now.timeline.machine());
    let this = (timeline.chapter, timeline.stage);
    let (phase, phase_prog) = timeline.phase(t);
    // What follows reads the wake as it is this frame.
    waking.play = Some(now);

    let changes = waking.light_and_move(&mut world, way);
    dirty.0.extend(changes.cells);
    if let Some(head) = waking.head(way) {
        landmarks.set(LIGHT_ON_THE_ROAD, head);
    }
    if let Some(watch) = waking.watch(&sites) {
        orbit.watch = Some(watch);
    }
    if !skip {
        if wake_audio.wake != this {
            *wake_audio = WakeAudioState { wake: this, ..WakeAudioState::default() };
        }
        if wake_audio.phase != Some(phase) {
            wake_audio.phase = Some(phase);
            match phase {
                Phase::Glow => crate::audio::emit(cues.as_deref_mut(), crate::audio::Cue::WakeGlowStart),
                Phase::Wake if waking.brings(beam_shines) || waking.brings(skiff_lit) => {
                    crate::audio::emit(cues.as_deref_mut(), crate::audio::Cue::NorthBeamOpen)
                }
                _ => {}
            }
        }
        if phase == Phase::Run {
            let lit = timeline.lit_to(t);
            if lit - wake_audio.last_lit_to >= 3.2 {
                wake_audio.last_lit_to = lit;
                let progress = (lit / timeline.run_length.max(1.0)).clamp(0.0, 1.0);
                let (gain, pan) = waking.head(way).map_or((1.0, 0.0), |h| crate::audio::spatial_pan(&camera, h, 8.0, 60.0));
                crate::audio::emit_at(cues.as_deref_mut(), crate::audio::Cue::WakeRunStep { progress, pan }, gain);
            }
        }
        wake_audio.stone_cooldown = (wake_audio.stone_cooldown - dt).max(0.0);
        if changes.reshaped && wake_audio.stone_cooldown <= 0.0 {
            wake_audio.stone_cooldown = 0.11;
            let focus_at = waking.watch(&sites).unwrap_or(way.machines[k]);
            let (gain, pan) = crate::audio::spatial_pan(&camera, focus_at, 8.0, 60.0);
            let rises = way.stonework().into_iter().any(|w| timeline.moves(w) && w.rises);
            crate::audio::emit_at(cues.as_deref_mut(), crate::audio::Cue::WakeStoneStep { rises, progress: phase_prog, pan }, gain);
        }
        if !wake_audio.console_lit && waking.console_awake(k) {
            wake_audio.console_lit = true;
            let at = sites.stations.get(k).map_or(way.machines[k], |c| c.as_vec3());
            let (gain, pan) = crate::audio::spatial_pan(&camera, at, 8.0, 60.0);
            crate::audio::emit_at(cues.as_deref_mut(), crate::audio::Cue::WakeConsoleLit { pan }, gain);
        }
    }
    let coming = waking.coming();
    if timeline.woke(t) && waking.shown != coming {
        // Woken (or skipped): the world shows the stage, and the camera glides back to the player.
        let changes = settle(&mut world, way, coming);
        reshaped.0 |= changes.reshaped;
        dirty.0.extend(changes.cells);
        waking.shown = coming;
        if skip { orbit.release_view() } else { orbit.ease_home() }
    }
    if phase == Phase::Done {
        waking.play = None;
        waking.lift_from = None;
    }
}

/// The letterbox while a wake plays, with a quiet skip cue on the lower bar.
fn letterbox(mut contexts: EguiContexts, waking: Res<Waking>) -> Result {
    let Some(play) = waking.play else { return Ok(()) };
    let ctx = contexts.ctx_mut()?.clone();
    let screen = ctx.content_rect();
    let bars = play.timeline.bars(play.t);
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("waking")));
    crate::cinematic::paint_letterbox(&painter, screen, bars, None, None, 0.0);
    if bars > 0.3 {
        let bar_h = crate::cinematic::letterbox_height(screen, bars);
        let alpha = (((bars - 0.3) / 0.7).clamp(0.0, 1.0) * 185.0) as u8;
        let colour = egui::Color32::from_rgba_unmultiplied(190, 200, 215, alpha);
        painter.text(
            egui::pos2(screen.right() - 18.0, screen.bottom() - bar_h / 2.0),
            egui::Align2::RIGHT_CENTER,
            "Press E or Esc to skip",
            egui::FontId::proportional(13.0),
            colour,
        );
    }
    Ok(())
}

/// Light the quartz on each machine's moving parts as the machine wakes.
fn light_trim(time: Res<Time>, waking: Res<Waking>, trim: Res<MachineTrim>, mut materials: ResMut<Assets<StandardMaterial>>, mut shown: ResMut<TrimFade>) {
    let lit: [bool; MACHINES] = std::array::from_fn(|machine| waking.glows(machine));
    for (machine, f) in fade_towards(&mut shown.0, lit, time.delta_secs()) {
        if let Some(mut material) = materials.get_mut(&trim.0[machine]) {
            *material = MachineTrim::look_at(f);
        }
    }
}

/// Put the moving parts where the way has them: the beam reaching out, the crane's arm turned, its
/// hook's line down to the sight while it hangs there, the bridge's cables as far as its deck.
fn pose_parts(waking: Res<Waking>, sites: Res<Sites>, mut parts: Query<(&Part, &mut Transform, &mut Visibility)>) {
    if !waking.is_changed() {
        return;
    }
    let way = &sites.way;
    let turn = waking.crane_turn();
    let hanging = waking.lift().and(waking.sight(&sites));
    let bridge = waking.moved(&way.bridge);
    for (part, mut transform, mut visibility) in &mut parts {
        let seen = match part {
            Part::NorthBeam => {
                let open = waking.beam();
                let along = transform.rotation * Vec3::Y;
                transform.scale = Vec3::new(1.0, open.max(0.001), 1.0);
                transform.translation = way.keystone + along * BEAM_LENGTH * open / 2.0;
                open > 0.0
            }
            Part::CraneArm => {
                transform.rotation = Quat::from_rotation_y(turn);
                true
            }
            Part::HookLine => match hanging {
                Some(sight) => {
                    let top = sight + Vec3::Y * SIGHT_SIZE.y / 2.0;
                    let hook = top.with_y(way.crane_pivot.y);
                    let length = (hook.y - top.y).max(0.01);
                    *transform = Transform::from_translation((hook + top) / 2.0).with_scale(Vec3::new(1.0, length, 1.0));
                    true
                }
                None => false,
            },
            Part::Cable { cable, segment } => cable_shown(&way.cables[*cable], *segment, &way.bridge, bridge),
        };
        visibility.set_if_neq(if seen { Visibility::Inherited } else { Visibility::Hidden });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::island::{self, GROUND, NORTH_GATE};
    use crate::state::{PUZZLES, place_of};
    use physics_core::first_light::Ch2Layout;
    use physics_core::puzzle::Ch1Layout;
    use std::collections::{HashSet, VecDeque};

    #[test]
    fn quartz_fades_in_as_its_machine_wakes_and_shows_a_loaded_game_at_once() {
        let mut shown = None;
        let mut lit = [false; MACHINES];
        lit[0] = true;
        // A game loaded: what is lit shows lit, from the first frame.
        let first = fade_towards(&mut shown, lit, 0.016);
        assert_eq!(first.len(), MACHINES);
        assert_eq!(shown.unwrap()[0], 1.0);
        // Machine 1 wakes: it fades in over FADE_IN, and nothing else changes.
        lit[1] = true;
        let step = fade_towards(&mut shown, lit, FADE_IN / 2.0);
        assert_eq!(step, vec![(1, 0.5)]);
        fade_towards(&mut shown, lit, FADE_IN);
        assert_eq!(shown.unwrap()[1], 1.0);
        assert!(fade_towards(&mut shown, lit, 0.016).is_empty(), "nothing left to change");
        // A new game puts it out at once.
        let dark = fade_towards(&mut shown, [false; MACHINES], 0.016);
        assert!(dark.iter().all(|&(_, f)| f == 0.0) && dark.len() == 2);
    }

    #[test]
    fn the_rules_at_each_stage() {
        // Nothing solved: everything asleep, only the first console awake.
        let start = [0, 0];
        assert!((0..MACHINES).all(|m| !wake_lit(m, start) && !done_lit(m, start) && console_awake(m, start) == (m == 0)));
        // The first pass: the supply rail's job is done; the light runs to the haul track and back along
        // the fork to the pile, and both wake.
        let first = [1, 0];
        assert!(done_lit(0, first) && wake_lit(1, first) && !done_lit(1, first) && !wake_lit(2, first));
        assert!(run_lit(0, first) && !run_lit(1, first) && fork_lit(first));
        assert!(wake_lit(5, first) && console_awake(5, first) && !done_lit(5, first) && !console_awake(6, first));
        assert!(!sight_lifted([1, 5]) && sight_lifted([2, 0]) && !sight_fitted([2, 5]) && sight_fitted([3, 0]));
        assert!(!beam_shines([4, 5]) && beam_shines([5, 0]));
        assert!(!skiff_lit([5, 4]) && skiff_lit([1, 5]));
        // At the end all of it is lit.
        assert!((1..MACHINES).all(|m| wake_lit(m, [5, 5])));
        assert!((0..PUZZLES).all(|m| done_lit(m, [5, 5]) && run_lit(m, [5, 5])));
    }

    /// Every wake there is, by chapter and the stage it comes to.
    fn wakes() -> impl Iterator<Item = (usize, usize)> {
        (0..CHAPTERS).flat_map(|c| (1..=PER_CHAPTER).map(move |k| (c, k)))
    }

    /// The stages with one chapter at `stage` and the other as early as it can be, or finished.
    fn at(chapter: usize, stage: usize, other_done: bool) -> Stages {
        let mut stages = if other_done { [PER_CHAPTER; CHAPTERS] } else { [(chapter == FIRST_LIGHT) as usize, 0] };
        stages[chapter] = stage;
        stages
    }

    #[test]
    fn a_wake_of_one_chapter_never_changes_the_others_machines() {
        for other_done in [false, true] {
            for (chapter, stage) in wakes().filter(|w| *w != (HELM, 1)) {
                let (before, after) = (at(chapter, stage - 1, other_done), at(chapter, stage, other_done));
                for machine in (0..MACHINES).filter(|&m| along_the_way(m).0 != chapter) {
                    assert_eq!(wake_lit(machine, before), wake_lit(machine, after), "machine {machine} in the wake to {after:?}");
                    assert_eq!(done_lit(machine, before), done_lit(machine, after), "machine {machine} in the wake to {after:?}");
                }
            }
        }
    }

    /// Each row of the design's table: what a machine shows when the light reaches it, and what it
    /// shows only once its own job is done.
    #[test]
    fn a_machine_lights_up_when_its_own_job_is_done() {
        for seed in 0..12 {
            let (built, sites) = island::build_seed(seed);
            let way = &sites.way;
            let mut world = built.clone();
            let dark = |world: &VoxelWorld, cells: &[IVec3]| cells.iter().all(|&c| world.is_dark(c));
            let lit = |world: &VoxelWorld, cells: &[IVec3]| cells.iter().all(|&c| !world.is_dark(c));
            for machine in 0..PUZZLES {
                assert!(!way.done[machine].is_empty(), "seed {seed}: machine {machine} has nothing to light when its job is done");
                // Woken, its job not yet done: its own quartz is still dark.
                let (chapter, place) = place_of(machine);
                settle(&mut world, way, at(chapter, place, false));
                assert!(dark(&world, &way.done[machine]), "seed {seed}: machine {machine} lit before its job was done");
                assert!(lit(&world, &way.wake[machine]), "seed {seed}: machine {machine} woken but dark");
                settle(&mut world, way, at(chapter, place + 1, false));
                assert!(lit(&world, &way.done[machine]), "seed {seed}: machine {machine} done but dark");
            }
            // The stone gate opens and the haul track wakes at the first pass; the quarry socket's
            // rim lights when the light reaches it, and the socket floor + cliff vein light up to
            // the outcrop at its own pass.
            assert_eq!(way.leaf.stage, 1);
            assert_eq!(way.wake[2].len(), 2, "seed {seed}: the socket's two rim studs");
            assert!(way.done[2].iter().all(|c| c.y >= way.wake[2][0].y), "seed {seed}: the cliff vein does not light up from the socket");
            assert!(way.done[2].windows(2).all(|w| w[0].y <= w[1].y), "seed {seed}: the cliff vein lights out of order");
            assert!(!way.wake[NORTH_GATE].is_empty() && way.done[NORTH_GATE].is_empty());
        }
    }

    #[test]
    fn a_wake_runs_in_order_and_its_console_lights_in_plain_view() {
        for seed in 0..20 {
            let (_, sites) = island::build_seed(seed);
            let way = &sites.way;
            for (chapter, stage) in wakes() {
                let timeline = Timeline::new(chapter, stage, way);
                let length = timeline.length();
                assert!(length > 3.0 && length < 18.0, "seed {seed}: the wake to stage {stage} takes {length} s");
                // The phases come in order, and each is reached.
                let mut seen = Vec::new();
                let mut t = 0.0;
                while t <= length + 0.1 {
                    let (phase, _) = timeline.phase(t);
                    if seen.last() != Some(&phase) {
                        seen.push(phase);
                    }
                    t += 0.05;
                }
                assert_eq!(seen, vec![Phase::Glow, Phase::Run, Phase::Wake, Phase::Home, Phase::Done], "seed {seed}: stage {stage}");
                // The light starts at the machine whose job was done and ends at the one it wakes.
                let run = &way.runs[timeline.from()];
                let (from, to) = (run.at(timeline.lit_to(0.0)), run.at(timeline.lit_to(length)));
                assert!(from.distance(way.machines[timeline.from()].xz()) < 6.0, "seed {seed}: stage {stage}");
                // The cradle's run closes the loop at the rail, and the stand rises beside the cradle.
                let ends = if timeline.machine() == 9 { sites.rail_start.xz() } else { way.machines[timeline.machine()].xz() };
                assert!(to.distance(ends) < 6.0, "seed {seed}: 1.{} stage {stage} ends {} m off", chapter + 1, to.distance(ends));
                // It only ever moves on.
                let mut last = 0.0;
                for i in 0..=100 {
                    let lit = timeline.lit_to(length * i as f32 / 100.0);
                    assert!(lit >= last - 1e-4, "seed {seed}: the light ran back");
                    last = lit;
                }
                // The console lights while its machine wakes, under the letterbox, before the camera
                // goes home.
                let lights = timeline.console_lights();
                assert_eq!(timeline.phase(lights).0, Phase::Wake, "seed {seed}: stage {stage}");
                assert!(!timeline.woke(lights) && timeline.woke(length), "seed {seed}: stage {stage}");
                let w = |t: f32| Waking { play: Some(Play { timeline, t }), ..Waking::new(at(chapter, stage - 1, false)) };
                let woken = timeline.machine();
                assert!(!w(lights - 0.05).console_awake(woken) && w(lights + 0.05).console_awake(woken), "seed {seed}: stage {stage}");
                assert!(timeline.bars(lights) == 1.0, "seed {seed}: stage {stage}");
                assert!(timeline.bars(0.0) == 0.0 && timeline.bars(length / 2.0) == 1.0 && timeline.bars(length) == 0.0);
            }
        }
    }

    #[test]
    fn the_cart_rolls_through_the_gate_once_its_leaf_is_down() {
        let (_, sites) = island::build_seed(3);
        let timeline = Timeline::new(HELM, 1, &sites.way);
        let then = |t: f32| Waking { play: Some(Play { timeline, t }), ..Waking::new([0, 0]) };
        assert!(!then(0.0).gate_is_open(&sites.way));
        let open = (0..400).map(|i| i as f32 * 0.05).find(|&t| then(t).gate_is_open(&sites.way)).expect("the gate opens");
        // The leaf's blocks are gone by then.
        let mut world = island::build_seed(3).0;
        settle(&mut world, &sites.way, [0, 0]);
        assert!(sites.way.leaf.cells.iter().all(|&(c, _)| world.is_solid(c)), "the leaf stands while the gate sleeps");
        shape(&mut world, &sites.way.leaf, then(open).moved(&sites.way.leaf), &mut Changes::default());
        assert!(sites.way.leaf.cells.iter().all(|&(c, _)| !world.is_solid(c)), "the leaf is down when the cart may pass");
        assert!(!then(open).woke_now(), "the cart rolls before the camera goes home");
    }

    #[test]
    fn the_crane_lifts_the_sight_off_the_crawler_and_sets_it_down() {
        let (_, sites) = island::build_seed(5);
        let pivot = sites.way.crane_pivot;
        let to = rest_on(sites.crane_foot);
        let from = Vec3::new(pivot.x + 0.3, GROUND as f32 + 1.1, pivot.z + 2.0);
        let (turn, at) = lift_pose(0.0, from, pivot, to);
        assert_eq!(turn, 0.0);
        assert!(at.distance(from) < 1e-4, "it starts on the crawler");
        let (turn, at) = lift_pose(1.0, from, pivot, to);
        assert!((turn - std::f32::consts::PI).abs() < 1e-4);
        assert!(at.distance(to) < 1e-4, "it ends at the crane's foot");
        // On the way it hangs under the arm, clear of the ground and of the mast.
        let mut last = from;
        for i in 1..=100 {
            let (_, at) = lift_pose(i as f32 / 100.0, from, pivot, to);
            assert!(at.y >= to.y - 1e-4, "it goes below the ground");
            assert!(at.distance(last) < 0.25, "it jumps");
            last = at;
        }
        // In the game: on the crawler before the crawler's pass, off it after.
        let w = Waking::new([1, 0]);
        assert!(w.sight(&sites).is_none());
        let w = Waking::new([2, 0]);
        assert!(w.sight(&sites).is_some_and(|at| at.distance(to) < 1e-4));
        let w = Waking::new([3, 0]);
        assert!(w.sight(&sites).is_some_and(|at| at.distance(rest_on(crate::vessel::fitted_at(&sites))) < 1e-4));
    }

    /// Every cell of the world, and which are dark.
    fn snapshot(world: &VoxelWorld) -> (Vec<Material>, Vec<IVec3>) {
        let mut cells = Vec::new();
        let mut dark = Vec::new();
        for y in 0..world.size.y {
            for z in 0..world.size.z {
                for x in 0..world.size.x {
                    let p = IVec3::new(x, y, z);
                    cells.push(world.get(p));
                    if world.is_dark(p) {
                        dark.push(p);
                    }
                }
            }
        }
        (cells, dark)
    }

    /// The wake to `stage` of `chapter` played as the game plays it, at 60 frames a second, until the camera goes
    /// home: the camera taken from `focus` and `yaw` to the view [`watch_view`] picks, its focus
    /// trailing what the wake watches, the world lighting and moving as it goes. How many frames the
    /// camera stood nearer than it was asked to, and how many had a block between the camera and
    /// its focus.
    fn watched(built: &VoxelWorld, sites: &Sites, (chapter, stage): (usize, usize), focus: Vec3, yaw: f32) -> (usize, usize) {
        let way = &sites.way;
        let mut world = built.clone();
        let before = at(chapter, stage - 1, false);
        settle(&mut world, way, before);
        let timeline = Timeline::new(chapter, stage, way);
        let mut waking = Waking::new(before);
        waking.play = Some(Play { timeline, t: 0.0 });
        let mut orbit = OrbitCamera::default();
        orbit.follow(focus, 1.0);
        let (yaw, pitch) = watch_view(&world, sites, &waking, focus, yaw);
        orbit.borrow(yaw, pitch, WATCH_DISTANCE);
        let dt = 1.0 / 60.0;
        let (mut near, mut hidden) = (0, 0);
        let mut t = 0.0;
        while t < timeline.home_starts() {
            t += dt;
            waking.play = Some(Play { timeline, t });
            waking.light_and_move(&mut world, way);
            if let Some(watch) = waking.watch(sites) {
                orbit.watch = Some(watch);
            }
            orbit.follow(orbit.watch.unwrap_or(focus), follow_blend(dt));
            near += (orbit.reach(&world) < WATCH_DISTANCE) as usize;
            hidden += (reach(&world, orbit.focus(), back(yaw, pitch), WATCH_DISTANCE) < WATCH_DISTANCE) as usize;
        }
        (near, hidden)
    }

    #[test]
    fn each_wake_is_watched_from_its_distance_with_the_light_in_sight() {
        for seed in 0..12 {
            let (built, sites) = island::build_seed(seed);
            for (chapter, stage) in wakes() {
                // From the avatar at the console whose pass starts the wake, however the player had
                // turned the camera.
                let focus = sites.stations[machine_at(chapter, stage - 1)].as_vec3() + Vec3::Y * 1.5;
                for yaw in [0.0, 1.6, 3.1, 4.7] {
                    let (near, hidden) = watched(&built, &sites, (chapter, stage), focus, yaw);
                    assert_eq!(near, 0, "seed {seed}, 1.{} stage {stage}, from yaw {yaw}: the camera was pulled in", chapter + 1);
                    // The light runs through the foot of the crane's mast, and between the bridge's
                    // pylons: from any side it hides for a moment. Never for more than a sixth of a
                    // second.
                    assert!(hidden <= 10, "seed {seed}, 1.{} stage {stage}, from yaw {yaw}: the light hid for {hidden} frames", chapter + 1);
                }
            }
        }
    }

    #[test]
    fn put_to_sleep_and_woken_stage_by_stage_it_is_the_island_as_built() {
        for seed in 0..12 {
            let (built, sites) = island::build_seed(seed);
            let mut world = built.clone();
            assert!(!settle(&mut world, &sites.way, [0, 0]).cells.is_empty(), "seed {seed}: nothing sleeps");
            for &(cell, _) in sites.way.ramp.cells.iter().chain(&sites.way.stand.cells) {
                assert_eq!(world.get(cell), Material::Air, "seed {seed}: the ramp or the stand stands asleep");
            }
            for work in [&sites.way.leaf, &sites.way.seal] {
                assert!(work.cells.iter().all(|&(c, m)| world.get(c) == m), "seed {seed}: the gate or the seal is open asleep");
            }
            for (chapter, stage) in wakes() {
                let stages = at(chapter, stage, chapter == FIRST_LIGHT);
                settle(&mut world, &sites.way, stages);
                // Settling again changes nothing.
                assert!(settle(&mut world, &sites.way, stages).cells.is_empty(), "seed {seed}");
            }
            assert!(snapshot(&world) == snapshot(&built), "seed {seed}: awake, the island is not as built");
        }
    }

    /// Where the avatar can stand, starting from `from`: a block with two clear above it, reached
    /// from a neighbouring column by climbing at most `climb` blocks or dropping any distance. It
    /// wades the shallows, and goes no further where the water gets too deep: the avatar falls in
    /// there and comes back where it stepped off.
    fn reachable(world: &VoxelWorld, from: IVec3, climb: i32) -> HashSet<IVec3> {
        let stands = |p: IVec3| world.is_solid(p - IVec3::Y) && !world.is_solid(p) && !world.is_solid(p + IVec3::Y);
        let deep = |p: IVec3| island::too_deep(world.surface(p.x, p.z));
        let mut seen = HashSet::from([from]);
        let mut queue = VecDeque::from([from]);
        while let Some(p) = queue.pop_front() {
            for d in [IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z] {
                let n = p + d;
                if deep(n) && !deep(p) {
                    continue;
                }
                let mut next = None;
                // Up: clear overhead from where it stands to where it lands.
                for up in (1..=climb).rev() {
                    let q = n + IVec3::Y * up;
                    if stands(q) && (1..=up + 1).all(|h| !world.is_solid(p + IVec3::Y * (h + 1))) {
                        next = Some(q);
                        break;
                    }
                }
                // Level, or walking off an edge and falling.
                if next.is_none() && !world.is_solid(n) && !world.is_solid(n + IVec3::Y) {
                    let mut q = n;
                    while q.y > 0 && !world.is_solid(q - IVec3::Y) {
                        q -= IVec3::Y;
                    }
                    if stands(q) {
                        next = Some(q);
                    }
                }
                if let Some(q) = next
                    && seen.insert(q)
                {
                    queue.push_back(q);
                }
            }
        }
        seen
    }

    /// The highest a jump lifts the avatar's feet on this planet, and so the highest block it can
    /// get onto.
    fn climb(layout: &Ch1Layout) -> i32 {
        let apex = crate::player::JUMP_SPEED.powi(2) / (2.0 * layout.g as f32);
        (apex.floor() as i32).max(1)
    }

    #[test]
    fn the_beam_and_its_pile_can_be_reached_from_the_start() {
        // A side-track open from the first moment: nothing of the way needs to wake for it.
        for seed in 0..12 {
            let layout = Ch1Layout::generate(seed);
            let (mut world, sites) = island::build(&layout, &Ch2Layout::generate(seed));
            settle(&mut world, &sites.way, [0, 0]);
            let reach = reachable(&world, sites.spawn.floor().as_ivec3(), climb(&layout));
            let beam = &sites.beam;
            let beside = |x: f32, dz: i32| IVec3::new(x.floor() as i32, GROUND, beam.row() + dz);
            assert!(reach.contains(&beside(beam.pivot.x + 3.0, 2)) && reach.contains(&beside(beam.pivot.x - 3.0, -2)), "seed {seed}");
            assert!(reach.contains(&(beam.console + IVec3::Z)), "seed {seed}: its console");
            for cell in &beam.pile {
                assert!([IVec3::X, IVec3::NEG_X, IVec3::Z, IVec3::NEG_Z].iter().any(|d| reach.contains(&(cell.with_y(GROUND) + *d))), "seed {seed}: the pile");
            }
        }
    }

    #[test]
    fn the_ledge_is_out_of_reach_until_the_ramp_rises() {
        for seed in 0..24 {
            let layout = Ch1Layout::generate(seed);
            let (mut world, sites) = island::build(&layout, &Ch2Layout::generate(seed));
            let climb = climb(&layout);
            let spawn = sites.spawn.floor().as_ivec3();
            let ledge = sites.channel_well;
            settle(&mut world, &sites.way, [2, 0]);
            assert!(!reachable(&world, spawn, climb).contains(&ledge), "seed {seed}: the ledge can be climbed before the ramp rises (climb {climb})");
            settle(&mut world, &sites.way, [3, 0]);
            assert!(reachable(&world, spawn, climb).contains(&ledge), "seed {seed}: the ramp does not lead onto the ledge");
            assert_eq!(ledge.y, GROUND + layout.ledge_h as i32);
        }
    }

    /// The channel keeps the castaway off the north island, where the platform and the tilting
    /// launcher are, until the casket is across and the bridge stands.
    #[test]
    fn the_north_island_is_out_of_reach_until_the_bridge_rises() {
        for seed in 0..24 {
            let layout = Ch1Layout::generate(seed);
            let (mut world, sites) = island::build(&layout, &Ch2Layout::generate(seed));
            let climb = climb(&layout);
            let spawn = sites.spawn.floor().as_ivec3();
            let platform = sites.channel_launch.at(layout.platform_centre, 0.0, GROUND as f32).floor().as_ivec3();
            let console = sites.stations[4] + IVec3::NEG_X;
            settle(&mut world, &sites.way, [3, 0]);
            let before = reachable(&world, spawn, climb);
            assert!(
                !before.contains(&platform) && !before.contains(&console),
                "seed {seed}: the north island can be reached before the bridge stands (climb {climb})"
            );
            settle(&mut world, &sites.way, [4, 0]);
            let after = reachable(&world, spawn, climb);
            assert!(after.contains(&platform), "seed {seed}: the bridge does not lead to the platform");
            assert!(after.contains(&console), "seed {seed}: the bridge does not lead to the tilting launcher's console");
        }
    }

    /// The seal stands in the castaway's way: the spine runs from coast to coast, and nothing goes
    /// round it or over it until the tiller is in the landing circle, even with the bridge up.
    #[test]
    fn the_skiff_is_out_of_reach_until_the_seal_sinks() {
        for seed in 0..24 {
            let layout = Ch1Layout::generate(seed);
            let (mut world, sites) = island::build(&layout, &Ch2Layout::generate(seed));
            let climb = climb(&layout);
            let spawn = sites.spawn.floor().as_ivec3();
            let yard = (sites.slipway + Vec3::Y * 0.5).floor().as_ivec3();
            settle(&mut world, &sites.way, [4, 0]);
            assert!(!reachable(&world, spawn, climb).contains(&yard), "seed {seed}: the skiff can be reached before the seal sinks (climb {climb})");
            settle(&mut world, &sites.way, [5, 0]);
            assert!(reachable(&world, spawn, climb).contains(&yard), "seed {seed}: the pass does not lead to the skiff");
        }
    }
}
