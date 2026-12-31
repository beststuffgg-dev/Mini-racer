<p align="center"><img src="godot/logo.svg" alt="Roadway Racer" width="520"></p>

Roadway Racer is a small street and rally racing game for Android, Windows and Mac. Every road is generated from a five-letter code, so you can send a friend the code and race on the same one.

| | |
| --- | --- |
| ![A rally car on a leafy forest road](docs/autumn.jpg) | ![A street race on a wet night](docs/street.jpg) |
| ![The view from the driver's seat of a classic car](docs/inside.jpg) | ![A circuit race on packed snow](docs/winter.jpg) |

## What is in it

- **Five kinds of race.** Rally stages are driven alone, against the clock and a ghost. Circuit, off-road and street races have five rivals. Drag races are a quarter of a mile against one, with the start and the gear changes to time.
- **Four seasons.** They change the grip as well as the look: puddles in spring, loose gravel in summer, fallen leaves in autumn, snow and ice in winter.
- **Day and night.** Every race can be run at either. After dark the country has only the moon and your headlights; by day the city puts out its neon.
- **81 cars.** At least ten each of hatchbacks, saloons, SUVs, sports cars, racing cars, rally cars, pickups and classics, and one driverless pod that now has a driver. All are shaped after real cars, inside and out, under names of our own. Each has its own weight, power and grip.
- **A career.** 40 events, a day and a night one for each kind of race in each season, pay credits, which buy cars, upgrades and paint. Quick drives earn two or three stars, which double or triple the prize, and a ghost shows the pace for the next star. Quick races on random roads pay too, but less. There is nothing to buy with real money.
- **Damage.** Parts bend, come loose and fall off, and it shows in how the car drives.
- **A radio.** Six stations play synthwave, house, funk, rock, drum and bass, and arcade tunes. The game composes every song itself, so they do not run out.

The final balancing is still to come. [PLAN.md](PLAN.md) has the full design and what is left to do.

## Installing

**Android** (64-bit ARM): copy `RoadwayRacer.apk` to the phone and open it. Android asks once whether you allow installing from that app. To update, open the newer APK; your career is kept.

**Windows** (64-bit): unpack `RoadwayRacer-windows.zip` and start `RoadwayRacer.exe`. Keep `mini_racer.dll` in the same folder.

**Mac** (made for an M1 or newer with macOS 13 or later; Intel Macs are untested): unpack `RoadwayRacer.zip` and open the app. Apple does not know its maker, so the first time macOS refuses: go to System Settings, Privacy & Security, and choose Open Anyway.

If the game stutters, choose a lower quality or resolution in the settings.

## Controls

| | Keyboard | Controller | Touch |
| --- | --- | --- | --- |
| Steer | A/D or left/right | Left stick or D-pad | Slide the puck sideways, hold an arrow, or turn the wheel |
| Accelerate | W or up | Right trigger | Slide the puck up, or hold the pedal |
| Brake, reverse | S or down | Left trigger | Slide the puck down, or hold the pedal |
| Handbrake: stops the car, or slides its tail in a corner | Space | A | Handbrake |
| Change gear, in drag races | Space or E | A | Shift |
| Back to the road | R | Y | Reset |
| Change view: near, far, bonnet, inside | C | Right shoulder | View |
| Next radio station | M | Left shoulder | Radio |
| Pause | Escape | Start | Pause |

The settings choose between pucks, arrows and a steering wheel, and which hand steers. The phone or controller shakes when the tyres lose grip, on rough ground and in a crash; that can be turned down or off.

# For developers

The game is made with Godot 4.7 and Rust.

## Layout

- `rust/core/`: stage generation, driving physics, and car, tree and texture building. Does not use Godot, so it can be tested alone
- `rust/game/`: connects the core to Godot: drawing, sound, input and menus
- `godot/`: Godot project with scenes and export settings
- `scripts/build.sh`: builds the Android and Windows versions into `build/`
- `scripts/build-mac.sh`: builds the Mac version, on a Mac. GitHub does this too, in the "Mac" workflow, and keeps the result in a draft release
- `scripts/pictures.sh`: takes the pictures on the cards in the menus
- `rust/core/src/roster/`: the drawings of all cars, one file for each class. `blueprint.rs` beside it explains what a drawing can hold
- `docs/`: pictures for this page

## Building on Linux

You need:

- Rust, with `rustup target add x86_64-pc-windows-gnu aarch64-linux-android`
- Godot 4.7.2 available as `godot`, plus its export templates
- For Windows builds: `mingw-w64`
- For Android builds: Java 17 or later, and the Android SDK with `platform-tools`, `build-tools;36.1.0`, `platforms;android-36` and `ndk;29.0.14206865`. Set `ANDROID_HOME`, and set the same folder as `export/android/android_sdk_path` in Godot's editor settings.

Then run `scripts/build.sh`, or `scripts/build.sh windows` or `android` for one platform.

To run the game on Linux: `cargo build` inside `rust/`, then `godot --path godot`. The first time, run `godot --headless --path godot --import` before that.

## Testing

Inside `rust/`, `cargo test -p racer_core` runs the tests, and `cargo run -p racer_core --example preview -- folder` saves pictures of the generated trees and textures. `cargo run --release -p racer_core --example cars -- folder` draws every car and lists what it can do. `cargo run --release -p racer_core --example radio -- folder` saves songs from every station.

The game accepts test switches after `--`, for example `godot --path godot -- --demo --seed=4`. `--demo` drives by itself, `--crash` drives straight on, `--orbit` circles the car, or with `--look=20` stands still close to it, `--look=80` watches the car from one side, `--inside` starts in the driver's seat (`--look=60` turns the driver's head), `--bonnet` with the view over the bonnet, `--touch` shows the touch controls, and `--at=500` starts 500 m along the stage. `--entry=0` to `--entry=39` drives an event of the career. `--stats` prints how much there is to draw and how long loading takes. `--stage`, `--circuit`, `--offroad`, `--street` and `--drag` choose the kind of race. `--spring`, `--summer`, `--autumn`, `--winter`, `--low`, `--medium` and `--high` override the saved settings. `--unusual` races at the other time of day: by day in the city, at night elsewhere.

An APK is signed with Godot's local debug key, unless `GODOT_ANDROID_KEYSTORE_RELEASE_PATH`, `GODOT_ANDROID_KEYSTORE_RELEASE_USER` and `GODOT_ANDROID_KEYSTORE_RELEASE_PASSWORD` name a key of your own. Android only updates an app with one signed by the same key, so uninstall the old one after changing keys. That deletes the career.

The game opens on its main menu, unless `--demo`, `--crash` or `--at` is given. The career is kept in `career.txt` in the game's own folder. That folder and the Android package keep the old name, Mini Racer, so that updates find the saved career.

## Logo and icons

`python3 scripts/logo.py godot` draws the wordmark, the emblem and the app icons (it needs `pip install fonttools`). The letters are Saira, Black Italic, kept in `scripts/fonts` with its licence; only their outlines go into the game. The emblem comes in colour, round and square, and as a white silhouette with a line that runs round and into it. On Android the car and the sky are two layers that fill whatever shape the phone cuts. Two pictures are made from these by hand: `splash.png` (emblem above wordmark, because the splash screen cannot show SVG) and `icon_monochrome.png` (from `silhouette.svg`, the all-white version, for themed icons).
