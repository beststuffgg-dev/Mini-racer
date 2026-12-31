//! What each station plays: its instruments, and who does what in each part of
//! a song.

use super::score::{Chords, DORIAN, MAJOR, MINOR, MIXOLYDIAN, Rhythm, STEPS, Scale};
use super::synth::{Drum, Kit, Patch, Wave};
use super::{Part, Player, Station};

/// What a station's songs have in common.
pub struct Style {
    /// Beats a minute, slowest and fastest.
    pub tempo: (f32, f32),
    /// How late every second sixteenth comes, as a share of one.
    pub swing: f32,
    pub scale: Scale,
    pub chords: &'static [Chords],
    /// Notes in a chord.
    pub rich: usize,
    /// Rhythms of the main tune: the idea, its answer, and the rest.
    pub rhythms: &'static [[Rhythm; 3]],
    pub kit: Kit,
    /// How far the kick pushes everything else down.
    pub pump: f32,
    /// Evens out how loud the stations are.
    pub level: f32,
    /// Halves of the songs' names.
    pub names: (&'static [&'static str], &'static [&'static str]),
}

const BASE: Patch = Patch {
    level: 0.34,
    release: 0.04,
    ..Patch::PLAIN
};

impl Station {
    pub fn style(self) -> &'static Style {
        match self {
            Station::Afterglow => &AFTERGLOW,
            Station::Warehouse => &WAREHOUSE,
            Station::BigFish => &BIG_FISH,
            Station::Redline => &REDLINE,
            Station::Breakneck => &BREAKNECK,
            Station::CoinOp => &COIN_OP,
        }
    }

    /// Plays one bar, the `i`th of its part.
    pub(super) fn arrange(self, player: &mut Player, part: Part, i: usize) {
        match self {
            Station::Afterglow => afterglow(player, part, i),
            Station::Warehouse => warehouse(player, part, i),
            Station::BigFish => big_fish(player, part, i),
            Station::Redline => redline(player, part, i),
            Station::Breakneck => breakneck(player, part, i),
            Station::CoinOp => coin_op(player, part, i),
        }
    }
}

const AFTERGLOW: Style = Style {
    tempo: (112.0, 124.0),
    swing: 0.0,
    scale: MINOR,
    chords: &[[0, 5, 2, 6], [5, 6, 0, 2], [0, 2, 6, 5], [5, 2, 6, 0]],
    rich: 3,
    rhythms: &[
        ["x.....x.x...x...", "x.....x.x.x.....", "x...x...x......."],
        ["x..x..x...x.x...", "x..x..x.........", "x.......x......."],
        ["....x.x.x..x..x.", "....x.x.x.......", "x.....x.x......."],
    ],
    kit: Kit {
        kick: 48.0,
        boom: 0.13,
        snare: 178.0,
        snap: 0.13,
        crunch: 1,
    },
    pump: 0.45,
    level: 0.72,
    names: (
        &[
            "Neon", "Midnight", "Chrome", "Sunset", "Electric", "Laser", "Violet", "Turbo",
        ],
        &[
            "Runner",
            "Boulevard",
            "Horizon",
            "Summer",
            "Mirage",
            "Coast",
            "Skyline",
            "Overdrive",
        ],
    ),
};

