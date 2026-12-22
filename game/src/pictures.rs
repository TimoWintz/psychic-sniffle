//! The handbook's moving pictures for chapter 1.2 (`handbook` plays them, as it does chapter 1.1's): Earth
//! scenes for current, voltage and what goes with them. Their distances are drawing units, about a metre
//! each. Nothing here is a number the player uses.

use crate::handbook::{Pen, Timing, Track, faded, ground};
use bevy_egui::egui::{self, Align2, Color32, Stroke};
use physics_core::content::Scene;

const INK: Color32 = Color32::from_rgb(30, 36, 48);
const WALL: Color32 = Color32::from_rgb(232, 220, 200);
const FLOOR: Color32 = Color32::from_rgb(150, 110, 78);
const NIGHT: Color32 = Color32::from_rgb(28, 34, 58);
const METAL: Color32 = Color32::from_rgb(120, 128, 140);
const BULB: Color32 = Color32::from_rgb(255, 222, 120);
const UNLIT: Color32 = Color32::from_rgb(96, 92, 84);
const COPPER: Color32 = Color32::from_rgb(200, 120, 60);
const WATER: Color32 = Color32::from_rgb(70, 140, 220);
const RED: Color32 = Color32::from_rgb(200, 60, 40);
const GREEN: Color32 = Color32::from_rgb(40, 140, 70);

pub fn timing(scene: Scene) -> Timing {
    let duration = match scene {
        Scene::Turnstile => 6.0,
        Scene::SkiLift => 8.0,
        Scene::Dimmer => DIMMER_STEP * DIMMER_STEPS as f64,
        Scene::TreeLights | Scene::HouseLamps | Scene::Headlights | Scene::Toaster => 5.0,
        Scene::TwoMeters => 6.0,
        Scene::GardenHose => 5.0,
        Scene::Seedlings => 5.0,
        _ => unreachable!("{scene:?} is chapter 1.1's"),
    };
    Timing { duration, slow: 1.0, strobe: f64::INFINITY }
}

/// The part of the scene the picture shows: left, right, bottom, top.
pub fn view(scene: Scene) -> [f64; 4] {
    match scene {
        Scene::Turnstile => [-6.5, 6.5, -0.7, 4.6],
        _ => [0.0, 13.0, -0.6, 5.4],
    }
}

/// People go by at one a second, a metre apart. The turnstiles stand a whole number of metres apart, so
/// both count the same.
const GATES: [f64; 2] = [-2.5, 2.5];
const WALKERS: usize = 12;

fn walker(i: usize, t: f64) -> f64 {
    (i as f64 + t).rem_euclid(WALKERS as f64) - WALKERS as f64 / 2.0
}

/// How many people have gone through each gate.
fn counted(gate: f64, t: f64) -> u32 {
    (0..WALKERS)
        .filter(|&i| {
            let from = i as f64 - WALKERS as f64 / 2.0;
            // Each passes the gate once at most while the picture plays.
            [0.0, WALKERS as f64].iter().any(|lap| from < gate + lap && from + t >= gate + lap)
        })
        .count() as u32
}

/// The lift's foot and top, and where a skier is, a share `p` of the way round: up on the cable in the
/// first half, down on the snow in the second.
const LIFT: [(f64, f64); 2] = [(1.6, 0.4), (10.4, 3.6)];
const CABLE_ABOVE: f64 = 1.3;

fn skier(p: f64) -> (f64, f64) {
    let p = p.rem_euclid(1.0);
    let (up, s) = if p < 0.5 { (true, 2.0 * p) } else { (false, 2.0 - 2.0 * p) };
    let [(x0, y0), (x1, y1)] = LIFT;
    (x0 + (x1 - x0) * s, y0 + (y1 - y0) * s + if up { CABLE_ABOVE - 0.55 } else { 0.0 })
}

const DIMMER_STEPS: usize = 5;
const DIMMER_STEP: f64 = 1.1;

/// How far the dimmer is turned up, in even steps from 1.
fn dimmer(t: f64) -> usize {
    ((t / DIMMER_STEP + 1e-9).floor() as usize + 1).min(DIMMER_STEPS)
}

