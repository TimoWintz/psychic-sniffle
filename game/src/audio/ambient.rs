//! Continuous real-time stereo ambient beds: island wind, ocean surf, awake quartz shimmer,
//! orbital/re-entry atmosphere, rolling cart wheels, falling air rush, and stone shutter grind.

use super::synth::{FilterMode, INV_SAMPLE_RATE, PinkNoise, Rng, Svf, pan_gains};
use std::f32::consts::TAU;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AmbientTarget {
    pub wind_level: f32,
    pub surf_level: f32,
    pub surf_pan: f32,
    pub quartz_hum: f32,
    pub quartz_pan: f32,
    pub space_hum: f32,
    pub reentry_roar: f32,
    pub cart_speed: f32,
    pub cart_pan: f32,
    pub fall_speed: f32,
    pub fall_pan: f32,
    pub shutter_grind: f32,
    pub shutter_pan: f32,
    pub paused: bool,
}

pub struct AmbientEngine {
    target: AmbientTarget,
    cur: AmbientTarget,
    clock: f32,
    pink_l: PinkNoise,
    pink_r: PinkNoise,
    pink_surf: PinkNoise,
    pink_mech: PinkNoise,
    wind_svf_l: Svf,
    wind_svf_r: Svf,
    surf_low_svf: Svf,
    surf_foam_svf: Svf,
    reentry_svf: Svf,
    cart_svf: Svf,
    fall_svf: Svf,
    shutter_svf: Svf,
    hum_phase: [f32; 3],
    space_phase: [f32; 2],
    cart_phase: f32,
}

impl Default for AmbientEngine {
    fn default() -> Self {
        Self {
            target: AmbientTarget::default(),
            cur: AmbientTarget::default(),
            clock: 0.0,
            pink_l: PinkNoise::default(),
            pink_r: PinkNoise::default(),
            pink_surf: PinkNoise::default(),
            pink_mech: PinkNoise::default(),
            wind_svf_l: Svf::default(),
            wind_svf_r: Svf::default(),
            surf_low_svf: Svf::default(),
            surf_foam_svf: Svf::default(),
            reentry_svf: Svf::default(),
            cart_svf: Svf::default(),
            fall_svf: Svf::default(),
            shutter_svf: Svf::default(),
            hum_phase: [0.0; 3],
            space_phase: [0.0; 2],
            cart_phase: 0.0,
        }
    }
}

impl AmbientEngine {
    pub fn set_target(&mut self, target: AmbientTarget) {
        self.target = target;
    }

