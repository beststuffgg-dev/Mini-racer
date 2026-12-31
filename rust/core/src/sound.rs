//! Sound effects made from scratch, as 16-bit mono samples.

use std::f32::consts::TAU;

use crate::rng::Rng;
use crate::smoothstep;

pub const SAMPLE_RATE: usize = 22_050;
/// Engine speed at which [`engine`] plays at its natural pitch.
pub const ENGINE_RPM: f32 = 3000.0;

fn to_samples(wave: Vec<f32>, volume: f32) -> Vec<i16> {
    let peak = wave.iter().fold(1e-6f32, |m, v| m.max(v.abs()));
    wave.iter()
        .map(|v| (v / peak * volume * 32_000.0) as i16)
        .collect()
}

/// Blends the end of a sound into its start so it can repeat without a click.
fn make_loop(mut wave: Vec<f32>, overlap: usize) -> Vec<f32> {
    let keep = wave.len() - overlap;
    for i in 0..overlap {
        let t = i as f32 / overlap as f32;
        wave[i] = wave[i] * t.sqrt() + wave[keep + i] * (1.0 - t).sqrt();
    }
    wave.truncate(keep);
    wave
}

/// What an engine sounds like.
#[derive(Clone, Copy)]
pub struct EngineVoice {
    /// How loud each cylinder is; an uneven mix burbles.
    cylinders: &'static [f32],
    /// Pitches of the low and the hard part of each shot.
    boom: f32,
    rasp: f32,
}

impl EngineVoice {
    pub const FOUR: Self = Self {
        cylinders: &[1.0, 0.8, 0.94, 0.74],
        boom: 92.0,
        rasp: 285.0,
    };
    /// Fires out of step, so that it warbles.
    pub const FIVE: Self = Self {
        cylinders: &[1.0, 0.7, 0.92, 0.6, 0.82],
        boom: 86.0,
        rasp: 250.0,
    };
    pub const SIX: Self = Self {
        cylinders: &[1.0, 0.86, 0.95, 0.82, 0.92, 0.88],
        boom: 78.0,
        rasp: 240.0,
    };
    pub const TWELVE: Self = Self {
        cylinders: &[
            1.0, 0.9, 0.96, 0.88, 0.94, 0.9, 0.98, 0.87, 0.95, 0.91, 0.93, 0.89,
        ],
        boom: 96.0,
        rasp: 330.0,
    };
    /// A large V8 with the exhausts of each side kept apart.
    pub const EIGHT: Self = Self {
        cylinders: &[1.0, 0.45, 0.85, 0.6, 0.95, 0.4, 0.55, 0.9],
        boom: 58.0,
        rasp: 170.0,
    };
    /// A motor that hums.
    pub const ELECTRIC: Self = Self {
        cylinders: &[],
        boom: 210.0,
        rasp: 1130.0,
    };
}

/// An engine at [`ENGINE_RPM`]. Repeats seamlessly.
pub fn engine(voice: EngineVoice) -> Vec<i16> {
    // Each cylinder fires once every two turns.
    let cycle = SAMPLE_RATE as f32 / (ENGINE_RPM / 120.0);
    let cycles = 20;
    let count = voice.cylinders.len();
    let length = (cycle * cycles as f32) as usize;
    if count == 0 {
        // Whole waves only, so that the end meets the start.
        let whole = |pitch: f32| (pitch * length as f32 / SAMPLE_RATE as f32).round();
        let tones = [
            (whole(voice.boom), 1.0),
            (whole(voice.boom * 2.0), 0.5),
            (whole(voice.rasp), 0.3),
            // Close enough to the last to waver against it.
            (whole(voice.rasp) + 3.0, 0.22),
        ];
        let wave = (0..length).map(|k| {
            let turn = TAU * k as f32 / length as f32;
            tones.iter().map(|(n, loud)| (turn * n).sin() * loud).sum()
        });
        return to_samples(wave.collect(), 0.5);
    }
    let mut rng = Rng::new(401);
    let strength: Vec<f32> = (0..cycles * count)
        .map(|i| voice.cylinders[i % count] * rng.range(0.93, 1.07))
        .collect();
    let mut wave = vec![0.0; length];
    for (shot, strength) in strength.iter().enumerate() {
        let start = shot as f32 * cycle / count as f32;
        for k in 0..(cycle * 1.5) as usize {
            let t = k as f32 / SAMPLE_RATE as f32;
            let boom = (TAU * voice.boom * t).sin() * (-t * 95.0).exp();
            let rasp =
                (TAU * voice.rasp * t + 1.6 * (TAU * 120.0 * t).sin()).sin() * (-t * 170.0).exp();
            let crackle = rng.range(-1.0, 1.0) * (-t * 420.0).exp();
            wave[(start as usize + k) % length] += strength * (boom + 0.55 * rasp + 0.22 * crackle);
        }
    }
    to_samples(wave, 0.8)
}

