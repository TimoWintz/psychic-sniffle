//! Chapter 1.2's machines at work: the parts of them that move or carry something, and the current.
//!
//! A current is shown as motes of light that drift round their loop from the source's positive side to its
//! negative side, at a speed in proportion to the current and as close together everywhere, so nothing
//! looks used up on the way. What stands in their path brightens with the power it takes.
//!
//! [`moment`] says what a test or an experiment shows at a time (its outcome was decided in
//! `physics_core` before it started), and [`loops`] where the current goes. The systems only draw them.
//! The rest is things to look at: the pieces that are carried (`fittings` says where each is), the sliding
//! contacts, the stand's rails and lamps, and the cradle's column of light with its pointer.

use crate::branch::Branch;
use crate::carry::{Carry, HELD_AT, Item};
use crate::fittings::{self, DARK_SIZE, Fitting, PACK_SIZE, STONE_SIZE};
use crate::graphics::{glow, glowing};
use crate::island::{GROUND, Sites};
use crate::player::Player;
use crate::sim::{Show, Shown, Sim};
use crate::state::{BuildWorld, FIRST_LIGHT, Game, WorldEntity, not_paused};
use crate::waking::{MachineTrim, Waking};
use bevy::prelude::*;
use physics_core::first_light::{
    BOW, CELL_LOAD_TIME, Ch2Layout, Conductor, DemoScene, LADDER, LAMP_CONTACT_TIME, LightTest, MOST_RUNS, STAND_BRIDGED_AT, StandEnd,
};
use physics_core::matching::Stone;
use physics_core::puzzle::PuzzleKind;

/// Motes stand this far apart, and move this many metres a second for each ampere, up to a most.
const MOTE_APART: f32 = 0.8;
const MOTE_SPEED: f32 = 0.32;
const MOTE_FASTEST: f32 = 7.0;
/// As many as can be out at once, and how near the camera a loop must be to have any.
const MOTES: usize = 320;
const MOTES_SEEN: f32 = 75.0;
/// How far the cable hangs below the line between its terminals.
const DROOP: f32 = 2.0;
/// The column of light beside the cradle: a metre for this many volts.
const VOLTS_A_METRE: f64 = 6.0;
/// When the stand's loop and the other circuits close, seconds into a test.
const CLOSES: f32 = 0.8;

/// What a machine of the chapter shows at a moment. Brightnesses are shares of full.
#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    /// The current in the main path, A.
    pub amps: f32,
    pub long_bar: f32,
    pub harbour: f32,
    pub far_post: f32,
    /// The stand's lamps, left to right.
    pub stand: [f32; 3],
    /// The small lamps an experiment brings along, by [`Branch`]'s places for them.
    pub small: [f32; 4],
    /// How bright Vernier's eye is on the pack.
    pub eye: f32,
    /// How far along its bar a machine's contact is asked to be, m.
    pub contact: Option<f32>,
    /// The voltage the cradle's column of light stands at, and the one its pointer stands at.
    pub gauge: Option<f64>,
    pub pointer: Option<f64>,
    /// Metres of sample between the pile's contacts.
    pub sample: u32,
    /// Runs of cable that carry the current, and whether they go all the way over.
    pub cable: (u32, bool),
    /// Where the meter is clipped on the harbour lamp's path, with its reading.
    pub clip: Option<(usize, f32)>,
    /// A bar lies straight across the stand's lamps, and whether the fuse has gone.
    pub bridged: bool,
    pub blown: bool,
}

impl Moment {
    fn at_rest(l: &Ch2Layout) -> Self {
        Moment {
            amps: 0.0,
            long_bar: 0.0,
            harbour: 0.0,
            far_post: 0.0,
            stand: [0.0; 3],
            small: [0.0; 4],
            eye: 1.0,
            contact: None,
            gauge: None,
            pointer: None,
            sample: l.sample,
            cable: (0, true),
            clip: None,
            bridged: false,
            blown: false,
        }
    }
}

/// A light that takes more than its rating: it flares, then shuts itself off.
fn flares(share: f32, since: f32) -> f32 {
    if since < 0.0 {
        0.0
    } else if since < 0.7 {
        share.min(1.8)
    } else {
        0.0
    }
}

/// How bright a light at this share of its rated current is, `since` seconds after its circuit closed,
/// and whether the current still flows: right, it burns on; too little, it is left dim and opened again;
/// too much, it flares and goes out.
fn answers(share: f64, tolerance: f64, since: f32, until: f32) -> (f32, bool) {
    let power = (share * share) as f32;
    if since < 0.0 {
        (0.0, false)
    } else if (share - 1.0).abs() <= tolerance {
        ((since / 0.4).min(1.0), true)
    } else if share > 1.0 {
        (flares(power, since), since < 0.7)
    } else {
        let on = since < until;
        ((since / 0.4).min(1.0) * power * if on { 1.0 } else { (1.0 - (since - until) / 0.6).max(0.0) }, on)
    }
}

/// What a test or an experiment shows now.
pub fn moment(show: &Show, l: &Ch2Layout) -> Moment {
    use physics_core::first_light::{BAR_TOLERANCE, BREAK_TOLERANCE, LAMP_TOLERANCE};
    let mut m = Moment::at_rest(l);
    let t = show.t;
    match &show.what {
        Shown::Test(test) => {
            let end = test.duration() as f32;
            match test {
                LightTest::Bar { amps, share } => {
                    let (light, on) = answers(*share, BAR_TOLERANCE, t - CLOSES, end - CLOSES - 1.0);
                    m.long_bar = light;
                    m.amps = if on { *amps as f32 } else { 0.0 };
                }
                LightTest::Lamp { length, amps, share } => {
                    m.contact = Some(*length as f32);
                    let closes = (LAMP_CONTACT_TIME + length / 24.0) as f32;
                    let (light, on) = answers(*share, LAMP_TOLERANCE, t - closes, end - closes - 1.0);
                    m.harbour = light;
                    m.amps = if on { *amps as f32 } else { 0.0 };
                }
                LightTest::Break { runs, amps, share } => {
                    m.cable = (*runs, true);
                    let (light, on) = answers(*share, BREAK_TOLERANCE, t - CLOSES, end - CLOSES - 1.2);
                    m.far_post = light;
                    m.amps = if on { *amps as f32 } else { 0.0 };
                }
                LightTest::Cells { loads } => {
                    let each = CELL_LOAD_TIME as f32;
                    let i = ((t / each) as usize).min(loads.len() - 1);
                    let (load, into) = (loads[i], t - i as f32 * each);
                    // The pointer goes to its place, then the load comes on and the light finds its own.
                    let on = into > 1.0 && t < loads.len() as f32 * each;
                    m.pointer = Some(load.implied);
                    m.gauge = Some(if on { load.volts } else { l.emf });
                    m.amps = if on { load.amps as f32 } else { 0.0 };
                    // The heavier the load, the dimmer Vernier's eye.
                    m.eye = if on { (load.volts / l.emf).powi(6) as f32 } else { 1.0 };
                }
                LightTest::Stand { length, amps, shares, end } => {
                    m.contact = Some(*length as f32);
                    let since = t - CLOSES;
                    let power = shares.map(|s| (s * s).min(1.8) as f32);
                    if since < 0.0 {
                    } else if *end == StandEnd::BlewAtOnce {
                        m.blown = since > 0.35;
                        if !m.blown {
                            (m.stand, m.amps) = (power, *amps as f32);
                        }
                    } else if t < STAND_BRIDGED_AT as f32 || *end == StandEnd::LampsWrong {
                        let up = (since / 0.5).min(1.0);
                        (m.stand, m.amps) = (power.map(|p| p * up), *amps as f32);
                    } else {
                        // The stand lays its own bar across the lamps: they have nothing left, and the
                        // current is whatever the path lets through.
                        let since = t - STAND_BRIDGED_AT as f32;
                        m.bridged = true;
                        m.blown = *end == StandEnd::Passed && since > 0.4;
                        let cut = since > 1.6;
                        m.amps = if m.blown || cut { 0.0 } else { (l.emf / (l.rc + l.rm * length)) as f32 };
                    }
                }
            }
        }
        Shown::Demo(_) => {
            let Some((_, step, _)) = show.step() else { return m };
            m.amps = step.amps as f32;
            let lamps = step.lamps.map(|p| p as f32);
            match step.scene {
                DemoScene::Sample { metres } => m.sample = metres,
                DemoScene::Clipped { place } => {
                    m.harbour = lamps[0];
                    m.contact = Some(physics_core::first_light::LAMP_SLIDE as f32);
                    m.clip = Some((place, step.amps as f32));
                }
                DemoScene::Slide { metres } => {
                    m.harbour = lamps[0];
                    m.contact = Some(metres as f32);
                    m.clip = Some((1, step.amps as f32));
                }
                DemoScene::Cable { long, runs } => {
                    m.cable = (runs, long);
                    m.small[if long { 1 } else { 0 }] = lamps[0];
                }
                DemoScene::OnCells { lamps: n } => {
                    m.small[2] = lamps[0] * (n > 0) as u8 as f32;
                    m.small[3] = lamps[1] * (n > 1) as u8 as f32;
                    m.gauge = Some(step.volts);
                    m.eye = (step.volts / l.emf).powi(6) as f32;
                }
                // The two side lamps are a pair, so the stand shows it with its own.
                DemoScene::InARow | DemoScene::SideBySide => (m.stand[0], m.stand[2]) = (lamps[0], lamps[1]),
                DemoScene::Bridged => (m.bridged, m.blown) = (true, true),
            }
        }
    }
    m
}

