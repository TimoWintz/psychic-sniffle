//! Demonstrations and tests played out in the world.
//!
//! The outcome of a test is decided by `physics_core` at the moment of commit, and the path of every
//! demonstration body by `physics_core::demo`. This module only shows them: an object follows the
//! exact path until the judged event (the landing or the strike), and is then handed to the physics
//! engine, which bounces and settles it. Nothing the engine does can change the result.

use crate::carry::{Carry, DropLedge, QUARRY_STONE_SIZE, Slot};
use crate::island::{GROUND, LaunchSite, SEA_LEVEL, Sites};
use crate::meter::Meter;
use crate::player::OrbitCamera;
use crate::props::{self, Finishes, Vehicle};
use crate::ruler::Ruler;
use crate::state::{BuildWorld, Game, Mode, PUZZLES, PageEvent, RECHARGE_SECONDS, Ui, WorldEntity, not_paused};
use crate::voxel::VoxelWorld;
use avian3d::prelude::*;
use bevy::prelude::*;
use physics_core::ballistics::{Flight, Projectile};
use physics_core::demo::{DemoPlayback, Shot};
use physics_core::expr::evaluate;
use physics_core::first_light::{DemoStep, LightTest};
use physics_core::notebook::source;
use physics_core::progress::CommittedValue;
use physics_core::puzzle::{Ch1Layout, InputSource, Inputs, Outcome, Playback, PuzzleKind};
use physics_core::units::Quantity;

/// Something the interface asks the simulation to do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Request {
    /// Run a station's conceptual "Try it first" demonstration (free, repeatable, writes handbook
    /// pages; does not record instrument readings).
    Demo(usize),
    /// Run a station's built-in measuring instrument (free, repeatable): timing the crawler past
    /// the posts at the haul track.
    Measure(usize),
    /// Release a loose quarry drop-stone straight down from rest off a sea-cliff ledge (triggered
    /// directly in the world with F; free, repeatable, logs fall time only).
    DropStone(DropLedge),
    /// Commit the blueprint of a puzzle and run the test.
    Commit(usize),
}

/// Seconds the two demonstration bodies wait side by side before they go, so both can be seen.
const PAIR_HOLD: f32 = 0.7;
/// Colours of the two demonstration bodies and their trails.
const PAIR_COLOURS: [[f32; 3]; 2] = [[0.35, 0.85, 1.0], [1.0, 0.4, 0.75]];
/// Colour of a test's trail.
const TRAIL: [f32; 3] = [1.0, 0.85, 0.2];

enum Running {
    /// The conceptual strobe demonstration at the sea-cliff quarry: a flash marks a stone falling
    /// down the cliff face at each of `flashes`.
    Strobe {
        puzzle: usize,
        t: f32,
        flashes: Vec<f64>,
        shown: usize,
        guess: Option<usize>,
    },
    /// Dropping a loose quarry stone off either ledge with F: falls from rest to the bench or
    /// tidal slab and notes `t` in the notebook via Vernier's stopwatch.
    QuarryDrop {
        ledge: DropLedge,
        t: f32,
    },
    /// Two demonstration bodies fly their exact paths from a launch site.
    Pair {
        puzzle: usize,
        t: f32,
        shots: [Shot; 2],
        site: LaunchSite,
        offsets: [Vec3; 2],
        size: f32,
        landed: [bool; 2],
        guess: Option<usize>,
    },
    /// Verification drop from the outcrop overhang: the stone shutter leaves over the tidal slab's
    /// quartz socket slide open at `predicted` and either catch the counterweight or let it strike
    /// the closed stone.
    OverhangDrop {
        puzzle: usize,
        t: f32,
        predicted: f32,
        actual: f32,
        landed: bool,
        verdict: Verdict,
    },
    /// A launcher's load in flight; `landed` once it has been handed to the physics engine.
    Flight {
        puzzle: usize,
        t: f32,
        projectile: Projectile,
        flight: Flight,
        site: LaunchSite,
        landed: bool,
        verdict: Verdict,
    },
    Slide {
        puzzle: usize,
        t: f32,
        distance: f32,
        duration: f32,
        verdict: Verdict,
    },
    /// The conceptual demonstration at the haul track: cart and crawler set off at steady speeds
    /// with strobe afterimages.
    Pace {
        puzzle: usize,
        t: f32,
        flashes: Vec<f64>,
        shown: usize,
        guess: Option<usize>,
        run: Run,
        approach: Option<Approach>,
    },
    /// Timing the crawler solo past both timing posts with the station's stopwatch.
    TimeCrawler {
        t: f32,
        run: Run,
        approach: Option<Approach>,
    },
    /// The haul cart sent after the crawler, until it reaches it or the crawler rounds the east bend.
    Chase {
        puzzle: usize,
        t: f32,
        run: Run,
        coupled: bool,
        verdict: Verdict,
        approach: Option<Approach>,
    },
    /// A test or an experiment of chapter 1.2. What the current does is in `Sim::show`, for `circuitry`
    /// to draw.
    Light {
        puzzle: usize,
        t: f32,
        duration: f32,
        /// The test's verdict; `None` for an experiment.
        verdict: Option<Verdict>,
        guess: Option<usize>,
    },
}

/// What a circuit of chapter 1.2 is being taken through: kept while it plays, and until the camera turns
/// away from it.
#[derive(Clone, Debug)]
pub struct Show {
    pub kind: PuzzleKind,
    pub what: Shown,
    pub t: f32,
}

#[derive(Clone, Debug)]
pub enum Shown {
    Test(LightTest),
    Demo(Vec<DemoStep>),
}

impl Show {
    /// The step an experiment is at, and how long it has been there. Past the end, its last step.
    pub fn step(&self) -> Option<(usize, &DemoStep, f32)> {
        let Shown::Demo(steps) = &self.what else { return None };
        let mut from = 0.0;
        for (i, step) in steps.iter().enumerate() {
            if self.t < from + step.seconds as f32 || i + 1 == steps.len() {
                return Some((i, step, self.t - from));
            }
            from += step.seconds as f32;
        }
        None
    }
}

/// How close (in seconds at normal speed) the crawler may be to its trigger mark to walk there live
/// at 1x speed instead of fast-forwarding around the circuit.
const LIVE_APPROACH_SECONDS: f32 = 2.6;
/// Duration of the smooth fast-forward burst around the return loop (seconds).
const FAST_FORWARD_TIME: f32 = 1.6;
/// Final metres before the trigger mark walked at true 1x speed after a fast-forward.
const SETTLE_METRES: f32 = 1.2;

/// Smoothly walking the crawler from its live position around the circuit to a trigger mark without
/// teleporting: live 1x when already approaching, or a C1 raised-cosine fast-forward burst that
/// settles back to exact 1x before crossing the mark.
#[derive(Clone, Copy, Debug)]
struct Approach {
    start_u: f32,
    distance: f32,
    boost_dist: f32,
    boost_time: f32,
    total_time: f32,
    base_speed: f32,
    elapsed: f32,
}

impl Approach {
    fn new(from_u: f32, target_u: f32, perimeter: f32, base_speed: f32) -> Self {
        let distance = (target_u - from_u).rem_euclid(perimeter);
        if distance < 1e-3 {
            return Approach { start_u: from_u, distance: 0.0, boost_dist: 0.0, boost_time: 0.0, total_time: 0.0, base_speed, elapsed: 0.0 };
        }
        if distance <= LIVE_APPROACH_SECONDS * base_speed {
            return Approach { start_u: from_u, distance, boost_dist: 0.0, boost_time: 0.0, total_time: distance / base_speed, base_speed, elapsed: 0.0 };
        }
        let settle_dist = SETTLE_METRES.min(distance);
        let boost_dist = distance - settle_dist;
        let boost_time = (boost_dist / base_speed).min(FAST_FORWARD_TIME);
        let total_time = boost_time + settle_dist / base_speed;
        Approach { start_u: from_u, distance, boost_dist, boost_time, total_time, base_speed, elapsed: 0.0 }
    }

    /// Advance by `dt`, returning the crawler's new arc length `u` and, if the approach finished
    /// during this step, the remaining time to carry into the active run.
    fn advance(&mut self, dt: f32, perimeter: f32) -> (f32, Option<f32>) {
        self.elapsed += dt;
        if self.elapsed >= self.total_time {
            let leftover = (self.elapsed - self.total_time).max(0.0);
            return ((self.start_u + self.distance).rem_euclid(perimeter), Some(leftover));
        }
        let s = if self.boost_time > 0.0 && self.elapsed < self.boost_time {
            let tau = self.elapsed;
            let t_b = self.boost_time;
            let a = 2.0 * (self.boost_dist - self.base_speed * t_b) / t_b;
            self.base_speed * tau + a * (tau * 0.5 - t_b * (std::f32::consts::TAU * tau / t_b).sin() / (2.0 * std::f32::consts::TAU))
        } else {
            self.boost_dist + self.base_speed * (self.elapsed - self.boost_time)
        };
        ((self.start_u + s).rem_euclid(perimeter), None)
    }

    fn is_fast_forwarding(&self) -> bool {
        self.boost_time > 0.0 && self.elapsed < self.boost_time && self.boost_dist > self.base_speed * self.boost_time + 0.1
    }
}

/// The haul cart and the crawler on the move: both from their marks, each at its steady speed, for
/// `end` seconds.
#[derive(Clone, Copy)]
struct Run {
    cart_speed: f32,
    crawler_speed: f32,
    head_start: f32,
    end: f32,
}

impl Run {
    /// Where the cart's front coupler and the crawler's rear coupler are at `t`, along the track.
    fn at(&self, t: f32) -> (f32, f32) {
        let t = t.clamp(0.0, self.end);
        (self.cart_speed * t, self.head_start + self.crawler_speed * t)
    }
}

/// A judged attempt, kept back until the world has shown what happened.
#[derive(Clone)]
struct Verdict {
    outcome: Outcome,
}

/// How many previous test trails at the same station stay visible as faint ghost arcs.
const MAX_PAST_TRAILS: usize = 3;
/// Seconds the stopwatch confirmation toast stays visible after a measurement finishes.
const STOPWATCH_TOAST_SECONDS: f32 = 4.2;

/// Live phase of the on-screen stopwatch during a timed run.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StopwatchState {
    /// Armed at `0.00 s` while waiting for the crawler to cross timing post A.
    Armed,
    /// Counting live elapsed seconds during the timed window.
    Running(f64),
    /// Frozen on the final rounded stopwatch reading once the timed window ends.
    Stopped(f64),
}

/// Live stopwatch readout shown while a built-in measuring run plays out.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StopwatchCue {
    pub label: &'static str,
    pub state: StopwatchState,
}

/// Brief confirmation toast shown after a stopwatch reading finishes and is saved to the notebook.
#[derive(Clone, Debug, PartialEq)]
pub struct StopwatchToast {
    pub label: &'static str,
    pub var_name: String,
    pub reading: Quantity,
    pub is_new: bool,
    pub left: f32,
}

#[derive(Resource, Default)]
pub struct Sim {
    pub request: Option<Request>,
    running: Option<Running>,
    /// Paths of the last test or demonstration with their colours, drawn until the next one.
    pub trails: Vec<(Vec<Vec3>, [f32; 3])>,
    /// Whether `trails` currently holds a committed test trail (eligible to be archived as a ghost arc).
    trails_from_test: bool,
    /// Which puzzle `past_trails` (and `trails` when `trails_from_test`) belong to.
    trail_puzzle: Option<usize>,
    /// Faint ghost trails from earlier tests at the same station, oldest first.
    past_trails: Vec<Vec<Vec3>>,
    /// Where the strobe caught the test mass (its centre), drawn as ticks until the next release.
    strobe: Vec<Vec3>,
    /// Seconds until the camera stops watching the test.
    watch_left: f32,
    /// Where the moving object of the running test or experiment is.
    action: Option<Vec3>,
    /// Counts of completed quarry stone drops per ledge (read by Vernier to comment on each drop).
    pub low_drops: u32,
    pub cliff_drops: u32,
    /// Whether the last quarry stone drop gave a reading the notebook did not hold yet. The notebook
    /// is saved, so Vernier's first-drop remark is not repeated after a restart.
    pub last_drop_new: bool,
    /// Brief confirmation toast shown after a stopwatch reading finishes.
    pub stopwatch_toast: Option<StopwatchToast>,
    /// Tracks whether the rail cart and tiller have already transitioned to their post-solve places.
    relayed: Relayed,
    /// Live arc length (metres) of the crawler's centre along `Sites::crawler_circuit`.
    crawler_u: f32,
    /// What a circuit of chapter 1.2 is being taken through.
    show: Option<Show>,
    /// Whether the crawler is momentarily held stationary (coupled to the cart after a test, or
    /// parked under the transfer crane while it lifts the sight).
    crawler_paused: bool,
}

/// Instantaneous physical motion parameters used by continuous ambient audio loops.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct SimMotion {
    pub cart_speed: f32,
    pub cart_pos: Vec3,
    pub fall_speed: f32,
    pub fall_pos: Vec3,
    pub shutter_active: bool,
}

impl Sim {
    pub(crate) fn crawler_u(&self) -> f32 {
        self.crawler_u
    }

    pub(crate) fn motion_snapshot(&self, sites: &Sites, game: &Game) -> SimMotion {
        let g = game.layout.g as f32;
        if let Some((t, from)) = self.relayed.rolling {
            let u = (t / ROLL_ON).clamp(0.0, 1.0);
            let start = rest_pose(Prop::HaulCart, sites, game);
            let speed = (from.distance(start) / ROLL_ON) * 6.0 * u * (1.0 - u);
            let eased = u * u * (3.0 - 2.0 * u);
            return SimMotion { cart_speed: speed, cart_pos: from.lerp(start.with_y(from.y), eased), ..SimMotion::default() };
        }
        let Some(running) = &self.running else { return SimMotion::default() };
        match running {
            Running::Slide { t, distance, duration, .. } => {
                let u = (*t / *duration).clamp(0.0, 1.0);
                let speed = (distance.abs() / *duration) * 6.0 * u * (1.0 - u);
                SimMotion { cart_speed: speed, cart_pos: self.action.unwrap_or(sites.cart), ..SimMotion::default() }
            }
            Running::Pace { run, approach, .. } | Running::Chase { run, approach, .. } => {
                let speed = if approach.is_none() { run.cart_speed } else { 0.0 };
                SimMotion { cart_speed: speed, cart_pos: self.action.unwrap_or(sites.haul_start), ..SimMotion::default() }
            }
            Running::QuarryDrop { ledge, t } => {
                SimMotion { fall_speed: g * *t, fall_pos: self.action.unwrap_or_else(|| ledge.release(sites)), ..SimMotion::default() }
            }
            Running::OverhangDrop { t, predicted, actual, landed, verdict, .. } => {
                let a = shutter_open((*t - 0.015).max(0.0), *predicted, *actual, verdict.outcome.pass);
                let b = shutter_open(*t + 0.015, *predicted, *actual, verdict.outcome.pass);
                SimMotion {
                    fall_speed: if *landed { 0.0 } else { g * *t },
                    fall_pos: self.action.unwrap_or(sites.overhang_release),
                    shutter_active: (b - a).abs() > 0.02,
                    ..SimMotion::default()
                }
            }
            Running::Flight { t, projectile, flight, landed, .. } => {
                let fall_speed = if *t >= 0.35 && !*landed {
                    let ft = (*t - 0.35).clamp(0.0, flight.t as f32) as f64;
                    let (vx, vy) = projectile.vel(ft);
                    (vx * vx + vy * vy).sqrt() as f32
                } else {
                    0.0
                };
                SimMotion { fall_speed, fall_pos: self.action.unwrap_or(sites.channel_launch.origin), ..SimMotion::default() }
            }
            Running::Pair { t, shots, site, landed, .. } => {
                let fall_speed = if *t >= PAIR_HOLD && (!landed[0] || !landed[1]) {
                    let ft = (*t - PAIR_HOLD) as f64;
                    let (_, vy) = shots[0].projectile.vel(ft);
                    vy.abs() as f32
                } else {
                    0.0
                };
                SimMotion { fall_speed, fall_pos: self.action.unwrap_or(site.origin), ..SimMotion::default() }
            }
            Running::Strobe { t, .. } => SimMotion { fall_speed: g * *t, fall_pos: self.action.unwrap_or(sites.cliff_drop), ..SimMotion::default() },
            Running::TimeCrawler { .. } | Running::Light { .. } => SimMotion::default(),
        }
    }
    pub fn busy(&self) -> bool {
        self.running.is_some()
    }

