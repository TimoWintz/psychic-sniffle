//! The builders' skiff, which lies asleep on its slipway on the north shore, and what the way
//! carries towards it: the launchers' sight, which rides the crawler until it is caught. (The helm's
//! own journey to the skiff, in its casket across the channel and then over the ridge, is `sim`'s.)
//!
//! - The haul track: the sight sits on the crawler, then at the foot of the transfer crane.
//! - Local gravity: calibrated, the sight is fitted beside the ledge launcher.
//! - The ridge (the chapter's capstone): the tiller lands in the circle on the quay, and once the
//!   north gate has woken the skiff takes it: it settles into the socket at the stern, and the helm's
//!   quartz lights.
//! - The lamp stand (chapter 1.2's capstone): the light runs under the bay to the skiff, and its lamps
//!   come on, then its power loop, the quartz along the gunwales. The two chapters' parts settle in
//!   either order. Its hull and drive are later chapters'.

use crate::island::Sites;
use crate::player::{OrbitCamera, Player};
use crate::ruler::Ruler;
use crate::sim::{Sim, TILLER_SIZE};
use crate::state::{BuildWorld, FIRST_LIGHT, Mode, PER_CHAPTER, Ui, WorldEntity, not_paused};
use crate::waking::{MachineTrim, Waking, beam_shines};
use bevy::prelude::*;
use bevy_egui::input::EguiWantsInput;
use physics_core::materials::Material;

/// The skiff's length along the slipway, and its half-beam amidships at the gunwale.
const LENGTH: f32 = 14.0;
const HALF_BEAM: f32 = 2.4;
/// The top of the floor, and of the sides amidships, above the slipway's stone.
const FLOOR: f32 = 1.3;
const GUNWALE: f32 = 2.7;
/// How far the sides lean outward from upright, in radians.
const FLARE: f32 = 0.35;
/// Where the helm's socket is, in the skiff's own frame (+x is the bow, down the slipway).
const SOCKET: Vec3 = Vec3::new(-LENGTH / 2.0 + 0.9, GUNWALE + 0.6, 0.0);

/// The tiller, delivered to the landing circle: the skiff takes it once the north gate wakes.
#[derive(Component)]
pub struct Delivered;

/// The skiff, and the quartz of its helm: its socket, and the tiller once it is in.
#[derive(Component)]
struct Skiff;

/// One of the skiff's lights: how far its waking has to come before this one is on (its lamps first, then
/// the power loop from the stern round the bow and back).
#[derive(Component)]
struct PowerLight(f32);
/// The share of the waking after which the lamps are on and the loop starts.
const LAMPS_ON: f32 = 0.35;

/// The looks of a light that is off, and of one that is on.
#[derive(Resource)]
struct PowerLooks([Handle<StandardMaterial>; 2]);

/// What the skiff's lamps throw on the water and the quay, at full.
#[derive(Component)]
struct PowerPool;
const POOL_LUMENS: f32 = 220_000.0;

/// How far round the power loop a plank of a side is, from 0 at the stern on the first side to 1 back at
/// the stern on the other.
fn loop_order(plank: usize, planks: usize, second_side: bool) -> f32 {
    let s = plank as f32 / (planks - 1) as f32;
    if second_side { 1.0 - s / 2.0 } else { s / 2.0 }
}

#[derive(Resource)]
struct HelmQuartz {
    material: Handle<StandardMaterial>,
    taken: bool,
    landed: bool,
}

/// The tiller in the skiff's stern, settling into its socket: seconds since it started.
#[derive(Component)]
struct Settling(f32);
const SETTLE: f32 = 1.6;

/// The launchers' sight. One rides on the crawler (a child of it, so it goes along in
/// experiments and tests) until the crane lifts it off; the other is the same sight once it is off.
#[derive(Component)]
pub struct Sight {
    pub riding: bool,
}

pub const SIGHT_SIZE: Vec3 = Vec3::new(0.7, 0.4, 0.55);

