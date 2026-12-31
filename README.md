# Mini Racer

A street and rally racing game for Android and Windows, made with Godot 4.7 and Rust. The design and milestones are in [PLAN.md](PLAN.md).

The project is at milestone 0: a test screen that checks Rust, graphics and input on each platform.

## Layout

- `rust/game/`: game code, built as a library that Godot loads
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

Test APKs are signed with Godot's local debug key. An APK built on another machine has a different key, so uninstall the old one before installing it.
