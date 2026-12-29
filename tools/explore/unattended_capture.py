#!/usr/bin/env python3
"""Acquire a bounded two-map capture without clicks (Wine/display still required).

All captures and install-derived artifacts stay in a fresh output directory.
One process per map; no same-process state reset is assumed.
"""
import argparse
from contextlib import contextmanager
import fcntl
import hashlib
import gzip
import struct
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import time
from types import SimpleNamespace

import live_session
from autostart_receipt import MAX_END_FRAME, receipt_file

ROOT = Path(__file__).resolve().parents[2]
LAUNCH_ARGS = ['-automation', '+skipIntro']
LAUNCH = '''source "$1"
ron_wine "$2" "$3" "${@:4}"
wait $RON_WINE_PID
'''


def recording_identity(path):
    """Read only RECGAME §3.1's seed/map prefix; not a full RCX validator."""
    with path.open('rb') as source:
        compressed = source.read(2) == b'\x1f\x8b'
    opener = gzip.open if compressed else open
    with opener(path, 'rb') as source:
        prefix = source.read(6)
        if len(prefix) != 6 or prefix[:2] != b'\x16\x42':
            raise ValueError('unsupported recording header')
        size = struct.unpack_from('<I', prefix, 2)[0]
        if size > 4096:
            raise ValueError('unbounded recording version string')
        data = source.read(size * 2 + 54)
        if len(data) != size * 2 + 54:
            raise ValueError('truncated recording identity')
        return struct.unpack_from('<I', data, size * 2 + 4)[0], data[size * 2 + 25]


def capture_log(output, playback=False):
    # GameLog::init appends _p before the extension on the playback arm.
    return output / ('gamelog_p.txt' if playback else 'gamelog.txt')


def set_map(profile, style):
    path = profile / 'PlayerProfile' / 'Player.dat'
    text = path.read_bytes().decode('utf-8')
    text, a = re.subn(r'<MAP_STYLE>\d+</MAP_STYLE>', f'<MAP_STYLE>{style}</MAP_STYLE>', text)
    text, b = re.subn(r'<MAP_STYLE value="\d+"/>', f'<MAP_STYLE value="{style}"/>', text)
    if a != 1 or b != 2:
        raise ValueError(f'expected three map settings, found {a}+{b}')
    path.write_bytes(text.encode('utf-8'))


def mute(profile):
    # The game plays sound at whoever is near the machine (parked 343, the
    # sixth pass 2026-09-19). Same file, same mechanism and same restore as
    # set_map: three volume tags, each expected exactly once.
    path = profile / 'PlayerProfile' / 'Player.dat'
    text = path.read_bytes().decode('utf-8')
    for tag in ('MUSIC_VOL', 'SOUND_VOL', 'TAUNT_VOL'):
        text, n = re.subn(rf'<{tag} value="\d+"/>', f'<{tag} value="0"/>', text)
        if n != 1:
            raise ValueError(f'expected one {tag} setting, found {n}')
    path.write_bytes(text.encode('utf-8'))


def set_lobby(profile, pairs):
    # A lobby field the map style does not carry — the second pair's
    # `DIFFICULTY=5` (DECISIONS 53) — in both of the profile's game blocks,
    # the same write `tools/gamelog/profile.py` makes for the queue lane.
    # Same file as set_map, so the staged `PlayerProfile` backup restores it.
    path = profile / 'PlayerProfile' / 'Player.dat'
    text = path.read_bytes().decode('utf-8')
    for pair in pairs:
        key, value = pair.split('=')
        text, n = re.subn(rf'<{key} value="-?\d+"/>', f'<{key} value="{int(value)}"/>', text)
        if n < 2:
            raise ValueError(f'expected {key} in <SOLO> and <MULTI>, found {n}')
    path.write_bytes(text.encode('utf-8'))


# A `rise.ini` key `--rise` may set, with the value every take writes when
# it is not given (item 3492; Loop 3488's rule): a take never inherits the
# last one's, whatever the restore did. `AutoSaveLoad` is
# `Game::auto_save_load`, read by `Game::solo_checks@00588110` at
# `int_str_array +0xdc8c`; `Game::do_frame` saves and reloads the game on
# every frame it divides, so 0 is off.
RISE_DEFAULTS = {'AutoSaveLoad': 0}
# The `rise2.ini` keys `--rise2` may set, the same rule (Loop 3488): every
# pool lane's rise2.ini carried `StartReveal=1` and no repo tool wrote it.
# `StartReveal` is read by `Game::solo_checks@00588110`, which ORs it into
# `gamec->semaphore` bit 1. The default is the value the lanes held, so no
# take's behaviour changes; rise2.ini is in `live_session.NAMES`, the staged
# backup the restore verifies.
RISE2_DEFAULTS = {'StartReveal': 1}


def set_ini(profile, name, defaults, pairs, flag):
    """Write every `defaults` key into the profile's `name`, a `KEY=N` in
    `pairs` over its default; the values written. A key with no stated
    default, or one the file does not carry once, is refused before a
    byte is written."""
    values = dict(defaults)
    for pair in pairs:
        key, value = pair.split('=')
        if key not in defaults:
            raise ValueError(f'{flag} {key}: not a key with a stated default ({", ".join(defaults)})')
        values[key] = int(value)
    path = profile / name
    text = path.read_text()
    for key, value in values.items():
        text = live_session.key(text, key, value)
    path.write_text(text)
    return values


# The `rise2.ini` keys `--rise2-lines` may replace verbatim (item 5422,
# `docs/CLIENT_INPUT.md` §83): `System::init@00599700` loads the four
# `ClickDrag*` thresholds through `prefs2_get@00a2b2a0` and writes each back,
# so every lane's file carries them at the fallbacks. A line is written as
# given — spaces, quotes, case and all — because the host's lexing of it is
# what the take is for; the staged backup restores the file.
RISE2_LINE_KEYS = ('ClickDragTiming', 'ClickDragLowSensitive', 'ClickDragHighSensitive',
                   'ClickDragRightSensitive')


def set_rise2_lines(profile, lines_file):
    """The lines of `lines_file` in place of the profile's `rise2.ini` line of
    their key (the name before any `=`, trimmed, without case; one of
    `RISE2_LINE_KEYS`), byte for byte; the lines written. A key may carry
    several lines, a duplicate or a line with no `=` (item 5430): they are
    written together, in the file's order, where the key's one line stood. A
    key outside the list, a key's lines not given together, or a key the file
    does not carry once as `KEY=` is refused before a byte is written."""
    given = [l for l in Path(lines_file).read_text().split('\n') if l.strip()]
    path = profile / 'rise2.ini'
    text = path.read_text()
    groups = {}
    last = None
    for line in given:
        name = line.split('=', 1)[0].strip()
        key = next((k for k in RISE2_LINE_KEYS if k.lower() == name.lower()), None)
        if key is None or (key in groups and key != last):
            raise ValueError(f'--rise2-lines {line!r}: lines of {", ".join(RISE2_LINE_KEYS)}, '
                             'each key\'s together')
        groups.setdefault(key, []).append(line)
        last = key
    for key, lines in groups.items():
        block = '\n'.join(lines)
        text, n = re.subn(r'^' + re.escape(key) + r'=[^\r\n]*$', lambda _: block, text, flags=re.M)
        if n != 1:
            raise ValueError(f'expected one {key}= in {path}, found {n}')
    path.write_text(text)
    return given


def set_rise(profile, pairs):
    """`RISE_DEFAULTS` into the profile's `rise.ini` (item 3492)."""
    return set_ini(profile, 'rise.ini', RISE_DEFAULTS, pairs, '--rise')


def set_rise2(profile, pairs):
    """`RISE2_DEFAULTS` into the profile's `rise2.ini` (Loop 3488)."""
    return set_ini(profile, 'rise2.ini', RISE2_DEFAULTS, pairs, '--rise2')


def save_files(output):
    return set(output.glob('*.svx'))


def remove_new_saves(output, before):
    """Remove the saves a take added beside its executable — `AutoSaveLoad`'s
    `autosaveload.svx` lands in the launch's working directory, the run's own
    (run1115) — and name each with its size and digest."""
    removed = []
    for path in sorted(save_files(output) - before):
        removed.append({'path': str(path), 'bytes': path.stat().st_size, 'sha256': sha(path)})
        path.unlink(missing_ok=True)
    return removed


def bind_keys(profile, install, pairs):
    # `tools/gamelog/bindkey.py`'s element, written into the lane's own
    # profile (item 3442): `<KEY enum=ACTION dependent="-1"><INPUT key=VK
    # .../></KEY>` in `<KEYS>`, which `KeyMap::load_entry@007d43d0` reads
    # (run51 photographed it read). Same file as set_map, so the staged
    # `PlayerProfile` backup restores it and the template is never touched.
    if not pairs:
        return
    with open(install / 'data' / 'playerprofile.xml', encoding='utf-8', errors='replace') as fh:
        known = set(re.findall(r'<KEY enum="([A-Za-z_0-9]+)"', fh.read()))
    path = profile / 'PlayerProfile' / 'Player.dat'
    text = path.read_bytes().decode('utf-8')
    entries, seen = '', set()
    for pair in pairs:
        action, vk = pair.split('=')
        if action not in known:
            raise ValueError(f'{action} is not a bindable action in {install}/data/playerprofile.xml')
        if action in seen or not 0 < int(vk) <= 0xff:
            raise ValueError(f'--bindkey {pair}: one key per action, a virtual-key code 1..255')
        seen.add(action)
        entries += (f'<KEY enum="{action}" dependent="-1">'
                    f'<INPUT key="{int(vk)}" mouse="0" ctrl="0" shift="0" alt="0"/></KEY>')
    text, n = re.subn(r'<KEYS/>', lambda _: f'<KEYS>{entries}</KEYS>', text)
    if n != 1:
        raise ValueError(f'expected one empty <KEYS/> in the profile, found {n}')
    path.write_bytes(text.encode('utf-8'))


def set_ai_tribe(profile, tribe):
    """Select the first computer slot's nation, under the staged profile backup."""
    if tribe is None:
        return
    if not 0 <= tribe < 24:
        raise ValueError('AI tribe must be an explicit nation 0..23')
    path = profile / 'PlayerProfile' / 'Player.dat'
    text = path.read_bytes().decode('utf-8')
    if re.findall(r'<LAST_SLOT1 value="(-?\d+)"/>', text) != ['1']:
        raise ValueError('expected exactly one computer in player slot 1')
    text, n = re.subn(r'<XPACK_LAST_TRIBE1 value="-?\d+"/>',
                      f'<XPACK_LAST_TRIBE1 value="{tribe}"/>', text)
    if n != 1:
        raise ValueError(f'expected one player-1 tribe field, found {n}')
    path.write_bytes(text.encode('utf-8'))


def set_seat_tribes(profile, pairs):
    """Select computer seats' nations, `SLOT=TRIBE` each (item 3774): the
    profile's `XPACK_LAST_TRIBE<SLOT>`, which holds 24 (random) for every
    computer slot the lane's template seats, under the staged profile
    backup. `--ai-tribe` is slot 1's alone and refuses a third seat; a
    melee's `--profile PLAYERS=2` seats who 1 and who 2."""
    if not pairs:
        return
    path = profile / 'PlayerProfile' / 'Player.dat'
    text = path.read_bytes().decode('utf-8')
    for slot, tribe in pairs:
        if not 1 <= slot <= 7 or not 0 <= tribe < 24:
            raise ValueError('--seat-tribe takes a computer slot 1..7 and an explicit nation 0..23')
        if re.findall(rf'<LAST_SLOT{slot} value="(-?\d+)"/>', text) != ['1']:
            raise ValueError(f'expected exactly one computer in player slot {slot}')
        text, n = re.subn(rf'<XPACK_LAST_TRIBE{slot} value="-?\d+"/>',
                          f'<XPACK_LAST_TRIBE{slot} value="{tribe}"/>', text)
        if n != 1:
            raise ValueError(f'expected one player-{slot} tribe field, found {n}')
    path.write_bytes(text.encode('utf-8'))


def solo_whos(human_who, seats):
    """The `who` each slot reads in a solo lobby (item 4299): slot 0 the
    human's colour column, `player[0].who = combo_boxes[0x10]`, and each
    computer slot `SetupWin::setup_game@005b3860`'s counter from 0, stepped
    once past the human's `who`. A human at 0 seats every slot at its own
    index, which is what every take before 4299 assumed."""
    whos, c = [human_who], 0
    for _ in range(1, seats):
        if c == human_who:
            c += 1
        whos.append(c)
        c += 1
    return whos


def set_human_who(profile, who):
    """Seat the human at `who` (item 4299): the profile's `LAST_WHO0`, which
    `SetupWin::exec@005c67f0` loads into slot 0's colour column, swapped
    with `LAST_WHO<who>` so the column stays a permutation. Each key is
    found exactly once (`--profile` wants two: the SOLO and MULTI blocks)."""
    if who is None:
        return
    if not 0 <= who <= 7:
        raise ValueError('--human-who takes a seat 0..7')
    path = profile / 'PlayerProfile' / 'Player.dat'
    text = path.read_bytes().decode('utf-8')
    for slot, value in {0: who, who: 0}.items():
        text, n = re.subn(rf'<LAST_WHO{slot} value="-?\d+"/>', f'<LAST_WHO{slot} value="{value}"/>', text)
        if n != 1:
            raise ValueError(f'expected one LAST_WHO{slot} field, found {n}')
    path.write_bytes(text.encode('utf-8'))


