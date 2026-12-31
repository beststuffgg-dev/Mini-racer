//! Seasons, and what the ground is made of in each.

use crate::{lerp, smoothstep};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Season {
    /// Just after a shower: puddles, blossom and fresh leaves.
    Spring,
    #[default]
    Summer,
    /// Misty late afternoon: golden trees and fallen leaves.
    Autumn,
    /// Evening: snow and ice.
    Winter,
}

impl Season {
    pub const ALL: [Season; 4] = [
        Season::Spring,
        Season::Summer,
        Season::Autumn,
        Season::Winter,
    ];
}

/// Kinds of ground that tyres are made for: dry and wet tarmac, loose ground,
/// soft ground, snow and ice.
pub const KINDS: usize = 6;
const DRY: [f32; KINDS] = [1.0, 0.0, 0.0, 0.0, 0.0, 0.0];
const WET: [f32; KINDS] = [0.0, 1.0, 0.0, 0.0, 0.0, 0.0];
const LOOSE: [f32; KINDS] = [0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
const SOFT: [f32; KINDS] = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0];
const SNOWY: [f32; KINDS] = [0.0, 0.0, 0.0, 0.0, 1.0, 0.0];
const ICY: [f32; KINDS] = [0.0, 0.0, 0.0, 0.0, 0.0, 1.0];

/// How tyres behave on a surface.
#[derive(Clone, Copy, Debug)]
pub struct Surface {
    /// How much it is of each kind of ground, as shares of 1.
    pub kind: [f32; KINDS],
    pub grip: f32,
    /// Sideways slip (tangent of the slip angle) at which grip peaks.
    pub peak_slip: f32,
    /// Share of peak grip left in a full slide.
    pub slide: f32,
    pub rolling: f32,
    /// Height of small bumps.
    pub bumps: f32,
    /// How much dust it throws up, 0 to 1.
    pub dust: f32,
    /// How deep a tyre marks it, 0 to 1.
    pub prints: f32,
    /// How thick loose leaves lie on it, 0 to 1.
    pub leaves: f32,
    /// Standing water, which lifts tyres off the road at speed.
    pub water: f32,
    /// Drumming of joints and stones set in the road.
    pub rumble: f32,
}

pub const GRAVEL: Surface = Surface {
    kind: LOOSE,
    grip: 1.0,
    peak_slip: 0.2,
    slide: 0.92,
    rolling: 0.022,
    bumps: 0.012,
    dust: 1.0,
    prints: 1.0,
    leaves: 0.0,
    water: 0.0,
    rumble: 0.0,
};
pub const DIRT: Surface = Surface {
    kind: LOOSE,
    grip: 0.9,
    peak_slip: 0.23,
    slide: 0.93,
    rolling: 0.03,
    bumps: 0.02,
    dust: 0.7,
    prints: 0.7,
    leaves: 0.0,
    water: 0.0,
    rumble: 0.0,
};
pub const TARMAC: Surface = Surface {
    kind: DRY,
    grip: 1.35,
    peak_slip: 0.13,
    slide: 0.84,
    rolling: 0.013,
    bumps: 0.002,
    dust: 0.0,
    prints: 0.0,
    leaves: 0.0,
    water: 0.0,
    rumble: 0.0,
};
pub const GRASS: Surface = Surface {
    kind: SOFT,
    grip: 0.68,
    peak_slip: 0.26,
    slide: 0.92,
    rolling: 0.07,
    bumps: 0.035,
    dust: 0.25,
    prints: 0.25,
    leaves: 0.0,
    water: 0.0,
    rumble: 0.0,
};

pub const SNOW: Surface = Surface {
    kind: SNOWY,
    grip: 0.8,
    peak_slip: 0.24,
    slide: 0.94,
    rolling: 0.03,
    bumps: 0.008,
    dust: 1.0,
    prints: 1.0,
    leaves: 0.0,
    water: 0.0,
    rumble: 0.0,
};
/// Snow polished to ice by traffic. Studded tyres still find some hold.
pub const ICY_ROAD: Surface = Surface {
    kind: ICY,
    grip: 0.6,
    peak_slip: 0.17,
    slide: 0.9,
    rolling: 0.012,
    bumps: 0.002,
    dust: 0.3,
    prints: 0.3,
    leaves: 0.0,
    water: 0.0,
    rumble: 0.0,
};
pub const DEEP_SNOW: Surface = Surface {
    kind: SNOWY,
    grip: 0.62,
    peak_slip: 0.3,
    slide: 0.95,
    rolling: 0.12,
    bumps: 0.025,
    dust: 1.0,
    prints: 1.0,
    leaves: 0.0,
    water: 0.0,
    rumble: 0.0,
};
pub const LAKE_ICE: Surface = Surface {
    kind: ICY,
    grip: 0.42,
    peak_slip: 0.16,
    slide: 0.9,
    rolling: 0.01,
    bumps: 0.001,
    dust: 0.12,
    prints: 0.12,
    leaves: 0.0,
    water: 0.0,
    rumble: 0.0,
};
pub const LAKE_BED: Surface = Surface {
    kind: SOFT,
    grip: 0.5,
    peak_slip: 0.3,
    slide: 0.95,
    rolling: 0.5,
    bumps: 0.03,
    dust: 0.0,
    prints: 0.0,
    leaves: 0.0,
    water: 0.0,
    rumble: 0.0,
};

