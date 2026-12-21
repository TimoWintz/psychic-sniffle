//! The matching lamp: chapter 1.2's side-machine, by the bay's shore between the beam and the bridge road
//! (see `physics_core::matching`, and "Side-machine: the matching lamp" in the curriculum).
//!
//! One lamp burns at a brightness the machine sets. The other is fed through four sockets, which the
//! player fills with banded stones (see `fittings`), and burns while the path is closed at the console,
//! which costs nothing. Each match lights a stud and sets the next brightness; the last one wakes it, as
//! the beam wakes: its quartz and its lamp light, then its path to the road, and the handbook gains its
//! page.

use crate::fittings::MATCHING_ID;
use crate::island::Sites;
use crate::player::{OrbitCamera, Player};
use crate::ruler::Ruler;
use crate::state::{BuildWorld, Game, Mode, Ui, WorldEntity, not_paused};
use crate::voxel::VoxelWorld;
use crate::waking::{Changes, MachineTrim, light};
use bevy::prelude::*;
use bevy_egui::input::EguiWantsInput;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use physics_core::matching::{CASES, Filling, Glow, Lamp};

/// How close the avatar must be to use the console.
const REACH: f32 = 4.0;
/// Closing the path, from the click: the lamp comes up, burns while it is compared, and goes out.
const UP: f32 = 0.5;
const READ: f32 = 1.4;
const OUT: f32 = 3.0;
/// How fast the light runs down the path to the road.
const PATH_SPEED: f32 = 6.0;

/// The path closed, as it plays. What it does was decided when it closed.
#[derive(Clone, Copy, Debug)]
pub struct Closing {
    pub glow: Glow,
    /// How brightly each lamp burns meanwhile, 0 to 1.
    set: f32,
    fed: f32,
    pub t: f32,
}

/// The machine's state that isn't in the save.
#[derive(Resource)]
pub struct MatchLamp {
    pub lamp: Lamp,
    pub closing: Option<Closing>,
    /// What the second lamp did last time, shown under the button.
    pub last: Option<Glow>,
    /// Times the path was closed this session, so Vernier notices each one.
    pub closes: u32,
    /// Seconds into the wake, while it plays.
    waking: Option<f32>,
    frame_shown: bool,
    looks_shown: Option<(u32, bool)>,
}

impl MatchLamp {
    pub fn new(seed: u64) -> Self {
        MatchLamp { lamp: Lamp::generate(seed), closing: None, last: None, closes: 0, waking: None, frame_shown: false, looks_shown: None }
    }
}

/// How many brightnesses have been matched, in the save.
pub fn matched(game: &Game) -> u32 {
    game.save.side(MATCHING_ID).held
}

pub fn woken(game: &Game) -> bool {
    game.save.side_woken(MATCHING_ID)
}

fn filling(game: &Game) -> Filling {
    Filling::from_saved(&game.save.side(MATCHING_ID).placed)
}

/// Put the path to the road lit or dark at once (the island is built with it lit).
pub fn settle(world: &mut VoxelWorld, sites: &Sites, woken: bool) -> Changes {
    let mut changes = Changes::default();
    light(world, sites.branch.matching.path.cells.iter().map(|&(c, _)| c), woken, &mut changes);
    changes
}

#[derive(Resource)]
struct Looks {
    set: Handle<StandardMaterial>,
    fed: Handle<StandardMaterial>,
    wake: Handle<StandardMaterial>,
    studs: [Handle<StandardMaterial>; CASES],
}

pub struct MatchLampPlugin;

impl Plugin for MatchLampPlugin {
    fn build(&self, app: &mut App) {
        let seed = app.world().resource::<Game>().save.seed;
        app.insert_resource(MatchLamp::new(seed))
            .add_systems(BuildWorld, spawn)
            .add_systems(
                Update,
                ((proximity, frame).chain().run_if(in_state(Mode::Playing)).run_if(not_paused), (play.run_if(not_paused), burn, light_looks).chain()),
            )
            .add_systems(EguiPrimaryContextPass, panel.after(crate::ui::draw).run_if(in_state(Mode::Playing)));
    }
}