/// A path the current takes, from the source's positive side round to its negative side.
#[derive(Clone, Debug, PartialEq)]
pub struct Loop {
    pub path: Vec<Vec3>,
    pub amps: f32,
}

/// Where the small lamps of the experiments stand: on the posts either side of the break, and beside the
/// cradle's tray.
fn small_lamps(b: &Branch) -> [Vec3; 4] {
    let beside = Vec3::Z * 0.95;
    [b.terminals[0] + Vec3::X * 1.6 - Vec3::Y, b.terminals[1], b.tray[0] + beside, b.tray[2] + beside]
}

/// Points along a cable hanging from `a` to `b`.
fn hanging(a: Vec3, b: Vec3, droop: f32, points: usize) -> Vec<Vec3> {
    (0..=points)
        .map(|i| {
            let s = i as f32 / points as f32;
            a.lerp(b, s) - Vec3::Y * 4.0 * droop * s * (1.0 - s)
        })
        .collect()
}

/// The two ends of a run of cable on the posts: each run has its own place.
fn run_ends(b: &Branch, run: usize) -> [Vec3; 2] {
    let aside = Vec3::Z * ((run as f32 - (MOST_RUNS - 1) as f32 / 2.0) * 0.22) + Vec3::Y * 0.06;
    [b.terminals[0] + aside, b.terminals[1] + aside]
}

/// The loop through the sample, with this many metres of it in the path.
fn sample_loop(b: &Branch, metres: u32) -> Vec<Vec3> {
    let row = b.sample[0];
    let (back, end) = (b.pile.z, row.x + metres as f32 + 0.5);
    let near = b.pile.x + 2.0;
    vec![Vec3::new(near, row.y, row.z), Vec3::new(end, row.y, row.z), Vec3::new(end, row.y, back), Vec3::new(near, row.y, back)]
}

fn bar_loop(b: &Branch) -> Vec<Vec3> {
    let row = b.bar[0];
    let (back, end) = (b.pile.z, b.bar[1].x + 0.5);
    let near = b.pile.x + 2.0;
    vec![Vec3::new(near, row.y, row.z), Vec3::new(end, row.y, row.z), Vec3::new(end, row.y, back), Vec3::new(near, row.y, back)]
}

/// The harbour lamp's loop with the contact at `metres`: up the feeding rail, over the contact, along the
/// bar, up through the lamp and back.
fn harbour_loop(b: &Branch, metres: f32) -> Vec<Vec3> {
    let contact = b.lamp_slide.at(metres);
    let [feed, back] = b.held;
    vec![
        feed,
        Vec3::new(feed.x, contact.y, contact.z),
        contact,
        b.lamp_slide.zero,
        Vec3::new(b.lamp.x, b.lamp.y, b.lamp.z + 0.6),
        b.lamp_light.with_z(b.lamp.z + 0.6),
        b.lamp_light + Vec3::X * 0.6,
        b.lamp + Vec3::X * 0.6,
        Vec3::new(back.x, back.y, b.lamp.z),
        back,
    ]
}

/// The cradle's loop: along the tray and behind it.
fn cradle_loop(b: &Branch) -> Vec<Vec3> {
    let pack = b.cradle + Vec3::Y * PACK_SIZE.y / 2.0;
    let half = Vec3::X * PACK_SIZE.x / 2.0;
    let end = b.tray[b.tray.len() - 1] + Vec3::X;
    let behind = Vec3::NEG_Z;
    vec![pack + half, b.tray[0] - Vec3::X * 0.6, end, end + behind, b.cradle.with_y(b.tray[0].y) + behind + Vec3::X * 0.6, pack - half + behind * 0.3]
}

/// The stand's loop from the cells to the first rail, through the bar and the fuse, and from the second
/// rail back to them.
fn stand_feed(b: &Branch, metres: f32) -> [Vec<Vec3>; 2] {
    let slide = &b.stand_slide;
    let contact = slide.at(metres);
    let rail = contact + Vec3::Z;
    let step = Vec3::Y * (b.holder.y - slide.zero.y);
    let out = vec![b.cradle + Vec3::NEG_Z * 0.6, slide.zero, contact, rail, b.holder - step + Vec3::NEG_Z * 0.6, b.holder, b.contacts[0]];
    let back = vec![b.contacts[1], b.contacts[1] - Vec3::X, b.cradle + Vec3::Z * 0.3];
    [out, back]
}

/// One lamp's branch between the rails, where a bar joins it to both. The current runs from the first
/// rail to the second whichever way round the lamp is joined.
fn lamp_branch(b: &Branch, bars: u32, lamp: usize) -> Option<Vec<Vec3>> {
    let laid = |gap: usize| bars & (1 << gap) != 0;
    if !(laid(lamp) && laid(lamp + 3)) {
        return None;
    }
    let ([feed, left], [right, back]) = (b.gap(lamp), b.gap(lamp + 3));
    let up = Vec3::Y * 0.5;
    Some(vec![b.contacts[0], feed, left, b.lamps[lamp] + up, right, back, b.contacts[1]])
}