/// When a bulb breaks, a lamp is switched off and on again, the starter turns, and the toaster shorts.
const BREAKS: f64 = 2.2;
const SWITCHED: [f64; 2] = [1.6, 3.8];
const STARTER: [f64; 2] = [1.4, 3.6];
const SHORTED: f64 = 2.0;
const BLOWN: f64 = 2.5;

/// Water from each hose, as buckets a second: short, long, and long but twice as thick across.
const HOSES: [f64; 3] = [0.16, 0.08, 0.16];
const BUCKET: f64 = 1.1;

/// The kettle and the phone charger on the same sockets, in watts, and turns of the kettle's meter a
/// second.
const APPLIANCES: [f64; 2] = [2000.0, 20.0];
const KETTLE_TURNS: f64 = 1.0;

/// How tall the seedlings get: in full light and watered, in less light, and in less light with less
/// water.
const SEEDLINGS: [f64; 3] = [2.0, 1.2, 0.7];

/// The top of the sill the pots stand on, and of the pots.
const SILL: f64 = 1.6;
const POT: f64 = SILL + 0.8;

fn grown(pot: usize, t: f64) -> f64 {
    let s = (t / 4.4).clamp(0.0, 1.0);
    0.15 + (SEEDLINGS[pot] - 0.15) * s * s * (3.0 - 2.0 * s)
}

/// What moves in a scene, `t` seconds after it starts.
pub fn tracks(scene: Scene, t: f64) -> Vec<Track> {
    let at = |now: (f64, f64)| Track { now, ghosts: Vec::new() };
    match scene {
        Scene::Turnstile => (0..WALKERS).map(|i| at((walker(i, t), 0.0))).collect(),
        Scene::SkiLift => (0..8).map(|i| at(skier(i as f64 / 8.0 + t / 8.0))).collect(),
        Scene::Dimmer => vec![at((dimmer(t) as f64, 0.0))],
        Scene::GardenHose => HOSES.iter().enumerate().map(|(i, rate)| at((11.0, hose_y(i) - 0.55 + BUCKET * rate * t))).collect(),
        Scene::Seedlings => (0..3).map(|pot| at((pot_x(pot), POT + grown(pot, t)))).collect(),
        _ => Vec::new(),
    }
}

pub fn draw(pen: &Pen, scene: Scene, tracks: &[Track], t: f64) {
    match scene {
        Scene::Turnstile => turnstile(pen, tracks, t),
        Scene::SkiLift => ski_lift(pen, tracks),
        Scene::Dimmer => dimmer_room(pen, t),
        Scene::TreeLights => tree_lights(pen, t),
        Scene::TwoMeters => two_meters(pen, t),
        Scene::GardenHose => garden_hose(pen, t),
        Scene::Headlights => headlights(pen, t),
        Scene::HouseLamps => house_lamps(pen, t),
        Scene::Toaster => toaster(pen, t),
        Scene::Seedlings => seedlings(pen, t),
        _ => unreachable!("{scene:?} is chapter 1.1's"),
    }
}

/// A room: its wall and floor.
fn room(pen: &Pen, scene: Scene, wall: Color32) {
    let [x0, x1, y0, y1] = view(scene);
    pen.rect((x0 - 3.0, y1 + 1.0), (x1 + 3.0, 0.0), 0.0, wall);
    pen.rect((x0 - 3.0, 0.0), (x1 + 3.0, y0 - 1.0), 0.0, FLOOR);
}

fn person(pen: &Pen, (x, y): (f64, f64), coat: Color32) {
    pen.rect((x - 0.17, y + 1.25), (x + 0.17, y + 0.6), 2.0, coat);
    pen.line((x - 0.07, y + 0.6), (x - 0.12, y), Stroke::new(2.0, INK));
    pen.line((x + 0.07, y + 0.6), (x + 0.12, y), Stroke::new(2.0, INK));
    pen.painter.circle_filled(pen.at((x, y + 1.45)), 0.17 * pen.scale, Color32::from_rgb(235, 190, 150));
}

const COATS: [Color32; 4] = [Color32::from_rgb(200, 70, 60), Color32::from_rgb(60, 100, 170), Color32::from_rgb(70, 140, 90), Color32::from_rgb(220, 170, 60)];