fn spawn(mut commands: Commands, mut meshes: ResMut<Assets<Mesh>>, mut materials: ResMut<Assets<StandardMaterial>>, sites: Res<Sites>, game: Res<Game>) {
    commands.insert_resource(MatchLamp::new(game.save.seed));
    let site = &sites.branch.matching;
    let stone = crate::waking::stone(&mut materials);
    let looks = Looks {
        set: materials.add(MachineTrim::look(false)),
        fed: materials.add(MachineTrim::look(false)),
        wake: materials.add(MachineTrim::look(woken(&game))),
        studs: std::array::from_fn(|i| materials.add(MachineTrim::look((i as u32) < matched(&game)))),
    };
    let cube = meshes.add(Cuboid::default());
    let mut block = |size: Vec3, at: Transform, material: &Handle<StandardMaterial>| {
        commands.spawn((WorldEntity, Mesh3d(cube.clone()), MeshMaterial3d(material.clone()), at.with_scale(size)));
    };
    // The two lamps: a low post, a globe's worth of quartz, a cap.
    for (foot, look) in [(site.set, &looks.set), (site.fed, &looks.fed)] {
        block(Vec3::new(0.5, 1.1, 0.5), Transform::from_translation(foot + Vec3::Y * 0.55), &stone);
        block(Vec3::splat(0.62), Transform::from_translation(foot + Vec3::Y * 1.41), look);
        block(Vec3::new(0.76, 0.12, 0.76), Transform::from_translation(foot + Vec3::Y * 1.78), &stone);
    }
    // A rim round each socket, and a slab under each stack.
    for socket in site.sockets {
        for (size, off) in [(Vec3::new(0.92, 0.1, 0.12), Vec3::Z * 0.4), (Vec3::new(0.12, 0.1, 0.68), Vec3::X * 0.4)] {
            for side in [-1.0, 1.0] {
                block(size, Transform::from_translation(socket + off * side + Vec3::Y * 0.05), &stone);
            }
        }
    }
    // The console, as every other is made. It answers from the start.
    let foot = site.console.as_vec3() + Vec3::new(0.5, 0.0, 0.5);
    let slope = Quat::from_rotation_x(-0.4);
    let slab = Transform::from_translation(foot + Vec3::Y * 1.05).with_rotation(slope);
    let face = materials.add(MachineTrim::look(true));
    block(Vec3::new(0.6, 1.0, 0.6), Transform::from_translation(foot + Vec3::Y * 0.5), &stone);
    block(Vec3::new(0.86, 0.14, 0.7), slab, &stone);
    block(Vec3::new(0.62, 0.05, 0.46), slab.with_translation(slab.translation + slab.rotation * Vec3::Y * 0.08), &face);
    // A stud on the console's front for each match.
    for (i, look) in looks.studs.iter().enumerate() {
        block(Vec3::new(0.13, 0.13, 0.05), Transform::from_translation(foot + Vec3::new(-0.18 + 0.18 * i as f32, 0.6, 0.31)), look);
    }
    // Its lamp, dark until it wakes.
    block(Vec3::new(0.22, 2.3, 0.22), Transform::from_translation(site.lamp + Vec3::Y * 1.15), &stone);
    block(Vec3::new(0.3, 0.38, 0.3), Transform::from_translation(site.lamp + Vec3::Y * 2.49), &looks.wake);
    block(Vec3::new(0.46, 0.1, 0.46), Transform::from_translation(site.lamp + Vec3::Y * 2.73), &stone);
    commands.insert_resource(looks);
}

/// Whether the avatar at `feet` is near enough to use the console.
pub fn near_console(sites: &Sites, feet: Vec3) -> bool {
    (sites.branch.matching.console.as_vec3() + Vec3::splat(0.5)).distance(feet + Vec3::Y * 0.5) <= REACH
}

/// E at the console opens its panel and closes it again; walking away closes it.
#[allow(clippy::too_many_arguments)]
fn proximity(
    keys: Res<ButtonInput<KeyCode>>,
    wants: Res<EguiWantsInput>,
    sites: Res<Sites>,
    sim: Res<crate::sim::Sim>,
    beam: Res<crate::beam::Beam>,
    waking: Res<crate::waking::Waking>,
    mut ui: ResMut<Ui>,
    player: Single<&Transform, With<Player>>,
) {
    let near = near_console(&sites, player.translation);
    if ui.near_matching != near {
        ui.near_matching = near;
    }
    if ui.matching_open && !near {
        ui.matching_open = false;
    }
    if near && !wants.wants_any_keyboard_input() && !crate::ui::hud_hidden(&waking, &sim, &beam) && keys.just_pressed(KeyCode::KeyE) {
        ui.matching_open = !ui.matching_open;
    }
}