/// Every loop with a current in it: what a test or an experiment drives, or the loops that stand closed.
pub fn loops(game: &Game, waking: &Waking, b: &Branch, show: Option<(&Show, &Moment)>, contacts: [f32; 2]) -> Vec<Loop> {
    let l = &game.light;
    let open = |kind: PuzzleKind| game.unlocked(game.puzzle_of(kind));
    let done = waking.shown[FIRST_LIGHT];
    let showing = |kind: PuzzleKind| show.filter(|(s, _)| s.kind == kind).map(|(_, m)| m);
    let demo = show.is_some_and(|(s, _)| matches!(s.what, Shown::Demo(_)));
    let mut out = Vec::new();
    // The pile: the sample all the time, the long bar in its test and once it is lit.
    if open(PuzzleKind::LongBar) {
        match showing(PuzzleKind::LongBar) {
            Some(m) if demo => out.push(Loop { path: sample_loop(b, m.sample), amps: m.amps }),
            Some(m) => out.push(Loop { path: bar_loop(b), amps: m.amps }),
            None => {
                out.push(Loop { path: sample_loop(b, l.sample), amps: l.meter_amps(Conductor::Sample, crate::meter::cradle(game)).value as f32 });
                if done >= 1 {
                    out.push(Loop { path: bar_loop(b), amps: l.bar_amps as f32 });
                }
            }
        }
    }
    match showing(PuzzleKind::HarbourLamp) {
        Some(m) => out.push(Loop { path: harbour_loop(b, contacts[0]), amps: m.amps }),
        None if done >= 2 => out.push(Loop { path: harbour_loop(b, contacts[0]), amps: l.lamp_amps() as f32 }),
        None => {}
    }
    // Each run of cable carries its share, out along one core and back along the other.
    let cable = match showing(PuzzleKind::Break) {
        Some(m) => Some((m.cable, m.amps)),
        None if done >= 3 => Some(((game.placed(game.puzzle_of(PuzzleKind::Break)), true), l.far_amps as f32)),
        None => None,
    };
    if let Some(((runs, long), amps)) = cable {
        for run in 0..runs as usize {
            let [from, to] = run_ends(b, run);
            let (to, droop) = if long { (to, DROOP) } else { (small_lamps(b)[0], 0.2) };
            let core = Vec3::Z * 0.05 + Vec3::Y * 0.07;
            let mut path: Vec<Vec3> = hanging(from, to, droop, 16).into_iter().map(|p| p + core).collect();
            path.extend(hanging(to, from, droop, 16).into_iter().map(|p| p - Vec3::Z * 0.05 + Vec3::Y * 0.07));
            out.push(Loop { path, amps: amps / runs as f32 });
        }
    }
    match showing(PuzzleKind::Cells) {
        Some(m) => out.push(Loop { path: cradle_loop(b), amps: m.amps }),
        None => {
            let amps = l.meter_amps(Conductor::Tray, crate::meter::cradle(game)).value as f32;
            if open(PuzzleKind::Cells) && amps > 0.0 {
                out.push(Loop { path: cradle_loop(b), amps });
            }
        }
    }
    let stand = match showing(PuzzleKind::Stand) {
        Some(m) => Some((m.amps, m.stand)),
        None if done >= 5 => Some((l.stand_amps() as f32, [1.0; 3])),
        None => None,
    };
    if let Some((amps, light)) = stand {
        out.extend(stand_feed(b, contacts[1]).map(|path| Loop { path, amps }));
        let bars = if demo { LADDER } else { game.placed(game.puzzle_of(PuzzleKind::Stand)) & 0xFF };
        let rated = l.stand_watts().map(|w| (w / l.stand_volts) as f32);
        for lamp in 0..3 {
            if let Some(path) = lamp_branch(b, bars, lamp) {
                out.push(Loop { path, amps: rated[lamp] * light[lamp].max(0.0).sqrt() });
            }
        }
    }
    out.retain(|x| x.amps > 0.0);
    out
}

/// A point `s` metres along a path.
fn along(path: &[Vec3], mut s: f32) -> Vec3 {
    for pair in path.windows(2) {
        let step = pair[0].distance(pair[1]);
        if s <= step {
            return pair[0].lerp(pair[1], if step > 0.0 { s / step } else { 0.0 });
        }
        s -= step;
    }
    path[path.len() - 1]
}

fn length(path: &[Vec3]) -> f32 {
    path.windows(2).map(|p| p[0].distance(p[1])).sum()
}

// --- What is drawn ---------------------------------------------------------------------------------

/// Something that lights with the power it takes, and the material that shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Light {
    LongBar,
    Harbour,
    FarPost,
    Stand(usize),
    Small(usize),
    Eye,
}

const LIGHTS: usize = 11;

impl Light {
    const ALL: [Light; LIGHTS] = [
        Light::LongBar,
        Light::Harbour,
        Light::FarPost,
        Light::Stand(0),
        Light::Stand(1),
        Light::Stand(2),
        Light::Small(0),
        Light::Small(1),
        Light::Small(2),
        Light::Small(3),
        Light::Eye,
    ];

    fn brightness(self, m: &Moment) -> f32 {
        match self {
            Light::LongBar => m.long_bar,
            Light::Harbour => m.harbour,
            Light::FarPost => m.far_post,
            Light::Stand(i) => m.stand[i],
            Light::Small(i) => m.small[i],
            Light::Eye => m.eye,
        }
    }

    /// Whether it is a skin over quartz of the island, which is there by itself when it is dark.
    fn skin(self) -> bool {
        matches!(self, Light::LongBar | Light::Harbour | Light::FarPost)
    }
}

#[derive(Component)]
struct Lit(Light);
/// The pool of light one of them throws, at full.
#[derive(Component)]
struct LitPool(Light, f32);
/// One of `fittings::all_pieces`, by its number.
#[derive(Component)]
struct Piece(usize);
/// A sliding contact: the harbour lamp's (0) or the stand's (1).
#[derive(Component)]
struct Contact(usize);
/// A run of cable that is laid, by its number.
#[derive(Component)]
struct Run(usize);
/// One of the short pieces of the run being carried over.
#[derive(Component)]
struct Trailing(usize);
const TRAILING: usize = 28;
/// The cable left on the reel.
#[derive(Component)]
struct Coil;
/// What stands on the stand and rises out of the ground with it, and its height once it is up (kept the
/// first time it is moved).
#[derive(Component, Default)]
struct OnStand(Option<f32>);
/// The small lamps an experiment brings along: two for the break, two for the cradle.
#[derive(Component)]
struct SmallLamp(usize);
/// The second length of sample, laid down for one step of an experiment.
#[derive(Component)]
struct MoreSample;
/// The bar the stand lays across its lamps.
#[derive(Component)]
struct Bridge;
#[derive(Component)]
struct GaugeLight;
#[derive(Component)]
struct GaugePointer;
#[derive(Component)]
struct Mote(usize);

/// The looks that change, and where the moving parts have got to.
#[derive(Resource)]
pub struct Circuitry {
    looks: [Handle<StandardMaterial>; LIGHTS],
    shown: [f32; LIGHTS],
    /// How far along their bars the two contacts are, m.
    contacts: [f32; 2],
    gauge: f64,
    pointer: f64,
    /// How far the motes of each loop have drifted.
    drift: Vec<f32>,
    /// The reading of a meter an experiment has clipped on, and where on the screen.
    pub reading: Option<(Vec2, String)>,
}