    /// Whether the camera is still on a test that has ended.
    pub fn watching(&self) -> bool {
        self.watch_left > 0.0
    }

    /// The puzzle whose test is running, if one is (a demonstration or measurement is not a test).
    pub fn testing(&self) -> Option<usize> {
        match &self.running {
            Some(Running::OverhangDrop { puzzle, .. } | Running::Flight { puzzle, .. } | Running::Slide { puzzle, .. } | Running::Chase { puzzle, .. }) => {
                Some(*puzzle)
            }
            Some(Running::Light { puzzle, verdict, .. }) => verdict.as_ref().map(|_| *puzzle),
            Some(Running::Strobe { .. } | Running::QuarryDrop { .. } | Running::Pair { .. } | Running::Pace { .. } | Running::TimeCrawler { .. }) | None => {
                None
            }
        }
    }

    /// The circuit of chapter 1.2 that a test or an experiment is showing, if one is.
    pub fn show(&self) -> Option<&Show> {
        self.show.as_ref()
    }

    /// Where the object a test or an experiment moves is now, while one runs.
    pub fn action_point(&self) -> Option<Vec3> {
        self.running.as_ref().and(self.action)
    }

    /// The puzzle whose conceptual demonstration is running, if one is.
    pub fn demo(&self) -> Option<usize> {
        match &self.running {
            Some(Running::Strobe { puzzle, .. } | Running::Pair { puzzle, .. } | Running::Pace { puzzle, .. }) => Some(*puzzle),
            Some(Running::Light { puzzle, verdict: None, .. }) => Some(*puzzle),
            _ => None,
        }
    }

    /// Whether a built-in measuring run (crawler stopwatch or quarry stone drop) is under way.
    pub fn measuring(&self) -> bool {
        matches!(&self.running, Some(Running::QuarryDrop { .. } | Running::TimeCrawler { .. }))
    }

    /// Short status line shown while waiting for the continuously walking crawler to reach its
    /// trigger mark (either fast-forwarding around the loop or walking live into place).
    pub fn approach_cue(&self) -> Option<&'static str> {
        let approach = match &self.running {
            Some(Running::Pace { approach, .. } | Running::TimeCrawler { approach, .. } | Running::Chase { approach, .. }) => approach.as_ref()?,
            _ => return None,
        };
        Some(if approach.is_fast_forwarding() { "Fast-forwarding to next pass..." } else { "Waiting for crawler to reach its mark..." })
    }

    /// Live stopwatch reading while timing the crawler between posts or dropping a quarry stone.
    pub fn stopwatch_cue(&self, layout: &Ch1Layout) -> Option<StopwatchCue> {
        match &self.running {
            Some(Running::QuarryDrop { ledge, t }) => {
                let (label, total) = match ledge {
                    DropLedge::Low => ("Low step", layout.low_fall_time()),
                    DropLedge::Cliff => ("Cliff rim", layout.cliff_fall_time()),
                };
                Some(StopwatchCue { label, state: StopwatchState::Running((*t as f64).min(total)) })
            }
            Some(Running::TimeCrawler { t, run, approach }) if approach.is_none() => {
                let (post_a, post_b) = layout.posts();
                let pos = run.at(*t).1 as f64;
                let state = if pos < post_a as f64 {
                    StopwatchState::Armed
                } else if pos < post_b as f64 {
                    StopwatchState::Running((pos - post_a as f64) / layout.crawler_speed)
                } else {
                    StopwatchState::Stopped(layout.crawler_time())
                };
                Some(StopwatchCue { label: "Post A to post B", state })
            }
            _ => None,
        }
    }

    fn archive_current_test_trails(&mut self) {
        if !self.trails_from_test {
            return;
        }
        for (trail, _) in self.trails.drain(..) {
            if trail.len() >= 2 {
                self.past_trails.push(trail);
            }
        }
        if self.past_trails.len() > MAX_PAST_TRAILS {
            let drop = self.past_trails.len() - MAX_PAST_TRAILS;
            self.past_trails.drain(..drop);
        }
        self.trails_from_test = false;
    }

    /// Begin a new test trail at `puzzle`, archiving any previous test trail at the same station as
    /// a faint ghost arc so successive attempts can be compared in 3D.
    fn start_test_trail(&mut self, puzzle: usize, colour: [f32; 3]) {
        if self.trail_puzzle == Some(puzzle) {
            self.archive_current_test_trails();
        } else {
            self.past_trails.clear();
            self.trail_puzzle = Some(puzzle);
        }
        self.trails = vec![(Vec::new(), colour)];
        self.trails_from_test = true;
    }

    /// Begin measuring-instrument trails at `puzzle`, preserving any archived test ghost arcs from
    /// the same station without archiving the measurement trail itself.
    fn start_measure_trails(&mut self, puzzle: usize, trails: Vec<(Vec<Vec3>, [f32; 3])>) {
        if self.trail_puzzle == Some(puzzle) {
            self.archive_current_test_trails();
        } else {
            self.past_trails.clear();
            self.trail_puzzle = Some(puzzle);
        }
        self.trails = trails;
        self.trails_from_test = false;
    }

    /// Begin demonstration trails, clearing any archived test ghost arcs.
    fn start_demo_trails(&mut self, trails: Vec<(Vec<Vec3>, [f32; 3])>) {
        self.past_trails.clear();
        self.trail_puzzle = None;
        self.trails_from_test = false;
        self.trails = trails;
    }
}

/// The objects that tests move.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Prop {
    /// Smaller quarry drop-stone shown during the strobe demo or an F drop off either ledge.
    CliffMass,
    /// Heavy builders' counterweight hanging under the outcrop overhang.
    Counterweight,
    Casket,
    Tiller,
    /// The rail cart, on the tutorial's stretch of the line.
    Cart,
    /// The block the cart carries, while it is loaded: it rides on the cart.
    Cargo,
    /// The same cart once it has carried its block to the marker and gone on through the stone
    /// gate: the haul cart, behind its front coupler.
    HaulCart,
    /// The survey crawler, ahead of its rear coupler.
    Crawler,
}

/// One of the two sliding pale-stone shutter leaves covering the quartz socket on the tidal slab:
/// `-1.0` for the west leaf, `+1.0` for the east leaf.
#[derive(Component, Clone, Copy)]
struct ShutterLeaf(f32);

/// A body handed to the physics engine after a test; removed when its time is up.
#[derive(Component)]
struct Settling {
    left: f32,
    after: AfterSettling,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum AfterSettling {
    /// Removed, and the prop put back where it rests (on its launcher, or wherever a pass has left it).
    Restore(Prop),
    /// Removed, and the prop shown where the body came to rest (the casket beside the tilting
    /// launcher).
    Rest(Prop),
    /// Left where it came to rest (a load on its target).
    Stay,
    /// Removed (a demonstration body).
    Vanish,
}

/// A demonstration body while it follows its exact path.
#[derive(Component)]
struct DemoBody(usize);

/// A strobe flash at the sea-cliff quarry: kept until the next release.
#[derive(Component)]
struct StrobeMark;

#[derive(Resource)]
struct PropAssets {
    stone: Handle<StandardMaterial>,
    pair: [Handle<StandardMaterial>; 2],
    afterimage: Handle<StandardMaterial>,
    /// Smaller quarry drop-stone mesh (`QUARRY_STONE_SIZE`), used for strobe & ledge drops.
    quarry_stone: Handle<Mesh>,
    /// Counterweight mesh (`MASS_SIZE`), used for the outcrop overhang verification drop.
    mass: Handle<Mesh>,
    /// What the ledge launcher and the tilting launcher throw: the helm's casket and the tiller,
    /// each a stone body and its quartz, with the quartz's material.
    casket: (Handle<Mesh>, Handle<Mesh>, Handle<StandardMaterial>),
    tiller: (Handle<Mesh>, Handle<Mesh>, Handle<StandardMaterial>),
    /// The haul cart's and the crawler's shapes, for their afterimages.
    haul: [Vehicle; 2],
    /// A ring of foam, for where something falls into the water.
    ring: (Handle<Mesh>, Handle<StandardMaterial>),
}

/// A ring of foam spreading on the water where something fell in. It sinks out of sight as it
/// spreads.
#[derive(Component)]
struct Splash {
    age: f32,
    delay: f32,
}

/// How long a ring of foam spreads, and how wide it gets.
const SPLASH_TIME: f32 = 1.3;
const SPLASH_REACH: f32 = 3.2;

/// Whether a flight came down on the water rather than the ground.
fn on_water(flight: &Flight) -> bool {
    (flight.surface + Ch1Layout::WATER_DROP).abs() < 1e-9
}

/// Rings of foam where something falls into the water at `at`, and the water it throws up.
fn splash(commands: &mut Commands, assets: &PropAssets, at: Vec3) {
    crate::particles::burst(commands, crate::particles::Kind::Splash, at.with_y(SEA_LEVEL), 1.0);
    for delay in [0.0, 0.25] {
        commands.spawn((
            WorldEntity,
            Splash { age: 0.0, delay },
            Mesh3d(assets.ring.0.clone()),
            MeshMaterial3d(assets.ring.1.clone()),
            Transform::from_translation(at.with_y(SEA_LEVEL + 0.03)).with_scale(Vec3::splat(0.01)),
            bevy::light::NotShadowCaster,
        ));
    }
}

/// Rings of foam where the avatar fell into deep water.
fn splash_the_avatar(mut commands: Commands, assets: Res<PropAssets>, mut shore: ResMut<crate::player::Shore>) {
    if let Some(at) = shore.splash.take() {
        splash(&mut commands, &assets, at);
    }
}

/// Spread each ring of foam, sink it under the water as it fades, and clear it away.
fn spread_splashes(time: Res<Time>, mut commands: Commands, mut splashes: Query<(Entity, &mut Splash, &mut Transform)>) {
    for (entity, mut splash, mut transform) in &mut splashes {
        splash.age += time.delta_secs();
        let u = ((splash.age - splash.delay) / SPLASH_TIME).clamp(0.0, 1.0);
        if u >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        let reach = 0.3 + (SPLASH_REACH - 0.3) * (1.0 - (1.0 - u) * (1.0 - u));
        transform.scale = Vec3::splat(if splash.age < splash.delay { 0.01 } else { reach });
        transform.translation.y = SEA_LEVEL + 0.03 - 0.3 * ((u - 0.6) / 0.4).max(0.0);
    }
}

const MASS_SIZE: Vec3 = Vec3::new(0.8, 0.8, 0.8);
const STONE_SIZE: Vec3 = Vec3::splat(QUARRY_STONE_SIZE);
const CASKET_SIZE: Vec3 = Vec3::new(0.9, 0.9, 0.9);
pub const TILLER_SIZE: Vec3 = Vec3::new(2.4, 0.5, 0.5);
const CART_SIZE: Vec3 = Vec3::new(0.9, 0.7, 0.9);
const CARGO_SIZE: Vec3 = Vec3::new(0.8, 0.8, 0.8);
/// The haul cart and the crawler, as long along the track as the first number. The crawler's body
/// ends short of the buffer when its rear coupler is at the track's length.
const HAUL_CART_SIZE: Vec3 = Vec3::new(0.9, 0.7, 0.9);
const CRAWLER_SIZE: Vec3 = Vec3::new(1.4, 0.9, 0.9);

/// Centre of the haul cart with its front coupler `s` metres along the track.
fn haul_cart_centre(sites: &Sites, s: f32) -> Vec3 {
    sites.haul_at((s - HAUL_CART_SIZE.x / 2.0) as f64) + Vec3::Y * HAUL_CART_SIZE.y / 2.0
}

/// Centre of the crawler with its rear coupler `s` metres along the track.
fn crawler_centre(sites: &Sites, s: f32) -> Vec3 {
    sites.haul_at((s + CRAWLER_SIZE.x / 2.0) as f64) + Vec3::Y * CRAWLER_SIZE.y / 2.0
}

/// Transform of the crawler at arc length `u` around its closed stadium circuit.
fn crawler_pose(sites: &Sites, u: f32) -> Transform {
    let (ground, yaw) = sites.crawler_circuit.sample(u);
    Transform::from_translation(ground + Vec3::Y * CRAWLER_SIZE.y / 2.0).with_rotation(Quat::from_rotation_y(yaw))
}

/// Circuit arc length `u` corresponding to the crawler's rear coupler at `s` along the straight.
fn crawler_u_for_rear(sites: &Sites, s: f32) -> f32 {
    sites.crawler_circuit.u_for_straight(s + CRAWLER_SIZE.x / 2.0)
}

fn prop_size(prop: Prop) -> Vec3 {
    match prop {
        Prop::CliffMass => STONE_SIZE,
        Prop::Counterweight => MASS_SIZE,
        Prop::Casket => CASKET_SIZE,
        Prop::Tiller => TILLER_SIZE,
        Prop::Cart => CART_SIZE,
        Prop::Cargo => CARGO_SIZE,
        Prop::HaulCart => HAUL_CART_SIZE,
        Prop::Crawler => CRAWLER_SIZE,
    }
}

pub struct SimPlugin;

impl Plugin for SimPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Sim>().init_resource::<TerrainReshaped>().add_systems(BuildWorld, setup).add_systems(
            Update,
            (
                (
                    handle_requests,
                    advance,
                    walk_crawler,
                    pose_shutters,
                    settle,
                    recharge,
                    props::spin_wheels,
                    props::step_legs,
                    splash_the_avatar,
                    spread_splashes,
                )
                    .chain()
                    .run_if(in_state(Mode::Playing))
                    .run_if(not_paused),
                relay.run_if(not_paused),
                (draw_trail.run_if(in_state(Mode::Playing)), follow_launcher, ride_the_cart, reshape_terrain).chain(),
            )
                .chain(),
        );
    }
}

/// The physics engine's view of the island's blocks.
#[derive(Component)]
struct TerrainCollider;

/// Set when blocks of the island have come or gone for good (the way's stonework rising or sinking,
/// a new game putting it back to sleep), so the physics engine's view of the island is built again.
#[derive(Resource, Default)]
pub struct TerrainReshaped(pub bool);

