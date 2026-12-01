//! Procedural audio system: music, ambient soundscapes, gameplay & UI SFX, volume settings,
//! quick mute (`M`), and menu controls.

pub mod ambient;
pub mod music;
pub mod output;
pub mod settings;
pub mod sfx;
pub mod synth;

use crate::avatar::AvatarState;
use crate::beam::Beam;
use crate::companion::{Companion, Mood};
use crate::intro::Intro;
use crate::island::{SEA_LEVEL, Sites, too_deep};
use crate::player::{Player, Shore};
use crate::ruler::Ruler;
use crate::sim::Sim;
use crate::state::{BuildWorld, Game, Mode, PUZZLES, Ui};
use crate::tutor_bridge::Vernier;
use crate::ui::{DIM, WARN};
use crate::voxel::VoxelWorld;
use crate::waking::{Phase, Waking};
use ambient::{AmbientEngine, AmbientTarget};
use bevy::app::AppExit;
use bevy::prelude::*;
use bevy_egui::input::EguiWantsInput;
use bevy_egui::{EguiContexts, EguiPrimaryContextPass, egui};
use egui::{Align2, Color32, RichText};
use music::{MusicEngine, MusicState, WakeStagePhase};
use output::{AudioRender, OutputThread};
use physics_core::materials::Material;
pub use settings::AudioSettings;
pub use sfx::{Cue, FootstepSurface, Sound, VernierMood};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::mpsc::{Sender, channel};
use synth::{Bus, DcBlocker, INV_SAMPLE_RATE, ReverbBus, Rng, VoicePool, soft_clip, spatial_attenuation};

/// Commands sent lock-free from Bevy systems to the audio rendering thread.
#[derive(Clone, Debug)]
enum AudioCmd {
    SetSettings(AudioSettings),
    SetMusic(MusicState),
    SetAmbient(AmbientTarget),
    PlayCue(Cue, f32),
    ResetWorld,
}

/// Mixer state owned exclusively by the audio thread.
struct Mixer {
    settings: AudioSettings,
    cur_music: f32,
    cur_amb: f32,
    cur_sfx: f32,
    pool: VoicePool,
    music: MusicEngine,
    ambient: AmbientEngine,
    reverb: ReverbBus,
    dc_l: DcBlocker,
    dc_r: DcBlocker,
    rng: Rng,
}

impl Mixer {
    fn new(settings: AudioSettings) -> Self {
        let (gm, ga, gs) = settings.effective_gains();
        Self {
            settings,
            cur_music: gm,
            cur_amb: ga,
            cur_sfx: gs,
            pool: VoicePool::default(),
            music: MusicEngine::default(),
            ambient: AmbientEngine::default(),
            reverb: ReverbBus::default(),
            dc_l: DcBlocker::default(),
            dc_r: DcBlocker::default(),
            rng: Rng::new(0x517C_C1B7_2722_0A95),
        }
    }
}

impl AudioRender<AudioCmd> for Mixer {
    fn handle(&mut self, cmd: AudioCmd) {
        match cmd {
            AudioCmd::SetSettings(s) => self.settings = s,
            AudioCmd::SetMusic(m) => self.music.set_state(m),
            AudioCmd::SetAmbient(a) => self.ambient.set_target(a),
            AudioCmd::PlayCue(cue, gain) => sfx::spawn_cue_at(&mut self.pool, &mut self.rng, cue, gain),
            AudioCmd::ResetWorld => self.pool.clear_bus(Bus::Sfx),
        }
    }

