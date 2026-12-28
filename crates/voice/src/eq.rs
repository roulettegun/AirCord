//! Real-time, zero-allocation 5-band biquad EQ, soft-knee compressor, and
//! noise gate for AirCord's voice pipeline (48 kHz mono frames).
//!
//! Parameters are stored in lock-free atomics so the UI can drag sliders at
//! 60+ fps without ever blocking or allocating on the audio thread.

use std::f32::consts::PI;
use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};

pub const SAMPLE_RATE: f32 = 48_000.0;
pub const BAND_FREQS: [f32; 5] = [60.0, 230.0, 910.0, 3_600.0, 12_000.0];
pub const BAND_LABELS: [&str; 5] = ["60 Hz", "230 Hz", "910 Hz", "3.6 kHz", "12 kHz"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EqChannel {
    Mic,
    Output,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EqPreset {
    Flat,
    BroadcastVoice,
    BassBoost,
    CrispClarity,
    WarmStudio,
    Radio,
}

impl EqPreset {
    pub const ALL: [Self; 6] = [
        Self::Flat,
        Self::BroadcastVoice,
        Self::BassBoost,
        Self::CrispClarity,
        Self::WarmStudio,
        Self::Radio,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Flat => "Flat",
            Self::BroadcastVoice => "Broadcast Voice",
            Self::BassBoost => "Bass Boost",
            Self::CrispClarity => "Crisp Clarity",
            Self::WarmStudio => "Warm Studio",
            Self::Radio => "Radio",
        }
    }

    /// Band gains in dB for `[60, 230, 910, 3600, 12000]` Hz.
    pub fn gains_db(self) -> [f32; 5] {
        match self {
            Self::Flat => [0.0, 0.0, 0.0, 0.0, 0.0],
            Self::BroadcastVoice => [-3.0, 2.5, 1.0, 3.5, 2.0],
            Self::BassBoost => [6.5, 3.5, 0.0, -1.0, 0.5],
            Self::CrispClarity => [-2.0, -1.0, 1.5, 4.5, 4.0],
            Self::WarmStudio => [2.5, 3.0, 0.5, -1.0, 1.0],
            Self::Radio => [-10.0, -4.0, 5.0, 4.0, -8.0],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EqConfig {
    pub enabled: bool,
    pub gains_db: [f32; 5],
    pub compressor: bool,
    pub noise_gate_db: f32,
}

impl Default for EqConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            gains_db: [0.0; 5],
            compressor: false,
            noise_gate_db: -65.0,
        }
    }
}

struct AtomicEqBank {
    enabled: AtomicBool,
    compressor: AtomicBool,
    /// Gains stored in tenths of a dB (`-120..=120`).
    gains_tenth_db: [AtomicI32; 5],
    /// Noise gate threshold in dB (`-80..=0`).
    gate_db: AtomicI32,
    version: AtomicU32,
}

impl AtomicEqBank {
    const fn new() -> Self {
        Self {
            enabled: AtomicBool::new(false),
            compressor: AtomicBool::new(false),
            gains_tenth_db: [
                AtomicI32::new(0),
                AtomicI32::new(0),
                AtomicI32::new(0),
                AtomicI32::new(0),
                AtomicI32::new(0),
            ],
            gate_db: AtomicI32::new(-65),
            version: AtomicU32::new(1),
        }
    }

    fn apply(&self, cfg: EqConfig) {
        self.enabled.store(cfg.enabled, Ordering::Relaxed);
        self.compressor.store(cfg.compressor, Ordering::Relaxed);
        for (slot, g) in self.gains_tenth_db.iter().zip(cfg.gains_db) {
            let tenths = (g.clamp(-12.0, 12.0) * 10.0).round() as i32;
            slot.store(tenths, Ordering::Relaxed);
        }
        self.gate_db
            .store(cfg.noise_gate_db.clamp(-80.0, 0.0).round() as i32, Ordering::Relaxed);
        self.version.fetch_add(1, Ordering::Release);
    }

    fn snapshot(&self) -> (u32, EqConfig) {
        let ver = self.version.load(Ordering::Acquire);
        let mut gains_db = [0.0; 5];
        for (i, slot) in self.gains_tenth_db.iter().enumerate() {
            gains_db[i] = slot.load(Ordering::Relaxed) as f32 / 10.0;
        }
        (
            ver,
            EqConfig {
                enabled: self.enabled.load(Ordering::Relaxed),
                gains_db,
                compressor: self.compressor.load(Ordering::Relaxed),
                noise_gate_db: self.gate_db.load(Ordering::Relaxed) as f32,
            },
        )
    }
}

static MIC_BANK: AtomicEqBank = AtomicEqBank::new();
static OUT_BANK: AtomicEqBank = AtomicEqBank::new();

fn bank(ch: EqChannel) -> &'static AtomicEqBank {
    match ch {
        EqChannel::Mic => &MIC_BANK,
        EqChannel::Output => &OUT_BANK,
    }
}

pub fn set_config(ch: EqChannel, cfg: EqConfig) {
    bank(ch).apply(cfg);
}

pub fn get_config(ch: EqChannel) -> EqConfig {
    bank(ch).snapshot().1
}

/// One Direct-Form II Transposed biquad stage.
#[derive(Clone, Copy, Debug)]
struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