/// Spring: rain has settled the dust, and firm gravel still grips well.
pub const DAMP_GRAVEL: Surface = Surface {
    kind: LOOSE,
    grip: 0.95,
    peak_slip: 0.2,
    slide: 0.92,
    rolling: 0.024,
    bumps: 0.011,
    dust: 0.45,
    prints: 0.7,
    leaves: 0.0,
    water: 0.0,
    rumble: 0.0,
};
pub const WET_TARMAC: Surface = Surface {
    kind: WET,
    grip: 1.12,
    peak_slip: 0.14,
    slide: 0.82,
    rolling: 0.015,
    bumps: 0.002,
    dust: 0.25,
    prints: 0.0,
    leaves: 0.0,
    water: 0.0,
    rumble: 0.0,
};
/// Width of the kerbs, on the inside of the road's edge.
pub const KERB_WIDTH: f32 = 0.85;
/// Painted ridges along the edge of a corner. They shake the car.
pub const KERB: Surface = Surface {
    kind: DRY,
    grip: 1.15,
    peak_slip: 0.15,
    slide: 0.86,
    rolling: 0.03,
    bumps: 0.02,
    dust: 0.0,
    prints: 0.0,
    leaves: 0.0,
    water: 0.0,
    rumble: 1.0,
};
/// Old stone setts: hard, but polished and uneven.
pub const COBBLES: Surface = Surface {
    kind: DRY,
    grip: 1.14,
    peak_slip: 0.15,
    slide: 0.86,
    rolling: 0.018,
    bumps: 0.011,
    dust: 0.05,
    prints: 0.0,
    leaves: 0.0,
    water: 0.0,
    rumble: 1.0,
};
pub const WET_COBBLES: Surface = Surface {
    kind: WET,
    grip: 0.9,
    slide: 0.8,
    dust: 0.25,
    ..COBBLES
};
/// Deep and loose: it drags at the wheels and gives way in corners.
pub const SAND: Surface = Surface {
    kind: LOOSE,
    grip: 0.92,
    peak_slip: 0.23,
    slide: 0.95,
    rolling: 0.055,
    bumps: 0.014,
    dust: 1.0,
    prints: 1.0,
    leaves: 0.0,
    water: 0.0,
    rumble: 0.0,
};
/// Rain packs sand down, which makes it easier to drive on.
pub const DAMP_SAND: Surface = Surface {
    grip: 0.96,
    rolling: 0.042,
    dust: 0.4,
    ..SAND
};
/// City streets are cleared and salted, which leaves them wet but not icy.
pub const SALTED_ROAD: Surface = Surface {
    grip: 0.98,
    peak_slip: 0.16,
    ..WET_TARMAC
};
/// Wet paving stones.
pub const PAVEMENT: Surface = Surface {
    grip: 1.02,
    rolling: 0.02,
    bumps: 0.005,
    rumble: 0.35,
    ..WET_TARMAC
};
/// Speeds at which tyres begin to float on water, and at which they do so
/// completely, in metres per second.
const AQUAPLANING: (f32, f32) = (17.0, 33.0);
/// Water lying on the road drags at the wheels and lets them slide.
pub const PUDDLE: Surface = Surface {
    kind: WET,
    grip: 0.62,
    peak_slip: 0.2,
    slide: 0.9,
    rolling: 0.075,
    bumps: 0.003,
    dust: 1.0,
    prints: 0.0,
    leaves: 0.0,
    water: 1.0,
    rumble: 0.0,
};
/// What dirt sections turn into in the wet seasons.
pub const MUD: Surface = Surface {
    kind: SOFT,
    grip: 0.8,
    peak_slip: 0.27,
    slide: 0.94,
    rolling: 0.045,
    bumps: 0.018,
    dust: 0.5,
    prints: 1.0,
    leaves: 0.0,
    water: 0.0,
    rumble: 0.0,
};
pub const WET_GRASS: Surface = Surface {
    kind: SOFT,
    grip: 0.6,
    peak_slip: 0.27,
    slide: 0.92,
    rolling: 0.075,
    bumps: 0.035,
    dust: 0.25,
    prints: 0.4,
    leaves: 0.0,
    water: 0.0,
    rumble: 0.0,
};
/// A wet layer of leaves over whatever is below.
pub const FALLEN_LEAVES: Surface = Surface {
    kind: WET,
    grip: 0.68,
    peak_slip: 0.24,
    slide: 0.93,
    rolling: 0.035,
    bumps: 0.01,
    dust: 0.25,
    prints: 0.12,
    leaves: 1.0,
    water: 0.0,
    rumble: 0.0,
};

impl Surface {
    /// The surface as a tyre meets it at `speed`: fast tyres ride up onto
    /// standing water instead of cutting through it.
    pub fn at_speed(self, speed: f32) -> Surface {
        let floating = self.water * smoothstep(AQUAPLANING.0, AQUAPLANING.1, speed);
        Surface {
            grip: self.grip * (1.0 - 0.5 * floating),
            ..self
        }
    }

