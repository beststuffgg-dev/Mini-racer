//! Writes pictures of the generated textures and trees to a folder, as PAM
//! files: `cargo run -p racer_core --example preview -- some/folder`

use std::fs;
use std::io::Write;
use std::path::Path;

use racer_core::car_model::{self, BodyShape};
use racer_core::scenery::{Species, TREE_VARIANTS};
use racer_core::texture::{self, Image};
use racer_core::tree::{Detail, TreeMesh};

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
    ] {
        save(folder, name, &ground.colour);
        save(folder, &format!("{name}_normal"), &ground.normal);
    }
    save(folder, "grass", &texture::grass_tuft());
    save(folder, "cracks", &texture::cracks());
    save(folder, "puff", &texture::puff());

    let shape = BodyShape::rally_hatch();
    save(folder, "livery", &car_model::livery(&shape));
    let mut total = 0;
    for part in car_model::body(&shape) {
        let count: usize = part.surfaces.iter().map(|(_, m)| m.triangles()).sum();
        println!("{:?}: {count} triangles", part.part);
        total += count;
    }
    let wheel: usize = car_model::wheel(&shape)
        .iter()
        .map(|(_, m)| m.triangles())
        .sum();
    println!("car: {total} triangles + 4 wheels of {wheel}");

    let bark = texture::bark().colour.opaque();
    for (species, name, sprig) in [
        (Species::Spruce, "spruce", texture::spruce_sprig()),
        (Species::Oak, "oak", texture::oak_sprig()),
    ] {
        save(folder, &format!("{name}_sprig"), &sprig);
        for variant in 0..TREE_VARIANTS {
            for (detail, level) in [(Detail::Near, "near"), (Detail::Middle, "middle")] {
                let tree = TreeMesh::grow(species, variant, detail);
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
