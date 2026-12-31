#!/usr/bin/env bash
# Builds the game: scripts/build.sh [windows|android|all]
# Needs Godot 4.7.2 as `godot` with its export templates, plus mingw-w64 for
# Windows, and ANDROID_HOME (SDK and NDK) and Java for Android.
#
# The APK is signed with the key that GODOT_ANDROID_KEYSTORE_RELEASE_PATH, _USER
# and _PASSWORD name, or with Godot's local debug key.
set -euo pipefail

target="${1:-all}"
case "$target" in windows | android | all) ;; *)
  echo "usage: $0 [windows|android|all]" >&2
  exit 2
  ;;
esac
root="$(cd "$(dirname "$0")/.." && pwd)"
ndk_version=29.0.14206865
min_android_api=24

cargo_targets=()
if [[ $target != android ]]; then
  cargo_targets+=(--target x86_64-pc-windows-gnu)
fi
if [[ $target != windows ]]; then
  : "${ANDROID_HOME:?set ANDROID_HOME to your Android SDK folder}"
  ndk_bin="$ANDROID_HOME/ndk/$ndk_version/toolchains/llvm/prebuilt/linux-x86_64/bin"
  export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ndk_bin/aarch64-linux-android$min_android_api-clang"
  cargo_targets+=(--target aarch64-linux-android)
fi

cd "$root/rust"
cargo build # the Godot editor loads this one while exporting
cargo build --release "${cargo_targets[@]}"

cd "$root"
godot --headless --path godot --import

if [[ $target != android ]]; then
  mkdir -p build/windows
  godot --headless --path godot --export-release Windows
fi

if [[ $target != windows ]]; then
  mkdir -p build/android
  settings="${XDG_CONFIG_HOME:-$HOME/.config}/godot/editor_settings-4.7.tres"
  if ! grep -qsF "android_sdk_path = \"$ANDROID_HOME\"" "$settings"; then
    echo "Set export/android/android_sdk_path to $ANDROID_HOME in $settings" >&2
    exit 1
  fi
  setting() { sed -n "s|^export/android/$1 = \"\(.*\)\"|\1|p" "$settings"; }
  if [[ -z ${GODOT_ANDROID_KEYSTORE_RELEASE_PATH:-} ]]; then
    export GODOT_ANDROID_KEYSTORE_RELEASE_PATH="$(setting debug_keystore)"
    export GODOT_ANDROID_KEYSTORE_RELEASE_USER=androiddebugkey
    export GODOT_ANDROID_KEYSTORE_RELEASE_PASSWORD="$(setting debug_keystore_pass)"
  fi
  godot --headless --path godot --export-release Android
fi