    /// Grip of tyres with this hold on each kind of ground.
    pub fn grip_of(&self, tyres: &[f32; KINDS]) -> f32 {
        let suits: f32 = self.kind.iter().zip(tyres).map(|(a, b)| a * b).sum();
        self.grip * suits
    }

    fn mix(self, other: Surface, t: f32) -> Surface {
        Surface {
            kind: std::array::from_fn(|i| lerp(self.kind[i], other.kind[i], t)),
            grip: lerp(self.grip, other.grip, t),
            peak_slip: lerp(self.peak_slip, other.peak_slip, t),
            slide: lerp(self.slide, other.slide, t),
            rolling: lerp(self.rolling, other.rolling, t),
            bumps: lerp(self.bumps, other.bumps, t),
            dust: lerp(self.dust, other.dust, t),
            prints: lerp(self.prints, other.prints, t),
            leaves: lerp(self.leaves, other.leaves, t),
            water: lerp(self.water, other.water, t),
            rumble: lerp(self.rumble, other.rumble, t),
        }
    }
}

/// What a road is made of, as shares of the whole. The rest is gravel.
#[derive(Clone, Copy, Debug, Default)]
pub struct Paving {
    pub tarmac: f32,
    pub cobbles: f32,
    pub dirt: f32,
    pub sand: f32,
}

impl Paving {
    pub fn lerp(self, other: Paving, t: f32) -> Paving {
        Paving {
            tarmac: lerp(self.tarmac, other.tarmac, t),
            cobbles: lerp(self.cobbles, other.cobbles, t),
            dirt: lerp(self.dirt, other.dirt, t),
            sand: lerp(self.sand, other.sand, t),
        }
    }

    /// Share that is sealed. In winter these are the icy sections.
    pub fn hard(self) -> f32 {
        self.tarmac + self.cobbles
    }

    fn surface(self, season: Season) -> Surface {
        let (gravel, dirt, sand, cobbles, tarmac) = match season {
            Season::Spring => (DAMP_GRAVEL, MUD, DAMP_SAND, WET_COBBLES, WET_TARMAC),
            Season::Summer => (GRAVEL, DIRT, SAND, COBBLES, TARMAC),
            Season::Autumn => (GRAVEL, MUD, DAMP_SAND, COBBLES, TARMAC),
            Season::Winter => return SNOW.mix(ICY_ROAD, self.hard()),
        };
        gravel
            .mix(dirt, self.dirt)
            .mix(sand, self.sand)
            .mix(cobbles, self.cobbles)
            .mix(tarmac, self.tarmac)
    }
}

/// Everything known about the ground at one spot.
#[derive(Clone, Copy, Debug)]
pub struct Ground {
    pub height: f32,
    /// Distance from the road's centre line, at most [`ROAD_REACH`](crate::track::ROAD_REACH).
    pub distance: f32,
    pub half_width: f32,
    pub paving: Paving,
    /// Whether the road has kerbs here, 0 to 1.
    pub kerb: f32,
    /// How much of the spot lies under water in spring or fallen leaves in
    /// autumn, 0 to 1.
    pub cover: f32,
    /// 0 on land, rising to 1 a few metres out on the lake.
    pub lake: f32,
    pub season: Season,
    /// Whether it is paved all over.
    pub city: bool,
}

impl Ground {
    pub fn surface(&self) -> Surface {
        if self.city {
            return self.street();
        }
        let road = self.paving.surface(self.season);
        let (verge, cover, lake) = match self.season {
            Season::Spring => (WET_GRASS, PUDDLE, LAKE_BED),
            Season::Summer => (GRASS, GRASS, LAKE_BED),
            Season::Autumn => (WET_GRASS, FALLEN_LEAVES, LAKE_BED),
            Season::Winter => (DEEP_SNOW, DEEP_SNOW, LAKE_ICE),
        };
        let edge = self.half_width;
        // Snow buries kerbs.
        let kerb = if self.season == Season::Winter {
            0.0
        } else {
            self.kerb
                * smoothstep(
                    edge - KERB_WIDTH - 0.1,
                    edge - KERB_WIDTH + 0.1,
                    self.distance,
                )
        };
        let road = road.mix(KERB, kerb);
        road.mix(verge, smoothstep(edge - 0.2, edge + 0.6, self.distance))
            .mix(cover, self.cover)
            .mix(lake, smoothstep(0.0, 0.3, self.lake))
    }
    fn street(&self) -> Surface {
        let (road, cover) = match self.season {
            Season::Spring => (WET_TARMAC, PUDDLE),
            Season::Summer => (WET_TARMAC, WET_TARMAC),
            Season::Autumn => (WET_TARMAC, FALLEN_LEAVES),
            Season::Winter => (SALTED_ROAD, SALTED_ROAD),
        };
        let edge = self.half_width;
        road.mix(PAVEMENT, smoothstep(edge - 0.1, edge + 0.1, self.distance))
            .mix(cover, self.cover)
    }
}