impl Default for Biquad {
    fn default() -> Self {
        Self { b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0, z1: 0.0, z2: 0.0 }
    }
}

impl Biquad {
    fn set_peaking(&mut self, freq_hz: f32, q: f32, gain_db: f32) {
        if gain_db.abs() < 0.05 {
            self.b0 = 1.0;
            self.b1 = 0.0;
            self.b2 = 0.0;
            self.a1 = 0.0;
            self.a2 = 0.0;
            return;
        }
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * (freq_hz / SAMPLE_RATE);
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q);
        let b0 = 1.0 + alpha * a;
        let b1 = -2.0 * cos_w0;
        let b2 = 1.0 - alpha * a;
        let a0 = 1.0 + alpha / a;
        let a1 = -2.0 * cos_w0;
        let a2 = 1.0 - alpha / a;
        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = a1 / a0;
        self.a2 = a2 / a0;
    }

    #[inline]
    fn process(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

/// Real-time 5-band EQ + optional noise gate & soft-knee compressor.
pub struct VoiceEqProcessor {
    channel: EqChannel,
    seen_version: u32,
    cfg: EqConfig,
    stages: [Biquad; 5],
    gate_env: f32,
}

impl VoiceEqProcessor {
    pub fn new(channel: EqChannel) -> Self {
        Self {
            channel,
            seen_version: 0,
            cfg: EqConfig::default(),
            stages: [Biquad::default(); 5],
            gate_env: 1.0,
        }
    }

    pub fn from_config(cfg: EqConfig) -> Self {
        let mut p = Self::new(EqChannel::Output);
        p.cfg = cfg;
        p.rebuild_stages();
        p
    }

    fn rebuild_stages(&mut self) {
        for (stage, (&freq, &gain)) in self.stages.iter_mut().zip(BAND_FREQS.iter().zip(self.cfg.gains_db.iter())) {
            stage.set_peaking(freq, 1.0, gain);
        }
    }

    fn sync_from_bank(&mut self) {
        let (ver, cfg) = bank(self.channel).snapshot();
        if ver != self.seen_version {
            self.seen_version = ver;
            self.cfg = cfg;
            self.rebuild_stages();
        }
    }

    /// Process a 48 kHz mono frame in place using the live atomic settings.
    pub fn process_live(&mut self, samples: &mut [f32]) {
        self.sync_from_bank();
        self.process_with_current(samples);
    }

    /// Process a 48 kHz mono frame in place with the processor's current `EqConfig`.
    pub fn process_with_current(&mut self, samples: &mut [f32]) {
        if !self.cfg.enabled {
            return;
        }
        // Optional noise gate (only active when threshold > -79 dB).
        if self.cfg.noise_gate_db > -79.0 && !samples.is_empty() {
            let rms = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt();
            let db = if rms > 1e-6 { 20.0 * rms.log10() } else { -120.0 };
            let target_gain = if db < self.cfg.noise_gate_db { 0.0 } else { 1.0 };
            let coeff = if target_gain > self.gate_env { 0.25 } else { 0.05 };
            self.gate_env += (target_gain - self.gate_env) * coeff;
        } else {
            self.gate_env = 1.0;
        }

        for s in samples.iter_mut() {
            let mut x = *s * self.gate_env;
            for stage in &mut self.stages {
                x = stage.process(x);
            }
            if self.cfg.compressor {
                // Smooth soft-knee saturation keeping voice punchy without clipping.
                let abs = x.abs();
                if abs > 0.5 {
                    let excess = abs - 0.5;
                    let compressed = 0.5 + excess / (1.0 + excess * 2.5);
                    x = compressed.copysign(x);
                }
            }
            *s = x.clamp(-1.0, 1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine_wave(freq_hz: f32, len: usize) -> Vec<f32> {
        (0..len)
            .map(|i| 0.25 * (2.0 * PI * freq_hz * i as f32 / SAMPLE_RATE).sin())
            .collect()
    }

    fn rms(samples: &[f32]) -> f32 {
        (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
    }

    #[test]
    fn biquad_flat_is_unity_and_boost_increases_band_energy() {
        let input = sine_wave(910.0, 2048);
        let in_rms = rms(&input[512..]);

        // Flat EQ must preserve signal amplitude identically.
        let mut flat = input.clone();
        let mut flat_eq = VoiceEqProcessor::from_config(EqConfig {
            enabled: true,
            gains_db: EqPreset::Flat.gains_db(),
            compressor: false,
            noise_gate_db: -80.0,
        });
        flat_eq.process_with_current(&mut flat);
        assert!((rms(&flat[512..]) - in_rms).abs() < 1e-4);

        // +6 dB boost at 910 Hz should roughly double RMS (~2x).
        let mut boosted = input.clone();
        let mut boost_eq = VoiceEqProcessor::from_config(EqConfig {
            enabled: true,
            gains_db: [0.0, 0.0, 6.0, 0.0, 0.0],
            compressor: false,
            noise_gate_db: -80.0,
        });
        boost_eq.process_with_current(&mut boosted);
        let ratio = rms(&boosted[512..]) / in_rms;
        assert!(ratio > 1.8 && ratio < 2.2, "expected ~2x gain at +6 dB, got {ratio}");
    }
}
