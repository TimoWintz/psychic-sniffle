//! Procedural SFX recipes: tactile stone, water, footsteps, quartz chimes, Vernier chirps,
//! machine latches, launcher shots, wakes, and clean UI interactions.

use bevy::prelude::Message;

use super::synth::{Bus, FilterMode, Rng, VoicePool, VoiceSpec, Wave};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FootstepSurface {
    Grass,
    Sand,
    Stone,
    Quartz,
    Water,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VernierMood {
    Neutral,
    Pleased,
    Concerned,
    Thinking,
}

/// A cue to play, and how loud for its distance from the listener (1.0 for sounds without a place).
#[derive(Clone, Copy, Debug, Message)]
pub struct Sound {
    pub cue: Cue,
    pub gain: f32,
}

/// Every instantaneous sound effect cue in the game.
#[derive(Clone, Copy, Debug)]
pub enum Cue {
    Footstep { surface: FootstepSurface, running: bool, pan: f32 },
    Jump { pan: f32 },
    Land { surface: FootstepSurface, impact: f32, pan: f32 },
    WaterPlunge { strength: f32, pan: f32 },
    StoneImpact { strength: f32, pitch: f32, pan: f32 },
    CarryPick { small: bool, pan: f32 },
    CarryPlace { small: bool, stack_height: Option<u32>, pan: f32 },
    CarryBlocked,
    RulerToggle { open: bool },
    RulerPinHover,
    RulerPick { snapped: bool, second: bool },
    NotebookNote,
    StationOpen { open: bool },
    GaugeStep { fraction: f32, over_limit: bool },
    Refusal,
    RechargeReady,
    Launch { speed_norm: f32, pan: f32 },
    StrobeTick { index: usize, pan: f32 },
    CrawlerStep { gain: f32, pan: f32 },
    CouplingLatch { pass: bool, pan: f32 },
    Verdict { pass: bool },
    BeamUnlatch { pan: f32 },
    BeamStopThud { pan: f32 },
    BeamHold { stud: u32, pan: f32 },
    BeamWake,
    WakeGlowStart,
    WakeRunStep { progress: f32, pan: f32 },
    WakeStoneStep { rises: bool, progress: f32, pan: f32 },
    WakeConsoleLit { pan: f32 },
    NorthBeamOpen,
    SkiffHelmSettle,
    IntroBreakup,
    IntroImpact { heavy: bool },
    IntroCastaway,
    VernierSpeak { mood: VernierMood },
    VernierBeamPing,
    VernierReply,
    PageFound,
    QuizAnswer { right: bool, completed_page: bool },
    UiToggle { open: bool },
    UiClick,
}

/// Spawn voices for `cue` scaled by a distance `gain`.
pub fn spawn_cue_at(pool: &mut VoicePool, rng: &mut Rng, cue: Cue, gain: f32) {
    pool.gain = gain.clamp(0.0, 1.0);
    spawn_cue(pool, rng, cue);
    pool.gain = 1.0;
}

/// Spawn voices for `cue` into `pool` with subtle organic pitch/level jitter.
pub fn spawn_cue(pool: &mut VoicePool, rng: &mut Rng, cue: Cue) {
    match cue {
        Cue::Footstep { surface, running, pan } => {
            let amp = if running { 0.19 } else { 0.13 } * rng.range(0.88, 1.12);
            let jitter = rng.range(0.92, 1.09);
            match surface {
                FootstepSurface::Grass => {
                    pool.spawn(
                        Bus::Sfx,
                        pan,
                        0.12,
                        0.0,
                        VoiceSpec::Noise {
                            mode: FilterMode::Bandpass,
                            cutoff_start: 650.0 * jitter,
                            cutoff_end: 320.0 * jitter,
                            q: 0.9,
                            attack: 0.004,
                            decay: 0.08,
                            amp: amp * 1.1,
                            bubbles: 0.0,
                        },
                    );
                    pool.spawn(
                        Bus::Sfx,
                        pan,
                        0.10,
                        0.0,
                        VoiceSpec::Tone {
                            wave: Wave::Sine,
                            freq_start: 105.0 * jitter,
                            freq_end: 52.0,
                            glide_time: 0.05,
                            attack: 0.002,
                            hold: 0.0,
                            decay: 0.06,
                            amp: amp * 0.55,
                            cutoff: 400.0,
                            vibrato_hz: 0.0,
                            vibrato_depth: 0.0,
                        },
                    );
                }
                FootstepSurface::Sand => {
                    pool.spawn(
                        Bus::Sfx,
                        pan,
                        0.10,
                        0.0,
                        VoiceSpec::Noise {
                            mode: FilterMode::Bandpass,
                            cutoff_start: 2200.0 * jitter,
                            cutoff_end: 1050.0 * jitter,
                            q: 1.1,
                            attack: 0.006,
                            decay: 0.11,
                            amp: amp * 0.95,
                            bubbles: 0.0,
                        },
                    );
                }
                FootstepSurface::Stone => {
                    let f = 210.0 * jitter;
                    pool.spawn(
                        Bus::Sfx,
                        pan,
                        0.18,
                        0.0,
                        VoiceSpec::Modal {
                            partials: [(f, amp * 0.45, 0.045), (f * 2.18, amp * 0.25, 0.028), (f * 3.4, amp * 0.10, 0.015), (0.0, 0.0, 0.0)],
                            strike_amp: amp * 0.65,
                            strike_tau: 0.008,
                            strike_cutoff: 1350.0 * jitter,
                            strike_q: 1.5,
                            attack: 0.001,
                            duration: 0.11,
                        },
                    );
                }
                FootstepSurface::Quartz => {
                    let f = 440.0 * jitter;
                    pool.spawn(
                        Bus::Sfx,
                        pan,
                        0.28,
                        0.0,
                        VoiceSpec::Modal {
                            partials: [(f, amp * 0.28, 0.12), (f * 2.0, amp * 0.16, 0.08), (f * 2.75, amp * 0.08, 0.05), (0.0, 0.0, 0.0)],
                            strike_amp: amp * 0.45,
                            strike_tau: 0.006,
                            strike_cutoff: 1800.0,
                            strike_q: 1.8,
                            attack: 0.001,
                            duration: 0.22,
                        },
                    );
                }
                FootstepSurface::Water => {
                    pool.spawn(
                        Bus::Sfx,
                        pan,
                        0.22,
                        0.0,
                        VoiceSpec::Noise {
                            mode: FilterMode::Bandpass,
                            cutoff_start: 1400.0 * jitter,
                            cutoff_end: 550.0,
                            q: 0.85,
                            attack: 0.01,
                            decay: 0.18,
                            amp: amp * 1.15,
                            bubbles: 0.45,
                        },
                    );
                }
            }
        }
        Cue::Jump { pan } => {
            pool.spawn(
                Bus::Sfx,
                pan,
                0.15,
                0.0,
                VoiceSpec::Noise {
                    mode: FilterMode::Bandpass,
                    cutoff_start: 350.0,
                    cutoff_end: 950.0,
                    q: 1.0,
                    attack: 0.008,
                    decay: 0.12,
                    amp: 0.14,
                    bubbles: 0.0,
                },
            );
            pool.spawn(
                Bus::Sfx,
                pan,
                0.12,
                0.0,
                VoiceSpec::Tone {
                    wave: Wave::Sine,
                    freq_start: 110.0,
                    freq_end: 185.0,
                    glide_time: 0.09,
                    attack: 0.005,
                    hold: 0.0,
                    decay: 0.08,
                    amp: 0.08,
                    cutoff: 700.0,
                    vibrato_hz: 0.0,
                    vibrato_depth: 0.0,
                },
            );
        }
        Cue::Land { surface, impact, pan } => {
            let strength = impact.clamp(0.2, 1.0);
            spawn_cue(pool, rng, Cue::Footstep { surface, running: true, pan });
            pool.spawn(
                Bus::Sfx,
                pan,
                0.18,
                0.0,
                VoiceSpec::Tone {
                    wave: Wave::Sine,
                    freq_start: 120.0,
                    freq_end: 46.0,
                    glide_time: 0.09,
                    attack: 0.002,
                    hold: 0.0,
                    decay: 0.14 * strength,
                    amp: 0.22 * strength,
                    cutoff: 380.0,
                    vibrato_hz: 0.0,
                    vibrato_depth: 0.0,
                },
            );
        }
        Cue::WaterPlunge { strength, pan } => {
            let s = strength.clamp(0.35, 1.8);
            // Low water displacement thump + splash spray + rising bubble tail.
            pool.spawn(
                Bus::Sfx,
                pan,
                0.38,
                0.0,
                VoiceSpec::Tone {
                    wave: Wave::Sine,
                    freq_start: 135.0,
                    freq_end: 44.0,
                    glide_time: 0.14,
                    attack: 0.004,
                    hold: 0.0,
                    decay: 0.24 * s.min(1.3),
                    amp: 0.28 * s.min(1.2),
                    cutoff: 450.0,
                    vibrato_hz: 0.0,
                    vibrato_depth: 0.0,
                },
            );
            pool.spawn(
                Bus::Sfx,
                pan,
                0.45,
                0.0,
                VoiceSpec::Noise {
                    mode: FilterMode::Bandpass,
                    cutoff_start: 2600.0,
                    cutoff_end: 480.0,
                    q: 0.75,
                    attack: 0.012,
                    decay: 0.55 * s.min(1.4),
                    amp: 0.34 * s.min(1.25),
                    bubbles: 1.0,
                },
            );
        }
        Cue::StoneImpact { strength, pitch, pan } => {
            let s = strength.clamp(0.25, 1.6);
            let f = 145.0 * pitch.clamp(0.5, 2.0) * rng.range(0.94, 1.06);
            pool.spawn(
                Bus::Sfx,
                pan,
                0.35,
                0.0,
                VoiceSpec::Modal {
                    partials: [
                        (f, 0.30 * s.min(1.2), 0.16),
                        (f * 1.58, 0.18 * s.min(1.2), 0.10),
                        (f * 2.24, 0.10 * s.min(1.2), 0.06),
                        (f * 3.10, 0.05 * s.min(1.2), 0.03),
                    ],
                    strike_amp: 0.34 * s.min(1.2),
                    strike_tau: 0.014,
                    strike_cutoff: 950.0 * pitch,
                    strike_q: 1.3,
                    attack: 0.001,
                    duration: 0.34,
                },
            );
            pool.spawn(
                Bus::Sfx,
                pan,
                0.22,
                0.0,
                VoiceSpec::Tone {
                    wave: Wave::Sine,
                    freq_start: 95.0 * pitch.min(1.2),
                    freq_end: 38.0,
                    glide_time: 0.10,
                    attack: 0.002,
                    hold: 0.0,
                    decay: 0.18,
                    amp: 0.25 * s.min(1.2),
                    cutoff: 320.0,
                    vibrato_hz: 0.0,
                    vibrato_depth: 0.0,
                },
            );
        }
        Cue::CarryPick { small, pan } => {
            let f = if small { 260.0 } else { 155.0 } * rng.range(0.95, 1.05);
            pool.spawn(
                Bus::Sfx,
                pan,
                0.20,
                0.0,
                VoiceSpec::Modal {
                    partials: [(f, 0.16, 0.07), (f * 1.65, 0.09, 0.045), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                    strike_amp: 0.18,
                    strike_tau: 0.012,
                    strike_cutoff: if small { 1400.0 } else { 850.0 },
                    strike_q: 1.4,
                    attack: 0.003,
                    duration: 0.15,
                },
            );
        }
        Cue::CarryPlace { small, stack_height, pan } => {
            let scale = if small { 1.45 } else { 1.0 };
            spawn_cue(pool, rng, Cue::StoneImpact { strength: if small { 0.45 } else { 0.72 }, pitch: scale, pan });
            if let Some(h) = stack_height {
                // Gentle ascending quartz latch confirming jack frame stack height.
                const NOTES: [f32; 8] = [293.66, 329.63, 369.99, 440.00, 493.88, 554.37, 587.33, 659.25];
                let f = NOTES[(h.saturating_sub(1) as usize).min(NOTES.len() - 1)];
                pool.spawn(
                    Bus::Sfx,
                    pan,
                    0.32,
                    0.04,
                    VoiceSpec::Modal {
                        partials: [(f, 0.14, 0.28), (f * 2.0, 0.05, 0.16), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                        strike_amp: 0.0,
                        strike_tau: 0.005,
                        strike_cutoff: 1000.0,
                        strike_q: 1.0,
                        attack: 0.004,
                        duration: 0.42,
                    },
                );
            }
        }
        Cue::CarryBlocked => {
            pool.spawn(
                Bus::Sfx,
                0.0,
                0.10,
                0.0,
                VoiceSpec::Tone {
                    wave: Wave::Warm,
                    freq_start: 145.0,
                    freq_end: 118.0,
                    glide_time: 0.07,
                    attack: 0.004,
                    hold: 0.0,
                    decay: 0.10,
                    amp: 0.14,
                    cutoff: 520.0,
                    vibrato_hz: 0.0,
                    vibrato_depth: 0.0,
                },
            );
        }
        Cue::RulerToggle { open } => {
            let (f0, f1) = if open { (520.0, 780.0) } else { (660.0, 420.0) };
            pool.spawn(
                Bus::Sfx,
                -0.2,
                0.15,
                0.0,
                VoiceSpec::Tone {
                    wave: Wave::Crystal,
                    freq_start: f0,
                    freq_end: f1,
                    glide_time: 0.06,
                    attack: 0.003,
                    hold: 0.0,
                    decay: 0.09,
                    amp: 0.12,
                    cutoff: 2400.0,
                    vibrato_hz: 0.0,
                    vibrato_depth: 0.0,
                },
            );
        }
        Cue::RulerPinHover => {
            pool.spawn(
                Bus::Sfx,
                0.0,
                0.12,
                0.0,
                VoiceSpec::Tone {
                    wave: Wave::Sine,
                    freq_start: 1320.0,
                    freq_end: 1480.0,
                    glide_time: 0.02,
                    attack: 0.002,
                    hold: 0.0,
                    decay: 0.035,
                    amp: 0.055,
                    cutoff: 3200.0,
                    vibrato_hz: 0.0,
                    vibrato_depth: 0.0,
                },
            );
        }
        Cue::RulerPick { snapped, second } => {
            let base = if second { 659.25 } else { 523.25 };
            let f = if snapped { base * 1.122 } else { base * 0.85 };
            pool.spawn(
                Bus::Sfx,
                0.0,
                0.24,
                0.0,
                VoiceSpec::Modal {
                    partials: [(f, 0.16, 0.18), (f * 2.0, 0.07, 0.10), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                    strike_amp: 0.06,
                    strike_tau: 0.004,
                    strike_cutoff: 2600.0,
                    strike_q: 1.8,
                    attack: 0.002,
                    duration: 0.25,
                },
            );
            if second {
                pool.spawn(
                    Bus::Sfx,
                    0.0,
                    0.26,
                    0.06,
                    VoiceSpec::Tone {
                        wave: Wave::Crystal,
                        freq_start: f * 1.25,
                        freq_end: f * 1.25,
                        glide_time: 0.01,
                        attack: 0.003,
                        hold: 0.0,
                        decay: 0.20,
                        amp: 0.12,
                        cutoff: 2800.0,
                        vibrato_hz: 0.0,
                        vibrato_depth: 0.0,
                    },
                );
            }
        }
        Cue::NotebookNote => {
            for (i, f) in [587.33_f32, 880.0].into_iter().enumerate() {
                pool.spawn(
                    Bus::Sfx,
                    -0.25,
                    0.22,
                    i as f32 * 0.045,
                    VoiceSpec::Tone {
                        wave: Wave::Crystal,
                        freq_start: f,
                        freq_end: f,
                        glide_time: 0.01,
                        attack: 0.003,
                        hold: 0.0,
                        decay: 0.16,
                        amp: 0.11,
                        cutoff: 2600.0,
                        vibrato_hz: 0.0,
                        vibrato_depth: 0.0,
                    },
                );
            }
        }
        Cue::StationOpen { open } => {
            let (f0, f1) = if open { (293.66, 440.0) } else { (392.0, 261.63) };
            pool.spawn(
                Bus::Sfx,
                0.25,
                0.35,
                0.0,
                VoiceSpec::Tone {
                    wave: Wave::Warm,
                    freq_start: f0,
                    freq_end: f1,
                    glide_time: 0.14,
                    attack: 0.012,
                    hold: 0.03,
                    decay: 0.26,
                    amp: 0.14,
                    cutoff: 1600.0,
                    vibrato_hz: 0.0,
                    vibrato_depth: 0.0,
                },
            );
            if open {
                pool.spawn(
                    Bus::Sfx,
                    0.25,
                    0.40,
                    0.05,
                    VoiceSpec::Modal {
                        partials: [(880.0, 0.08, 0.35), (1318.5, 0.04, 0.22), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                        strike_amp: 0.0,
                        strike_tau: 0.005,
                        strike_cutoff: 1000.0,
                        strike_q: 1.0,
                        attack: 0.008,
                        duration: 0.45,
                    },
                );
            }
        }
        Cue::GaugeStep { fraction, over_limit } => {
            let f = if over_limit { 210.0 } else { 320.0 + 380.0 * fraction.clamp(0.0, 1.0) };
            pool.spawn(
                Bus::Sfx,
                -0.1,
                0.10,
                0.0,
                VoiceSpec::Modal {
                    partials: [(f, 0.06, 0.035), (f * 2.2, 0.03, 0.02), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                    strike_amp: 0.05,
                    strike_tau: 0.003,
                    strike_cutoff: 1800.0,
                    strike_q: 2.0,
                    attack: 0.001,
                    duration: 0.055,
                },
            );
        }
        Cue::Refusal => {
            for (i, f) in [220.0_f32, 185.0].into_iter().enumerate() {
                pool.spawn(
                    Bus::Sfx,
                    0.15,
                    0.16,
                    i as f32 * 0.085,
                    VoiceSpec::Tone {
                        wave: Wave::Warm,
                        freq_start: f,
                        freq_end: f * 0.96,
                        glide_time: 0.07,
                        attack: 0.005,
                        hold: 0.02,
                        decay: 0.14,
                        amp: 0.15,
                        cutoff: 680.0,
                        vibrato_hz: 0.0,
                        vibrato_depth: 0.0,
                    },
                );
            }
        }
        Cue::RechargeReady => {
            for (i, f) in [440.0_f32, 554.37, 659.25].into_iter().enumerate() {
                pool.spawn(
                    Bus::Sfx,
                    0.2,
                    0.35,
                    i as f32 * 0.07,
                    VoiceSpec::Modal {
                        partials: [(f, 0.11, 0.35), (f * 2.0, 0.04, 0.18), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                        strike_amp: 0.0,
                        strike_tau: 0.005,
                        strike_cutoff: 1000.0,
                        strike_q: 1.0,
                        attack: 0.006,
                        duration: 0.45,
                    },
                );
            }
        }
        Cue::Launch { speed_norm, pan } => {
            let s = speed_norm.clamp(0.25, 1.3);
            pool.spawn(
                Bus::Sfx,
                pan,
                0.35,
                0.0,
                VoiceSpec::Tone {
                    wave: Wave::Warm,
                    freq_start: 95.0,
                    freq_end: 210.0 * s.min(1.15),
                    glide_time: 0.18,
                    attack: 0.01,
                    hold: 0.04,
                    decay: 0.25,
                    amp: 0.24,
                    cutoff: 720.0,
                    vibrato_hz: 0.0,
                    vibrato_depth: 0.0,
                },
            );
            pool.spawn(
                Bus::Sfx,
                pan,
                0.38,
                0.0,
                VoiceSpec::Noise {
                    mode: FilterMode::Bandpass,
                    cutoff_start: 380.0,
                    cutoff_end: 1550.0 * s.min(1.2),
                    q: 1.1,
                    attack: 0.015,
                    decay: 0.35,
                    amp: 0.26 * s.min(1.2),
                    bubbles: 0.0,
                },
            );
        }
        Cue::StrobeTick { index, pan } => {
            let f = 740.0 + ((index % 6) as f32) * 55.0;
            pool.spawn(
                Bus::Sfx,
                pan,
                0.28,
                0.0,
                VoiceSpec::Modal {
                    partials: [(f, 0.11, 0.14), (f * 2.5, 0.04, 0.06), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                    strike_amp: 0.05,
                    strike_tau: 0.003,
                    strike_cutoff: 2400.0,
                    strike_q: 2.0,
                    attack: 0.001,
                    duration: 0.18,
                },
            );
        }
        Cue::CrawlerStep { gain, pan } => {
            let g = gain.clamp(0.0, 1.0);
            if g < 0.02 {
                return;
            }
            let f = rng.range(310.0, 410.0);
            pool.spawn(
                Bus::Sfx,
                pan,
                0.15,
                0.0,
                VoiceSpec::Modal {
                    partials: [(f, 0.08 * g, 0.04), (f * 2.1, 0.04 * g, 0.02), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                    strike_amp: 0.11 * g,
                    strike_tau: 0.005,
                    strike_cutoff: 1200.0,
                    strike_q: 1.8,
                    attack: 0.001,
                    duration: 0.07,
                },
            );
        }
        Cue::CouplingLatch { pass, pan } => {
            spawn_cue(pool, rng, Cue::StoneImpact { strength: 0.85, pitch: if pass { 1.1 } else { 0.8 }, pan });
            if pass {
                pool.spawn(
                    Bus::Sfx,
                    pan,
                    0.35,
                    0.04,
                    VoiceSpec::Modal {
                        partials: [(587.33, 0.15, 0.45), (880.0, 0.08, 0.30), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                        strike_amp: 0.0,
                        strike_tau: 0.005,
                        strike_cutoff: 1000.0,
                        strike_q: 1.0,
                        attack: 0.004,
                        duration: 0.55,
                    },
                );
            }
        }
        Cue::Verdict { pass } => {
            if pass {
                for (i, f) in [440.0_f32, 554.37, 659.25, 880.0].into_iter().enumerate() {
                    pool.spawn(
                        Bus::Sfx,
                        (i as f32 - 1.5) * 0.2,
                        0.45,
                        i as f32 * 0.065,
                        VoiceSpec::Modal {
                            partials: [(f, 0.14, 0.65), (f * 2.0, 0.05, 0.35), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                            strike_amp: 0.0,
                            strike_tau: 0.005,
                            strike_cutoff: 1000.0,
                            strike_q: 1.0,
                            attack: 0.008,
                            duration: 0.90,
                        },
                    );
                }
            } else {
                for (i, f) in [329.63_f32, 293.66].into_iter().enumerate() {
                    pool.spawn(
                        Bus::Sfx,
                        0.0,
                        0.28,
                        i as f32 * 0.11,
                        VoiceSpec::Tone {
                            wave: Wave::Warm,
                            freq_start: f,
                            freq_end: f * 0.985,
                            glide_time: 0.18,
                            attack: 0.012,
                            hold: 0.05,
                            decay: 0.32,
                            amp: 0.13,
                            cutoff: 950.0,
                            vibrato_hz: 0.0,
                            vibrato_depth: 0.0,
                        },
                    );
                }
            }
        }
        Cue::BeamUnlatch { pan } => {
            pool.spawn(
                Bus::Sfx,
                pan,
                0.24,
                0.0,
                VoiceSpec::Modal {
                    partials: [(380.0, 0.16, 0.08), (760.0, 0.08, 0.05), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                    strike_amp: 0.15,
                    strike_tau: 0.008,
                    strike_cutoff: 1600.0,
                    strike_q: 1.6,
                    attack: 0.001,
                    duration: 0.14,
                },
            );
        }
        Cue::BeamStopThud { pan } => {
            spawn_cue(pool, rng, Cue::StoneImpact { strength: 1.0, pitch: 0.72, pan });
        }
        Cue::BeamHold { stud, pan } => {
            const NOTES: [f32; 4] = [369.99, 440.00, 554.37, 659.25];
            let f = NOTES[(stud as usize).min(NOTES.len() - 1)];
            pool.spawn(
                Bus::Sfx,
                pan,
                0.42,
                0.0,
                VoiceSpec::Modal {
                    partials: [(f, 0.16, 0.60), (f * 2.0, 0.06, 0.35), (f * 3.0, 0.02, 0.15), (0.0, 0.0, 0.0)],
                    strike_amp: 0.0,
                    strike_tau: 0.005,
                    strike_cutoff: 1000.0,
                    strike_q: 1.0,
                    attack: 0.008,
                    duration: 0.85,
                },
            );
        }
        Cue::BeamWake => {
            for (i, f) in [293.66_f32, 369.99, 440.0, 554.37, 659.25, 880.0].into_iter().enumerate() {
                pool.spawn(
                    Bus::Sfx,
                    (i as f32 - 2.5) * 0.18,
                    0.50,
                    i as f32 * 0.08,
                    VoiceSpec::Modal {
                        partials: [(f, 0.12, 0.75), (f * 2.0, 0.05, 0.40), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                        strike_amp: 0.0,
                        strike_tau: 0.005,
                        strike_cutoff: 1000.0,
                        strike_q: 1.0,
                        attack: 0.012,
                        duration: 1.1,
                    },
                );
            }
        }
        Cue::WakeGlowStart => {
            pool.spawn(
                Bus::Sfx,
                0.0,
                0.55,
                0.0,
                VoiceSpec::Tone {
                    wave: Wave::Warm,
                    freq_start: 146.83,
                    freq_end: 220.0,
                    glide_time: 0.8,
                    attack: 0.08,
                    hold: 0.15,
                    decay: 0.9,
                    amp: 0.16,
                    cutoff: 1200.0,
                    vibrato_hz: 0.0,
                    vibrato_depth: 0.0,
                },
            );
        }
        Cue::WakeRunStep { progress, pan } => {
            const SCALE: [f32; 7] = [293.66, 329.63, 369.99, 440.0, 554.37, 587.33, 659.25];
            let idx = ((progress.clamp(0.0, 0.999) * SCALE.len() as f32) as usize).min(SCALE.len() - 1);
            let f = SCALE[idx] * rng.range(0.996, 1.004);
            pool.spawn(
                Bus::Sfx,
                pan,
                0.55,
                0.0,
                VoiceSpec::Modal {
                    partials: [(f, 0.10, 0.40), (f * 2.0, 0.04, 0.20), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                    strike_amp: 0.0,
                    strike_tau: 0.005,
                    strike_cutoff: 1000.0,
                    strike_q: 1.0,
                    attack: 0.006,
                    duration: 0.55,
                },
            );
        }
        Cue::WakeStoneStep { rises, progress, pan } => {
            let base = if rises { 85.0 + 35.0 * progress } else { 115.0 - 30.0 * progress };
            let f = base * rng.range(0.93, 1.07);
            pool.spawn(
                Bus::Sfx,
                pan,
                0.35,
                0.0,
                VoiceSpec::Modal {
                    partials: [(f, 0.18, 0.12), (f * 1.62, 0.10, 0.07), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                    strike_amp: 0.16,
                    strike_tau: 0.015,
                    strike_cutoff: 520.0,
                    strike_q: 1.2,
                    attack: 0.004,
                    duration: 0.20,
                },
            );
        }
        Cue::WakeConsoleLit { pan } => {
            for (i, f) in [440.0_f32, 659.25, 880.0].into_iter().enumerate() {
                pool.spawn(
                    Bus::Sfx,
                    pan,
                    0.50,
                    i as f32 * 0.05,
                    VoiceSpec::Modal {
                        partials: [(f, 0.13, 0.70), (f * 2.0, 0.05, 0.35), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                        strike_amp: 0.0,
                        strike_tau: 0.005,
                        strike_cutoff: 1000.0,
                        strike_q: 1.0,
                        attack: 0.010,
                        duration: 0.95,
                    },
                );
            }
        }
        Cue::NorthBeamOpen => {
            for (i, f) in [146.83_f32, 220.0, 329.63, 440.0, 554.37, 739.99].into_iter().enumerate() {
                pool.spawn(
                    Bus::Sfx,
                    (i as f32 - 2.5) * 0.2,
                    0.65,
                    i as f32 * 0.05,
                    VoiceSpec::Tone {
                        wave: Wave::Crystal,
                        freq_start: f * 0.98,
                        freq_end: f,
                        glide_time: 0.4,
                        attack: 0.25,
                        hold: 0.8,
                        decay: 2.2,
                        amp: 0.09,
                        cutoff: 2200.0,
                        vibrato_hz: 3.5,
                        vibrato_depth: 0.003,
                    },
                );
            }
        }
        Cue::SkiffHelmSettle => {
            spawn_cue(pool, rng, Cue::StoneImpact { strength: 0.8, pitch: 0.85, pan: 0.0 });
            for (i, f) in [293.66_f32, 440.0, 554.37, 739.99].into_iter().enumerate() {
                pool.spawn(
                    Bus::Sfx,
                    0.0,
                    0.55,
                    0.12 + i as f32 * 0.09,
                    VoiceSpec::Modal {
                        partials: [(f, 0.13, 0.95), (f * 2.0, 0.04, 0.45), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                        strike_amp: 0.0,
                        strike_tau: 0.005,
                        strike_cutoff: 1000.0,
                        strike_q: 1.0,
                        attack: 0.012,
                        duration: 1.3,
                    },
                );
            }
        }
        Cue::IntroBreakup => {
            pool.spawn(
                Bus::Sfx,
                0.0,
                0.55,
                0.0,
                VoiceSpec::Tone {
                    wave: Wave::Warm,
                    freq_start: 110.0,
                    freq_end: 36.0,
                    glide_time: 0.35,
                    attack: 0.008,
                    hold: 0.05,
                    decay: 0.8,
                    amp: 0.28,
                    cutoff: 450.0,
                    vibrato_hz: 0.0,
                    vibrato_depth: 0.0,
                },
            );
            pool.spawn(
                Bus::Sfx,
                0.0,
                0.50,
                0.0,
                VoiceSpec::Noise {
                    mode: FilterMode::Bandpass,
                    cutoff_start: 1400.0,
                    cutoff_end: 260.0,
                    q: 1.0,
                    attack: 0.005,
                    decay: 0.65,
                    amp: 0.25,
                    bubbles: 0.0,
                },
            );
        }
        Cue::IntroImpact { heavy } => {
            let s = if heavy { 1.1 } else { 0.85 };
            pool.spawn(
                Bus::Sfx,
                0.0,
                0.55,
                0.0,
                VoiceSpec::Tone {
                    wave: Wave::Sine,
                    freq_start: 92.0,
                    freq_end: 28.0,
                    glide_time: 0.25,
                    attack: 0.004,
                    hold: 0.06,
                    decay: 0.9 * s,
                    amp: 0.34,
                    cutoff: 320.0,
                    vibrato_hz: 0.0,
                    vibrato_depth: 0.0,
                },
            );
            pool.spawn(
                Bus::Sfx,
                0.0,
                0.50,
                0.0,
                VoiceSpec::Noise {
                    mode: FilterMode::Lowpass,
                    cutoff_start: 1100.0,
                    cutoff_end: 180.0,
                    q: 0.8,
                    attack: 0.01,
                    decay: 0.85 * s,
                    amp: 0.30,
                    bubbles: 0.0,
                },
            );
        }
        Cue::IntroCastaway => {
            pool.spawn(
                Bus::Sfx,
                0.0,
                0.50,
                0.0,
                VoiceSpec::Modal {
                    partials: [(587.33, 0.11, 0.9), (880.0, 0.05, 0.5), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                    strike_amp: 0.0,
                    strike_tau: 0.005,
                    strike_cutoff: 1000.0,
                    strike_q: 1.0,
                    attack: 0.02,
                    duration: 1.2,
                },
            );
        }
        Cue::VernierSpeak { mood } => {
            let notes: [f32; 2] = match mood {
                VernierMood::Neutral => [587.33, 739.99],
                VernierMood::Pleased => [659.25, 880.00],
                VernierMood::Concerned => [554.37, 493.88],
                VernierMood::Thinking => [587.33, 659.25],
            };
            for (i, &f) in notes.iter().enumerate() {
                let f = f * rng.range(0.99, 1.01);
                pool.spawn(
                    Bus::Sfx,
                    -0.35,
                    0.30,
                    i as f32 * 0.055,
                    VoiceSpec::Tone {
                        wave: Wave::Crystal,
                        freq_start: f * 0.97,
                        freq_end: f,
                        glide_time: 0.04,
                        attack: 0.006,
                        hold: 0.02,
                        decay: 0.13,
                        amp: 0.095,
                        cutoff: 2400.0,
                        vibrato_hz: 0.0,
                        vibrato_depth: 0.0,
                    },
                );
            }
        }
        Cue::VernierBeamPing => {
            pool.spawn(
                Bus::Sfx,
                -0.3,
                0.35,
                0.0,
                VoiceSpec::Tone {
                    wave: Wave::Sine,
                    freq_start: 880.0,
                    freq_end: 1174.66,
                    glide_time: 0.09,
                    attack: 0.008,
                    hold: 0.0,
                    decay: 0.16,
                    amp: 0.065,
                    cutoff: 2800.0,
                    vibrato_hz: 0.0,
                    vibrato_depth: 0.0,
                },
            );
        }
        Cue::VernierReply => {
            pool.spawn(
                Bus::Sfx,
                -0.35,
                0.32,
                0.0,
                VoiceSpec::Modal {
                    partials: [(659.25, 0.10, 0.25), (987.77, 0.05, 0.16), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                    strike_amp: 0.0,
                    strike_tau: 0.005,
                    strike_cutoff: 1000.0,
                    strike_q: 1.0,
                    attack: 0.005,
                    duration: 0.35,
                },
            );
        }
        Cue::PageFound => {
            for (i, f) in [440.0_f32, 587.33, 739.99].into_iter().enumerate() {
                pool.spawn(
                    Bus::Sfx,
                    -0.25,
                    0.40,
                    i as f32 * 0.06,
                    VoiceSpec::Modal {
                        partials: [(f, 0.12, 0.45), (f * 2.0, 0.04, 0.25), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                        strike_amp: 0.0,
                        strike_tau: 0.005,
                        strike_cutoff: 1000.0,
                        strike_q: 1.0,
                        attack: 0.006,
                        duration: 0.65,
                    },
                );
            }
        }
        Cue::QuizAnswer { right, completed_page } => {
            if right {
                let notes: &[f32] = if completed_page { &[554.37, 659.25, 880.0, 1174.66] } else { &[587.33, 739.99] };
                for (i, &f) in notes.iter().enumerate() {
                    pool.spawn(
                        Bus::Sfx,
                        -0.15,
                        0.32,
                        i as f32 * 0.055,
                        VoiceSpec::Modal {
                            partials: [(f, 0.11, 0.32), (f * 2.0, 0.04, 0.16), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                            strike_amp: 0.0,
                            strike_tau: 0.005,
                            strike_cutoff: 1000.0,
                            strike_q: 1.0,
                            attack: 0.004,
                            duration: 0.42,
                        },
                    );
                }
            } else {
                pool.spawn(
                    Bus::Sfx,
                    -0.15,
                    0.15,
                    0.0,
                    VoiceSpec::Tone {
                        wave: Wave::Warm,
                        freq_start: 240.0,
                        freq_end: 205.0,
                        glide_time: 0.08,
                        attack: 0.004,
                        hold: 0.0,
                        decay: 0.12,
                        amp: 0.12,
                        cutoff: 750.0,
                        vibrato_hz: 0.0,
                        vibrato_depth: 0.0,
                    },
                );
            }
        }
        Cue::UiToggle { open } => {
            let (f0, f1) = if open { (480.0, 620.0) } else { (540.0, 390.0) };
            pool.spawn(
                Bus::Sfx,
                -0.25,
                0.10,
                0.0,
                VoiceSpec::Tone {
                    wave: Wave::Sine,
                    freq_start: f0,
                    freq_end: f1,
                    glide_time: 0.035,
                    attack: 0.002,
                    hold: 0.0,
                    decay: 0.045,
                    amp: 0.08,
                    cutoff: 2400.0,
                    vibrato_hz: 0.0,
                    vibrato_depth: 0.0,
                },
            );
        }
        Cue::UiClick => {
            pool.spawn(
                Bus::Sfx,
                0.0,
                0.08,
                0.0,
                VoiceSpec::Modal {
                    partials: [(680.0, 0.07, 0.025), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0), (0.0, 0.0, 0.0)],
                    strike_amp: 0.04,
                    strike_tau: 0.002,
                    strike_cutoff: 2200.0,
                    strike_q: 1.5,
                    attack: 0.001,
                    duration: 0.04,
                },
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_cue_spawns_valid_voices() {
        let mut pool = VoicePool::default();
        let mut rng = Rng::new(123);
        let cues = [
            Cue::Footstep { surface: FootstepSurface::Grass, running: false, pan: 0.0 },
            Cue::Footstep { surface: FootstepSurface::Stone, running: true, pan: -0.3 },
            Cue::Footstep { surface: FootstepSurface::Water, running: false, pan: 0.2 },
            Cue::WaterPlunge { strength: 1.0, pan: 0.0 },
            Cue::StoneImpact { strength: 1.2, pitch: 0.9, pan: 0.4 },
            Cue::CarryPlace { small: false, stack_height: Some(5), pan: 0.0 },
            Cue::RulerPick { snapped: true, second: true },
            Cue::Verdict { pass: true },
            Cue::Verdict { pass: false },
            Cue::VernierSpeak { mood: VernierMood::Pleased },
            Cue::WakeConsoleLit { pan: 0.0 },
            Cue::NorthBeamOpen,
            Cue::SkiffHelmSettle,
        ];
        for cue in cues {
            spawn_cue(&mut pool, &mut rng, cue);
        }
        for _ in 0..8_000 {
            let mixed = pool.mix_frame(&mut rng);
            for v in [
                mixed.music_dry[0], mixed.music_dry[1], mixed.amb_dry[0], mixed.amb_dry[1], mixed.sfx_dry[0], mixed.sfx_dry[1], mixed.sfx_rev[0],
                mixed.sfx_rev[1],
            ] {
                assert!(v.is_finite());
            }
        }
    }
}