pub struct CircuitryPlugin;

impl Plugin for CircuitryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(BuildWorld, spawn).add_systems(
            Update,
            ((follow, (light_up, place_pieces, place_cable, slide, show_props, gauge, raise, drift).run_if(not_paused)).chain()).after(crate::carry::act),
        );
    }
}

fn plain(materials: &mut Assets<StandardMaterial>, colour: Color, metallic: f32, roughness: f32) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial { base_color: colour, metallic, perceptual_roughness: roughness, ..default() })
}

/// The colours of the matching lamp's stones: a pale body with a band.
fn band(stone: Stone) -> Color {
    match stone {
        Stone::Rust => Color::srgb(0.72, 0.30, 0.14),
        Stone::Violet => Color::srgb(0.50, 0.30, 0.72),
        Stone::Pale => Color::srgb(0.97, 0.95, 0.88),
        Stone::Black => Color::srgb(0.06, 0.06, 0.07),
    }
}

/// A tube round a line of points, for a run of cable.
fn tube(points: &[Vec3], radius: f32) -> Mesh {
    crate::props::merged(points.windows(2).map(|p| {
        let (middle, step) = ((p[0] + p[1]) / 2.0, p[1] - p[0]);
        let turn = Quat::from_rotation_arc(Vec3::Y, step.normalize_or(Vec3::Y));
        (Cylinder::new(radius, step.length() + radius).mesh().resolution(6).build(), Transform::from_translation(middle).with_rotation(turn))
    }))
}

