//! The second branch of the ancient road, where chapter 1.2's machines stand: a loop round the landing
//! site, from the west end of the supply rail to the pile and the long bar, up the west shore to the
//! harbour lamp, east along the shore of the bay over the break to the cradle and the stand, and back past
//! the wreck to the rail (see "The world of the chapter" in the curriculum).
//!
//! As with 1.1's machines, every length a puzzle depends on is built here in whole blocks from
//! [`Ch2Layout`]. The builders set their dark stone in pale stone, which carries nothing, and close each
//! loop with their quartz. What moves or is carried (the contacts, the cable, the pack, the copper bars)
//! is not blocks: see `circuitry` and `fittings`.

use crate::island::{GROUND, Inlay, Rect, Stonework, road};
use crate::state::{FIRST_LIGHT, PER_CHAPTER};
use crate::voxel::{VoxelWorld, hash01};
use bevy::prelude::*;
use physics_core::first_light::{Ch2Layout, GAPS, LAMP_SLIDE, MOST_TRAY, STAND_SLIDE, lamp_left};
use physics_core::matching::SOCKETS;
use physics_core::materials::Material;

/// Column of the pile's middle, and of the first metre of its two bars.
const PILE_X: i32 = 24;
const BAR_X: i32 = 28;
/// Column of the harbour lamp and of the sliding bar that runs south from it; the rail that feeds the
/// contact is two west of it, and the way back two east.
const LAMP_X: i32 = 14;
/// Column of the far post of the break. The near post stands the seed's distance west of it.
const FAR_POST_X: i32 = 52;
/// How deep the slip has carried the shore road down.
const SLIP: i32 = 4;
/// Column of the stand's first lamp, and how far apart they are.
const LAMPS_X: i32 = 58;
const LAMPS_APART: i32 = 3;

/// A bar with a contact that slides along it: where none of it is in the path, which way it runs, and how
/// long it is.
#[derive(Clone, Copy, Debug)]
pub struct Slide {
    pub zero: Vec3,
    pub along: Vec3,
    pub length: f32,
}

impl Slide {
    /// Where the contact stands with `metres` of bar in the path.
    pub fn at(&self, metres: f32) -> Vec3 {
        self.zero + self.along * metres.clamp(0.0, self.length)
    }
}

/// Where everything of chapter 1.2 stands. Points are on the ground unless they say otherwise.
#[derive(Clone, Debug)]
pub struct Branch {
    /// Foot of the pile's middle, and the top of its stack of rounds.
    pub pile: Vec3,
    pub pile_top: Vec3,
    /// The sample and the long bar: the end at the pile, and the far end.
    pub sample: [Vec3; 2],
    pub bar: [Vec3; 2],
    /// The harbour lamp's foot, and the middle of its light.
    pub lamp: Vec3,
    pub lamp_light: Vec3,
    pub lamp_slide: Slide,
    /// The two studs through which the pile feeds the lamp.
    pub held: [Vec3; 2],
    /// Feet of the posts either side of the break, and the terminals on top of them.
    pub near_post: Vec3,
    pub far_post: Vec3,
    pub terminals: [Vec3; 2],
    /// Where the reel of the ship's cable lies.
    pub reel: Vec3,
    /// Where the pack lies in the wreck.
    pub pack_home: Vec3,
    /// Where it rests in the cradle: the middle of its underside, on the cradle's table.
    pub cradle: Vec3,
    /// The tray's places for blocks of dark stone, from the pack outwards.
    pub tray: [Vec3; MOST_TRAY as usize],
    /// The stack of blocks for it.
    pub stack: Vec3,
    /// The cradle's column of quartz: the foot of its lit face.
    pub gauge: Vec3,
    /// The stand's contacts, by the nodes of its circuit: the two rails (their west ends), then each
    /// lamp's left and right. On top of the stand.
    pub contacts: [Vec3; 8],
    /// Where the stand's rails end in the east.
    pub rails_east: f32,
    /// Feet of the stand's lamps, on top of it.
    pub lamps: [Vec3; 3],
    pub stand_slide: Slide,
    /// The fuse holder, on top of the stand.
    pub holder: Vec3,
    /// Where the copper bars and the ship's fuses lie.
    pub bars: Vec3,
    pub fuses: Vec3,
    /// The middle of the stand, on top of it.
    pub stand: Vec3,
    /// The side-machine.
    pub matching: MatchingSite,
}