/// While the console is open the camera shows both lamps over the sockets, from the south.
fn frame(ui: Res<Ui>, sites: Res<Sites>, mut orbit: ResMut<OrbitCamera>, mut ruler: ResMut<Ruler>, mut machine: ResMut<MatchLamp>) {
    if ui.matching_open == machine.frame_shown {
        return;
    }
    machine.frame_shown = ui.matching_open;
    if ui.matching_open {
        look_at(&mut orbit, &sites, true);
    } else {
        ruler.put_away();
        if ui.station.is_none() {
            orbit.ease_home();
        }
    }
}

/// The box the camera shows while the console is open: the lamps, the sockets and the stacks.
fn view(sites: &Sites) -> (Vec3, Vec3) {
    let site = &sites.branch.matching;
    let mut points = vec![site.set + Vec3::Y * 2.0, site.fed, site.console.as_vec3()];
    points.extend(site.sockets);
    points.extend(site.stacks);
    crate::stations::bounds(&points)
}

/// Show the machine from the south, over the railway and high enough to clear the stone gate.
fn look_at(orbit: &mut OrbitCamera, sites: &Sites, glide: bool) {
    let (min, max) = view(sites);
    orbit.frame_angled_view(min, max, Vec3::X, 0.0, 0.42, glide);
}

/// Close the path on what stands in the sockets. Also used by the scripted runs.
pub fn close_now(machine: &mut MatchLamp, game: &Game) {
    if machine.closing.is_some() {
        return;
    }
    let (held, filling) = (matched(game), filling(game));
    let Some(glow) = machine.lamp.close(held, &filling) else { return };
    machine.closing = Some(Closing { glow, set: machine.lamp.set_brightness(held) as f32, fed: machine.lamp.brightness(&filling) as f32, t: 0.0 });
}

/// Play the path closing, count what it showed, and wake the machine after the last match.
#[allow(clippy::too_many_arguments)]
fn play(
    time: Res<Time>,
    sites: Res<Sites>,
    mut machine: ResMut<MatchLamp>,
    mut game: ResMut<Game>,
    mut ui: ResMut<Ui>,
    mut world: ResMut<VoxelWorld>,
    mut dirty: ResMut<crate::carry::DirtyCells>,
    camera: Single<&Transform, With<Camera3d>>,
    mut cues: Option<ResMut<Messages<crate::audio::Sound>>>,
) {
    let dt = time.delta_secs().min(0.25);
    if let Some(mut closing) = machine.closing {
        let before = closing.t;
        closing.t += dt;
        if before < READ && closing.t >= READ {
            let (gain, pan) = crate::audio::spatial_pan(&camera, sites.branch.matching.fed, 4.0, 32.0);
            machine.last = Some(closing.glow);
            machine.closes += 1;
            if closing.glow == Glow::Matched {
                let progress = game.save.sides.entry(MATCHING_ID.to_string()).or_default();
                progress.held = (progress.held + 1).min(CASES as u32);
                let stud = progress.held - 1;
                game.persist();
                crate::audio::emit_at(cues.as_deref_mut(), crate::audio::Cue::BeamHold { stud, pan }, gain);
            }
        }
        machine.closing = (closing.t < OUT).then_some(closing);
        if machine.closing.is_none() && matched(&game) as usize >= CASES && !woken(&game) {
            game.wake_side(&mut ui, MATCHING_ID);
            machine.waking = Some(0.0);
            crate::audio::emit(cues.as_deref_mut(), crate::audio::Cue::BeamWake);
        }
    }
    if let Some(t) = machine.waking {
        let t = t + dt;
        let path = &sites.branch.matching.path;
        let mut changes = Changes::default();
        light(&mut world, path.cells.iter().filter(|(_, s)| *s <= t * PATH_SPEED).map(|&(c, _)| c), true, &mut changes);
        dirty.0.extend(changes.cells);
        machine.waking = (t * PATH_SPEED <= path.length() + 1.0).then_some(t);
    }
}

/// How brightly each lamp burns now: the one the machine sets, then the one through the sockets. After the
/// last match the path stays closed, so both go on burning.
fn burning(machine: &MatchLamp, game: &Game) -> [f32; 2] {
    let stays = matched(game) as usize >= CASES;
    match machine.closing {
        Some(c) => {
            let out = if stays { 1.0 } else { ((OUT - c.t) / UP).clamp(0.0, 1.0) };
            let up = (c.t / UP).min(1.0) * out;
            [c.set, c.fed * up]
        }
        None => [machine.lamp.set_brightness(matched(game)) as f32, if stays { machine.lamp.brightness(&filling(game)) as f32 } else { 0.0 }],
    }
}