/// The sight's look: a block of the builders' pale stone with a lens of their quartz on top, which
/// glows whatever the machines around it are doing.
pub fn sight_parts(meshes: &mut Assets<Mesh>, materials: &mut Assets<StandardMaterial>) -> [(Mesh3d, MeshMaterial3d<StandardMaterial>, Transform); 2] {
    let stone = crate::waking::stone(materials);
    let q = Material::Quartz.properties().colour;
    let glow = materials.add(StandardMaterial { base_color: crate::graphics::glowing(q, crate::graphics::glow::WAY), unlit: true, ..default() });
    [
        (Mesh3d(meshes.add(Cuboid::from_size(SIGHT_SIZE))), MeshMaterial3d(stone), Transform::default()),
        (Mesh3d(meshes.add(Cuboid::new(0.28, 0.06, 0.28))), MeshMaterial3d(glow), Transform::from_xyz(0.0, SIGHT_SIZE.y / 2.0 + 0.03, 0.0)),
    ]
}

/// How close to the skiff's hull centreline the avatar must stand to inspect it.
const SKIFF_REACH: f32 = 5.5;

/// Tracks whether the camera is currently framed on the skiff inspection view.
#[derive(Resource, Default)]
struct SkiffInspect {
    frame_shown: bool,
}

pub struct VesselPlugin;

impl Plugin for VesselPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SkiffInspect>().add_systems(BuildWorld, spawn_skiff).add_systems(
            Update,
            (
                (take_helm, place_sight, inspect_proximity, frame_skiff).chain().run_if(in_state(Mode::Playing)).run_if(not_paused),
                settle_helm.run_if(not_paused),
                power_up,
            ),
        );
    }
}

/// The skiff's stone: a weathered shade of the builders' pale stone.
fn hull_stone(materials: &mut Assets<StandardMaterial>) -> Handle<StandardMaterial> {
    materials.add(StandardMaterial { base_color: Color::srgb(0.80, 0.76, 0.67), perceptual_roughness: 0.9, ..default() })
}

/// Half the skiff's beam at the gunwale `x` along it: widest amidships, narrowing to the stern and
/// more sharply to the bow.
fn half_beam(x: f32) -> f32 {
    let u = x / (LENGTH / 2.0);
    HALF_BEAM * (1.0 - 0.7 * u * u).max(0.15) * if x < 0.0 { 1.0 } else { 1.0 - 0.6 * u * u }
}

/// The top of the sides at `x`: rising towards the bow, and a little towards the stern.
fn sheer(x: f32) -> f32 {
    let u = x / (LENGTH / 2.0);
    GUNWALE + if x > 0.0 { 1.0 } else { 0.5 } * u * u
}

/// Half the skiff's width at the floor, where the sides meet it: the sides lean out from there to
/// the gunwale.
fn bottom(x: f32) -> f32 {
    (half_beam(x) - (sheer(x) - FLOOR) * FLARE.tan()).max(0.12)
}