fn afterglow(player: &mut Player, part: Part, i: usize) {
    const BASS: Patch = Patch {
        stack: &[1.0, 1.006],
        decay: 0.16,
        sustain: 0.35,
        cutoff: 420.0,
        sweep: 2.2,
        sweep_time: 0.09,
        resonance: 0.35,
        ..BASE
    };
    const PAD: Patch = Patch {
        stack: &[1.0, 1.007, 0.5],
        attack: 0.12,
        sustain: 0.9,
        release: 0.35,
        cutoff: 1500.0,
        level: 0.14,
        echo: 0.35,
        wide: 0.8,
        ..Patch::PLAIN
    };
    const ARP: Patch = Patch {
        wave: Wave::Pulse(0.3),
        decay: 0.12,
        sustain: 0.0,
        cutoff: 1600.0,
        sweep: 1.8,
        level: 0.12,
        echo: 0.4,
        ..Patch::PLAIN
    };
    const LEAD: Patch = Patch {
        stack: &[1.0, 1.005, 0.996],
        attack: 0.012,
        sustain: 0.75,
        release: 0.12,
        cutoff: 3400.0,
        vibrato: 0.007,
        level: 0.2,
        echo: 0.5,
        ..Patch::PLAIN
    };
    let full = part == Part::Chorus;
    if !matches!(part, Part::Break) && !(part == Part::Intro && i < 2) {
        player.drums(Drum::Kick, "X...X...X...X...", 0.95);
        player.drums(Drum::Snare, "....X.......X...", 0.75);
        player.drums(
            Drum::Hat,
            if full {
                "x.ooxoo.x.ooxooo"
            } else {
                "..x...x...x...x."
            },
            0.3,
        );
    }
    player.bass(
        match part {
            Part::Break => "0...............",
            Part::Verse => ".000.000.000.080",
            _ => ".008.008.008.088",
        },
        &BASS,
        0.8,
    );
    player.chords("x---------------", &PAD, 66, 1.0);
    if part != Part::Verse || i >= 4 {
        player.arpeggio("x.xxx.xxx.xxx.xx", &ARP, 74, 0.8);
    }
    match part {
        Part::Chorus => player.sing(i, &LEAD, 0, 1.0),
        Part::Verse => player.hum(i, &LEAD, 0, 0.55),
        _ => {}
    }
}

const WAREHOUSE: Style = Style {
    tempo: (123.0, 128.0),
    swing: 0.12,
    scale: DORIAN,
    chords: &[[0, 3, 0, 4], [5, 4, 0, 2], [0, 2, 3, 4], [0, 6, 3, 4]],
    rich: 4,
    rhythms: &[
        ["x..x..x...x.....", "x..x..x...x.x...", "x..x..x........."],
        ["..x..x..x...x...", "..x..x..x.......", "..x...x.x......."],
    ],
    kit: Kit {
        kick: 50.0,
        boom: 0.15,
        snare: 190.0,
        snap: 0.08,
        crunch: 1,
    },
    pump: 0.62,
    level: 0.62,
    names: (
        &[
            "Lift", "Feel", "Higher", "Weekend", "Keep", "Loading", "Four", "Bright",
        ],
        &[
            "Me Up",
            "The Floor",
            "Again",
            "All Night",
            "Moving",
            "Together",
            "Bay",
            "Lights",
        ],
    ),
};

fn warehouse(player: &mut Player, part: Part, i: usize) {
    const BASS: Patch = Patch {
        wave: Wave::Pulse(0.5),
        decay: 0.14,
        sustain: 0.4,
        cutoff: 380.0,
        sweep: 1.8,
        sweep_time: 0.07,
        resonance: 0.3,
        level: 0.4,
        ..BASE
    };
    const PIANO: Patch = Patch {
        wave: Wave::Bell(1.6, 1.0),
        stack: &[1.0, 2.001],
        decay: 0.35,
        sustain: 0.12,
        release: 0.09,
        cutoff: 5200.0,
        level: 0.23,
        echo: 0.18,
        wide: 0.45,
        ..Patch::PLAIN
    };
    const STRINGS: Patch = Patch {
        stack: &[1.0, 1.006, 2.0],
        attack: 0.2,
        sustain: 0.9,
        release: 0.3,
        cutoff: 1900.0,
        level: 0.12,
        echo: 0.4,
        wide: 0.8,
        ..Patch::PLAIN
    };
    const LEAD: Patch = Patch {
        wave: Wave::Pulse(0.25),
        stack: &[1.0, 1.004],
        decay: 0.16,
        sustain: 0.3,
        cutoff: 2400.0,
        sweep: 1.4,
        level: 0.17,
        echo: 0.5,
        ..Patch::PLAIN
    };
    let still = part == Part::Break;
    if !still {
        player.drums(Drum::Kick, "X...X...X...X...", 1.0);
        player.drums(Drum::Clap, "....X.......X...", 0.62);
        player.drums(Drum::OpenHat, "..x...x...x...x.", 0.3);
        if part != Part::Intro {
            player.drums(Drum::Shaker, "xoxoxoxoxoxoxoxo", 0.22);
        }
        player.bass(
            if part == Part::Chorus {
                "..0..0.8..0..7.8"
            } else {
                "..0...0...0..08."
            },
            &BASS,
            0.85,
        );
    }
    if part != Part::Intro || i >= 2 {
        let rhythm = if i.is_multiple_of(2) {
            "x..x..x...x..x.."
        } else {
            "x..x..x..x..x..."
        };
        player.chords(rhythm, &PIANO, 65, if still { 1.3 } else { 1.0 });
    }
    if matches!(part, Part::Chorus | Part::Break) {
        player.chords("x---------------", &STRINGS, 72, 1.0);
    }
    match part {
        Part::Chorus => player.sing(i, &LEAD, 0, 1.0),
        Part::Verse if i >= 4 => player.hum(i, &LEAD, 0, 0.6),
        _ => {}
    }
}