    #[inline]
    pub fn render_sample(&mut self, rng: &mut Rng) -> (f32, f32) {
        self.clock += INV_SAMPLE_RATE;
        let k = 6.0 * INV_SAMPLE_RATE;
        let fast = 18.0 * INV_SAMPLE_RATE;
        let t = &self.target;
        let c = &mut self.cur;
        c.wind_level += (t.wind_level - c.wind_level) * k;
        c.surf_level += (t.surf_level - c.surf_level) * k;
        c.surf_pan += (t.surf_pan - c.surf_pan) * k;
        c.quartz_hum += (t.quartz_hum - c.quartz_hum) * k;
        c.quartz_pan += (t.quartz_pan - c.quartz_pan) * k;
        c.space_hum += (t.space_hum - c.space_hum) * k;
        c.reentry_roar += (t.reentry_roar - c.reentry_roar) * fast;
        c.cart_speed += (t.cart_speed - c.cart_speed) * fast;
        c.cart_pan += (t.cart_pan - c.cart_pan) * fast;
        c.fall_speed += (t.fall_speed - c.fall_speed) * fast;
        c.fall_pan += (t.fall_pan - c.fall_pan) * fast;
        c.shutter_grind += (t.shutter_grind - c.shutter_grind) * fast;
        c.shutter_pan += (t.shutter_pan - c.shutter_pan) * fast;

        let mut left = 0.0_f32;
        let mut right = 0.0_f32;

        // 1. Island wind: gentle stereo filtered breeze modulated by slow dual non-harmonic gusts.
        if c.wind_level > 0.002 {
            let gust = 0.65 + 0.25 * (self.clock * 0.14 * TAU).sin() + 0.15 * (self.clock * 0.23 * TAU + 1.1).sin();
            let cutoff_l = 280.0 + 380.0 * gust * c.wind_level;
            let cutoff_r = 295.0 + 360.0 * (1.2 - gust * 0.3) * c.wind_level;
            let nl = self.pink_l.next(rng);
            let nr = self.pink_r.next(rng);
            let wl = self.wind_svf_l.process(nl, cutoff_l, 0.9, FilterMode::Bandpass);
            let wr = self.wind_svf_r.process(nr, cutoff_r, 0.9, FilterMode::Bandpass);
            let gain = 0.24 * c.wind_level * gust;
            left += wl * gain;
            right += wr * gain;
        }

        // 2. Sea & surf: slow wave swells + higher foam hiss panned toward nearest coast.
        if c.surf_level > 0.002 {
            let swell_a = 0.5 + 0.5 * (self.clock * 0.11 * TAU).sin();
            let swell_b = 0.5 + 0.5 * (self.clock * 0.073 * TAU + 1.8).sin();
            let wave = (swell_a * 0.65 + swell_b * 0.35).powf(1.4);
            let n = self.pink_surf.next(rng);
            let low_wash = self.surf_low_svf.process(n, 210.0 + 180.0 * wave, 0.65, FilterMode::Lowpass);
            let foam = self.surf_foam_svf.process(n, 950.0 + 1650.0 * wave, 0.85, FilterMode::Bandpass);
            let mono = (low_wash * 0.65 + foam * (0.14 + 0.26 * wave)) * c.surf_level * 0.42;
            let (gl, gr) = pan_gains(c.surf_pan);
            // Keep surf partially centered so it feels enveloping, with directional bias.
            left += mono * (0.45 + 0.55 * gl);
            right += mono * (0.45 + 0.55 * gr);
        }

        // 3. Awake ancient quartz hum (110 Hz + 220 Hz + 330 Hz warm crystalline resonance).
        if c.quartz_hum > 0.002 {
            const FREQS: [f32; 3] = [110.0, 220.0, 329.63];
            const AMPS: [f32; 3] = [0.55, 0.30, 0.15];
            let shimmer = 0.88 + 0.12 * (self.clock * 0.8 * TAU).sin();
            let mut mono = 0.0_f32;
            for i in 0..3 {
                self.hum_phase[i] = (self.hum_phase[i] + FREQS[i] * INV_SAMPLE_RATE).fract();
                mono += (self.hum_phase[i] * TAU).sin() * AMPS[i];
            }
            let (gl, gr) = pan_gains(c.quartz_pan);
            let g = mono * 0.065 * c.quartz_hum * shimmer;
            left += g * gl;
            right += g * gr;
        }

        // 4. Orbital space hum & atmospheric re-entry fire roar (intro).
        if c.space_hum > 0.002 {
            self.space_phase[0] = (self.space_phase[0] + 55.0 * INV_SAMPLE_RATE).fract();
            self.space_phase[1] = (self.space_phase[1] + 82.41 * INV_SAMPLE_RATE).fract();
            let sub = (self.space_phase[0] * TAU).sin() * 0.65 + (self.space_phase[1] * TAU).sin() * 0.35;
            let g = sub * 0.075 * c.space_hum;
            left += g;
            right += g;
        }
        if c.reentry_roar > 0.002 {
            let n = self.pink_mech.next(rng);
            let r = self.reentry_svf.process(n, 240.0 + 700.0 * c.reentry_roar, 0.8, FilterMode::Lowpass);
            let g = r * 0.30 * c.reentry_roar;
            left += g;
            right += g;
        }

        // Pause attenuates world-motion loops cleanly.
        let active_scale = if self.target.paused { 0.0 } else { 1.0 };

        // 5. Rolling cart wheels in stone groove.
        if c.cart_speed > 0.05 && active_scale > 0.0 {
            let norm = (c.cart_speed / 8.0).clamp(0.0, 1.2);
            self.cart_phase = (self.cart_phase + (16.0 + 36.0 * norm) * INV_SAMPLE_RATE).fract();
            let wheel_pulse = 0.72 + 0.28 * (self.cart_phase * TAU).sin();
            let n = self.pink_mech.next(rng);
            let rumble = self.cart_svf.process(n, 140.0 + 280.0 * norm, 1.3, FilterMode::Bandpass);
            let (gl, gr) = pan_gains(c.cart_pan);
            let g = rumble * 0.28 * norm.sqrt() * wheel_pulse * active_scale;
            left += g * gl;
            right += g * gr;
        }

        // 6. Falling stone / launched projectile air rush.
        if c.fall_speed > 1.5 && active_scale > 0.0 {
            let norm = ((c.fall_speed - 1.5) / 26.0).clamp(0.0, 1.0);
            let n = self.pink_surf.next(rng);
            let air = self.fall_svf.process(n, 320.0 + 1150.0 * norm, 1.4, FilterMode::Bandpass);
            let (gl, gr) = pan_gains(c.fall_pan);
            let g = air * 0.20 * norm * active_scale;
            left += g * gl;
            right += g * gr;
        }

        // 7. Stone shutter sliding grind.
        if c.shutter_grind > 0.01 && active_scale > 0.0 {
            let n = self.pink_mech.next(rng);
            let stone = self.shutter_svf.process(n, 310.0, 1.9, FilterMode::Bandpass);
            let (gl, gr) = pan_gains(c.shutter_pan);
            let g = stone * 0.26 * c.shutter_grind * active_scale;
            left += g * gl;
            right += g * gr;
        }

        (left, right)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ambient_produces_bounded_stereo_output() {
        let mut amb = AmbientEngine::default();
        let mut rng = Rng::new(99);
        amb.set_target(AmbientTarget { wind_level: 0.7, surf_level: 0.8, surf_pan: -0.4, quartz_hum: 0.5, ..AmbientTarget::default() });
        let mut peak = 0.0_f32;
        for _ in 0..16_000 {
            let (l, r) = amb.render_sample(&mut rng);
            assert!(l.is_finite() && r.is_finite());
            peak = peak.max(l.abs()).max(r.abs());
        }
        assert!(peak > 0.01 && peak < 0.9, "unexpected ambient peak: {peak}");
    }
}