/// Stones rattling under the car. Repeats seamlessly.
pub fn gravel() -> Vec<i16> {
    let mut rng = Rng::new(402);
    let overlap = SAMPLE_RATE / 5;
    let (mut low, mut slow, mut tick) = (0.0, 0.0, 0.0);
    let wave = (0..SAMPLE_RATE * 2 + overlap)
        .map(|_| {
            let white = rng.range(-1.0, 1.0);
            low += (white - low) * 0.3;
            slow += (white - slow) * 0.03;
            if rng.chance(0.004) {
                tick = rng.range(0.5, 1.6);
            }
            tick *= 0.985;
            (low - slow) * (0.6 + tick) + slow * 1.5
        })
        .collect();
    to_samples(make_loop(wave, overlap), 0.7)
}

/// Tyres drumming over stone setts. Repeats seamlessly.
pub fn setts() -> Vec<i16> {
    let mut rng = Rng::new(405);
    // Sixteen joints a second.
    let joints = 32;
    let spacing = SAMPLE_RATE * 2 / joints;
    let length = spacing * joints;
    let mut wave = vec![0.0; length];
    for joint in 0..joints {
        let start = joint * spacing + (rng.unit() * spacing as f32 * 0.12) as usize;
        let (loud, pitch) = (rng.range(0.6, 1.0), rng.range(70.0, 105.0));
        for k in 0..spacing * 2 {
            let t = k as f32 / SAMPLE_RATE as f32;
            let knock = (TAU * pitch * t).sin() * (-t * 34.0).exp();
            let slap = rng.range(-1.0, 1.0) * (-t * 130.0).exp() * 0.35;
            wave[(start + k) % length] += (knock + slap) * loud;
        }
    }
    to_samples(wave, 0.8)
}

/// Twigs and leaves brushing past.
pub fn rustle() -> Vec<i16> {
    let mut rng = Rng::new(406);
    let mut slow = 0.0;
    let mut snap = 0.0;
    let wave = (0..SAMPLE_RATE * 45 / 100)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            let white = rng.range(-1.0, 1.0);
            slow += (white - slow) * 0.12;
            if rng.chance(0.0025) {
                snap = rng.range(0.6, 1.5);
            }
            snap *= 0.97;
            (white - slow) * (0.5 + snap) * (-t * 9.0).exp() * (t * 90.0).min(1.0)
        })
        .collect();
    to_samples(wave, 0.6)
}

/// Tyres squealing on tarmac. Repeats seamlessly.
pub fn squeal() -> Vec<i16> {
    let mut rng = Rng::new(403);
    let overlap = SAMPLE_RATE / 5;
    let (mut phase, mut drift) = (0.0, 0.0);
    let wave = (0..SAMPLE_RATE + overlap)
        .map(|_| {
            drift += rng.range(-1.0, 1.0) * 6.0 - drift * 0.004;
            phase += TAU * (720.0 + drift) / SAMPLE_RATE as f32;
            phase.sin() + 0.45 * (phase * 2.02).sin() + 0.35 * rng.range(-1.0, 1.0)
        })
        .collect();
    to_samples(make_loop(wave, overlap), 0.5)
}

/// Metal hitting something hard.
pub fn crash() -> Vec<i16> {
    let mut rng = Rng::new(404);
    let mut low = 0.0;
    let wave = (0..SAMPLE_RATE * 7 / 10)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            low += (rng.range(-1.0, 1.0) - low) * 0.35;
            let thump = (TAU * (75.0 - 40.0 * t) * t).sin() * (-t * 13.0).exp();
            let clang = [410.0, 673.0, 1180.0, 1730.0]
                .iter()
                .map(|f| (TAU * f * t).sin())
                .sum::<f32>()
                * (-t * 16.0).exp();
            let rattle = low * (-t * 9.0).exp();
            thump * 1.4 + clang * 0.16 + rattle * 1.5
        })
        .collect();
    to_samples(wave, 0.95)
}

/// Start light beep.
pub fn beep(pitch: f32, seconds: f32) -> Vec<i16> {
    let wave = (0..(seconds * SAMPLE_RATE as f32) as usize)
        .map(|i| {
            let t = i as f32 / SAMPLE_RATE as f32;
            ((TAU * pitch * t).sin() + 0.35 * (TAU * pitch * 2.0 * t).sin())
                * smoothstep(0.0, 0.01, t)
                * smoothstep(seconds, seconds - 0.05, t)
        })
        .collect();
    to_samples(wave, 0.6)
}