const BIG_FISH: Style = Style {
    tempo: (104.0, 114.0),
    swing: 0.2,
    scale: MIXOLYDIAN,
    chords: &[[0, 0, 3, 0], [0, 3, 0, 4], [0, 6, 3, 0], [0, 3, 6, 4]],
    rich: 4,
    rhythms: &[
        ["x.xx..x...x..x..", "x.xx..x.........", "..x..x..x......."],
        ["..x.x..x..x.x...", "..x.x..x........", "x..x..x........."],
        ["x..x..x.x..x....", "....x.x.x..x....", "x..x..x........."],
    ],
    kit: Kit {
        kick: 56.0,
        boom: 0.08,
        snare: 205.0,
        snap: 0.075,
        crunch: 1,
    },
    pump: 0.15,
    level: 0.84,
    names: (
        &[
            "Hot", "Greasy", "Double", "Slippery", "Brass", "Lucky", "Rubber", "Funky",
        ],
        &[
            "Gravel", "Elbow", "Clutch", "Pocket", "Sauce", "Gearbox", "Shuffle", "Biscuit",
        ],
    ),
};

fn big_fish(player: &mut Player, part: Part, i: usize) {
    const SLAP: Patch = Patch {
        stack: &[1.0, 2.0],
        decay: 0.17,
        sustain: 0.15,
        cutoff: 520.0,
        sweep: 3.2,
        sweep_time: 0.035,
        resonance: 0.4,
        level: 0.44,
        ..BASE
    };
    const CLAV: Patch = Patch {
        wave: Wave::Pulse(0.18),
        decay: 0.07,
        sustain: 0.0,
        cutoff: 1300.0,
        sweep: 1.7,
        sweep_time: 0.05,
        resonance: 0.55,
        level: 0.12,
        ..Patch::PLAIN
    };
    const ORGAN: Patch = Patch {
        wave: Wave::Bell(0.5, 2.0),
        stack: &[1.0, 2.0, 3.0],
        attack: 0.02,
        sustain: 0.9,
        release: 0.08,
        cutoff: 3600.0,
        vibrato: 0.004,
        level: 0.07,
        echo: 0.2,
        wide: 0.4,
        ..Patch::PLAIN
    };
    const BRASS: Patch = Patch {
        stack: &[1.0, 1.006, 0.995],
        attack: 0.022,
        decay: 0.18,
        sustain: 0.6,
        release: 0.07,
        cutoff: 1700.0,
        sweep: 1.2,
        sweep_time: 0.12,
        level: 0.13,
        echo: 0.16,
        wide: 0.35,
        ..Patch::PLAIN
    };
    const HORN: Patch = Patch {
        stack: &[1.0, 1.004],
        attack: 0.02,
        sustain: 0.7,
        cutoff: 2300.0,
        sweep: 0.8,
        vibrato: 0.006,
        level: 0.24,
        echo: 0.22,
        ..Patch::PLAIN
    };
    let odd = i % 2 == 1;
    if part != Part::Break {
        player.drums(
            Drum::Kick,
            if odd {
                "X..x..X....x...."
            } else {
                "X.....X...x....."
            },
            0.95,
        );
        player.drums(Drum::Snare, "....X..o.o..X..o", 0.7);
        player.drums(Drum::Hat, "xoxoxoxoxoxoxo.o", 0.3);
        player.drums(Drum::OpenHat, "..............x.", 0.25);
    } else {
        player.drums(Drum::Clap, "....X.......X...", 0.5);
        player.drums(Drum::Cowbell, "x..x..x...x.x...", 0.2);
    }
    player.bass(
        if odd {
            "0..0..8.07..5.7."
        } else {
            "0..8..0...7.8..."
        },
        &SLAP,
        0.75,
    );
    player.chords("..xo..xo.oxo..xo", &CLAV, 67, 1.0);
    match part {
        Part::Chorus => {
            player.chords("x---------------", &ORGAN, 66, 0.8);
            player.sing(i, &HORN, 0, 1.0);
            if odd {
                player.chords("..........x.x...", &BRASS, 70, 1.0);
            }
        }
        Part::Verse if i >= 4 => player.hum(i, &HORN, 0, 0.6),
        Part::Break => player.chords("x..x....x.......", &BRASS, 70, 0.9),
        _ => {}
    }
}

