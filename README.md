# Mini Racer

A street and rally racing game for Android and Windows, made with Godot 4.7 and Rust. The design and milestones are in [PLAN.md](PLAN.md).

The project is at milestone 1: one car on randomly generated summer gravel stages, with pace notes, best times and damage.

## Controls

| | Keyboard | Controller | Touch |
| --- | --- | --- | --- |
| Steer | A/D or left/right | Left stick or D-pad | Arrow buttons |
| Accelerate | W or up | Right trigger | Automatic (can be turned off in the pause menu) |
| Brake, reverse | S or down | Left trigger | Brake |
| Handbrake | Space | A | Drift |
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

Inside `rust/`, `cargo test -p racer_core` runs the tests, and `cargo run -p racer_core --example preview -- folder` saves pictures of the generated trees and textures.

The game accepts test switches after `--`, for example `godot --path godot -- --demo --seed=4`. `--demo` drives by itself, `--crash` drives straight on, `--orbit` circles the car, `--touch` shows the touch buttons, and `--at=500` starts 500 m along the stage.

Test APKs are signed with Godot's local debug key. An APK built on another machine has a different key, so uninstall the old one before installing it.