fn spawn(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, sites: Res<Sites>, game: Res<Game>) {
    let b = &sites.branch;
    let l = &game.light;
    let stone = crate::waking::stone(&mut materials);
    let dark = plain(&mut materials, Color::srgb(0.115, 0.12, 0.14), 0.25, 0.5);
    let copper = plain(&mut materials, Color::srgb(0.80, 0.45, 0.24), 0.75, 0.35);
    let orange = plain(&mut materials, Color::srgb(1.0, 0.56, 0.10), 0.0, 0.7);
    let casing = plain(&mut materials, Color::srgb(0.24, 0.26, 0.30), 0.3, 0.6);
    let rubber = plain(&mut materials, Color::srgb(0.93, 0.50, 0.12), 0.0, 0.8);
    let looks: [Handle<StandardMaterial>; LIGHTS] = std::array::from_fn(|_| materials.add(MachineTrim::look(false)));
    let look = |light: Light| looks[Light::ALL.iter().position(|x| *x == light).expect("every light is listed")].clone();
    let cube = meshes.add(Cuboid::default());
    let block = |size: Vec3, at: Vec3, material: &Handle<StandardMaterial>| {
        (WorldEntity, Mesh3d(cube.clone()), MeshMaterial3d(material.clone()), Transform::from_translation(at).with_scale(size))
    };
    let pool = |light: Light, lumens: f32, at: Vec3| {
        (
            WorldEntity,
            LitPool(light, lumens),
            PointLight { color: Color::srgb(0.75, 0.93, 1.0), intensity: 0.0, range: 22.0, shadow_maps_enabled: false, ..default() },
            Transform::from_translation(at),
        )
    };

    // --- Skins of light over quartz that is part of the island ------------------------------------------
    let ground = GROUND as f32;
    let bar_middle = (b.bar[0] + b.bar[1]) / 2.0;
    let bar_length = b.bar[1].x - b.bar[0].x + 2.0;
    commands.spawn((Lit(Light::LongBar), block(Vec3::new(bar_length, 0.05, 1.02), bar_middle.with_z(b.pile.z).with_y(ground), &look(Light::LongBar))));
    commands.spawn((Lit(Light::Harbour), block(Vec3::splat(1.05), b.lamp_light, &look(Light::Harbour))));
    commands.spawn((Lit(Light::FarPost), block(Vec3::splat(1.05), b.terminals[1] - Vec3::Y * 0.5, &look(Light::FarPost))));
    commands.spawn(pool(Light::Harbour, 500_000.0, b.lamp_light + Vec3::Y * 1.3));
    commands.spawn(pool(Light::FarPost, 180_000.0, b.terminals[1] + Vec3::Y * 0.8));

    // --- The contacts that slide: a block on the bar, with an arm to the rail that feeds it --------------
    let arms = [(b.held[0].x - b.lamp_slide.zero.x, 0.0), (0.0, 1.0)];
    for (i, (dx, dz)) in arms.into_iter().enumerate() {
        let reach = Vec3::new(dx, 0.0, dz);
        commands.spawn((WorldEntity, Contact(i), Transform::default(), Visibility::default())).with_children(|c| {
            let part = |size: Vec3, at: Vec3, material: &Handle<StandardMaterial>| {
                (Mesh3d(cube.clone()), MeshMaterial3d(material.clone()), Transform::from_translation(at).with_scale(size))
            };
            c.spawn(part(Vec3::new(0.7, 0.34, 0.7), Vec3::Y * 0.18, &stone));
            c.spawn(part(Vec3::new(0.5, 0.3, 0.5), reach + Vec3::Y * 0.16, &stone));
            c.spawn(part(reach.abs() + Vec3::new(0.2, 0.1, 0.2), reach / 2.0 + Vec3::Y * 0.4, &copper));
            c.spawn(part(Vec3::new(0.24, 0.12, 0.24), Vec3::Y * 0.41, &orange));
        });
    }

    // --- The break: the reel, the runs laid, and the one being carried over -------------------------------
    let drum = meshes.add(Cylinder::new(0.55, 0.08));
    let on_side = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    commands.spawn((WorldEntity, Transform::from_translation(b.reel), Visibility::default())).with_children(|reel| {
        for z in [-0.35, 0.35] {
            reel.spawn((Mesh3d(drum.clone()), MeshMaterial3d(casing.clone()), Transform::from_xyz(0.0, 0.55, z).with_rotation(on_side)));
        }
        reel.spawn((
            Coil,
            Mesh3d(meshes.add(Cylinder::new(0.48, 0.62))),
            MeshMaterial3d(rubber.clone()),
            Transform::from_xyz(0.0, 0.55, 0.0).with_rotation(on_side),
        ));
    });
    for run in 0..MOST_RUNS as usize {
        let [from, to] = run_ends(b, run);
        let mesh = meshes.add(tube(&hanging(from, to, DROOP, 24), 0.045));
        commands.spawn((WorldEntity, Run(run), Mesh3d(mesh), MeshMaterial3d(rubber.clone()), Transform::default(), Visibility::Hidden));
    }
    let length = meshes.add(Cylinder::new(0.045, 1.0).mesh().resolution(6));
    for i in 0..TRAILING {
        commands.spawn((WorldEntity, Trailing(i), Mesh3d(length.clone()), MeshMaterial3d(rubber.clone()), Transform::default(), Visibility::Hidden));
    }

    // --- The cradle's column of light and its pointer ------------------------------------------------------
    commands.spawn((GaugeLight, block(Vec3::new(0.34, 0.01, 0.06), b.gauge + Vec3::Z * 0.03, &look(Light::Eye)), Visibility::Hidden));
    commands.spawn((GaugePointer, block(Vec3::new(1.2, 0.09, 0.2), b.gauge + Vec3::Z * 0.1, &orange), Visibility::Hidden));

    // --- The stand: its rails, the contacts, the lamps and the fuse holder ----------------------------------
    let rail = b.rails_east - b.contacts[0].x;
    for from in [b.contacts[0], b.contacts[1]] {
        commands.spawn((OnStand::default(), block(Vec3::new(rail, 0.09, 0.22), from + Vec3::new(rail / 2.0, 0.045, 0.0), &copper)));
    }
    let base = meshes.add(Cylinder::new(0.3, 0.3));
    let globe = meshes.add(Sphere::new(0.34).mesh().ico(3).expect("a small sphere"));
    let bow_globe = meshes.add(Sphere::new(0.48).mesh().ico(3).expect("a small sphere"));
    for (i, foot) in b.lamps.into_iter().enumerate() {
        let (ball, up) = if i == BOW { (&bow_globe, 1.35) } else { (&globe, 1.0) };
        commands.spawn((
            OnStand::default(),
            WorldEntity,
            Mesh3d(base.clone()),
            MeshMaterial3d(stone.clone()),
            Transform::from_translation(foot + Vec3::Y * 0.15),
        ));
        commands.spawn((OnStand::default(), block(Vec3::new(0.14, up - 0.5, 0.14), foot + Vec3::Y * (0.3 + (up - 0.5) / 2.0), &casing)));
        commands.spawn((
            OnStand::default(),
            WorldEntity,
            Lit(Light::Stand(i)),
            Mesh3d(ball.clone()),
            MeshMaterial3d(look(Light::Stand(i))),
            Transform::from_translation(foot + Vec3::Y * up),
        ));
        commands.spawn(pool(Light::Stand(i), if i == BOW { 260_000.0 } else { 130_000.0 }, foot + Vec3::Y * (up + 0.7)));
        for side in [-1.0, 1.0] {
            commands.spawn((OnStand::default(), block(Vec3::new(0.8, 0.09, 0.16), foot + Vec3::new(side * 0.6, 0.045, 0.0), &copper)));
            commands.spawn((OnStand::default(), block(Vec3::new(0.26, 0.14, 0.26), foot + Vec3::new(side, 0.07, 0.0), &copper)));
        }
    }
    for side in [-1.0, 1.0] {
        commands.spawn((OnStand::default(), block(Vec3::new(0.16, 0.24, 0.34), b.holder + Vec3::new(side * 0.34, 0.12, 0.0), &casing)));
    }
    let across = b.contacts[1].z - b.contacts[0].z;
    let bridge_at = Vec3::new(b.rails_east - 0.4, b.contacts[0].y + 0.16, (b.contacts[0].z + b.contacts[1].z) / 2.0);
    commands.spawn((Bridge, block(Vec3::new(0.24, 0.12, across + 0.4), bridge_at, &copper), Visibility::Hidden));

    // --- What the experiments bring along --------------------------------------------------------------------
    for (i, foot) in small_lamps(b).into_iter().enumerate() {
        commands.spawn((WorldEntity, SmallLamp(i), Transform::from_translation(foot), Visibility::Hidden)).with_children(|lamp| {
            lamp.spawn((Mesh3d(base.clone()), MeshMaterial3d(casing.clone()), Transform::from_xyz(0.0, 0.1, 0.0).with_scale(Vec3::new(0.8, 0.7, 0.8))));
            lamp.spawn((Lit(Light::Small(i)), Mesh3d(globe.clone()), MeshMaterial3d(look(Light::Small(i))), Transform::from_xyz(0.0, 0.5, 0.0)));
        });
    }
    let more = Vec3::new(l.sample as f32, 0.3, 0.9);
    commands.spawn((MoreSample, block(more, b.sample[1] + Vec3::new(more.x / 2.0, 0.15, 0.0), &dark), Visibility::Hidden));

    // --- What is carried ----------------------------------------------------------------------------------
    let grip = meshes.add(Cuboid::new(0.4, 0.06, 0.1));
    let small = meshes.add(Cylinder::new(0.09, 0.5));
    let end_cap = meshes.add(Cylinder::new(0.12, 0.12));
    let across_x = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    for (n, fitting) in fittings::all_pieces().into_iter().enumerate() {
        let mut piece = commands.spawn((WorldEntity, Piece(n), Transform::from_xyz(0.0, -100.0, 0.0), Visibility::default()));
        piece.with_children(|p| {
            let part = |size: Vec3, at: Vec3, material: &Handle<StandardMaterial>| {
                (Mesh3d(cube.clone()), MeshMaterial3d(material.clone()), Transform::from_translation(at).with_scale(size))
            };
            match fitting {
                Fitting::Pack => {
                    let up = Vec3::Y * PACK_SIZE.y / 2.0;
                    p.spawn(part(PACK_SIZE, up, &casing));
                    p.spawn(part(PACK_SIZE * Vec3::new(0.62, 1.04, 1.03), up, &orange));
                    for side in [-1.0, 1.0] {
                        p.spawn(part(Vec3::new(0.05, 0.16, 0.16), up + Vec3::X * side * (PACK_SIZE.x / 2.0 + 0.02), &copper));
                    }
                    p.spawn(part(Vec3::new(0.44, 0.07, 0.08), Vec3::Y * (PACK_SIZE.y + 0.12), &casing));
                    // Vernier's eye looks out of its south side.
                    let eye = Transform::from_translation(up + Vec3::Z * (PACK_SIZE.z / 2.0 + 0.02)).with_rotation(on_side);
                    p.spawn((Lit(Light::Eye), Mesh3d(meshes.add(Cylinder::new(0.13, 0.05))), MeshMaterial3d(look(Light::Eye)), eye));
                }
                Fitting::Cable => {}
                Fitting::Dark => {
                    p.spawn(part(Vec3::splat(DARK_SIZE), Vec3::Y * DARK_SIZE / 2.0, &dark));
                    p.spawn((Mesh3d(grip.clone()), MeshMaterial3d(orange.clone()), Transform::from_xyz(0.0, DARK_SIZE + 0.03, 0.0)));
                }
                Fitting::Bar => {
                    p.spawn(part(Vec3::new(1.7, 0.1, 0.18), Vec3::Y * 0.05, &copper));
                }
                Fitting::Fuse(i) => {
                    // The heavier the rating, the more bands it has.
                    p.spawn((Mesh3d(small.clone()), MeshMaterial3d(stone.clone()), Transform::from_xyz(0.0, 0.12, 0.0).with_rotation(across_x)));
                    for side in [-1.0, 1.0] {
                        p.spawn((Mesh3d(end_cap.clone()), MeshMaterial3d(copper.clone()), Transform::from_xyz(side * 0.24, 0.12, 0.0).with_rotation(across_x)));
                    }
                    for k in 0..=i {
                        p.spawn(part(Vec3::new(0.03, 0.2, 0.2), Vec3::new(-0.12 + 0.08 * k as f32, 0.12, 0.0), &orange));
                    }
                }
                Fitting::Stone(kind) => {
                    let colour = plain(&mut materials, band(kind), 0.0, 0.8);
                    p.spawn(part(Vec3::splat(STONE_SIZE), Vec3::Y * STONE_SIZE / 2.0, &stone));
                    p.spawn(part(Vec3::new(STONE_SIZE * 1.02, 0.16, STONE_SIZE * 1.02), Vec3::Y * STONE_SIZE / 2.0, &colour));
                }
            }
        });
    }

    // --- The motes --------------------------------------------------------------------------------------------
    let mote = meshes.add(Sphere::new(0.085).mesh().ico(1).expect("a small sphere"));
    let gleam = materials.add(StandardMaterial { base_color: glowing([0.80, 0.96, 1.0], glow::WAY * 1.4), unlit: true, ..default() });
    for i in 0..MOTES {
        commands.spawn((WorldEntity, Mote(i), Mesh3d(mote.clone()), MeshMaterial3d(gleam.clone()), Transform::default(), Visibility::Hidden));
    }

    let solved = |kind: PuzzleKind| game.solved(game.puzzle_of(kind));
    let resting = |kind: PuzzleKind, needed: f64, middle: f32| if solved(kind) { needed as f32 } else { middle };
    commands.insert_resource(Circuitry {
        looks,
        shown: [0.0; LIGHTS],
        contacts: [resting(PuzzleKind::HarbourLamp, l.lamp_length_needed(), 12.0), resting(PuzzleKind::Stand, l.stand_length_needed(), 6.0)],
        gauge: 0.0,
        pointer: 0.0,
        drift: Vec::new(),
        reading: None,
    });
}

