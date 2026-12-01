//! Core stereo DSP primitives: oscillators, state-variable filters, modal resonators,
//! polyphonic voice mixer, spatial panning, and a warm FDN stereo reverb bus.

use bevy::prelude::Vec3;
use std::f32::consts::TAU;

pub const SAMPLE_RATE: f32 = 48_000.0;
pub const INV_SAMPLE_RATE: f32 = 1.0 / SAMPLE_RATE;

/// Which gain bus a voice is routed through.
#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bus {
    Music,
    Ambience,
    Sfx,
}

/// Fast deterministic PRNG (xorshift64*) for organic audio textures and micro-variations.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed })
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform float in `[0.0, 1.0)`.
    #[inline]
    pub fn unit(&mut self) -> f32 {
        (self.next_u64() >> 40) as f32 / (1u64 << 24) as f32
    }

    /// Uniform float in `[-1.0, 1.0)`.
    #[inline]
    pub fn bipolar(&mut self) -> f32 {
        self.unit() * 2.0 - 1.0
    }

    /// Uniform float in `[lo, hi)`.
    #[inline]
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }
}

/// Pink-ish noise generator using Paul Kellet's 3-pole approximation (warm, natural wind/water).
#[derive(Clone, Debug, Default)]
pub struct PinkNoise {
    b0: f32,
    b1: f32,
    b2: f32,
}

impl PinkNoise {
    #[inline]
    pub fn next(&mut self, rng: &mut Rng) -> f32 {
        let white = rng.bipolar();
        self.b0 = 0.99765 * self.b0 + white * 0.0990460;
        self.b1 = 0.96300 * self.b1 + white * 0.2965164;
        self.b2 = 0.57000 * self.b2 + white * 1.0526913;
        (self.b0 + self.b1 + self.b2 + white * 0.1848) * 0.22
    }
}

/// Zero-delay-feedback / TPT State-Variable Filter (cleanly tracks fast cutoff sweeps without ringing).
#[derive(Clone, Copy, Debug, Default)]
pub struct Svf {
    ic1eq: f32,
    ic2eq: f32,
}

#[allow(dead_code)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FilterMode {
    Lowpass,
    Bandpass,
    Highpass,
}

impl Svf {
    #[inline]
    pub fn process(&mut self, input: f32, cutoff_hz: f32, q: f32, mode: FilterMode) -> f32 {
        let fc = cutoff_hz.clamp(18.0, 19_500.0);
        let g = (std::f32::consts::PI * fc * INV_SAMPLE_RATE).tan();
        let k = 1.0 / q.max(0.5);
        let a1 = 1.0 / (1.0 + g * (g + k));
        let a2 = g * a1;
        let a3 = g * a2;
        let v3 = input - self.ic2eq;
        let v1 = a1 * self.ic1eq + a2 * v3;
        let v2 = self.ic2eq + a2 * self.ic1eq + a3 * v3;
        self.ic1eq = 2.0 * v1 - self.ic1eq;
        self.ic2eq = 2.0 * v2 - self.ic2eq;
        match mode {
            FilterMode::Lowpass => v2,
            FilterMode::Bandpass => v1,
            FilterMode::Highpass => input - k * v1 - v2,
        }
    }
}

/// Simple 1-pole DC blocker.
#[derive(Clone, Copy, Debug, Default)]
pub struct DcBlocker {
    x_prev: f32,
    y_prev: f32,
}

impl DcBlocker {
    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let y = x - self.x_prev + 0.9975 * self.y_prev;
        self.x_prev = x;
        self.y_prev = y;
        y
    }
}

/// 4-channel Feedback Delay Network stereo reverb with high-frequency damping.
/// Gives stone impacts, ocean cliffs, and quartz chimes a warm open-air sense of place.
pub struct ReverbBus {
    lines: [Vec<f32>; 4],
    pos: [usize; 4],
    damp: [f32; 4],
}