fn turnstile(pen: &Pen, tracks: &[Track], t: f64) {
    room(pen, Scene::Turnstile, WALL);
    for (i, walker) in tracks.iter().enumerate() {
        person(pen, walker.now, COATS[i % COATS.len()]);
    }
    for gate in GATES {
        pen.rect((gate - 0.12, 1.0), (gate + 0.12, 0.0), 1.0, METAL);
        // Its arms, a quarter turn for each person.
        let turn = t.fract() * std::f64::consts::FRAC_PI_2;
        for k in 0..2 {
            let a = turn + k as f64 * std::f64::consts::FRAC_PI_2;
            let (dx, dy) = (0.45 * a.cos(), 0.3 * a.sin());
            pen.line((gate - dx, 0.85 - dy), (gate + dx, 0.85 + dy), Stroke::new(2.5, INK));
        }
        pen.rect((gate - 1.25, 3.7), (gate + 1.25, 2.4), 3.0, INK);
        let n = counted(gate, t);
        pen.text((gate, 3.05), Align2::CENTER_CENTER, format!("{n} people in {t:.0} s"), 11.0, Color32::from_rgb(255, 217, 120));
    }
}

fn ski_lift(pen: &Pen, tracks: &[Track]) {
    let [x0, x1, y0, _] = view(Scene::SkiLift);
    let [foot, top] = LIFT;
    // The hill, all snow.
    let snow = Color32::from_rgb(240, 246, 252);
    let hill = [(x0 - 3.0, foot.1 - 0.4), (foot.0, foot.1), top, (x1 + 3.0, top.1 + 0.1), (x1 + 3.0, y0 - 1.0), (x0 - 3.0, y0 - 1.0)];
    let mut mesh = egui::Mesh::default();
    for p in hill {
        mesh.colored_vertex(pen.at(p), snow);
    }
    for (a, b, c) in [(0, 1, 5), (1, 2, 5), (2, 4, 5), (2, 3, 4)] {
        mesh.add_triangle(a, b, c);
    }
    pen.painter.add(mesh);
    // Its cable, on two posts.
    for (x, y) in [foot, top] {
        pen.line((x, y), (x, y + CABLE_ABOVE + 0.25), Stroke::new(3.0, METAL));
    }
    pen.line((foot.0, foot.1 + CABLE_ABOVE), (top.0, top.1 + CABLE_ABOVE), Stroke::new(1.5, INK));
    for (i, skier) in tracks.iter().enumerate() {
        let (x, y) = skier.now;
        let on_lift = y > foot.1 + (top.1 - foot.1) * (x - foot.0) / (top.0 - foot.0) + 0.3;
        if on_lift {
            pen.line((x, y + 0.2), (x, y + 0.55), Stroke::new(1.0, INK));
        } else {
            pen.line((x - 0.35, y - 0.12), (x + 0.35, y + 0.13), Stroke::new(2.0, INK));
        }
        pen.rect((x - 0.13, y + 0.5), (x + 0.13, y + 0.05), 2.0, COATS[i % COATS.len()]);
        pen.painter.circle_filled(pen.at((x, y + 0.62)), 0.13 * pen.scale, Color32::from_rgb(235, 190, 150));
    }
    // The height is the same for everyone.
    let x = 11.6;
    pen.line((x, foot.1), (x, top.1), Stroke::new(1.5, INK));
    pen.line((x - 0.2, foot.1), (x + 0.2, foot.1), Stroke::new(1.5, INK));
    pen.line((x - 0.2, top.1), (x + 0.2, top.1), Stroke::new(1.5, INK));
    pen.text((x + 0.2, (foot.1 + top.1) / 2.0), Align2::LEFT_CENTER, "height", 11.0, INK);
    pen.text((foot.0 + 2.0, foot.1 + 3.0), Align2::CENTER_CENTER, "up on the lift", 11.0, INK);
    pen.text((7.8, 1.2), Align2::CENTER_CENTER, "down on the snow", 11.0, INK);
}

/// A bulb with its light round it, `glow` from 0 to 1.
fn bulb(pen: &Pen, at: (f64, f64), radius: f64, glow: f64) {
    let p = pen.at(at);
    let r = radius as f32 * pen.scale;
    if glow > 0.0 {
        for ring in 1..=3 {
            pen.painter.circle_filled(p, r * (1.0 + ring as f32 * 0.7), faded(BULB, (glow * 42.0) as u8));
        }
    }
    let mix = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * glow.clamp(0.0, 1.0)) as u8;
    let fill = Color32::from_rgb(mix(UNLIT.r(), BULB.r()), mix(UNLIT.g(), BULB.g()), mix(UNLIT.b(), BULB.b()));
    pen.painter.circle(p, r, fill, Stroke::new(1.0, INK));
}