impl Branch {
    /// The two ends of a gap on the stand that a copper bar fits.
    pub fn gap(&self, gap: usize) -> [Vec3; 2] {
        let (a, b) = GAPS[gap];
        let (mut from, mut to) = (self.contacts[a], self.contacts[b]);
        // A rail runs the length of the stand, so a bar goes straight across to it.
        if a < 2 {
            from.x = to.x;
        }
        if b < 2 {
            to.x = from.x;
        }
        [from, to]
    }

    /// The middle of it.
    pub fn gap_middle(&self, gap: usize) -> Vec3 {
        let [a, b] = self.gap(gap);
        (a + b) / 2.0
    }
}

/// The matching lamp: the builders' side-machine between the beam and the bridge road.
#[derive(Clone, Debug)]
pub struct MatchingSite {
    /// Feet of the lamp whose brightness the machine sets, and of the one fed through the sockets.
    pub set: Vec3,
    pub fed: Vec3,
    /// The sockets, in the ground.
    pub sockets: [Vec3; SOCKETS],
    /// The stones' pile: a stack of each kind.
    pub stacks: [Vec3; 4],
    pub console: IVec3,
    pub lamp: Vec3,
    /// The path of quartz to the road, which lights as the machine wakes.
    pub path: Inlay,
}

/// The sites of chapter 1.2, kept flat like 1.1's: the railway's row is `line`.
pub fn zones(line: i32) -> Vec<Rect> {
    vec![
        // The pile, the sample and the long bar.
        Rect::new(22, line + 6, 38, line + 18),
        // The road up from the pile, past the landing site.
        Rect::new(21, line - 20, 30, line + 6),
        // The harbour lamp and its sliding bar.
        Rect::new(12, line - 28, 20, line + 2),
        // The near post of the break, however wide it is.
        Rect::new(16, line - 28, 28, line - 20),
        // The far post, the cradle and the stand.
        Rect::new(52, line - 30, 69, line - 18),
        // The matching lamp.
        Rect::new(88, line - 28, 99, line - 18),
    ]
}

/// The ground its stations' cameras look across: nothing tall grows there.
pub fn views(line: i32) -> Vec<Rect> {
    vec![Rect::new(14, line + 19, 64, line + 60), Rect::new(0, line - 34, 11, line + 8), Rect::new(6, line - 60, 64, line - 31)]
}

/// Everything the branch adds to the way: consoles, quartz, and the runs of its road.
pub struct Laid {
    pub sites: Branch,
    pub consoles: [IVec3; PER_CHAPTER],
    /// Where the lamp beside each console stands, from the console.
    pub lanterns: [IVec2; PER_CHAPTER],
    pub wake: [Vec<IVec3>; PER_CHAPTER],
    pub done: [Vec<IVec3>; PER_CHAPTER],
    /// The stretch from the supply rail back past the wreck to the pile.
    pub fork: Inlay,
    /// The stretch each machine's light runs on along.
    pub runs: [Inlay; PER_CHAPTER],
    pub stand: Stonework,
    pub pins: Vec<crate::island::Pin>,
}

/// The middle of the top of a ground-level cell.
fn on(x: i32, z: i32) -> Vec3 {
    Vec3::new(x as f32 + 0.5, GROUND as f32, z as f32 + 0.5)
}

/// Set quartz flush in the ground at each of `columns`, and list the cells.
fn inlaid(world: &mut VoxelWorld, columns: impl IntoIterator<Item = (i32, i32)>) -> Vec<IVec3> {
    columns
        .into_iter()
        .map(|(x, z)| {
            let cell = IVec3::new(x, GROUND - 1, z);
            world.set(cell, Material::Quartz);
            cell
        })
        .collect()
}