const REDLINE: Style = Style {
    tempo: (146.0, 164.0),
    swing: 0.0,
    scale: MAJOR,
    chords: &[[0, 4, 5, 3], [0, 3, 5, 4], [5, 3, 0, 4], [0, 3, 0, 4]],
    rich: 3,
    rhythms: &[
        ["x...x.x.x...x...", "x...x.x.x.......", "x...x...x......."],
        ["x.x.x...x.x.....", "x.x.x...x.......", "x.....x.x......."],
    ],
    kit: Kit {
        kick: 58.0,
        boom: 0.09,
        snare: 192.0,
        snap: 0.1,
        crunch: 1,
    },
    pump: 0.1,
    level: 0.72,
    names: (
        &[
            "Full", "Flat", "Burning", "Loose", "Broken", "Last", "Loud", "Wide",
        ],
        &[
            "Throttle",
            "Out",
            "Rubber",
            "Gravel",
            "Radio",
            "Lap",
            "Open Road",
            "Exhaust",
        ],
    ),
};

fn redline(player: &mut Player, part: Part, i: usize) {
    const BASS: Patch = Patch {
        decay: 0.25,
        sustain: 0.6,
        cutoff: 750.0,
        sweep: 1.0,
        drive: 1.2,
        level: 0.27,
        ..BASE
    };
    // A fifth and an octave in one string of wire, so that they growl.
    const GUITAR: Patch = Patch {
        stack: &[1.0, 1.4983, 2.004],
        decay: 0.5,
        sustain: 0.75,
        release: 0.05,
        cutoff: 2700.0,
        drive: 7.0,
        level: 0.11,
        echo: 0.08,
        wide: 0.9,
        ..Patch::PLAIN
    };
    const MUTED: Patch = Patch {
        decay: 0.07,
        sustain: 0.12,
        cutoff: 1500.0,
        sweep: 0.8,
        level: 0.13,
        ..GUITAR
    };
    const LEAD: Patch = Patch {
        stack: &[1.0, 1.003],
        attack: 0.008,
        sustain: 0.85,
        release: 0.1,
        cutoff: 3300.0,
        drive: 4.0,
        vibrato: 0.01,
        level: 0.15,
        echo: 0.35,
        ..Patch::PLAIN
    };
    let odd = i % 2 == 1;
    match part {
        Part::Break => {
            player.drums(Drum::Kick, "X.......X.......", 0.9);
            player.drums(Drum::LowTom, "x.x.x.x.x.x.x.x.", 0.4);
        }
        Part::Intro if i < 2 => player.drums(Drum::Hat, "x...x...x...x...", 0.4),
        _ => {
            player.drums(
                Drum::Kick,
                if odd {
                    "X.X.....X.X....."
                } else {
                    "X.....X.X......."
                },
                0.95,
            );
            player.drums(Drum::Snare, "....X.......X...", 0.85);
            if part == Part::Chorus {
                player.drums(Drum::OpenHat, "x...x...x...x...", 0.38);
            } else {
                player.drums(Drum::Hat, "x.x.x.x.x.x.x.x.", 0.4);
            }
        }
    }
    player.bass("0.0.0.0.0.0.0.0.", &BASS, 0.85);
    match part {
        Part::Verse => player.power("x.o.o.x.o.o.x.o.", &MUTED, 1.0),
        Part::Break => player.power("x---------------", &GUITAR, 0.8),
        _ => player.power("x-----x-----x-x-", &GUITAR, 1.0),
    }
    match part {
        Part::Chorus => player.sing(i, &LEAD, 0, 1.0),
        Part::Verse if i >= 4 => player.hum(i, &LEAD, 0, 0.6),
        _ => {}
    }
}