    fn render(&mut self, out: &mut [i16]) {
        let frames = out.len() / 2;
        self.music.step_scheduler(frames as f32 * INV_SAMPLE_RATE, &mut self.pool, &mut self.rng);
        let (tm, ta, ts) = self.settings.effective_gains();
        let slew = 14.0 * INV_SAMPLE_RATE;

        for pair in out.chunks_exact_mut(2) {
            self.cur_music += (tm - self.cur_music) * slew;
            self.cur_amb += (ta - self.cur_amb) * slew;
            self.cur_sfx += (ts - self.cur_sfx) * slew;

            let (pm_l, pm_r) = self.music.render_pad_sample();
            let (am_l, am_r) = self.ambient.render_sample(&mut self.rng);
            let mixed = self.pool.mix_frame(&mut self.rng);
            let m_duck = self.music.duck_gain();

            let music_l = (pm_l + mixed.music_dry[0] * m_duck) * self.cur_music;
            let music_r = (pm_r + mixed.music_dry[1] * m_duck) * self.cur_music;
            let amb_l = (am_l + mixed.amb_dry[0]) * self.cur_amb;
            let amb_r = (am_r + mixed.amb_dry[1]) * self.cur_amb;
            let sfx_l = mixed.sfx_dry[0] * self.cur_sfx;
            let sfx_r = mixed.sfx_dry[1] * self.cur_sfx;

            let rev_in_l = (pm_l * 0.45 + mixed.music_rev[0] * m_duck) * self.cur_music
                + (am_l * 0.14 + mixed.amb_rev[0]) * self.cur_amb
                + mixed.sfx_rev[0] * self.cur_sfx;
            let rev_in_r = (pm_r * 0.45 + mixed.music_rev[1] * m_duck) * self.cur_music
                + (am_r * 0.14 + mixed.amb_rev[1]) * self.cur_amb
                + mixed.sfx_rev[1] * self.cur_sfx;
            let (wl, wr) = self.reverb.process(rev_in_l, rev_in_r);

            let l = soft_clip(self.dc_l.process(music_l + amb_l + sfx_l + wl));
            let r = soft_clip(self.dc_r.process(music_r + amb_r + sfx_r + wr));
            pair[0] = (l * 32_767.0) as i16;
            pair[1] = (r * 32_767.0) as i16;
        }
    }
}

/// Bevy resource holding the channel to the audio thread.
#[derive(Resource)]
struct AudioChannel {
    tx: Sender<AudioCmd>,
    _thread: OutputThread,
}

impl AudioChannel {
    fn send(&self, cmd: AudioCmd) {
        let _ = self.tx.send(cmd);
    }
}

/// Tracks pending `settings.toml` saves and the brief mute toast.
#[derive(Resource, Default)]
pub struct AudioControl {
    last_sent: Option<AudioSettings>,
    dirty_timer: Option<f32>,
    toast: Option<(bool, f32)>,
}

impl AudioControl {
    /// Mark settings modified by UI sliders so they save cleanly once dragging pauses.
    pub fn mark_changed(&mut self) {
        self.dirty_timer = Some(0.45);
    }

    /// Persist settings immediately (used on mute hotkey and exit).
    pub fn save_now(&mut self, settings: &AudioSettings) {
        self.dirty_timer = None;
        let path = AudioSettings::settings_path();
        if let Err(e) = settings.save(&path) {
            warn!("Couldn't save audio settings to {}: {e}", path.display());
        }
    }
}

/// Emit a sound cue if the audio message queue is registered (safe in partial headless test worlds).
pub fn emit(cues: Option<&mut Messages<Sound>>, cue: Cue) {
    emit_at(cues, cue, 1.0);
}

/// Emit a cue placed in the world, at the `gain` [`spatial_pan`] gave for its distance. One too far
/// away to hear is dropped.
pub fn emit_at(cues: Option<&mut Messages<Sound>>, cue: Cue, gain: f32) {
    if gain <= 0.001 {
        return;
    }
    if let Some(cues) = cues {
        cues.write(Sound { cue, gain });
    }
}

/// Compute `(gain, pan)` for a 3D world point relative to the active 3D camera transform.
pub fn spatial_pan(camera: &Transform, source: Vec3, ref_dist: f32, max_dist: f32) -> (f32, f32) {
    spatial_attenuation(camera.translation, camera.right().as_vec3(), source, ref_dist, max_dist)
}

