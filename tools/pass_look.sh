#!/bin/zsh
# pass_look.sh — the stills a pass draws of the client, the same cameras and
# the same file names each pass.
#
#   zsh tools/pass_look.sh <pass dir> [--drive FILE] [--upload attrition/pass-<date>/]
#
# `docs/LOOP.md`, "A pass that designs a render step looks first": the
# binary's own still with a selection, which carries the HUD the window's
# draw composes (DECISIONS 164 §3), and more than the selection the
# photograph holds (166 §5): on the harness's lobby at frame 3294, the
# capital (`--select 2000`), a Citizen (`1`), a military unit (`0`), a box of
# several (`0,1,2,3`) and a building that is not the capital (`2001`); then
# frames 12,000 and 20,000 with the capital selected, a game well under way,
# and `twin-run1814b`, frame 3294 at the one camera a photograph of the
# lobby's game was taken at (`--look 2639.94,30287.94`, run1814b under
# `~/ron-data/lab-experiments/2026-11-23-item-4612/`). The night of
# 2026-12-18 found the first seven shared a camera with no photograph on
# disk and the late two drew no HUD
# (`docs/audit/2026-12-19-fable-night.md`).
# `--logs` is an empty directory, so the game is the lobby's own and reads
# no dump, and it is checked empty after.
#
# The passes of 2026-12-14 and 2026-12-16 each typed these seven lines by
# hand; the third time it is kept here.
#
# `--drive FILE` (item 5389, `docs/CLIENT_INPUT.md` §78) adds a driven
# game's stills: `client --lobby --frame 1 --drive FILE`, the harness lobby
# from its opening page under the file's events (`tools/drives/first.drive`
# walks the page to Start, an order, a placement, the menu, a save). Its
# stills are `<pass dir>/look/drive/<name>.bmp`, its PNGs
# `look/png/drive-<name>.png`, the client's lines `look/drive.txt` (each
# line of the file echoed before what it caused, each still captioned),
# and its saves and shots stay under `look/drive/`, never the person's.
#
# Writes `<pass dir>/look/<name>.bmp`, `<name>.txt` (the client's own
# lines) and `look/png/<name>.png`, and one line a still in
# `<pass dir>/look/look.log`: its exit, its seconds, its size. With
# `--upload`, `share`s `look/png` there (the standing word of 2026-12-16;
# no lane uploads, and nothing of it enters the repo).
#
# Exit 0: every still drawn and non-empty, and the drive ran whole. 1: one
# was not, named in the log.
set -u
cd "$(dirname "$0")/.."
export PATH=$HOME/.cargo/bin:$HOME/.bun/bin:/opt/homebrew/bin:$HOME/.local/bin:$PATH

usage='usage: pass_look.sh <pass dir> [--drive FILE] [--upload attrition/pass-<date>/]'
dir="${1:?$usage}"
shift
upload=
drive=
while (( $# )); do
  case "$1" in
    --upload) upload="${2:?the folder under the CDN}"; shift 2 ;;
    --drive) drive="${2:?a drive file}"; shift 2 ;;
    *) print -u2 "$usage"; exit 2 ;;
  esac
done
[[ -z "$drive" || -f "$drive" ]] || { print -u2 "pass_look: no drive file at $drive"; exit 2; }
[[ -n "$drive" ]] && drive="${drive:A}"
dir="${dir:A}"
look="$dir/look"
mkdir -p "$look/png" "$look/logs"
install="${RON_INSTALL:-$(git rev-parse --path-format=absolute --git-common-dir | sed 's|/\.git$||')/game}"
[[ -d "$install" ]] || { print -u2 "pass_look: no install at $install"; exit 2; }
log="$look/look.log"
print "== tip $(git rev-parse --short=9 HEAD) $(date +%H:%M:%S)" > "$log"

zsh tools/check.sh build --release -p client >> "$look/build.log" 2>&1 \
  || { print "build exit $? (look/build.log)" >> "$log"; exit 1; }
client="$(cargo metadata --format-version 1 --no-deps 2>/dev/null | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')/release/client"
[[ -x "$client" ]] || { print "no client binary at $client" >> "$log"; exit 1; }

verdict=0
still() {  # name frame [select] [look]
  local name="$1" frame="$2" pick="${3:-}" at="${4:-}"
  local args=(--install "$install" --lobby --headless --logs "$look/logs" --frame "$frame")
  [[ -n "$pick" ]] && args+=(--select "$pick")
  [[ -n "$at" ]] && args+=(--look "$at")
  local began=$SECONDS
  "$client" $args --still "$look/$name.bmp" > "$look/$name.txt" 2>&1
  local code=$?
  local bytes=0
  [[ -s "$look/$name.bmp" ]] && bytes=$(stat -f %z "$look/$name.bmp")
  if (( code == 0 && bytes > 0 )); then
    sips -s format png "$look/$name.bmp" --out "$look/png/$name.png" > /dev/null 2>&1 || code=90
  fi
  print "$name frame $frame select ${pick:--} exit $code $(( SECONDS - began )) s $bytes bytes" >> "$log"
  (( code == 0 && bytes > 0 )) || verdict=1
}

still select-2000 3294 2000
still select-1 3294 1
still select-0 3294 0
still select-0_1_2_3 3294 0,1,2,3
still select-2001 3294 2001
still frame-12000 12000 2000
still frame-20000 20000 2000
still twin-run1814b 3294 2000 2639.94,30287.94

# The driven game (item 5389): the file's stills, each a line of the log.
if [[ -n "$drive" ]]; then
  rm -rf "$look/drive"
  mkdir -p "$look/drive"
  began=$SECONDS
  "$client" --install "$install" --lobby --frame 1 --no-audio --logs "$look/logs" \
    --saves "$look/drive/saves" --screenshots "$look/drive/shots" \
    --trace "$look/drive/trace.json" \
    --drive "$drive" --drive-out "$look/drive" > "$look/drive.txt" 2>&1
  code=$?
  asked=$(grep -c '^still ' "$drive")
  drawn=0
  for bmp in "$look"/drive/*.bmp(N); do
    name="${bmp:t:r}"
    if [[ -s "$bmp" ]] && sips -s format png "$bmp" --out "$look/png/drive-$name.png" > /dev/null 2>&1; then
      drawn=$(( drawn + 1 ))
      print "drive-$name exit 0 $(stat -f %z "$bmp") bytes" >> "$log"
    else
      print "drive-$name exit 90 0 bytes" >> "$log"
      verdict=1
    fi
  done
  print "drive ${drive:t} exit $code $(( SECONDS - began )) s $drawn of $asked stills (look/drive.txt)" >> "$log"
  (( code == 0 && drawn == asked )) || verdict=1
fi

left=$(ls -A "$look/logs" | wc -l | tr -d ' ')
print "logs directory holds $left file(s) after (0: the stills read no dump)" >> "$log"
(( left == 0 )) || verdict=1

if [[ -n "$upload" && $verdict == 0 ]]; then
  share "$look/png" "$upload" >> "$look/share.txt" 2>&1
  print "share exit $? (look/share.txt)" >> "$log"
fi
print "== done $(date +%H:%M:%S) exit $verdict" >> "$log"
exit $verdict