# Loop 3928 (the sixty-ninth pass): the lobby fields a take reads back from
# the gamelog's GAMEINFO block, and a `cover=1` twin pins from its sibling.
# run1508b and run1509b seated who=1 as tribe 2 where their siblings drew
# 11, and run1515b took the pool lane's stale lobby (DIFFICULTY 5,
# STARTING_RESOURCES 7, STARTING_TECHNOLOGY 4, ENDING_TECHNOLOGY 4 against
# run1512's 0, 1, 0, 7), each differing from frame 0: a field `--profile`
# does not name keeps the lane's last value, as the rise keys did before
# Loop 3488. These four echo their profile value exactly (run1517b: 0, 1,
# 0, 7 asked and read); a melee's `PLAYERS=2` reads back `PLAYERS 1`, so
# the read-back is these alone.
TWIN_LOBBY = ('DIFFICULTY', 'STARTING_RESOURCES', 'STARTING_TECHNOLOGY', 'ENDING_TECHNOLOGY')


def lobby_readback(path, keys=TWIN_LOBBY):
    """The header's GAMEINFO scalars named in `keys`, first value each;
    stops before the game dump, as `initial_players` does."""
    found = {}
    with path.open(errors='replace') as stream:
        for line in stream:
            text = line.strip()
            if text == 'BEGIN GAME':
                break
            m = re.fullmatch(r'([A-Z_0-9]+) (-?\d+)', text)
            if m and m[1] in keys and m[1] not in found:
                found[m[1]] = int(m[2])
    return found


def twin_pins(twin):
    """What a `--twin` take pins from its sibling's own read-back: every
    computer seat's `(slot, tribe)` from the receipt's PLAYER records, the
    lobby's PLAYERS as that seat count, and the four lobby fields from its
    gamelog's GAMEINFO — never from what the sibling was asked for, which
    run1508b's sibling was not asked either. Item 3976: run1542's lobby
    seats three (computers 10 and 13), and a twin that pinned slot 1 alone
    as a two-seat `--ai-tribe` failed `verify_game` after its game ran.
    PLAYERS is the computer count: 62 of 62 three-seat receipts under
    ~/ron-golden asked `PLAYERS=2`, and every two-seat one left the
    template's 1 (measured 2026-11-07)."""
    twin = Path(twin)
    try:
        reports = json.loads((twin / 'receipt.json').read_text())
    except (OSError, ValueError) as exc:
        raise ValueError(f'--twin {twin} has no readable receipt.json: {exc}')
    reports = reports if isinstance(reports, list) else [reports]
    report = next((r for r in reports if r.get('success')), None)
    if report is None:
        raise ValueError(f'--twin {twin}: no successful take in its receipt')
    by_who = {p.get('who'): p for p in report.get('players') or []}
    if 'tribe' not in by_who.get(1, {}):
        raise ValueError(f'--twin {twin}: its receipt read back no computer slot 1 ({report.get("players")})')
    seats = tuple((who, p['tribe']) for who, p in sorted(by_who.items(), key=lambda kv: kv[0])
                  if isinstance(who, int) and who >= 1 and 'tribe' in p)
    if [who for who, _ in seats] != list(range(1, len(seats) + 1)) or len(seats) + 1 != len(by_who):
        raise ValueError(f'--twin {twin}: its receipt seats no contiguous computer slots 1..n '
                         f'beside a slot 0 ({report.get("players")})')
    style = report.get('map_style') or report.get('map_requested')
    gamelog = twin / f'map-{style}' / (report.get('gamelog') or 'gamelog.txt')
    lobby = lobby_readback(gamelog) if gamelog.is_file() else {}
    missing = [k for k in TWIN_LOBBY if k not in lobby]
    if missing:
        raise ValueError(f'--twin {twin}: {gamelog} reads back no {", ".join(missing)}')
    return seats, {'PLAYERS': len(seats), **lobby}


def apply_twin(args):
    """Fill the seats, PLAYERS and the four lobby pairs from the sibling,
    keeping every one the take passed itself, and set `args.seats` for
    `verify_game`. A two-seat sibling pins slot 1 as `--ai-tribe`, whose
    read-back also checks the human Nubians in slot 0; a sibling with more
    seats pins each computer slot as a `--seat-tribe` (item 3976), and an
    `--ai-tribe` beside it is refused: its read-back demands two players."""
    seats, lobby = twin_pins(args.twin)
    given_seats = {slot for slot, _ in getattr(args, 'seat_tribes', None) or []}
    if len(seats) == 1:
        if args.ai_tribe is None and 1 not in given_seats:
            args.ai_tribe = seats[0][1]
    else:
        if args.ai_tribe is not None:
            raise ValueError(f'--twin {args.twin} seats {len(seats) + 1}; --ai-tribe pins a two-seat lobby '
                             f'(its read-back demands two players), pass --seat-tribe 1=N instead')
        args.seat_tribes = list(getattr(args, 'seat_tribes', None) or []) + [
            (slot, tribe) for slot, tribe in seats if slot not in given_seats]
    args.seats = len(seats) + 1
    given = {p.split('=')[0] for p in args.lobby or []}
    args.lobby = list(args.lobby or []) + [f'{k}={v}' for k, v in lobby.items() if k not in given]


def refused_full_start(dump_all_start, log_window):
    """Why `--dump-all-start` is refused before anything is staged, or None
    (Loop 3933): `live_session.stage` bounds the full start to log window
    0 2, and run1516's first launch died on a later window with a traceback
    and no receipt; a start dump beside a later window is `--detail start:…`."""
    if not dump_all_start or not log_window or tuple(log_window) == (0, 2):
        return None
    lo, hi = log_window
    return (f'--dump-all-start is bounded to --log-window 0 2 (live_session.stage); a start dump beside '
            f"--log-window {lo} {hi} is --detail start:… instead (run1515's line in docs/RUNS.md; Loop 3933)")


def initial_players(path):
    """Read the header's PLAYER scalars; stop before the potentially huge game dump."""
    players, current, depth = [], None, None
    with path.open() as stream:
        for line in stream:
            text = line.strip()
            indent = len(line) - len(line.lstrip())
            if current is not None and text and indent <= depth:
                players.append(current)
                current = None
            if text == 'BEGIN GAME':
                break
            if text == 'BEGIN PLAYER':
                current, depth = {}, indent
            elif current is not None:
                m = re.fullmatch(r'(who|tribe|flags) (-?\d+)', text)
                if m:
                    current[m[1]] = int(m[2])
    if current is not None:
        players.append(current)
    return players


def stalled_before_frame_zero(gamelog):
    """True while the game has written no gamelog at all — what a launch
    stalled in DXVK's device setup looks like (parked 762). A gamelog with
    any bytes is a game past the device, and it is left alone: the
    per-frame wait is the caller's `--timeout`."""
    try:
        return gamelog.stat().st_size == 0
    except FileNotFoundError:
        return True


def trace_frames_so_far(trace):
    """The highest frame the tracer has written to `rontrace.log` — the
    `FRAME` record is type 2, its frame in word 1 and word 7 — read off
    the file's last 64 KiB of whole 32-byte records; None before the first
    frame or without the file."""
    try:
        size = trace.stat().st_size
    except FileNotFoundError:
        return None
    whole = size - size % 32
    if whole < 64:
        return None
    start = max(32, whole - 65536)
    start -= start % 32
    with trace.open('rb') as stream:
        stream.seek(start)
        chunk = stream.read(whole - start)
    frames = [row[1] for row in struct.iter_unpack('<8I', chunk) if row[0] == 2 and row[1] == row[7]]
    return max(frames) if frames else None


DEFAULT_TIMEOUT = 180
# Seconds a take may stand at its end frame before the runner ends it
# (Loop 3938): run1518, a `cover=1` take to 1100, wrote blocks 615-1099
# whole and held pool lane 1 until the 3600 s timeout. A take that ends
# itself does so in seconds.
END_FRAME_GRACE = 120


def end_frame_verdict(frames, end_frame, seen_at, now, grace=END_FRAME_GRACE):
    """`(seen_at, verdict)` for the wait loop (Loop 3938): `seen_at` is the
    clock when the trace first read `--end-frame` (None before), and the
    verdict is `'end'` once the game has stood there `grace` seconds
    without exiting — the runner then ends it, with the receipt saying so,
    instead of holding the lane to the timeout. No end frame, no trace or
    a trace short of it: nothing."""
    if not end_frame or frames is None or frames < end_frame:
        return None, None
    if seen_at is None:
        return now, None
    if now - seen_at >= grace:
        return seen_at, 'end'
    return seen_at, None


def hang_verdict(frame, seen, now, hang):
    """`(seen, verdict)` for the wait loop (item 5502): `seen` is the trace's
    last frame and the clock when it was first read there, and the verdict is
    `'hang'` once the game has stood on one frame `hang` seconds. A playback
    given a package it cannot take waits on that frame for ever and exits on
    nothing but the timeout. No frame yet is the stall's to judge; `hang` 0
    asks nothing."""
    if not hang or frame is None:
        return None, None
    if seen is None or seen[0] != frame:
        return (frame, now), None
    return seen, 'hang' if now - seen[1] >= hang else None


# Seconds a game past frame 0 may write nothing before the runner ends it
# (the pass of 2026-12-25): run2971's first launch stopped four minutes in,
# on the box its missing define would have skipped, and stood to 45 under
# `--timeout 3600`. The slowest filed take wrote a frame in 24 s.
TRACE_STALL = 120


def growth_sizes(output, gamelog):
    """What the game writes as it plays: the trace, its ranges and its
    gamelog, in bytes. A frame that dumps for minutes grows the last."""
    def size(path):
        try:
            return path.stat().st_size
        except FileNotFoundError:
            return 0
    return tuple(size(p) for p in (output/'rontrace.log', output/'rontrace.ranges', gamelog))


def quiet_verdict(frame, sizes, seen, now, quiet):
    """`(seen, verdict)` for the wait loop: `seen` is the last sizes and the
    clock when they were first read, and the verdict is `'stalled'` once
    nothing has grown for `quiet` seconds past frame 0. Before that the
    launch's own stall rule judges; `quiet` 0 asks nothing."""
    if not quiet or not frame:
        return None, None
    if seen is None or seen[0] != sizes:
        return (sizes, now), None
    return seen, 'stalled' if now - seen[1] >= quiet else None


def settle_timeout(args):
    """`--timeout` parses to None when not given: mark that, then take the
    default, so the pace line may raise a timeout nobody chose (Loop 3401b)."""
    args.timeout_defaulted = args.timeout is None
    if args.timeout is None:
        args.timeout = DEFAULT_TIMEOUT