/// Snapshot used by [`observe`] to emit state-transition cues without modifying gameplay logic.
#[derive(Default)]
struct ObserverState {
    initialized: bool,
    last_phase: f32,
    was_grounded: bool,
    had_landing: bool,
    last_fallen_in: u32,
    last_crawler_u: Option<f32>,
    crawler_walked: f32,
    last_station: Option<usize>,
    last_beam_open: bool,
    last_skiff_open: bool,
    last_notebook_open: bool,
    last_handbook_open: bool,
    last_tutor_open: bool,
    last_controls_open: bool,
    last_paused: bool,
    last_ruler_in_use: bool,
    last_ruler_pin: Option<String>,
    last_refusal: Option<String>,
    last_commits_tried: u32,
    last_recharging: [bool; PUZZLES],
    last_results: [bool; PUZZLES],
    last_found: BTreeSet<String>,
    last_notebook_entries: usize,
    last_quiz_picks: BTreeMap<(String, usize), usize>,
    last_quiz_done: BTreeSet<String>,
    last_speech_nonce: u64,
    last_gaze: Option<String>,
    last_vernier_waiting: bool,
}

#[derive(Resource, Default)]
struct Observer(ObserverState);

pub struct AudioPlugin;

impl Plugin for AudioPlugin {
    fn build(&self, app: &mut App) {
        let settings = AudioSettings::load(&AudioSettings::settings_path());
        let (tx, rx) = channel();
        let thread = OutputThread::start(rx, Mixer::new(settings));

        app.add_message::<Sound>()
            .insert_resource(settings)
            .init_resource::<AudioControl>()
            .init_resource::<Observer>()
            .insert_resource(AudioChannel { tx, _thread: thread })
            .add_systems(BuildWorld, on_world_build)
            .add_systems(Update, (mute_hotkey, observe_continuous, observe_cues, flush_cues, sync_settings_and_save).chain())
            .add_systems(EguiPrimaryContextPass, draw_mute_toast.after(crate::ui::style))
            // The Quit buttons write `AppExit` during the egui pass, after `Update`, and the app ends
            // with that frame: only `Last` still sees it.
            .add_systems(Last, save_on_exit);
    }
}

fn on_world_build(audio: Res<AudioChannel>, mut observer: ResMut<Observer>) {
    observer.0 = ObserverState::default();
    audio.send(AudioCmd::ResetWorld);
}

fn mute_hotkey(keys: Res<ButtonInput<KeyCode>>, wants: Res<EguiWantsInput>, mut settings: ResMut<AudioSettings>, mut ctrl: ResMut<AudioControl>) {
    if wants.wants_any_keyboard_input() {
        return;
    }
    if keys.just_pressed(KeyCode::KeyM) {
        settings.mute = !settings.mute;
        ctrl.toast = Some((settings.mute, 1.8));
        ctrl.save_now(&settings);
    }
}

fn sync_settings_and_save(time: Res<Time>, settings: Res<AudioSettings>, mut ctrl: ResMut<AudioControl>, audio: Res<AudioChannel>) {
    if ctrl.last_sent != Some(*settings) {
        ctrl.last_sent = Some(*settings);
        audio.send(AudioCmd::SetSettings(*settings));
    }
    if let Some((_, left)) = &mut ctrl.toast {
        *left -= time.delta_secs();
        if *left <= 0.0 {
            ctrl.toast = None;
        }
    }
    if let Some(left) = &mut ctrl.dirty_timer {
        *left -= time.delta_secs();
        if *left <= 0.0 {
            ctrl.save_now(&settings);
        }
    }
}

/// Save a slider change still waiting for its pause when the game quits.
fn save_on_exit(settings: Res<AudioSettings>, mut ctrl: ResMut<AudioControl>, mut exit: MessageReader<AppExit>) {
    if exit.read().count() > 0 && ctrl.dirty_timer.is_some() {
        ctrl.save_now(&settings);
    }
}

fn flush_cues(mut cues: MessageReader<Sound>, audio: Res<AudioChannel>) {
    for &Sound { cue, gain } in cues.read() {
        audio.send(AudioCmd::PlayCue(cue, gain));
    }
}

