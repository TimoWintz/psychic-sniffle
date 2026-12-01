//! Procedural generative music engine: warm ambient pads and crystalline chimes that follow
//! the intro cinematic, exploration along the ancient road, waking sequences, and the beam.

use super::synth::{Bus, FilterMode, INV_SAMPLE_RATE, Rng, Svf, VoicePool, VoiceSpec, Wave, pan_gains};
use std::f32::consts::TAU;

/// Which phase a waking sequence is currently in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WakeStagePhase {
    Glow,
    Run,
    Wake,
    Home,
}

/// Snapshot of game state sent to the music director.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MusicState {
    pub in_menu: bool,
    pub intro_clock: f32,
    pub intro_space: bool,
    pub intro_leaving: bool,
    pub stage: usize,
    pub wake: Option<(usize, WakeStagePhase, f32)>,
    pub beam_waking: Option<f32>,
    pub paused: bool,
    pub duck: bool,
}

/// Curated 4-note chord voicing (Hz) in a warm D Lydian / Major-9th palette.
#[derive(Clone, Copy)]
struct Chord {
    notes: [f32; 4],
    melody: [f32; 5],
}

// D2=73.42, E2=82.41, F#2=92.50, G2=98.00, A2=110.00, B2=123.47, C#3=138.59, D3=146.83,
// E3=164.81, F#3=185.00, G#3=207.65, A3=220.00, B3=246.94, C#4=277.18, D4=293.66, E4=329.63,
// F#4=369.99, G#4=415.30, A4=440.00, B4=493.88, C#5=554.37, D5=587.33, E5=659.25, F#5=739.99, A5=880.00
const CHORD_ORBIT: Chord = Chord { notes: [146.83, 220.00, 329.63, 369.99], melody: [587.33, 659.25, 739.99, 880.00, 554.37] };
const CHORD_ENTRY: Chord = Chord { notes: [123.47, 185.00, 293.66, 329.63], melody: [440.00, 493.88, 554.37, 659.25, 369.99] };
const CHORD_MAINLAND: Chord = Chord { notes: [98.00, 146.83, 246.94, 369.99], melody: [440.00, 587.33, 659.25, 493.88, 369.99] };
const CHORD_DMAJ9: Chord = Chord { notes: [73.42, 146.83, 220.00, 329.63], melody: [369.99, 440.00, 554.37, 587.33, 659.25] };
const CHORD_AADD9: Chord = Chord { notes: [110.00, 164.81, 246.94, 277.18], melody: [329.63, 440.00, 554.37, 659.25, 739.99] };
const CHORD_ELYDIAN: Chord = Chord { notes: [82.41, 164.81, 246.94, 415.30], melody: [493.88, 554.37, 659.25, 739.99, 880.00] };
const CHORD_BM9: Chord = Chord { notes: [123.47, 185.00, 277.18, 293.66], melody: [369.99, 440.00, 493.88, 587.33, 659.25] };
const CHORD_GMAJ7: Chord = Chord { notes: [98.00, 185.00, 246.94, 329.63], melody: [369.99, 440.00, 587.33, 659.25, 739.99] };

const EXPLORE_CHORDS: [Chord; 6] = [CHORD_DMAJ9, CHORD_BM9, CHORD_GMAJ7, CHORD_AADD9, CHORD_ELYDIAN, CHORD_DMAJ9];

/// Continuous warm 4-voice stereo pad + generative phrase scheduler.
pub struct MusicEngine {
    state: MusicState,
    pad_phase_a: [f32; 4],
    pad_phase_b: [f32; 4],
    pad_freqs: [f32; 4],
    pad_target: [f32; 4],
    pad_svf_l: Svf,
    pad_svf_r: Svf,
    pad_gain: f32,
    pad_target_gain: f32,
    pad_cutoff: f32,
    pad_target_cutoff: f32,
    duck_gain: f32,
    clock: f32,
    explore_step: usize,
    phrase_timer: f32,
    phrase_notes_left: u8,
    note_timer: f32,
    last_wake_phase: Option<(usize, WakeStagePhase)>,
    wake_arp_timer: f32,
    wake_arp_idx: usize,
    beam_arp_timer: f32,
    beam_arp_idx: usize,
}

