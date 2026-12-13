use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

pub const EQ_FREQUENCIES: [f32; 10] = [
    32.0, 64.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0,
];

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EqConfig {
    pub enabled: bool,
    pub preset: String,
    pub preamp_db: f32,
    pub bass_boost_db: f32,
    pub bands_db: [f32; 10],
    pub normalize_volume: bool,
    pub playback_speed: f32,
    pub crossfade_ms: u32,
    pub balance: f32,
    pub mono: bool,
}

impl Default for EqConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            preset: "Flat".to_string(),
            preamp_db: 0.0,
            bass_boost_db: 0.0,
            bands_db: [0.0; 10],
            normalize_volume: false,
            playback_speed: 1.0,
            crossfade_ms: 0,
            balance: 0.0,
            mono: false,
        }
    }
}

pub fn preset_bands(name: &str) -> [f32; 10] {
    match name {
        "Bass Boost" => [6.0, 5.0, 4.0, 2.0, 0.5, 0.0, 0.0, 0.5, 1.0, 1.0],
        "Vocal" => [-2.0, -1.5, -1.0, 1.0, 3.5, 4.5, 4.0, 2.5, 1.0, 0.0],
        "Electronic" => [4.5, 3.5, 1.5, 0.0, -1.5, 1.0, 2.0, 3.5, 4.5, 5.0],
        "Acoustic" => [2.5, 2.0, 1.0, 0.5, 1.5, 2.0, 2.5, 3.0, 2.5, 1.5],
        "Late Night" => [3.0, 2.0, 0.5, -1.0, -1.5, -1.0, 0.0, 1.5, 2.5, 3.0],
        _ => [0.0; 10],
    }
}

#[derive(Debug, Clone, Copy)]
struct BiquadCoeffs {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
}

impl Default for BiquadCoeffs {
    fn default() -> Self {
        Self {
            b0: 1.0,
            b1: 0.0,
            b2: 0.0,
            a1: 0.0,
            a2: 0.0,
        }
    }
}

impl BiquadCoeffs {
    fn peaking(freq: f32, sample_rate: f32, q: f32, gain_db: f32) -> Self {
        if gain_db.abs() < 0.05 || freq >= sample_rate * 0.48 {
            return Self::default();
        }
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * freq / sample_rate;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);

        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w0;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha / a;

        Self {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: a1 / a0,
            a2: a2 / a0,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct BiquadState {
    z1: f32,
    z2: f32,
}

impl BiquadState {
    #[inline]
    fn process(&mut self, x: f32, c: &BiquadCoeffs) -> f32 {
        let y = c.b0 * x + self.z1;
        self.z1 = c.b1 * x - c.a1 * y + self.z2;
        self.z2 = c.b2 * x - c.a2 * y;
        y
    }
}

/// Zero-allocation stereo 10-band EQ + bass boost + preamp + soft limiter.
pub struct DspProcessor {
    sample_rate: f32,
    coeffs: [BiquadCoeffs; 10],
    states: [[BiquadState; 10]; 2],
    preamp_linear: f32,
    enabled: bool,
    normalize: bool,
    rms_env: f32,
    balance: f32,
}

impl DspProcessor {
    pub fn new(sample_rate: u32) -> Self {
        let mut p = Self {
            sample_rate: sample_rate.max(8000) as f32,
            coeffs: [BiquadCoeffs::default(); 10],
            states: [[BiquadState::default(); 10]; 2],
            preamp_linear: 1.0,
            enabled: false,
            normalize: false,
            rms_env: 0.1,
            balance: 0.0,
        };
        p.update_config(&EqConfig::default());
        p
    }

    pub fn set_sample_rate(&mut self, sample_rate: u32, cfg: &EqConfig) {
        self.sample_rate = sample_rate.max(8000) as f32;
        self.states = [[BiquadState::default(); 10]; 2];
        self.update_config(cfg);
    }

    pub fn update_config(&mut self, cfg: &EqConfig) {
        self.enabled = cfg.enabled;
        self.normalize = cfg.normalize_volume;
        self.balance = cfg.balance.clamp(-1.0, 1.0);
        self.preamp_linear = 10.0_f32.powf(cfg.preamp_db.clamp(-12.0, 12.0) / 20.0);
        for (i, &freq) in EQ_FREQUENCIES.iter().enumerate() {
            let mut gain = cfg.bands_db[i].clamp(-12.0, 12.0);
            if i <= 2 {
                let boost_weight = match i {
                    0 => 1.0,
                    1 => 0.8,
                    _ => 0.4,
                };
                gain =
                    (gain + cfg.bass_boost_db.clamp(0.0, 12.0) * boost_weight).clamp(-12.0, 15.0);
            }
            self.coeffs[i] = BiquadCoeffs::peaking(freq, self.sample_rate, 1.41, gain);
        }
    }

    #[inline]
    pub fn process_sample(&mut self, channel: usize, mut sample: f32) -> f32 {
        let ch = channel.min(1);
        if self.enabled {
            sample *= self.preamp_linear;
            for band in 0..10 {
                sample = self.states[ch][band].process(sample, &self.coeffs[band]);
            }
        }
        if self.normalize {
            let sq = sample * sample;
            self.rms_env = self.rms_env * 0.9995 + sq * 0.0005;
            let rms = self.rms_env.sqrt().max(0.02);
            let target_rms = 0.18_f32;
            let norm_gain = (target_rms / rms).clamp(0.4, 2.2);
            sample *= norm_gain;
        }
        // Stereo balance attenuation
        if ch == 0 && self.balance > 0.0 {
            sample *= 1.0 - self.balance;
        } else if ch == 1 && self.balance < 0.0 {
            sample *= 1.0 + self.balance;
        }
        // Soft clipping prevention
        if sample > 0.98 {
            0.98 + 0.02 * (sample - 0.98).tanh()
        } else if sample < -0.98 {
            -0.98 + 0.02 * (sample + 0.98).tanh()
        } else {
            sample
        }
    }
}

/// Computes a lightweight 16-band energy spectrum from interleaved stereo PCM samples.
pub fn compute_spectrum_bins(samples: &[f32]) -> [u8; 16] {
    let mut bins = [0u8; 16];
    if samples.is_empty() {
        return bins;
    }
    let chunk = (samples.len() / 16).max(1);
    for (b, out) in bins.iter_mut().enumerate() {
        let start = b * chunk;
        if start >= samples.len() {
            break;
        }
        let end = (start + chunk).min(samples.len());
        let mut peak = 0.0_f32;
        for &s in &samples[start..end] {
            let a = s.abs();
            if a > peak {
                peak = a;
            }
        }
        *out = (peak.clamp(0.0, 1.0) * 255.0) as u8;
    }
    bins
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn eq_and_limiter_prevent_clipping() {
        let mut dsp = DspProcessor::new(44_100);
        let cfg = EqConfig {
            enabled: true,
            preamp_db: 12.0,
            bass_boost_db: 12.0,
            ..Default::default()
        };
        dsp.update_config(&cfg);
        let out = dsp.process_sample(0, 0.95);
        assert!(out <= 1.0 && out >= -1.0, "Output clipped: {out}");
    }

    #[test]
    fn presets_return_valid_bands() {
        let bass = preset_bands("Bass Boost");
        assert!(bass[0] > 0.0);
        assert_eq!(preset_bands("Flat"), [0.0; 10]);
    }
}
