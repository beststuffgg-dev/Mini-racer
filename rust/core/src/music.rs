//! The car's radio: stations that make up their songs as they go. A song is
//! known by its number, and always sounds the same.

mod score;
mod styles;
mod synth;

use crate::rng::Rng;
use score::{Harmony, STEPS, Sung, TUNE, tune};
use synth::{Band, Drum, Echo, Patch};
pub use synth::{Frame, RATE};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Station {
    #[default]
    Afterglow,
    Warehouse,
    BigFish,
    Redline,
    Breakneck,
    CoinOp,
}

impl Station {
    pub const ALL: [Station; 6] = [
        Station::Afterglow,
        Station::Warehouse,
        Station::BigFish,
        Station::Redline,
        Station::Breakneck,
        Station::CoinOp,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Station::Afterglow => "Afterglow",
            Station::Warehouse => "Warehouse",
            Station::BigFish => "Big Fish",
            Station::Redline => "Redline",
            Station::Breakneck => "Breakneck",
            Station::CoinOp => "Coin-Op",
        }
    }

    /// The kind of music.
    pub fn plays(self) -> &'static str {
        match self {
            Station::Afterglow => "synthwave",
            Station::Warehouse => "house",
            Station::BigFish => "funk",
            Station::Redline => "rock",
            Station::Breakneck => "drum and bass",
            Station::CoinOp => "arcade tunes",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Intro,
    Verse,
    Chorus,
    Break,
    /// Nothing new is played, so that the last notes can fade.
    End,
}

const PLAN: [(Part, usize); 9] = [
    (Part::Intro, 4),
    (Part::Verse, 8),
    (Part::Chorus, 8),
    (Part::Verse, 8),
    (Part::Chorus, 8),
    (Part::Break, 8),
    (Part::Chorus, 8),
    (Part::Chorus, 8),
    (Part::End, 2),
];

/// Someone who can play a bar of a song.
struct Player {
    band: Band,
    harmony: Harmony,
    /// The tune of the chorus, and a calmer one for the verses.
    chorus: [Vec<Sung>; TUNE],
    verse: [Vec<Sung>; TUNE],
    /// Bars played so far.
    bar: usize,
    /// Where each sixteenth of a bar starts, and where the bar ends.
    steps: [usize; STEPS + 1],
}

/// Marks in a rhythm: when it starts, how many sixteenths it is held, which
/// mark. A dash holds the note before it.
fn marks(rhythm: &str) -> impl Iterator<Item = (usize, usize, u8)> {
    let bytes = rhythm.as_bytes();
    debug_assert_eq!(bytes.len(), STEPS, "{rhythm}");
    (0..bytes.len()).filter_map(move |at| {
        let held = bytes[at + 1..].iter().take_while(|b| **b == b'-').count();
        (!matches!(bytes[at], b'.' | b'-')).then_some((at, 1 + held, bytes[at]))
    })
}

fn strength(mark: u8) -> f32 {
    match mark {
        b'X' => 1.0,
        b'o' => 0.45,
        _ => 0.85,
    }
}

impl Player {
    fn bar_length(&self) -> usize {
        self.steps[STEPS]
    }

    /// From one sixteenth to another, less a share of it.
    fn length(&self, at: usize, long: usize, held: f32) -> usize {
        ((self.steps[(at + long).min(STEPS)] - self.steps[at]) as f32 * held) as usize
    }

    fn drums(&mut self, drum: Drum, rhythm: &str, level: f32) {
        for (at, _, mark) in marks(rhythm) {
            self.band.hit(drum, self.steps[at], level * strength(mark));
        }
    }

    /// Digits are steps above the root of the chord, counted as musicians do:
    /// 5 is a fifth and 8 an octave. 0 is the root itself.
    fn bass(&mut self, rhythm: &str, patch: &Patch, held: f32) {
        for (at, long, mark) in marks(rhythm) {
            let above = usize::from(mark - b'0').saturating_sub(1);
            let root = self.harmony.note(self.harmony.chord(self.bar));
            // Low, but not so low that a phone cannot play it.
            let root = 33 + (root - 33).rem_euclid(12);
            let scale = [0, 2, 4, 5, 7, 9, 10, 12];
            let note = root + scale[above];
            let (wait, long) = (self.steps[at], self.length(at, long, held));
            self.band.note(patch, note, wait, long, 0.75, 0.0);
        }
    }

    fn chords(&mut self, rhythm: &str, patch: &Patch, centre: i32, level: f32) {
        let notes = self.harmony.voicing(self.bar, centre);
        for (at, long, mark) in marks(rhythm) {
            for note in &notes {
                let (wait, long) = (self.steps[at], self.length(at, long, 0.95));
                let level = level * strength(mark);
                self.band.note(patch, *note, wait, long, level, 0.0);
            }
        }
    }

