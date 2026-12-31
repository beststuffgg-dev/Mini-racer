//! Keys, chords and tunes.

use crate::rng::Rng;

/// Steps in a bar: sixteenth notes.
pub const STEPS: usize = 16;
/// Bars in a tune.
pub const TUNE: usize = 8;

/// Halftones above the key of each step of the scale.
pub type Scale = [i32; 7];
pub const MAJOR: Scale = [0, 2, 4, 5, 7, 9, 11];
pub const MINOR: Scale = [0, 2, 3, 5, 7, 8, 10];
/// Minor, but brighter.
pub const DORIAN: Scale = [0, 2, 3, 5, 7, 9, 10];
/// Major, but bluesier.
pub const MIXOLYDIAN: Scale = [0, 2, 4, 5, 7, 9, 10];

/// The chords of a song, one for each of four bars, as steps of the scale.
pub type Chords = [i32; 4];

pub struct Harmony {
    /// Note number of the key, in the octave of the bass.
    pub key: i32,
    pub scale: Scale,
    pub chords: Chords,
    /// Notes in a chord: 3, or 4 for a softer sound.
    pub rich: usize,
}

impl Harmony {
    /// Note number of a step of the scale. Seven more is an octave up.
    pub fn note(&self, step: i32) -> i32 {
        self.key + 12 * step.div_euclid(7) + self.scale[step.rem_euclid(7) as usize]
    }

    pub fn chord(&self, bar: usize) -> i32 {
        self.chords[bar % 4]
    }

    /// The notes of a bar's chord, all within an octave around `centre`, so
    /// that hands hardly move from one chord to the next.
    pub fn voicing(&self, bar: usize, centre: i32) -> Vec<i32> {
        let mut notes: Vec<i32> = (0..self.rich as i32)
            .map(|i| {
                let note = self.note(self.chord(bar) + 2 * i);
                centre - 6 + (note - centre + 6).rem_euclid(12)
            })
            .collect();
        notes.sort_unstable();
        notes
    }

    fn in_chord(&self, bar: usize, step: i32) -> bool {
        [0, 2, 4].contains(&(step - self.chord(bar)).rem_euclid(7))
    }

    fn nearest_in_chord(&self, bar: usize, step: i32) -> i32 {
        [0, -1, 1, -2, 2]
            .into_iter()
            .map(|by| step + by)
            .find(|step| self.in_chord(bar, *step))
            .unwrap_or(step)
    }
}

/// A note of a tune.
#[derive(Clone, Copy, Debug)]
pub struct Sung {
    /// Sixteenths from the start of its bar.
    pub at: usize,
    pub long: usize,
    /// Step of the scale.
    pub step: i32,
}

/// Which sixteenths of a bar a tune's notes start on.
pub type Rhythm = &'static str;

/// A tune of eight bars. The same small idea comes back over each chord, which
/// is what makes it stick, and it comes to rest in the fourth and eighth bar.
pub fn tune(
    harmony: &Harmony,
    rhythms: &[Rhythm],
    centre: i32,
    rng: &mut Rng,
) -> [Vec<Sung>; TUNE] {
    let mut idea = |rhythm: Rhythm| {
        let mut place = 0i32;
        rhythm
            .bytes()
            .enumerate()
            .filter(|(_, mark)| *mark != b'.')
            .map(|(at, _)| {
                let sung = (at, place);
                // Mostly small steps, turning back when it strays.
                let step = [-2, -1, -1, 1, 1, 2, 3][rng.below(7)];
                place += if (place + step).abs() > 4 {
                    -step
                } else {
                    step
                };
                sung
            })
            .collect::<Vec<_>>()
    };
    let first = idea(rhythms[0]);
    let second = idea(rhythms[1]);
    let rest = idea(rhythms[2]);
    std::array::from_fn(|bar| {
        let idea = match bar % 4 {
            0 | 2 => &first,
            1 => &second,
            _ => &rest,
        };
        let resting = bar % 4 == 3;
        let home = harmony.nearest_in_chord(bar, centre + [0, 1, 2, 0][bar % 4]);
        let mut notes: Vec<Sung> = Vec::new();
        for (i, (at, place)) in idea.iter().enumerate() {
            let until = idea.get(i + 1).map_or(STEPS, |next| next.0);
            let mut step = home + place;
            let last = i + 1 == idea.len();
            if at % 4 == 0 || (resting && last) || until - at > 3 {
                step = harmony.nearest_in_chord(bar, step);
            }
            notes.push(Sung {
                at: *at,
                long: until - at,
                step,
            });
        }
        notes
    })
}