fn dimmer_room(pen: &Pen, t: f64) {
    room(pen, Scene::Dimmer, Color32::from_rgb(120, 116, 128));
    let step = dimmer(t);
    let share = step as f64 / DIMMER_STEPS as f64;
    // The lamp on its flex, and the dial that sets it.
    pen.line((2.8, 5.4), (2.8, 4.0), Stroke::new(1.5, INK));
    bulb(pen, (2.8, 3.7), 0.35, share * share);
    let dial = (2.8, 1.5);
    pen.painter.circle(pen.at(dial), 0.6 * pen.scale, Color32::from_rgb(240, 240, 235), Stroke::new(1.5, INK));
    let angle = std::f64::consts::PI * (1.25 - 1.5 * (step - 1) as f64 / (DIMMER_STEPS - 1) as f64);
    pen.line(dial, (dial.0 + 0.5 * angle.cos(), dial.1 + 0.5 * angle.sin()), Stroke::new(3.0, RED));
    // The current at each step so far, side by side.
    let (left, base, wide, tall) = (6.0, 0.9, 0.9, 3.2);
    pen.rect((left - 0.5, base + tall + 0.9), (left + 6.4, base - 0.65), 3.0, Color32::from_rgb(240, 240, 235));
    pen.text((left - 0.2, base + tall + 0.5), Align2::LEFT_CENTER, "current at each step of the dial", 10.0, INK);
    for k in 1..=step {
        let x = left + (k - 1) as f64 * 1.2;
        pen.rect((x, base + tall * k as f64 / DIMMER_STEPS as f64), (x + wide, base), 1.0, Color32::from_rgb(60, 80, 140));
        pen.text((x + wide / 2.0, base - 0.08), Align2::CENTER_TOP, k, 10.0, INK);
    }
    pen.line((left - 0.2, base), (left + 6.0, base), Stroke::new(1.0, INK));
}

fn tree_lights(pen: &Pen, t: f64) {
    room(pen, Scene::TreeLights, Color32::from_rgb(58, 60, 88));
    let green = Color32::from_rgb(40, 100, 60);
    pen.rect((6.2, 0.6), (6.8, 0.0), 0.0, FLOOR);
    for (y, half, tall) in [(0.6, 2.6, 2.0), (1.9, 2.1, 1.7), (3.1, 1.5, 1.6)] {
        let mut mesh = egui::Mesh::default();
        for p in [(6.5 - half, y), (6.5 + half, y), (6.5, y + tall)] {
            mesh.colored_vertex(pen.at(p), green);
        }
        mesh.add_triangle(0, 1, 2);
        pen.painter.add(mesh);
    }
    // One path of wire, from one side of the plug through every bulb and back to the other.
    let bulbs = [(4.6, 1.2), (5.9, 1.0), (7.2, 1.2), (8.1, 1.6), (7.3, 2.4), (6.1, 2.3), (5.6, 3.2), (6.7, 3.6)];
    let mut path = vec![(1.0, 0.35), (2.6, 0.5)];
    path.extend(bulbs);
    path.extend([(9.4, 3.4), (10.4, 0.3), (1.0, 0.15)]);
    pen.painter.line(path.iter().map(|p| pen.at(*p)).collect(), Stroke::new(1.2, Color32::from_rgb(190, 190, 170)));
    pen.rect((0.5, 0.6), (1.1, 0.0), 2.0, Color32::from_rgb(230, 230, 225));
    let broken = t >= BREAKS;
    for (i, at) in bulbs.into_iter().enumerate() {
        bulb(pen, at, 0.16, if broken { 0.0 } else { 1.0 });
        if broken && i == 4 {
            let r = 0.28;
            pen.line((at.0 - r, at.1 - r), (at.0 + r, at.1 + r), Stroke::new(2.0, RED));
            pen.line((at.0 - r, at.1 + r), (at.0 + r, at.1 - r), Stroke::new(2.0, RED));
            pen.text((at.0 + 1.3, at.1 + 0.4), Align2::LEFT_CENTER, "one bulb breaks", 11.0, Color32::from_rgb(255, 170, 150));
        }
    }
}