    /// A chord on a guitar: one note, with the others in its sound.
    fn power(&mut self, rhythm: &str, patch: &Patch, level: f32) {
        let root = self.harmony.note(self.harmony.chord(self.bar));
        let root = 40 + (root - 40).rem_euclid(12);
        for (at, long, mark) in marks(rhythm) {
            let (wait, long) = (self.steps[at], self.length(at, long, 0.95));
            let level = level * strength(mark);
            self.band.note(patch, root, wait, long, level, 0.0);
        }
    }

    /// The notes of the chord one after another, up and down.
    fn arpeggio(&mut self, rhythm: &str, patch: &Patch, centre: i32, level: f32) {
        let mut notes = self.harmony.voicing(self.bar, centre);
        notes.push(notes[0] + 12);
        let around = notes.len() * 2 - 2;
        for (i, (at, long, mark)) in marks(rhythm).enumerate() {
            let place = i % around;
            let note = notes[place.min(around - place)];
            let (wait, long) = (self.steps[at], self.length(at, long, 0.9));
            let pan = if i % 2 == 0 { -0.4 } else { 0.4 };
            let level = level * strength(mark);
            self.band.note(patch, note, wait, long, level, pan);
        }
    }

    /// The tune of the chorus, moved by some steps of the scale.
    fn sing(&mut self, i: usize, patch: &Patch, by: i32, level: f32) {
        let notes = self.chorus[i % TUNE].clone();
        self.carry(&notes, patch, by, level);
    }

    /// The tune of the verse.
    fn hum(&mut self, i: usize, patch: &Patch, by: i32, level: f32) {
        let notes = self.verse[i % TUNE].clone();
        self.carry(&notes, patch, by, level);
    }

    fn carry(&mut self, notes: &[Sung], patch: &Patch, by: i32, level: f32) {
        for sung in notes {
            let note = self.harmony.note(sung.step + by);
            let long = self.length(sung.at, sung.long, 0.92);
            let accent = if sung.at % 4 == 0 { 1.0 } else { 0.88 };
            let wait = self.steps[sung.at];
            self.band.note(patch, note, wait, long, level * accent, 0.0);
        }
    }

    /// One last chord on the first beat.
    fn finish(&mut self) {
        const LAST: Patch = Patch {
            stack: &[1.0, 1.005, 0.5],
            decay: 0.8,
            sustain: 0.0,
            cutoff: 1500.0,
            sweep: 1.0,
            sweep_time: 0.4,
            level: 0.13,
            echo: 0.4,
            wide: 0.7,
            ..Patch::PLAIN
        };
        self.harmony.chords = [0; 4];
        self.band.hit(Drum::Kick, 0, 0.95);
        self.band.hit(Drum::Crash, 0, 0.45);
        self.chords("x---------------", &LAST, 60, 1.0);
        self.chords("x---------------", &LAST, 48, 1.0);
    }

    /// What leads from one part to the next.
    fn lead_over(&mut self, part: Part, i: usize, long: usize, next: Part) {
        if i == 0 && part == Part::Chorus {
            self.band.hit(Drum::Crash, 0, 0.42);
        }
        if i + 1 < long || next == Part::End {
            return;
        }
        match part {
            Part::Break => {
                self.drums(Drum::Riser, "x...............", 0.3);
                self.drums(Drum::Snare, "o.o.o.o.xxxxXXXX", 0.45);
            }
            _ => {
                self.drums(Drum::HighTom, "..........xx....", 0.6);
                self.drums(Drum::LowTom, "............x.xx", 0.7);
            }
        }
    }
}

/// A song being played.
pub struct Song {
    pub name: String,
    station: Station,
    player: Player,
    echo: Echo,
    /// Seconds since the last kick.
    since_kick: f32,
    /// The lower half of what was last heard on each side.
    low: Frame,
}