/// Lay the branch: `line` is the railway's row and `rail_x` the rail cart's column, `wreck` the wreck's
/// first cell, `bridge_road` the column of the road to the bridge, `slipway` where the skiff lies.
pub fn lay(world: &mut VoxelWorld, layout: &Ch2Layout, line: i32, rail_x: i32, wreck: IVec3, bridge_road: i32, slipway: Vec3) -> Laid {
    let g = GROUND;
    let pale = |world: &mut VoxelWorld, x0: i32, z0: i32, x1: i32, z1: i32| {
        world.fill(IVec3::new(x0, g - 1, z0), IVec3::new(x1, g - 1, z1), Material::Limestone);
    };

    // --- Puzzle 1: the pile, the sample and the long bar ---------------------------------------
    // Rounds of pale and dark stone, one on the other, under a crown of quartz. Two bars of dark stone
    // run east from it, flush with the ground, and one line of quartz between them carries the way back.
    let (pile_z, sample_z, bar_z) = (line + 12, line + 10, line + 14);
    for x in -2..=2 {
        for z in -2..=2i32 {
            if i32::abs(x) + z.abs() < 4 {
                for y in 0..6 {
                    world.set(IVec3::new(PILE_X + x, g + y, pile_z + z), if y % 2 == 0 { Material::Limestone } else { Material::DarkStone });
                }
            }
        }
    }
    let crown: Vec<IVec3> = [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)].map(|(x, z)| IVec3::new(PILE_X + x, g + 6, pile_z + z)).to_vec();
    crown.iter().for_each(|&c| world.set(c, Material::Quartz));
    let (sample, bar) = (layout.sample as i32, layout.bar as i32);
    pale(world, BAR_X - 1, sample_z - 1, BAR_X + bar + 1, bar_z + 1);
    world.fill(IVec3::new(BAR_X, g - 1, sample_z), IVec3::new(BAR_X + sample - 1, g - 1, sample_z), Material::DarkStone);
    world.fill(IVec3::new(BAR_X, g - 1, bar_z), IVec3::new(BAR_X + bar - 1, g - 1, bar_z), Material::DarkStone);
    // The studs that join each bar to the pile, the ends that turn back, and the way back between.
    let mut bar_quartz = inlaid(world, [(BAR_X - 1, bar_z)]);
    bar_quartz.extend(inlaid(world, (BAR_X - 1..=BAR_X + bar).map(|x| (x, pile_z))));
    bar_quartz.extend(inlaid(world, [(BAR_X + bar, bar_z - 1), (BAR_X + bar, bar_z)]));
    let sample_quartz = inlaid(world, [(BAR_X - 1, sample_z), (BAR_X + sample, sample_z), (BAR_X + sample, sample_z + 1)]);
    let end = |x: i32, z: i32| Vec3::new(x as f32, g as f32, z as f32 + 0.5);
    let sample_ends = [end(BAR_X, sample_z), end(BAR_X + sample, sample_z)];
    let bar_ends = [end(BAR_X, bar_z), end(BAR_X + bar, bar_z)];
    let mut pile_wake = crown;
    pile_wake.extend(sample_quartz);

    // --- Puzzle 2: the harbour lamp and its sliding bar -------------------------------------------
    // The bar runs south from the lamp's foot. The contact slides along it and along the rail that feeds
    // it, so only the bar between the contact and the lamp is in the path.
    let lamp_z = line - 26;
    let (slide_n, slide_s) = (lamp_z + 1, lamp_z + LAMP_SLIDE as i32);
    pale(world, LAMP_X - 2, lamp_z - 1, LAMP_X + 3, slide_s + 2);
    world.fill(IVec3::new(LAMP_X, g - 1, slide_n), IVec3::new(LAMP_X, g - 1, slide_s), Material::DarkStone);
    let feed_quartz = inlaid(world, (slide_n..=slide_s + 1).map(|z| (LAMP_X - 2, z)));
    let mut lamp_quartz = inlaid(world, (lamp_z..=slide_s + 1).rev().map(|z| (LAMP_X + 2, z)));
    lamp_quartz.extend(inlaid(world, [(LAMP_X + 1, lamp_z)]));
    world.fill(IVec3::new(LAMP_X, g, lamp_z), IVec3::new(LAMP_X, g + 6, lamp_z), Material::Limestone);
    let head = IVec3::new(LAMP_X, g + 7, lamp_z);
    world.set(head, Material::Quartz);
    world.set(head + IVec3::Y, Material::Limestone);
    lamp_quartz.push(head);

    // --- Puzzle 3: the break ----------------------------------------------------------------------
    // The shore road between the two posts has slid towards the bay: down in single steps, so it can be
    // walked, with what is left of the road's stone lying in it.
    let shore_z = line - 24;
    let near_x = FAR_POST_X - layout.gap as i32;
    for x in near_x + 1..FAR_POST_X {
        for z in line - 34..=line - 18 {
            let depth = (x - near_x).min(FAR_POST_X - x).min(SLIP).min(line - 17 - z).max(0);
            let top = g - depth;
            if world.surface(x, z) > top {
                world.fill(IVec3::new(x, top, z), IVec3::new(x, g + 20, z), Material::Air);
                let rubble = hash01(IVec3::new(x, 611, z));
                let by_road = (z - shore_z).abs() <= 3;
                let on_top = match rubble {
                    r if by_road && r < 0.10 => Material::DarkStone,
                    r if by_road && r < 0.34 => Material::Limestone,
                    _ => Material::Soil,
                };
                world.set(IVec3::new(x, top - 1, z), on_top);
            }
        }
    }
    let mut caps = Vec::new();
    for x in [near_x, FAR_POST_X] {
        world.fill(IVec3::new(x, g, shore_z), IVec3::new(x, g + 1, shore_z), Material::Limestone);
        caps.push(IVec3::new(x, g + 2, shore_z));
        world.set(caps[caps.len() - 1], Material::Quartz);
    }
    let terminals = caps.iter().map(|c| c.as_vec3() + Vec3::new(0.5, 1.0, 0.5)).collect::<Vec<_>>();

    // --- Puzzle 4: the cradle ---------------------------------------------------------------------
    // A table for the pack; the tray, four blocks long, running east from it; the way back behind; and
    // the column whose light climbs to the voltage there is.
    let cradle = IVec3::new(55, g, line - 21);
    world.set(cradle, Material::Limestone);
    pale(world, cradle.x + 1, cradle.z - 1, cradle.x + 6, cradle.z + 1);
    let mut cradle_done = inlaid(world, (cradle.x + 1..=cradle.x + 6).map(|x| (x, cradle.z - 1)));
    cradle_done.extend(inlaid(world, [(cradle.x + 6, cradle.z)]));
    let gauge = IVec3::new(cradle.x + 1, g, cradle.z - 2);
    world.fill(gauge, gauge + IVec3::Y * 5, Material::Limestone);
    let gauge_cap = gauge + IVec3::Y * 6;
    world.set(gauge_cap, Material::Quartz);
    let mut cradle_wake = inlaid(world, [(cradle.x, cradle.z + 1), (cradle.x + 1, cradle.z)]);
    cradle_wake.push(gauge_cap);

    // --- Puzzle 5: the stand ------------------------------------------------------------------------
    // It rises beside the cradle once the pack's numbers are known. The island is built awake, so it is
    // laid here and listed; what stands on it is not blocks.
    let (stand_n, stand_s) = (line - 28, line - 24);
    let (stand_w, stand_e) = (LAMPS_X - 2, LAMPS_X + 2 * LAMPS_APART + 2);
    let corners = [(stand_w, stand_n), (stand_e, stand_n), (stand_w, stand_s), (stand_e, stand_s)];
    let middles = [(stand_w, line - 26), (stand_e, line - 26)];
    let mut stand = Stonework { chapter: FIRST_LIGHT, stage: 4, rises: true, ..default() };
    for x in stand_w..=stand_e {
        for z in stand_n..=stand_s {
            let quartz = corners.contains(&(x, z)) || middles.contains(&(x, z));
            stand.cells.push((IVec3::new(x, g, z), if quartz { Material::Quartz } else { Material::Limestone }));
        }
    }
    for &(cell, material) in &stand.cells {
        world.set(cell, material);
    }
    let raised = |list: &[(i32, i32)]| list.iter().map(|&(x, z)| IVec3::new(x, g, z)).collect::<Vec<_>>();
    // Its sliding bar lies in the ground behind it, with the rail that takes the current on to the fuse.
    let slide_z = stand_n - 2;
    pale(world, stand_w - 2, slide_z - 1, stand_w - 2 + STAND_SLIDE as i32, slide_z + 1);
    world.fill(IVec3::new(stand_w - 2, g - 1, slide_z), IVec3::new(stand_w - 3 + STAND_SLIDE as i32, g - 1, slide_z), Material::DarkStone);
    let mut stand_wake = raised(&middles);
    stand_wake.extend(inlaid(world, (stand_w - 2..stand_w - 2 + STAND_SLIDE as i32).map(|x| (x, slide_z + 1))));
    let top = (g + 1) as f32;
    let at = |x: f32, z: i32| Vec3::new(x + 0.5, top, z as f32 + 0.5);
    let mut contacts = [Vec3::ZERO; 8];
    contacts[0] = at(stand_w as f32 + 0.6, stand_n);
    contacts[1] = at(stand_w as f32 + 0.6, stand_s);
    let lamps: [Vec3; 3] = std::array::from_fn(|i| at((LAMPS_X + LAMPS_APART * i as i32) as f32, line - 26));
    for (i, lamp) in lamps.iter().enumerate() {
        contacts[lamp_left(i)] = *lamp - Vec3::X;
        contacts[lamp_left(i) + 1] = *lamp + Vec3::X;
    }

    // --- The road ---------------------------------------------------------------------------------
    // From the rail's west end round it to the pile; up to the harbour lamp; along the shore to the
    // break; past it to the cradle; back past the wreck to the rail. Then from the stand down the shore
    // and on over the bed of the bay to the skiff.
    let consoles = [
        IVec3::new(31, g, line + 7),
        IVec3::new(19, g, line - 12),
        IVec3::new(near_x - 1, g, line - 21),
        IVec3::new(53, g, line - 19),
        IVec3::new(68, g, line - 26),
    ];
    let lanterns = [IVec2::new(-2, 0), IVec2::new(0, 2), IVec2::new(0, 2), IVec2::new(-2, 0), IVec2::new(0, 3)];
    let pack_home = wreck.as_vec3() + Vec3::new(4.5, 0.0, 3.0);
    let fork = causeway(world, &[(rail_x - 5, line - 3), (rail_x - 5, line + 3), (34, line + 7), (33, line + 8)]);
    let runs = [
        causeway(world, &[(29, line + 8), (27, line + 1), (25, line - 6), (21, line - 13)]),
        causeway(world, &[(21, line - 15), (near_x + 1, line - 17), (near_x, line - 21)]),
        Inlay { line: vec![Vec2::new(near_x as f32 + 0.5, shore_z as f32 + 0.5), Vec2::new(FAR_POST_X as f32 - 0.5, shore_z as f32 + 0.5)], cells: Vec::new() }
            .then(causeway(world, &[(FAR_POST_X, shore_z + 1), (54, shore_z + 1), (54, line - 20)])),
        causeway(world, &[(54, line - 18), (51, line - 13), (rail_x + 5, line - 3)]),
        under_the_bay(world, IVec2::new(67, line - 31), IVec2::new(slipway.x.floor() as i32 - 4, slipway.z.floor() as i32)),
    ];

    // --- The matching lamp -----------------------------------------------------------------------------
    let m = |x: i32, z: i32| on(93 + x, line - 23 + z);
    for (x, z) in [(-2, -3), (2, -3)] {
        world.set(IVec3::new(93 + x, g - 1, line - 23 + z), Material::Limestone);
    }
    pale(world, 89, line - 23, 97, line - 23);
    let matching = MatchingSite {
        set: m(-2, -3),
        fed: m(2, -3),
        sockets: std::array::from_fn(|i| m(-3 + 2 * i as i32, 0)),
        stacks: std::array::from_fn(|i| on(89 + 2 * i as i32, line - 19)),
        console: IVec3::new(97, g, line - 20),
        lamp: m(5, -4),
        path: road(world, &[(98, line - 23), (bridge_road - 2, line - 23)]),
    };

    let near_post = on(near_x, shore_z);
    let far_post = on(FAR_POST_X, shore_z);
    let sites = Branch {
        pile: on(PILE_X, pile_z),
        pile_top: on(PILE_X, pile_z) + Vec3::Y * 7.0,
        sample: sample_ends,
        bar: bar_ends,
        lamp: on(LAMP_X, lamp_z),
        lamp_light: head.as_vec3() + Vec3::splat(0.5),
        lamp_slide: Slide { zero: Vec3::new(LAMP_X as f32 + 0.5, g as f32, slide_n as f32), along: Vec3::Z, length: LAMP_SLIDE as f32 },
        held: [on(LAMP_X - 2, slide_s + 1), on(LAMP_X + 2, slide_s + 1)],
        near_post,
        far_post,
        terminals: [terminals[0], terminals[1]],
        reel: on(near_x - 1, shore_z - 2),
        pack_home,
        cradle: cradle.as_vec3() + Vec3::new(0.5, 1.0, 0.5),
        tray: std::array::from_fn(|i| on(cradle.x + 2 + i as i32, cradle.z)),
        stack: on(62, line - 19),
        gauge: gauge.as_vec3() + Vec3::new(0.5, 0.0, 1.0),
        contacts,
        rails_east: stand_e as f32 + 0.4,
        lamps,
        stand_slide: Slide { zero: Vec3::new(stand_w as f32 - 2.0, g as f32, slide_z as f32 + 0.5), along: Vec3::X, length: STAND_SLIDE as f32 },
        holder: Vec3::new(stand_w as f32 + 0.6, top, stand_n as f32 + 0.5),
        bars: on(65, line - 21),
        fuses: on(67, line - 22),
        stand: Vec3::new((stand_w + stand_e + 1) as f32 / 2.0, top, line as f32 - 25.5),
        matching,
    };

    let pin = |position: Vec3, label: &'static str| crate::island::Pin { position, label };
    // On the bay's side of the posts, which the station's camera looks from.
    let facing = Vec3::NEG_Z * 0.55;
    let pins = vec![
        pin(sample_ends[0], "Sample bar: near end"),
        pin(sample_ends[1], "Sample bar: far end"),
        pin(bar_ends[0], "Long bar: near end"),
        pin(bar_ends[1], "Long bar: far end"),
        pin(near_post + facing, "The break: near post"),
        pin(far_post + facing, "The break: far post"),
    ];
    Laid {
        sites,
        consoles,
        lanterns,
        wake: [pile_wake, feed_quartz, vec![caps[0]], cradle_wake, stand_wake],
        done: [bar_quartz, lamp_quartz, vec![caps[1]], cradle_done, raised(&corners)],
        fork,
        runs,
        stand,
        pins,
    }
}

