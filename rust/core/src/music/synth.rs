//! Instruments: notes shaped from simple waves, and drums made from noise.

use std::f32::consts::{PI, TAU};

use crate::rng::Rng;

/// Frames a second.
pub const RATE: usize = 32_000;
const SECOND: f32 = RATE as f32;

/// Left and right.
pub type Frame = [f32; 2];

#[derive(Clone, Copy)]
pub enum Wave {
    Saw,
    /// High for this share of the time.
    Pulse(f32),
    Triangle,
    /// A sine bent by another one, this much, at so many times its pitch.
    /// The bending dies away, like a struck bell.
    Bell(f32, f32),
}

/// How an instrument sounds.
#[derive(Clone, Copy)]
pub struct Patch {
    pub wave: Wave,
    /// Pitches sounded together, as shares of the note's.
    pub stack: &'static [f32],
    /// Seconds.
    pub attack: f32,
    pub decay: f32,
    /// Loudness once the decay is over.
    pub sustain: f32,
    pub release: f32,
    /// Highest pitch let through, in Hz, and how many octaves more at first.
    pub cutoff: f32,
    pub sweep: f32,
    pub sweep_time: f32,
    /// 0 to 1.
    pub resonance: f32,
    /// Distortion.
    pub drive: f32,
    /// Wavering of the pitch, as a share of it.
    pub vibrato: f32,
    pub level: f32,
    /// Share sent to the echo.
    pub echo: f32,
    /// How far apart two slightly different copies stand; 0 plays just one.
    pub wide: f32,
}

impl Patch {
    /// What the others are varied from.
    pub const PLAIN: Self = Self {
        wave: Wave::Saw,
        stack: &[1.0],
        attack: 0.004,
        decay: 0.2,
        sustain: 0.6,
        release: 0.06,
        cutoff: 3000.0,
        sweep: 0.0,
        sweep_time: 0.1,
        resonance: 0.1,
        drive: 0.0,
        vibrato: 0.0,
        level: 0.2,
        echo: 0.0,
        wide: 0.0,
    };
}

pub fn pitch(note: i32) -> f32 {
    440.0 * 2f32.powf((note - 69) as f32 / 12.0)
}

/// Rounds the jump in a wave that would otherwise hiss.
fn round_jump(phase: f32, step: f32) -> f32 {
    if phase < step {
        let t = phase / step;
        2.0 * t - t * t - 1.0
    } else if phase > 1.0 - step {
        let t = (phase - 1.0) / step;
        t * t + 2.0 * t + 1.0
    } else {
        0.0
    }
}

/// Fast sine of a phase from 0 to 1.
fn sine(phase: f32) -> f32 {
    let x = phase - phase.floor();
    let x = if x > 0.5 { x - 1.0 } else { x };
    let y = 8.0 * x - 16.0 * x * x.abs();
    y * (0.775 + 0.225 * y.abs())
}

/// Lets low pitches through.
#[derive(Clone, Copy, Default)]
struct LowPass {
    a: f32,
    b: f32,
    first: f32,
    second: f32,
    damping: f32,
}

impl LowPass {
    fn set(&mut self, cutoff: f32, resonance: f32) {
        let g = (PI * cutoff.clamp(30.0, SECOND * 0.45) / SECOND).tan();
        self.damping = 2.0 - 1.8 * resonance;
        self.a = 1.0 / (1.0 + g * (g + self.damping));
        self.b = g;
    }

    fn pass(&mut self, input: f32) -> f32 {
        let high = (input - (self.b + self.damping) * self.first - self.second) * self.a;
        let band = self.b * high + self.first;
        let low = self.b * band + self.second;
        self.first = self.b * high + band;
        self.second = self.b * band + low;
        low
    }
}

/// One sounding note.
struct Note {
    patch: Patch,
    pitch: f32,
    level: f32,
    pan: f32,
    /// Frames until it starts, from the start of the bar.
    wait: usize,
    /// Frames it is held for.
    held: usize,
    age: usize,
    phases: [f32; 4],
    filter: LowPass,
}

impl Note {
    fn loudness(&self) -> f32 {
        let patch = &self.patch;
        let at = |frames: usize| {
            let t = frames as f32 / SECOND;
            if t < patch.attack {
                t / patch.attack
            } else {
                let fall = (-(t - patch.attack) / patch.decay).exp();
                patch.sustain + (1.0 - patch.sustain) * fall
            }
        };
        if self.age < self.held {
            at(self.age)
        } else {
            let left = 1.0 - (self.age - self.held) as f32 / (patch.release * SECOND);
            at(self.held) * left.max(0.0).powi(2)
        }
    }