const BREAKNECK: Style = Style {
    tempo: (170.0, 176.0),
    swing: 0.06,
    scale: MINOR,
    chords: &[[0, 5, 2, 6], [0, 0, 5, 6], [5, 6, 0, 0], [0, 2, 5, 6]],
    rich: 4,
    rhythms: &[
        ["x.....x.....x...", "x.....x.........", "x.......x......."],
        ["x...x.....x.....", "x...x.....x.x...", "x...x..........."],
    ],
    kit: Kit {
        kick: 54.0,
        boom: 0.09,
        snare: 215.0,
        snap: 0.085,
        crunch: 1,
    },
    pump: 0.3,
    level: 0.68,
    names: (
        &[
            "Liquid",
            "Falling",
            "Static",
            "Blue",
            "Hyper",
            "Second",
            "Razor",
            "Weightless",
        ],
        &[
            "Motion", "Signal", "Shift", "Tunnel", "Gravity", "Pressure", "Wind", "Theory",
        ],
    ),
};

fn breakneck(player: &mut Player, part: Part, i: usize) {
    const REESE: Patch = Patch {
        stack: &[1.0, 1.012, 0.5],
        attack: 0.01,
        sustain: 0.9,
        release: 0.08,
        cutoff: 460.0,
        sweep: 1.0,
        sweep_time: 0.25,
        resonance: 0.3,
        drive: 0.8,
        level: 0.33,
        ..BASE
    };
    const PAD: Patch = Patch {
        stack: &[1.0, 1.008],
        attack: 0.25,
        sustain: 0.9,
        release: 0.5,
        cutoff: 1700.0,
        level: 0.115,
        echo: 0.5,
        wide: 0.9,
        ..Patch::PLAIN
    };
    const KEYS: Patch = Patch {
        wave: Wave::Bell(2.2, 1.0),
        stack: &[1.0, 2.0],
        decay: 0.3,
        sustain: 0.1,
        release: 0.15,
        cutoff: 5500.0,
        level: 0.12,
        echo: 0.5,
        wide: 0.5,
        ..Patch::PLAIN
    };
    const LEAD: Patch = Patch {
        wave: Wave::Pulse(0.4),
        stack: &[1.0, 1.006],
        attack: 0.015,
        sustain: 0.7,
        release: 0.15,
        cutoff: 2600.0,
        vibrato: 0.006,
        level: 0.17,
        echo: 0.55,
        ..Patch::PLAIN
    };
    if part != Part::Break && !(part == Part::Intro && i < 2) {
        player.drums(
            Drum::Kick,
            if i.is_multiple_of(2) {
                "X.........X....."
            } else {
                "X.X.......X....."
            },
            1.0,
        );
        player.drums(
            Drum::Snare,
            if i % 4 == 3 {
                "....X..o.o....X."
            } else {
                "....X..o.o..X..o"
            },
            0.8,
        );
        player.drums(Drum::Hat, "x.xox.xox.xox.xo", 0.32);
        player.bass(
            if part == Part::Chorus {
                "0-----0-8---7-5-"
            } else {
                "0---------8-----"
            },
            &REESE,
            0.95,
        );
    }
    player.chords("x---------------", &PAD, 69, 1.0);
    if part != Part::Verse {
        player.arpeggio("x..x..x..x..x.x.", &KEYS, 74, 1.0);
    }
    match part {
        Part::Chorus => player.sing(i, &LEAD, 0, 1.0),
        Part::Verse => player.hum(i, &KEYS, 7, 1.0),
        _ => {}
    }
}