impl Default for ReverbBus {
    fn default() -> Self {
        // Mutually prime lengths (~27ms, ~36ms, ~47ms, ~61ms at 48kHz).
        const LENS: [usize; 4] = [1307, 1733, 2269, 2927];
        Self { lines: LENS.map(|n| vec![0.0; n]), pos: [0; 4], damp: [0.0; 4] }
    }
}

impl ReverbBus {
    #[inline]
    pub fn process(&mut self, in_l: f32, in_r: f32) -> (f32, f32) {
        for ((line, &pos), damp) in self.lines.iter_mut().zip(self.pos.iter()).zip(self.damp.iter_mut()) {
            let s = line[pos];
            // Gentle one-pole high-frequency air absorption inside the feedback loop.
            *damp += (s - *damp) * 0.42;
        }
        let r = self.damp;
        // Orthogonal 4x4 Hadamard matrix * 0.5, scaled by decay ~0.82 (~1.6s natural tail).
        const G: f32 = 0.5 * 0.80;
        let h0 = (r[0] + r[1] + r[2] + r[3]) * G;
        let h1 = (r[0] - r[1] + r[2] - r[3]) * G;
        let h2 = (r[0] + r[1] - r[2] - r[3]) * G;
        let h3 = (r[0] - r[1] - r[2] + r[3]) * G;

        let feed = [in_l + h0, in_r + h1, in_l * 0.7 + in_r * 0.3 + h2, in_l * 0.3 + in_r * 0.7 + h3];
        for ((line, pos), &f) in self.lines.iter_mut().zip(self.pos.iter_mut()).zip(&feed) {
            line[*pos] = f;
            let next = *pos + 1;
            *pos = if next >= line.len() { 0 } else { next };
        }
        let wet_l = (r[0] + r[2] - r[1] * 0.3) * 0.38;
        let wet_r = (r[1] + r[3] - r[0] * 0.3) * 0.38;
        (wet_l, wet_r)
    }
}

/// Smooth soft limiter to prevent harsh digital clipping while keeping dynamics intact.
#[inline]
pub fn soft_clip(x: f32) -> f32 {
    // The approximation peaks at exactly 1.0 at |x| = 3 and folds back beyond it.
    let x = x.clamp(-3.0, 3.0);
    // Padé-style fast tanh approximation, exact near 0.
    let x2 = x * x;
    x * (27.0 + x2) / (27.0 + 9.0 * x2)
}

/// Compute equal-power stereo pan `(-1.0 ..= 1.0)` and `(gain_l, gain_r)`.
#[inline]
pub fn pan_gains(pan: f32) -> (f32, f32) {
    let angle = (pan.clamp(-1.0, 1.0) + 1.0) * std::f32::consts::FRAC_PI_4;
    (angle.cos(), angle.sin())
}

/// Compute `(distance_gain, pan)` for a 3D world point relative to the listener/camera.
pub fn spatial_attenuation(listener_pos: Vec3, listener_right: Vec3, source_pos: Vec3, ref_dist: f32, max_dist: f32) -> (f32, f32) {
    let delta = source_pos - listener_pos;
    let dist = delta.length();
    if dist >= max_dist {
        return (0.0, 0.0);
    }
    let rolloff = ref_dist / (ref_dist + (dist - ref_dist).max(0.0));
    let fade = 1.0 - ((dist - ref_dist).max(0.0) / (max_dist - ref_dist).max(0.1)).powi(2);
    let gain = (rolloff * fade.max(0.0)).clamp(0.0, 1.0);
    let pan = if dist > 0.25 { (delta / dist).dot(listener_right.normalize_or(Vec3::X)).clamp(-0.92, 0.92) } else { 0.0 };
    (gain, pan)
}

/// Waveform family for pitched tone voices.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wave {
    Sine,
    /// Warm acoustic/felt-piano-like waveform (fundamental + soft 2nd & 3rd harmonics).
    Warm,
    /// Crystalline glass/quartz overtone pair.
    Crystal,
}