/// The skiff, built along x and turned to lie along the slipway, which runs north to the strait
/// (its bow towards the water): a stone cradle, a keel, a floor and two sides of stone in segments,
/// a stern seat with the helm's empty socket, and quartz along the gunwales that sleeps.
fn spawn_skiff(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, sites: Res<Sites>) {
    let stone = crate::waking::stone(&mut materials);
    let hull = hull_stone(&mut materials);
    let [dark, lit] = [false, true].map(|on| materials.add(MachineTrim::look(on)));
    let helm = HelmQuartz { material: materials.add(MachineTrim::look(false)), taken: false, landed: false };
    let along_slipway = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
    // The sides, in planks along the skiff's line, each leaning outward from the floor.
    const PLANKS: i32 = 20;
    let step = LENGTH / PLANKS as f32;
    let mut planks = Vec::new();
    for i in 0..PLANKS {
        let (xa, xb) = (-LENGTH / 2.0 + step * i as f32, -LENGTH / 2.0 + step * (i + 1) as f32);
        let height = (sheer((xa + xb) / 2.0) - FLOOR) / FLARE.cos();
        for side in [-1.0_f32, 1.0] {
            let (a, b) = (Vec2::new(xa, side * bottom(xa)), Vec2::new(xb, side * bottom(xb)));
            let along = b - a;
            let turn = Quat::from_rotation_y(f32::atan2(-along.y, along.x)) * Quat::from_rotation_x(side * FLARE);
            let foot = Vec3::new((a.x + b.x) / 2.0, FLOOR, (a.y + b.y) / 2.0);
            let size = Vec3::new(along.length() + 0.06, height, 0.24);
            let at = Transform::from_translation(foot + turn * Vec3::Y * height / 2.0).with_rotation(turn);
            let order = LAMPS_ON + (1.0 - LAMPS_ON) * loop_order(i as usize, PLANKS as usize, side > 0.0);
            planks.push((order, at, height, meshes.add(Cuboid::from_size(size)), meshes.add(Cuboid::new(size.x * 0.85, 0.07, 0.14))));
        }
    }
    let mut part = |size: Vec3, at: Vec3, material: &Handle<StandardMaterial>| {
        (Mesh3d(meshes.add(Cuboid::from_size(size))), MeshMaterial3d(material.clone()), Transform::from_translation(at))
    };
    commands.spawn((WorldEntity, Skiff, Transform::from_translation(sites.slipway).with_rotation(along_slipway), Visibility::default())).with_children(
        |skiff| {
            // The cradle: two stone blocks the keel rests in.
            for x in [-4.0, 4.0] {
                skiff.spawn(part(Vec3::new(0.9, 0.8, 3.2), Vec3::new(x, 0.4, 0.0), &stone));
            }
            // The keel, then the hull in planks: a floor, and on each hand a side that follows the
            // skiff's line, leans outward and rises towards the bow and the stern.
            skiff.spawn(part(Vec3::new(LENGTH, 0.5, 0.6), Vec3::new(0.0, FLOOR - 0.25, 0.0), &hull));
            for i in 0..PLANKS {
                let (xa, xb) = (-LENGTH / 2.0 + step * i as f32, -LENGTH / 2.0 + step * (i + 1) as f32);
                let xm = (xa + xb) / 2.0;
                skiff.spawn(part(Vec3::new(step + 0.04, 0.3, 2.0 * bottom(xm) + 0.3), Vec3::new(xm, FLOOR - 0.15, 0.0), &hull));
            }
            for (order, at, height, plank, quartz) in planks {
                // The gunwale's quartz, dark until the skiff has power.
                let gunwale = Transform::from_xyz(0.0, height / 2.0 + 0.035, 0.0);
                skiff.spawn((Mesh3d(plank), MeshMaterial3d(hull.clone()), at)).with_child((
                    PowerLight(order),
                    Mesh3d(quartz),
                    MeshMaterial3d(dark.clone()),
                    gunwale,
                ));
            }
            // The transom across the stern.
            let stern = -LENGTH / 2.0;
            skiff.spawn(part(Vec3::new(0.24, sheer(stern) - FLOOR, 2.0 * half_beam(stern)), Vec3::new(stern - 0.05, (sheer(stern) + FLOOR) / 2.0, 0.0), &hull));
            // The stern seat, and on it the helm's socket: a stone block with quartz set in its top.
            let seat = SOCKET.y - 0.5 - FLOOR;
            skiff.spawn(part(Vec3::new(1.2, seat, 2.0 * bottom(SOCKET.x)), Vec3::new(SOCKET.x + 0.1, FLOOR + seat / 2.0, 0.0), &stone));
            skiff.spawn(part(Vec3::new(0.8, 0.5, 0.8), SOCKET - Vec3::Y * 0.25, &stone));
            skiff.spawn(part(Vec3::new(0.5, 0.06, 0.5), SOCKET + Vec3::Y * 0.02, &helm.material));
            // A carved prow post at the bow, standing above the sheer.
            let bow = LENGTH / 2.0;
            skiff.spawn(part(Vec3::new(0.45, sheer(bow) + 0.9 - FLOOR, 0.45), Vec3::new(bow - 0.1, (sheer(bow) + 0.9 + FLOOR) / 2.0, 0.0), &stone));
            // Its three lamps: one on the prow post, and one on a short post on each side amidships.
            let prow = Vec3::new(bow - 0.1, sheer(bow) + 0.9, 0.0);
            let beam = half_beam(0.0);
            for (i, (foot, size)) in [(prow, 0.42), (Vec3::new(0.0, sheer(0.0), -beam), 0.3), (Vec3::new(0.0, sheer(0.0), beam), 0.3)].into_iter().enumerate() {
                skiff.spawn(part(Vec3::new(0.16, 0.3, 0.16), foot + Vec3::Y * 0.15, &stone));
                skiff.spawn((PowerLight(LAMPS_ON * i as f32 / 3.0), part(Vec3::splat(size), foot + Vec3::Y * (0.3 + size / 2.0), &dark)));
                skiff.spawn(part(Vec3::new(size + 0.12, 0.07, size + 0.12), foot + Vec3::Y * (0.33 + size), &stone));
                skiff.spawn((
                    PowerLight(LAMPS_ON * i as f32 / 3.0),
                    PowerPool,
                    PointLight { color: Color::srgb(0.75, 0.93, 1.0), intensity: 0.0, range: 18.0, shadow_maps_enabled: false, ..default() },
                    Transform::from_translation(foot + Vec3::Y * (1.0 + size)),
                ));
            }
        },
    );
    commands.insert_resource(PowerLooks([dark, lit]));
    commands.insert_resource(helm);
    commands.insert_resource(SkiffInspect::default());
}

