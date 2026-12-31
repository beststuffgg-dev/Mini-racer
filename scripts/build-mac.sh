#!/usr/bin/env bash
# Builds the game for Macs, on a Mac: scripts/build-mac.sh
# Needs Xcode, Rust, and Godot 4.7.2 as `godot` with its export templates.
#
# The app has no signature of a known developer, so macOS asks before it opens
# it.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
export MACOSX_DEPLOYMENT_TARGET=11.0

# One library for both kinds of Mac.
built=()
for triple in aarch64-apple-darwin x86_64-apple-darwin; do
  rustup target add "$triple"
  (cd "$root/rust" && cargo build --release -p mini_racer --target "$triple")
  built+=("$root/rust/target/$triple/release/libmini_racer.dylib")
done
mkdir -p "$root/godot/apple/macos" "$root/build/macos"
lipo -create "${built[@]}" -output "$root/godot/apple/macos/libmini_racer.dylib"

cd "$root"
godot --headless --path godot --import
godot --headless --path godot --export-release macOS