impl Wave {
    #[inline]
    pub fn sample(self, phase: f32) -> f32 {
        let x = phase * TAU;
        match self {
            Wave::Sine => x.sin(),
            Wave::Warm => x.sin() * 0.78 + (2.0 * x).sin() * 0.18 + (3.0 * x).sin() * 0.06,
            Wave::Crystal => x.sin() * 0.74 + (2.0 * x).sin() * 0.16 + (3.0 * x).sin() * 0.10,
        }
    }
}

/// Sound recipe queued into the polyphonic voice pool.
#[derive(Clone, Debug)]
pub enum VoiceSpec {
    /// Multi-partial damped resonator (stone clacks, quartz bells, footsteps, wooden/kalimba plucks).
    Modal {
        partials: [(f32, f32, f32); 4], // (freq_hz, amplitude, decay_tau_s)
        strike_amp: f32,
        strike_tau: f32,
        strike_cutoff: f32,
        strike_q: f32,
        attack: f32,
        duration: f32,
    },
    /// Smooth oscillator voice with envelope and optional pitch glide (Vernier chirps, pads, alerts).
    Tone {
        wave: Wave,
        freq_start: f32,
        freq_end: f32,
        glide_time: f32,
        attack: f32,
        hold: f32,
        decay: f32,
        amp: f32,
        cutoff: f32,
        vibrato_hz: f32,
        vibrato_depth: f32,
    },
    /// Swept filtered noise burst (water splash, wind whoosh, stone scrape, air puff).
    Noise {
        mode: FilterMode,
        cutoff_start: f32,
        cutoff_end: f32,
        q: f32,
        attack: f32,
        decay: f32,
        amp: f32,
        /// Optional bubbling droplets (0.0 = none, 1.0 = full water splash bubbles).
        bubbles: f32,
    },
}

#[derive(Clone)]
struct Voice {
    active: bool,
    bus: Bus,
    delay_samples: usize,
    age: f32,
    pan: f32,
    reverb: f32,
    phase: [f32; 4],
    svf: Svf,
    pink: PinkNoise,
    bubble_phase: f32,
    bubble_freq: f32,
    bubble_env: f32,
    level_est: f32,
    /// Distance gain the voice was spawned with.
    gain: f32,
    spec: VoiceSpec,
}

impl Default for Voice {
    fn default() -> Self {
        Self {
            active: false,
            bus: Bus::Sfx,
            delay_samples: 0,
            age: 0.0,
            pan: 0.0,
            reverb: 0.2,
            phase: [0.0; 4],
            svf: Svf::default(),
            pink: PinkNoise::default(),
            bubble_phase: 0.0,
            bubble_freq: 600.0,
            bubble_env: 0.0,
            level_est: 0.0,
            gain: 1.0,
            spec: VoiceSpec::Tone {
                wave: Wave::Sine,
                freq_start: 440.0,
                freq_end: 440.0,
                glide_time: 0.01,
                attack: 0.01,
                hold: 0.0,
                decay: 0.1,
                amp: 0.0,
                cutoff: 8000.0,
                vibrato_hz: 0.0,
                vibrato_depth: 0.0,
            },
        }
    }
}