/// What the machines show now: a test's or an experiment's moment, or the one they rest in.
fn now(game: &Game, sim: &Sim, waking: &Waking) -> Moment {
    let l = &game.light;
    match sim.show() {
        Some(show) => moment(show, l),
        None => {
            let mut m = Moment::at_rest(l);
            if waking.shown[FIRST_LIGHT] >= 5
                || waking.skiff_light() > 0.0
                || waking.play.is_some_and(|p| p.timeline.chapter == FIRST_LIGHT && p.timeline.stage == 5)
            {
                m.stand = [1.0; 3];
            }
            m
        }
    }
}

/// Move what takes time to move: the contacts, the light in the column and its pointer.
fn follow(
    time: Res<Time>,
    game: Res<Game>,
    sim: Res<Sim>,
    waking: Res<Waking>,
    sites: Res<Sites>,
    camera: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    mut state: ResMut<Circuitry>,
) {
    let dt = time.delta_secs();
    let m = now(&game, &sim, &waking);
    if let (Some(show), Some(to)) = (sim.show(), m.contact) {
        let i = (show.kind == PuzzleKind::Stand) as usize;
        // Across the whole bar in the time the test allows for it.
        let step = 20.0 * dt;
        let at = state.contacts[i];
        state.contacts[i] = at + (to - at).clamp(-step, step);
    }
    let ease = 1.0 - (-dt * 5.0).exp() as f64;
    let (gauge, pointer) = (m.gauge.unwrap_or(0.0), m.pointer.unwrap_or(0.0));
    state.gauge += (gauge - state.gauge) * ease;
    state.pointer += (pointer - state.pointer) * ease;
    let clip = m.clip.map(|(place, amps)| {
        let b = &sites.branch;
        let contact = b.lamp_slide.at(state.contacts[0]);
        let at = match place {
            0 => contact.with_x(b.held[0].x).with_z((contact.z + b.held[0].z) / 2.0),
            1 => (contact + b.lamp_slide.zero) / 2.0,
            _ => b.held[1].with_z((b.lamp.z + b.held[1].z) / 2.0),
        };
        (at + Vec3::Y * 0.3, amps)
    });
    state.reading = clip.and_then(|(at, amps)| {
        let screen = camera.0.world_to_viewport(camera.1, at).ok()?;
        Some((screen, format!("{amps:.2} A")))
    });
}

/// Light everything by the power it takes.
#[allow(clippy::too_many_arguments)]
fn light_up(
    time: Res<Time>,
    game: Res<Game>,
    sim: Res<Sim>,
    waking: Res<Waking>,
    mut state: ResMut<Circuitry>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut lit: Query<(&Lit, &mut Visibility)>,
    mut pools: Query<(&LitPool, &mut PointLight)>,
) {
    let m = now(&game, &sim, &waking);
    let ease = 1.0 - (-time.delta_secs() * 14.0).exp();
    let mut shown = state.shown;
    for (i, light) in Light::ALL.into_iter().enumerate() {
        let to = light.brightness(&m);
        let next = if (to - shown[i]).abs() < 0.004 { to } else { shown[i] + (to - shown[i]) * ease };
        if next != shown[i] {
            shown[i] = next;
            if let Some(mut material) = materials.get_mut(&state.looks[i]) {
                *material = MachineTrim::look_at(next.min(1.0));
                if next > 1.0 {
                    // A flare: brighter than quartz ever is on its own, and whiter.
                    material.base_color = (material.base_color.to_linear() * next * 1.5).into();
                }
            }
        }
    }
    let at = |light: Light| shown[Light::ALL.iter().position(|x| *x == light).expect("every light is listed")];
    for (lit, mut visibility) in &mut lit {
        if lit.0.skin() {
            visibility.set_if_neq(if at(lit.0) > 0.01 { Visibility::Inherited } else { Visibility::Hidden });
        }
    }
    for (pool, mut light) in &mut pools {
        let intensity = pool.1 * at(pool.0).min(1.8);
        if light.intensity != intensity {
            light.intensity = intensity;
        }
    }
    if state.shown != shown {
        state.shown = shown;
    }
}

/// Put every piece that is carried where it is.
fn place_pieces(
    carry: Res<Carry>,
    sites: Res<Sites>,
    waking: Res<Waking>,
    player: Query<&Transform, (With<Player>, Without<Piece>)>,
    mut placed: Query<(&Piece, &mut Transform, &mut Visibility)>,
) {
    let Ok(avatar) = player.single() else { return };
    let holding = match carry.holding {
        Some(Item::Fitting(fitting)) => Some(fitting),
        _ => None,
    };
    let poses = fittings::pieces(&carry.fittings, holding, &sites, avatar);
    let all = fittings::all_pieces();
    // The copper bars and the fuses for the stand lie there from the start, but nothing hangs in the
    // air where the stand will rise.
    let up = waking.moved(&sites.way.stand) >= 1.0;
    for (piece, mut transform, mut visibility) in &mut placed {
        transform.set_if_neq(poses[piece.0]);
        let on_stand = matches!(all[piece.0], Fitting::Bar | Fitting::Fuse(_)) && poses[piece.0].translation.y > GROUND as f32 + 0.95;
        visibility.set_if_neq(if on_stand && !up { Visibility::Hidden } else { Visibility::Inherited });
    }
}