fn burn(machine: Res<MatchLamp>, game: Res<Game>, looks: Res<Looks>, mut materials: ResMut<Assets<StandardMaterial>>, mut shown: Local<Option<[f32; 2]>>) {
    let now = burning(&machine, &game);
    if *shown == Some(now) && !looks.is_changed() {
        return;
    }
    *shown = Some(now);
    for (handle, burning) in [&looks.set, &looks.fed].into_iter().zip(now) {
        if let Some(mut material) = materials.get_mut(handle) {
            *material = MachineTrim::look(false);
            if burning > 0.0 {
                let q = physics_core::materials::Material::Quartz.properties().colour;
                // From a low glow to more than the road's, so two lamps side by side can be told apart.
                let strength = 0.35 + 3.2 * burning;
                *material = StandardMaterial { base_color: crate::graphics::glowing(q, strength), unlit: true, ..default() };
            }
        }
    }
}

/// Light a stud for each match, and the machine's quartz and lamp once it has woken.
fn light_looks(game: Res<Game>, mut machine: ResMut<MatchLamp>, looks: Res<Looks>, mut materials: ResMut<Assets<StandardMaterial>>) {
    let now = (matched(&game), woken(&game));
    if machine.looks_shown == Some(now) {
        return;
    }
    machine.looks_shown = Some(now);
    if let Some(mut m) = materials.get_mut(&looks.wake) {
        *m = MachineTrim::look(now.1);
    }
    for (i, handle) in looks.studs.iter().enumerate() {
        if let Some(mut m) = materials.get_mut(handle) {
            *m = MachineTrim::look((i as u32) < now.0);
        }
    }
}