fn reshape_terrain(mut commands: Commands, mut reshaped: ResMut<TerrainReshaped>, world: Res<VoxelWorld>, terrain: Single<Entity, With<TerrainCollider>>) {
    if !reshaped.0 {
        return;
    }
    reshaped.0 = false;
    commands.entity(*terrain).insert(Collider::voxels(Vec3::ONE, &world.exposed_blocks()));
}

/// How a prop rests when nothing is happening: where its centre is, and the tiller lying along its
/// launcher's line.
fn rest_transform(prop: Prop, sites: &Sites, game: &Game) -> Transform {
    let transform = Transform::from_translation(rest_pose(prop, sites, game));
    if prop == Prop::Tiller { transform.with_rotation(Quat::from_rotation_arc(Vec3::X, sites.ridge_launch.direction)) } else { transform }
}

/// Whether a prop is in the world when nothing is happening. The cart runs the tutorial's stretch
/// until it has carried its block to the marker, then waits past the stone gate as the haul cart;
/// the casket rides the ledge launcher, then rests on the platform it was thrown to; the tiller is on
/// the tilting launcher from the casket's landing until it is thrown into the circle (and from there
/// the skiff takes it).
fn shown(prop: Prop, game: &Game) -> bool {
    match prop {
        Prop::CliffMass | Prop::Cargo => false,
        Prop::Cart => !game.kind_solved(PuzzleKind::Rail),
        Prop::HaulCart => game.kind_solved(PuzzleKind::Rail),
        Prop::Tiller => game.kind_solved(PuzzleKind::Channel) && !game.kind_solved(PuzzleKind::Ridge),
        _ => true,
    }
}

/// Where a prop rests when nothing is happening: transform of its centre.
fn rest_pose(prop: Prop, sites: &Sites, game: &Game) -> Vec3 {
    let half = Vec3::Y * prop_size(prop).y / 2.0;
    match prop {
        Prop::CliffMass => sites.cliff_drop + half,
        Prop::Counterweight => sites.overhang_release + half,
        // Once it has crossed, on the platform beside the tilting launcher.
        Prop::Casket if game.kind_solved(PuzzleKind::Channel) => sites.channel_launch.at(game.layout.platform_centre, 0.0, GROUND as f32) + half,
        Prop::Casket | Prop::Tiller => launch_pose(prop, sites),
        Prop::Cart => sites.rail_start + half,
        Prop::Cargo => sites.rail_start + Vec3::Y * CART_SIZE.y + half,
        Prop::HaulCart => haul_cart_centre(sites, 0.0),
        Prop::Crawler => crawler_centre(sites, sites.crawler_start),
    }
}

/// Where a launcher's load sits before it is thrown: the casket on the ledge launcher's cradle,
/// which rides on the blocks in the jack frame, the tiller on the tilting launcher.
fn launch_pose(prop: Prop, sites: &Sites) -> Vec3 {
    let half = Vec3::Y * prop_size(prop).y / 2.0;
    match prop {
        Prop::Casket => sites.channel_launch.origin - sites.channel_launch.direction * 0.5 + half,
        _ => sites.ridge_launch.origin - sites.ridge_launch.direction * 1.5 + half,
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    world: Res<VoxelWorld>,
    sites: Res<Sites>,
    game: Res<Game>,
    trim: Res<crate::waking::MachineTrim>,
    mut sim: ResMut<Sim>,
) {
    sim.crawler_u = crawler_u_for_rear(&sites, sites.crawler_start);
    sim.crawler_paused = false;
    let solid = |materials: &mut Assets<StandardMaterial>, c: [f32; 3]| {
        materials.add(StandardMaterial { base_color: Color::srgb(c[0], c[1], c[2]), perceptual_roughness: 0.6, ..default() })
    };
    // The carts, the crawler, the test masses, the cart's block, the helm's casket and the tiller
    // are the builders': their pale stone, the crawler a weathered shade of it.
    let stone = crate::waking::stone(&mut materials);
    let crawler = solid(&mut materials, [0.72, 0.68, 0.58]);
    let finishes = Finishes::new(&mut materials);
    let crawler_quartz = crate::waking::lit_quartz(&mut materials);
    // The carts roll on stone wheels in the groove; the crawler walks, west along the haul track.
    let rail_cart = props::cart(&mut meshes, CART_SIZE, false);
    let haul_cart = props::cart(&mut meshes, HAUL_CART_SIZE, true);
    let crawler_shape = props::crawler(&mut meshes, CRAWLER_SIZE, sites.haul_direction.x.signum());
    // The casket's quartz band and the tiller's core light as their launchers wake.
    let [casket_body, casket_band] = props::casket(CASKET_SIZE).map(|m| meshes.add(m));
    let [tiller_shaft, tiller_core] = props::tiller(TILLER_SIZE).map(|m| meshes.add(m));
    let casket = (casket_body, casket_band, trim.0[3].clone());
    let tiller = (tiller_shaft, tiller_core, trim.0[4].clone());
    let quarry_quartz = trim.0[2].clone();
    for (prop, material) in [
        (Prop::CliffMass, stone.clone()),
        (Prop::Counterweight, stone.clone()),
        (Prop::Casket, stone.clone()),
        (Prop::Tiller, stone.clone()),
        (Prop::Cart, stone.clone()),
        (Prop::Cargo, stone.clone()),
        (Prop::HaulCart, stone.clone()),
        (Prop::Crawler, crawler),
    ] {
        let vehicle = match prop {
            Prop::Cart => Some(&rail_cart),
            Prop::HaulCart => Some(&haul_cart),
            Prop::Crawler => Some(&crawler_shape),
            _ => None,
        };
        let mesh = match prop {
            Prop::Casket => casket.0.clone(),
            Prop::Tiller => tiller.0.clone(),
            _ => vehicle.map_or_else(|| meshes.add(Cuboid::from_size(prop_size(prop))), |v| v.body.clone()),
        };
        let mut body = commands.spawn((
            WorldEntity,
            prop,
            Mesh3d(mesh),
            MeshMaterial3d(material.clone()),
            rest_transform(prop, &sites, &game),
            if shown(prop, &game) { Visibility::Visible } else { Visibility::Hidden },
        ));
        if prop == Prop::Counterweight {
            // A band of builders' quartz around the counterweight, lighting as the quarry wakes.
            let band = meshes.add(Cuboid::new(MASS_SIZE.x + 0.04, 0.14, MASS_SIZE.z + 0.04));
            body.with_child((Mesh3d(band), MeshMaterial3d(quarry_quartz.clone())));
        }
        if let Some(vehicle) = vehicle {
            // The cart's quartz is the supply rail's machine's, and sleeps and wakes with it. The
            // crawler never slept: it still walks its rounds, so its quartz is lit.
            let quartz = if prop == Prop::Crawler { crawler_quartz.clone() } else { trim.0[0].clone() };
            body.with_children(|parts| {
                vehicle.spawn_parts(parts, |paint| if paint == props::Paint::Trim { quartz.clone() } else { finishes.paint(&material, paint) }, true)
            });
        }
        if let Some((_, quartz, lit)) = match prop {
            Prop::Casket => Some(&casket),
            Prop::Tiller => Some(&tiller),
            _ => None,
        } {
            body.with_child((Mesh3d(quartz.clone()), MeshMaterial3d(lit.clone())));
        }
        if prop == Prop::Cargo {
            // The orange handle we painted on what can be carried: it comes off the cart again with F.
            let glow = materials.add(StandardMaterial { base_color: Color::srgb(1.0, 0.56, 0.10), emissive: LinearRgba::rgb(0.5, 0.2, 0.02), ..default() });
            let handle = meshes.add(Cuboid::new(0.5, 0.06, 0.12));
            body.with_child((Mesh3d(handle), MeshMaterial3d(glow), Transform::from_xyz(0.0, CARGO_SIZE.y / 2.0 + 0.03, 0.0)));
        }
        if prop == Prop::Crawler {
            // The launchers' sight rides on top until the crawler is caught.
            let [unit, lens] = crate::vessel::sight_parts(&mut meshes, &mut materials);
            let on_top = Transform::from_xyz(0.0, (CRAWLER_SIZE.y + crate::vessel::SIGHT_SIZE.y) / 2.0, 0.0);
            body.with_children(|crawler| {
                crawler.spawn((crate::vessel::Sight { riding: true }, unit.0, unit.1, on_top, Visibility::Inherited)).with_child(lens);
            });
        }
    }

    // The pale-stone davit arm projecting south off the outcrop pier above the counterweight, plus
    // a short stone suspension stem down to its top face (kept as entities so the cove water column
    // underneath stays unobstructed for deep-water rescue).
    commands.spawn((
        WorldEntity,
        Mesh3d(meshes.add(Cuboid::new(0.84, 0.62, 1.45))),
        MeshMaterial3d(stone.clone()),
        Transform::from_xyz(sites.overhang_release.x, sites.overhang_release.y + 1.35, sites.overhang_release.z - 0.35),
    ));
    commands.spawn((
        WorldEntity,
        Mesh3d(meshes.add(Cuboid::new(0.18, 0.45, 0.18))),
        MeshMaterial3d(stone.clone()),
        Transform::from_xyz(sites.overhang_release.x, sites.overhang_release.y + MASS_SIZE.y + 0.16, sites.overhang_release.z),
    ));

    // The waterline pale-stone shutter collar anchored to the sheer cliff face at SEA_LEVEL,
    // framing the open water well beneath the counterweight, plus the two sliding stone shutter
    // leaves that part at the player's predicted arrival time during the verification drop.
    let frame_fb = meshes.add(Cuboid::new(1.36, 0.22, 0.16));
    let frame_lr = meshes.add(Cuboid::new(0.16, 0.22, 1.36));
    let tie_beam = meshes.add(Cuboid::new(0.16, 0.20, 0.55));
    let collar_y = sites.overhang_socket.y - 0.04;
    for dz in [-0.62f32, 0.62] {
        commands.spawn((
            WorldEntity,
            Mesh3d(frame_fb.clone()),
            MeshMaterial3d(stone.clone()),
            Transform::from_xyz(sites.overhang_socket.x, collar_y, sites.overhang_socket.z + dz),
        ));
    }
    for dx in [-0.62f32, 0.62] {
        commands.spawn((
            WorldEntity,
            Mesh3d(frame_lr.clone()),
            MeshMaterial3d(stone.clone()),
            Transform::from_xyz(sites.overhang_socket.x + dx, collar_y, sites.overhang_socket.z),
        ));
        commands.spawn((
            WorldEntity,
            Mesh3d(tie_beam.clone()),
            MeshMaterial3d(stone.clone()),
            Transform::from_xyz(sites.overhang_socket.x + dx, collar_y, sites.overhang_socket.z - 0.78),
        ));
    }

    let leaf_mesh = meshes.add(Cuboid::new(SHUTTER_WIDTH, SHUTTER_HEIGHT, 1.08));
    let leaf_trim = meshes.add(Cuboid::new(0.08, SHUTTER_HEIGHT + 0.02, 1.1));
    let solved_gravity = game.kind_solved(PuzzleKind::Gravity);
    let initial_open = if solved_gravity { 1.0 } else { 0.0 };
    for sign in [-1.0f32, 1.0] {
        commands
            .spawn((
                WorldEntity,
                ShutterLeaf(sign),
                // Solid, so a counterweight that arrives while the leaves are shut rests on them,
                // and falls through once they part.
                RigidBody::Static,
                Collider::cuboid(SHUTTER_WIDTH, SHUTTER_HEIGHT, 1.08),
                Mesh3d(leaf_mesh.clone()),
                MeshMaterial3d(stone.clone()),
                Transform::from_translation(shutter_pose(sites.overhang_socket, sign, initial_open)),
            ))
            .with_child((
                Mesh3d(leaf_trim.clone()),
                MeshMaterial3d(quarry_quartz.clone()),
                Transform::from_xyz(-sign * (SHUTTER_WIDTH / 2.0 - 0.05), 0.0, 0.0),
            ));
    }

    // The physics engine's view of the island: every block anything could touch.
    commands.insert_resource(Gravity(Vec3::NEG_Y * game.layout.g as f32));
    commands.spawn((WorldEntity, TerrainCollider, RigidBody::Static, Collider::voxels(Vec3::ONE, &world.exposed_blocks()), Transform::default()));

    // Loose wreckage, left to the engine: it falls and settles where it will. Bent hull plating,
    // conduit, girder, a thruster bell and a console, thrown clear in the crash.
    for i in 0..10 {
        let offset = Vec3::new((i as f32 * 1.7) % 6.0 - 3.0, 3.0 + i as f32 * 0.9, (i as f32 * 2.3) % 5.0 - 6.5);
        let piece = props::debris(&mut meshes, &finishes, i);
        let turned = Quat::from_rotation_y(i as f32 * 1.3) * Quat::from_rotation_z(i as f32 * 0.7);
        commands
            .spawn((
                WorldEntity,
                RigidBody::Dynamic,
                piece.collider,
                Mesh3d(piece.mesh),
                MeshMaterial3d(piece.material),
                Transform::from_translation(sites.wreck + offset).with_rotation(turned),
            ))
            .with_children(|trim| {
                for (mesh, material, transform) in piece.trim {
                    trim.spawn((Mesh3d(mesh), MeshMaterial3d(material), transform));
                }
            });
    }
    // More of it lies where it was thrown clear: still, resting on the ground, a little larger than
    // the loose pieces. The loose pieces can land on it.
    const SCRAP_SCALE: f32 = 1.35;
    for (j, ground) in sites.scrap.iter().enumerate() {
        let piece = props::debris(&mut meshes, &finishes, j);
        let lift = Vec3::Y * piece.depth(&meshes) * SCRAP_SCALE;
        commands
            .spawn((
                WorldEntity,
                RigidBody::Static,
                piece.collider,
                Mesh3d(piece.mesh),
                MeshMaterial3d(piece.material),
                Transform::from_translation(*ground + lift).with_rotation(Quat::from_rotation_y(j as f32 * 2.1)).with_scale(Vec3::splat(SCRAP_SCALE)),
            ))
            .with_children(|trim| {
                for (mesh, material, transform) in piece.trim {
                    trim.spawn((Mesh3d(mesh), MeshMaterial3d(material), transform));
                }
            });
    }
    let unlit = |materials: &mut Assets<StandardMaterial>, c: [f32; 3]| {
        materials.add(StandardMaterial { base_color: Color::srgb(c[0], c[1], c[2]), unlit: true, ..default() })
    };
    let pair = PAIR_COLOURS.map(|c| unlit(&mut materials, c));
    let afterimage = materials.add(StandardMaterial { base_color: Color::srgba(1.0, 0.72, 0.25, 0.5), alpha_mode: AlphaMode::Blend, unlit: true, ..default() });
    commands.insert_resource(PropAssets {
        stone,
        pair,
        afterimage,
        quarry_stone: meshes.add(Cuboid::from_size(STONE_SIZE)),
        mass: meshes.add(Cuboid::from_size(MASS_SIZE)),
        casket,
        tiller,
        haul: [haul_cart, crawler_shape],
        ring: (
            meshes.add(Annulus::new(0.8, 1.0).mesh().resolution(40).build().rotated_by(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2))),
            materials.add(StandardMaterial { base_color: Color::srgb(0.9, 0.97, 1.0), unlit: true, ..default() }),
        ),
    });
}

