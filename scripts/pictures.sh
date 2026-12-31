#!/usr/bin/env bash
# Takes the pictures on the cards in the menus: scripts/pictures.sh [name…]
# Without names it takes all of them, which is slow without a graphics card.
# Needs Godot as `godot`, ffmpeg and xvfb-run, and the library from
# `cargo build` in rust/.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$root/godot/pictures"

# take NAME SWITCH…: one square picture.
take() {
  local name="$1"
  shift
  mkdir "$work/$name"
  xvfb-run -a -s "-screen 0 1280x720x24" godot --path "$root/godot" --rendering-method mobile \
    --resolution 720x720 --write-movie "$work/$name/f.png" --fixed-fps 30 --quit-after "${FRAMES:-70}" \
    -- --demo --high --portrait "$@" > "$work/$name.log" 2>&1
  ffmpeg -v error -y -i "$(find "$work/$name" -name '*.png' | sort | tail -1)" \
    -vf scale=512:512 -quality 82 "$root/godot/pictures/$name.webp"
  rm -r "${work:?}/$name"
  echo "$name"
}

all=(garage shop)
for kind in stage circuit offroad street drag; do
  for season in spring summer autumn winter; do
    all+=("$kind-$season-day" "$kind-$season-night")
  done
done
[[ $# -gt 0 ]] || set -- "${all[@]}"

for name in "$@"; do
  IFS=- read -r kind season time <<< "$name"
  case "$name" in
    garage) take garage --stage --summer --seed=4 --at=300 --car=hatch ;;
    shop) take shop --street --summer --unusual --seed=5 --at=150 --car=falchion ;;
    *)
      case "$kind" in
        stage) place="--seed=21 --at=450 --car=hatch" ;;
        circuit) place="--seed=9 --at=250 --car=gale" ;;
        offroad) place="--seed=6 --at=250 --car=trophy" ;;
        street) place="--seed=9 --at=150 --car=muscle" ;;
        drag) place="--seed=6 --at=150 --car=copperline" ;;
      esac
      usual=day
      [[ $kind != street ]] || usual=night
      [[ $time == "$usual" ]] || place+=" --unusual"
      # shellcheck disable=SC2086
      take "$name" "--$kind" "--$season" $place
      ;;
  esac
done
