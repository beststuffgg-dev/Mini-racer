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

# take NAME SWITCH…: one picture. Godot records in the shape of the project's
# window, 16:9. The menu cuts off what does not fit on a card.
take() {
  local name="$1"
  shift
  mkdir "$work/$name"
  xvfb-run -a -s "-screen 0 1280x720x24" godot --path "$root/godot" --rendering-method mobile \
    --resolution 1280x720 --write-movie "$work/$name/f.png" --fixed-fps 30 --quit-after "${FRAMES:-70}" \
    -- --demo --high --portrait "$@" > "$work/$name.log" 2>&1
  ffmpeg -v error -y -i "$(find "$work/$name" -name '*.png' | sort | tail -1)" \
    -vf scale=-2:512 -quality 82 "$root/godot/pictures/$name.webp"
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
        stage) place="--seed=21 --at=450" cars=(timberline gravelhound hatch ridgeback) ;;
        circuit) place="--seed=9 --at=250" cars=(torrent gale monsoon falchion) ;;
        offroad) place="--seed=6 --at=250" cars=(burr trophy dunehopper boulder) ;;
        street) place="--seed=9 --at=150" cars=(flint needle muscle adderley) ;;
        drag) place="--seed=6 --at=150" cars=(thunderhead copperline brawler muscle) ;;
      esac
      # Every season has a car of its own.
      case "$season" in
        spring) place+=" --car=${cars[0]}" ;;
        summer) place+=" --car=${cars[1]}" ;;
        autumn) place+=" --car=${cars[2]}" ;;
        winter) place+=" --car=${cars[3]}" ;;
      esac
      usual=day
      [[ $kind != street ]] || usual=night
      [[ $time == "$usual" ]] || place+=" --unusual"
      # shellcheck disable=SC2086
      take "$name" "--$kind" "--$season" $place
      ;;
  esac
done