/// Once the north gate has woken (the ridge's pass, and its wake), the skiff takes its helm: the
/// tiller in the landing circle is gone, one settles into the socket at the stern, and the helm's
/// quartz lights. A save that is past it starts with the helm in.
#[allow(clippy::too_many_arguments)]
fn take_helm(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    waking: Res<Waking>,
    mut helm: ResMut<HelmQuartz>,
    skiff: Single<Entity, With<Skiff>>,
    delivered: Query<Entity, With<Delivered>>,
    mut cues: Option<ResMut<Messages<crate::audio::Sound>>>,
) {
    let due = beam_shines(waking.shown);
    if due == helm.taken {
        return;
    }
    helm.taken = due;
    if let Some(mut material) = materials.get_mut(&helm.material) {
        *material = MachineTrim::look(due);
    }
    if !due {
        return;
    }
    let live_delivery = !delivered.is_empty();
    for tiller in &delivered {
        commands.entity(tiller).despawn();
    }
    if live_delivery {
        crate::audio::emit(cues.as_deref_mut(), crate::audio::Cue::SkiffHelmSettle);
    }
    let stone = crate::waking::stone(&mut materials);
    let [shaft, core] = crate::props::tiller(TILLER_SIZE).map(|m| meshes.add(m));
    // The blade hangs over the stern and down into the water's line; the grip reaches forward over
    // the seat.
    let fitted = Transform::from_translation(SOCKET + Vec3::new(-0.2, 0.35, 0.0))
        .with_rotation(Quat::from_rotation_z(0.5) * Quat::from_rotation_y(std::f32::consts::PI));
    commands.entity(*skiff).with_children(|skiff| {
        skiff
            .spawn((Settling(0.0), Mesh3d(shaft), MeshMaterial3d(stone), fitted.with_translation(fitted.translation + Vec3::Y * 2.0)))
            .with_child((Mesh3d(core), MeshMaterial3d(helm.material.clone())));
    });
}

/// Light the skiff's lamps, then its power loop, as far as its waking has come.
fn power_up(
    waking: Res<Waking>,
    looks: Res<PowerLooks>,
    mut quartz: Query<(&PowerLight, &mut MeshMaterial3d<StandardMaterial>)>,
    mut pools: Query<(&PowerLight, &mut PointLight), With<PowerPool>>,
) {
    let come = waking.skiff_light();
    let on = |light: &PowerLight| come > light.0;
    for (light, mut material) in &mut quartz {
        let look = &looks.0[on(light) as usize];
        if material.0 != *look {
            material.0 = look.clone();
        }
    }
    for (light, mut pool) in &mut pools {
        let intensity = if on(light) { POOL_LUMENS } else { 0.0 };
        if pool.intensity != intensity {
            pool.intensity = intensity;
        }
    }
}

/// The tiller settles into its socket.
fn settle_helm(time: Res<Time>, mut commands: Commands, mut helm: Query<(Entity, &mut Settling, &mut Transform)>) {
    for (entity, mut settling, mut transform) in &mut helm {
        let before = 2.0 * (1.0 - settling.0 / SETTLE).max(0.0).powi(3);
        settling.0 += time.delta_secs();
        let after = 2.0 * (1.0 - settling.0 / SETTLE).max(0.0).powi(3);
        transform.translation.y -= before - after;
        if settling.0 >= SETTLE {
            commands.entity(entity).remove::<Settling>();
        }
    }
}

/// The sight rides the crawler until the crane lifts it off in the wake after the haul track's pass,
/// then waits at the crane's foot, and once the launchers know this planet's g it is set beside the
/// ledge launcher (once the ramp has risen to it). Where it is is the way's to say (see `waking`).
fn place_sight(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    waking: Res<Waking>,
    sites: Res<Sites>,
    mut helm: ResMut<HelmQuartz>,
    mut units: Query<(&Sight, &mut Visibility, &mut Transform)>,
) {
    let off = waking.sight(&sites);
    if let Some(at) = off
        && !helm.landed
    {
        helm.landed = true;
        let [body, lens] = sight_parts(&mut meshes, &mut materials);
        commands.spawn((WorldEntity, Sight { riding: false }, body.0, body.1, Transform::from_translation(at), Visibility::Inherited)).with_child(lens);
    }
    for (unit, mut visibility, mut transform) in &mut units {
        let show = unit.riding == off.is_none();
        visibility.set_if_neq(if show { Visibility::Inherited } else { Visibility::Hidden });
        if let Some(at) = off
            && !unit.riding
            && transform.translation != at
        {
            transform.translation = at;
        }
    }
}