/// Compute surface material under `feet` for footsteps and landings.
fn foot_surface(world: &VoxelWorld, feet: Vec3) -> FootstepSurface {
    if feet.y <= SEA_LEVEL + 0.12 {
        let cell_here = feet.floor().as_ivec3();
        if !world.is_solid(cell_here - IVec3::Y)
            || too_deep(world.surface(cell_here.x, cell_here.z))
            || (world.surface(cell_here.x, cell_here.z) as f32) <= SEA_LEVEL
        {
            return FootstepSurface::Water;
        }
    }
    let below = (feet - Vec3::Y * 0.12).floor().as_ivec3();
    match world.get(below) {
        Material::Grass => FootstepSurface::Grass,
        Material::Sand => FootstepSurface::Sand,
        Material::Quartz => FootstepSurface::Quartz,
        _ => FootstepSurface::Stone,
    }
}

/// Probe surrounding columns to estimate ocean surf intensity and stereo pan toward open water.
fn probe_water(world: &VoxelWorld, listener: Vec3, right: Vec3) -> (f32, f32) {
    const RADII: [f32; 4] = [6.0, 14.0, 26.0, 42.0];
    let mut best = 0.0_f32;
    let mut pan_accum = 0.0_f32;
    let mut weight_sum = 0.0_f32;
    let right_xz = right.with_y(0.0).normalize_or(Vec3::X);

    for i in 0..12 {
        let angle = (i as f32) * std::f32::consts::TAU / 12.0;
        let dir = Vec3::new(angle.cos(), 0.0, angle.sin());
        for &r in &RADII {
            let p = listener + dir * r;
            let (gx, gz) = (p.x.floor() as i32, p.z.floor() as i32);
            let top = world.surface(gx, gz);
            if top <= SEA_LEVEL.floor() as i32 {
                let w = (1.0 - r / 52.0).max(0.0);
                best = best.max(w);
                pan_accum += dir.dot(right_xz) * w;
                weight_sum += w;
                break;
            }
        }
    }
    let height_fade = (1.0 - ((listener.y - SEA_LEVEL) / 38.0).clamp(0.0, 0.7)).max(0.25);
    let level = (best * height_fade).clamp(0.0, 1.0);
    let pan = if weight_sum > 0.01 { (pan_accum / weight_sum).clamp(-0.75, 0.75) } else { 0.0 };
    (level, pan)
}

/// Proximity to the nearest awake quartz source (consoles, beam console, north gate keystone).
fn nearest_quartz_hum(camera: &Transform, sites: &Sites, waking: &Waking, beam_woken: bool) -> (f32, f32) {
    let mut best_gain = 0.0_f32;
    let mut best_pan = 0.0_f32;
    for (i, console) in sites.stations.iter().enumerate() {
        if !waking.console_awake(i) {
            continue;
        }
        let pos = console.as_vec3() + Vec3::new(0.5, 1.1, 0.5);
        let (g, p) = spatial_pan(camera, pos, 2.5, 12.0);
        if g > best_gain {
            best_gain = g;
            best_pan = p;
        }
    }
    if beam_woken {
        let pos = sites.beam.console.as_vec3() + Vec3::new(0.5, 1.1, 0.5);
        let (g, p) = spatial_pan(camera, pos, 2.5, 12.0);
        if g > best_gain {
            best_gain = g;
            best_pan = p;
        }
    }
    if crate::waking::beam_shines(waking.shown) {
        let (g, p) = spatial_pan(camera, sites.way.keystone, 5.0, 26.0);
        if g > best_gain {
            best_gain = g;
            best_pan = p;
        }
    }
    (best_gain, best_pan)
}