/// How many times a meter's disc has turned, for something that takes this many watts.
fn turns(watts: f64, t: f64) -> f64 {
    KETTLE_TURNS * watts / APPLIANCES[0] * t
}

fn two_meters(pen: &Pen, t: f64) {
    room(pen, Scene::TwoMeters, WALL);
    for (i, watts) in APPLIANCES.into_iter().enumerate() {
        let x = 3.3 + 6.4 * i as f64;
        // The meter on the wall: a disc that turns with the power, seen from the front.
        pen.rect((x - 1.2, 5.1), (x + 1.2, 3.0), 4.0, Color32::from_rgb(70, 74, 84));
        let centre = (x, 4.05);
        let r = 0.72;
        pen.painter.circle(pen.at(centre), r as f32 * pen.scale, Color32::from_rgb(210, 214, 220), Stroke::new(1.0, INK));
        let a = std::f64::consts::FRAC_PI_2 - turns(watts, t) * std::f64::consts::TAU;
        pen.line(centre, (centre.0 + r * a.cos(), centre.1 + r * a.sin()), Stroke::new(3.0, RED));
        // Down to the socket and what is plugged in.
        pen.line((x, 3.0), (x, 1.9), Stroke::new(1.5, INK));
        pen.rect((x - 0.25, 2.1), (x + 0.25, 1.6), 2.0, Color32::from_rgb(245, 245, 240));
        if i == 0 {
            let kettle = Color32::from_rgb(180, 190, 200);
            pen.rect((x - 0.75, 1.25), (x + 0.55, 0.1), 6.0, kettle);
            pen.rect((x - 0.35, 1.4), (x + 0.15, 1.2), 2.0, INK);
            pen.line((x + 0.5, 1.0), (x + 0.95, 1.25), Stroke::new(4.0, kettle));
            pen.line((x + 0.05, 1.7), (x + 0.3, 1.1), Stroke::new(1.5, INK));
            for k in 0..3 {
                let s = (t * 0.8 + k as f64 / 3.0).fract();
                pen.painter.circle_filled(
                    pen.at((x + 1.1 + 0.15 * (s * 7.0).sin(), 1.35 + 0.9 * s)),
                    0.13 * pen.scale,
                    faded(Color32::WHITE, (170.0 * (1.0 - s)) as u8),
                );
            }
        } else {
            pen.line((x, 1.7), (x + 0.5, 0.7), Stroke::new(1.2, INK));
            pen.rect((x + 0.2, 0.85), (x + 0.75, 0.05), 2.0, INK);
            pen.rect((x + 0.26, 0.78), (x + 0.69, 0.14), 1.0, Color32::from_rgb(110, 200, 140));
        }
        let name = ["kettle", "phone charger"][i];
        pen.text((x + 1.4, 4.05), Align2::LEFT_CENTER, format!("{name}\n{watts:.0} W"), 11.0, INK);
    }
}

fn hose_y(i: usize) -> f64 {
    4.4 - 1.75 * i as f64
}