/// Where the calibrated sight sits: on the ledge, beside the ledge launcher's rail, on the
/// station's side and behind its gauge.
pub fn fitted_at(sites: &Sites) -> Vec3 {
    let ledge = sites.channel_launch;
    let side = ledge.direction.cross(Vec3::Y).normalize();
    let mut at = ledge.origin - ledge.direction * 3.0 + side * 1.0;
    at.y = sites.channel_well.y as f32;
    at
}

/// Whether the avatar at `feet` stands close enough to the skiff on `slipway` to inspect it.
pub fn near_skiff(feet: Vec3, slipway: Vec3) -> bool {
    if (feet.y - slipway.y).abs() > 5.0 {
        return false;
    }
    let half = LENGTH / 2.0;
    let clamped_z = feet.z.clamp(slipway.z - half, slipway.z + half);
    Vec2::new(feet.x, feet.z).distance(Vec2::new(slipway.x, clamped_z)) <= SKIFF_REACH
}

/// E beside the skiff opens or closes its inspection panel once the helm is in place.
#[allow(clippy::too_many_arguments)]
fn inspect_proximity(
    keys: Res<ButtonInput<KeyCode>>,
    wants: Res<EguiWantsInput>,
    sites: Res<Sites>,
    sim: Res<Sim>,
    beam: Res<crate::beam::Beam>,
    waking: Res<Waking>,
    mut ui: ResMut<Ui>,
    player: Single<&Transform, With<Player>>,
) {
    let available = beam_shines(waking.shown) || waking.shown[FIRST_LIGHT] == PER_CHAPTER;
    let near = available && near_skiff(player.translation, sites.slipway);
    if ui.near_skiff != near {
        ui.near_skiff = near;
    }
    if ui.skiff_open && !near {
        ui.skiff_open = false;
    }
    if near && !wants.wants_any_keyboard_input() && !crate::ui::hud_hidden(&waking, &sim, &beam) && keys.just_pressed(KeyCode::KeyE) {
        ui.skiff_open = !ui.skiff_open;
        if ui.skiff_open {
            ui.station = None;
            ui.beam_open = false;
            ui.matching_open = false;
        }
    }
}

/// Frame the skiff and its lit helm in the left side of the screen while inspecting it.
fn frame_skiff(ui: Res<Ui>, sites: Res<Sites>, mut orbit: ResMut<OrbitCamera>, mut ruler: ResMut<Ruler>, mut inspect: ResMut<SkiffInspect>) {
    if ui.skiff_open == inspect.frame_shown {
        return;
    }
    inspect.frame_shown = ui.skiff_open;
    if ui.skiff_open {
        let half = LENGTH / 2.0;
        let min = sites.slipway + Vec3::new(-HALF_BEAM - 1.0, 0.0, -half - 1.0);
        let max = sites.slipway + Vec3::new(HALF_BEAM + 1.0, GUNWALE + 2.5, half + 1.0);
        orbit.frame_angled_view(min, max, Vec3::NEG_Z, -0.55, 0.24, true);
    } else {
        ruler.put_away();
        if !ui.at_console() {
            orbit.ease_home();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skiff_reach_covers_stern_and_sides_only() {
        let slipway = Vec3::new(100.0, 12.0, 30.0);
        // Standing beside the stern or amidships on the quay is in reach.
        assert!(near_skiff(slipway + Vec3::new(0.0, 0.0, LENGTH / 2.0 + 3.0), slipway));
        assert!(near_skiff(slipway + Vec3::new(HALF_BEAM + 2.0, 0.0, 0.0), slipway));
        // Across the quay or far below is out of reach.
        assert!(!near_skiff(slipway + Vec3::new(12.0, 0.0, 0.0), slipway));
        assert!(!near_skiff(slipway + Vec3::new(0.0, -7.0, 0.0), slipway));
    }
}