#[allow(clippy::too_many_arguments)]
fn observe_continuous(
    mode: Res<State<Mode>>,
    world: Res<VoxelWorld>,
    sites: Res<Sites>,
    game: Res<Game>,
    ui: Res<Ui>,
    intro: Res<Intro>,
    sim: Res<Sim>,
    waking: Res<Waking>,
    beam: Res<Beam>,
    companion: Res<Companion>,
    camera: Single<&Transform, With<Camera3d>>,
    audio: Res<AudioChannel>,
) {
    let cam = *camera;
    let in_menu = *mode.get() == Mode::Menu;
    let (intro_clock, intro_space, intro_leaving) = intro.audio_state();
    let stage = crate::waking::stage(&game);

    // 1. Update continuous Music & Ambient state.
    let wake_snapshot = waking.play.map(|p| {
        let (phase, prog) = p.timeline.phase(p.t);
        let wp = match phase {
            Phase::Glow => WakeStagePhase::Glow,
            Phase::Run => WakeStagePhase::Run,
            Phase::Wake => WakeStagePhase::Wake,
            Phase::Home | Phase::Done => WakeStagePhase::Home,
        };
        (p.timeline.stage, wp, prog)
    });
    let duck = ui.at_console() || sim.busy() || companion.is_speaking() || ui.tutor_open;
    audio.send(AudioCmd::SetMusic(MusicState {
        in_menu,
        intro_clock,
        intro_space,
        intro_leaving,
        stage,
        wake: wake_snapshot,
        beam_waking: beam.waking,
        paused: ui.paused,
        duck,
    }));

    let (surf_level, surf_pan, wind_level, space_hum, reentry_roar) = if in_menu && intro_space {
        (0.0, 0.0, 0.0, 0.9, intro.reentry_intensity())
    } else if in_menu {
        let (sl, sp) = probe_water(&world, cam.translation, cam.right().as_vec3());
        let alt = ((cam.translation.y - SEA_LEVEL) / 36.0).clamp(0.15, 0.85);
        (sl * 0.75, sp, alt, 0.0, intro.reentry_intensity())
    } else {
        let (sl, sp) = probe_water(&world, cam.translation, cam.right().as_vec3());
        let alt = (0.28 + ((cam.translation.y - SEA_LEVEL) / 30.0).clamp(0.0, 0.72)).clamp(0.25, 1.0);
        (sl, sp, alt, 0.0, 0.0)
    };
    let (quartz_hum, quartz_pan) = if in_menu { (0.0, 0.0) } else { nearest_quartz_hum(cam, &sites, &waking, crate::beam::woken(&game)) };

    let motion = sim.motion_snapshot(&sites, &game);
    let (cart_speed, cart_pan) = if motion.cart_speed > 0.05 {
        let (g, p) = spatial_pan(cam, motion.cart_pos, 4.0, 32.0);
        (motion.cart_speed * g, p)
    } else {
        (0.0, 0.0)
    };
    let (fall_speed, fall_pan) = if motion.fall_speed > 1.5 {
        let (g, p) = spatial_pan(cam, motion.fall_pos, 6.0, 48.0);
        (motion.fall_speed * g, p)
    } else {
        (0.0, 0.0)
    };
    let (shutter_grind, shutter_pan) = if motion.shutter_active {
        let (g, p) = spatial_pan(cam, sites.overhang_socket, 4.0, 28.0);
        (g, p)
    } else {
        (0.0, 0.0)
    };

    audio.send(AudioCmd::SetAmbient(AmbientTarget {
        wind_level,
        surf_level,
        surf_pan,
        quartz_hum,
        quartz_pan,
        space_hum,
        reentry_roar,
        cart_speed,
        cart_pan,
        fall_speed,
        fall_pan,
        shutter_grind,
        shutter_pan,
        paused: ui.paused,
    }));
}