/// The road, over the beach as well: the builders laid it on the sand as on the turf.
fn causeway(world: &mut VoxelWorld, points: &[(i32, i32)]) -> Inlay {
    // `road` only covers turf and soil, so the sand in its way stands in for soil while it is laid.
    let mut sand = Vec::new();
    for pair in points.windows(2) {
        let (a, b) = (IVec2::from(pair[0]), IVec2::from(pair[1]));
        for x in a.x.min(b.x) - 2..=a.x.max(b.x) + 2 {
            for z in a.y.min(b.y) - 2..=a.y.max(b.y) + 2 {
                let cell = IVec3::new(x, world.surface(x, z) - 1, z);
                if world.get(cell) == Material::Sand {
                    world.set(cell, Material::Soil);
                    sand.push(cell);
                }
            }
        }
    }
    let inlay = road(world, points);
    for cell in sand {
        if world.get(cell) == Material::Soil {
            world.set(cell, Material::Sand);
        }
    }
    inlay
}

/// The light's way from the stand to the skiff: a line of quartz down the shore, over the bed of the bay
/// and up the other side, set in whatever the ground is there.
fn under_the_bay(world: &mut VoxelWorld, from: IVec2, to: IVec2) -> Inlay {
    let (a, b) = (from.as_vec2() + Vec2::splat(0.5), to.as_vec2() + Vec2::splat(0.5));
    let length = a.distance(b);
    let mut inlay = Inlay { line: vec![a, b], cells: Vec::new() };
    let steps = length.ceil() as i32 * 2;
    for i in 0..=steps {
        let s = length * i as f32 / steps as f32;
        let p = a.lerp(b, s / length).floor().as_ivec2();
        let cell = IVec3::new(p.x, world.surface(p.x, p.y) - 1, p.y);
        // Not over a wall, nor through anything the builders or the castaway made.
        let natural = matches!(world.get(cell), Material::Grass | Material::Soil | Material::Sand | Material::Limestone | Material::Rock);
        if cell.y > 0 && cell.y < GROUND && natural {
            world.set(cell, Material::Quartz);
            inlay.cells.push((cell, s));
        }
    }
    inlay
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::island::{Sites, build_seed};
    use crate::state::place_of;
    use std::collections::HashSet;

    /// The columns that can be walked to from the landing site: one block up or down at a time, and never
    /// through deep water.
    fn walkable(world: &VoxelWorld, sites: &Sites) -> HashSet<IVec2> {
        let start = sites.spawn.floor().as_ivec3().xz();
        let (mut seen, mut next) = (HashSet::from([start]), vec![start]);
        while let Some(c) = next.pop() {
            for step in [IVec2::X, IVec2::NEG_X, IVec2::Y, IVec2::NEG_Y] {
                let to = c + step;
                let (from_y, to_y) = (world.surface(c.x, c.y), world.surface(to.x, to.y));
                if (0..180).contains(&to.x) && (60..250).contains(&to.y) && (to_y - from_y).abs() <= 1 && to_y >= GROUND - 2 && seen.insert(to) {
                    next.push(to);
                }
            }
        }
        seen
    }

    #[test]
    fn every_station_and_everything_to_carry_can_be_walked_to() {
        for seed in 0..60 {
            let (world, sites) = build_seed(seed);
            let ground = walkable(&world, &sites);
            let near = |at: Vec3| {
                let c = at.floor().as_ivec3().xz();
                (-1..=1).any(|x| (-1..=1).any(|z| ground.contains(&(c + IVec2::new(x, z)))))
            };
            let b = &sites.branch;
            for console in &sites.stations[PER_CHAPTER..] {
                assert!(near(console.as_vec3()), "seed {seed}: the console at {console}");
            }
            let mut things = vec![b.reel, b.pack_home, b.cradle, b.stack, b.bars, b.fuses, b.near_post, b.far_post, b.matching.console.as_vec3()];
            things.extend(b.matching.stacks);
            things.extend(b.matching.sockets);
            things.extend(b.tray);
            for (i, at) in things.into_iter().enumerate() {
                assert!(near(at), "seed {seed}: thing {i} at {at}");
            }
        }
    }

    #[test]
    fn the_sites_are_level_and_nothing_stands_on_the_bars() {
        for seed in 0..100 {
            let layout = Ch2Layout::generate(seed);
            let (world, sites) = build_seed(seed);
            let b = &sites.branch;
            let level = |from: Vec3, to: Vec3, what: &str| {
                let steps = from.distance(to).ceil() as i32;
                for i in 0..steps {
                    let p = from.lerp(to, (i as f32 + 0.5) / steps as f32);
                    assert_eq!(world.surface(p.x.floor() as i32, p.z.floor() as i32), GROUND, "seed {seed}: {what} at {p}");
                }
            };
            level(b.sample[0], b.sample[1], "the sample bar");
            level(b.bar[0], b.bar[1], "the long bar");
            level(b.lamp_slide.at(0.0), b.lamp_slide.at(b.lamp_slide.length), "the lamp's sliding bar");
            level(b.stand_slide.at(0.0), b.stand_slide.at(b.stand_slide.length), "the stand's sliding bar");
            level(b.tray[0], b.tray[b.tray.len() - 1], "the tray");
            // The bars are as long as the layout says, and so is the gap.
            assert_eq!(b.sample[0].distance(b.sample[1]), layout.sample as f32, "seed {seed}");
            assert_eq!(b.bar[0].distance(b.bar[1]), layout.bar as f32, "seed {seed}");
            assert_eq!(b.terminals[0].distance(b.terminals[1]), layout.gap as f32, "seed {seed}");
        }
    }

    #[test]
    fn the_roads_quartz_is_level_but_for_the_break_and_the_bay() {
        for seed in 0..100 {
            let (_, sites) = build_seed(seed);
            for (i, run) in sites.way.runs.iter().enumerate().skip(PER_CHAPTER).chain([(PER_CHAPTER, &sites.way.fork)]) {
                let (_, place) = place_of(i);
                // The first run after the break starts with the ship's cable, and the last goes under the bay.
                if place == 2 || place == 4 {
                    continue;
                }
                for (cell, _) in &run.cells {
                    assert!((cell.y - (GROUND - 1)).abs() <= 1, "seed {seed}: run {i} dips to {cell}");
                }
            }
        }
    }
}