/// The runs laid, the one being walked over, and what is left on the reel.
#[allow(clippy::type_complexity)]
#[allow(clippy::too_many_arguments)]
fn place_cable(
    carry: Res<Carry>,
    sites: Res<Sites>,
    sim: Res<Sim>,
    game: Res<Game>,
    waking: Res<Waking>,
    player: Query<&Transform, (With<Player>, Without<Trailing>, Without<Coil>)>,
    mut runs: Query<(&Run, &mut Visibility), Without<Trailing>>,
    mut trailing: Query<(&Trailing, &mut Transform, &mut Visibility), Without<Coil>>,
    mut coil: Single<&mut Transform, (With<Coil>, Without<Trailing>)>,
) {
    let b = &sites.branch;
    let mut laid = carry.fittings.runs;
    let mut short = false;
    if let Some(show) = sim.show()
        && show.kind == PuzzleKind::Break
        && matches!(show.what, Shown::Demo(_))
    {
        let (runs, long) = now(&game, &sim, &waking).cable;
        short = !long;
        laid = if long { runs } else { 0 };
    }
    for (run, mut visibility) in &mut runs {
        visibility.set_if_neq(if (run.0 as u32) < laid { Visibility::Inherited } else { Visibility::Hidden });
    }
    let held = carry.holding == Some(Item::Fitting(Fitting::Cable));
    let round = 0.45 + 0.55 * (MOST_RUNS - carry.fittings.runs) as f32 / MOST_RUNS as f32;
    let wound = coil.with_scale(Vec3::new(round, 1.0, round));
    coil.set_if_neq(wound);
    // The one in the hand hangs from the near post; the short cable of an experiment uses it too.
    let from = b.terminals[0] + Vec3::Y * 0.06;
    let line = match player.single() {
        Ok(avatar) if held => {
            let hand = avatar.translation + avatar.rotation * HELD_AT;
            Some(hanging(from, hand, (from.distance(hand) * 0.07).min(DROOP), TRAILING))
        }
        _ if short => Some(hanging(from, small_lamps(b)[0] + Vec3::Y * 0.2, 0.2, TRAILING)),
        _ => None,
    };
    for (piece, mut transform, mut visibility) in &mut trailing {
        let Some(line) = &line else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let (a, c) = (line[piece.0], line[piece.0 + 1]);
        *transform = Transform::from_translation((a + c) / 2.0)
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, (c - a).normalize_or(Vec3::Y)))
            .with_scale(Vec3::new(1.0, a.distance(c) + 0.04, 1.0));
        visibility.set_if_neq(Visibility::Inherited);
    }
}

fn slide(state: Res<Circuitry>, sites: Res<Sites>, mut contacts: Query<(&Contact, &mut Transform)>) {
    let b = &sites.branch;
    for (contact, mut transform) in &mut contacts {
        let along = [&b.lamp_slide, &b.stand_slide][contact.0];
        transform.set_if_neq(Transform::from_translation(along.at(state.contacts[contact.0])));
    }
}

/// The things only an experiment or a test puts there.
#[allow(clippy::type_complexity)]
fn show_props(
    game: Res<Game>,
    sim: Res<Sim>,
    waking: Res<Waking>,
    mut small: Query<(&SmallLamp, &mut Visibility)>,
    mut more: Single<&mut Visibility, (With<MoreSample>, Without<SmallLamp>)>,
    mut bridge: Single<&mut Visibility, (With<Bridge>, Without<MoreSample>, Without<SmallLamp>)>,
) {
    let m = now(&game, &sim, &waking);
    let scene = sim.show().and_then(|s| s.step()).map(|(_, step, _)| step.scene);
    for (lamp, mut visibility) in &mut small {
        let there = match scene {
            Some(DemoScene::Cable { long, .. }) => lamp.0 == long as usize,
            Some(DemoScene::OnCells { lamps }) => lamp.0 >= 2 && lamp.0 < 2 + lamps,
            _ => false,
        };
        visibility.set_if_neq(if there { Visibility::Inherited } else { Visibility::Hidden });
    }
    more.set_if_neq(if m.sample > game.light.sample { Visibility::Inherited } else { Visibility::Hidden });
    bridge.set_if_neq(if m.bridged { Visibility::Inherited } else { Visibility::Hidden });
}

/// The column of light beside the cradle, and its pointer.
#[allow(clippy::type_complexity)]
fn gauge(
    state: Res<Circuitry>,
    sim: Res<Sim>,
    game: Res<Game>,
    waking: Res<Waking>,
    sites: Res<Sites>,
    mut light: Single<(&mut Transform, &mut Visibility), (With<GaugeLight>, Without<GaugePointer>)>,
    mut pointer: Single<(&mut Transform, &mut Visibility), (With<GaugePointer>, Without<GaugeLight>)>,
) {
    let m = now(&game, &sim, &waking);
    let foot = sites.branch.gauge;
    let height = |volts: f64| (volts / VOLTS_A_METRE).clamp(0.0, 6.0) as f32;
    let up = height(state.gauge).max(0.01);
    light.0.translation.y = foot.y + up / 2.0;
    light.0.scale.y = up;
    light.1.set_if_neq(if m.gauge.is_some() { Visibility::Inherited } else { Visibility::Hidden });
    pointer.0.translation.y = foot.y + height(state.pointer);
    pointer.1.set_if_neq(if m.pointer.is_some() { Visibility::Inherited } else { Visibility::Hidden });
}

/// What stands on the stand comes up out of the ground with it.
fn raise(waking: Res<Waking>, sites: Res<Sites>, mut parts: Query<(&mut OnStand, &mut Transform, &mut Visibility)>, mut shown: Local<Option<f32>>) {
    let moved = waking.moved(&sites.way.stand);
    if *shown == Some(moved) && parts.iter().all(|(part, ..)| part.0.is_some()) {
        return;
    }
    *shown = Some(moved);
    for (mut part, mut transform, mut visibility) in &mut parts {
        let up = *part.0.get_or_insert(transform.translation.y);
        transform.translation.y = up - (1.0 - moved) * 3.0;
        visibility.set_if_neq(if moved > 0.0 { Visibility::Inherited } else { Visibility::Hidden });
    }
}