#[allow(clippy::too_many_arguments)]
fn observe_cues(
    mode: Res<State<Mode>>,
    world: Res<VoxelWorld>,
    sites: Res<Sites>,
    game: Res<Game>,
    ui: Res<Ui>,
    sim: Res<Sim>,
    ruler: Res<Ruler>,
    waking: Res<Waking>,
    companion: Res<Companion>,
    vernier: Res<Vernier>,
    shore: Res<Shore>,
    player: Single<(&Player, &Transform, &AvatarState), Without<Camera3d>>,
    camera: Single<&Transform, With<Camera3d>>,
    mut cues: MessageWriter<Sound>,
    mut observer: ResMut<Observer>,
) {
    if *mode.get() == Mode::Menu {
        return;
    }
    let cam = *camera;
    let obs = &mut observer.0;
    if obs.initialized && ui.paused != obs.last_paused {
        obs.last_paused = ui.paused;
        cues.write(Sound { cue: Cue::UiToggle { open: ui.paused }, gain: 1.0 });
    }
    if ui.paused {
        return;
    }

    // 2. State-transition SFX triggers in Playing mode.
    let (player_state, player_tf, avatar) = *player;
    let feet = player_tf.translation;
    if !obs.initialized {
        obs.initialized = true;
        obs.last_phase = avatar.phase();
        obs.was_grounded = player_state.grounded;
        obs.had_landing = avatar.landing().is_some();
        obs.last_fallen_in = shore.fallen_in;
        obs.last_crawler_u = Some(sim.crawler_u());
        obs.last_station = ui.station;
        obs.last_beam_open = ui.beam_open;
        obs.last_skiff_open = ui.skiff_open;
        obs.last_notebook_open = ui.notebook_open;
        obs.last_handbook_open = ui.handbook_open;
        obs.last_tutor_open = ui.tutor_open;
        obs.last_controls_open = ui.controls_open;
        obs.last_paused = ui.paused;
        obs.last_ruler_in_use = ruler.in_use();
        obs.last_refusal = ui.refusal.clone();
        obs.last_commits_tried = ui.commits_tried;
        obs.last_recharging = std::array::from_fn(|i| ui.recharging[i].is_some());
        obs.last_results = std::array::from_fn(|i| ui.results[i].is_some());
        obs.last_found = game.save.found.clone();
        obs.last_notebook_entries = game.save.notebook.entries.len();
        obs.last_quiz_picks = ui.quiz_picks.clone();
        obs.last_quiz_done = game.chapter.concepts.iter().filter(|c| game.save.quiz_done(&game.chapter, &c.id)).map(|c| c.id.clone()).collect();
        obs.last_speech_nonce = companion.speech_nonce();
        obs.last_gaze = companion.gaze.clone();
        obs.last_vernier_waiting = vernier.conversations.iter().any(|c| c.is_waiting());
        return;
    }

    // Footsteps synced to the avatar's gait half-cycles (0.0 and 0.5).
    let phase = avatar.phase();
    let speed = avatar.speed();
    if player_state.grounded && speed > 0.7 && avatar.landing().is_none() {
        let crossed_half = obs.last_phase < 0.5 && phase >= 0.5;
        let wrapped = phase < obs.last_phase && (obs.last_phase - phase) > 0.4;
        if crossed_half || wrapped {
            let (_, pan) = spatial_pan(cam, feet, 4.0, 24.0);
            cues.write(Sound { cue: Cue::Footstep { surface: foot_surface(&world, feet), running: speed > 6.5, pan }, gain: 1.0 });
        }
    }
    obs.last_phase = phase;

    if obs.was_grounded && !player_state.grounded && player_state.velocity.y > 2.5 {
        let (_, pan) = spatial_pan(cam, feet, 4.0, 24.0);
        cues.write(Sound { cue: Cue::Jump { pan }, gain: 1.0 });
    }
    obs.was_grounded = player_state.grounded;

    let landing = avatar.landing();
    if !obs.had_landing
        && let Some((_, impact)) = landing
    {
        let (_, pan) = spatial_pan(cam, feet, 4.0, 24.0);
        cues.write(Sound { cue: Cue::Land { surface: foot_surface(&world, feet), impact, pan }, gain: 1.0 });
    }
    obs.had_landing = landing.is_some();

    if shore.fallen_in > obs.last_fallen_in {
        let (_, pan) = spatial_pan(cam, feet, 4.0, 24.0);
        cues.write(Sound { cue: Cue::WaterPlunge { strength: 0.9, pan }, gain: 1.0 });
    }
    obs.last_fallen_in = shore.fallen_in;

    // Crawler spatial stone footsteps (two alternating tripods every 0.22 m).
    let cu = sim.crawler_u();
    if let Some(prev_u) = obs.last_crawler_u {
        let perim = sites.crawler_circuit.perimeter();
        let du = (cu - prev_u).rem_euclid(perim);
        if du < 3.0 {
            obs.crawler_walked += du;
            if obs.crawler_walked >= 0.22 {
                obs.crawler_walked %= 0.22;
                let (pos, _) = sites.crawler_circuit.sample(cu);
                let (gain, pan) = spatial_pan(cam, pos, 3.0, 22.0);
                if gain > 0.04 {
                    cues.write(Sound { cue: Cue::CrawlerStep { gain: gain * 0.85, pan }, gain: 1.0 });
                }
            }
        }
    }
    obs.last_crawler_u = Some(cu);

    // Station & UI panels.
    let console_now = ui.at_console();
    let console_was = obs.last_station.is_some() || obs.last_beam_open || obs.last_skiff_open;
    if console_now != console_was {
        cues.write(Sound { cue: Cue::StationOpen { open: console_now }, gain: 1.0 });
    }
    obs.last_station = ui.station;
    obs.last_beam_open = ui.beam_open;
    obs.last_skiff_open = ui.skiff_open;

    for (now, prev) in [
        (ui.notebook_open, &mut obs.last_notebook_open),
        (ui.handbook_open, &mut obs.last_handbook_open),
        (ui.tutor_open, &mut obs.last_tutor_open),
        (ui.controls_open, &mut obs.last_controls_open),
    ] {
        if now != *prev {
            *prev = now;
            cues.write(Sound { cue: Cue::UiToggle { open: now }, gain: 1.0 });
        }
    }

    let ruler_now = ruler.in_use();
    if ruler_now != obs.last_ruler_in_use {
        obs.last_ruler_in_use = ruler_now;
        cues.write(Sound { cue: Cue::RulerToggle { open: ruler_now }, gain: 1.0 });
    }
    let hovered_pin = ruler.hover.as_ref().filter(|p| p.snapped).map(|p| p.label.clone());
    if hovered_pin.is_some() && hovered_pin != obs.last_ruler_pin {
        cues.write(Sound { cue: Cue::RulerPinHover, gain: 1.0 });
    }
    obs.last_ruler_pin = hovered_pin;

    // A commit refused again for the same reason leaves the text unchanged, so the count tells them apart.
    if ui.refusal.is_some() && (ui.refusal != obs.last_refusal || ui.commits_tried != obs.last_commits_tried) {
        cues.write(Sound { cue: Cue::Refusal, gain: 1.0 });
    }
    obs.last_refusal = ui.refusal.clone();
    obs.last_commits_tried = ui.commits_tried;

    for i in 0..PUZZLES {
        let rech = ui.recharging[i].is_some();
        if !rech && obs.last_recharging[i] && game.charges_left(i) > 0 {
            cues.write(Sound { cue: Cue::RechargeReady, gain: 1.0 });
        }
        obs.last_recharging[i] = rech;

        let res_now = ui.results[i].is_some();
        if res_now
            && !obs.last_results[i]
            && let Some(outcome) = &ui.results[i]
        {
            cues.write(Sound { cue: Cue::Verdict { pass: outcome.pass }, gain: 1.0 });
        }
        obs.last_results[i] = res_now;
    }

    if game.save.found.len() > obs.last_found.len() {
        cues.write(Sound { cue: Cue::PageFound, gain: 1.0 });
    }
    obs.last_found = game.save.found.clone();

    let nb_len = game.save.notebook.entries.len();
    if nb_len > obs.last_notebook_entries {
        cues.write(Sound { cue: Cue::NotebookNote, gain: 1.0 });
    }
    obs.last_notebook_entries = nb_len;

    for ((concept_id, question), &choice) in &ui.quiz_picks {
        if obs.last_quiz_picks.get(&(concept_id.clone(), *question)).copied() != Some(choice) {
            let right = game.chapter.concept(concept_id).and_then(|c| c.quiz.get(*question)).is_some_and(|q| q.answer == choice);
            let completed_page = right && !obs.last_quiz_done.contains(concept_id.as_str()) && game.save.quiz_done(&game.chapter, concept_id);
            if completed_page {
                obs.last_quiz_done.insert(concept_id.clone());
            }
            cues.write(Sound { cue: Cue::QuizAnswer { right, completed_page }, gain: 1.0 });
        }
    }
    obs.last_quiz_picks = ui.quiz_picks.clone();

    let nonce = companion.speech_nonce();
    if nonce != obs.last_speech_nonce {
        obs.last_speech_nonce = nonce;
        let mood = match companion.mood {
            Mood::Neutral => VernierMood::Neutral,
            Mood::Pleased => VernierMood::Pleased,
            Mood::Concerned => VernierMood::Concerned,
            Mood::Thinking => VernierMood::Thinking,
        };
        cues.write(Sound { cue: Cue::VernierSpeak { mood }, gain: 1.0 });
    }
    if companion.gaze.is_some() && obs.last_gaze.is_none() && !waking.light_running() {
        cues.write(Sound { cue: Cue::VernierBeamPing, gain: 1.0 });
    }
    obs.last_gaze = companion.gaze.clone();

    let waiting = vernier.conversations.iter().any(|c| c.is_waiting());
    if obs.last_vernier_waiting && !waiting {
        cues.write(Sound { cue: Cue::VernierReply, gain: 1.0 });
    }
    obs.last_vernier_waiting = waiting;
}