    fn is_over(&self) -> bool {
        self.age >= self.held + (self.patch.release * SECOND) as usize
            || (self.patch.sustain == 0.0
                && self.age as f32 > (self.patch.attack + self.patch.decay * 7.0) * SECOND)
    }

    /// Adds itself to the bar, and gets ready for the next one.
    fn play(&mut self, dry: &mut [Frame], sent: &mut [Frame]) {
        const STRIDE: usize = 32;
        let patch = self.patch;
        let count = patch.stack.len().min(4);
        let share = self.level * patch.level / (count as f32).sqrt();
        let (left, right) = ((1.0 - self.pan).min(1.0), (1.0 + self.pan).min(1.0));
        let mut at = self.wait.min(dry.len());
        self.wait -= at;
        while at < dry.len() && !self.is_over() {
            let seconds = self.age as f32 / SECOND;
            let open = patch.sweep * (-seconds / patch.sweep_time).exp();
            self.filter
                .set(patch.cutoff * 2f32.powf(open), patch.resonance);
            // Wavering sets in once a note has been held for a while.
            let waver = patch.vibrato * (seconds * 3.0).min(1.0) * sine(seconds * 5.6);
            let step = self.pitch * (1.0 + waver) / SECOND;
            let end = (at + STRIDE).min(dry.len());
            let from = self.loudness();
            let frames = end - at;
            self.age += frames;
            let slope = (self.loudness() - from) / frames as f32;
            let bend = match patch.wave {
                Wave::Bell(depth, _) => depth * (-seconds * 5.0).exp() / TAU,
                _ => 0.0,
            };
            for i in 0..frames {
                let mut sum = 0.0;
                for (phase, ratio) in self.phases.iter_mut().zip(&patch.stack[..count]) {
                    let step = step * ratio;
                    *phase += step;
                    if *phase >= 1.0 {
                        *phase -= 1.0;
                    }
                    let p = *phase;
                    sum += match patch.wave {
                        Wave::Saw => 2.0 * p - 1.0 - round_jump(p, step),
                        Wave::Pulse(width) => {
                            let other = if p < width {
                                p + 1.0 - width
                            } else {
                                p - width
                            };
                            // Centred, so that a narrow pulse does not push the
                            // speaker to one side.
                            let high = if p < width { 1.0 } else { -1.0 } + 1.0 - 2.0 * width;
                            high + round_jump(p, step) - round_jump(other, step)
                        }
                        Wave::Triangle => 4.0 * (p - 0.5).abs() - 1.0,
                        Wave::Bell(_, ratio) => sine(p + bend * sine(p * ratio)),
                    };
                }
                if patch.drive > 0.0 {
                    let pushed = sum * (1.0 + patch.drive);
                    sum = 1.6 * pushed / (1.0 + pushed.abs());
                }
                let out = self.filter.pass(sum) * (from + slope * i as f32) * share;
                let (l, r) = (out * left, out * right);
                let frame = at + i;
                dry[frame][0] += l;
                dry[frame][1] += r;
                sent[frame][0] += l * patch.echo;
                sent[frame][1] += r * patch.echo;
            }
            at = end;
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Drum {
    Kick,
    Snare,
    Clap,
    Hat,
    OpenHat,
    Crash,
    LowTom,
    HighTom,
    Shaker,
    Cowbell,
    /// Noise that swells for a bar, before something louder.
    Riser,
}

impl Drum {
    const ALL: [Drum; 11] = [
        Drum::Kick,
        Drum::Snare,
        Drum::Clap,
        Drum::Hat,
        Drum::OpenHat,
        Drum::Crash,
        Drum::LowTom,
        Drum::HighTom,
        Drum::Shaker,
        Drum::Cowbell,
        Drum::Riser,
    ];

    fn pan(self) -> f32 {
        match self {
            Drum::Hat | Drum::OpenHat => 0.2,
            Drum::Shaker => -0.35,
            Drum::Cowbell => 0.35,
            Drum::LowTom => 0.4,
            Drum::HighTom => -0.4,
            _ => 0.0,
        }
    }

    fn echo(self) -> f32 {
        match self {
            Drum::Snare | Drum::Clap => 0.16,
            Drum::LowTom | Drum::HighTom => 0.2,
            Drum::Crash | Drum::Riser => 0.3,
            _ => 0.0,
        }
    }
}

/// What a set of drums sounds like.
#[derive(Clone, Copy)]
pub struct Kit {
    /// Where the kick ends up, in Hz, and how long it rings, in seconds.
    pub kick: f32,
    pub boom: f32,
    /// Pitch and length of the snare.
    pub snare: f32,
    pub snap: f32,
    /// Holds each value of the noise this many frames, like an old console.
    pub crunch: usize,
}

fn drum(kind: Drum, kit: &Kit, bar: usize, rng: &mut Rng) -> Vec<f32> {
    let seconds = match kind {
        Drum::Kick => kit.boom * 5.0,
        Drum::Snare => kit.snap * 6.0,
        Drum::Clap => 0.3,
        Drum::Hat | Drum::Shaker => 0.09,
        Drum::OpenHat => 0.32,
        Drum::Crash => 1.9,
        Drum::LowTom | Drum::HighTom => 0.5,
        Drum::Cowbell => 0.25,
        Drum::Riser => bar as f32 / SECOND,
    };
    let count = (seconds * SECOND) as usize;
    let mut phase = 0.0;
    let mut held = 0.0;
    let (mut low, mut lower) = (0.0, 0.0);
    let mut shape = |i: usize| {
        let t = i as f32 / SECOND;
        if i.is_multiple_of(kit.crunch) {
            held = rng.range(-1.0, 1.0);
        }
        let noise = held;
        // What is left of the noise above two pitches.
        low += (noise - low) * 0.75;
        lower += (noise - lower) * 0.22;
        let (hiss, rough) = (noise - low, noise - lower);
        let mut tone = |hz: f32| {
            phase += hz / SECOND;
            sine(phase)
        };
        match kind {
            Drum::Kick => {
                let body = tone(kit.kick * (1.0 + 5.0 * (-t * 38.0).exp()));
                (body * (-t / kit.boom).exp() * 1.5).tanh() + rough * (-t * 300.0).exp() * 0.4
            }
            Drum::Snare => {
                let body = tone(kit.snare * (1.0 + 0.6 * (-t * 60.0).exp()));
                body * (-t * 22.0).exp() * 0.7 + rough * (-t / kit.snap).exp() * 0.75
            }
            Drum::Clap => {
                // Several hands, not quite together.
                let hands = [0.0, 0.011, 0.023]
                    .iter()
                    .filter(|at| t >= **at)
                    .map(|at| (-(t - at) * 190.0).exp())
                    .sum::<f32>();
                let room = if t > 0.023 {
                    (-(t - 0.023) * 17.0).exp() * 0.5
                } else {
                    0.0
                };
                (rough - hiss * 0.4) * (hands + room)
            }
            Drum::Hat => hiss * (-t * 65.0).exp() * 1.1,
            Drum::OpenHat => hiss * (-t * 13.0).exp() * 0.9,
            Drum::Shaker => hiss * (t * 45.0).min(1.0) * (-t * 38.0).exp() * 1.05,
            Drum::Crash => (hiss * 0.75 + rough * 0.3) * (-t * 2.6).exp(),
            Drum::LowTom => tone(95.0 * (1.0 + 0.9 * (-t * 14.0).exp())) * (-t * 9.0).exp(),
            Drum::HighTom => tone(150.0 * (1.0 + 0.9 * (-t * 14.0).exp())) * (-t * 10.0).exp(),
            Drum::Cowbell => {
                let first = tone(562.0);
                (first.signum() + sine(phase * 1.503).signum()) * 0.4 * (-t * 17.0).exp()
            }
            Drum::Riser => {
                let share = t / seconds;
                (hiss * share + rough * (1.0 - share)) * share * share
            }
        }
    };
    let ending = (count / 8).clamp(1, RATE / 100);
    (0..count)
        .map(|i| shape(i) * ((count - i) as f32 / ending as f32).min(1.0))
        .collect()
}

/// A drum that is still ringing.
struct Hit {
    drum: Drum,
    level: f32,
    wait: usize,
    age: usize,
}

/// Everything that can sound, and what is sounding.
pub struct Band {
    drums: Vec<Vec<f32>>,
    notes: Vec<Note>,
    hits: Vec<Hit>,
    /// When the kick was hit in the latest bar.
    pub kicks: Vec<usize>,
}

/// What the band played, before it is mixed.
pub struct Take {
    pub drums: Vec<Frame>,
    pub notes: Vec<Frame>,
    /// Sent to the echo.
    pub sent: Vec<Frame>,
}

impl Band {
    /// `bar` is the length of a bar in frames.
    pub fn new(kit: &Kit, bar: usize, rng: &mut Rng) -> Band {
        Band {
            drums: Drum::ALL
                .iter()
                .map(|kind| drum(*kind, kit, bar, rng))
                .collect(),
            notes: Vec::new(),
            hits: Vec::new(),
            kicks: Vec::new(),
        }
    }

    /// Hits a drum so many frames into the coming bar.
    pub fn hit(&mut self, drum: Drum, wait: usize, level: f32) {
        if drum == Drum::Hat {
            // Closing the hat ends the open one.
            self.hits.retain(|h| h.drum != Drum::OpenHat || h.wait > 0);
        }
        if drum == Drum::Kick {
            self.kicks.push(wait);
        }
        self.hits.push(Hit {
            drum,
            level,
            wait,
            age: 0,
        });
    }

    /// Plays a note, by its number on a keyboard, for so many frames.
    pub fn note(
        &mut self,
        patch: &Patch,
        note: i32,
        wait: usize,
        held: usize,
        level: f32,
        pan: f32,
    ) {
        let mut add = |detune: f32, pan: f32, level: f32, phase: f32| {
            self.notes.push(Note {
                patch: *patch,
                pitch: pitch(note) * detune,
                level,
                pan,
                wait,
                held,
                age: 0,
                phases: [phase, phase + 0.31, phase + 0.17, phase + 0.43],
                filter: LowPass::default(),
            });
        };
        if patch.wide > 0.0 {
            add(0.9965, pan - patch.wide, level * 0.75, 0.1);
            add(1.0035, pan + patch.wide, level * 0.75, 0.52);
        } else {
            add(1.0, pan, level, 0.0);
        }
    }

    /// Plays everything asked for since the last bar.
    pub fn play(&mut self, bar: usize) -> Take {
        let mut take = Take {
            drums: vec![[0.0; 2]; bar],
            notes: vec![[0.0; 2]; bar],
            sent: vec![[0.0; 2]; bar],
        };
        for hit in &mut self.hits {
            let sound = &self.drums[hit.drum as usize];
            let pan = hit.drum.pan();
            let sides = [(1.0 - pan).min(1.0), (1.0 + pan).min(1.0)];
            let echo = hit.drum.echo();
            let start = hit.wait.min(bar);
            hit.wait -= start;
            let left = sound[hit.age..].iter().zip(start..bar);
            for (value, at) in left {
                for side in 0..2 {
                    let out = value * hit.level * sides[side];
                    take.drums[at][side] += out;
                    take.sent[at][side] += out * echo;
                }
            }
            hit.age = (hit.age + bar - start).min(sound.len());
        }
        self.hits
            .retain(|hit| hit.age < self.drums[hit.drum as usize].len());
        for note in &mut self.notes {
            note.play(&mut take.notes, &mut take.sent);
        }
        self.notes.retain(|note| !note.is_over());
        take
    }
}

/// Repeats what it is sent from side to side, and rounds it off with the
/// sound of a room.
pub struct Echo {
    repeats: Vec<Frame>,
    at: usize,
    dull: Frame,
    /// Walls at different distances, for each side.
    walls: [[(Vec<f32>, usize, f32); 4]; 2],
}

impl Echo {
    pub fn new(delay: usize) -> Echo {
        let wall = |frames: usize| (vec![0.0; frames], 0, 0.0);
        Echo {
            repeats: vec![[0.0; 2]; delay],
            at: 0,
            dull: [0.0; 2],
            walls: [
                [1117, 1259, 1361, 1493].map(wall),
                [1151, 1229, 1399, 1523].map(wall),
            ],
        }
    }

    pub fn answer(&mut self, sent: Frame) -> Frame {
        let old = self.repeats[self.at];
        for side in 0..2 {
            // Each repeat comes back duller, on the other side.
            self.dull[side] += (old[1 - side] - self.dull[side]) * 0.4;
        }
        let [left, right] = self.dull;
        self.repeats[self.at] = [sent[0] + left * 0.42, sent[1] + right * 0.42];
        self.at = (self.at + 1) % self.repeats.len();
        let mut out = [old[0] * 0.55, old[1] * 0.55];
        for (side, walls) in self.walls.iter_mut().enumerate() {
            for (line, at, dull) in walls {
                let back = line[*at];
                *dull += (back - *dull) * 0.45;
                line[*at] = sent[side] + *dull * 0.8;
                *at = (*at + 1) % line.len();
                out[side] += back * 0.22;
            }
        }
        out
    }
}