impl Default for MusicEngine {
    fn default() -> Self {
        Self {
            state: MusicState::default(),
            pad_phase_a: [0.0, 0.25, 0.5, 0.75],
            pad_phase_b: [0.1, 0.35, 0.6, 0.85],
            pad_freqs: CHORD_ORBIT.notes,
            pad_target: CHORD_ORBIT.notes,
            pad_svf_l: Svf::default(),
            pad_svf_r: Svf::default(),
            pad_gain: 0.0,
            pad_target_gain: 0.22,
            pad_cutoff: 620.0,
            pad_target_cutoff: 620.0,
            duck_gain: 1.0,
            clock: 0.0,
            explore_step: 0,
            phrase_timer: 1.5,
            phrase_notes_left: 0,
            note_timer: 0.0,
            last_wake_phase: None,
            wake_arp_timer: 0.0,
            wake_arp_idx: 0,
            beam_arp_timer: 0.0,
            beam_arp_idx: 0,
        }
    }
}

impl MusicEngine {
    pub fn set_state(&mut self, next: MusicState) {
        self.state = next;
    }

    /// Update harmonic scheduler once per audio buffer (`dt` ~ 10.67 ms) and queue sparse plucks/chimes.
    pub fn step_scheduler(&mut self, dt: f32, pool: &mut VoicePool, rng: &mut Rng) {
        self.clock += dt;

        // Smooth ducking when paused, in menus, or when Vernier / simulation runs take focus.
        let want_duck = if self.state.paused {
            0.35
        } else if self.state.duck {
            0.62
        } else {
            1.0
        };
        self.duck_gain += (want_duck - self.duck_gain) * (dt * 3.0).min(1.0);

        if let Some((stage, phase, prog)) = self.state.wake {
            self.step_wake(dt, stage, phase, prog, pool, rng);
            return;
        }
        self.last_wake_phase = None;

        if let Some(t) = self.state.beam_waking {
            self.pad_target = CHORD_ELYDIAN.notes;
            self.pad_target_gain = 0.26;
            self.pad_target_cutoff = 920.0;
            self.beam_arp_timer -= dt;
            if self.beam_arp_timer <= 0.0 && t < 3.5 {
                let note = CHORD_ELYDIAN.melody[self.beam_arp_idx % CHORD_ELYDIAN.melody.len()];
                self.beam_arp_idx += 1;
                self.beam_arp_timer = 0.34;
                let pan = rng.range(-0.35, 0.35);
                spawn_chime(pool, rng, note, 0.14, 1.4, pan);
            }
            return;
        }
        self.beam_arp_idx = 0;

        if self.state.in_menu {
            self.step_intro_music(dt, pool, rng);
        } else {
            self.step_exploration_music(dt, pool, rng);
        }
    }

    fn step_intro_music(&mut self, dt: f32, pool: &mut VoicePool, rng: &mut Rng) {
        let t = self.state.intro_clock;
        if self.state.intro_leaving {
            self.pad_target = CHORD_DMAJ9.notes;
            self.pad_target_gain = 0.20;
            self.pad_target_cutoff = 720.0;
            return;
        }
        let (chord, gain, cutoff) = if t < 5.0 {
            (CHORD_ORBIT, 0.20, 620.0)
        } else if t < 13.0 {
            (CHORD_ENTRY, 0.24, 780.0)
        } else if t < 24.0 {
            (CHORD_MAINLAND, 0.25, 680.0)
        } else if t < 35.5 {
            (CHORD_DMAJ9, 0.24, 760.0)
        } else if t < 46.5 {
            (CHORD_AADD9, 0.22, 820.0)
        } else {
            // Smooth dip into the loop fade-out at 47..48s.
            (CHORD_ORBIT, 0.06, 480.0)
        };
        self.pad_target = chord.notes;
        self.pad_target_gain = gain;
        self.pad_target_cutoff = cutoff;

        self.note_timer -= dt;
        if self.note_timer <= 0.0 && t < 45.8 {
            self.note_timer = rng.range(1.9, 3.4);
            let idx = (rng.next_u64() as usize) % chord.melody.len();
            let note = chord.melody[idx];
            if !(12.5..=38.5).contains(&t) {
                let pan = rng.range(-0.45, 0.45);
                spawn_chime(pool, rng, note, 0.11, 2.2, pan);
            } else {
                let pan = rng.range(-0.35, 0.35);
                spawn_harp(pool, rng, note * 0.5, 0.15, 1.8, pan);
            }
        }
    }