def effective_timeout(defaulted, timeout, estimate):
    """The timeout a take runs to once the pace line has an estimate: a
    default one extends, once, to the estimate x 1.25 + 60 s (Loop 3401b:
    run1014's first detail take died at the default 180 s with its pace
    line's estimate past it, item 3393); an explicit one never changes, and
    neither is ever shortened."""
    if not defaulted or estimate is None:
        return timeout
    return max(timeout, -(-estimate * 5 // 4) + 60)


def pace_estimate(frame, seconds, end_frame):
    """The seconds from launch the end frame lies at on the pace so far, or
    None under a minute or before the first frame."""
    if not frame or seconds < 60:
        return None
    return round(end_frame / (frame / seconds))


def pace_line(frame, seconds, end_frame, timeout, raised_from=None):
    """One line on the capture's pace, once a minute of frames is in (Loop
    2874: run880 ran at a frame a second and met the hour's cap at 1219 of
    1260 with no receipt): the frames so far, the rate, the seconds the
    endpoint lies at on that rate, and whether that is past the timeout —
    or, with `raised_from`, that a default timeout was raised to meet it.
    None under a minute or before the first frame."""
    eta = pace_estimate(frame, seconds, end_frame)
    if eta is None:
        return None
    rate = frame / seconds
    line = (f"pace: {frame} frames in {seconds:.0f} s ({rate:.1f}/s); --end-frame {end_frame} at this "
            f"pace in about {eta} s, --timeout {timeout}")
    if raised_from is not None:
        return line[:-len(f"--timeout {timeout}")] + f"--timeout raised to {timeout} from the default {raised_from}"
    if eta > timeout:
        line = line[:-len(f", --timeout {timeout}")] + (f", which exceeds --timeout {timeout} — trim the "
                                                        "`end:` set or raise the timeout")
    return line


def refused_detail(detail):
    """Why a `--detail` is refused before anything is staged, or None:
    `GROUPS` beside `DEATHS` at one section prints no GROUPDATA at all
    (parked 1885: run791's first two takes died in `verify_game`, and the
    third dropped the pool by hand). A chapter that needs both has no
    capture shape until 1885 is understood; the refusal says so up front."""
    for section, cats in live_session.parse_detail(detail or ()).items():
        if cats.get('GROUPS', 0) > 0 and cats.get('DEATHS', 0) > 0:
            return (f'{section}: GROUPS with DEATHS at one section prints no GROUPDATA (parked 1885, 1931); '
                    'drop one of them, or capture the pool and the death list in two takes')
    return None


LONG_WINDOW = 1000


def refused_window(log_window, detail):
    """Why a `--log-window` is refused before anything is staged, or None:
    a window of `LONG_WINDOW` frames or more with no `--detail` stages the
    default (`end:UNITS=3`) on every frame — run830 was the long launched
    so, 37 minutes and 717 MB the walker could not stand on, and run831
    became the long (2107's line, Loop 2199). A long names its detail."""
    if not log_window or detail:
        return None
    lo, hi = log_window
    if hi - lo < LONG_WINDOW:
        return None
    return (f'--log-window {lo} {hi} with no --detail stages end:UNITS=3 on every frame (Loop 2199; run830: '
            "37 minutes, 717 MB, unwalkable); pass the long's own --detail lines (run831's in docs/RUNS.md), "
            'or a window under 1000 frames')


def launchd_manager(run=subprocess.run):
    """`launchctl managername`: `Aqua` in a GUI login session, `Background`
    under a daemon's process tree (Claude Code's own, through ccc), None
    where launchctl is missing or refuses."""
    try:
        return run(['launchctl', 'managername'], capture_output=True, text=True, check=True).stdout.strip() or None
    except (OSError, subprocess.CalledProcessError):
        return None


def refused_launch_context(manager):
    """Loop 3334 (the forty-fifth pass): a click-free capture launched
    straight from a session has no window-server session — winemac.drv
    refuses, the game dies in 3.8 s on `nodrv_CreateWindow`, and the run
    reads as a renderer failure (ORACLE, "The click-free lane needs a
    window"); 3329 lost two launches to it. `launchctl managername` reads
    `Aqua` through RonDriver.app and `Background` from a session's tree
    (measured 2026-10-19, both ways), so the launch is refused before it
    stages. None (no launchctl) is not refused: the window check is
    macOS's."""
    if manager is None or manager == 'Aqua':
        return None
    return (f"this process runs under launchd's `{manager}` manager, with no window-server session: "
            "the game would die in seconds on `nodrv_CreateWindow` and read as a renderer failure "
            "(docs/ORACLE.md, \"The click-free lane needs a window\"). Launch through the driver app "
            "instead — `zsh tools/gamelog/viadriver.sh tools/explore/golden_capture.sh <output> …` — "
            "and wait on its `log:` with `tools/gamelog/waitrun.sh` (Loop 3334)")


def refused_playback_cmd_file(path):
    """Why a `--cmd-file` beside `--recording` is refused, or None (item
    4088): the recording owns the lobby and the orders, so the only lines a
    playback takes are `@dumpall` ones — the logger's dump-all flag for one
    frame (`tracer.c`'s `I_DUMPALL`), which issues nothing to the game. Run
    1562's packet and its windowed record are a pair through it."""
    if path is None:
        return None
    for raw in Path(path).read_text().splitlines():
        line = raw.strip()
        if not line or line.startswith('#'):
            continue
        frame, _, text = line.partition(' ')
        if text.strip() != '@dumpall':
            return (f'--recording owns the lobby and the orders; a --cmd-file beside it holds `<frame> @dumpall` '
                    f'lines only, got {raw!r}')
    return None


def data_override_arg(value):
    """`REL=FILE` for `--data-override` (item 4272): FILE resolved here."""
    rel, sep, path = value.partition('=')
    if not sep or not rel or not path:
        raise argparse.ArgumentTypeError('--data-override takes REL=FILE')
    return (rel, str(Path(path).expanduser().resolve()))


def refused_tracer_defs(defs):
    """Why a `--tracer-def` set is refused before the lane is taken, or
    None: `RON_STATE_FRAME` names a packet frame and the tracer's
    `live_frame_snapshot.h` `#include`s `RON_STATE_PLAN`, so a define set
    with the frame and no plan dies in the build after the lane is taken
    (parked 2006, Loop 2054: run810's first take spent the lane on it)."""
    names = {d.split('=', 1)[0] for d in defs or ()}
    if 'RON_STATE_FRAME' in names and 'RON_STATE_PLAN' not in names:
        return ('RON_STATE_FRAME without RON_STATE_PLAN dies in the tracer build (parked 2006, Loop 2054); '
                "add --tracer-def 'RON_STATE_PLAN=\"<plan.h>\"' (docs/EMULATOR.md §8), or drop the frame")
    return None


# **A recording's state take plays at the original's own Very Fast**
# (DECISIONS 189 §1; Ramon, 2026-12-16). A playback is paced by
# `TurnControl::timings[playback_speed]`, 67 ms a frame at Normal, whatever
# `!ffwd` says, and every replay take to run2489 ran at about 14 frames a
# second for it. `RON_FAST_PLAYBACK` sets the speed the replay window's own
# button sets, and `RON_FAST_PLAYBACK_NO_SCENE` hides the scene: 6.8 to 9.3
# times the rate on four recordings, each equal to its real-time take on
# every frame's seed, every checksum record and every draw of the game's
# RNG (`docs/audit/2026-12-16-fable-pass-twenty-seventh.md`). The take's
# draw-side functions are not entered, 74 of them on row 141, so a take
# that wants the scene, a photograph or a render probe says `--pace real`,
# and any define outside the state take's own leaves the pace real unless
# `--pace fast` names it.
STATE_TAKE_DEFS = frozenset({'RON_CHECKSUMS', 'RON_RANGES', 'RNG_MASK', 'RNG_FROM',
                             'RON_IGNORE_BROKEN_REPLAY', 'RON_FAST_PLAYBACK',
                             'RON_FAST_PLAYBACK_NO_SCENE', 'RON_FAST_PLAYBACK_SUMS_ONLY'})


def paced(pace, recording, defs, callwin):
    """The take's pace, tracer defines and call window as the take runs:
    `(pace, defs, callwin)`. `pace` None is the default: fast for a
    recording whose defines are a state take's and include the checksums,
    real for everything else. A fast take with no `--callwin` closes the
    call proxies' window (`1-0`): no reader of a state take reads a call
    record, and the window was 23.4 million records of row 141's log.
    Raises ValueError on `--pace fast` with no recording."""
    defs = list(defs or [])
    names = {d.split('=', 1)[0] for d in defs}
    if pace is None:
        pace = ('fast' if recording is not None and 'RON_CHECKSUMS' in names
                and names <= STATE_TAKE_DEFS else 'real')
    if pace == 'real':
        return 'real', defs, callwin
    if recording is None:
        raise ValueError('--pace fast is a playback\'s: the speed it sets is read only when a recording plays')
    if 'RON_FAST_PLAYBACK' not in names:
        defs.append('RON_FAST_PLAYBACK')
    if 'RON_FAST_PLAYBACK_NO_SCENE' not in names and 'RON_HIDE_SCENE' not in names:
        defs.append('RON_FAST_PLAYBACK_NO_SCENE')
    return 'fast', defs, (list(callwin) if callwin else [1, 0])


# A ranges record's raw size while its game plays, by the takes on disk:
# run1799 13.1 GB to 12,000, run1797 6.3 GB to 6,084, run1844 22 GB to
# 19,001. Filing splits and compresses it to about a seventh.
RANGES_TENTHS_GB_PER_1000_FRAMES = 12  # 1.2 GB a thousand frames
# The lines whose own rate is measured, by `RNG_MASK` bit (item 5005): a
# units-and-groups take, run1969, 1.40 GB to 5,600; units alone, run1971,
# 2.40 GB to 9,611 (12 GB was asked, Loop line of item 5004). Units 3
# tenths, groups 1. Guys 1 (item 5017): run1970, units and guys, 1.89 GB
# to 6,494, under 3 tenths for the two. A mask with any other line is sized
# as the whole.
RANGES_TENTHS_BY_LINE = {0: 3, 5: 1, 6: 1}
# What a ranges take with no `--end-frame` is sized as: the longest game on disk.
RANGES_FRAMES_UNBOUNDED = 21044
# `tools/disk.py`'s `LOW_GB`: under it a gate's own run can fill the disk.
DISK_LOW_GB = 30


def ranges_mask(defs):
    """The `RNG_MASK` a take's tracer defs name, or None for the whole."""
    for d in defs or ():
        name, _, value = d.partition('=')
        if name == 'RNG_MASK' and value:
            try:
                return int(value.rstrip('uUlL'), 0)
            except ValueError:
                return None
    return None


def ranges_from(defs):
    """The first tracer frame a take's `RNG_FROM` keeps, 0 with none
    (`tools/trace/ranges.h`; DECISIONS 173 §4)."""
    for d in defs or ():
        name, _, value = d.partition('=')
        if name == 'RNG_FROM' and value:
            try:
                return max(0, int(value.strip('()').rstrip('uUlL'), 0))
            except ValueError:
                return 0
    return 0


def ranges_tenths(mask):
    """Tenths of a GB a thousand frames a take under `mask` writes raw."""
    if mask is None:
        return RANGES_TENTHS_GB_PER_1000_FRAMES
    bits = {b for b in range(32) if (mask >> b) & 1}
    if not bits <= set(RANGES_TENTHS_BY_LINE):
        return RANGES_TENTHS_GB_PER_1000_FRAMES
    return min(RANGES_TENTHS_GB_PER_1000_FRAMES, sum(RANGES_TENTHS_BY_LINE[b] for b in bits))


def ranges_peak_gb(end_frame, mask=None, start=0):
    """The whole gigabytes a ranges take's raw record reaches by
    `end_frame`, its sets written from frame `start` (`RNG_FROM`)."""
    frames = max(0, (end_frame or RANGES_FRAMES_UNBOUNDED) - start)
    return -(-(frames * ranges_tenths(mask)) // 10000)


# **A take that lacks a define its file's last one carried says so** (the
# pass of 2026-12-25). run2971's first launch had no
# `RON_IGNORE_BROKEN_REPLAY`, which run2960 and run2967 of the same game file
# carried, and stood until a person ended it at 45 minutes. Every filed
# take's receipt says what it was built with (`staged.tracer_defs`). A line
# and not a refusal: over 421 pairs of filed takes a refusal would have
# stopped 86 that filed whole, and a take that does stop is ended by
# `--trace-stall-seconds`; `--defs-strict` refuses. A define's value is the
# take's own, so names are compared, and never those the runner adds itself
# (`paced`) or that only say what a take records.
RUNNERS_OWN_DEFS = frozenset({'RON_FAST_PLAYBACK', 'RON_FAST_PLAYBACK_NO_SCENE', 'RON_FAST_PLAYBACK_SUMS_ONLY',
                              'RON_CHECKSUMS', 'RON_RANGES', 'RON_RANGES_CAP_MB', 'RNG_MASK', 'RNG_FROM',
                              'RON_STATE_FRAME', 'RON_STATE_PLAN', 'FS_MS'})
RECORDING_SUFFIXES = ('_PROBE', '_CAPSULE', '_CENSUS')


def newest_take_of(recording, golden):
    """`(run, tracer defines)` of the newest successful take filed under
    `golden` as `run*` whose recording is this file, by its bytes; None
    without one. A stalled or failed take has no such receipt."""
    wanted, newest = sha(recording), None
    for path in Path(golden).glob('run*/receipt.json'):
        try:
            takes = json.loads(path.read_text())
        except (OSError, ValueError):
            continue
        for take in takes if isinstance(takes, list) else [takes]:
            if not take.get('success') or (take.get('recording') or {}).get('sha256') != wanted:
                continue
            at = take.get('launched_at') or ''
            if newest is None or at > newest[0]:
                newest = (at, path.parent.name, (take.get('staged') or {}).get('tracer_defs') or [])
    return newest and newest[1:]


def defs_differ_line(recording, defs, golden):
    """The line for a playback that lacks a define its file's newest filed take carried, or None."""
    take = newest_take_of(recording, golden)
    if take is None:
        return None
    run, had = take
    names = {d.split('=', 1)[0] for d in defs or []} | RUNNERS_OWN_DEFS
    missing = [d for d in dict.fromkeys(had)
               if (name := d.split('=', 1)[0]) not in names and not name.endswith(RECORDING_SUFFIXES)]
    return f'DEFS DIFFER: {Path(recording).name} lacks {", ".join(missing)}, which {run} carried' if missing else None


def free_gb(path=None):
    """Whole gigabytes free on the volume the archives live on."""
    return shutil.disk_usage(path or Path.home()).free // (1 << 30)


def refused_ranges_disk(defs, end_frame, free):
    """Why a `RON_RANGES` take is refused before the lane is taken, or None
    (DECISIONS 159). The record is written raw while the game plays and is
    split and compressed only at filing, so what a take needs is its peak
    above the disk tool's low mark, and nothing after it is filed. The rule
    before this was a clause, "every take stops under 60", sized for a
    record nothing compressed until a pass; with four lanes' trees out the
    disk stood at 56 to 60 GB through a tranche and the clause refused
    every row that still needs its one whole take."""
    names = {d.split('=', 1)[0] for d in defs or ()}
    if 'RON_RANGES' not in names:
        return None
    peak = ranges_peak_gb(end_frame, ranges_mask(defs), ranges_from(defs))
    need = DISK_LOW_GB + peak
    if free >= need:
        return None
    return (f'{free} GB free and this ranges take wants {need}: its raw record reaches about {peak} GB by '
            f'frame {end_frame or RANGES_FRAMES_UNBOUNDED} before filing compresses it, above a floor of '
            f'{DISK_LOW_GB} (DECISIONS 159). Reap merged lane rows and run `python3 tools/disk.py`, then take it')


def exit_verdict(report, stalled):
    """What a launch that exited with no gamelog gets: `'retake'` once —
    run801's first take died on a Wine page fault before frame 0 with no
    `gamelog.txt`, and the retake was by hand (parked 1987) — and nothing
    the second time, so the receipt carries the failure. A game that wrote
    frames and exited is the verifier's."""
    if not stalled or 'retaken_after_exit_seconds' in report:
        return None
    return 'retake'


def stall_verdict(report, seconds_since_launch, stall, stalled):
    """What a launch that has written no gamelog gets: `None` while it is
    within `stall` seconds or `stall` is off; `'relaunch'` the first time;
    `'give_up'` the second. One relaunch is parked 762's (DXVK's device
    setup); a relaunch that stalls too is not the device — run584's second
    start sat 48 minutes behind a permission prompt while the lane waited
    out its timeout (item 1429, parked 1469; the twenty-fifth pass) — and
    is ended at once, so the lane's wait is two stalls, not an hour."""
    if not stall or not stalled or seconds_since_launch < stall:
        return None
    if 'relaunched_after_seconds' not in report:
        return 'relaunch'
    if 'stalled_twice_after_seconds' not in report:
        return 'give_up'
    return None


# 2026-12-21: after the host's reboot nothing held the display awake, it
# slept at 11:50:52, and the 13:05 takes on both pool lanes each stalled
# before frame 0 twice, their `wine.log`s ending on DXVK's `Using 10
# compiler threads`; a third sat 170 s on that line until `caffeinate -u`
# woke the display, then ran to `success` (docs/ORACLE.md, parked 762). So a
# stall's receipt says what the display was doing. The reader is pmset, by
# its absolute path; what it reads is a record and never the verdict.
PMSET = '/usr/bin/pmset'
DISPLAY_EVENT = re.compile(r'Display is turned (on|off)')
DISPLAY_ASSERTION = re.compile(r'^\s*PreventUserIdleDisplaySleep\s+(\d+)\s*$', re.M)
DISPLAY_HOLDER = re.compile(r'^\s*pid \d+\(.*\bPreventUserIdleDisplaySleep\b.*$', re.M)


def display_state(run=None):
    """What the display was doing, from pmset: the last `Display is turned
    on/off` line of `pmset -g log` (`display` is `'on'`, `'off'` or None),
    the system-wide `PreventUserIdleDisplaySleep` count of `pmset -g
    assertions` and the lines of the processes that hold one. A read that
    fails is recorded under `log_error` or `assertions_error`; nothing here
    raises."""
    run = run or subprocess.run
    state = {'read_at': wall(), 'display': None, 'last_display_event': None,
             'prevent_display_sleep': None, 'display_sleep_holders': []}
    try:
        # The log is tens of MB (32 MB on 2026-12-21); its last match is the
        # state.
        out = run([PMSET, '-g', 'log'], capture_output=True, text=True, errors='replace', timeout=120).stdout
        last = None
        for line in str(out or '').splitlines():
            if DISPLAY_EVENT.search(line):
                last = line
        if last is not None:
            state['last_display_event'] = ' '.join(last.split())
            state['display'] = DISPLAY_EVENT.search(last)[1]
    except Exception as exc:
        state['log_error'] = f'{type(exc).__name__}: {exc}'
    try:
        out = str(run([PMSET, '-g', 'assertions'], capture_output=True, text=True, errors='replace',
                      timeout=30).stdout or '')
        found = DISPLAY_ASSERTION.search(out)
        state['prevent_display_sleep'] = int(found[1]) if found else None
        state['display_sleep_holders'] = [' '.join(m.split()) for m in DISPLAY_HOLDER.findall(out)]
    except Exception as exc:
        state['assertions_error'] = f'{type(exc).__name__}: {exc}'
    return state


def read_display(display):
    """`display()`, or what went wrong reading it: a stall's record, never
    a change to its verdict."""
    try:
        return display()
    except Exception as exc:
        return {'display': None, 'error': f'{type(exc).__name__}: {exc}'}


PS = '/bin/ps'
SAMPLE = '/usr/bin/sample'
LSOF = '/usr/sbin/lsof'
LS = '/bin/ls'
# Wine's launcher, as the first word of its command line.
WINE_START = re.compile(r'^(?:\S*[\\/])?start\.exe(?:\s|$)', re.I)
STALL_SAMPLE_SECONDS = 5
STALL_LIST_SECONDS = 5
REAP_SECONDS = 2
DEFAULT_RECORDED_GAMES = Path.home() / 'Documents/My Games/Rise of Nations/Recorded Games'


def bounded_run(command, *, timeout, capture_output=True, **kwargs):
    """`subprocess.run` whose timeout holds: that one kills the child and then
    waits for it without limit, and a listing held in the kernel by the
    Documents consent may not die. This one waits `REAP_SECONDS` more and
    leaves the child behind."""
    if capture_output:
        kwargs.update(stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    child = subprocess.Popen(command, **kwargs)
    try:
        out, err = child.communicate(timeout=timeout)
    except subprocess.TimeoutExpired:
        child.kill()
        try:
            child.wait(timeout=REAP_SECONDS)
        except subprocess.TimeoutExpired:
            pass
        for pipe in (child.stdout, child.stderr):
            if pipe:
                pipe.close()
        raise
    return subprocess.CompletedProcess(command, child.returncode, out, err)


def wine_path(path):
    """A unix path as the game's own process carries it."""
    return 'Z:' + str(path).replace('/', '\\')


def stalled_game_pids(output, pgid=None, run=None):
    """PIDs of the stalled `riseofnations_trace.exe` for `output` (DECISIONS
    209 §1). The game's own process names its executable by the `Z:` path;
    the unix path is on the lines of the runner's shell (`pgid`) and of
    Wine's `start.exe`, which wait and are never the game (run2877). Then
    the unix path, any `riseofnations_trace.exe` in `pgid` and live children
    there. Never one that only shares the name: `sample` suspends what it
    reads, and another lane's game is healthy."""
    run = run or bounded_run
    exe = str(Path(output) / 'riseofnations_trace.exe')
    try:
        proc = run([PS, '-axo', 'pid=,pgid=,command='], capture_output=True, text=True,
                   errors='replace', timeout=5)
    except (OSError, subprocess.SubprocessError):
        return []
    windows, exact, in_pgid_exe, in_pgid_child = [], [], [], []
    for line in str(proc.stdout or '').splitlines():
        parts = line.strip().split(None, 2)
        if len(parts) < 3 or not parts[0].isdigit() or not parts[1].isdigit():
            continue
        pid, pgrp, cmd = int(parts[0]), int(parts[1]), parts[2]
        if pid == pgid or WINE_START.search(cmd):
            continue
        if wine_path(exe) in cmd:
            windows.append(pid)
        elif exe in cmd:
            exact.append(pid)
        elif pgid and pgrp == pgid:
            (in_pgid_exe if 'riseofnations_trace.exe' in cmd else in_pgid_child).append(pid)
    return windows or exact or in_pgid_exe or in_pgid_child


def sample_stalled_game(output, tag, pgid=None, *, recorded_games=None, run=None):
    """Sample a game stalled before frame 0 before killing it (DECISIONS 209 §1;
    docs/ORACLE.md, "A stall before the window"): `sample <pid> 5` of every
    match, `lsof -p` of them all, and a 5 s bounded listing of the recorded games folder,
    each written to a file in `output` and named in the receipt."""
    run = run or bounded_run
    output = Path(output)
    pids = stalled_game_pids(output, pgid=pgid, run=run)
    lsof_name = f'{tag}-lsof.txt'
    rec_name = f'{tag}-recorded-games.txt'
    lsof_path = output / lsof_name
    rec_path = output / rec_name

    def write_output(path, proc):
        body = (str(proc.stdout or '') + str(proc.stderr or ''))
        path.write_text(body or f'(exit {proc.returncode}, no output)\n')

    def sampled(pid):
        name = f'{tag}-sample-{pid}.txt'
        path = output / name
        record = {'file': name, 'pid': pid, 'exit_code': None, 'timed_out': False}
        try:
            proc = run([SAMPLE, str(pid), str(STALL_SAMPLE_SECONDS), '-file', str(path)],
                       capture_output=True, text=True, errors='replace', timeout=STALL_SAMPLE_SECONDS + 15)
            if not path.is_file():
                write_output(path, proc)
            record['exit_code'] = proc.returncode
        except subprocess.TimeoutExpired:
            path.write_text(f'timed out after {STALL_SAMPLE_SECONDS + 15} s sampling pid {pid}\n')
            record['timed_out'] = True
        except OSError as exc:
            record['error'] = f'{type(exc).__name__}: {exc}'
            path.write_text(record['error'] + '\n')
        return record

    if pids:
        sample_rec = [sampled(pid) for pid in pids]
        try:
            proc = run([LSOF, '-p', ','.join(str(p) for p in pids)],
                       capture_output=True, text=True, errors='replace', timeout=10)
            write_output(lsof_path, proc)
            lsof_rec = {'file': lsof_name, 'pids': pids, 'exit_code': proc.returncode, 'timed_out': False}
        except subprocess.TimeoutExpired:
            lsof_path.write_text(f'timed out after 10 s running lsof on {pids}\n')
            lsof_rec = {'file': lsof_name, 'pids': pids, 'exit_code': None, 'timed_out': True}
        except OSError as exc:
            lsof_path.write_text(f'{type(exc).__name__}: {exc}\n')
            lsof_rec = {'file': lsof_name, 'pids': pids, 'exit_code': None, 'timed_out': False,
                        'error': f'{type(exc).__name__}: {exc}'}
    else:
        (output / f'{tag}-sample.txt').write_text('no game process found to sample\n')
        lsof_path.write_text('no game process found for lsof\n')
        sample_rec = [{'file': f'{tag}-sample.txt', 'pid': None, 'exit_code': None, 'timed_out': False,
                       'skipped': 'no game pid'}]
        lsof_rec = {'file': lsof_name, 'pids': [], 'exit_code': None, 'timed_out': False, 'skipped': 'no game pid'}

    rec_dir = Path(recorded_games) if recorded_games is not None else Path(
        os.environ.get('RON_RECORDED_GAMES_DIR') or DEFAULT_RECORDED_GAMES)
    try:
        proc = run([LS, '-la', str(rec_dir)], capture_output=True, text=True, errors='replace',
                   timeout=STALL_LIST_SECONDS)
        write_output(rec_path, proc)
        rec_rec = {'path': str(rec_dir), 'file': rec_name, 'exit_code': proc.returncode, 'timed_out': False}
    except subprocess.TimeoutExpired:
        rec_path.write_text(f'timed out after {STALL_LIST_SECONDS} s listing {rec_dir}\n')
        rec_rec = {'path': str(rec_dir), 'file': rec_name, 'exit_code': None, 'timed_out': True}
    except OSError as exc:
        rec_path.write_text(f'{type(exc).__name__}: {exc}\n')
        rec_rec = {'path': str(rec_dir), 'file': rec_name, 'exit_code': None, 'timed_out': False,
                   'error': f'{type(exc).__name__}: {exc}'}

    return {'pids': pids, 'sample': sample_rec, 'lsof': lsof_rec, 'recorded_games': rec_rec}


def read_stall_probe(probe, output, tag, pgid):
    """Run `probe(output, tag, pgid)`, recording any error without changing
    the stall verdict or relaunch path."""
    try:
        return probe(output, tag, pgid)
    except Exception as exc:
        return {'error': f'{type(exc).__name__}: {exc}'}


def stall_probe_phrase(probe):
    """Extra clause for a stall give-up sentence when the recorded-games
    listing itself hung (the macOS Documents consent signature)."""
    if isinstance(probe, dict) and (probe.get('recorded_games') or {}).get('timed_out'):
        return f'; recorded games listing timed out after {STALL_LIST_SECONDS} s (likely Documents folder consent)'
    return ''


def display_phrase(state):
    """One clause for a stall's sentence: what the display was doing."""
    if not state.get('display'):
        why = state.get('error') or state.get('log_error') or 'no `Display is turned` line in pmset -g log'
        said = f'the display\'s state unread ({why})'
    else:
        said = f'the display was {state["display"]} (pmset: {state["last_display_event"]})'
    held = state.get('prevent_display_sleep')
    if held == 0:
        said += ', no PreventUserIdleDisplaySleep held'
    elif held:
        said += f', PreventUserIdleDisplaySleep held by {held}'
    return said


# Loop 3741: Wine's startup fault, a 32-bit thread entering one of wow64cpu's
# two bop entries (+0x1139 a syscall, +0x123d a unix call) still in 32-bit
# mode (docs/ORACLE.md, "What `7BF21139` actually is"). `docs/RUNS.md` names
# it about fifteen times since run1031, before frame 0, most on pool lane 1;
# on run1419 `winedbg` waited, the take sat silent, and the stall rule spent
# its one relaunch on it.
PAGE_FAULT = re.compile(r'^.*Unhandled page fault on read access to [0-9A-F]{8} '
                        r'at address 7BF2(?:1139|123D)\b.*$', re.M | re.I)
# The fault's own relaunches, counted apart from the stall's one.
PAGE_FAULT_RELAUNCHES = 2
DEFAULT_WINE_BIN = '/Applications/Wine Stable.app/Contents/Resources/wine/bin/wine'


def page_fault_line(log):
    """The line of a take's Wine output (`wine.log`) that carries the
    wow64cpu startup fault, or None — no file, or no such line."""
    try:
        text = log.read_text(errors='replace')
    except FileNotFoundError:
        return None
    found = PAGE_FAULT.search(text)
    return found[0].strip() if found else None


def fault_verdict(report, fault, stalled):
    """What a take whose Wine output carries the startup fault gets, while
    it has written no gamelog: `'relaunch'` at once, `PAGE_FAULT_RELAUNCHES`
    times — the fault's own budget, apart from the stall's one, so a fault
    followed by a stall still has a try left (run1419) — and `'give_up'`
    after. A game past frame 0 is the verifier's."""
    if not fault or not stalled:
        return None
    spent = sum(1 for r in report.get('relaunches', ()) if r.get('reason') == 'page_fault')
    return 'relaunch' if spent < PAGE_FAULT_RELAUNCHES else 'give_up'


def wineserver_kill(prefix, run=None):
    """`wineserver -k` on the lane's prefix between tries (Loop 3741), so a
    server wedged by the faulted process is not inherited by the next — the
    `wineserver` beside `RON_WINE_BIN`, as `lane.sh` finds it. Its exit code,
    or None when it could not run; it never fails the take."""
    run = run or subprocess.run
    server = Path(os.environ.get('RON_WINE_BIN') or DEFAULT_WINE_BIN).parent / 'wineserver'
    try:
        code = run([str(server), '-k'], env=dict(os.environ, WINEPREFIX=str(prefix)),
                   capture_output=True, text=True, timeout=30).returncode
    except (OSError, subprocess.SubprocessError):
        return None
    # The receipt is JSON: anything but an exit code is recorded as none.
    return code if isinstance(code, int) else None


def lane_prefix():
    """The prefix this take's launches run in: the held lane's, a hand-set
    `RON_WINEPREFIX`, or `lanes.sh`'s; None when none can be read."""
    if HELD.get('prefix'):
        return HELD['prefix']
    if os.environ.get('RON_WINEPREFIX'):
        return os.environ['RON_WINEPREFIX']
    try:
        return lane_paths(lane_env())['prefix']
    except (OSError, ValueError):
        return None


def verify_game(path, style, end, seed=None, detail=None, ai_tribe=None, log_window=None, seat_tribes=(),
                allow_early_end=False, lobby=(), seats=None, human_who=None):
    # Read back the game's identity, never infer it from requested settings.
    styles = set()
    seeds = set()
    closing = False
    closing_frame = None
    frame = None
    groupdata = 0
    group_frames = set()
    with path.open(errors='strict') as f:
        for line in f:
            m = re.fullmatch(r'\s*MAP_STYLE (\d+)\s*', line)
            if m: styles.add(int(m[1]))
            m = re.fullmatch(r'\s*\(int\)seed (\d+)\s*', line)
            if m: seeds.add(int(m[1]))
            m = re.fullmatch(r'\s*BEGIN FRAME (\d+)\s*', line)
            if m: frame = int(m[1])
            # The closing block follows the last frame; a lobby that ends
            # itself before `end` closes early, accepted only when asked
            # (parked 1551: run676 ended at 4340 of 24000).
            if line.strip() == 'GameInfo closing' and frame is not None and (
                    frame == end + 1 or (allow_early_end and frame <= end)):
                closing = True
                closing_frame = frame
            if line.strip() == 'BEGIN GROUPDATA':
                groupdata += 1
                if frame is not None and 1 <= frame <= end:
                    group_frames.add(frame)
    if styles != {style} or not closing:
        raise ValueError(f'game identity/closing dump mismatch: maps={styles}, closing={closing}')
    if seed is not None and seeds != {seed}:
        raise ValueError(f'seed read-back mismatch: {seeds}')
    # A capture that asked for the group pool and printed none of it is a
    # failed capture (parked 735): run210 and run223 lost the pool silently,
    # and the chapters they were run for are about the pool.
    asked = any(cats.get('GROUPS', 0) > 0 for cats in live_session.parse_detail(detail or ()).values())
    if asked and groupdata == 0:
        raise ValueError('GROUPS was asked for and no GROUPDATA block was printed (parked 735)')
    # A start dump cannot prove that the requested per-frame pool survived
    # the logger's inherited detail filter (item 1442).
    end_groups = live_session.parse_detail(detail or ()).get('[End Frame]', {}).get('GROUPS', 0)
    if end_groups and log_window:
        lo, hi = log_window
        missing = set(range(max(1, lo), min(end + 1, hi, closing_frame))) - group_frames
        if missing:
            raise ValueError(f'GROUPDATA missing in requested window: {sorted(missing)}')
    players = initial_players(path)
    if ai_tribe is not None:
        by_who = {p.get('who'): p for p in players}
        if (len(players) != 2 or set(by_who) != {0, 1}
                or by_who[0].get('tribe') != 4 or by_who[1].get('tribe') != ai_tribe
                or not by_who[0].get('flags', 0) & 4 or by_who[1].get('flags', 0) & 4):
            raise ValueError(f'player read-back mismatch: {players}')
    if human_who is not None:
        humans = [p.get('who') for p in players if p.get('flags', 0) & 4]
        if humans != [human_who]:
            raise ValueError(f'human seat read-back mismatch: {players} for who {human_who} (item 4299)')
    if seat_tribes:
        by_who = {p.get('who'): p for p in players}
        whos = solo_whos(human_who or 0, max(slot for slot, _ in seat_tribes) + 1)
        if any(by_who.get(whos[slot], {}).get('tribe') != tribe for slot, tribe in seat_tribes):
            raise ValueError(f'seat tribe read-back mismatch: {players} for {list(seat_tribes)}')
    # Item 3976: a twin pins its sibling's seat count, read back as seats
    # 0..n-1 exactly, as the two-seat `ai_tribe` arm reads back two.
    if seats is not None and sorted(p.get('who') for p in players) != list(range(seats)):
        raise ValueError(f'seat count read-back mismatch: {players} for {seats} seats (item 3976)')
    # Loop 3928: a lobby field the take asked for is read back from the
    # header, as the tribe is — a twin on a stale lane differed from frame 0
    # and nothing the lane printed said why.
    asked = {k: int(v) for k, v in (p.split('=') for p in lobby or ()) if k in TWIN_LOBBY}
    lobby_read = lobby_readback(path, tuple(asked)) if asked else {}
    if any(lobby_read.get(k) != v for k, v in asked.items()):
        raise ValueError(f'lobby read-back mismatch: asked {asked}, read {lobby_read} (Loop 3928)')
    return {'map_style': style, 'closing_frame': closing_frame, 'ended_early': closing_frame != end + 1,
            'seed_observed': sorted(seeds),
            'groupdata_blocks': groupdata, 'groupdata_frames': sorted(group_frames), 'players': players,
            'lobby_read': lobby_read}


def verify_restored(output, profile):
    required = [output/'settings-backup'/name for name in live_session.NAMES]
    required.append(output/'settings-backup/PlayerProfile/Player.dat')
    if not all(p.is_file() for p in required):
        raise ValueError('incomplete settings backup')
    count = 0
    for backup in (output / 'settings-backup').rglob('*'):
        if backup.is_file():
            target = profile / backup.relative_to(output / 'settings-backup')
            if target.read_bytes() != backup.read_bytes():
                raise ValueError(f'settings restoration mismatch: {target}')
            count += 1
    return count


def sha(path):
    h=hashlib.sha256()
    with path.open('rb') as f:
        for chunk in iter(lambda: f.read(1024*1024), b''): h.update(chunk)
    return h.hexdigest()


def staged_callwin(output):
    """The proxies' call window as `rontrace.cfg` holds it, `[lo, hi]` or None.

    Read back from the file the tracer reads, never from the arguments
    (parked 649, the thirteenth pass): `live_session.stage` writes
    `callwin=0-<end>` when no `--callwin` was given, so a receipt that
    echoed the argument said `null` for run157 while the trace held 25,992
    proxied calls, and a worker who trusted it would not have looked.
    """
    cfg = output / 'rontrace.cfg'
    if not cfg.is_file():
        return None
    for line in cfg.read_text().splitlines():
        if line.startswith('callwin='):
            lo, _, hi = line[len('callwin='):].partition('-')
            try:
                return [int(lo), int(hi)]
            except ValueError:
                return None
    return None


# Item 3497 (the steer, on 3484's measure; Loop 3496): the pool's defaults.
# The mirror off leaves the dump byte-identical after the header and the draw
# stream identical on three lobbies (run1103-1108), and a dumped frame goes
# from 2.7-3.3 s to 0.06-0.09 s; the cursor pin is clean against its unpinned
# twin on the same three (Loop 3432). `--console-log 1` and `--cursor none`
# restore the old take, and the receipt's `staged` says which ran.
DEFAULT_CONSOLE_LOG = 0
DEFAULT_CURSOR = '1400,1000'


def cursor_arg(text):
    if text == 'none':
        return None
    if not re.fullmatch(r'\d+,\d+', text):
        raise argparse.ArgumentTypeError("takes X,Y in client pixels, or `none`")
    return text


def wall():
    return time.strftime('%Y-%m-%dT%H:%M:%S%z')


def capture(args, output, style, run=None, display=None, stall_probe=None):
    """One map's take. `run` runs `wineserver -k` between tries (injected by
    the tests; `subprocess.run` otherwise); `display` reads what the display
    was doing when a take stalls (`display_state` otherwise); `stall_probe`
    samples a stalled game before it is killed (`sample_stalled_game` otherwise)."""
    display = display or display_state
    stall_probe = stall_probe or sample_stalled_game
    report = {'map_requested': style, 'success': False, 'settings_restored': False}
    if HELD:
        report['lane'] = HELD['lane']
        report['lane_prefix'] = HELD['prefix']
    # Loop 3741: the startup fault's tally on this take's pool lane, so a
    # lane that carries it is the one whose prefix `tools/gamelog/prefix.sh`
    # rebuilds.
    report['page_faults'] = {'lane': HELD.get('lane') or int(os.environ.get('RON_CAPTURE_LANE') or 1),
                             'count': 0}
    # Loop 3754: on every take, so an absent field is a receipt from before
    # Loop 3741 and never a clean take.
    report['relaunches'] = []
    recording = getattr(args, 'recording', None)
    playback = recording is not None
    gamelog = capture_log(output, playback)
    launch_args = LAUNCH_ARGS + (['-config', 'input.rcx'] if playback else [])
    staged = False
    process = None
    saves_before = None
    started = time.monotonic()
    try:
        require_closed()
        minute = getattr(args, 'ffwd_minute', None)
        live_session.stage(SimpleNamespace(install=args.install, output=output, profile=args.profile,
                                           end_frame=args.end_frame,
                                           fast_forward=args.end_frame>37 and minute is None
                                                        and not getattr(args, 'no_ffwd', False),
                                           hide_scene=False, ffwd_minute=minute,
                                           dump_all_start=getattr(args, 'dump_all_start', False),
                                           log_window=getattr(args, 'log_window', None),
                                           detail=getattr(args, 'detail', None),
                                           cover=getattr(args, 'cover', None),
                                           callwin=getattr(args, 'callwin', None),
                                           stride=getattr(args, 'stride', None),
                                           cursor=getattr(args, 'cursor', None),
                                           hover=getattr(args, 'hover', False),
                                           dumptime=getattr(args, 'dumptime', None),
                                           cmd_file=getattr(args, 'cmd_file', None),
                                           data_overrides=getattr(args, 'data_overrides', None)))
        # The receipt carries what was staged, so a run's window and detail are
        # read back from the run rather than from the command that asked for it.
        full_start = getattr(args, 'dump_all_start', False)
        report['staged'] = {'log_window': getattr(args, 'log_window', None) or ([0, 2] if full_start else list(live_session.DEFAULT_WINDOW)),
                            'dump_all_start': full_start,
                            'detail': list(getattr(args, 'detail', None) or live_session.DEFAULT_DETAIL)
                                      + (['start:WORLD=6', 'misc:CHECKSUM=2'] if full_start else []),
                            'check_all_level': 14 if full_start else None,
                            'cover': getattr(args, 'cover', None) or 'cover=0',
                            'callwin': staged_callwin(output),
                            'stride': getattr(args, 'stride', None),
                            'cursor': getattr(args, 'cursor', None),
                            'hover': getattr(args, 'hover', False),
                            'console_log': getattr(args, 'console_log', None),
                            'dumptime': getattr(args, 'dumptime', None),
                            'tracer_defs': getattr(args, 'tracer_defs', None),
                            'pace': getattr(args, 'pace', None),
                            'data_overrides': [[rel, str(path), hashlib.sha256(Path(path).read_bytes()).hexdigest()]
                                               for rel, path in getattr(args, 'data_overrides', None) or ()],
                            'rontrace.cmd': (output/'rontrace.cmd').read_text().splitlines()
                                            if (output/'rontrace.cmd').is_file() else None}
        staged = True
        if playback:
            (output / 'input.rcx').symlink_to(recording)
            report['recording'] = {'path': str(recording), 'sha256': sha(recording),
                                   'seed': args.recording_seed}
        set_map(args.profile, style)
        mute(args.profile)
        report['lobby'] = getattr(args, 'lobby', None) or []
        report['twin'] = str(args.twin) if getattr(args, 'twin', None) else None
        set_lobby(args.profile, report['lobby'])
        report['ai_tribe_requested'] = getattr(args, 'ai_tribe', None)
        set_ai_tribe(args.profile, report['ai_tribe_requested'])
        report['seat_tribes_requested'] = getattr(args, 'seat_tribes', None) or []
        set_seat_tribes(args.profile, report['seat_tribes_requested'])
        report['human_who_requested'] = getattr(args, 'human_who', None)
        set_human_who(args.profile, report['human_who_requested'])
        report['seats_requested'] = getattr(args, 'seats', None)
        report['bindkey'] = getattr(args, 'bindkeys', None) or []
        bind_keys(args.profile, args.install, report['bindkey'])
        rise = args.profile / 'rise.ini'
        rise.write_text(live_session.key(rise.read_text(), 'Seed (0 for random)', args.seed))
        # Item 3483: `AllowLogs_ToConsole` (Log::init@00a3baa0, default 1) sets
        # every log's flag 2, which mirrors each line through String::printf to
        # OutputDebugStringW — 95 % of a dumped frame under Wine (run1101j).
        report['console_log'] = getattr(args, 'console_log', None)
        if report['console_log'] is not None:
            text = rise.read_text()
            line = f'AllowLogs_ToConsole={report["console_log"]}'
            if re.search(r'^AllowLogs_ToConsole=', text, re.M):
                text = live_session.key(text, 'AllowLogs_ToConsole', report['console_log'])
            else:
                text = text.rstrip('\r\n') + ('\r\n' if '\r\n' in text else '\n') + line + '\n'
            rise.write_text(text)
        report['rise'] = set_rise(args.profile, getattr(args, 'rise', None) or [])
        report['rise2'] = set_rise2(args.profile, getattr(args, 'rise2', None) or [])
        # Loop 3488: the staged record carries both files' keys as written.
        report['staged']['rise'] = report['rise']
        report['staged']['rise2'] = report['rise2']
        if getattr(args, 'rise2_lines', None):
            report['rise2_lines'] = set_rise2_lines(args.profile, args.rise2_lines)
            report['staged']['rise2_lines'] = report['rise2_lines']
        if report['rise']['AutoSaveLoad']:
            saves_before = save_files(output)
        env = os.environ.copy()
        report['startup_probe'] = getattr(args, 'startup_probe', False)
        env['TRACER_DEFS'] = ('-DRON_AUTOSTART'
                              + (' -DRON_REPLAY' if playback else '')
                              + (' -DRON_STARTUP_PROBE' if report['startup_probe'] else '')
                              + ''.join(' -D' + d for d in getattr(args, 'tracer_defs', None) or []))
        report['staged']['build_defines'] = env['TRACER_DEFS']
        report['gamelog'] = gamelog.name
        report['defs_differ'] = getattr(args, 'defs_line', None)
        with (output / 'build.log').open('w') as log:
            if report['defs_differ']:
                print(report['defs_differ'], file=log, flush=True)
            subprocess.run(['zsh', str(ROOT/'tools/trace/build.sh'), str(output)],
                           env=env, stdout=log, stderr=subprocess.STDOUT, check=True, timeout=180)
        report['build_seconds'] = time.monotonic()-started
        report['sha256'] = {name: sha(output/name) for name in
                            ('riseofnations.exe','riseofnations_trace.exe','rontrace.dll','rontrace.cmd','rontrace.cfg')}
        report['launch_args'] = launch_args[:]
        report['wine_debug'] = os.environ.get('WINEDEBUG', '-all')
        launch = time.monotonic()
        # Wall-clock stamps (item 1568): two lanes' runs overlap or not, and
        # the receipt says which without a file's mtime.
        report['launched_at'] = wall()
        def start():
            return subprocess.Popen(['zsh','-c',LAUNCH,'unattended',str(ROOT/'tools/gamelog/winelaunch.sh'),
                                    str(output/'wine.log'),str(output/'riseofnations_trace.exe'),*launch_args],
                                   cwd=output, start_new_session=True)
        process = start()

        def settle(log):
            """Between tries (Loop 3741): the take's Wine output kept as
            `log`, and `wineserver -k` on the lane's prefix."""
            if (output/'wine.log').exists():
                (output/'wine.log').replace(output/log)
            prefix = lane_prefix()
            return wineserver_kill(prefix, run=run) if prefix else None

        def on_fault(verdict, fault, seconds, code):
            """The startup fault seen: tallied, its log kept, the server
            killed, and the relaunch recorded — or, past its budget, the
            take given up with the receipt naming it."""
            n = report['page_faults']['count'] = report['page_faults']['count'] + 1
            log = f'wine-fault-{n}.log'
            lane_log(lane_prefix() or '/nonexistent', 'page_fault', f'after={seconds:.1f}', f'take={n}',
                     f'out={output}')
            killed = settle(log)
            if verdict == 'give_up':
                report['page_fault_gave_up_after_seconds'] = seconds
                raise RuntimeError(f'Wine page fault before frame 0 {n} times (wow64cpu, docs/ORACLE.md '
                                   f'"What `7BF21139` actually is"); lane {report["page_faults"]["lane"]}\'s '
                                   f'prefix may want tools/gamelog/prefix.sh — see {log}')
            report.setdefault('relaunches', []).append(
                {'reason': 'page_fault', 'after_seconds': seconds, 'log': log, 'fault': fault,
                 'exit_code': code, 'wineserver_k': killed})
            report.setdefault('relaunched_on_page_fault_seconds', []).append(seconds)

        # A launch that has written no gamelog by `--stall-seconds` is
        # DXVK's device setup stalled before frame 0 (parked 762: run157 and
        # run223 each sat for the whole timeout with `wine.log` ending at
        # MoltenVK's VkInstance); it is killed and started once more.
        stall = getattr(args, 'stall_seconds', 0) or 0
        timeout = args.timeout
        deadline = launch + timeout
        end_seen = stood = grown = None
        while True:
            try:
                report['exit_code'] = process.wait(timeout=5)
                stalled = stalled_before_frame_zero(gamelog)
                # The startup fault first, on its own budget (Loop 3741).
                fault = page_fault_line(output/'wine.log') if stalled else None
                verdict = fault_verdict(report, fault, stalled)
                if verdict:
                    on_fault(verdict, fault, time.monotonic() - launch, report.pop('exit_code'))
                    launch = time.monotonic()
                    deadline = launch + timeout
                    report['launched_at'] = wall()
                    process = start()
                    continue
                # A take that died before frame 0 (no gamelog at all) is
                # taken once more (parked 1987), the first take's log kept.
                if exit_verdict(report, stalled) == 'retake':
                    now = time.monotonic()
                    report['retaken_after_exit_seconds'] = now - launch
                    report['first_take_exit_code'] = report.pop('exit_code')
                    killed = settle('wine-died.log')
                    report.setdefault('relaunches', []).append(
                        {'reason': 'exit_before_frame_zero', 'after_seconds': now - launch,
                         'log': 'wine-died.log', 'exit_code': report['first_take_exit_code'],
                         'wineserver_k': killed})
                    launch = time.monotonic()
                    deadline = launch + timeout
                    report['launched_at'] = wall()
                    process = start()
                    continue
                break
            except subprocess.TimeoutExpired:
                pass
            now = time.monotonic()
            # A fault that waits in `winedbg` writes nothing more: relaunched
            # now, not after the stall's wait (run1419, Loop 3741).
            stalled = stalled_before_frame_zero(gamelog)
            fault = page_fault_line(output/'wine.log') if stalled else None
            verdict = fault_verdict(report, fault, stalled)
            if verdict:
                os.killpg(process.pid, signal.SIGKILL)
                process.wait(timeout=10)
                on_fault(verdict, fault, now - launch, None)
                launch = time.monotonic()
                deadline = launch + timeout
                report['launched_at'] = wall()
                process = start()
                continue
            if 'pace' not in report:
                frames = trace_frames_so_far(output/'rontrace.log')
                said = pace_line(frames, now - launch, args.end_frame, timeout)
                if said:
                    raised = effective_timeout(getattr(args, 'timeout_defaulted', False), timeout,
                                               pace_estimate(frames, now - launch, args.end_frame))
                    if raised != timeout:
                        said = pace_line(frames, now - launch, args.end_frame, raised, raised_from=timeout)
                        report['timeout_raised_to'] = timeout = raised
                        deadline = launch + timeout
                    report['pace'] = said
                    print(said, flush=True)
            verdict = stall_verdict(report, now - launch, stall,
                                    stalled_before_frame_zero(gamelog))
            if verdict == 'relaunch':
                probe = read_stall_probe(stall_probe, output, 'stall-1', process.pid)
                os.killpg(process.pid, signal.SIGKILL)
                process.wait(timeout=10)
                report['relaunched_after_seconds'] = now - launch
                report.setdefault('relaunches', []).append(
                    {'reason': 'stall', 'after_seconds': now - launch, 'log': 'wine-stalled.log',
                     'wineserver_k': settle('wine-stalled.log'), 'display': read_display(display),
                     'stall_probe': probe})
                launch = time.monotonic()
                report['launched_at'] = wall()
                process = start()
                continue
            if verdict == 'give_up':
                probe = read_stall_probe(stall_probe, output, 'stall-2', process.pid)
                os.killpg(process.pid, signal.SIGKILL)
                process.wait(timeout=10)
                settle('wine-stalled-2.log')
                report['stalled_twice_after_seconds'] = now - launch
                # 2026-12-21: a sleeping display is the third cause on record.
                report['display_at_give_up'] = read_display(display)
                report['stall_probe_at_give_up'] = probe
                raise RuntimeError(f'stalled before frame 0 twice, {stall} s each; '
                                   f'{display_phrase(report["display_at_give_up"])}'
                                   f'{stall_probe_phrase(probe)}; '
                                   'a sleeping display, a permission prompt or a dead device '
                                   '— see wine-stalled-2.log')
            # A take that reached its end frame and did not exit is ended
            # by the runner after a grace (Loop 3938), the receipt naming it.
            end_seen, ended = end_frame_verdict(trace_frames_so_far(output/'rontrace.log'),
                                                args.end_frame, end_seen, now)
            if ended == 'end':
                os.killpg(process.pid, signal.SIGKILL)
                process.wait(timeout=10)
                report['exit_code'] = process.returncode
                report['ended_by_runner_after_seconds'] = now - launch
                report['ended_by_runner'] = (f'the trace reached --end-frame {args.end_frame} at '
                                             f'{end_seen - launch:.0f} s and the game had not exited '
                                             f'{END_FRAME_GRACE} s later; ended by the runner (Loop 3938)')
                print(report['ended_by_runner'], flush=True)
                break
            stood, hung = hang_verdict(trace_frames_so_far(output/'rontrace.log'), stood, now,
                                       getattr(args, 'hang_seconds', 0))
            if hung:
                raise RuntimeError(f'the game stood on frame {stood[0]} for {now - stood[1]:.0f} s; '
                                   'ended by the runner (--hang-seconds)')
            # A game at its end frame is the grace's above, not this one's.
            frame = trace_frames_so_far(output/'rontrace.log')
            grown, quiet = quiet_verdict(frame if end_seen is None else None, growth_sizes(output, gamelog),
                                         grown, now, getattr(args, 'trace_stall_seconds', 0))
            if quiet:
                report['stalled_at_frame'] = frame
                raise RuntimeError(f'STALLED: the trace has not grown for {now - grown[1]:.0f} s '
                                   f'(--trace-stall-seconds), last frame {frame}')
            if now >= deadline:
                raise subprocess.TimeoutExpired(LAUNCH, timeout)
        report['launch_to_exit_seconds'] = time.monotonic()-launch
        report['exited_at'] = wall()
        early = getattr(args, 'allow_early_end', False)
        report.update(receipt_file(output/'rontrace.log',args.end_frame,report['exit_code'],
                                   allow_early_end=early, playback=playback))
        report.update(verify_game(gamelog,style,args.end_frame,
                                  args.recording_seed if playback else args.seed,
                                  detail=getattr(args, 'detail', None) or live_session.DEFAULT_DETAIL,
                                  ai_tribe=report['ai_tribe_requested'],
                                  seat_tribes=report['seat_tribes_requested'],
                                  seats=report['seats_requested'],
                                  human_who=report['human_who_requested'],
                                  log_window=None if getattr(args, 'stride', None) else getattr(args, 'log_window', None),
                                  allow_early_end=early, lobby=report['lobby']))
        if playback and sha(recording) != report['recording']['sha256']:
            raise ValueError('recording changed during playback')
        report['map_verified'] = True
        report['seed_requested'] = args.seed
        report['success'] = True
    except BaseException as exc:
        # A timeout lands here too (parked 565): the receipt is still written
        # below, with the error and an explicit failure, so a wait keyed on
        # the receipt sees a verdict. A wait keys on this process's exit
        # regardless; the receipt is the record, not the signal.
        report['error'] = f'{type(exc).__name__}: {exc}'
        report['success'] = False
        raise
    finally:
        try:
            if process is not None and process.poll() is None:
                # Only our launch process group, never all Wine sessions.
                os.killpg(process.pid, signal.SIGTERM)
                try: process.wait(timeout=10)
                except subprocess.TimeoutExpired:
                    os.killpg(process.pid, signal.SIGKILL)
                    process.wait(timeout=10)
            if saves_before is not None:
                report['saves_removed'] = remove_new_saves(output, saves_before)
            if staged:
                if process is None:
                    require_closed()
                else:
                    waited = wait_closed()
                    if waited:
                        report['game_closed_after_seconds'] = waited
                if getattr(args, 'rise2_lines', None):
                    # Item 5422: the file as the game left it, its write-back
                    # of each value it read, before the restore.
                    shutil.copy2(args.profile / 'rise2.ini', output / 'rise2-after.ini')
                live_session.restore(output)
                report['restored_files'] = verify_restored(output,args.profile)
                report['settings_restored'] = True
        except BaseException as exc:
            report['success'] = False
            report['cleanup_error'] = f'{type(exc).__name__}: {exc}'
            raise
        finally:
            report['total_seconds'] = time.monotonic()-started
            if output.is_dir():
                (output/'receipt.json').write_text(json.dumps(report,indent=2)+'\n')
    return report


LANE = ROOT / 'tools/gamelog/winelaunch.sh'
LANES = ROOT / 'tools/gamelog/lanes.sh'
# The lane's prefix and every lane's (parked 1139, item 1567), set by
# `main` from `lanes.sh`: the closed-game check lets another lane's game be.
SCOPE = {}


def require_closed():
    live_session.require_closed(**SCOPE)


# How long a take's own game may take to go once its launch has exited.
CLOSE_GRACE = 30


def wait_closed(grace=None, sleep=time.sleep, clock=time.monotonic):
    """`require_closed` after a launch of this runner's: Wine's loader, which
    the launch waits on, can exit before the game's own process has gone
    (run2849: the take whole, the clean-up refused on its own game and the
    profile left staged). The lane's lock is still this runner's, so a game in
    its prefix is that one: asked again each half second for `CLOSE_GRACE`
    seconds, then the refusal stands. The seconds waited, 0 when none."""
    began = clock()
    while True:
        try:
            require_closed()
            return round(clock() - began, 1) if clock() - began > 0.5 else 0
        except RuntimeError:
            if clock() - began >= (CLOSE_GRACE if grace is None else grace):
                raise
            sleep(0.5)


def lane_paths(env=None):
    """A capture lane as `lanes.sh` reads it — `RON_CAPTURE_LANE` in `env`,
    1 when unset: the lane, its prefix (a hand-set `RON_WINEPREFIX` wins,
    as in `winelaunch.sh`), its install, its profile, its own directory,
    every lane's prefix and the cap."""
    out = subprocess.run(
        ['zsh', '-c', f'source {LANES} || exit $?; print -r -- $RON_CAPTURE_LANE; '
                      'print -r -- ${RON_WINEPREFIX:-$RON_LANE_PREFIX}; print -r -- $RON_LANE_INSTALL; '
                      'print -r -- $RON_LANE_PROFILE; print -r -- ${(j:\t:)RON_LANE_PREFIXES}; '
                      'print -r -- $RON_LANE_HOME; print -r -- $RON_LANES_MAX'],
        capture_output=True, text=True, env=env)
    if out.returncode:
        raise ValueError(out.stderr.strip() or f'lanes.sh refused (rc {out.returncode})')
    lane, prefix, install, profile, prefixes, home, cap = out.stdout.rstrip('\n').split('\n')
    return {'lane': lane, 'prefix': prefix, 'install': Path(install), 'profile': Path(profile),
            'prefixes': prefixes.split('\t'), 'home': Path(home), 'max': int(cap)}


def lane_env(n=None):
    """The environment a lane's shell runs in: the pool's mark on every
    take this runner makes (item 1569), and lane `n` when given."""
    env = dict(os.environ, RON_LANE_POOL='1')
    env.setdefault('RON_LANE_HOLDER', 'unattended_capture')
    if n is not None:
        env['RON_CAPTURE_LANE'] = str(n)
    return env


def lane(verb, env=None):
    """The launch line's lane lock, spoken to: `ron_lane_take <pid>`,
    `ron_lane_release <pid>`, `ron_lane_state`."""
    return subprocess.run(['zsh', '-c', f'source {LANE}; {verb}'], capture_output=True, text=True,
                          env=env if env is not None else lane_env())


# The lane this runner holds, for its receipt and its lane log.
HELD = {}


def lane_log(prefix, verb, *rest):
    """A line in the lane's `.lane.log`, the format `_ron_lane_log` writes:
    epoch, instant, verb, lane, pid, the rest (item 1569)."""
    try:
        with (Path(prefix)/'.lane.log').open('a') as f:
            f.write(' '.join([str(int(time.time())), wall(), verb, str(HELD.get('lane', 0)),
                              str(os.getpid()), *map(str, rest)]) + '\n')
    except OSError:
        pass


def admitted(paths):
    """Lane 1 is the reference; any other is in the pool once its
    `admitted` file names the run that reproduced run676's trace."""
    return paths['lane'] == '1' or (paths['home']/'admitted').is_file()


def build_lane(n):
    """Grow the pool: `lane.sh N` builds lane N and runs its admission."""
    done = subprocess.run(['zsh', str(ROOT/'tools/gamelog/lane.sh'), str(n)],
                          capture_output=True, text=True, env=dict(os.environ))
    print(done.stdout + done.stderr, flush=True)
    return done.returncode == 0


# **A take waits on the host's load** (the pass of 2026-12-23, second). At a
# one-minute load of 87 to 123 run2920 and run2921 stalled before frame 0,
# each sampled alive and not blocked; the same two takes ran whole at 28, and
# seven others ran beside a gate at 27 to 50. The line stands between the two.
LOAD_LINE = 60
LOAD_POLL = 60
LOAD_WAIT = 20 * 60


def host_load():
    """The one-minute load (`sysctl -n vm.loadavg`'s first)."""
    return os.getloadavg()[0]


def wait_for_load(load=None, sleep=time.sleep, say=None):
    """Return once the host's load is at `LOAD_LINE` or under, a line each
    `LOAD_POLL` seconds it is not, or after `LOAD_WAIT` seconds whatever it
    is: `(the load, the seconds waited)`. Asked before the lane is taken, so a
    take that waits holds none."""
    load = load or host_load
    say = say or (lambda line: print(line, flush=True))
    waited = 0
    while (now := load()) > LOAD_LINE and waited < LOAD_WAIT:
        say(f'load: {now:.1f} against {LOAD_LINE}; waiting ({waited // 60} of {LOAD_WAIT // 60} minutes)')
        sleep(LOAD_POLL)
        waited += LOAD_POLL
    if now > LOAD_LINE:
        say(f'load: {now:.1f} against {LOAD_LINE} after {waited // 60} minutes; launching anyway')
    elif waited:
        say(f'load: {now:.1f}; launching')
    return now, waited


def settle_host():
    """The load waited on, and the console asked again when it was. No game
    window opens while a person is at the machine (DECISIONS 174 §1): a caller
    that asks `away.sh` hands its threshold on as `RON_AWAY_SECONDS`, and a
    wait puts up to `LOAD_WAIT` seconds after its answer. Anything but idle
    refuses, no reading too, as `pass_takes.sh` does. Without the variable
    nothing is asked: a person's own run is launched from the console."""
    _, waited = wait_for_load()
    need = os.environ.get('RON_AWAY_SECONDS')
    if not waited or not need:
        return
    asked = subprocess.run(['zsh', str(ROOT/'tools/gamelog/away.sh'), need], capture_output=True, text=True)
    if asked.returncode:
        # `waitrun.sh` reads this line as the capture's verdict at once.
        print(f'=== capture failed: not launched: the console was touched {asked.stdout.strip() or "?"} s ago, under '
              f'{need}, after a load wait of {waited} s (DECISIONS 174 §1)', flush=True)
        raise SystemExit(1)


@contextmanager
def pool_lane(wait_seconds=3600, poll=5, build=build_lane, reference_only=False):
    """The first free lane of the pool, held as `capture_lane` holds one
    (item 1569; parked 1139). No caller names a lane.

    `reference_only` keeps the take to lane 1 (the pass of 2026-12-01,
    DECISIONS 168 §6; parked 4903a): a take with no recording starts its
    game from the lane's own profile, and lane 2's started another one on
    the same staged line (difficulty 5 for 0, the Enlightenment for the
    Ancient age on 3294; run1893 and run1900 against run1899 and run1913).
    A recording carries its own lobby. Which file the runner leaves
    unstaged is not read; until it is, such a take waits for lane 1.

    Under one pool `flock` — so two runners never choose one lane — each
    admitted lane is tried in order: its profile's `flock`, then its lane
    lock taken for this pid with the pool's mark. None free and fewer than
    `RON_LANES_MAX` built: the next is built and admitted (`lane.sh N`),
    still under the pool lock, and tried. At the cap: wait, released, and
    try again every `poll` seconds — the free/stale semantics of the lock
    — for up to `wait_seconds`, the wait written to lane 1's log.
    """
    pid = os.getpid()
    first = lane_paths(lane_env(1))
    pool_lock = Path(first['prefix']).parent/'.ron-capture-pool.lock'
    started = time.monotonic()
    held = None
    tried = set()
    while held is None:
        with pool_lock.open('a') as pool:
            fcntl.flock(pool, fcntl.LOCK_EX)
            grow = None
            for n in ((1,) if reference_only else range(1, first['max'] + 1)):
                paths = lane_paths(lane_env(n))
                if not paths['profile'].is_dir() or not admitted(paths):
                    if grow is None and n not in tried and not (paths['home']/'admission-failed').exists():
                        grow = n
                    continue
                handle = (paths['profile']/'.attrition-capture.lock').open('a')
                try:
                    fcntl.flock(handle, fcntl.LOCK_EX | fcntl.LOCK_NB)
                except BlockingIOError:
                    handle.close()
                    continue
                if lane(f'ron_lane_take {pid}', lane_env(n)).returncode:
                    handle.close()
                    continue
                held = (paths, handle)
                break
            if held is None and grow is not None:
                # Once a runner: a build that fails without its marker is
                # not retried in a loop.
                tried.add(grow)
                build(grow)
                continue
        if held is None:
            waited = time.monotonic() - started
            if waited >= wait_seconds:
                raise BlockingIOError(
                    (f'lane 1 is held, a take with no recording plays on no other (parked 4903a), '
                     if reference_only else f'every lane of the pool is held ({first["max"]}, RON_LANES_MAX) ')
                    + f'and none freed in {wait_seconds} s')
            time.sleep(poll)
    paths, handle = held
    waited = time.monotonic() - started
    if waited >= poll:
        lane_log(first['prefix'], 'waited', f'{waited:.0f}')
    try:
        with handle:
            yield paths
    finally:
        lane(f'ron_lane_release {pid}', lane_env(int(paths['lane'])))


@contextmanager
def capture_lane(profile, wait_seconds=0, poll=5):
    """This runner's lane, held from before its first write to after its
    restore (parked 974, 1234).

    **A pinned lane waits when it is asked to** (the pass of 2026-12-01,
    third; item 4961's loop note): `RON_CAPTURE_LANE=1` with
    `RON_LANE_WAIT=3600` refused at once at the `flock` below while
    run1946's runner held lane 1, where the pool's path would have waited
    (`pool_lane`), and the lane waited by hand on `ron_lane_state`. With
    `wait_seconds` the take is tried every `poll` seconds until it is
    given or the time is up; with none it refuses at once, as a test's pin
    always has.

    Two locks were two answers: the profile's `flock` here, held for the
    runner's whole life, and the launch line's `.lane.lock`, which `ron_wine`
    wrote with the game's pid alone — so the moment run467's game exited the
    lane read `stale` while this process's `finally` was still restoring the
    profile, and item 1221's long trace launched into the restore. The lane
    is taken for this process's pid first, so it is held while the runner
    lives; the launches carry the pid in `RON_LANE_TAKEN` and go; and the
    lane is released at the end, so a waiter reads `free` and not `stale`.
    The `flock` stays as the cheap same-host check it always was.
    """
    # Keep the inode: unlinking a lock file allows concurrent owners.
    with (profile/'.attrition-capture.lock').open('a') as lock:
        pid = os.getpid()
        started = time.monotonic()
        while True:
            try:
                fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
            except BlockingIOError as exc:
                refusal = exc
            else:
                took = lane(f'ron_lane_take {pid}')
                if not took.returncode:
                    break
                fcntl.flock(lock, fcntl.LOCK_UN)
                refusal = BlockingIOError(took.stderr.strip() or f'the lane refused the take (rc {took.returncode})')
            if time.monotonic() - started >= wait_seconds:
                raise refusal
            time.sleep(poll)
        os.environ['RON_LANE_TAKEN'] = str(pid)
        try:
            yield
        finally:
            os.environ.pop('RON_LANE_TAKEN', None)
            lane(f'ron_lane_release {pid}')


@contextmanager
def holding(paths):
    """What a held lane sets for the capture: its launches' environment
    (the lane, the taken pid, the pool's mark), the closed-game check's
    scope, and the receipt's and the lane log's lane."""
    saved = {k: os.environ.get(k) for k in ('RON_CAPTURE_LANE', 'RON_LANE_TAKEN', 'RON_LANE_POOL')}
    os.environ.update(RON_CAPTURE_LANE=paths['lane'], RON_LANE_TAKEN=str(os.getpid()), RON_LANE_POOL='1')
    os.environ.setdefault('RON_LANE_HOLDER', 'unattended_capture')
    SCOPE.update(prefix=paths['prefix'], prefixes=paths['prefixes'])
    HELD.update(lane=int(paths['lane']), prefix=paths['prefix'])
    try:
        yield
    finally:
        for k, v in saved.items():
            if v is None:
                os.environ.pop(k, None)
            else:
                os.environ[k] = v


def capture_all(args):
    """Every map into its own directory under `args.output`, and the receipt.

    A refusal before anything was written leaves no directory (parked 1108,
    the nineteenth pass): item 1099's window past `!quit` + 1 was refused
    after the output directory was made, and the relaunch with the window
    put right was refused by the directory. `rmdir` takes only what is empty,
    so a failed capture's receipt keeps everything above it.
    """
    args.output.mkdir(parents=True,exist_ok=False)
    reports=[]
    try:
        for style in args.maps:
            reports.append(capture(args,args.output/f'map-{style}',style))
            if HELD:
                # The rate a pass reads (item 1569): frames over the wall
                # seconds from launch to exit, per capture, per lane.
                r=reports[-1]
                lane_log(HELD['prefix'],'capture',f"frames={r.get('frames',0)}",
                         f"launched={r.get('launched_at','-')}",f"exited={r.get('exited_at','-')}",
                         f"success={str(r.get('success')).lower()}",f"out={args.output/f'map-{style}'}")
            print(json.dumps(reports[-1]),flush=True)
    except BaseException:
        for made in [*sorted(args.output.glob('map-*')),args.output]:
            try: made.rmdir()
            except OSError: pass
        raise
    file_sums(args.output)
    file_packets(args.output)
    (args.output/'receipt.json').write_text(json.dumps(reports,indent=2)+'\n')


def file_sums(output, out=None):
    """Each take's sums file, written at filing (item 5033; DECISIONS 173 §5):
    `<log>.sums` beside every `map-*/rontrace.log`, read back before it is
    renamed into place (`tools/trace/sums.py`). A held-out row's pin reads
    it once the log is frozen. A take whose sums cannot be written is said
    and still filed: the log is every byte."""
    import sys
    trace_tools = str(Path(__file__).resolve().parents[1] / 'trace')
    if trace_tools not in sys.path:
        sys.path.append(trace_tools)
    import sums
    for log in sorted(Path(output).glob('map-*/rontrace.log')):
        try:
            made = sums.write(log)
        except (SystemExit, OSError) as e:
            print(f'{log}: no sums file: {e}', file=out or sys.stdout, flush=True)
        else:
            print(f'{made}: {made.stat().st_size} bytes', file=out or sys.stdout, flush=True)


def file_packets(output):
    """A take's packets, read-only from its filing (the pass of 2026-12-29;
    `archive_compress.protect`): a rig wrote its table over one that had no copy."""
    import sys
    tools = str(Path(__file__).resolve().parents[1])
    if tools not in sys.path:
        sys.path.append(tools)
    import archive_compress
    for path in archive_compress.protect([output]):
        print(f'{path}: read-only', flush=True)


def interrupted(signum, frame):
    raise InterruptedError(f'capture interrupted by signal {signum}')


def parser():
    ap=argparse.ArgumentParser(description=__doc__)
    ap.add_argument('install',type=Path,help="the install, or `-` for the pool's (item 1569)")
    ap.add_argument('output',type=Path)
    ap.add_argument('profile',type=Path,help="the profile, or `-` for the pool's")
    ap.add_argument('--lane-wait',type=int,default=3600,
                    help='seconds the pool waits for a lane at its cap before refusing')
    ap.add_argument('--end-frame',type=int,default=36)
    ap.add_argument('--allow-early-end',action='store_true',
                    help='a game that ends itself before --end-frame is a success, with `ended_early` '
                         'and `last_frame` in the receipt (a coverage long; parked 1551, 1529)')
    ap.add_argument('--recording', type=Path, help='play an RCX using its own seed and map; --seed still sets the ini for comparison')
    ap.add_argument('--seed',type=int,default=12345)
    ap.add_argument('--timeout',type=int,default=None,
                    help=f'seconds a take may run; the default {DEFAULT_TIMEOUT} extends itself to the '
                         'pace line\'s estimate x 1.25 + 60 s, an explicit one never does (Loop 3401b)')
    ap.add_argument('--stall-seconds',type=int,default=300,
                    help='relaunch once when no gamelog has appeared by then, and give up when the '
                         'relaunch stalls too (0 disables; parked 762, 1469)')
    ap.add_argument('--hang-seconds',type=int,default=0,
                    help='give up when the game stands on one frame this long; 0, the default, never does '
                         '(item 5502: a playback that waits on a package it cannot take)')
    ap.add_argument('--trace-stall-seconds',type=int,default=TRACE_STALL,
                    help=f'end a take past frame 0 whose trace, ranges and gamelog have not grown for this long, '
                         f'STALLED and unfiled; default {TRACE_STALL}, 0 never does (run2971, 2026-12-25)')
    ap.add_argument('--startup-probe',action='store_true',help='observe WinMain Media Foundation calls')
    ap.add_argument('--map',type=int,action='append',dest='maps',metavar='STYLE',
                    help='map style, repeatable; default 14 then 18')
    ap.add_argument('--log-window',type=int,nargs=2,metavar=('START','END'))
    ap.add_argument('--detail',action='append',metavar='SECTION:CAT[=N],...')
    ap.add_argument('--cover')
    ap.add_argument('--cursor', metavar='X,Y|none', type=cursor_arg, default=DEFAULT_CURSOR,
                    help='pin the resting cursor at a client point (rontrace.cfg cursor=X,Y; Loop 3432); '
                         f'default {DEFAULT_CURSOR}, `none` leaves it unpinned (item 3497)')
    ap.add_argument('--hover', action='store_true',
                    help='re-send a click line\'s pinned hover at describe_mouseover (rontrace.cfg hover=1; item 3494)')
    ap.add_argument('--console-log', type=int, choices=(0, 1), dest='console_log',
                    default=DEFAULT_CONSOLE_LOG,
                    help="rise.ini AllowLogs_ToConsole: 0 stops every log line's OutputDebugStringW "
                         "mirror (item 3483), the default since item 3497; 1 restores it (the engine's default)")
    ap.add_argument('--rise', action='append', metavar='KEY=N',
                    help='a rise.ini key, repeatable; every take writes each key its default '
                         f'unless given ({", ".join(f"{k}={v}" for k, v in RISE_DEFAULTS.items())}; item 3492)')
    ap.add_argument('--rise2', action='append', metavar='KEY=N',
                    help='a rise2.ini key, repeatable; every take writes each key its default '
                         f'unless given ({", ".join(f"{k}={v}" for k, v in RISE2_DEFAULTS.items())}; Loop 3488)')
    ap.add_argument('--rise2-lines', dest='rise2_lines', metavar='FILE',
                    help='lines written verbatim in place of the profile rise2.ini lines of the same key, '
                         f'one of {", ".join(RISE2_LINE_KEYS)}; the file as the game left it is kept '
                         'as rise2-after.ini (item 5422)')
    ap.add_argument('--dumptime', metavar='N[,MASK]',
                    help='the dump clock: rontrace.cfg dumptime=N, dumpsites=MASK (tools/trace/dumptime.h; item 3483)')
    ap.add_argument('--stride', type=int, metavar='N',
                    help='dump one block in N of --log-window, a long gap at a fraction of its cost '
                         '(the tracer rewrites the engine window each frame; Loop 3085)')
    ap.add_argument('--callwin', type=int, nargs=2, metavar=('LO', 'HI'),
                    help='sim-frames the call proxies log over; default 0-END')
    ap.add_argument('--tracer-def', action='append', dest='tracer_defs', metavar='NAME',
                    help='extra tracer.c define, repeatable (e.g. RON_TARGET_PROBE)')
    ap.add_argument('--defs-strict', action='store_true',
                    help="refuse a recording's launch that lacks a define its newest filed take carried; without it "
                         'the runner prints a DEFS DIFFER line and goes on')
    ap.add_argument('--defs-differ', action='store_true', help='accepted, and changes nothing: going on is the default')
    ap.add_argument('--pace', choices=('fast', 'real'),
                    help='a recording\'s playback speed: fast is the original\'s Very Fast with the scene hidden '
                         'and the call window closed; default: fast for a recording\'s state take (RON_CHECKSUMS '
                         'and its own defines alone), real otherwise (DECISIONS 189 §1)')
    ap.add_argument('--data-override', action='append', dest='data_overrides', metavar='REL=FILE',
                    type=data_override_arg,
                    help='item 4272: this take reads FILE where the install has REL (e.g. '
                         'Data/tilesets.xml=~/ron-data/.../tilesets.xml); the install is never written')
    ap.add_argument('--cmd-file',type=Path)
    ap.add_argument('--cmd-without',type=int,action='append',metavar='FRAME',
                    help='drop the staged lines at this frame: a chapter\'s control in one flag '
                         '(Loop 2542); repeatable; a frame with no staged line is refused')
    ap.add_argument('--ffwd-minute',type=int)
    ap.add_argument('--no-ffwd', action='store_true',
                    help='no `!ffwd` at frame 37: the game draws throughout, which a click line '
                         'that picks under the cursor needs (item 3437)')
    ap.add_argument('--dump-all-start', action='store_true',
                    help='full initial dump and WORLD=6, bounded to log window 0 2')
    ap.add_argument('--ai-tribe', type=int, choices=range(24),
                    help='explicit nation for computer slot 1; receipt requires human Nubians in slot 0')
    ap.add_argument('--seat-tribe', action='append', dest='seat_tribes', metavar='SLOT=TRIBE',
                    type=lambda v: tuple(int(x) for x in v.split('=')),
                    help='explicit nation for computer slot SLOT (1..7), repeatable; read back from '
                         'the receipt\'s PLAYER records (item 3774)')
    ap.add_argument('--human-who', type=int, choices=range(8), metavar='WHO',
                    help="seat the human at WHO: the profile's LAST_WHO0, swapped with LAST_WHO<WHO>; the "
                         "computers take the solo counter's seats and --seat-tribe's read-back follows them "
                         "(item 4299)")
    ap.add_argument('--twin', type=Path, metavar='DIR',
                    help="a sibling take's output directory: pins every computer seat from its receipt's PLAYER "
                         "read-back (--ai-tribe for a two-seat lobby, --seat-tribe each for more), PLAYERS as the "
                         "seat count, and the four golden-start lobby fields from its gamelog's GAMEINFO, each "
                         "unless given; the take reads its seat count back (Loop 3928, item 3976)")
    ap.add_argument('--profile', action='append', dest='lobby', metavar='KEY=N',
                    help="a lobby field in the profile's <SOLO>/<MULTI> blocks, repeatable "
                         "(the queue lane's `profile:` key; e.g. DIFFICULTY=5)")
    ap.add_argument('--bindkey', action='append', dest='bindkeys', metavar='ACTION=VK',
                    help="bind a keymap action to a virtual-key code in the lane's staged profile, "
                         "repeatable (bindkey.py's element; restored with the profile; item 3442)")
    return ap


def main():
    ap=parser()
    args=ap.parse_args()
    if any(not re.fullmatch(r'[A-Z_0-9]+=-?\d+', p) for p in args.lobby or []):
        ap.error('--profile takes KEY=N')
    if args.twin is not None:
        # Loop 3928: the sibling's read-back, before anything is staged.
        try:
            apply_twin(args)
        except ValueError as exc:
            ap.error(str(exc))
    if any(not re.fullmatch(r'[A-Za-z_0-9]+=\d+', p) or p.split('=')[0] not in RISE_DEFAULTS
           for p in args.rise or []):
        ap.error(f'--rise takes KEY=N, KEY one of {", ".join(RISE_DEFAULTS)}')
    if any(not re.fullmatch(r'[A-Za-z_0-9]+=\d+', p) or p.split('=')[0] not in RISE2_DEFAULTS
           for p in args.rise2 or []):
        ap.error(f'--rise2 takes KEY=N, KEY one of {", ".join(RISE2_DEFAULTS)}')
    if any(not re.fullmatch(r'[A-Za-z_0-9]+=\d+', p) for p in args.bindkeys or []):
        ap.error('--bindkey takes ACTION=VK')
    if args.human_who is not None and (args.ai_tribe is not None or args.recording is not None or args.twin):
        ap.error('--human-who reseats the lobby: --ai-tribe reads the human back at who 0, and a recording '
                 'or a twin owns its seats (item 4299)')
    if args.recording is not None:
        args.recording = args.recording.resolve(strict=True)
        args.recording_seed, recording_map = recording_identity(args.recording)
        if args.maps or args.lobby or args.ai_tribe is not None or args.seat_tribes or args.cmd_without:
            ap.error('--recording owns the lobby; omit --map, --profile, --ai-tribe, --seat-tribe, --cmd-file and --cmd-without')
        why = refused_playback_cmd_file(args.cmd_file)
        if why:
            ap.error(why)
        args.maps = [recording_map]
    try:
        args.pace, args.tracer_defs, args.callwin = paced(args.pace, args.recording, args.tracer_defs, args.callwin)
    except ValueError as exc:
        ap.error(str(exc))
    args.defs_line = None
    if args.recording is not None:
        args.defs_line = defs_differ_line(args.recording, args.tracer_defs,
                                          os.environ.get('RON_GOLDEN') or Path.home()/'ron-golden')
        if args.defs_line and args.defs_strict:
            # `waitrun.sh` reads this line as the capture's verdict at once.
            print(f'=== capture failed: not launched: {args.defs_line}', flush=True)
            raise SystemExit(1)
        if args.defs_line:
            print(args.defs_line, flush=True)
    args.maps=tuple(args.maps or (14,18))
    settle_timeout(args)
    signal.signal(signal.SIGTERM, interrupted)
    pinned=os.environ.get('RON_CAPTURE_LANE')
    pool=str(args.install)=='-' and str(args.profile)=='-'
    if (str(args.install)=='-')!=(str(args.profile)=='-'):
        ap.error("`-` is the pool's install and profile together, never one of them")
    if pool and pinned:
        # A pinned lane is the pool's lane N (a test, an admission run).
        try:
            paths=lane_paths(lane_env(pinned))
        except ValueError as exc:
            ap.error(str(exc))
        args.install,args.profile=paths['install'],paths['profile']
        pool=False
    if pool:
        args.install=args.profile=Path('/nonexistent-pool-lane')
    args.install,args.profile,args.output=(p.resolve() for p in (args.install,args.profile,args.output))
    if not 36<=args.end_frame<=MAX_END_FRAME or args.timeout<=0 or not 1<=args.seed<=0x7fffffff:
        ap.error('invalid frame, timeout, or seed bound')
    if args.output.is_relative_to(args.install) or args.output.is_relative_to(args.profile):
        ap.error('output must be outside install and profile')
    if args.cmd_file is not None:
        args.cmd_file=args.cmd_file.resolve()
        if not args.cmd_file.is_file():
            ap.error(f'no such command file: {args.cmd_file}')
        # A staged line the capture would refuse is refused here, in one
        # line (parked 1987): 1988 lost a take to a traceback on an
        # `--end-frame` below a staged `@` line's frame.
        try:
            live_session.parse_commands(args.cmd_file, args.end_frame, tuple(args.cmd_without or ()))
        except ValueError as exc:
            ap.error(f'{exc} — raise --end-frame past every staged line, or drop the line')
    why = (refused_detail(args.detail) or refused_tracer_defs(getattr(args, 'tracer_defs', None))
           or refused_ranges_disk(getattr(args, 'tracer_defs', None), getattr(args, 'end_frame', None), free_gb())
           or refused_window(getattr(args, 'log_window', None), args.detail)
           or refused_full_start(getattr(args, 'dump_all_start', False), getattr(args, 'log_window', None)))
    if why:
        ap.error(why)
    # **The pool** (parked 1139; items 1568, 1569): `-` for the install and
    # the profile takes the first free lane, and the lane chooses both. A
    # lane named by `RON_CAPTURE_LANE` runs only on its own install and
    # profile — a lane-2 game staged into lane 1's profile would write
    # under a running lane-1 game — and the closed-game check is scoped to
    # the lane's prefix either way.
    if pool:
        # Loop 3334: refused before a lane is taken or a profile staged.
        if (why := refused_launch_context(launchd_manager())):
            ap.error(why)
        settle_host()
        with pool_lane(args.lane_wait, reference_only=args.recording is None) as paths, holding(paths):
            args.install,args.profile=paths['install'].resolve(),paths['profile'].resolve()
            print(f"lane: {paths['lane']} ({paths['prefix']}), from the pool",flush=True)
            require_closed()
            capture_all(args)
        return
    try:
        paths=lane_paths(lane_env(pinned))
    except ValueError as exc:
        ap.error(str(exc))
    if pinned:
        for name in ('install','profile'):
            if getattr(args,name)!=paths[name].resolve():
                ap.error(f'capture lane {paths["lane"]} runs on its own {name}, {paths[name]}; '
                         f'got {getattr(args,name)}')
    # Cooperative lock: protects runners using this tool, not arbitrary GUI use.
    # A pinned lane waits only when the caller asks (`RON_LANE_WAIT`), never by the pool's default.
    settle_host()
    with holding(paths), capture_lane(args.profile, int(os.environ.get('RON_LANE_WAIT') or 0)):
        require_closed()
        # Loop 3334: the pinned lane's checks above answer first; the launch is refused before staging.
        if (why := refused_launch_context(launchd_manager())):
            ap.error(why)
        capture_all(args)


if __name__=='__main__': main()