/// Read the blueprint: evaluate each typed expression against the notebook, and read what is built
/// in the world.
pub fn read_blueprint(game: &Game, ui: &Ui, puzzle: usize) -> Result<(Inputs, Vec<CommittedValue>), String> {
    let mut inputs = Inputs::new();
    let mut values = Vec::new();
    let instance = game.instance(puzzle);
    let placed = instance.placed_inputs(game.placed(puzzle));
    for (i, spec) in instance.inputs().iter().enumerate() {
        if spec.source == InputSource::Placed {
            let quantity = placed[spec.key];
            values.push(CommittedValue { label: spec.label.to_string(), quantity, unit: spec.unit.to_string() });
            continue;
        }
        let text = ui.drafts[puzzle].get(i).map_or("", String::as_str);
        if text.trim().is_empty() {
            return Err(format!("{} hasn't been entered yet.", spec.label));
        }
        let quantity = evaluate(text, &game.save.notebook).map_err(|e| format!("{}: {e}", spec.label))?;
        inputs.insert(spec.key.to_string(), quantity);
        values.push(CommittedValue { label: spec.label.to_string(), quantity, unit: spec.unit.to_string() });
    }
    inputs.extend(placed);
    Ok((inputs, values))
}

/// A request the station has accepted: what the world is to show.
enum Accepted {
    Demo { puzzle: usize, playback: DemoPlayback, guess: Option<usize> },
    Measure { puzzle: usize, kind: PuzzleKind },
    DropStone(DropLedge),
    Commit { puzzle: usize, outcome: Outcome },
}