impl Voice {
    #[inline]
    fn sample(&mut self, rng: &mut Rng) -> (f32, f32) {
        if self.delay_samples > 0 {
            self.delay_samples -= 1;
            return (0.0, 0.0);
        }
        let t = self.age;
        self.age += INV_SAMPLE_RATE;
        let mono = match &self.spec {
            VoiceSpec::Modal { partials, strike_amp, strike_tau, strike_cutoff, strike_q, attack, duration } => {
                if t >= *duration {
                    self.active = false;
                    return (0.0, 0.0);
                }
                let att = if *attack > 0.0 { (t / *attack).min(1.0) } else { 1.0 };
                let tail_fade = if t > *duration - 0.025 { ((*duration - t) / 0.025).max(0.0) } else { 1.0 };
                let mut sum = 0.0_f32;
                for (i, &(freq, amp, tau)) in partials.iter().enumerate() {
                    if amp <= 0.0 || freq <= 0.0 {
                        continue;
                    }
                    self.phase[i] = (self.phase[i] + freq * INV_SAMPLE_RATE).fract();
                    let env = (-t / tau.max(0.002)).exp();
                    sum += (self.phase[i] * TAU).sin() * amp * env;
                }
                if *strike_amp > 0.0 && t < *strike_tau * 6.0 {
                    let n = self.pink.next(rng);
                    let f = self.svf.process(n, *strike_cutoff, *strike_q, FilterMode::Bandpass);
                    sum += f * *strike_amp * (-t / strike_tau.max(0.001)).exp();
                }
                sum * att * tail_fade
            }
            VoiceSpec::Tone { wave, freq_start, freq_end, glide_time, attack, hold, decay, amp, cutoff, vibrato_hz, vibrato_depth } => {
                let total = *attack + *hold + *decay;
                if t >= total {
                    self.active = false;
                    return (0.0, 0.0);
                }
                let env = if t < *attack {
                    t / attack.max(1e-4)
                } else if t < *attack + *hold {
                    1.0
                } else {
                    let dt = t - *attack - *hold;
                    (-4.6 * dt / decay.max(0.01)).exp() * (1.0 - (dt / decay.max(0.01)).powi(4)).max(0.0)
                };
                let g = (t / glide_time.max(1e-4)).clamp(0.0, 1.0);
                let g = g * g * (3.0 - 2.0 * g);
                let base_freq = freq_start + (freq_end - freq_start) * g;
                let vib = if *vibrato_hz > 0.0 { 1.0 + *vibrato_depth * (t * *vibrato_hz * TAU).sin() } else { 1.0 };
                let freq = (base_freq * vib).clamp(20.0, 18_000.0);
                self.phase[0] = (self.phase[0] + freq * INV_SAMPLE_RATE).fract();
                let raw = wave.sample(self.phase[0]) * *amp * env;
                self.svf.process(raw, *cutoff, 0.7, FilterMode::Lowpass)
            }
            VoiceSpec::Noise { mode, cutoff_start, cutoff_end, q, attack, decay, amp, bubbles } => {
                let total = *attack + *decay;
                if t >= total {
                    self.active = false;
                    return (0.0, 0.0);
                }
                let env = if t < *attack { t / attack.max(1e-4) } else { (-3.8 * (t - *attack) / decay.max(0.01)).exp() };
                let u = (t / total).clamp(0.0, 1.0);
                let cutoff = cutoff_start + (cutoff_end - cutoff_start) * u;
                let noise = self.pink.next(rng);
                let mut sig = self.svf.process(noise, cutoff, *q, *mode) * *amp * env;
                if *bubbles > 0.0 {
                    // Stochastic water droplet chirps rising in frequency.
                    if self.bubble_env < 0.01 && rng.unit() < 0.0022 * *bubbles * (1.0 - u * 0.5) {
                        self.bubble_env = rng.range(0.4, 1.0);
                        self.bubble_freq = rng.range(360.0, 1150.0);
                        self.bubble_phase = 0.0;
                    }
                    if self.bubble_env > 0.005 {
                        self.bubble_freq *= 1.0 + 3.2 * INV_SAMPLE_RATE;
                        self.bubble_phase = (self.bubble_phase + self.bubble_freq * INV_SAMPLE_RATE).fract();
                        sig += (self.bubble_phase * TAU).sin() * self.bubble_env * *amp * 0.35 * *bubbles;
                        self.bubble_env *= (-48.0 * INV_SAMPLE_RATE).exp();
                    }
                }
                sig
            }
        };
        let mono = mono * self.gain;
        self.level_est = self.level_est * 0.999 + mono.abs() * 0.001;
        let (gl, gr) = pan_gains(self.pan);
        (mono * gl, mono * gr)
    }
}

/// Polyphonic voice pool (steals quietest voice when full).
pub struct VoicePool {
    voices: Vec<Voice>,
    /// Gain given to voices spawned from now on (a cue's distance from the listener).
    pub gain: f32,
}

impl Default for VoicePool {
    fn default() -> Self {
        Self { voices: vec![Voice::default(); 56], gain: 1.0 }
    }
}