const COIN_OP: Style = Style {
    tempo: (142.0, 158.0),
    swing: 0.0,
    scale: MAJOR,
    chords: &[[0, 4, 5, 3], [3, 4, 2, 5], [0, 5, 3, 4], [3, 4, 0, 0]],
    rich: 3,
    rhythms: &[
        ["x..x..x.x.x.x...", "x..x..x.x.......", "x.x.x...x......."],
        ["x.xx.xx.x...x...", "x.xx.xx.x.......", "x...x.x.x......."],
        ["x.x...x.x.x.....", "x.x...x.x.x.x...", "x..x..x........."],
    ],
    kit: Kit {
        kick: 62.0,
        boom: 0.06,
        snare: 240.0,
        snap: 0.06,
        crunch: 5,
    },
    pump: 0.0,
    level: 0.74,
    names: (
        &[
            "Extra", "Pixel", "Bonus", "Level", "Insert", "Turbo", "Super", "Secret",
        ],
        &[
            "Life",
            "Rally",
            "Stage",
            "Coin",
            "Kart",
            "Combo",
            "Boss",
            "High Score",
        ],
    ),
};

fn coin_op(player: &mut Player, part: Part, i: usize) {
    const BASS: Patch = Patch {
        wave: Wave::Triangle,
        decay: 1.0,
        sustain: 0.9,
        release: 0.01,
        cutoff: 6000.0,
        level: 0.44,
        ..BASE
    };
    const BLIP: Patch = Patch {
        wave: Wave::Pulse(0.125),
        decay: 0.05,
        sustain: 0.25,
        release: 0.01,
        cutoff: 8000.0,
        level: 0.075,
        echo: 0.12,
        ..Patch::PLAIN
    };
    const LEAD: Patch = Patch {
        wave: Wave::Pulse(0.5),
        decay: 0.3,
        sustain: 0.65,
        release: 0.02,
        cutoff: 9000.0,
        vibrato: 0.007,
        level: 0.14,
        echo: 0.25,
        ..Patch::PLAIN
    };
    const SECOND: Patch = Patch {
        wave: Wave::Pulse(0.25),
        level: 0.07,
        ..LEAD
    };
    if part != Part::Break {
        player.drums(Drum::Kick, "X..x..X.X..x..X.", 0.8);
        player.drums(Drum::Snare, "....X.......X...", 0.6);
        player.drums(Drum::Hat, "x.xxx.xxx.xxx.xx", 0.3);
    } else {
        player.drums(Drum::Hat, "x...x...x...x...", 0.3);
    }
    player.bass(
        if part == Part::Chorus {
            "0.8.0.8.0.8.0.8."
        } else {
            "0..0..8.0..0..5."
        },
        &BASS,
        0.7,
    );
    player.arpeggio("xxxxxxxxxxxxxxxx", &BLIP, 76, 1.0);
    match part {
        Part::Chorus => {
            player.sing(i, &LEAD, 0, 1.0);
            // The same tune, two steps of the scale lower.
            player.sing(i, &SECOND, -2, 1.0);
        }
        Part::Verse => player.hum(i, &LEAD, 0, 0.8),
        Part::Break if i >= STEPS / 4 => player.hum(i, &SECOND, 7, 1.2),
        _ => {}
    }
}