    fn step_exploration_music(&mut self, dt: f32, pool: &mut VoicePool, rng: &mut Rng) {
        let stage = self.state.stage.min(5);
        // Music breathes in unhurried phrases with spacious gaps so wind & sea remain present.
        self.phrase_timer -= dt;
        if self.phrase_timer <= 0.0 {
            if self.phrase_notes_left == 0 {
                // Start a new contemplative phrase or enter a quiet breathing gap.
                if rng.unit() < 0.72 {
                    self.explore_step = (self.explore_step + 1) % EXPLORE_CHORDS.len();
                    self.phrase_notes_left = 3 + ((rng.next_u64() as u8) % 3);
                    self.note_timer = 0.2;
                    self.phrase_timer = 14.0;
                } else {
                    // Breathing silence: soft lingering pad fade.
                    self.phrase_timer = rng.range(8.0, 14.0);
                }
            } else {
                self.phrase_timer = rng.range(6.0, 11.0);
            }
        }

        let chord = EXPLORE_CHORDS[self.explore_step];
        self.pad_target = chord.notes;
        // Stage progression gently enriches warmth and harmonic brightness.
        let stage_factor = stage as f32 / 5.0;
        let breathing = if self.phrase_notes_left > 0 { 1.0 } else { 0.45 };
        self.pad_target_gain = (0.14 + 0.08 * stage_factor) * breathing;
        self.pad_target_cutoff = 500.0 + 360.0 * stage_factor;

        if self.phrase_notes_left > 0 {
            self.note_timer -= dt;
            if self.note_timer <= 0.0 {
                self.phrase_notes_left -= 1;
                self.note_timer = rng.range(1.6, 3.2);
                let idx = (rng.next_u64() as usize) % chord.melody.len();
                let mut freq = chord.melody[idx];
                // Earlier stages sit slightly lower and warmer; later stages open crystalline octaves.
                if stage < 2 && freq > 580.0 {
                    freq *= 0.5;
                }
                if stage >= 3 && rng.unit() < 0.4 {
                    let pan = rng.range(-0.4, 0.4);
                    spawn_chime(pool, rng, freq, 0.11, 2.0, pan);
                } else {
                    let pan = rng.range(-0.35, 0.35);
                    spawn_harp(pool, rng, freq, 0.14, 1.7, pan);
                }
            }
        }
    }

    fn step_wake(&mut self, dt: f32, stage: usize, phase: WakeStagePhase, progress: f32, pool: &mut VoicePool, rng: &mut Rng) {
        let entered = self.last_wake_phase != Some((stage, phase));
        self.last_wake_phase = Some((stage, phase));

        match phase {
            WakeStagePhase::Glow => {
                self.pad_target = CHORD_AADD9.notes;
                self.pad_target_gain = 0.24;
                self.pad_target_cutoff = 720.0 + 260.0 * progress;
            }
            WakeStagePhase::Run => {
                self.pad_target = CHORD_ELYDIAN.notes;
                self.pad_target_gain = 0.28;
                self.pad_target_cutoff = 850.0 + 450.0 * progress;
                self.wake_arp_timer -= dt;
                if self.wake_arp_timer <= 0.0 {
                    self.wake_arp_timer = 0.28;
                    let note = CHORD_ELYDIAN.melody[self.wake_arp_idx % CHORD_ELYDIAN.melody.len()];
                    self.wake_arp_idx += 1;
                    let pan = rng.range(-0.4, 0.4);
                    spawn_chime(pool, rng, note, 0.13, 1.5, pan);
                }
            }
            WakeStagePhase::Wake => {
                let chord = if stage >= 5 { CHORD_DMAJ9 } else { CHORD_GMAJ7 };
                self.pad_target = chord.notes;
                self.pad_target_gain = 0.34;
                self.pad_target_cutoff = 1280.0;
                if entered {
                    // Triumphant crystalline bloom on wake.
                    for (i, &note) in [chord.melody[0], chord.melody[2], chord.melody[4]].iter().enumerate() {
                        spawn_chime(pool, rng, note, 0.16, 2.4, (i as f32 - 1.0) * 0.35);
                    }
                }
            }
            WakeStagePhase::Home => {
                self.pad_target = CHORD_DMAJ9.notes;
                self.pad_target_gain = 0.20 * (1.0 - 0.3 * progress);
                self.pad_target_cutoff = 700.0;
            }
        }
    }