fn garden_hose(pen: &Pen, t: f64) {
    let [x0, x1, ..] = view(Scene::GardenHose);
    ground(pen, x0 - 3.0, x1 + 3.0, 0.0, 1.0);
    let green = Color32::from_rgb(40, 130, 80);
    for (i, rate) in HOSES.into_iter().enumerate() {
        let y = hose_y(i);
        let (long, thick) = (i > 0, i == 2);
        // The tap, and the hose from it: a long one has loops lying in it.
        pen.rect((1.5, y + 0.3), (1.9, y - 0.3), 1.0, METAL);
        let start = 1.9;
        let end = 9.9;
        let stroke = Stroke::new(if thick { 7.0 } else { 3.0 }, green);
        if long {
            let line: Vec<_> = (0..=120)
                .map(|k| {
                    let s = k as f64 / 120.0;
                    let a = s * std::f64::consts::TAU * 4.0;
                    pen.at((start + (end - start) * s - 0.55 * a.sin(), y + 0.42 * (1.0 - a.cos()) * 0.5))
                })
                .collect();
            pen.painter.line(line, stroke);
        } else {
            // A short one: its tap stands close to the bucket.
            pen.rect((1.4, y + 0.35), (2.0, y - 0.35), 0.0, Color32::from_rgb(150, 194, 226));
            pen.rect((7.5, y + 0.3), (7.9, y - 0.3), 1.0, METAL);
            pen.line((7.9, y), (end, y), stroke);
        }
        // The water, as thick as there is of it, and the bucket it fills.
        let pour = (rate / HOSES[0] * 4.0) as f32;
        pen.line((end, y), (10.6, y - 0.1), Stroke::new(pour, WATER));
        pen.line((10.6, y - 0.1), (11.0, y - 0.5), Stroke::new(pour, WATER));
        let floor = y - 0.55;
        pen.rect((10.5, floor + BUCKET * rate * t), (11.7, floor), 0.0, WATER);
        for (a, b) in [((10.5, floor + BUCKET), (10.5, floor)), ((10.5, floor), (11.7, floor)), ((11.7, floor), (11.7, floor + BUCKET))] {
            pen.line(a, b, Stroke::new(1.5, INK));
        }
        let name = ["short and thin", "long and thin", "long and thick"][i];
        pen.text((0.1, y - 0.45), Align2::LEFT_TOP, name, 10.0, INK);
    }
}

fn headlights(pen: &Pen, t: f64) {
    let [x0, x1, y0, y1] = view(Scene::Headlights);
    pen.rect((x0 - 3.0, y1 + 1.0), (x1 + 3.0, 0.0), 0.0, NIGHT);
    pen.rect((x0 - 3.0, 0.0), (x1 + 3.0, y0 - 1.0), 0.0, Color32::from_rgb(50, 52, 58));
    let starting = (STARTER[0]..STARTER[1]).contains(&t);
    let glow = if starting { 0.35 } else { 1.0 };
    // The light on the road ahead.
    let mut beam = egui::Mesh::default();
    let near = faded(BULB, (glow * 170.0) as u8);
    let far = faded(BULB, 0);
    for (p, colour) in [((6.4, 1.15), near), ((x1 + 1.0, 2.3), far), ((x1 + 1.0, 0.0), far), ((6.4, 0.85), near)] {
        beam.colored_vertex(pen.at(p), colour);
    }
    beam.add_triangle(0, 1, 2);
    beam.add_triangle(0, 2, 3);
    pen.painter.add(beam);
    let body = Color32::from_rgb(150, 50, 50);
    let shake = if starting { 0.03 * (t * 40.0).sin() } else { 0.0 };
    pen.rect((1.6, 1.35 + shake), (6.4, 0.45), 5.0, body);
    pen.rect((2.5, 2.2 + shake), (4.9, 1.3), 6.0, body);
    pen.rect((2.75, 2.05 + shake), (4.65, 1.4), 3.0, Color32::from_rgb(90, 110, 140));
    for x in [2.6, 5.4] {
        pen.painter.circle(pen.at((x, 0.42)), 0.42 * pen.scale, INK, Stroke::new(2.0, METAL));
    }
    bulb(pen, (6.35, 1.0), 0.14, glow);
    pen.text((4.0, 3.2), Align2::CENTER_CENTER, if starting { "starter turning" } else { "lights on" }, 12.0, Color32::from_rgb(220, 226, 240));
    // The battery's voltage.
    let (left, base, tall) = (9.6, 3.0, 1.9);
    let volts = if starting { 9.0 } else { 12.5 };
    pen.rect((left, base + tall), (left + 0.7, base), 1.0, Color32::from_rgb(60, 66, 84));
    pen.rect((left, base + tall * volts / 14.0), (left + 0.7, base), 1.0, if starting { RED } else { GREEN });
    pen.text((left + 0.9, base + tall / 2.0), Align2::LEFT_CENTER, format!("battery\n{volts:.1} V"), 11.0, Color32::from_rgb(220, 226, 240));
}

