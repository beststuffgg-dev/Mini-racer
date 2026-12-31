//! Writes pictures of the generated textures and trees to a folder, as PAM
//! files: `cargo run -p racer_core --example preview -- some/folder`

use std::fs;
use std::io::Write;
use std::path::Path;

use racer_core::car_model;
use racer_core::car_shape::BodyShape;
use racer_core::livery;
use racer_core::scenery::{Shrub, Species, TREE_VARIANTS};
use racer_core::texture::{self, Image};
use racer_core::track::Season;
use racer_core::tree::{self, Detail, TreeMesh};
use racer_core::wheel;

fn save(folder: &Path, name: &str, image: &Image) {
    let mut file = fs::File::create(folder.join(format!("{name}.pam"))).unwrap();
    write!(
        file,
        "P7\nWIDTH {}\nHEIGHT {}\nDEPTH 4\nMAXVAL 255\nTUPLTYPE RGB_ALPHA\nENDHDR\n",
        image.width, image.height
    )
    .unwrap();
    file.write_all(&image.rgba).unwrap();
}

fn main() {
    let folder = std::env::args().nth(1).expect("give an output folder");
    let folder = Path::new(&folder);
    fs::create_dir_all(folder).unwrap();

    for (name, ground) in [
        ("gravel", texture::gravel()),
        ("tarmac", texture::tarmac()),
        ("meadow", texture::meadow()),
        ("bark", texture::bark()),
        ("snow", texture::snow()),
    ] {
        save(folder, name, &ground.colour);
        save(folder, &format!("{name}_normal"), &ground.normal);
    }
    save(folder, "grass", &texture::grass_tuft());
    save(folder, "flowers", &texture::flower_tuft());
    save(folder, "leaves", &texture::fallen_leaves());
    save(folder, "cracks", &texture::cracks());
    save(folder, "puff", &texture::puff());
    save(folder, "cobbles", &texture::cobbles());
    for shrub in Shrub::ALL {
        let picture = tree::shrub_picture(shrub, Season::Summer);
        save(folder, &format!("{shrub:?}").to_lowercase(), &picture);
    }
    save(folder, "ice", &texture::ice_marks());

    let shape = BodyShape::rally_hatch();
    save(folder, "livery", &livery::livery(&shape));
    let mut total = 0;
    for part in car_model::body(&shape) {
        let count: usize = part.surfaces.iter().map(|(_, m)| m.triangles()).sum();
        println!("{:?}: {count} triangles", part.part);
        total += count;
    }
    let wheel: usize = wheel::wheel(&shape)
        .iter()
        .map(|(_, m)| m.triangles())
        .sum();
    println!("car: {total} triangles + 4 wheels of {wheel}");

    for (species, season) in Species::ALL
        .into_iter()
        .flat_map(|species| Season::ALL.map(|season| (species, season)))
    {
        let name = format!("{season:?}_{species:?}").to_lowercase();
        let bark = tree::bark(species);
        let sprig = tree::sprig(species, season);
        save(folder, &format!("{name}_sprig"), &sprig);
        for variant in 0..TREE_VARIANTS {
            for (detail, level) in [(Detail::Near, "near"), (Detail::Middle, "middle")] {
                let tree = TreeMesh::grow(species, variant, detail, season);
                println!(
                    "{name} {variant} {level}: {} wood + {} leaf triangles, extent {}",
                    tree.wood.triangles(),
                    tree.leaves.triangles(),
                    tree.extent()
                );
                let extent = tree.extent();
                let width = (600.0 * extent.x * 2.0 / extent.y) as usize;
                let parts = [(&tree.wood, &bark), (&tree.leaves, &sprig)];
                let image = texture::picture(&parts, extent, width, 600);
                save(folder, &format!("{name}_{variant}_{level}"), &image);
            }
        }
    }
}