/// The console's panel.
#[allow(clippy::too_many_arguments)]
fn panel(
    mut contexts: EguiContexts,
    game: Res<Game>,
    sim: Res<crate::sim::Sim>,
    beam: Res<crate::beam::Beam>,
    waking: Res<crate::waking::Waking>,
    companion: Res<crate::companion::Companion>,
    mut ui: ResMut<Ui>,
    mut machine: ResMut<MatchLamp>,
) -> Result {
    if !ui.matching_open || ui.paused || crate::ui::hud_hidden(&waking, &sim, &beam) || companion.hiding_console_panel() {
        return Ok(());
    }
    let ctx = contexts.ctx_mut()?.clone();
    let Some(def) = game.side(MATCHING_ID).cloned() else { return Ok(()) };
    use crate::ui::{DIM, GOOD, VERNIER, WARN};
    use egui::RichText;
    if let Some(resp) = egui::Window::new(format!("Console: {}", def.title))
        .id(egui::Id::new("matching console"))
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::RIGHT_TOP, [-10.0, 10.0])
        .show(&ctx, |panel| {
            panel.set_width(400.0);
            panel.horizontal(|panel| {
                if panel.button(RichText::new("Briefing").color(VERNIER)).on_hover_text("Talk through this console with Vernier").clicked() {
                    ui.request_briefing = true;
                }
                panel.with_layout(egui::Layout::right_to_left(egui::Align::Center), |panel| {
                    if panel.button("Leave (E)").clicked() {
                        ui.matching_open = false;
                    }
                });
            });
            panel.separator();
            panel.label(RichText::new(&def.task).strong());
            panel.add_space(6.0);
            let done = matched(&game).min(CASES as u32);
            let marks: String = (0..CASES as u32).map(|i| if i < done { "■ " } else { "□ " }).collect();
            if woken(&game) {
                panel.label(RichText::new(format!("{marks} Matching lamp awake.")).color(GOOD));
            } else {
                panel.label(format!("{marks} Matches: {done} of {CASES}"));
            }
            panel.add_space(4.0);
            let filling = filling(&game);
            for (i, socket) in filling.0.iter().enumerate() {
                let what = socket.map_or("empty", |s| s.name());
                panel.label(RichText::new(format!("Socket {}: {what}", i + 1)).color(if socket.is_some() { GOOD } else { DIM }));
            }
            panel.add_space(4.0);
            panel.horizontal(|panel| {
                let free = machine.closing.is_none() && filling.full();
                if panel.add_enabled(free, egui::Button::new(RichText::new("Close the path").strong())).clicked() {
                    close_now(&mut machine, &game);
                }
                panel.label(RichText::new("Free.").small().color(DIM));
            });
            if !filling.full() {
                panel.label(RichText::new("Set a stone in every socket first (F).").small().color(WARN));
            }
            if let Some(glow) = machine.last {
                panel.colored_label(if glow == Glow::Matched { GOOD } else { WARN }, glow.line());
            }
            if woken(&game)
                && let Some(page) = game.pages_of_side(MATCHING_ID).first()
            {
                panel.add_space(6.0);
                if panel.button(format!("Handbook: {}", page.title)).clicked() {
                    ui.open_page(&page.id);
                }
            }
        })
    {
        let r = resp.response.rect;
        ui.occupied.push([r.min.x, r.min.y, r.max.x, r.max.y]);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_path_closes_only_on_full_sockets_and_shows_both_lamps() {
        let mut game = Game::for_test(6);
        let mut machine = MatchLamp::new(game.save.seed);
        close_now(&mut machine, &game);
        assert!(machine.closing.is_none(), "an empty socket leaves the path open");
        let [set, fed] = burning(&machine, &game);
        assert!(set > 0.0 && fed == 0.0, "the machine's own lamp burns meanwhile");
        let answer = machine.lamp.answer(0);
        game.save.sides.entry(MATCHING_ID.into()).or_default().placed = answer.to_saved();
        close_now(&mut machine, &game);
        let mut closing = machine.closing.expect("the path is closed");
        assert_eq!(closing.glow, Glow::Matched);
        closing.t = READ;
        machine.closing = Some(closing);
        let [set, fed] = burning(&machine, &game);
        assert!((set - fed).abs() < 1e-6, "matched, they burn alike");
        // The last match leaves the path closed.
        let side = game.save.sides.entry(MATCHING_ID.into()).or_default();
        side.held = CASES as u32;
        side.placed = machine.lamp.answer(CASES as u32 - 1).to_saved();
        machine.closing = None;
        let [set, fed] = burning(&machine, &game);
        assert!(fed > 0.0 && (set - fed).abs() < 1e-6, "awake, both go on burning alike");
    }

    #[test]
    fn the_console_stands_apart_and_its_path_is_its_own() {
        for seed in 0..12 {
            let game = Game::for_test(seed);
            let (mut world, sites) = crate::island::build(&game.layout, &game.light);
            let console = sites.branch.matching.console.as_vec3();
            assert!(near_console(&sites, console + Vec3::new(0.5, 0.0, 1.8)));
            for other in sites.stations.iter().chain([&sites.beam.console]) {
                assert!(!near_console(&sites, other.as_vec3()), "seed {seed}");
            }
            let cells: Vec<IVec3> = sites.branch.matching.path.cells.iter().map(|&(c, _)| c).collect();
            assert!(!cells.is_empty() && !sites.way.runs.iter().flat_map(|r| &r.cells).any(|(c, _)| cells.contains(c)));
            assert_eq!(settle(&mut world, &sites, false).cells.len(), cells.len());
            assert!(cells.iter().all(|c| world.is_dark(*c)));
        }
    }

    #[test]
    fn nothing_stands_between_the_camera_and_the_machine() {
        for seed in 0..40 {
            let game = Game::for_test(seed);
            let (world, sites) = crate::island::build(&game.layout, &game.light);
            let mut orbit = OrbitCamera::default();
            look_at(&mut orbit, &sites, false);
            let focus = orbit.watch.unwrap();
            orbit.follow(focus, 1.0);
            let eye = focus + crate::player::back(orbit.yaw, orbit.pitch) * orbit.reach(&world);
            assert!(orbit.reach(&world) > orbit.distance - 0.1, "seed {seed}: the camera is pulled in");
            let site = &sites.branch.matching;
            for at in [site.set + Vec3::Y * 1.4, site.fed + Vec3::Y * 1.4].into_iter().chain(site.sockets.map(|s| s + Vec3::Y * 0.3)) {
                let to = at - eye;
                let hit = world.raycast(eye, to.normalize(), to.length() - 0.3);
                assert!(hit.is_none(), "seed {seed}: {:?} is in the way of {at}", hit.map(|h| (world.get(h.cell), h.cell)));
            }
        }
    }
}