/// Mixed audio buses for one sample frame: dry stereo per bus plus reverb send stereo per bus.
#[derive(Default)]
pub struct MixedFrame {
    pub music_dry: [f32; 2],
    pub music_rev: [f32; 2],
    pub amb_dry: [f32; 2],
    pub amb_rev: [f32; 2],
    pub sfx_dry: [f32; 2],
    pub sfx_rev: [f32; 2],
}

impl VoicePool {
    pub fn spawn(&mut self, bus: Bus, pan: f32, reverb: f32, delay_seconds: f32, spec: VoiceSpec) {
        let slot = if let Some(idx) = self.voices.iter().position(|v| !v.active) {
            idx
        } else {
            // Steal the quietest non-music voice first, or quietest overall.
            self.voices
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| {
                    let wa = a.level_est + if a.bus == Bus::Music { 0.5 } else { 0.0 };
                    let wb = b.level_est + if b.bus == Bus::Music { 0.5 } else { 0.0 };
                    wa.total_cmp(&wb)
                })
                .map_or(0, |(i, _)| i)
        };
        self.voices[slot] = Voice {
            active: true,
            bus,
            delay_samples: (delay_seconds.max(0.0) * SAMPLE_RATE) as usize,
            age: 0.0,
            pan: pan.clamp(-1.0, 1.0),
            reverb: reverb.clamp(0.0, 1.0),
            phase: [0.0; 4],
            svf: Svf::default(),
            pink: PinkNoise::default(),
            bubble_phase: 0.0,
            bubble_freq: 600.0,
            bubble_env: 0.0,
            level_est: 0.25 * self.gain,
            gain: self.gain,
            spec,
        };
    }

    pub fn clear_bus(&mut self, bus: Bus) {
        for v in &mut self.voices {
            if v.active && v.bus == bus {
                v.active = false;
            }
        }
    }

    /// Mix all active voices into dry and reverb-send stereo pairs per bus.
    #[inline]
    pub fn mix_frame(&mut self, rng: &mut Rng) -> MixedFrame {
        let mut out = MixedFrame::default();
        for v in &mut self.voices {
            if !v.active {
                continue;
            }
            let (l, r) = v.sample(rng);
            let rev = v.reverb;
            match v.bus {
                Bus::Music => {
                    out.music_dry[0] += l;
                    out.music_dry[1] += r;
                    out.music_rev[0] += l * rev;
                    out.music_rev[1] += r * rev;
                }
                Bus::Ambience => {
                    out.amb_dry[0] += l;
                    out.amb_dry[1] += r;
                    out.amb_rev[0] += l * rev;
                    out.amb_rev[1] += r * rev;
                }
                Bus::Sfx => {
                    out.sfx_dry[0] += l;
                    out.sfx_dry[1] += r;
                    out.sfx_rev[0] += l * rev;
                    out.sfx_rev[1] += r * rev;
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverb_and_voices_stay_finite_and_bounded() {
        let mut pool = VoicePool::default();
        let mut rng = Rng::new(42);
        let mut reverb = ReverbBus::default();
        pool.spawn(
            Bus::Sfx,
            0.2,
            0.5,
            0.0,
            VoiceSpec::Modal {
                partials: [(440.0, 0.3, 0.4), (880.0, 0.15, 0.2), (1320.0, 0.08, 0.1), (0.0, 0.0, 0.0)],
                strike_amp: 0.2,
                strike_tau: 0.01,
                strike_cutoff: 1200.0,
                strike_q: 1.5,
                attack: 0.002,
                duration: 0.6,
            },
        );
        let mut peak = 0.0_f32;
        for _ in 0..24_000 {
            let mixed = pool.mix_frame(&mut rng);
            let (wl, wr) = reverb.process(mixed.sfx_rev[0], mixed.sfx_rev[1]);
            let l = soft_clip(mixed.sfx_dry[0] + wl);
            let r = soft_clip(mixed.sfx_dry[1] + wr);
            assert!(l.is_finite() && r.is_finite());
            peak = peak.max(l.abs()).max(r.abs());
        }
        assert!(peak > 0.05 && peak < 1.0, "unexpected peak: {peak}");
    }
}