impl Song {
    pub fn new(station: Station, number: u32) -> Song {
        let style = station.style();
        let mut rng = Rng::stream(number, 0x5AD1 + station as u32);
        let name = format!(
            "{} {}",
            style.names.0[rng.below(style.names.0.len())],
            style.names.1[rng.below(style.names.1.len())]
        );
        let tempo = rng.range(style.tempo.0, style.tempo.1).round();
        let step = 60.0 / tempo / 4.0 * RATE as f32;
        let steps = std::array::from_fn(|i| {
            let late = if i % 2 == 1 { style.swing } else { 0.0 };
            ((i as f32 + late) * step) as usize
        });
        let harmony = Harmony {
            key: 36 + rng.below(12) as i32,
            scale: style.scale,
            chords: style.chords[rng.below(style.chords.len())],
            rich: style.rich,
        };
        // Tunes sit where a singer would be, whatever the key.
        let octave = 14 + (72 - (harmony.key + 24)).div_euclid(12) * 7;
        let centre = octave + rng.below(3) as i32;
        let pick = rng.below(style.rhythms.len());
        let other = (pick + 1 + rng.below(style.rhythms.len() - 1)) % style.rhythms.len();
        let chorus = tune(&harmony, &style.rhythms[pick], centre + 1, &mut rng);
        let verse = tune(&harmony, &style.rhythms[other], centre - 2, &mut rng);
        Song {
            name,
            station,
            echo: Echo::new((step * 3.0) as usize),
            since_kick: 1.0,
            low: [0.0; 2],
            player: Player {
                band: Band::new(&style.kit, (step * STEPS as f32) as usize, &mut rng),
                harmony,
                chorus,
                verse,
                bar: 0,
                steps,
            },
        }
    }

    /// The part the coming bar is in, its place in it, the length of the part
    /// and what follows.
    fn place(&self) -> Option<(Part, usize, usize, Part)> {
        let mut first = 0;
        for (n, (part, long)) in PLAN.into_iter().enumerate() {
            if self.player.bar < first + long {
                let next = PLAN.get(n + 1).map_or(Part::End, |next| next.0);
                return Some((part, self.player.bar - first, long, next));
            }
            first += long;
        }
        None
    }

    /// Mixes the next bar down to left and right, -1 to 1.
    pub fn next_bar(&mut self) -> Option<Vec<Frame>> {
        let (part, i, long, next) = self.place()?;
        if part != Part::End {
            self.station.arrange(&mut self.player, part, i);
            self.player.lead_over(part, i, long, next);
        } else if i == 0 {
            self.player.finish();
        }
        let take = self.player.band.play(self.player.bar_length());
        let kicks = std::mem::take(&mut self.player.band.kicks);
        self.player.bar += 1;

        let style = self.station.style();
        let mixed = (0..take.notes.len()).map(|at| {
            self.since_kick += 1.0 / RATE as f32;
            if kicks.contains(&at) {
                self.since_kick = 0.0;
            }
            let room = 1.0 - style.pump * (-self.since_kick * 11.0).exp();
            let echo = self.echo.answer(take.sent[at]);
            std::array::from_fn(|side| {
                let sum = take.drums[at][side] * 0.6 + (take.notes[at][side] + echo[side]) * room;
                // Brighter, as small speakers have little treble or bass.
                self.low[side] += (sum - self.low[side]) * 0.3;
                let bright = sum + (sum - self.low[side]) * 0.9;
                (bright * style.level).tanh() * 0.9
            })
        });
        Some(mixed.collect())
    }
}

/// Everything a station sends, song after song, in pieces of a bar or less.
pub struct Broadcast {
    station: Station,
    number: u32,
    song: Song,
    tuned: bool,
}

pub struct Piece {
    pub frames: Vec<Frame>,
    /// Set when a song starts.
    pub song: Option<String>,
}

impl Broadcast {
    pub fn new(station: Station, number: u32) -> Broadcast {
        Broadcast {
            station,
            number,
            song: Song::new(station, number),
            tuned: false,
        }
    }
}

impl Iterator for Broadcast {
    type Item = Piece;

    fn next(&mut self) -> Option<Piece> {
        if !self.tuned {
            self.tuned = true;
            return Some(Piece {
                frames: tuning(self.number),
                song: None,
            });
        }
        let starting = self.song.player.bar == 0;
        if let Some(frames) = self.song.next_bar() {
            return Some(Piece {
                frames,
                song: starting.then(|| self.song.name.clone()),
            });
        }
        self.number = self.number.wrapping_add(1);
        self.song = Song::new(self.station, self.number);
        Some(Piece {
            frames: self.song.next_bar()?,
            song: Some(self.song.name.clone()),
        })
    }
}

/// The hiss and whistle between stations.
fn tuning(seed: u32) -> Vec<Frame> {
    let mut rng = Rng::stream(seed, 0x7E11);
    let (mut low, mut phase) = (0.0, 0.0);
    let count = RATE * 3 / 10;
    (0..count)
        .map(|i| {
            let t = i as f32 / count as f32;
            low += (rng.range(-1.0, 1.0) - low) * 0.35;
            phase += (900.0 - 700.0 * t) / RATE as f32 * std::f32::consts::TAU;
            let fade = (t * 12.0).min(1.0) * (1.0 - t);
            [(low * 0.4 + phase.sin() * 0.05) * fade; 2]
        })
        .collect()
}