/// Move the motes round every loop with a current in it.
#[allow(clippy::too_many_arguments)]
fn drift(
    time: Res<Time>,
    game: Res<Game>,
    sim: Res<Sim>,
    waking: Res<Waking>,
    sites: Res<Sites>,
    mut state: ResMut<Circuitry>,
    camera: Single<&GlobalTransform, With<Camera3d>>,
    mut motes: Query<(&Mote, &mut Transform, &mut Visibility)>,
) {
    let m = now(&game, &sim, &waking);
    let show = sim.show().map(|s| (s, &m));
    let eye = camera.translation();
    let mut at = Vec::with_capacity(MOTES);
    let loops = loops(&game, &waking, &sites.branch, show, state.contacts);
    let most = loops.len().max(state.drift.len());
    state.drift.resize(most, 0.0);
    for (i, x) in loops.iter().enumerate() {
        let speed = (x.amps * MOTE_SPEED).min(MOTE_FASTEST);
        state.drift[i] = (state.drift[i] + speed * time.delta_secs()).rem_euclid(MOTE_APART);
        if x.path.iter().all(|p| p.distance(eye) > MOTES_SEEN) {
            continue;
        }
        let whole = length(&x.path);
        let mut s = state.drift[i];
        while s < whole && at.len() < MOTES {
            at.push(along(&x.path, s) + Vec3::Y * 0.12);
            s += MOTE_APART;
        }
    }
    for (mote, mut transform, mut visibility) in &mut motes {
        match at.get(mote.0) {
            Some(p) => {
                transform.translation = *p;
                visibility.set_if_neq(Visibility::Inherited);
            }
            None => {
                visibility.set_if_neq(Visibility::Hidden);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use physics_core::demo::DemoPlayback;

    fn setup(seed: u64, solved: usize) -> (Game, Waking, Branch) {
        let mut game = Game::for_test(seed);
        game.solve_for_test(0);
        for p in 0..solved {
            game.solve_for_test(crate::state::PER_CHAPTER + p);
        }
        let (_, sites) = crate::island::build(&game.layout, &game.light);
        let waking = Waking::new(game.stages());
        (game, waking, sites.branch)
    }

    fn show(kind: PuzzleKind, what: Shown, t: f32) -> Show {
        Show { kind, what, t }
    }

    #[test]
    fn the_sample_runs_all_the_time_and_the_rest_once_they_are_lit() {
        let (game, waking, b) = setup(3, 0);
        let running = loops(&game, &waking, &b, None, [12.0, 6.0]);
        assert_eq!(running.len(), 1);
        assert!((running[0].amps as f64 - game.light.idle / (game.light.rm * game.light.sample as f64)).abs() < 0.01);
        let (mut game, waking, b) = setup(3, 5);
        let id = game.def(game.puzzle_of(PuzzleKind::Stand)).id.clone();
        game.save.placed.insert(id, LADDER);
        let id = game.def(game.puzzle_of(PuzzleKind::Break)).id.clone();
        game.save.placed.insert(id, 2);
        // Sample, long bar, harbour lamp, two runs of cable, the stand's feed and way back, three lamps.
        assert_eq!(loops(&game, &waking, &b, None, [12.0, 3.0]).len(), 10);
    }

    #[test]
    fn a_junction_shares_the_current_out() {
        let (mut game, waking, b) = setup(9, 4);
        let id = game.def(game.puzzle_of(PuzzleKind::Stand)).id.clone();
        game.save.placed.insert(id, LADDER);
        let amps = game.light.stand_amps();
        let length = game.light.stand_length_needed();
        let test = LightTest::Stand { length, amps, shares: [1.0; 3], end: StandEnd::Passed };
        let s = show(PuzzleKind::Stand, Shown::Test(test), 3.0);
        let m = moment(&s, &game.light);
        let running = loops(&game, &waking, &b, Some((&s, &m)), [12.0, length as f32]);
        let lamps: f32 = running.iter().rev().take(3).map(|x| x.amps).sum();
        assert!((lamps - amps as f32).abs() < 0.01, "what goes into the junction comes out: {lamps} and {amps}");
    }

    #[test]
    fn a_right_answer_burns_on_and_a_wrong_one_goes_out() {
        let l = Ch2Layout::generate(4);
        for (share, lasts) in [(1.0, true), (0.7, false), (1.3, false)] {
            for (kind, test) in [
                (PuzzleKind::LongBar, LightTest::Bar { amps: 5.0, share }),
                (PuzzleKind::HarbourLamp, LightTest::Lamp { length: 9.0, amps: 4.0, share }),
                (PuzzleKind::Break, LightTest::Break { runs: 2, amps: 9.0, share }),
            ] {
                let end = test.duration() as f32;
                let at = |t: f32| moment(&show(kind, Shown::Test(test.clone()), t), &l);
                let light = |m: Moment| m.long_bar + m.harbour + m.far_post;
                assert_eq!(light(at(0.0)), 0.0, "{kind:?} starts dark");
                let brightest = (0..100).map(|i| light(at(end * i as f32 / 100.0))).fold(0.0, f32::max);
                assert!(brightest > 0.4, "{kind:?} with {share} lights at all");
                assert_eq!(light(at(end)) > 0.9, lasts, "{kind:?} with {share} at the end");
                if share > 1.0 {
                    assert!(brightest > 1.2, "{kind:?} flares");
                }
            }
        }
    }

    #[test]
    fn the_light_and_the_pointer_show_both_voltages() {
        use physics_core::first_light::CellLoad;
        let l = Ch2Layout::generate(4);
        let load = |amps: f64| CellLoad { amps, volts: l.cells_volts_at(amps), implied: l.cells_volts_at(amps) + 1.0 };
        let test = LightTest::Cells { loads: vec![load(4.0), load(18.0)] };
        let at = |t: f32| moment(&show(PuzzleKind::Cells, Shown::Test(test.clone()), t), &l);
        assert_eq!((at(0.5).amps, at(0.5).gauge), (0.0, Some(l.emf)));
        assert_eq!((at(3.0).amps, at(3.0).pointer), (4.0, Some(load(4.0).implied)));
        assert_eq!((at(6.5).amps, at(6.5).gauge), (18.0, Some(load(18.0).volts)));
        assert!(at(6.5).eye < 0.5 && at(3.0).eye > at(6.5).eye, "Vernier's eye goes dim under the heavy load");
        assert_eq!(at(7.2).eye, 1.0);
    }

    #[test]
    fn a_blown_fuse_stops_the_current() {
        let l = Ch2Layout::generate(4);
        let stand = |end: StandEnd, t: f32| {
            let test = LightTest::Stand { length: 3.0, amps: 9.0, shares: [1.0; 3], end };
            moment(&show(PuzzleKind::Stand, Shown::Test(test), t), &l)
        };
        assert!(stand(StandEnd::BlewAtOnce, 0.9).amps > 0.0 && stand(StandEnd::BlewAtOnce, 1.5).amps == 0.0);
        let bridged = STAND_BRIDGED_AT as f32;
        assert_eq!(stand(StandEnd::Passed, bridged - 0.1).stand, [1.0; 3]);
        let short = stand(StandEnd::Passed, bridged + 0.2);
        assert!(short.bridged && short.stand == [0.0; 3] && short.amps > 9.0);
        assert_eq!(stand(StandEnd::Passed, bridged + 0.6).amps, 0.0);
        assert!(stand(StandEnd::HeldWhenBridged, bridged + 0.6).amps > 9.0, "it held");
    }

    #[test]
    fn every_experiment_shows_what_its_steps_say() {
        for kind in [PuzzleKind::LongBar, PuzzleKind::HarbourLamp, PuzzleKind::Break, PuzzleKind::Cells, PuzzleKind::Stand] {
            let (mut game, waking, b) = setup(7, 4);
            let puzzle = game.puzzle_of(kind);
            if kind == PuzzleKind::Cells {
                let id = game.def(puzzle).id.clone();
                game.save.placed.insert(id, physics_core::first_light::Cradle { blocks: 0, pack: true }.to_saved());
            }
            let Some(DemoPlayback::Circuit { steps }) = game.instance(puzzle).demo_raised(game.placed(puzzle)) else { panic!("{kind:?}") };
            let mut from = 0.0;
            for step in &steps {
                let s = show(kind, Shown::Demo(steps.clone()), from + 0.6);
                let m = moment(&s, &game.light);
                assert_eq!(m.amps, step.amps as f32, "{kind:?}: {step:?}");
                let brightest = m.stand.iter().chain(&m.small).chain([&m.harbour]).copied().fold(0.0, f32::max);
                let meant = step.lamps.iter().copied().fold(0.0, f64::max) as f32;
                assert!((brightest - meant).abs() < 1e-6, "{kind:?}: {step:?}");
                let running = loops(&game, &waking, &b, Some((&s, &m)), [12.0, 6.0]);
                assert!(running.iter().any(|x| x.amps > 0.0), "something runs in {kind:?}");
                from += step.seconds as f32;
            }
        }
    }

    #[test]
    fn a_path_is_walked_from_end_to_end() {
        let path = [Vec3::ZERO, Vec3::X * 3.0, Vec3::new(3.0, 0.0, 4.0)];
        assert_eq!(length(&path), 7.0);
        assert_eq!(along(&path, 0.0), Vec3::ZERO);
        assert_eq!(along(&path, 5.0), Vec3::new(3.0, 0.0, 2.0));
        assert_eq!(along(&path, 9.0), Vec3::new(3.0, 0.0, 4.0));
    }
}