/// Whether a request runs: a demonstration needs its station awake; a commit is judged and may be
/// refused for free. Nothing in the world changes for a request that does not run, so the last
/// test's result stays where it can be looked at. A commit that runs has used its charge from this
/// moment (see [`Game::begin_test`]).
fn accept(game: &mut Game, ui: &mut Ui, request: Request) -> Option<Accepted> {
    match request {
        Request::Demo(puzzle) => {
            if !game.unlocked(puzzle) {
                return None;
            }
            let instance = game.instance(puzzle);
            if let Some(reason) = instance.demo_unready(game.placed(puzzle)) {
                ui.refusal = Some(reason);
                return None;
            }
            let playback = instance.demo_raised(game.placed(puzzle))?;
            // The guess counts only before the first run.
            let guess = if game.save.demo_watched(&game.def(puzzle).id) { None } else { ui.guess[puzzle] };
            Some(Accepted::Demo { puzzle, playback, guess })
        }
        Request::Measure(puzzle) => {
            if !game.unlocked(puzzle) {
                return None;
            }
            let kind = game.def(puzzle).kind;
            if kind != PuzzleKind::Chase {
                return None;
            }
            if game.instance(puzzle).measure_unready(game.placed(puzzle)).is_some() {
                return None;
            }
            Some(Accepted::Measure { puzzle, kind })
        }
        Request::DropStone(ledge) => game.unlocked(game.puzzle_of(PuzzleKind::Gravity)).then_some(Accepted::DropStone(ledge)),
        Request::Commit(puzzle) => {
            let (outcome, values) = judge_commit(game, ui, puzzle)?;
            game.begin_test(puzzle, values, outcome.clone());
            Some(Accepted::Commit { puzzle, outcome })
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn handle_requests(
    mut commands: Commands,
    mut sim: ResMut<Sim>,
    mut game: ResMut<Game>,
    mut ui: ResMut<Ui>,
    mut orbit: ResMut<OrbitCamera>,
    (mut ruler, mut meter): (ResMut<Ruler>, ResMut<Meter>),
    mut sites: ResMut<Sites>,
    assets: Res<PropAssets>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut props: Query<(&Prop, &mut Transform, &mut Visibility)>,
    settling: Query<(Entity, &Settling)>,
    marks: Query<Entity, With<StrobeMark>>,
) {
    let Some(request) = sim.request.take() else { return };
    if sim.busy() {
        return;
    }
    let Some(accepted) = accept(&mut game, &mut ui, request) else { return };
    sim.stopwatch_toast = None;
    sim.show = None;

    // Put back anything still lying around from the previous run, so each run starts loaded.
    for (entity, body) in &settling {
        if body.after != AfterSettling::Stay {
            commands.entity(entity).despawn();
        }
    }
    for (prop, mut transform, mut visibility) in &mut props {
        if *prop != Prop::Cargo && *prop != Prop::Crawler {
            *transform = rest_transform(*prop, &sites, &game);
            *visibility = if shown(*prop, &game) { Visibility::Visible } else { Visibility::Hidden };
        }
    }
    if sites.cart != sites.rail_start {
        sites.cart = sites.rail_start;
    }
    let ground = GROUND as f32;
    sim.running = Some(match accepted {
        Accepted::Demo { puzzle, playback, guess } => match playback {
            DemoPlayback::Strobe { .. } => {
                for mark in &marks {
                    commands.entity(mark).despawn();
                }
                sim.strobe.clear();
                sim.start_demo_trails(Vec::new());
                for (prop, mut transform, mut visibility) in &mut props {
                    if *prop == Prop::CliffMass {
                        transform.translation = sites.cliff_drop + Vec3::Y * STONE_SIZE.y / 2.0;
                        *visibility = Visibility::Visible;
                    }
                }
                orbit.frame_side_view(sites.cliff_landing, sites.cliff_drop, Vec3::X, false);
                Running::Strobe { puzzle, t: 0.0, flashes: playback.flash_times(), shown: 0, guess }
            }
            DemoPlayback::Pace { cart_speed, crawler_speed, head_start, duration, .. } => {
                for mark in &marks {
                    commands.entity(mark).despawn();
                }
                sim.strobe.clear();
                sim.crawler_paused = false;
                let run = Run { cart_speed: cart_speed as f32, crawler_speed: crawler_speed as f32, head_start: head_start as f32, end: duration as f32 };
                let (_, crawler_end) = run.at(run.end);
                frame_track(&mut orbit, &sites, crawler_end + CRAWLER_SIZE.x);
                sim.start_demo_trails(PAIR_COLOURS.iter().map(|c| (Vec::new(), *c)).collect());
                let target_u = crawler_u_for_rear(&sites, run.head_start);
                let approach = Approach::new(sim.crawler_u, target_u, sites.crawler_circuit.perimeter(), run.crawler_speed);
                Running::Pace {
                    puzzle,
                    t: 0.0,
                    flashes: playback.flash_times(),
                    shown: 0,
                    guess,
                    run,
                    approach: (approach.distance > 1e-3).then_some(approach),
                }
            }
            DemoPlayback::DropAndFire { dropped, fired } => {
                let site = sites.channel_launch;
                let low = site.at(0.0, dropped.flight.y, ground);
                orbit.frame_side_view(low, site.at(fired.flight.x, dropped.projectile.y0, ground), site.direction, false);
                let mesh = meshes.add(Cuboid::from_length(0.4));
                start_pair(&mut commands, &mut sim, &assets, puzzle, mesh, [dropped, fired], site, 0.4, guess)
            }
            DemoPlayback::TwoAngles { flat, steep } => {
                let site = sites.ridge_launch;
                let (_, _, apex) = steep.projectile.apex();
                orbit.frame_side_view(site.at(-2.0, 0.0, ground), site.at(steep.flight.x + 2.0, apex, ground), site.direction, false);
                let mesh = meshes.add(Cuboid::from_length(0.3));
                start_pair(&mut commands, &mut sim, &assets, puzzle, mesh, [flat, steep], site, 0.3, guess)
            }
            DemoPlayback::Circuit { steps } => {
                ruler.put_away();
                meter.put_away();
                sim.start_demo_trails(Vec::new());
                let kind = game.def(puzzle).kind;
                crate::stations::frame_station_view(&mut orbit, kind, &game, &sites, false);
                let duration = steps.iter().map(|s| s.seconds).sum::<f64>() as f32;
                sim.show = Some(Show { kind, what: Shown::Demo(steps), t: 0.0 });
                Running::Light { puzzle, t: 0.0, duration, verdict: None, guess }
            }
        },
        Accepted::Measure { puzzle, kind } => match kind {
            PuzzleKind::Chase => {
                for mark in &marks {
                    commands.entity(mark).despawn();
                }
                sim.strobe.clear();
                sim.crawler_paused = false;
                let l = &game.layout;
                let (post_a, post_b) = l.posts();
                let head_start = l.head_start as f32;
                let crawler_speed = l.crawler_speed as f32;
                let perimeter = sites.crawler_circuit.perimeter();
                let u_post_a = crawler_u_for_rear(&sites, post_a as f32);
                let dist_to_a = (u_post_a - sim.crawler_u).rem_euclid(perimeter);
                // If the crawler is already on the straight between its mark and Post A, time it
                // live right away without looping around the circuit first.
                let (run_start, approach) = if dist_to_a <= (post_a - l.head_start) as f32 {
                    (post_a as f32 - dist_to_a, None)
                } else {
                    let target_u = crawler_u_for_rear(&sites, head_start);
                    let a = Approach::new(sim.crawler_u, target_u, perimeter, crawler_speed);
                    (head_start, (a.distance > 1e-3).then_some(a))
                };
                let end = (post_b as f32 + physics_core::demo::PACE_OVERRUN as f32 - run_start) / crawler_speed;
                let run = Run { cart_speed: 0.0, crawler_speed, head_start: run_start, end };
                let (_, crawler_end) = run.at(run.end);
                frame_track(&mut orbit, &sites, crawler_end + CRAWLER_SIZE.x);
                sim.start_measure_trails(puzzle, vec![(Vec::new(), PAIR_COLOURS[1])]);
                Running::TimeCrawler { t: 0.0, run, approach }
            }
            _ => unreachable!("only Chase accepts Request::Measure"),
        },
        Accepted::DropStone(ledge) => {
            for mark in &marks {
                commands.entity(mark).despawn();
            }
            sim.strobe.clear();
            let gravity = game.puzzle_of(PuzzleKind::Gravity);
            sim.start_measure_trails(gravity, Vec::new());
            let release = ledge.release(&sites);
            let landing = ledge.landing(&sites);
            for (prop, mut transform, mut visibility) in &mut props {
                if *prop == Prop::CliffMass {
                    transform.translation = release + Vec3::Y * STONE_SIZE.y / 2.0;
                    *visibility = Visibility::Visible;
                }
            }
            match ledge {
                DropLedge::Low => orbit.frame_side_view(landing - Vec3::Y * 1.0, release + Vec3::Y * 1.5, Vec3::X, false),
                DropLedge::Cliff => orbit.frame_side_view(landing, release, Vec3::X, false),
            }
            Running::QuarryDrop { ledge, t: 0.0 }
        }
        Accepted::Commit { puzzle, outcome } => {
            ruler.put_away();
            meter.put_away();
            let instance = game.instance(puzzle);
            // A run of the tutorial after it is solved fetches the cart back down the line for it.
            if instance.kind == PuzzleKind::Rail {
                for (prop, _, mut visibility) in &mut props {
                    match prop {
                        Prop::Cart => *visibility = Visibility::Visible,
                        Prop::HaulCart => *visibility = Visibility::Hidden,
                        _ => {}
                    }
                }
            }
            // The verdict exists now, but it is shown only when the test has played out.
            ui.results[puzzle] = None;
            sim.start_test_trail(puzzle, TRAIL);
            let verdict = Verdict { outcome: outcome.clone() };
            match outcome.playback {
                Playback::Drop { predicted_time, actual_time, .. } => {
                    for (prop, mut transform, mut visibility) in &mut props {
                        if *prop == Prop::Counterweight {
                            transform.translation = rest_pose(Prop::Counterweight, &sites, &game);
                            *visibility = Visibility::Visible;
                        }
                    }
                    orbit.frame_side_view(sites.overhang_socket, sites.overhang_release, Vec3::X, false);
                    Running::OverhangDrop { puzzle, t: 0.0, predicted: predicted_time as f32, actual: actual_time as f32, landed: false, verdict }
                }
                Playback::Flight { projectile, flight } => {
                    let site = if instance.kind == PuzzleKind::Channel { sites.channel_launch } else { sites.ridge_launch };
                    // The box holds the release, the top of the arc and the landing. A launch that
                    // climbs has its top halfway along, so all three are needed.
                    let (_, apex_x, apex_y) = projectile.apex();
                    let points = [site.at(0.0, projectile.y0, ground), site.at(apex_x, apex_y, ground), site.at(flight.x, flight.y, ground)];
                    let (low, high) = crate::stations::bounds(&points);
                    orbit.frame_side_view(low, high, site.direction, false);
                    Running::Flight { puzzle, t: 0.0, projectile, flight, site, landed: false, verdict }
                }
                Playback::Chase { cart_speed, crawler_speed, head_start, t } => {
                    // The experiment's afterimages would stand on the track the test runs along.
                    for mark in &marks {
                        commands.entity(mark).despawn();
                    }
                    sim.crawler_paused = false;
                    let run = Run { cart_speed: cart_speed as f32, crawler_speed: crawler_speed as f32, head_start: head_start as f32, end: t as f32 };
                    let (_, crawler_end) = run.at(run.end);
                    frame_track(&mut orbit, &sites, crawler_end.max(game.layout.transfer_at as f32) + CRAWLER_SIZE.x);
                    let coupled = verdict.outcome.headline != "Never caught it";
                    let target_u = crawler_u_for_rear(&sites, run.head_start);
                    let approach = Approach::new(sim.crawler_u, target_u, sites.crawler_circuit.perimeter(), run.crawler_speed);
                    Running::Chase { puzzle, t: 0.0, run, coupled, verdict, approach: (approach.distance > 1e-3).then_some(approach) }
                }
                Playback::Slide { distance } => {
                    let reach = distance.max(game.layout.rail_target as f64) as f32;
                    orbit.frame_side_view(sites.rail_start, sites.rail_start + Vec3::new(reach, 2.0, 0.0), Vec3::X, false);
                    let duration = 1.0 + distance as f32 / 6.0;
                    Running::Slide { puzzle, t: 0.0, distance: distance as f32, duration, verdict }
                }
                Playback::Light(test) => {
                    crate::stations::frame_station_view(&mut orbit, instance.kind, &game, &sites, false);
                    let duration = test.duration() as f32;
                    sim.show = Some(Show { kind: instance.kind, what: Shown::Test(test), t: 0.0 });
                    Running::Light { puzzle, t: 0.0, duration, verdict: Some(verdict), guess: None }
                }
            }
        }
    });
}

/// Look at the haul track from the side, from just behind the cart's start to `reach` metres along it.
fn frame_track(orbit: &mut OrbitCamera, sites: &Sites, reach: f32) {
    let (min, max, along) = crate::stations::haul_view(sites, reach);
    orbit.frame_side_view(min, max, along, false);
}

/// Put the haul cart and the crawler where a run has them at `t`. Returns where the action is: between
/// the two, which is where the eye should be.
fn place_haul(sites: &Sites, run: &Run, t: f32, props: &mut Query<(&Prop, &mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>)>) -> Vec3 {
    let (cart, crawler) = run.at(t);
    let (cart, crawler) = (haul_cart_centre(sites, cart), crawler_centre(sites, crawler));
    for (prop, mut transform, _, _) in props.iter_mut() {
        match prop {
            Prop::HaulCart => *transform = Transform::from_translation(cart),
            Prop::Crawler => *transform = Transform::from_translation(crawler),
            _ => {}
        }
    }
    (cart + crawler) / 2.0
}

/// Place only the crawler along its closed circuit at arc length `u` (used during approach and
/// ambient walking). Returns its centre.
fn place_crawler_on_circuit(sites: &Sites, u: f32, props: &mut Query<(&Prop, &mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>)>) -> Vec3 {
    let pose = crawler_pose(sites, u);
    for (prop, mut transform, _, _) in props.iter_mut() {
        if *prop == Prop::Crawler {
            *transform = pose;
        }
    }
    pose.translation
}

/// Keep the survey crawler walking its stadium circuit continuously whenever no haul-track run is
/// driving it. It pauses briefly when coupled to the haul cart after a test, and stays under the
/// transfer crane until the crane lifts the sight off its back; otherwise it walks indefinitely.
fn walk_crawler(
    time: Res<Time>,
    game: Res<Game>,
    sites: Res<Sites>,
    waking: Res<crate::waking::Waking>,
    mut sim: ResMut<Sim>,
    mut props: Query<(&Prop, &mut Transform)>,
) {
    if matches!(sim.running, Some(Running::Pace { .. } | Running::TimeCrawler { .. } | Running::Chase { .. })) {
        return;
    }
    let waiting_for_crane = game.kind_solved(PuzzleKind::Chase) && !waking.sight_is_off();
    if sim.crawler_paused {
        if !sim.watching() && !waiting_for_crane {
            sim.crawler_paused = false;
        } else {
            return;
        }
    }
    let dt = time.delta_secs();
    let speed = game.layout.crawler_speed as f32;
    let perimeter = sites.crawler_circuit.perimeter();
    sim.crawler_u = (sim.crawler_u + speed * dt).rem_euclid(perimeter);
    let pose = crawler_pose(&sites, sim.crawler_u);
    for (prop, mut transform) in &mut props {
        if *prop == Prop::Crawler {
            *transform = pose;
        }
    }
}

/// A commit at a station, up to the verdict: refused for free (the reason goes to `ui.refusal`), or
/// judged, with the values committed. Nothing is recorded yet: that waits until the test has played
/// out in the world.
pub fn judge_commit(game: &mut Game, ui: &mut Ui, puzzle: usize) -> Option<(Outcome, Vec<CommittedValue>)> {
    ui.refusal = None;
    ui.commits_tried = ui.commits_tried.wrapping_add(1);
    if !game.unlocked(puzzle) {
        return None;
    }
    let instance = game.instance(puzzle);
    // What has to stand in the world comes first (the cart's cargo). Refused for it, nothing typed
    // has been committed, so no page is written.
    if let Some(reason) = instance.unready(game.placed(puzzle)) {
        ui.refusal = Some(reason);
        return None;
    }
    // A first value committed here may write a page, whether it is tested or refused.
    if ui.drafts[puzzle].iter().any(|d| !d.trim().is_empty()) && game.find_pages(ui, puzzle, PageEvent::Commit) > 0 {
        game.persist();
    }
    if game.charges_left(puzzle) == 0 {
        ui.refusal = Some("The station is recharging.".into());
        return None;
    }
    let (inputs, values) = match read_blueprint(game, ui, puzzle) {
        Ok(read) => read,
        Err(problem) => {
            ui.refusal = Some(problem);
            return None;
        }
    };
    // Wrong dimensions and impossible settings are refused here, before a charge is used.
    match instance.evaluate(&inputs) {
        Ok(outcome) => Some((outcome, values)),
        Err(problem) => {
            ui.refusal = Some(problem.to_string());
            None
        }
    }
}

/// Set two demonstration bodies at the launch site, side by side inside the launch line's block row.
#[allow(clippy::too_many_arguments)]
fn start_pair(
    commands: &mut Commands,
    sim: &mut Sim,
    assets: &PropAssets,
    puzzle: usize,
    mesh: Handle<Mesh>,
    shots: [Shot; 2],
    site: LaunchSite,
    size: f32,
    guess: Option<usize>,
) -> Running {
    let across = site.direction.cross(Vec3::Y).normalize();
    let offsets = [across * 0.22, -across * 0.22];
    let ground = GROUND as f32;
    sim.start_demo_trails(PAIR_COLOURS.iter().map(|c| (Vec::new(), *c)).collect());
    for (k, shot) in shots.iter().enumerate() {
        let (x, y) = shot.projectile.pos(0.0);
        commands.spawn((
            WorldEntity,
            DemoBody(k),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(assets.pair[k].clone()),
            Transform::from_translation(site.at(x, y, ground) + offsets[k] + Vec3::Y * size / 2.0),
        ));
    }
    Running::Pair { puzzle, t: 0.0, shots, site, offsets, size, landed: [false; 2], guess }
}

/// A demonstration has played out: keep the guess, write its pages.
fn finish_demo(game: &mut Game, ui: &mut Ui, puzzle: usize, guess: Option<usize>) {
    let id = game.def(puzzle).id.clone();
    game.save.record_demo(&id, guess);
    game.find_pages(ui, puzzle, PageEvent::Demo);
    game.persist();
}

/// Give a body to the physics engine with the velocity it has at the judged moment.
/// Hand a body over to the physics engine: `mesh` inside a box of `size`, moving at `velocity`.
fn hand_over(
    commands: &mut Commands,
    mesh: Handle<Mesh>,
    size: Vec3,
    centre: Vec3,
    velocity: Vec3,
    material: Handle<StandardMaterial>,
    after: AfterSettling,
) -> Entity {
    commands
        .spawn((
            WorldEntity,
            RigidBody::Dynamic,
            Collider::cuboid(size.x, size.y, size.z),
            LinearVelocity(velocity),
            AngularVelocity(Vec3::new(0.3, 0.2, -1.2)),
            Restitution::new(0.25),
            Friction::new(0.8),
            Mesh3d(mesh),
            MeshMaterial3d(material),
            Transform::from_translation(centre),
            Settling { left: 6.0, after },
        ))
        .id()
}

/// Height fallen from rest after `t` seconds, stopping at `limit`.
fn fallen(g: f32, t: f32, limit: f32) -> f32 {
    (0.5 * g * t * t).min(limit)
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn advance(
    time: Res<Time>,
    mut commands: Commands,
    assets: Res<PropAssets>,
    mut sim: ResMut<Sim>,
    mut game: ResMut<Game>,
    mut ui: ResMut<Ui>,
    mut orbit: ResMut<OrbitCamera>,
    mut sites: ResMut<Sites>,
    mut props: Query<(&Prop, &mut Transform, &mut Visibility, &MeshMaterial3d<StandardMaterial>)>,
    mut bodies: Query<(Entity, &DemoBody, &mut Transform), Without<Prop>>,
    camera: Single<&Transform, (With<Camera3d>, Without<Prop>, Without<DemoBody>)>,
    mut cues: Option<ResMut<Messages<crate::audio::Sound>>>,
) {
    let dt = time.delta_secs();
    let g = game.layout.g as f32;
    let ground = GROUND as f32;

    if let Some(toast) = &mut sim.stopwatch_toast {
        toast.left -= dt;
        if toast.left <= 0.0 {
            sim.stopwatch_toast = None;
        }
    }

    // Let go of the camera a little after a test or an experiment ends (and only then: anything else
    // that points the camera keeps it). At an open station it goes back to the station's view.
    if sim.running.is_none() && sim.watch_left > 0.0 {
        sim.watch_left -= dt;
        if sim.watch_left <= 0.0 {
            sim.show = None;
            match ui.station {
                Some(station) => crate::stations::look_at_station(&mut orbit, &game, &sites, station),
                None => orbit.release_view(),
            }
        }
    }
    sim.action = None;
    let Some(mut running) = sim.running.take() else { return };

    let mut finished: Option<(usize, Verdict)> = None;

    match &mut running {
        Running::Strobe { puzzle, t, flashes, shown, guess } => {
            *t += dt;
            let height = game.layout.cliff_drop_h() as f32;
            let fall_time = (2.0 * height / g).sqrt();
            let start = sites.cliff_drop + Vec3::Y * STONE_SIZE.y / 2.0;
            // Each flash leaves an afterimage of the quarry stone and a tick beside its path.
            while *shown < flashes.len() && *t >= flashes[*shown] as f32 {
                let below = fallen(g, flashes[*shown] as f32, height);
                let centre = start - Vec3::Y * below;
                commands.spawn((
                    WorldEntity,
                    StrobeMark,
                    Mesh3d(assets.quarry_stone.clone()),
                    MeshMaterial3d(assets.afterimage.clone()),
                    Transform::from_translation(centre),
                ));
                sim.strobe.push(centre);
                let (gain, pan) = crate::audio::spatial_pan(&camera, centre, 5.0, 40.0);
                crate::audio::emit_at(cues.as_deref_mut(), crate::audio::Cue::StrobeTick { index: *shown, pan }, gain);
                *shown += 1;
            }
            for (prop, mut transform, mut visibility, material) in &mut props {
                if *prop != Prop::CliffMass {
                    continue;
                }
                transform.translation = start - Vec3::Y * fallen(g, *t, height);
                sim.action = Some(transform.translation);
                if *t >= fall_time {
                    *visibility = Visibility::Hidden;
                    splash(&mut commands, &assets, sites.cliff_landing);
                    let (gain, pan) = crate::audio::spatial_pan(&camera, sites.cliff_landing, 6.0, 45.0);
                    crate::audio::emit_at(cues.as_deref_mut(), crate::audio::Cue::WaterPlunge { strength: 0.78, pan }, gain);
                    hand_over(
                        &mut commands,
                        assets.quarry_stone.clone(),
                        STONE_SIZE,
                        transform.translation,
                        Vec3::NEG_Y * g * fall_time,
                        material.0.clone(),
                        AfterSettling::Vanish,
                    );
                }
            }
            if *t >= fall_time {
                let (puzzle, guess) = (*puzzle, *guess);
                finish_demo(&mut game, &mut ui, puzzle, guess);
                sim.running = None;
                sim.watch_left = 2.5;
                return;
            }
        }
        Running::QuarryDrop { ledge, t } => {
            *t += dt;
            let release = ledge.release(&sites);
            let landing = ledge.landing(&sites);
            let height = (release.y - landing.y).max(0.1);
            let fall_time = (2.0 * height / g).sqrt();
            let start = release + Vec3::Y * STONE_SIZE.y / 2.0;
            for (prop, mut transform, mut visibility, material) in &mut props {
                if *prop != Prop::CliffMass {
                    continue;
                }
                transform.translation = start - Vec3::Y * fallen(g, *t, height);
                sim.action = Some(transform.translation);
                if *t >= fall_time {
                    *visibility = Visibility::Hidden;
                    let (gain, pan) = crate::audio::spatial_pan(&camera, landing, 5.0, 40.0);
                    match ledge {
                        DropLedge::Low => {
                            crate::particles::burst(&mut commands, crate::particles::Kind::Dust, landing, 0.9);
                            crate::audio::emit_at(cues.as_deref_mut(), crate::audio::Cue::StoneImpact { strength: 0.55, pitch: 1.3, pan }, gain);
                        }
                        DropLedge::Cliff => {
                            splash(&mut commands, &assets, landing);
                            crate::audio::emit_at(cues.as_deref_mut(), crate::audio::Cue::WaterPlunge { strength: 0.78, pan }, gain);
                        }
                    }
                    hand_over(
                        &mut commands,
                        assets.quarry_stone.clone(),
                        STONE_SIZE,
                        transform.translation,
                        Vec3::NEG_Y * g * fall_time,
                        material.0.clone(),
                        AfterSettling::Vanish,
                    );
                }
            }
            if *t >= fall_time {
                let ledge = *ledge;
                let (var_name, reading, is_new) = note_quarry_drop(&mut game, ledge);
                sim.last_drop_new = is_new;
                sim.stopwatch_toast = Some(StopwatchToast {
                    label: match ledge {
                        DropLedge::Low => "Low step",
                        DropLedge::Cliff => "Cliff rim",
                    },
                    var_name,
                    reading,
                    is_new,
                    left: STOPWATCH_TOAST_SECONDS,
                });
                game.persist();
                match ledge {
                    DropLedge::Low => sim.low_drops += 1,
                    DropLedge::Cliff => sim.cliff_drops += 1,
                }
                sim.running = None;
                sim.watch_left = 1.6;
                return;
            }
        }
        Running::Pace { puzzle, t, flashes, shown, guess, run, approach } => {
            let mut active_dt = dt;
            if let Some(a) = approach.as_mut() {
                let (u, leftover) = a.advance(dt, sites.crawler_circuit.perimeter());
                sim.crawler_u = u;
                sim.action = Some(place_crawler_on_circuit(&sites, u, &mut props));
                match leftover {
                    Some(rem) => {
                        *approach = None;
                        active_dt = rem;
                    }
                    None => {
                        sim.running = Some(running);
                        return;
                    }
                }
            }
            *t += active_dt;
            // Each flash leaves an afterimage of both, side by side in time along the track.
            while *shown < flashes.len() && *t >= flashes[*shown] as f32 {
                let (cart, crawler) = run.at(flashes[*shown] as f32);
                for (mesh, centre) in [(0, haul_cart_centre(&sites, cart)), (1, crawler_centre(&sites, crawler))] {
                    let shape = &assets.haul[mesh];
                    let ghost = assets.afterimage.clone();
                    commands
                        .spawn((StrobeMark, Mesh3d(shape.body.clone()), MeshMaterial3d(ghost.clone()), Transform::from_translation(centre)))
                        .with_children(|parts| shape.spawn_parts(parts, |_| ghost.clone(), false));
                }
                let (gain, pan) = crate::audio::spatial_pan(&camera, haul_cart_centre(&sites, cart), 5.0, 45.0);
                crate::audio::emit_at(cues.as_deref_mut(), crate::audio::Cue::StrobeTick { index: *shown, pan }, gain);
                *shown += 1;
            }
            let (cart, crawler) = run.at(*t);
            sim.crawler_u = crawler_u_for_rear(&sites, crawler);
            for (k, s) in [cart, crawler].into_iter().enumerate() {
                if let Some((trail, _)) = sim.trails.get_mut(k) {
                    trail.push(sites.haul_at(s as f64) + Vec3::Y * 0.05);
                }
            }
            sim.action = Some(place_haul(&sites, run, *t, &mut props));
            if *t >= run.end {
                let (puzzle, guess) = (*puzzle, *guess);
                finish_demo(&mut game, &mut ui, puzzle, guess);
                sim.crawler_paused = false;
                sim.running = None;
                sim.watch_left = 2.5;
                return;
            }
        }
        Running::TimeCrawler { t, run, approach } => {
            let mut active_dt = dt;
            if let Some(a) = approach.as_mut() {
                let (u, leftover) = a.advance(dt, sites.crawler_circuit.perimeter());
                sim.crawler_u = u;
                sim.action = Some(place_crawler_on_circuit(&sites, u, &mut props));
                match leftover {
                    Some(rem) => {
                        *approach = None;
                        active_dt = rem;
                    }
                    None => {
                        sim.running = Some(running);
                        return;
                    }
                }
            }
            *t += active_dt;
            let (_, crawler) = run.at(*t);
            sim.crawler_u = crawler_u_for_rear(&sites, crawler);
            if let Some((trail, _)) = sim.trails.first_mut() {
                trail.push(sites.haul_at(crawler as f64) + Vec3::Y * 0.05);
            }
            let pos = crawler_centre(&sites, crawler);
            for (prop, mut transform, _, _) in props.iter_mut() {
                if *prop == Prop::Crawler {
                    *transform = Transform::from_translation(pos);
                }
            }
            sim.action = Some(pos);
            if *t >= run.end {
                let (var_name, reading, is_new) = note_crawler(&mut game);
                sim.stopwatch_toast = Some(StopwatchToast { label: "Post A to post B", var_name, reading, is_new, left: STOPWATCH_TOAST_SECONDS });
                game.persist();
                sim.crawler_paused = false;
                sim.running = None;
                sim.watch_left = 2.0;
                return;
            }
        }
        Running::Chase { puzzle, t, run, coupled, verdict, approach } => {
            let mut active_dt = dt;
            if let Some(a) = approach.as_mut() {
                let (u, leftover) = a.advance(dt, sites.crawler_circuit.perimeter());
                sim.crawler_u = u;
                sim.action = Some(place_crawler_on_circuit(&sites, u, &mut props));
                match leftover {
                    Some(rem) => {
                        *approach = None;
                        active_dt = rem;
                    }
                    None => {
                        sim.running = Some(running);
                        return;
                    }
                }
            }
            // Both run at their steady speeds from the moment the crawler crosses its mark: no
            // easing. When coupled, both hold briefly so the meeting point can be seen; when the
            // cart never catches it, the crawler keeps walking right round the east bend.
            *t += active_dt;
            let (cart, crawler) = run.at(*t);
            sim.crawler_u = crawler_u_for_rear(&sites, crawler);
            if let Some((trail, _)) = sim.trails.first_mut() {
                trail.push(sites.haul_at(cart as f64) + Vec3::Y * 0.05);
            }
            let meet_at = place_haul(&sites, run, *t, &mut props);
            sim.action = Some(meet_at);
            if *t >= run.end {
                if *coupled {
                    let (gain, pan) = crate::audio::spatial_pan(&camera, meet_at, 6.0, 50.0);
                    crate::audio::emit_at(cues.as_deref_mut(), crate::audio::Cue::CouplingLatch { pass: verdict.outcome.pass, pan }, gain);
                }
                sim.crawler_paused = *coupled;
                finished = Some((*puzzle, verdict.clone()));
            }
        }
        Running::Pair { puzzle, t, shots, site, offsets, size, landed, guess } => {
            let prev_t = *t;
            *t += dt;
            if prev_t < PAIR_HOLD && *t >= PAIR_HOLD {
                let speed = shots[1].projectile.vx as f32;
                if speed > 1.0 {
                    let (gain, pan) = crate::audio::spatial_pan(&camera, site.origin, 6.0, 55.0);
                    crate::audio::emit_at(cues.as_deref_mut(), crate::audio::Cue::Launch { speed_norm: (speed / 24.0).clamp(0.3, 1.1), pan }, gain);
                }
            }
            let flying = (*t - PAIR_HOLD).max(0.0) as f64;
            for (entity, body, mut transform) in &mut bodies {
                let k = body.0;
                let shot = shots[k];
                let at = flying.min(shot.flight.t);
                let (x, y) = shot.projectile.pos(at);
                let centre = site.at(x, y, ground) + offsets[k] + Vec3::Y * *size / 2.0;
                transform.translation = centre;
                // Both bodies fly side by side: look between them.
                sim.action = Some(sim.action.map_or(centre, |other| (other + centre) / 2.0));
                if flying > 0.0
                    && let Some((trail, _)) = sim.trails.get_mut(k)
                {
                    trail.push(centre - Vec3::Y * *size / 2.0);
                }
                if flying >= shot.flight.t && !landed[k] {
                    landed[k] = true;
                    let (gain, pan) = crate::audio::spatial_pan(&camera, centre, 6.0, 60.0);
                    if on_water(&shot.flight) {
                        splash(&mut commands, &assets, centre);
                        crate::audio::emit_at(cues.as_deref_mut(), crate::audio::Cue::WaterPlunge { strength: 0.7, pan }, gain);
                    } else {
                        crate::audio::emit_at(cues.as_deref_mut(), crate::audio::Cue::StoneImpact { strength: 0.55, pitch: 1.25, pan }, gain);
                    }
                    let (vx, vy) = shot.projectile.vel(shot.flight.t);
                    commands.entity(entity).remove::<DemoBody>().insert((
                        RigidBody::Dynamic,
                        Collider::cuboid(*size, *size, *size),
                        LinearVelocity(site.direction * vx as f32 + Vec3::Y * vy as f32),
                        Restitution::new(0.25),
                        Friction::new(0.8),
                        Settling { left: 5.0, after: AfterSettling::Vanish },
                    ));
                }
            }
            if landed.iter().all(|l| *l) {
                let (puzzle, guess) = (*puzzle, *guess);
                finish_demo(&mut game, &mut ui, puzzle, guess);
                sim.running = None;
                sim.watch_left = 3.0;
                return;
            }
        }
        Running::OverhangDrop { puzzle, t, predicted, actual, landed, verdict } => {
            *t += dt;
            let height = game.layout.overhang_drop_h() as f32;
            let pass = verdict.outcome.pass;
            let end_t = if pass { *actual + 0.45 } else { (*actual).max((*predicted).min(*actual + 1.2)) + 0.45 };
            for (prop, mut transform, mut visibility, material) in &mut props {
                if *prop != Prop::Counterweight {
                    continue;
                }
                let start = rest_pose(Prop::Counterweight, &sites, &game);
                let stop_drop = if pass { height + 0.25 } else { height - SHUTTER_HEIGHT };
                transform.translation = start - Vec3::Y * fallen(g, *t, stop_drop);
                sim.action = Some(transform.translation);
                if *t >= *actual && !*landed {
                    *landed = true;
                    *visibility = Visibility::Hidden;
                    let (gain, pan) = crate::audio::spatial_pan(&camera, sites.overhang_socket, 6.0, 50.0);
                    if pass {
                        splash(&mut commands, &assets, sites.overhang_socket);
                        crate::audio::emit_at(cues.as_deref_mut(), crate::audio::Cue::WaterPlunge { strength: 1.2, pan }, gain);
                        hand_over(
                            &mut commands,
                            assets.mass.clone(),
                            MASS_SIZE,
                            transform.translation,
                            Vec3::NEG_Y * g * *actual * 0.45,
                            material.0.clone(),
                            AfterSettling::Vanish,
                        );
                    } else {
                        crate::particles::burst(&mut commands, crate::particles::Kind::Dust, sites.overhang_socket, 1.2);
                        crate::audio::emit_at(cues.as_deref_mut(), crate::audio::Cue::StoneImpact { strength: 1.2, pitch: 0.85, pan }, gain);
                        hand_over(
                            &mut commands,
                            assets.mass.clone(),
                            MASS_SIZE,
                            transform.translation,
                            // It strikes the shut leaves and bounces on them, rather than
                            // carrying its fall on into the water.
                            Vec3::new(0.4, 1.2, 0.3),
                            material.0.clone(),
                            AfterSettling::Restore(Prop::Counterweight),
                        );
                    }
                }
            }
            if *t >= end_t {
                finished = Some((*puzzle, verdict.clone()));
            }
        }
        Running::Flight { puzzle, t, projectile, flight, site, landed, verdict } => {
            // A short run-up along the rail before release, so the launch reads as a launch.
            const RUN_UP: f32 = 0.35;
            let prev_t = *t;
            *t += dt;
            let prop = if game.def(*puzzle).kind == PuzzleKind::Channel { Prop::Casket } else { Prop::Tiller };
            if prev_t < RUN_UP && *t >= RUN_UP {
                let speed = (projectile.vx * projectile.vx + projectile.vy * projectile.vy).sqrt() as f32;
                let (gain, pan) = crate::audio::spatial_pan(&camera, site.origin, 6.0, 65.0);
                crate::audio::emit_at(cues.as_deref_mut(), crate::audio::Cue::Launch { speed_norm: (speed / 24.0).clamp(0.4, 1.25), pan }, gain);
            }
            let half = Vec3::Y * prop_size(prop).y / 2.0;
            let flight_t = (*t - RUN_UP).clamp(0.0, flight.t as f32) as f64;
            let (x, y) = projectile.pos(flight_t);
            let mut centre = site.at(x, y, ground) + half;
            if *t < RUN_UP {
                // From the launcher, even when the load has been resting elsewhere since a pass.
                let start = launch_pose(prop, &sites);
                let progress = *t / RUN_UP;
                centre = start.lerp(site.at(0.0, projectile.y0, ground) + half, progress * progress);
            } else if let Some((trail, _)) = sim.trails.first_mut() {
                trail.push(centre - half);
            }
            sim.action = Some(centre);
            let (vx, vy) = projectile.vel(flight_t);
            let velocity = site.direction * vx as f32 + Vec3::Y * vy as f32;
            for (candidate, mut transform, mut visibility, _) in &mut props {
                if *candidate != prop {
                    continue;
                }
                transform.translation = centre;
                if prop == Prop::Tiller {
                    // The tiller points along its path.
                    transform.rotation = Quat::from_rotation_arc(Vec3::X, velocity.normalize_or(Vec3::X));
                }
                if *landed {
                    continue;
                }
                // In flight even where it is not shown at rest (a test run again after a pass).
                visibility.set_if_neq(Visibility::Visible);
                if *t - RUN_UP >= flight.t as f32 {
                    *landed = true;
                    *visibility = Visibility::Hidden;
                    let (gain, pan) = crate::audio::spatial_pan(&camera, centre, 8.0, 80.0);
                    if on_water(flight) {
                        splash(&mut commands, &assets, centre);
                        crate::audio::emit_at(cues.as_deref_mut(), crate::audio::Cue::WaterPlunge { strength: 1.3, pan }, gain);
                    } else {
                        let pitch = if prop == Prop::Tiller { 1.05 } else { 0.82 };
                        crate::audio::emit_at(cues.as_deref_mut(), crate::audio::Cue::StoneImpact { strength: 1.15, pitch, pan }, gain);
                    }
                    // A casket that lands on its target rests where it came down, beside the tilting
                    // launcher. The tiller's first pass stays in the landing circle until the skiff
                    // takes it; the skiff takes it once, so a pass run again only goes back. A miss is
                    // returned to its launcher.
                    let first_pass = verdict.outcome.pass && !game.solved(*puzzle);
                    let after = match prop {
                        Prop::Casket if verdict.outcome.pass => AfterSettling::Rest(prop),
                        Prop::Tiller if first_pass => AfterSettling::Stay,
                        _ => AfterSettling::Restore(prop),
                    };
                    let (body, quartz, lit) = if prop == Prop::Tiller { &assets.tiller } else { &assets.casket };
                    let load = hand_over(&mut commands, body.clone(), prop_size(prop), centre, velocity, assets.stone.clone(), after);
                    commands.entity(load).with_child((Mesh3d(quartz.clone()), MeshMaterial3d(lit.clone())));
                    if prop == Prop::Tiller && first_pass {
                        commands.entity(load).insert(crate::vessel::Delivered);
                    }
                }
            }
            if *t - RUN_UP >= flight.t as f32 {
                finished = Some((*puzzle, verdict.clone()));
            }
        }
        Running::Slide { puzzle, t, distance, duration, verdict } => {
            // The motor eases the cart up to speed and brakes it to a stop at the set distance. The
            // cart stays where it stopped, so a miss can be looked at, until the next run.
            *t += dt;
            let progress = (*t / *duration).min(1.0);
            let eased = progress * progress * (3.0 - 2.0 * progress);
            let start = rest_pose(Prop::Cart, &sites, &game);
            let centre = start + Vec3::X * *distance * eased;
            sim.action = Some(centre);
            if let Some((trail, _)) = sim.trails.first_mut() {
                trail.push(centre - Vec3::Y * (CART_SIZE.y / 2.0 - 0.05));
            }
            for (prop, mut transform, _, _) in &mut props {
                if *prop == Prop::Cart {
                    transform.translation = centre;
                }
            }
            if progress >= 1.0 {
                // It stays where it stopped, and that is where its cargo can be reached.
                sites.cart = start - Vec3::Y * CART_SIZE.y / 2.0 + Vec3::X * *distance;
                finished = Some((*puzzle, verdict.clone()));
            }
        }
        // Below, where nothing else borrows the show.
        Running::Light { .. } => {}
    }

    if let Running::Light { puzzle, t, duration, verdict, guess } = &mut running {
        *t += dt;
        if let Some(show) = &mut sim.show {
            show.t = *t;
        }
        if *t >= *duration {
            match verdict {
                Some(verdict) => finished = Some((*puzzle, verdict.clone())),
                None => {
                    finish_demo(&mut game, &mut ui, *puzzle, *guess);
                    sim.watch_left = 1.5;
                    return;
                }
            }
        }
    }

    let Some((puzzle, Verdict { outcome })) = finished else {
        sim.running = Some(running);
        return;
    };
    // The test has played out: now it counts (the save file has had it since the commit).
    sim.watch_left = 2.5;
    let outcome = game.finish_test().unwrap_or(outcome);
    ui.results[puzzle] = Some(outcome);
    ui.scroll_to_result[puzzle] = true;
}

/// Dimensions of each sliding stone shutter leaf covering the tidal slab's quartz socket.
const SHUTTER_WIDTH: f32 = 0.54;
const SHUTTER_HEIGHT: f32 = 0.16;
const SHUTTER_SLIDE: f32 = 0.66;

fn shutter_pose(socket: Vec3, sign: f32, open: f32) -> Vec3 {
    let closed_offset = sign * (SHUTTER_WIDTH / 2.0);
    socket + Vec3::new(closed_offset + sign * SHUTTER_SLIDE * open.clamp(0.0, 1.0), SHUTTER_HEIGHT / 2.0, 0.0)
}

/// How far open (`0.0` closed .. `1.0` open) the stone shutters are at `t` during a verification
/// drop. The visual timing strictly mirrors the pass/fail verdict: on a pass they slide open on the
/// player's predicted arrival to receive the counterweight; on a miss they either open after impact (too late) or snap shut
/// before impact (too early).
fn shutter_open(t: f32, predicted: f32, actual: f32, pass: bool) -> f32 {
    let smooth = |x: f32| {
        let u = x.clamp(0.0, 1.0);
        u * u * (3.0 - 2.0 * u)
    };
    if pass {
        // Timed by the player's prediction, but never so late that they are not yet open at impact.
        let start = (predicted - 0.22).min(actual - 0.18).max(0.0);
        smooth((t - start) / 0.18)
    } else if actual < predicted {
        // Gravity stronger than predicted: shutters stay firmly closed at impact, then open late.
        let open_at = predicted.min(actual + 1.0).max(actual + 0.12);
        if t < open_at {
            0.0
        } else if t < open_at + 0.14 {
            smooth((t - open_at) / 0.14)
        } else if t < open_at + 0.30 {
            1.0
        } else {
            1.0 - smooth((t - (open_at + 0.30)) / 0.14)
        }
    } else {
        // Gravity weaker than predicted: shutters open early and snap shut before impact.
        let close_by = (actual - 0.06).max(0.18);
        let open_at = (predicted - 0.14).clamp(0.04, (close_by - 0.22).max(0.04));
        let mid = (open_at + close_by) / 2.0;
        if t < open_at || t > close_by {
            0.0
        } else if t < mid {
            smooth((t - open_at) / (mid - open_at).max(0.05))
        } else {
            1.0 - smooth((t - mid) / (close_by - mid).max(0.05))
        }
    }
}

fn pose_shutters(sim: Res<Sim>, sites: Res<Sites>, game: Res<Game>, mut leaves: Query<(&ShutterLeaf, &mut Transform)>) {
    let open = match &sim.running {
        Some(Running::OverhangDrop { t, predicted, actual, verdict, .. }) => shutter_open(*t, *predicted, *actual, verdict.outcome.pass),
        _ if game.kind_solved(PuzzleKind::Gravity) => 1.0,
        _ => 0.0,
    };
    for (leaf, mut transform) in &mut leaves {
        transform.translation = shutter_pose(sites.overhang_socket, leaf.0, open);
    }
}

/// What the stopwatch's reading is called in the notebook at the haul track.
pub const CRAWLER_TIME: &str = "crawler's time between the timing posts";
/// What the stopwatch's readings are called in the notebook at the sea-cliff quarry.
pub const LOW_DROP_TIME: &str = "low quarry step: fall time";
pub const CLIFF_DROP_TIME: &str = "cliff rim: fall time";

/// Record a stopwatch reading in the notebook if not already present, returning its notebook name,
/// quantity, and whether it was newly added.
fn record_stopwatch(game: &mut Game, label: &str, seconds: f64) -> (String, Quantity, bool) {
    let reading = Quantity::seconds(seconds);
    if let Some(existing) = game.save.notebook.entries.iter().find(|e| e.label == label && e.quantity == reading) {
        return (existing.name.clone(), reading, false);
    }
    let name = game.save.notebook.add_numbered("t", label, reading, source::STOPWATCH);
    (name, reading, true)
}

/// Write the stopwatch's reading of the crawler, from the first timing post to the second, into the
/// notebook. Every run gives the same reading, so it is noted once. Returns its notebook name,
/// quantity, and whether it was newly added.
pub fn note_crawler(game: &mut Game) -> (String, Quantity, bool) {
    record_stopwatch(game, CRAWLER_TIME, game.layout.crawler_time())
}

/// Write Vernier's stopwatch reading of a quarry stone dropped off `ledge` into the notebook: time
/// only (`t1`, `t2`, ...), so the player measures the drop height with the ruler. A reading
/// already in the notebook is not noted again. Returns its notebook name, quantity, and whether it
/// was newly added.
pub fn note_quarry_drop(game: &mut Game, ledge: DropLedge) -> (String, Quantity, bool) {
    let (label, seconds) = match ledge {
        DropLedge::Low => (LOW_DROP_TIME, game.layout.low_fall_time()),
        DropLedge::Cliff => (CLIFF_DROP_TIME, game.layout.cliff_fall_time()),
    };
    record_stopwatch(game, label, seconds)
}

/// Seconds the cart takes to roll on from the tutorial's marker, through the stone gate, to the haul
/// cart's mark.
const ROLL_ON: f32 = 3.0;

/// What the relay of the chapter has done so far, as the world shows it.
#[derive(Default)]
struct Relayed {
    /// The tutorial's solved state and the channel's, as last shown; `None` before the first look.
    shown: Option<(bool, bool)>,
    /// The cart rolling on up the line after carrying its block to the marker: seconds since it set off, and
    /// where from.
    rolling: Option<(f32, Vec3)>,
    busy: bool,
}

/// Keep the line's one cart and the tiller where the chapter has got them to. When the tutorial
/// is solved, the cart rolls on through the stone gate to wait for the crawler; when the channel is,
/// the tiller is on the tilting launcher. Once the world shows a stage it is left alone, so a tiller
/// that has just landed in the circle is not put back on the launcher.
fn relay(
    time: Res<Time>,
    (game, sites, waking): (Res<Game>, Res<Sites>, Res<crate::waking::Waking>),
    mut sim: ResMut<Sim>,
    mut carry: ResMut<Carry>,
    mut props: Query<(&Prop, &mut Transform, &mut Visibility)>,
) {
    // The cart rolls on once its block is at the marker and the stone gate has opened for it.
    let (rail, channel) = (game.kind_solved(PuzzleKind::Rail) && waking.gate_is_open(&sites.way), game.kind_solved(PuzzleKind::Channel));
    let busy = sim.busy();
    let relayed = &mut sim.relayed;
    let finished = std::mem::replace(&mut relayed.busy, busy) && !busy;
    if busy {
        return;
    }
    let first = relayed.shown.is_none();
    let (was_rail, was_channel) = relayed.shown.unwrap_or((rail, channel));
    relayed.shown = Some((rail, channel));
    let start = rest_pose(Prop::HaulCart, &sites, &game);
    if rail && !was_rail {
        let from = props.iter().find(|(p, _, _)| **p == Prop::Cart).map_or(start, |(_, t, _)| t.translation);
        relayed.rolling = Some((0.0, from));
    }
    let mut swap = first || finished;
    if let Some((t, from)) = relayed.rolling.as_mut() {
        *t += time.delta_secs();
        let progress = (*t / ROLL_ON).min(1.0);
        let eased = progress * progress * (3.0 - 2.0 * progress);
        let at = from.lerp(start.with_y(from.y), eased);
        for (prop, mut transform, _) in &mut props {
            if *prop == Prop::Cart {
                transform.translation = at;
            }
        }
        if progress < 1.0 {
            return;
        }
        relayed.rolling = None;
        swap = true;
    }
    carry.cart_gone = rail;
    for (prop, mut transform, mut visibility) in &mut props {
        let show = match prop {
            Prop::Cart if swap => !rail,
            Prop::HaulCart if swap => rail,
            Prop::Tiller if first || channel != was_channel => shown(*prop, &game),
            _ => continue,
        };
        if show && *prop == Prop::Tiller {
            *transform = rest_transform(*prop, &sites, &game);
        }
        visibility.set_if_neq(if show { Visibility::Visible } else { Visibility::Hidden });
    }
}

/// The block rides on the cart while it is loaded, until the cart has gone on up the line.
fn ride_the_cart(carry: Res<Carry>, mut props: Query<(&Prop, &mut Transform, &mut Visibility)>) {
    let Some(cart) = props.iter().find(|(p, _, _)| **p == Prop::Cart).map(|(_, t, _)| t.translation) else { return };
    let loaded = carry.holds(Slot::Cart) > 0 && !carry.cart_gone;
    for (prop, mut transform, mut visibility) in &mut props {
        if *prop == Prop::Cargo {
            transform.translation = cart + Vec3::Y * (CART_SIZE.y + CARGO_SIZE.y) / 2.0;
            let want = if loaded { Visibility::Visible } else { Visibility::Hidden };
            if *visibility != want {
                *visibility = want;
            }
        }
    }
}

/// Remove settled bodies when their time is up and put the launcher's load back, or leave it where
/// it came to rest.
#[allow(clippy::type_complexity)]
fn settle(
    time: Res<Time>,
    mut commands: Commands,
    sites: Res<Sites>,
    game: Res<Game>,
    mut settling: Query<(Entity, &mut Settling, &Transform), Without<Prop>>,
    mut props: Query<(&Prop, &mut Transform, &mut Visibility)>,
) {
    for (entity, mut body, at) in &mut settling {
        body.left -= time.delta_secs();
        if body.left > 0.0 {
            continue;
        }
        let restores = match body.after {
            AfterSettling::Stay => {
                // A load on its target stays where it came to rest.
                commands.entity(entity).remove::<Settling>();
                continue;
            }
            AfterSettling::Vanish => {
                commands.entity(entity).despawn();
                continue;
            }
            AfterSettling::Rest(prop) => {
                commands.entity(entity).despawn();
                for (candidate, mut transform, mut visibility) in &mut props {
                    if *candidate == prop {
                        *transform = *at;
                        *visibility = Visibility::Visible;
                    }
                }
                continue;
            }
            AfterSettling::Restore(prop) => prop,
        };
        commands.entity(entity).despawn();
        for (prop, mut transform, mut visibility) in &mut props {
            if *prop == restores {
                *transform = rest_transform(restores, &sites, &game);
                *visibility = if shown(restores, &game) { Visibility::Visible } else { Visibility::Hidden };
            }
        }
    }
}

/// Keep the ledge launcher's load on its cradle when blocks go into or out of the jack frame, until
/// it has been thrown across.
fn follow_launcher(sim: Res<Sim>, sites: Res<Sites>, game: Res<Game>, mut props: Query<(&Prop, &mut Transform, &Visibility)>) {
    if !sites.is_changed() || sim.busy() || game.kind_solved(PuzzleKind::Channel) {
        return;
    }
    for (prop, mut transform, visibility) in &mut props {
        if *prop == Prop::Casket && *visibility != Visibility::Hidden {
            transform.translation = launch_pose(Prop::Casket, &sites);
        }
    }
}

/// A station with no charges left recharges after a wait.
fn recharge(time: Res<Time>, mut game: ResMut<Game>, mut ui: ResMut<Ui>, sim: Res<Sim>) {
    for puzzle in 0..PUZZLES {
        if game.charges_left(puzzle) > 0 || sim.busy() {
            continue;
        }
        let left = ui.recharging[puzzle].unwrap_or(RECHARGE_SECONDS) - time.delta_secs();
        if left > 0.0 {
            ui.recharging[puzzle] = Some(left);
        } else {
            ui.recharging[puzzle] = None;
            let id = game.def(puzzle).id.clone();
            game.save.recharge(&id);
            game.persist();
        }
    }
}

/// Split a polyline into world-space dashed segments of length `dash` separated by `gap` metres, so
/// ghost trails look consistent at any frame rate.
fn dashed_segments(trail: &[Vec3], dash: f32, gap: f32) -> Vec<(Vec3, Vec3)> {
    let mut out = Vec::new();
    let period = dash + gap;
    if trail.len() < 2 || dash <= 0.0 || period <= 0.0 {
        return out;
    }
    let mut dist = 0.0;
    for pair in trail.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let seg_len = a.distance(b);
        if seg_len < 1e-5 {
            continue;
        }
        // Dash by dash, counted: stepping along by what is left of each can stall on a rounding error.
        let end = dist + seg_len;
        for k in (dist / period).floor() as u32..=(end / period).floor() as u32 {
            let from = (k as f32 * period).max(dist);
            let to = (k as f32 * period + dash).min(end);
            if to > from {
                out.push((a.lerp(b, (from - dist) / seg_len), a.lerp(b, (to - dist) / seg_len)));
            }
        }
        dist = end;
    }
    out
}

fn draw_trail(sim: Res<Sim>, mut gizmos: Gizmos) {
    // Lines keep their width on screen, so the strobe's ticks read from a distance.
    for at in &sim.strobe {
        let base = *at - Vec3::Y * STONE_SIZE.y / 2.0;
        gizmos.line(base + Vec3::X * (STONE_SIZE.x / 2.0 + 0.2), base + Vec3::X * 2.6, Color::srgb(1.0, 0.85, 0.3));
    }
    // Faint dashed ghost arcs from earlier tests at the same station, older ones dimmer.
    let past_count = sim.past_trails.len();
    for (idx, trail) in sim.past_trails.iter().enumerate() {
        if trail.len() < 2 {
            continue;
        }
        let recency = (idx + 1) as f32 / past_count as f32;
        let alpha = 0.22 + 0.28 * recency;
        let colour = Color::srgba(0.78, 0.72, 0.58, alpha);
        for (a, b) in dashed_segments(trail, 0.45, 0.30) {
            gizmos.line(a, b, colour);
        }
    }
    for (trail, c) in &sim.trails {
        if trail.len() >= 2 {
            gizmos.linestrip(trail.iter().copied(), Color::srgb(c[0], c[1], c[2]));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(seed: u64) -> Game {
        Game::for_test(seed)
    }

    #[test]
    fn an_empty_cart_is_refused_for_free_and_writes_no_page() {
        let mut game = game(11);
        let mut ui = Ui::default();
        ui.drafts[0] = vec![game.layout.rail_target.to_string()];
        assert!(judge_commit(&mut game, &mut ui, 0).is_none());
        assert!(ui.refusal.as_deref().is_some_and(|r| r.starts_with("Load the cart first")), "{:?}", ui.refusal);
        assert!(!game.save.found.contains("units"), "refused for the empty cart, nothing was committed");
        assert_eq!(game.charges_left(0), 3);

        // Loaded, the bare number is refused for its missing unit, and that first commit writes the page.
        game.save.placed.insert("1.1.0".into(), 1);
        assert!(judge_commit(&mut game, &mut ui, 0).is_none());
        assert!(ui.refusal.as_deref().is_some_and(|r| r.contains("pure number")), "{:?}", ui.refusal);
        assert!(game.save.found.contains("units"));
        assert_eq!(ui.unread_pages, ["units"]);
        assert_eq!(game.charges_left(0), 3, "a refusal costs no charge");

        ui.drafts[0] = vec![format!("{} m", game.layout.rail_target)];
        let (outcome, values) = judge_commit(&mut game, &mut ui, 0).expect("a loaded cart runs");
        assert!(outcome.pass && ui.refusal.is_none());
        assert_eq!(values.len(), 1);
        let _ = std::fs::remove_file(&game.save_path);
    }

    /// Mark the puzzle of `kind` solved.
    fn solve(game: &mut Game, kind: PuzzleKind) {
        let id = game.def(game.puzzle_of(kind)).id.clone();
        game.save.puzzles.entry(id).or_default().solved = true;
    }

    #[test]
    fn the_helm_is_in_one_place_at_a_time() {
        let mut game = game(13);
        let (_, sites) = crate::island::build(&game.layout, &game.light);
        let platform = sites.channel_launch.at(game.layout.platform_centre, 0.0, GROUND as f32);
        // Before the channel: the casket rides the ledge launcher, and the tiller is in it.
        assert!(shown(Prop::Casket, &game) && !shown(Prop::Tiller, &game));
        assert_eq!(rest_pose(Prop::Casket, &sites, &game), launch_pose(Prop::Casket, &sites));
        // Across: the casket rests on the platform, and the tiller waits on the tilting launcher.
        for kind in [PuzzleKind::Rail, PuzzleKind::Chase, PuzzleKind::Gravity, PuzzleKind::Channel] {
            solve(&mut game, kind);
        }
        assert!(shown(Prop::Casket, &game) && shown(Prop::Tiller, &game));
        assert!(rest_pose(Prop::Casket, &sites, &game).xz().distance(platform.xz()) < 1e-4, "the casket is on the platform");
        assert_ne!(rest_pose(Prop::Casket, &sites, &game), launch_pose(Prop::Casket, &sites));
        // Over the ridge: the skiff has the tiller, so the launcher is empty.
        solve(&mut game, PuzzleKind::Ridge);
        assert!(!shown(Prop::Tiller, &game), "the tiller is in the skiff, not on the launcher");
        assert!(shown(Prop::Casket, &game));
    }

    #[test]
    fn a_test_counts_in_the_save_file_from_the_moment_it_is_committed() {
        let mut game = game(14);
        let gravity = game.puzzle_of(PuzzleKind::Gravity);
        let mut ui = Ui::default();
        ui.drafts[gravity] = vec![format!("{} m/s^2", game.layout.g)];
        for kind in [PuzzleKind::Rail, PuzzleKind::Chase] {
            solve(&mut game, kind);
        }
        let Some(Accepted::Commit { outcome, .. }) = accept(&mut game, &mut ui, Request::Commit(gravity)) else { panic!("the commit runs") };
        assert!(outcome.pass);
        // The charge is used at once, but the game shows the pass only once the test has played out.
        assert_eq!(game.charges_left(gravity), 2);
        assert!(!game.solved(gravity) && game.save.notebook.get("g").is_none());
        // Quitting now: the save file already holds the whole test.
        let on_disk = physics_core::progress::Save::from_ron(&std::fs::read_to_string(&game.save_path).unwrap()).unwrap();
        assert!(on_disk.is_solved(&game.def(gravity).id), "a test cannot be taken back by quitting");
        assert_eq!(on_disk.progress(&game.def(gravity).id).attempts.len(), 1);
        assert!(on_disk.notebook.get("g").is_some(), "the calibrated g is noted with it");
        // Played out: the game counts it, once.
        assert_eq!(game.finish_test().map(|o| o.pass), Some(true));
        assert!(game.solved(gravity) && game.save.notebook.get("g").is_some());
        assert_eq!(game.save.progress(&game.def(gravity).id).attempts.len(), 1);
        assert_eq!(game.charges_left(gravity), 2);
        assert_eq!(physics_core::progress::Save::from_ron(&std::fs::read_to_string(&game.save_path).unwrap()).unwrap(), game.save);
        assert!(game.finish_test().is_none());
        let _ = std::fs::remove_file(&game.save_path);
    }

    #[test]
    fn a_refused_request_runs_nothing() {
        let mut game = game(15);
        let mut ui = Ui::default();
        // The tutorial, solved, with its block taken off the cart: refused, and nothing is charged.
        solve(&mut game, PuzzleKind::Rail);
        ui.drafts[0] = vec![format!("{} m", game.layout.rail_target)];
        assert!(accept(&mut game, &mut ui, Request::Commit(0)).is_none());
        assert!(ui.refusal.is_some());
        assert!(game.pending.is_none());
        assert_eq!(game.charges_left(0), 3);
        // At the sea-cliff quarry, the conceptual demo runs from the console; measurements happen
        // directly in the world via Request::DropStone (not Request::Measure).
        let gravity = game.puzzle_of(PuzzleKind::Gravity);
        assert!(accept(&mut game, &mut ui, Request::DropStone(DropLedge::Cliff)).is_none(), "the quarry is still locked");
        solve(&mut game, PuzzleKind::Chase);
        assert!(matches!(accept(&mut game, &mut ui, Request::Demo(gravity)), Some(Accepted::Demo { .. })));
        assert!(accept(&mut game, &mut ui, Request::Measure(gravity)).is_none());
        assert!(matches!(accept(&mut game, &mut ui, Request::DropStone(DropLedge::Cliff)), Some(Accepted::DropStone(DropLedge::Cliff))));
        let _ = std::fs::remove_file(&game.save_path);
    }

    #[test]
    fn quarry_drops_note_time_only_and_once_per_ledge() {
        let mut game = game(12);
        assert!(note_quarry_drop(&mut game, DropLedge::Low).2);
        assert!(note_quarry_drop(&mut game, DropLedge::Cliff).2);
        let nb = &game.save.notebook;
        assert!(nb.get("h1").is_none(), "height must be measured with the ruler, not logged by the drop");
        assert_eq!(nb.get("t1").unwrap().quantity, Quantity::seconds(game.layout.low_fall_time()));
        assert_eq!(nb.get("t1").unwrap().source, source::STOPWATCH);
        assert_eq!(nb.get("t2").unwrap().quantity, Quantity::seconds(game.layout.cliff_fall_time()));
        let (name, _, is_new) = note_quarry_drop(&mut game, DropLedge::Cliff);
        assert!(!is_new, "a repeat is not new");
        assert_eq!(name, "t2");
        assert!(game.save.notebook.get("t3").is_none(), "the same drop time is noted once");
    }

    #[test]
    fn stone_shutters_match_the_verdict_at_impact() {
        // On a pass the shutters are wide open when the counterweight arrives.
        assert!(shutter_open(1.5, 1.5, 1.5, true) > 0.95);
        // They part on the player's predicted time, so an early prediction opens them earlier.
        assert!(shutter_open(1.3, 1.48, 1.5, true) > shutter_open(1.3, 1.5, 1.5, true));
        assert!(shutter_open(1.5, 1.52, 1.5, true) > 0.95);
        // On a miss where gravity is stronger (arrives early), shutters are closed at impact and open later.
        assert_eq!(shutter_open(1.5, 1.7, 1.5, false), 0.0);
        assert!(shutter_open(1.85, 1.7, 1.5, false) > 0.9);
        // On a miss where gravity is weaker (arrives late), shutters open early and are closed at impact.
        assert!(shutter_open(1.3, 1.3, 1.6, false) > 0.5);
        assert_eq!(shutter_open(1.6, 1.3, 1.6, false), 0.0);
    }

    #[test]
    fn the_crawler_is_timed_into_the_notebook_once() {
        let mut game = game(12);
        note_crawler(&mut game);
        note_crawler(&mut game);
        let times: Vec<_> = game.save.notebook.entries.iter().filter(|e| e.label == CRAWLER_TIME).collect();
        assert_eq!(times.len(), 1);
        assert_eq!(times[0].name, "t1");
    }

    #[test]
    fn past_test_trails_are_kept_per_station_and_capped() {
        let mut sim = Sim::default();
        for n in 0..5 {
            sim.start_test_trail(3, TRAIL);
            sim.trails[0].0.extend([Vec3::new(0.0, n as f32, 0.0), Vec3::new(1.0, n as f32, 0.0)]);
        }
        assert_eq!(sim.past_trails.len(), MAX_PAST_TRAILS);
        assert_eq!(sim.past_trails[0][0].y, 1.0, "oldest trail beyond the cap is dropped");
        assert_eq!(sim.past_trails[2][0].y, 3.0);
        // Switching stations clears the archived trails.
        sim.start_test_trail(4, TRAIL);
        assert!(sim.past_trails.is_empty());
        // Running a measurement at the same station preserves prior test trails and does not
        // archive the measurement's own trail.
        sim.trails[0].0.extend([Vec3::ZERO, Vec3::X]);
        sim.start_measure_trails(4, vec![(vec![Vec3::Y, Vec3::Y + Vec3::X], PAIR_COLOURS[1])]);
        assert_eq!(sim.past_trails.len(), 1);
        sim.start_test_trail(4, TRAIL);
        assert_eq!(sim.past_trails.len(), 1, "measurement trail is not archived as a test ghost");
        // Running a demo clears archived test trails.
        sim.start_demo_trails(Vec::new());
        assert!(sim.past_trails.is_empty());
    }

    #[test]
    fn dashed_segments_use_world_space_length_independent_of_sample_density() {
        let coarse = vec![Vec3::ZERO, Vec3::X * 3.0];
        let dense: Vec<Vec3> = (0..=60).map(|i| Vec3::X * (3.0 * i as f32 / 60.0)).collect();
        let total_len = |segs: &[(Vec3, Vec3)]| segs.iter().map(|(a, b)| a.distance(*b)).sum::<f32>();
        let l_coarse = total_len(&dashed_segments(&coarse, 0.45, 0.30));
        let l_dense = total_len(&dashed_segments(&dense, 0.45, 0.30));
        assert!((l_coarse - l_dense).abs() < 1e-3, "coarse={l_coarse}, dense={l_dense}");
        assert!((l_coarse - 1.8).abs() < 1e-3, "4 dashes of 0.45 m across 3.0 m = 1.8 m, got {l_coarse}");
    }

    /// A hitch as a shot leaves puts metres between the first points of its trail. Cutting such a piece
    /// used to stall a rounding error short of a dash's end, and ran the game out of memory.
    #[test]
    fn a_ghost_trail_with_points_far_apart_is_still_cut_into_dashes() {
        for i in 0..4000 {
            let step = 0.02 + i as f32 * 0.002_1;
            let trail: Vec<Vec3> = (0..20).map(|k| Vec3::X * (step * k as f32)).collect();
            let length = step * 19.0;
            let dashes = dashed_segments(&trail, 0.45, 0.30);
            assert!(dashes.len() <= trail.len() + (length / 0.75) as usize + 1, "step {step}: {} dashes", dashes.len());
            let drawn: f32 = dashes.iter().map(|(a, b)| a.distance(*b)).sum();
            let whole = (length / 0.75).floor();
            let expected = whole * 0.45 + (length - whole * 0.75).min(0.45);
            assert!((drawn - expected).abs() < 0.02, "step {step}: {drawn} m of dashes, {expected} m expected");
        }
    }

    #[test]
    fn crawler_circuit_is_smooth_and_matches_the_straight_haul_track() {
        let layout = Ch1Layout::generate(7);
        let (_, sites) = crate::island::build_seed(7);
        let c = &sites.crawler_circuit;
        let p = c.perimeter();
        // Continuous and unit-speed everywhere around the closed loop, with yaw matching tangent.
        let n = 400;
        let du = p / n as f32;
        for i in 0..n {
            let u = i as f32 * du;
            let (a, yaw) = c.sample(u);
            let (b, _) = c.sample(u + du);
            let step_vec = b - a;
            let speed = step_vec.length() / du;
            assert!((speed - 1.0).abs() < 0.02, "non-unit speed {speed} at u={u}");
            let heading = Quat::from_rotation_y(yaw) * Vec3::X;
            assert!(heading.dot(step_vec.normalize()) > 0.99, "heading mismatch at u={u}");
            assert!(c.distance_to_centreline(a.xz()) < 1e-4, "sample off centreline at u={u}");
        }
        // On the entire chase straight, the circuit matches `crawler_centre` with identity rotation.
        for s in layout.head_start..=Ch1Layout::HAUL_LENGTH {
            let u = crawler_u_for_rear(&sites, s as f32);
            let pose = crawler_pose(&sites, u);
            assert!(pose.translation.distance(crawler_centre(&sites, s as f32)) < 1e-4, "straight mismatch at s={s}");
            assert!(pose.rotation.angle_between(Quat::IDENTITY) < 1e-4, "rotation mismatch at s={s}");
        }
    }

    #[test]
    fn crawler_approach_walks_live_when_close_and_fast_forwards_smoothly_when_far() {
        let p = 89.7_f32;
        let target = 5.0_f32;
        let speed = 1.5_f32;

        // Close: pure 1x live walk, never fast-forwards.
        let mut close = Approach::new(target - 2.0, target, p, speed);
        assert!(!close.is_fast_forwarding());
        let dt = 0.02;
        let mut last = target - 2.0;
        let mut steps = 0;
        loop {
            steps += 1;
            let (u, done) = close.advance(dt, p);
            let step_d = (u - last).rem_euclid(p);
            if done.is_none() {
                assert!(!close.is_fast_forwarding());
                assert!((step_d / dt - speed).abs() < 1e-3, "live approach drifted from 1x");
            } else {
                assert!((u - target).abs() < 1e-4);
                break;
            }
            last = u;
            assert!(steps < 500);
        }

        // Far (just past the mark, almost a full lap away): fast-forwards smoothly, never goes
        // backwards, finishes promptly, and settles to exact 1x before crossing the mark.
        let mut far = Approach::new(target + 1.0, target, p, speed);
        let mut saw_ff = false;
        let mut saw_settle = false;
        let mut last = target + 1.0;
        let mut total_t = 0.0;
        loop {
            total_t += dt;
            let (u, done) = far.advance(dt, p);
            let step_d = (u - last).rem_euclid(p);
            assert!((-1e-4..3.0).contains(&step_d), "step {step_d} out of range at t={total_t}");
            if done.is_some() {
                assert!((u - target).abs() < 1e-4, "ended at {u}, expected {target}");
                break;
            }
            if far.is_fast_forwarding() {
                saw_ff = true;
            } else if saw_ff && far.elapsed > far.boost_time + dt {
                saw_settle = true;
                assert!((step_d / dt - speed).abs() < 1e-3, "settle segment not 1x: {}", step_d / dt);
            }
            last = u;
            assert!(total_t < 4.0, "fast-forward took too long ({total_t} s)");
        }
        assert!(saw_ff && saw_settle, "expected both fast-forward and 1x settle phases");
    }

    #[test]
    fn stopwatch_cue_tracks_crawler_posts_and_quarry_drops() {
        let layout = Ch1Layout::generate(7);
        let (post_a, post_b) = layout.posts();
        let speed = layout.crawler_speed as f32;
        let start = layout.head_start as f32;
        let run = Run { cart_speed: 0.0, crawler_speed: speed, head_start: start, end: (post_b as f32 + 4.0 - start) / speed };
        let mut sim = Sim::default();
        assert_eq!(sim.stopwatch_cue(&layout), None);

        // Before Post A: armed at zero.
        sim.running = Some(Running::TimeCrawler { t: 0.1, run, approach: None });
        assert_eq!(sim.stopwatch_cue(&layout), Some(StopwatchCue { label: "Post A to post B", state: StopwatchState::Armed }));

        // Mid-way between Post A and Post B: counting live elapsed seconds.
        let mid_t = (post_a as f32 - start) / speed + 1.5;
        sim.running = Some(Running::TimeCrawler { t: mid_t, run, approach: None });
        match sim.stopwatch_cue(&layout) {
            Some(StopwatchCue { label: "Post A to post B", state: StopwatchState::Running(secs) }) => {
                assert!((secs - 1.5).abs() < 0.02, "expected ~1.5 s, got {secs}");
            }
            other => panic!("expected running crawler stopwatch, got {other:?}"),
        }

        // Past Post B during overrun: frozen at the rounded reading.
        let past_t = (post_b as f32 + 1.0 - start) / speed;
        sim.running = Some(Running::TimeCrawler { t: past_t, run, approach: None });
        assert_eq!(sim.stopwatch_cue(&layout), Some(StopwatchCue { label: "Post A to post B", state: StopwatchState::Stopped(layout.crawler_time()) }));

        // Quarry stone drop counts up and caps at the ledge's fall time.
        sim.running = Some(Running::QuarryDrop { ledge: DropLedge::Cliff, t: 0.65 });
        match sim.stopwatch_cue(&layout) {
            Some(StopwatchCue { label: "Cliff rim", state: StopwatchState::Running(secs) }) => {
                assert!((secs - 0.65).abs() < 1e-6, "expected 0.65 s, got {secs}");
            }
            other => panic!("expected running cliff drop stopwatch, got {other:?}"),
        }
        sim.running = Some(Running::QuarryDrop { ledge: DropLedge::Cliff, t: 99.0 });
        assert_eq!(sim.stopwatch_cue(&layout), Some(StopwatchCue { label: "Cliff rim", state: StopwatchState::Running(layout.cliff_fall_time()) }));
    }
}
