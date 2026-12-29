#!/usr/bin/env bash
# Makes every song and sound effect again (tools/band) and packs them into assets/audio.
#   tools/render-audio.sh            everything
#   tools/render-audio.sh songs      just the songs      (or "sfx", or names)
# Needs ffmpeg, and the FluidR3 soundfont (Fedora: fluid-soundfont-gm).
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
raw="${BAND_OUT:-$here/band/target/raw}"
out="$here/../assets/audio"
mkdir -p "$raw" "$out"
rm -f "$raw"/*.wav
( cd "$here/band" && cargo build --release -q 2>/dev/null )
"$here/band/target/release/band" "$raw" "$@"
pack() {
  n="$(basename "$1" .wav)"
  case "$n" in
    # half a second, looped: kept exact so the join can't click
    fx-eyes) cp "$1" "$2/$n.wav" ;;
    fx-*) ffmpeg -v error -y -i "$1" -c:a libvorbis -q:a 4 -map_metadata -1 -fflags +bitexact "$2/$n.ogg" ;;
    *) ffmpeg -v error -y -i "$1" -c:a libvorbis -q:a 5 -map_metadata -1 -fflags +bitexact "$2/$n.ogg" ;;
  esac
}
export -f pack
printf '%s\0' "$raw"/*.wav | xargs -0 -P 8 -I{} bash -c 'pack "$1" "$2"' _ {} "$out"
du -sh "$out"