    /// Synthesize one stereo music pad sample and return `(left, right)`.
    #[inline]
    pub fn render_pad_sample(&mut self) -> (f32, f32) {
        let slew = 0.55 * INV_SAMPLE_RATE;
        for i in 0..4 {
            self.pad_freqs[i] += (self.pad_target[i] - self.pad_freqs[i]) * (1.2 * INV_SAMPLE_RATE);
        }
        self.pad_gain += (self.pad_target_gain - self.pad_gain) * slew;
        self.pad_cutoff += (self.pad_target_cutoff - self.pad_cutoff) * slew;

        // Subtle organic filter breathing.
        let lfo = (self.clock * 0.11 * TAU).sin() * 90.0;
        let cutoff = (self.pad_cutoff + lfo).clamp(180.0, 2400.0);

        let mut left = 0.0_f32;
        let mut right = 0.0_f32;
        const PANS: [f32; 4] = [-0.15, 0.20, -0.45, 0.48];
        for (i, &pan) in PANS.iter().enumerate() {
            let f = self.pad_freqs[i];
            self.pad_phase_a[i] = (self.pad_phase_a[i] + f * INV_SAMPLE_RATE).fract();
            self.pad_phase_b[i] = (self.pad_phase_b[i] + f * 1.0022 * INV_SAMPLE_RATE).fract();
            let s = Wave::Warm.sample(self.pad_phase_a[i]) * 0.52 + Wave::Sine.sample(self.pad_phase_b[i]) * 0.48;
            let (gl, gr) = pan_gains(pan);
            left += s * gl;
            right += s * gr;
        }
        let scale = 0.22 * self.pad_gain * self.duck_gain;
        let fl = self.pad_svf_l.process(left * scale, cutoff, 0.72, FilterMode::Lowpass);
        let fr = self.pad_svf_r.process(right * scale, cutoff, 0.72, FilterMode::Lowpass);
        (fl, fr)
    }

    pub fn duck_gain(&self) -> f32 {
        self.duck_gain
    }
}

fn spawn_harp(pool: &mut VoicePool, rng: &mut Rng, freq: f32, amp: f32, duration: f32, pan: f32) {
    let f = freq * rng.range(0.998, 1.002);
    pool.spawn(
        Bus::Music,
        pan,
        0.52,
        0.0,
        VoiceSpec::Modal {
            partials: [(f, amp, duration * 0.55), (f * 2.0, amp * 0.24, duration * 0.28), (f * 3.0, amp * 0.07, duration * 0.14), (0.0, 0.0, 0.0)],
            strike_amp: amp * 0.08,
            strike_tau: 0.008,
            strike_cutoff: f * 2.2,
            strike_q: 1.4,
            attack: 0.012,
            duration,
        },
    );
}

fn spawn_chime(pool: &mut VoicePool, rng: &mut Rng, freq: f32, amp: f32, duration: f32, pan: f32) {
    let f = freq * rng.range(0.9985, 1.0015);
    pool.spawn(
        Bus::Music,
        pan,
        0.65,
        0.0,
        VoiceSpec::Modal {
            partials: [(f, amp, duration * 0.65), (f * 2.0, amp * 0.22, duration * 0.45), (f * 2.996, amp * 0.09, duration * 0.25), (0.0, 0.0, 0.0)],
            strike_amp: 0.0,
            strike_tau: 0.005,
            strike_cutoff: 1000.0,
            strike_q: 1.0,
            attack: 0.018,
            duration,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn music_engine_renders_smoothly_across_modes() {
        let mut music = MusicEngine::default();
        let mut pool = VoicePool::default();
        let mut rng = Rng::new(7);
        for step in 0..400 {
            let t = step as f32 * 0.1;
            music.set_state(MusicState {
                in_menu: step < 120,
                intro_clock: t % 48.0,
                stage: (step / 60).min(5),
                wake: (step > 200 && step < 260).then(|| (2, WakeStagePhase::Run, (step - 200) as f32 / 60.0)),
                ..MusicState::default()
            });
            music.step_scheduler(0.01, &mut pool, &mut rng);
            let (l, r) = music.render_pad_sample();
            assert!(l.is_finite() && r.is_finite() && l.abs() < 1.0 && r.abs() < 1.0);
        }
    }
}
