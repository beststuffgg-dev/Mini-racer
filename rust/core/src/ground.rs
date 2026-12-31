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

/// How tyres behave on a surface.
#[derive(Clone, Copy, Debug)]
pub struct Surface {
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
}

pub const GRAVEL: Surface = Surface {
    grip: 1.0,
    peak_slip: 0.2,
    slide: 0.92,
    rolling: 0.022,
    bumps: 0.012,
    dust: 1.0,
    prints: 1.0,
    leaves: 0.0,
};
pub const DIRT: Surface = Surface {
    grip: 0.9,
    peak_slip: 0.23,
    slide: 0.93,
    rolling: 0.03,
    bumps: 0.02,
    dust: 0.7,
    prints: 0.7,
    leaves: 0.0,
};
pub const TARMAC: Surface = Surface {
    grip: 1.35,
    peak_slip: 0.13,
    slide: 0.84,
    rolling: 0.013,
    bumps: 0.002,
    dust: 0.0,
    prints: 0.0,
    leaves: 0.0,
};
pub const GRASS: Surface = Surface {
    grip: 0.68,
    peak_slip: 0.26,
    slide: 0.92,
    rolling: 0.07,
    bumps: 0.035,
    dust: 0.25,
    prints: 0.25,
    leaves: 0.0,
};

pub const SNOW: Surface = Surface {
    grip: 0.8,
    peak_slip: 0.24,
    slide: 0.94,
    rolling: 0.03,
    bumps: 0.008,
    dust: 1.0,
    prints: 1.0,
    leaves: 0.0,
};
/// Snow polished to ice by traffic. Studded tyres still find some hold.
pub const ICY_ROAD: Surface = Surface {
    grip: 0.6,
    peak_slip: 0.17,
    slide: 0.9,
    rolling: 0.012,
    bumps: 0.002,
    dust: 0.3,
    prints: 0.3,
    leaves: 0.0,
};
pub const DEEP_SNOW: Surface = Surface {
    grip: 0.62,
    peak_slip: 0.3,
    slide: 0.95,
    rolling: 0.12,
    bumps: 0.025,
    dust: 1.0,
    prints: 1.0,
    leaves: 0.0,
};
pub const LAKE_ICE: Surface = Surface {
    grip: 0.42,
    peak_slip: 0.16,
    slide: 0.9,
    rolling: 0.01,
    bumps: 0.001,
    dust: 0.12,
    prints: 0.12,
    leaves: 0.0,
};
pub const LAKE_BED: Surface = Surface {
    grip: 0.5,
    peak_slip: 0.3,
    slide: 0.95,
    rolling: 0.5,
    bumps: 0.03,
    dust: 0.0,
    prints: 0.0,
    leaves: 0.0,
};

/// Spring: rain has settled the dust, and firm gravel still grips well.
pub const DAMP_GRAVEL: Surface = Surface {
    grip: 0.95,
    peak_slip: 0.2,
    slide: 0.92,
    rolling: 0.024,
    bumps: 0.011,
    dust: 0.45,
    prints: 0.7,
    leaves: 0.0,
};
pub const WET_TARMAC: Surface = Surface {
    grip: 1.12,
    peak_slip: 0.14,
    slide: 0.82,
    rolling: 0.015,
    bumps: 0.002,
    dust: 0.25,
    prints: 0.0,
    leaves: 0.0,
};
/// Water lying on the road drags at the wheels and lets them slide.
pub const PUDDLE: Surface = Surface {
    grip: 0.62,
    peak_slip: 0.2,
    slide: 0.9,
    rolling: 0.075,
    bumps: 0.003,
    dust: 1.0,
    prints: 0.0,
    leaves: 0.0,
};
/// What dirt sections turn into in the wet seasons.
pub const MUD: Surface = Surface {
    grip: 0.8,
    peak_slip: 0.27,
    slide: 0.94,
    rolling: 0.045,
    bumps: 0.018,
    dust: 0.5,
    prints: 1.0,
    leaves: 0.0,
};
pub const WET_GRASS: Surface = Surface {
    grip: 0.6,
    peak_slip: 0.27,
    slide: 0.92,
    rolling: 0.075,
    bumps: 0.035,
    dust: 0.25,
    prints: 0.4,
    leaves: 0.0,
};
/// A wet layer of leaves over whatever is below.
pub const FALLEN_LEAVES: Surface = Surface {
    grip: 0.68,
    peak_slip: 0.24,
    slide: 0.93,
    rolling: 0.035,
    bumps: 0.01,
    dust: 0.25,
    prints: 0.12,
    leaves: 1.0,
};

impl Surface {
    fn mix(self, other: Surface, t: f32) -> Surface {
        Surface {
            grip: lerp(self.grip, other.grip, t),
            peak_slip: lerp(self.peak_slip, other.peak_slip, t),
            slide: lerp(self.slide, other.slide, t),
            rolling: lerp(self.rolling, other.rolling, t),
            bumps: lerp(self.bumps, other.bumps, t),
            dust: lerp(self.dust, other.dust, t),
            prints: lerp(self.prints, other.prints, t),
            leaves: lerp(self.leaves, other.leaves, t),
        }
    }
}

/// Everything known about the ground at one spot.
#[derive(Clone, Copy, Debug)]
pub struct Ground {
    pub height: f32,
    /// Distance from the road's centre line, at most [`ROAD_REACH`](crate::track::ROAD_REACH).
    pub distance: f32,
    pub half_width: f32,
    pub tarmac: f32,
    pub dirt: f32,
    /// How much of the spot lies under water in spring or fallen leaves in
    /// autumn, 0 to 1.
    pub cover: f32,
    /// 0 on land, rising to 1 a few metres out on the lake.
    pub lake: f32,
    pub season: Season,
}

/// The road's own surface. In winter the sealed sections are the icy ones.
pub(crate) fn road_surface(season: Season, tarmac: f32, dirt: f32) -> Surface {
    match season {
        Season::Spring => DAMP_GRAVEL.mix(MUD, dirt).mix(WET_TARMAC, tarmac),
        Season::Summer => GRAVEL.mix(DIRT, dirt).mix(TARMAC, tarmac),
        Season::Autumn => GRAVEL.mix(MUD, dirt).mix(TARMAC, tarmac),
        Season::Winter => SNOW.mix(ICY_ROAD, tarmac),
    }
}

impl Ground {
    pub fn surface(&self) -> Surface {
        let road = road_surface(self.season, self.tarmac, self.dirt);
        let (verge, cover, lake) = match self.season {
            Season::Spring => (WET_GRASS, PUDDLE, LAKE_BED),
            Season::Summer => (GRASS, GRASS, LAKE_BED),
            Season::Autumn => (WET_GRASS, FALLEN_LEAVES, LAKE_BED),
            Season::Winter => (DEEP_SNOW, DEEP_SNOW, LAKE_ICE),
        };
        let edge = self.half_width;
        road.mix(verge, smoothstep(edge - 0.2, edge + 0.6, self.distance))
            .mix(cover, self.cover)
            .mix(lake, smoothstep(0.0, 0.3, self.lake))
    }
}