fn house_lamps(pen: &Pen, t: f64) {
    let [x0, x1, _, y1] = view(Scene::HouseLamps);
    pen.rect((x0 - 3.0, y1 + 1.0), (x1 + 3.0, 0.0), 0.0, NIGHT);
    ground(pen, x0 - 3.0, x1 + 3.0, 0.0, 1.0);
    // The house, open at the front.
    pen.rect((2.4, 4.3), (10.6, 0.0), 0.0, Color32::from_rgb(120, 78, 64));
    let mut roof = egui::Mesh::default();
    for p in [(1.9, 4.3), (11.1, 4.3), (6.5, 5.5)] {
        roof.colored_vertex(pen.at(p), Color32::from_rgb(80, 56, 56));
    }
    roof.add_triangle(0, 1, 2);
    pen.painter.add(roof);
    let off = (SWITCHED[0]..SWITCHED[1]).contains(&t);
    // Two supply lines, with every lamp joined straight across them.
    let (feed, back) = (4.05, 0.3);
    for (i, x) in [3.5, 5.5, 7.5, 9.5].into_iter().enumerate() {
        let lit = !(off && i == 2);
        let wall = if lit { Color32::from_rgb(236, 214, 160) } else { Color32::from_rgb(64, 62, 76) };
        pen.rect((x - 0.85, 3.7), (x + 0.85, 0.65), 2.0, wall);
        pen.line((x, feed), (x, 2.8), Stroke::new(1.5, COPPER));
        pen.line((x, 2.2), (x, back), Stroke::new(1.5, COPPER));
        bulb(pen, (x, 2.5), 0.28, if lit { 1.0 } else { 0.0 });
        if !lit {
            // Its switch, open.
            pen.rect((x - 0.12, 1.75), (x + 0.12, 1.3), 0.0, wall);
            pen.line((x, 1.3), (x + 0.35, 1.7), Stroke::new(2.0, COPPER));
            pen.text((x, 3.35), Align2::CENTER_CENTER, "off", 11.0, Color32::from_rgb(220, 226, 240));
        }
    }
    for y in [feed, back] {
        pen.line((2.6, y), (9.5, y), Stroke::new(2.0, COPPER));
    }
}

fn toaster(pen: &Pen, t: f64) {
    room(pen, Scene::Toaster, WALL);
    let (shorted, blown) = (t >= SHORTED, t >= BLOWN);
    let live = !blown;
    let wire = Stroke::new(2.0, if shorted && !blown { RED } else { INK });
    // The fuse box in the hall, and the wires from it.
    pen.rect((0.8, 4.6), (3.2, 2.2), 3.0, Color32::from_rgb(225, 225, 220));
    pen.text((2.0, 4.3), Align2::CENTER_CENTER, "fuse box", 10.0, INK);
    pen.rect((1.2, 3.5), (2.8, 3.0), 4.0, Color32::from_rgb(250, 250, 250));
    if live {
        pen.line((1.3, 3.25), (2.7, 3.25), Stroke::new(2.0, COPPER));
    } else {
        pen.line((1.3, 3.25), (1.75, 3.3), Stroke::new(2.0, COPPER));
        pen.line((2.25, 3.2), (2.7, 3.25), Stroke::new(2.0, COPPER));
        pen.painter.circle_filled(pen.at((2.0, 3.25)), 0.22 * pen.scale, faded(INK, 120));
        pen.text((2.0, 2.6), Align2::CENTER_CENTER, "blown", 11.0, RED);
    }
    pen.line((2.7, 3.25), (4.4, 3.25), wire);
    pen.line((4.4, 3.25), (4.4, 1.4), wire);
    pen.line((4.4, 1.4), (6.4, 1.4), wire);
    // The toaster, cut away: its wires glow while it works.
    pen.rect((6.0, 2.5), (9.6, 0.25), 8.0, Color32::from_rgb(190, 196, 204));
    pen.rect((6.4, 2.2), (9.2, 0.75), 2.0, Color32::from_rgb(70, 60, 60));
    let heat = if live && !shorted { Color32::from_rgb(255, 120, 50) } else { Color32::from_rgb(120, 70, 60) };
    for k in 0..6 {
        let x = 6.7 + 0.45 * k as f64;
        pen.line((x, 2.05), (x, 0.95), Stroke::new(2.0, heat));
    }
    pen.rect((7.2, 2.9), (8.4, 2.15), 3.0, Color32::from_rgb(214, 160, 90));
    // The crumb tray, sprung up against them.
    let tray = if shorted { 0.95 } else { 0.5 };
    pen.line((6.3, 0.5), (9.3, tray), Stroke::new(3.0, METAL));
    if shorted && !blown {
        for a in 0..7 {
            let a = a as f64 * 0.9 + t * 9.0;
            pen.line((8.9, 0.95), (8.9 + 0.5 * a.cos(), 0.95 + 0.5 * a.sin()), Stroke::new(1.5, Color32::from_rgb(255, 220, 90)));
        }
    }
    // The current.
    let (left, base) = (10.9, 0.6);
    let share = if blown {
        0.0
    } else if shorted {
        1.0
    } else {
        0.18
    };
    pen.rect((left, base + 3.6), (left + 0.7, base), 1.0, Color32::from_rgb(205, 200, 190));
    pen.rect((left, base + 3.6 * share), (left + 0.7, base), 1.0, if shorted { RED } else { Color32::from_rgb(60, 80, 140) });
    pen.text((left + 0.35, base + 3.75), Align2::CENTER_BOTTOM, "current", 10.0, INK);
}

