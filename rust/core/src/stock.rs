//! Pictures and trees that take long to make and are the same in every race.
//! Whoever asks first makes them, on whatever thread; they are kept for later.

use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use glam::Vec2;

use crate::ground::Season;
use crate::scenery::{Species, TREE_VARIANTS};
use crate::shade::Outline;
use crate::texture::{self, GroundTexture, Image};
use crate::tree::{self, Detail, TreeMesh};
use crate::{neon, side_by_side};

macro_rules! kept {
    ($($name:ident: $what:ty = $make:path;)*) => {$(
        pub fn $name() -> &'static $what {
            static KEPT: OnceLock<$what> = OnceLock::new();
            KEPT.get_or_init($make)
        }
    )*};
}

kept! {
    gravel: GroundTexture = texture::gravel;
    tarmac: GroundTexture = texture::tarmac;
    meadow: GroundTexture = texture::meadow;
    paving: GroundTexture = texture::paving;
    bricks: GroundTexture = texture::bricks;
    snow: GroundTexture = texture::snow;
    cobbles: Image = texture::cobbles;
    noise_map: Image = texture::noise_map;
    fallen_leaves: Image = texture::fallen_leaves;
    ice_marks: Image = texture::ice_marks;
    grass_tuft: Image = texture::grass_tuft;
    flower_tuft: Image = texture::flower_tuft;
    lettering: Image = neon::lettering;
}

/// Makes the pictures that the ground of a race needs, several at a time.
pub fn mix_ground(season: Season, city: bool) {
    let mut jobs: Vec<fn()> = vec![|| {
        noise_map();
    }];
    if city {
        jobs.extend([
            (|| {
                tarmac();
            }) as fn(),
            || {
                paving();
            },
            || {
                bricks();
            },
            || {
                lettering();
            },
        ]);
    } else if season == Season::Winter {
        jobs.extend([
            (|| {
                snow();
            }) as fn(),
            || {
                ice_marks();
            },
        ]);
    } else {
        jobs.extend([
            (|| {
                gravel();
            }) as fn(),
            || {
                tarmac();
            },
            || {
                meadow();
            },
            || {
                cobbles();
            },
        ]);
    }
    if season == Season::Autumn {
        jobs.push(|| {
            fallen_leaves();
        });
    }
    side_by_side(&jobs, |job| job());
}

/// One species as it looks in a season.
pub struct Kind {
    pub species: Species,
    pub bark: Image,
    pub sprig: Image,
}

/// One tree of a species.
pub struct Shape {
    pub near: TreeMesh,
    pub middle: TreeMesh,
    pub extent: Vec2,
}

/// Every tree there is, in one season.
pub struct Woods {
    pub kinds: Vec<Kind>,
    /// All variants of the first kind, then those of the next.
    pub shapes: Vec<Shape>,
    /// What each shape looks like from far away, side by side.
    pub pictures: Image,
    pub outlines: Vec<Outline>,
}

impl Woods {
    fn grow(season: Season) -> Woods {
        let kinds = side_by_side(&Species::ALL, |&species| Kind {
            species,
            bark: tree::bark(species),
            sprig: tree::sprig(species, season),
        });
        let all: Vec<_> = kinds
            .iter()
            .flat_map(|kind| (0..TREE_VARIANTS).map(move |variant| (kind, variant)))
            .collect();
        let grown = side_by_side(&all, |&(kind, variant)| {
            let grow = |detail| TreeMesh::grow(kind.species, variant, detail, season);
            let (near, middle) = (grow(Detail::Near), grow(Detail::Middle));
            let extent = near.extent();
            let parts = [(&near.wood, &kind.bark), (&near.leaves, &kind.sprig)];
            let picture = texture::picture(&parts, extent, 96, 192);
            let outline = Outline::new(&picture, extent);
            let shape = Shape {
                near,
                middle,
                extent,
            };
            (shape, picture, outline)
        });
        let (mut shapes, mut pictures, mut outlines) = (Vec::new(), Vec::new(), Vec::new());
        for (shape, picture, outline) in grown {
            shapes.push(shape);
            pictures.push(picture);
            outlines.push(outline);
        }
        Woods {
            kinds,
            shapes,
            pictures: Image::row(&pictures),
            outlines,
        }
    }
}

/// The trees of a season. Only those asked for last are kept.
pub fn woods(season: Season) -> Arc<Woods> {
    static KEPT: Mutex<Option<(Season, Arc<Woods>)>> = Mutex::new(None);
    let mut kept = KEPT.lock().unwrap_or_else(PoisonError::into_inner);
    match &*kept {
        Some((of, woods)) if *of == season => woods.clone(),
        _ => {
            let woods = Arc::new(Woods::grow(season));
            *kept = Some((season, woods.clone()));
            woods
        }
    }
}
