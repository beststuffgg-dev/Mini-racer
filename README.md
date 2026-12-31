# Roadway Racer

A street and rally racing game for Android and Windows, made with Godot 4.7 and Rust. The design and milestones are in [PLAN.md](PLAN.md).

Milestone 5 is done. There are 80 cars: ten each of hatchbacks, saloons, SUVs, sports cars, racing cars, rally cars, pickups and classics. The career has 20 events that pay credits, and the garage sells cars and upgrades. There are rally stages against the clock and your own ghost, and circuit, off-road and street races against five rivals from the class of your car, on randomly generated roads in all four seasons. Street races go round the blocks of a wet city at night. Drag races are a quarter mile against one rival, with a start and gear changes to time. Every race has a five-letter code, shown under Quick race in the menu, that can be shared and typed in. The release version comes next: music, balancing and polish.

## Controls

| | Keyboard | Controller | Touch |
| --- | --- | --- | --- |
| Steer | A/D or left/right | Left stick or D-pad | Slide the left puck sideways |
| Accelerate | W or up | Right trigger | Slide the right puck up |
| Brake, reverse | S or down | Left trigger | Slide the right puck down |
| Handbrake | Space | A | Drift |
| Change gear, in drag races | Space or E | A | Shift |
| Back to the road | R | Y | Reset |
| Change view | C | Right shoulder | View |
| Pause | Escape | Start | Pause |

## Layout

- `rust/core/`: stage generation, driving physics, and car, tree and texture building. Does not use Godot, so it can be tested alone
- `rust/game/`: connects the core to Godot: drawing, sound, input and menus
- `godot/`: Godot project with scenes and export settings
- `scripts/build.sh`: builds both versions into `build/`

## Building on Linux

You need:

- Rust, with `rustup target add x86_64-pc-windows-gnu aarch64-linux-android`
- Godot 4.7.2 available as `godot`, plus its export templates
- For Windows builds: `mingw-w64`
- For Android builds: Java 17 or later, and the Android SDK with `platform-tools`, `build-tools;36.1.0`, `platforms;android-36` and `ndk;29.0.14206865`. Set `ANDROID_HOME`, and set the same folder as `export/android/android_sdk_path` in Godot's editor settings.

Then run `scripts/build.sh`, or `scripts/build.sh windows` or `android` for one platform.

To run the game on Linux: `cargo build` inside `rust/`, then `godot --path godot`. The first time, run `godot --headless --path godot --import` before that.

## Testing

Inside `rust/`, `cargo test -p racer_core` runs the tests, and `cargo run -p racer_core --example preview -- folder` saves pictures of the generated trees and textures. `cargo run --release -p racer_core --example cars -- folder` draws every car and lists what it can do.

The game accepts test switches after `--`, for example `godot --path godot -- --demo --seed=4`. `--demo` drives by itself, `--crash` drives straight on, `--orbit` circles the car, or with `--look=20` stands still close to it, `--look=80` watches the car from one side, `--touch` shows the touch controls, and `--at=500` starts 500 m along the stage. `--entry=0` to `--entry=19` drives an event of the career. `--stats` prints how much there is to draw and how long loading takes. `--stage`, `--circuit`, `--offroad`, `--street` and `--drag` choose the kind of race. `--spring`, `--summer`, `--autumn`, `--winter`, `--low`, `--medium` and `--high` override the saved settings.

Test APKs are signed with Godot's local debug key. An APK built on another machine has a different key, so uninstall the old one before installing it.

The game opens on its main menu, unless `--demo`, `--crash` or `--at` is given. The career is kept in `career.txt` in the game's own folder. That folder and the Android package keep the old name, Mini Racer, so that updates find the saved career.

## Logo and icons

`python3 scripts/logo.py godot` draws the wordmark, the emblem and the app icons (it needs `pip install fonttools`). The letters are Saira, Black Italic, kept in `scripts/fonts` with its licence; only their outlines go into the game. The emblem comes in colour, round and square, and as a white silhouette with a line that runs round and into it. On Android the car and the sky are two layers that fill whatever shape the phone cuts. Two pictures are made from these by hand: `splash.png` (emblem above wordmark, because the splash screen cannot show SVG) and `icon_monochrome.png` (from `silhouette.svg`, the all-white version, for themed icons).
