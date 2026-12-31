#!/usr/bin/env bash
# Builds the game for Mac and iPhone, on a Mac: scripts/build-apple.sh [macos|ios|simulator]
# Needs Xcode, Rust, and Godot 4.7.2 as `godot` with its export templates.
#
# The Mac app has no signature of a known developer, so macOS asks before it
# opens it. The iPhone app is not signed at all: whoever installs it has to
# sign it with their own Apple account.
set -euo pipefail

target="${1:?usage: $0 [macos|ios|simulator]}"
root="$(cd "$(dirname "$0")/.." && pwd)"
export MACOSX_DEPLOYMENT_TARGET=11.0 IPHONEOS_DEPLOYMENT_TARGET=15.0

# library SYSTEM RUST_TARGET…: puts one library for all of these in the project.
library() {
  local system="$1" built=() triple
  shift
  for triple in "$@"; do
    rustup target add "$triple"
    (cd "$root/rust" && cargo build --release -p mini_racer --target "$triple")
    built+=("$root/rust/target/$triple/release/libmini_racer.dylib")
  done
  mkdir -p "$root/godot/apple/$system"
  lipo -create "${built[@]}" -output "$root/godot/apple/$system/libmini_racer.dylib"
}

# xcode SDK: builds the exported project without signing it.
xcode() {
  xcodebuild -project "$root/build/ios/project/RoadwayRacer.xcodeproj" \
    -scheme RoadwayRacer -configuration Release -sdk "$1" \
    -destination "generic/platform=$2" -derivedDataPath "$root/build/ios/$1" \
    CODE_SIGNING_ALLOWED=NO CODE_SIGNING_REQUIRED=NO CODE_SIGN_IDENTITY="" -quiet
}

# The editor loads the Mac library while exporting.
library macos aarch64-apple-darwin x86_64-apple-darwin
case "$target" in
  ios) library ios aarch64-apple-ios ;;
  simulator) library ios aarch64-apple-ios-sim ;;
esac

cd "$root"
godot --headless --path godot --import
case "$target" in
  macos)
    mkdir -p build/macos
    godot --headless --path godot --export-release macOS
    ;;
  ios | simulator)
    rm -rf build/ios/project
    mkdir -p build/ios/project
    godot --headless --path godot --export-release iOS
    if [[ $target == simulator ]]; then
      xcode iphonesimulator "iOS Simulator"
    else
      xcode iphoneos iOS
      # An .ipa is a zip with the app in a folder called Payload.
      rm -rf build/ios/Payload build/ios/RoadwayRacer-unsigned.ipa
      mkdir build/ios/Payload
      cp -R build/ios/iphoneos/Build/Products/Release-iphoneos/RoadwayRacer.app build/ios/Payload/
      (cd build/ios && zip -qry RoadwayRacer-unsigned.ipa Payload)
    fi
    ;;
  *)
    echo "usage: $0 [macos|ios|simulator]" >&2
    exit 2
    ;;
esac