/// Shared egui audio volume & mute widget used by both the title menu and pause menu.
pub fn draw_audio_controls(ui: &mut egui::Ui, settings: &mut AudioSettings, ctrl: &mut AudioControl) {
    let before = *settings;
    ui.horizontal(|ui| {
        let mute_label = if settings.mute { "Unmute audio (M)" } else { "Mute audio (M)" };
        if ui.selectable_label(settings.mute, mute_label).clicked() {
            settings.mute = !settings.mute;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("Reset").clicked() {
                *settings = AudioSettings::default();
            }
        });
    });
    ui.add_space(4.0);
    let mut slider = |label: &str, value: &mut f32| {
        ui.horizontal(|ui| {
            ui.label(RichText::new(label).color(DIM));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new(format!("{:.0}%", *value * 100.0)).small().monospace().color(DIM));
                ui.add_enabled(!settings.mute, egui::Slider::new(value, 0.0..=1.0).show_value(false));
            });
        });
    };
    slider("Master", &mut settings.master);
    slider("Music", &mut settings.music);
    slider("Ambience", &mut settings.ambience);
    slider("Effects", &mut settings.sfx);
    settings.clamp();
    if *settings != before {
        ctrl.mark_changed();
    }
}

fn draw_mute_toast(mut contexts: EguiContexts, ctrl: Res<AudioControl>) -> Result {
    let Some((muted, left)) = ctrl.toast else { return Ok(()) };
    let ctx = contexts.ctx_mut()?.clone();
    let alpha = (left / 0.35).clamp(0.0, 1.0);
    let text = if muted { "Audio muted (M)" } else { "Audio unmuted (M)" };
    let colour = if muted { WARN } else { Color32::from_rgb(220, 235, 245) };
    egui::Area::new(egui::Id::new("audio-mute-toast")).order(egui::Order::Foreground).anchor(Align2::CENTER_TOP, [0.0, 14.0]).interactable(false).show(
        &ctx,
        |ui| {
            ui.set_opacity(alpha);
            egui::Frame::window(ui.style()).inner_margin(egui::Margin::symmetric(12, 6)).show(ui, |ui| {
                ui.label(RichText::new(text).strong().color(colour));
            });
        },
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::output::FRAMES_PER_BUFFER;
    use super::*;

    #[test]
    fn mixer_renders_pcm_silently_when_muted_and_cleanly_when_active() {
        let settings = AudioSettings { master: 0.8, music: 0.6, ambience: 0.7, sfx: 0.9, mute: false };
        let mut mixer = Mixer::new(settings);
        mixer.handle(AudioCmd::SetMusic(MusicState { in_menu: false, stage: 2, ..MusicState::default() }));
        mixer.handle(AudioCmd::SetAmbient(AmbientTarget { wind_level: 0.5, surf_level: 0.4, ..AmbientTarget::default() }));
        mixer.handle(AudioCmd::PlayCue(Cue::PageFound, 1.0));

        let mut buf = vec![0i16; FRAMES_PER_BUFFER * 2];
        let mut nonzero = false;
        for _ in 0..20 {
            mixer.render(&mut buf);
            if buf.iter().any(|&s| s != 0) {
                nonzero = true;
            }
        }
        assert!(nonzero);

        mixer.handle(AudioCmd::SetSettings(AudioSettings { mute: true, ..settings }));
        for _ in 0..200 {
            mixer.render(&mut buf);
        }
        // After gain slew settles, muted output stays near zero.
        let max_amp = buf.iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert!(max_amp < 4, "expected silence when muted, got {max_amp}");
    }
}