fn pot_x(pot: usize) -> f64 {
    2.4 + 4.1 * pot as f64
}

fn seedlings(pen: &Pen, t: f64) {
    room(pen, Scene::Seedlings, WALL);
    // The window over the first pot, and the sill they stand on.
    pen.rect((0.6, 5.1), (4.3, SILL + 0.45), 1.0, Color32::from_rgb(190, 220, 244));
    pen.line((2.45, 5.1), (2.45, SILL + 0.45), Stroke::new(3.0, Color32::WHITE));
    pen.rect((0.3, SILL), (12.7, SILL - 0.3), 1.0, Color32::from_rgb(245, 242, 236));
    let clay = Color32::from_rgb(190, 100, 66);
    for pot in 0..3 {
        let x = pot_x(pot);
        let mut mesh = egui::Mesh::default();
        for p in [(x - 0.6, POT), (x + 0.6, POT), (x + 0.42, SILL), (x - 0.42, SILL)] {
            mesh.colored_vertex(pen.at(p), clay);
        }
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        pen.painter.add(mesh);
        let top = POT + grown(pot, t);
        let green = if pot == 0 { Color32::from_rgb(60, 150, 70) } else { Color32::from_rgb(130, 160, 80) };
        pen.line((x, POT), (x, top), Stroke::new(2.5, green));
        let leaves = (grown(pot, t) / 0.4).floor() as usize;
        for k in 1..=leaves {
            let y = POT + 0.4 * k as f64;
            let side = if k % 2 == 0 { 1.0 } else { -1.0 };
            pen.line((x, y), (x + 0.45 * side, y + 0.18), Stroke::new(4.0, green));
        }
        // What each one was given, on the wall under the sill.
        let given = [["light", "water"], ["less light", "water"], ["less light", "less water"]][pot];
        for (row, word) in given.into_iter().enumerate() {
            let changed = word.starts_with("less");
            pen.text((x, 0.95 - 0.5 * row as f64), Align2::CENTER_CENTER, word, 11.0, if changed { RED } else { INK });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_turnstiles_count_the_same() {
        for i in 0..=60 {
            let t = i as f64 / 10.0;
            let [a, b] = GATES.map(|gate| counted(gate, t));
            assert_eq!(a, b, "at {t} s");
        }
        assert_eq!(counted(GATES[0], 6.0), 6, "one a second");
    }

    #[test]
    fn every_skier_gives_back_the_height_they_were_given() {
        let top = skier(0.5).1;
        assert!(top - skier(0.0).1 > 3.0 - CABLE_ABOVE);
        // On the snow, down to where the lift starts.
        assert!((skier(0.99999).1 - LIFT[0].1).abs() < 0.01);
    }

    #[test]
    fn the_hoses_are_in_the_order_the_caption_gives() {
        let level = |i: usize| tracks(Scene::GardenHose, 5.0)[i].now.1 - (hose_y(i) - 0.55);
        assert!(level(0) > level(1), "less comes out of the long one than the short one");
        assert!(level(2) > level(1), "more comes out of the thick one than the thin one");
        assert!(HOSES.iter().all(|rate| rate * 5.0 < 1.0), "no bucket runs over");
    }

    #[test]
    fn the_meters_turn_with_the_power() {
        assert!((turns(APPLIANCES[0], 6.0) / turns(APPLIANCES[1], 6.0) - APPLIANCES[0] / APPLIANCES[1]).abs() < 1e-9);
    }
}
