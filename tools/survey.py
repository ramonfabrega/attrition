#!/usr/bin/env python3
"""survey.py — a wide sample of games, taken, scored and clustered outside the gate.

    python3 tools/survey.py plan --n 240 [--seed 1223] [--coverage <lister log>]
    python3 tools/survey.py draft            # the client's idle drafts, one a planned game
    python3 tools/survey.py mint             # survey_mint's opt-in test over the drafts
    python3 tools/survey.py worker <name>    # take, one game after another, on the pool's lanes
    python3 tools/survey.py scorer           # score each finished take, append to survey.tsv
    python3 tools/survey.py window <id>      # a ranges window at a parted game's first parting
    python3 tools/survey.py report           # the tables, from survey.tsv
    python3 tools/survey.py rescore --out <dir> [--jobs 6] [--audit-n 292] [--report]
                                             # every scored game again, with this tree's build

The night survey of 2026-12-18 (`docs/audit/2026-12-19-survey.md`). **An
instrument, never a battery**: nothing here is declared, pinned or read by a
test of the suite, and no score line moves. Everything lives under
`$RON_SURVEY` (`~/ron-survey/1223`), outside both archives: `plan.tsv`,
`drafts/`, `recordings/` (the mints), `takes/<id>/`, `ranges/<id>/`,
`logs/`, and `survey.tsv`, one row a scored game, appended as each is scored.

**The plan spreads, least-covered values first.** Each game's core settings
(map, size, seats, difficulty, start age, resources, reveal, the teams) take
the value with the fewest games so far, counting the declared batteries'
games (`--coverage`: the lister of item 5362 prints them) and the plan's own,
ties broken by the seed; the batteries' count orders only the first round.
Half the games, spread like a setting, also spread every other rule setting
the page offers (`WIDE`); the rest keep the base page's. Half, spread the
same way, ask the recipe for a building and fighting human (the thirty-third's: `diff/survey_mint.rs`); a refusal is minted idle
and kept as the row's word. The base page is a captured lobby with two seats
of its own; the seats added are computers of nations chosen the same way.

**A take** is `tools/battery_takes.sh`'s line, the output the survey's:
24,000 frames, `--allow-early-end`, `RON_CHECKSUMS` and
`RON_IGNORE_BROKEN_REPLAY`; `tools/gamelog/away.sh` before every launch; the
disk's floor 105 GB. A take whose waiter refuses is moved aside and retaken
once. **A score** is the integration tree's `score_recording`, through
`tools/check.sh probe`; a whole game's trace is deleted after its row is
written, a parted game's kept and compressed.
"""
import argparse
import fcntl
import json
import os
from pathlib import Path
import random
import re
import shutil
import subprocess
import sys
import tempfile
import time

ROOT = Path(__file__).resolve().parent.parent
HOME = Path.home()
SURVEY = Path(os.environ.get('RON_SURVEY', HOME / 'ron-survey/1223'))
INSTALL = Path(os.environ.get('RON_INSTALL', HOME / 'code/fun/attrition/game'))
INTEGRATION = Path(os.environ.get('RON_SURVEY_BUILD', HOME / 'code/fun/attrition/.claude/worktrees/replan-pdb'))
CLIENT = INTEGRATION / 'target/release/client'
END = 24000
FLOOR_GB = int(os.environ.get('RON_SURVEY_FLOOR_GB', '105'))
STOP_AT = os.environ.get('RON_SURVEY_STOP_AT', '2026-12-19T05:30')
PATH = f"{HOME}/.cargo/bin:/opt/homebrew/bin:{HOME}/.local/bin:{HOME}/.bun/bin:" + os.environ.get('PATH', '')

# `lobby::SETTINGS`, in order: the index is what the page's `--set` names.
SETTINGS = ("TEAM_STYLE MAP_STYLE MAP_SIZE PLAYERS MAX_OBSERVERS GAME_SPEED GAME_RULES DIFFICULTY "
            "STARTING_TOWN STARTING_RESOURCES STARTING_RESOURCES2 TECH_COST REVEAL_MAP POP_LIMIT "
            "RUSH_RULES CANNON_TIMES STARTING_TECHNOLOGY STARTING_TECHNOLOGY2 ENDING_TECHNOLOGY "
            "ELIMINATION VICTORY WONDERWIN SCORE_GOAL POPWIN TIME_LIMIT CHAIRS ECONWIN").split()
# The `rules.xml` category of each, `lobby::CATEGORY`.
CATEGORY = dict(zip(SETTINGS, (
    "gamestyles mapstyles mapsizes numberofplayers maxobservers gamespeeds gamerules difficulties "
    "startingtowns startingresources defenderresources techcosts revealmaps poplimits rushrules "
    "cannontimes startingtechs defendertechs endingtechs eliminations victories wonderwins scores "
    "popwins timelimits chairs econwins").split()))
CORE = ('MAP_STYLE', 'MAP_SIZE', 'DIFFICULTY', 'STARTING_TECHNOLOGY', 'STARTING_RESOURCES', 'REVEAL_MAP')
# `GAME_RULES` first: it is a preset, and the page's later sets stand after it.
WIDE = ('GAME_RULES', 'TEAM_STYLE', 'GAME_SPEED', 'STARTING_TOWN', 'STARTING_RESOURCES2', 'TECH_COST',
        'POP_LIMIT', 'RUSH_RULES', 'CANNON_TIMES', 'STARTING_TECHNOLOGY2', 'ENDING_TECHNOLOGY',
        'ELIMINATION', 'VICTORY', 'WONDERWIN', 'SCORE_GOAL', 'POPWIN', 'TIME_LIMIT', 'CHAIRS', 'ECONWIN')
NATIONS = 24
SEATS = range(2, 9)
TEAMS = ('pairs', 'halves', 'each')
# The base pages: the start sweep's captured lobbies with two seats of their
# own (item 5362's lister; row 109's holds three and is left out).
BASES = (
    'gamelog-run10-world6-long.txt', 'gamelog-run1002-greatsahara-indian-diff3-start.txt',
    'gamelog-run1008-greatlakes-spanish-diff4-start.txt', 'gamelog-run1012-greatlakes-dutch-diff4-start.txt',
    'gamelog-run1150-greatsahara-american-modern-start.txt', 'gamelog-run1180-eastindies-persian-medieval-start.txt',
    'gamelog-run1201-greatsahara-chinese-medieval-start.txt', 'gamelog-run1207-greatsahara-japanese-gunpowder-start.txt',
    'gamelog-run1229-eastindies-egyptian-classical-start.txt', 'gamelog-run1243-greatsahara-german-ancient-start.txt',
    'gamelog-run1251-eastindies-japanese-ancient-start.txt', 'gamelog-run1261-greatsahara-french-classical-start.txt',
    'gamelog-run1282-eastindies-chinese-gunpowder-start.txt', 'gamelog-run1288-greatsahara-lakota-gunpowder-start.txt',
    'gamelog-run1307-greatsahara-aztec-medieval-start.txt', 'gamelog-run1313-eastindies-american-enlightenment-start.txt',
    'gamelog-run1317-greatlakes-persian-classical-start.txt', 'gamelog-run1337-greatsahara-american-industrial-start.txt',
    'gamelog-run1347-greatlakes-greek-enlightenment-start.txt', 'gamelog-run1365-eastindies-japanese-enlightenment-start.txt',
    'gamelog-run1369-eastindies-persian-gunpowder-start.txt', 'gamelog-run1375-greatlakes-british-medieval-start.txt',
    'gamelog-run1379-eastindies-greek-medieval-start.txt', 'gamelog-run1398-greatlakes-egyptian-information-start.txt',
    'gamelog-run1408-greatlakes-american-information-start.txt', 'gamelog-run1428-greatlakes-aztec-modern-start.txt',
    'gamelog-run1432-greatlakes-british-modern-start.txt', 'gamelog-run1447-greatsahara-french-information-start.txt',
    'gamelog-run381-greatsahara-start.txt', 'gamelog-run468-greatsahara-toughest-start.txt',
    'gamelog-run643-eastindies-german-diff3-24k-trace.txt', 'gamelog-run645-greatsahara-egyptian-diff4-24k-trace.txt',
    'gamelog-run887-greatlakes-chinese-diff1-start.txt', 'gamelog-run899-eastindies-roman-diff2-start.txt',
    'gamelog-run962-eastindies-indian-diff2-start.txt', 'gamelog-run969-eastindies-inca-diff3-start.txt',
    'gamelog-run975-greatlakes-lakota-diff2-start.txt', 'gamelog-run986-eastindies-spanish-diff3-start.txt',
    'gamelog-run1125-eastmeetswest-cover1-clickfree-diagonal.txt', 'gamelog-run316-britishisles-largetown.txt',
)
# The lister's names for the settings it counts, as the plan names them.
LISTER = {'map': 'MAP_STYLE', 'difficulty': 'DIFFICULTY', 'start age': 'STARTING_TECHNOLOGY',
          'end age': 'ENDING_TECHNOLOGY', 'computer': 'nation'}
PLAN_COLS = ('id', 'base', 'seats', 'teams', 'fight', 'wide', 'nations', 'sets')
ROW_COLS = ('id', 'map', 'size', 'seats', 'difficulty', 'start_age', 'resources', 'reveal', 'teams',
            'wide', 'human', 'last', 'early', 'verdict', 'first_state', 'first_lines', 'parted', 'ours_over',
            'take_s', 'lane', 'sets', 'base')


def category_sizes(rules=None):
    """Each setting's entry count, read off `rules.xml`'s `CATEGORIES`."""
    text = Path(rules or INSTALL / 'Data/rules.xml').read_text(encoding='latin-1')
    sizes = {}
    for s, cat in CATEGORY.items():
        m = re.search(r'<CATEGORIES id="%s"[^>]*>(.*?)</CATEGORIES>' % cat, text, re.S)
        if m:
            sizes[s] = len(re.findall(r'name="', m.group(1)))
    return sizes


def read_coverage(path):
    """The lister's table, from its print on disk; nothing when no path."""
    return read_coverage_text(Path(path).read_text()) if path else {}


def read_coverage_text(text):
    """The lister's table: {setting: {value: games}} for the settings it counts.
    The map rows also give the sizes: `huge` games at size 5 and the rest at
    3, the Standard size every other declared battery plays."""
    cov = {}
    for line in text.splitlines():
        m = re.match(r'\|\s*([A-Za-z_ ]+?)\s*\|\s*(\d+)\s*\|\s*(\d+)\s*\|\s*(\d+)\s*\|', line)
        if not m:
            continue
        name, value, games, huge = m.group(1), int(m.group(2)), int(m.group(3)), int(m.group(4))
        key = LISTER.get(name, name)
        cov.setdefault(key, {})[value] = games
        if name == 'map':
            size = cov.setdefault('MAP_SIZE', {})
            size[5] = size.get(5, 0) + huge
            size[3] = size.get(3, 0) + games - huge
    return cov


def least(counts, values, rng, prior=None):
    """The value with the fewest of the plan's own games; among those, the
    fewest of the declared batteries' (`prior`); then the seed. The plan's
    count comes first so the sample spreads: with the batteries' counts
    first, the first dozen games all took difficulty 1 and nation 4."""
    prior = prior or {}
    # The batteries' count orders the first round alone: as a standing
    # tie-break it fixed each value's place in every round, and a setting of
    # four values fell on `id % 4` (REVEAL_MAP 1 on every fourth game).
    key = lambda v: (counts.get(v, 0), prior.get(v, 0) if counts.get(v, 0) == 0 else 0)
    low = min(key(v) for v in values)
    pick = rng.choice([v for v in values if key(v) == low])
    counts[pick] = counts.get(pick, 0) + 1
    return pick


def plan(n, seed, coverage, sizes, first=1):
    """`n` games, each a dict of PLAN_COLS, numbered from `first`.
    Deterministic in `seed`."""
    rng = random.Random(seed)
    prior = coverage
    own = {}

    def pick(key, values):
        return least(own.setdefault(key, {}), values, rng, prior.get(key))

    games = []
    for i in range(first, first + n):
        wide, fight = pick('wide', (0, 1)), pick('fight', (0, 1))
        sets = []
        if wide:
            for s in WIDE:
                if s in sizes:
                    sets.append((s, pick(s, range(sizes[s]))))
        for s in CORE:
            sets.append((s, pick(s, range(sizes[s]))))
        seats = pick('seats', SEATS)
        teams = pick('teams', TEAMS)
        nations = [pick('nation', range(NATIONS)) for _ in range(seats - 2)]
        base = pick('base', BASES)
        games.append({'id': f's{i:03d}', 'base': base, 'seats': seats, 'teams': teams, 'fight': int(fight),
                      'wide': int(wide), 'nations': ','.join(map(str, nations)),
                      'sets': ','.join(f'{s}={v}' for s, v in sets)})
    return games


def team_args(seats, layout):
    """`--team` pairs for `seats` seats: the battery's pairs, two halves, or each its own."""
    out = []
    for s in range(seats):
        t = {'pairs': (s // 4) * 2 + s % 2, 'halves': s % 2, 'each': s}[layout]
        out += ['--team', f'{s}={t}']
    return out


def draft_args(g, out):
    args = [str(CLIENT), '--install', str(INSTALL), '--record', str(out), '--headless', '--page-of', g['base']]
    for kv in filter(None, g['sets'].split(',')):
        args += ['--set', kv]
    for t in filter(None, g['nations'].split(',')):
        args += ['--seat', t]
    return args + team_args(int(g['seats']), g['teams']) + ['--frame', '1']


def read_tsv(path, cols=None):
    if not Path(path).exists():
        return []
    lines = Path(path).read_text().splitlines()
    if not lines:
        return []
    head = lines[0].split('\t')
    return [dict(zip(head, l.split('\t'))) for l in lines[1:] if l.strip()]


def append_tsv(path, cols, row):
    """One row, under an exclusive lock: three workers and a scorer share the files."""
    path = Path(path)
    with open(path, 'a') as f:
        fcntl.flock(f, fcntl.LOCK_EX)
        # The position is the end as it stood at open: another writer may have
        # put the header there since, so read the end again under the lock.
        f.seek(0, 2)
        if f.tell() == 0:
            f.write('\t'.join(cols) + '\n')
        f.write('\t'.join(str(row.get(c, '')).replace('\t', ' ').replace('\n', ' ') for c in cols) + '\n')
        # On disk before the lock goes: both writes sat in the wrapper's
        # buffer at the unlock, and a writer that took the lock in that gap
        # read an empty file and wrote a second header (the pass of
        # 2026-12-20, reader B's F1).
        f.flush()
        fcntl.flock(f, fcntl.LOCK_UN)


def setting(g, name, default=''):
    for kv in g.get('sets', '').split(','):
        if kv.startswith(name + '='):
            return kv.split('=', 1)[1]
    return default


# ---- the score -------------------------------------------------------------

LINE = re.compile(r'^(\w+) (\d+)/(\d+)(?:, first differing state (\d+): ours (\S+), original (\S+))?')


def parse_score(text):
    """score_recording's print: the last state, early or not, and each parted line's first state."""
    out = {'last': None, 'requested': None, 'early': None, 'parted': {}, 'first_state': None, 'first_lines': []}
    for line in text.splitlines():
        m = re.match(r'^(.*): states 0\.\.=(\d+), requested endpoint (\d+)', line)
        if m:
            out['last'], out['requested'] = int(m.group(2)), int(m.group(3))
            out['early'] = m.group(1).startswith('verified original early')
            continue
        m = LINE.match(line)
        if m and m.group(4) is not None:
            out['parted'][m.group(1)] = (int(m.group(4)), m.group(5), m.group(6))
    if out['parted']:
        f = min(v[0] for v in out['parted'].values())
        out['first_state'] = f
        out['first_lines'] = sorted(k for k, v in out['parted'].items() if v[0] == f)
    return out


def signature(row):
    """A parted game's cluster key before a print refines it: the lines that
    part first, and whether on states 0 and 1 (the start: a ranges record's
    first set is state 1's, and every state-1 parting printed so far is the
    start's) or later (play)."""
    f = str(row.get('first_state'))
    at = 'start' if f.isdigit() and int(f) <= 1 else 'play'
    return f"{row.get('first_lines') or '-'}@{at}"


# ---- the lanes ----------------------------------------------------------------

def free_gb():
    st = os.statvfs(HOME)
    return st.f_bavail * st.f_frsize // (1 << 30)


def past_stop():
    return time.strftime('%Y-%m-%dT%H:%M') >= STOP_AT


def claim(path):
    """An exclusive claim file; False when another worker holds it."""
    try:
        fd = os.open(path, os.O_CREAT | os.O_EXCL | os.O_WRONLY)
    except FileExistsError:
        return False
    os.write(fd, f'{os.getpid()} {time.strftime("%FT%T%z")}\n'.encode())
    os.close(fd)
    return True


def log(name, msg):
    line = f'{time.strftime("%FT%T%z")} {name} {msg}'
    print(line, flush=True)
    with open(SURVEY / 'logs/survey.log', 'a') as f:
        f.write(line + '\n')


def wait_away(name):
    while True:
        r = subprocess.run(['zsh', 'tools/gamelog/away.sh'], cwd=ROOT, capture_output=True, text=True)
        if r.returncode == 0:
            return
        log(name, f'the console was touched {r.stdout.strip()} s ago; waiting')
        time.sleep(300)


def capture(name, out, rcx, end, defs, extra=()):
    """One take on the pool, the waiter's exit and its log's tail."""
    env = dict(os.environ, PATH=PATH, RON_INSTALL=str(INSTALL), RON_LANE_WAIT='3600',
               TMPDIR=tempfile.mkdtemp(prefix=f'ron-take-{out.name}-', dir='/tmp'))
    line = ['zsh', 'tools/gamelog/viadriver.sh', 'tools/explore/golden_capture.sh', str(out),
            '--recording', str(rcx), '--end-frame', str(end), '--allow-early-end', '--cover', 'cover=1',
            '--log-window', '0', '31', '--detail', 'end:MISC', *extra]
    for d in defs:
        line += ['--tracer-def', d]
    line += ['--timeout', '7200', '--stall-seconds', '600']
    tag = out.name if out.parent.name == 'takes' else f'{out.parent.name}-{out.name}'
    with open(SURVEY / f'logs/launch-{tag}.log', 'w') as f:
        subprocess.run(line, cwd=ROOT, env=env, stdout=f, stderr=subprocess.STDOUT)
    text = (SURVEY / f'logs/launch-{tag}.log').read_text()
    vlog = [l.split(' ', 1)[1] for l in text.splitlines() if l.startswith('log: ')]
    if not vlog:
        return 9, text[-300:]
    wait = SURVEY / f'logs/wait-{tag}.log'
    with open(wait, 'w') as f:
        rc = subprocess.run(['zsh', 'tools/gamelog/waitrun.sh', vlog[-1].strip()], cwd=ROOT, env=env,
                            stdout=f, stderr=subprocess.STDOUT).returncode
    return rc, wait.read_text()[-400:]


def receipt_of(out):
    for p in sorted(out.glob('map-*/receipt.json')):
        try:
            return p.parent, json.loads(p.read_text())
        except ValueError:
            pass
    return None, None


def worker(name):
    """Takes the planned, minted games in order, one at a time, until none is left or a stop."""
    games = {g['id']: g for g in read_tsv(SURVEY / 'plan.tsv')}
    fails = 0
    while True:
        if past_stop():
            log(name, 'STOP: the night is over'); return 0
        stop = SURVEY / os.environ.get('RON_SURVEY_STOP', 'stop')
        if stop.exists():
            log(name, f'STOP: {stop} stands'); return 0
        free = free_gb()
        if free < FLOOR_GB:
            log(name, f'STOP: the disk reads {free} GB free, under {FLOOR_GB}'); return 8
        job = next_job()
        if job is None:
            minted = {m['id'] for m in read_tsv(SURVEY / 'minted.tsv')}
            owed = [d['id'] for d in read_tsv(SURVEY / 'drafts.tsv')
                    if d['word'] == 'drafted' and d['id'] not in minted]
            if not owed:
                log(name, 'nothing left to take'); return 0
            time.sleep(60)
            continue
        kind, gid = job
        if kind == 'window':
            window(gid, name)
            continue
        rcx = SURVEY / f'recordings/{gid}-{END}.rcx'
        out = SURVEY / f'takes/{gid}'
        wait_away(name)
        t0 = time.time()
        log(name, f'== {gid} launch, {free} GB free')
        rc, tail = capture(name, out, rcx, END, ('RON_CHECKSUMS', 'RON_IGNORE_BROKEN_REPLAY'))
        if rc != 0 and not (SURVEY / f'takes/{gid}.retaken').exists():
            log(name, f'{gid} waiter exit {rc}; retaken once: {tail[-200:]!r}')
            os.rename(out, SURVEY / f'takes/{gid}.fail1') if out.exists() else None
            (SURVEY / f'takes/{gid}.retaken').write_text(tail)
            wait_away(name)
            rc, tail = capture(name, out, rcx, END, ('RON_CHECKSUMS', 'RON_IGNORE_BROKEN_REPLAY'))
        secs = int(time.time() - t0)
        if rc != 0:
            fails += 1
            (SURVEY / f'takes/{gid}.failed').write_text(f'{rc}\n{tail}')
            log(name, f'{gid} TAKE FAILED twice, exit {rc}: {tail[-300:]!r}')
            if fails >= 3:
                log(name, 'STOP: three takes failed on this worker'); return 1
            continue
        fails = 0
        mp, r = receipt_of(out)
        (SURVEY / f'takes/{gid}.done').write_text(json.dumps({'seconds': secs, 'lane': r and r.get('lane'),
                                                              'last': r and r.get('last_frame')}))
        log(name, f'{gid} taken in {secs} s on lane {r and r.get("lane")}, last frame {r and r.get("last_frame")}')


# Settings under which the original stalls before frame 0, so a take only
# loses a lane for 40 minutes: GAME_RULES 10 ("Scenario"), s029 and s114,
# both takes each (the night of 2026-12-18).
STALLS = ('GAME_RULES=10',)


def next_job():
    """A window owed first (they are short), else the next minted game nobody has claimed."""
    for w in read_tsv(SURVEY / 'windows.tsv'):
        if claim(SURVEY / f'ranges/{w["id"]}.claim'):
            return ('window', w['id'])
    minted = {m['id']: m for m in read_tsv(SURVEY / 'minted.tsv')}
    planned = {g['id']: g for g in read_tsv(SURVEY / 'plan.tsv')}
    for gid in take_order(sorted(minted)):
        if minted[gid]['word'].startswith('error'):
            continue
        held = [kv for kv in planned.get(gid, {}).get('sets', '').split(',') if kv in STALLS]
        if held:
            continue
        if not (SURVEY / f'recordings/{gid}-{END}.rcx').exists():
            continue
        if claim(SURVEY / f'takes/{gid}.claim'):
            return ('game', gid)
    return None


CONFIRM = int(os.environ.get('RON_SURVEY_CONFIRM', '6'))


def take_order(ids, starts=None, cap=CONFIRM, wide=None):
    """The order games are taken in: every game whose start our client says
    nothing of, then `cap` of each class of its complaints (enough to say
    the class parts), then the rest. Within each, the plan's order. The first
    27 games took them as planned: 21 parted on state 0, and every one whose
    start complained did."""
    if starts is None:
        starts = {r['id']: r['start'] for r in read_tsv(SURVEY / 'start.tsv')}
    if wide is None:
        wide = {g['id']: g['wide'] for g in read_tsv(SURVEY / 'plan.tsv')}
    # Quiet starts at the base page's rules first (01:10: 16 of 50 whole),
    # then quiet starts under the wide rules (0 of 42 whole).
    clean, clean_wide, sampled, rest, seen = [], [], [], [], {}
    for i in ids:
        c = start_class(starts.get(i, ''))
        if c == 'nothing said':
            (clean_wide if str(wide.get(i, '0')) == '1' else clean).append(i)
        elif seen.get(c, 0) < cap:
            seen[c] = seen.get(c, 0) + 1
            sampled.append(i)
        else:
            rest.append(i)
    return clean + clean_wide + sampled + rest


def probe(example, *args):
    env = dict(os.environ, PATH=PATH, RON_INSTALL=str(INSTALL))
    # `RON_SURVEY_BIN=<dir>`: a copy of the examples built from one commit,
    # run as they are, so a tree whose sources move keeps one sim's scores.
    pinned = os.environ.get('RON_SURVEY_BIN')
    if pinned:
        return subprocess.run([str(Path(pinned) / example), *map(str, args)], env=env, capture_output=True, text=True)
    return subprocess.run(['zsh', 'tools/check.sh', 'probe', example, *map(str, args)], cwd=INTEGRATION,
                          env=env, capture_output=True, text=True)


def score_one(gid, games, minted):
    g = games[gid]
    out = SURVEY / f'takes/{gid}'
    mp, r = receipt_of(out)
    rcx = SURVEY / f'recordings/{gid}-{END}.rcx'
    p = probe('score_recording', INSTALL, rcx, mp)
    (SURVEY / f'logs/score-{gid}.txt').write_text(p.stdout + p.stderr)
    s = parse_score(p.stdout)
    done = json.loads((SURVEY / f'takes/{gid}.done').read_text())
    word = minted.get(gid, {}).get('word', '')
    over = re.search(r'over (Some\((\d+)\)|None)', word)
    verdict = 'whole' if p.returncode == 0 else 'parted' if p.returncode == 1 else 'unscored'
    row = {'id': gid, 'map': setting(g, 'MAP_STYLE'), 'size': setting(g, 'MAP_SIZE'), 'seats': g['seats'],
           'difficulty': setting(g, 'DIFFICULTY'), 'start_age': setting(g, 'STARTING_TECHNOLOGY'),
           'resources': setting(g, 'STARTING_RESOURCES'), 'reveal': setting(g, 'REVEAL_MAP'),
           'teams': g['teams'], 'wide': g['wide'],
           'human': word.split(' ')[0] if word else 'idle',
           'last': s['last'], 'early': int(bool(s['early'])) if s['early'] is not None else '',
           'verdict': verdict if verdict != 'unscored' else 'unscored: ' + (p.stderr.strip()[-150:]),
           'first_state': '' if s['first_state'] is None else s['first_state'],
           'first_lines': '+'.join(s['first_lines']),
           'parted': ' '.join(f'{k}@{v[0]}' for k, v in sorted(s['parted'].items(), key=lambda kv: kv[1][0])),
           'ours_over': (over.group(2) or 'none') if over else '',
           'take_s': done.get('seconds', ''), 'lane': done.get('lane', ''), 'sets': g['sets'], 'base': g['base']}
    append_tsv(SURVEY / 'survey.tsv', ROW_COLS, row)
    if verdict == 'whole' and mp is not None:
        shutil.copy(mp / 'receipt.json', SURVEY / f'takes/{gid}.receipt.json')
        shutil.rmtree(mp)
    elif mp is not None and shutil.which('afsctool', path=PATH):
        subprocess.run(['afsctool', '-c', '-T', 'LZFSE', str(mp)], capture_output=True)
    return row


def adopt():
    """A take whose waiter was stopped (a worker restarted mid-game) ends on
    its own under RonDriver: its receipt says so, and it is marked done."""
    for out in sorted(p for p in (SURVEY / 'takes').iterdir() if p.is_dir() and re.fullmatch(r's\d{3}', p.name)):
        done = SURVEY / f'takes/{out.name}.done'
        if done.exists():
            continue
        mp, r = receipt_of(out)
        if r and r.get('success') and r.get('lifecycle_verified'):
            done.write_text(json.dumps({'seconds': int(r.get('total_seconds', 0)), 'lane': r.get('lane'),
                                        'last': r.get('last_frame'), 'adopted': True}))
            log('scorer', f'{out.name} adopted: its receipt stands, last frame {r.get("last_frame")}')


def scorer():
    """Scores each finished take not yet in survey.tsv, until the workers are done."""
    idle_rounds = 0
    while True:
        # The plan is read each round: it can grow under a running scorer.
        games = {g['id']: g for g in read_tsv(SURVEY / 'plan.tsv')}
        minted = {m['id']: m for m in read_tsv(SURVEY / 'minted.tsv')}
        scored = {r['id'] for r in read_tsv(SURVEY / 'survey.tsv')}
        adopt()
        todo = sorted(p.name[:-5] for p in (SURVEY / 'takes').glob('*.done') if p.name[:-5] not in scored)
        for gid in todo:
            row = score_one(gid, games, minted)
            log('scorer', f'{gid} {row["verdict"]} {row["first_state"]} {row["first_lines"]} last {row["last"]}')
            if queue_window(row):
                log('scorer', f'{gid} queued for a ranges window: a new first parting, {signature(row)}')
        if not todo:
            idle_rounds += 1
            if idle_rounds > 90 or (past_stop() and idle_rounds > 2):
                log('scorer', 'nothing to score for 45 minutes; done'); return 0
            time.sleep(30)
        else:
            idle_rounds = 0


WINDOWS_FIRST = int(os.environ.get('RON_SURVEY_WINDOWS', '10'))


def queue_window(row, windows=None, rows=None):
    """Queues `row` for a ranges window when it parts with a signature no
    queued window holds, ten at most (`RON_SURVEY_WINDOWS`)."""
    if row.get('verdict') != 'parted' or row.get('first_state') in ('', None):
        return False
    windows = read_tsv(SURVEY / 'windows.tsv') if windows is None else windows
    if len(windows) >= WINDOWS_FIRST:
        return False
    rows = {r['id']: r for r in read_tsv(SURVEY / 'survey.tsv')} if rows is None else rows
    held = {signature(rows[w['id']]) for w in windows if w['id'] in rows}
    if signature(row) in held:
        return False
    append_tsv(SURVEY / 'windows.tsv', ('id', 'signature'), {'id': row['id'], 'signature': signature(row)})
    return True


def window(gid, name='window'):
    """A ranges window at `gid`'s first parting (pass_takes.sh's line), then print_ranges on its three states."""
    row = next((r for r in read_tsv(SURVEY / 'survey.tsv') if r['id'] == gid), None)
    if row is None or not row['first_state']:
        log(name, f'{gid}: no parting to window'); return 2
    f = int(row['first_state'])
    last = int(row['last'] or END)
    end = min(f + 250, last)
    if end <= f:
        end = f + 1
    # pass_takes.sh writes `<pass dir>/wait-<run>.txt`, so the run's name
    # holds no slash: the take is `ranges/<id>` under `RON_GOLDEN=ranges`,
    # whose `recordings` is the survey's, and the pass dir `ranges/pass-<id>`.
    rd = SURVEY / 'ranges'
    if not (rd / 'recordings').exists():
        (rd / 'recordings').symlink_to(SURVEY / 'recordings')
    d = rd / f'pass-{gid}'
    d.mkdir(parents=True, exist_ok=True)
    (d / 'tracer-defs').write_text('RON_IGNORE_BROKEN_REPLAY\n')
    (d / 'takes.tsv').write_text(f'{gid}\t{gid}-{END}.rcx\t{end}\t{f}\n')
    env = dict(os.environ, PATH=PATH, RON_INSTALL=str(INSTALL), RON_GOLDEN=str(rd))
    log(name, f'== window {gid} from {max(f - 4, 0)} to {end}')
    r = subprocess.run(['zsh', 'tools/pass_takes.sh', str(d), '--wait', '3600'], cwd=ROOT, env=env)
    log(name, f'window {gid} pass_takes exit {r.returncode}')
    if r.returncode != 0:
        return r.returncode
    mp, _ = receipt_of(rd / gid)
    lo, hi = max(f - 2, 0), max(f, 1)
    p = probe('print_ranges', INSTALL, SURVEY / f'recordings/{gid}-{END}.rcx', mp, lo, hi)
    (SURVEY / f'ranges/{gid}.print.txt').write_text(p.stdout + p.stderr)
    log(name, f'window {gid} print_ranges {lo}..{hi} exit {p.returncode}, {len(p.stdout.splitlines())} lines')
    if mp is not None and shutil.which('afsctool', path=PATH):
        subprocess.run(['afsctool', '-c', '-T', 'LZFSE', str(rd / gid)], capture_output=True)
    return 0


# ---- the rescore -----------------------------------------------------------------
#
# Every game the survey scored, scored again with the build of the tree the
# verb runs in (`RON_SURVEY_BUILD`), from the same minted recording the
# original played: a re-drafted lobby is another lobby, one no take played
# (night-small, 2026-12-19 01:48). The lobby is drafted again only to a
# scratch file, for the client's words: a refusal at the page, and the
# `the start:` lines. **Nothing is written under the survey's directory**
# and no trace is deleted: the survey row may still be taking games there.

RESCORE_COLS = ROW_COLS + ('old_verdict', 'old_first_state', 'old_first_lines', 'draft_exit', 'draft_words',
                           'start', 'build')
WHOLE_DELETED = 'whole (as found, trace deleted)'
REFUSED = 'refused at the page'


def budgeted(args, mib=4096):
    """`args` under the host budget, as `check.sh probe` runs an example."""
    return ['python3', str(ROOT / 'tools/resource_budget.py'), '--cpu', '1', '--memory-mib', str(mib), '--', *args]


def run_draft(g, scratch, build):
    """The lobby drafted again with `build`'s client to a scratch file: its exit,
    the client's own `client:` words and its `the start:` lines."""
    out = Path(scratch) / f"{g['id']}.rcx"
    args = draft_args(g, out)
    args[0] = str(Path(build) / 'target/release/client')
    env = dict(os.environ, PATH=PATH, RON_INSTALL=str(INSTALL))
    r = subprocess.run(budgeted(args), cwd=ROOT, env=env, capture_output=True, text=True)
    text = r.stdout + r.stderr
    said = [l for l in text.splitlines() if l.startswith('client:')]
    if r.returncode == 101:
        said += [l for l in text.splitlines() if 'panicked at' in l][:1]
    start = [l[len('the start: '):] for l in text.splitlines()
             if l.startswith('the start: ') and not l.startswith(('the start: anim:', 'the start: crafts:'))]
    out.unlink(missing_ok=True)
    return r.returncode, ' '.join(said)[:300], ' | '.join(start)


def run_score(rcx, mp, build):
    """`score_recording` from `build`'s examples, through `check.sh probe`; never a pinned bin."""
    env = dict(os.environ, PATH=PATH, RON_INSTALL=str(INSTALL))
    env.pop('RON_SURVEY_BIN', None)
    r = subprocess.run(['zsh', 'tools/check.sh', 'probe', 'score_recording', str(INSTALL), str(rcx), str(mp)],
                       cwd=build, env=env, capture_output=True, text=True)
    return r.returncode, r.stdout, r.stderr


def rescore_one(old, g, out, build, survey=None, draft=run_draft, score=run_score, rev=''):
    """One game's row: the survey's columns scored again, the old verdict beside."""
    survey = Path(survey or SURVEY)
    gid = old['id']
    row = {c: old.get(c, '') for c in ROW_COLS}
    row.update(old_verdict=old.get('verdict', ''), old_first_state=old.get('first_state', ''),
               old_first_lines=old.get('first_lines', ''), build=rev)
    if g is not None:
        scratch = Path(tempfile.mkdtemp(prefix=f'rescore-{gid}-', dir=out))
        try:
            dx, words, start = draft(g, scratch, build)
        finally:
            shutil.rmtree(scratch, ignore_errors=True)
        row.update(draft_exit=dx, draft_words=words, start=start)
    mp, _ = receipt_of(survey / f'takes/{gid}')
    if old.get('verdict') == 'whole' and (mp is None or not any(mp.iterdir())):
        row.update(verdict=WHOLE_DELETED)
        return row
    if mp is None:
        row.update(verdict='unscored: no trace on disk', first_state='', first_lines='', parted='')
        return row
    rc, stdout, stderr = score(survey / f'recordings/{gid}-{END}.rcx', mp, build)
    (Path(out) / 'logs').mkdir(parents=True, exist_ok=True)
    (Path(out) / f'logs/score-{gid}.txt').write_text(stdout + stderr)
    s = parse_score(stdout)
    verdict = 'whole' if rc == 0 else 'parted' if rc == 1 else 'unscored: ' + stderr.strip()[-150:]
    if str(row.get('draft_exit', '0')) not in ('0', ''):
        verdict = f'{REFUSED} ({verdict.split(":")[0]})'
    row.update(verdict=verdict, last=s['last'] if s['last'] is not None else '',
               early=int(bool(s['early'])) if s['early'] is not None else '',
               first_state='' if s['first_state'] is None else s['first_state'],
               first_lines='+'.join(s['first_lines']),
               parted=' '.join(f'{k}@{v[0]}' for k, v in sorted(s['parted'].items(), key=lambda kv: kv[1][0])))
    return row


def stale_client(build, crates_ct=None):
    """Why `build`'s release client may not draft a rescore, or None: it is
    missing, or older than the tree's last commit to `crates/`. The rescore
    drafts every lobby with it, and the integration tree's is built by nobody
    between passes: at the pass of 2026-12-29, morning, it was twenty landings
    behind the examples that scored (DECISIONS 221 §5)."""
    client = Path(build) / 'target/release/client'
    if not client.exists():
        return f'no client at {client}: zsh tools/check.sh build --release -p client'
    if crates_ct is None:
        r = subprocess.run(['git', 'log', '-1', '--format=%ct', '--', 'crates'], cwd=build,
                           capture_output=True, text=True)
        crates_ct = int(r.stdout.strip() or 0)
    if client.stat().st_mtime < crates_ct:
        return (f'{client} is older than the last commit to crates/ by '
                f'{int(crates_ct - client.stat().st_mtime)} s: zsh tools/check.sh build --release -p client')
    return None


def rescore(out, build, jobs=6, survey=None, draft=run_draft, score=run_score, rev=''):
    """Every row of the survey's table not yet in `<out>/rescore.tsv`, `jobs` at once."""
    from concurrent.futures import ThreadPoolExecutor
    survey = Path(survey or SURVEY)
    out = Path(out)
    out.mkdir(parents=True, exist_ok=True)
    games = {g['id']: g for g in read_tsv(survey / 'plan.tsv')}
    done = {r['id'] for r in read_tsv(out / 'rescore.tsv')}
    todo = [r for r in read_tsv(survey / 'survey.tsv') if r['id'] not in done]

    def one(old):
        row = rescore_one(old, games.get(old['id']), out, build, survey, draft, score, rev)
        append_tsv(out / 'rescore.tsv', RESCORE_COLS, row)
        print(f"{row['id']} {row['old_verdict']} {row['old_first_state']} -> {row['verdict']} "
              f"{row['first_state']} {row['first_lines']}", flush=True)
        return row

    with ThreadPoolExecutor(max_workers=jobs) as ex:
        return list(ex.map(one, todo))


def band(verdict, state):
    """The first parting's band: whole, 0-1, 2-300, 301-6,000, past 6,000."""
    if verdict.startswith('whole'):
        return 'whole'
    if not str(state).isdigit():
        return 'unscored'
    f = int(state)
    return '0 or 1' if f <= 1 else '2 to 300' if f <= 300 else '301 to 6,000' if f <= 6000 else 'past 6,000'


BANDS = ('0 or 1', '2 to 300', '301 to 6,000', 'past 6,000', 'whole', 'unscored')


def earlier(r):
    """A regression: the game parts on an earlier state now than as found (a
    game whole as found and parted now included), or no longer scores."""
    old, new = r['old_first_state'], r['first_state']
    if r['verdict'] == WHOLE_DELETED:
        return False
    if r['verdict'].startswith(('unscored', f'{REFUSED} (unscored')):
        return r['old_verdict'] in ('whole', 'parted')
    if r['old_verdict'] == 'whole':
        return str(new).isdigit()
    return str(old).isdigit() and str(new).isdigit() and int(new) < int(old)


def rescore_report(rows, audit_n=292, order=None):
    """The morning's numbers, from rescore.tsv. The audit's games are the first
    `audit_n` of the survey's own table (`order`, its ids in turn): rescore.tsv
    is in the order the games finished, `jobs` at once."""
    lines = []
    if order is not None:
        at = {gid: i for i, gid in enumerate(order)}
        rows = sorted(rows, key=lambda r: at.get(r['id'], len(at)))
    audit = [r for r in rows if r['old_verdict'] in ('whole', 'parted')]
    audit_ids = {r['id'] for r in audit[:audit_n]}

    def counts(rs):
        old = sum(r['old_verdict'] == 'whole' for r in rs)
        now = sum(r['verdict'] in ('whole', WHOLE_DELETED) or r['verdict'] == f'{REFUSED} (whole)' for r in rs)
        carried = sum(r['verdict'] == WHOLE_DELETED for r in rs)
        refused = [r for r in rs if r['verdict'].startswith(REFUSED)]
        return old, now, carried, refused

    for label, rs in (('the audit\'s', [r for r in rows if r['id'] in audit_ids]),
                      ('taken since', [r for r in rows if r['id'] not in audit_ids])):
        old, now, carried, refused = counts(rs)
        lines.append(f"- {label} {len(rs)}: **{now} whole now** against {old} as found "
                     f"({carried} of them carried whole as found, trace deleted; "
                     f"{now - carried} scored whole tonight); {len(refused)} refused at the page "
                     f"({sum(r['verdict'] == REFUSED + ' (whole)' for r in refused)} of them whole by the score)")
    lines.append('')
    lines.append('| band | as found | now |')
    lines.append('|---|---:|---:|')
    for b in BANDS:
        o = sum(band(r['old_verdict'], r['old_first_state']) == b for r in rows)
        n = sum(band(r['verdict'].replace(REFUSED + ' (', '').rstrip(')'), r['first_state']) == b for r in rows)
        if o or n:
            lines.append(f'| {b} | {o} | {n} |')
    lines.append('')
    reg = [r for r in rows if earlier(r)]
    lines.append(f'Earlier now than as found: {len(reg)}')
    for r in reg:
        lines.append(f"- {r['id']}: as found {r['old_verdict']} {r['old_first_state']} {r['old_first_lines']}; "
                     f"now {r['verdict']} {r['first_state']} {r['first_lines']}")
    lines.append('')
    groups = {}
    for r in rows:
        if band(r['verdict'].replace(REFUSED + ' (', '').rstrip(')'), r['first_state']) != '0 or 1':
            continue
        key = ('the start: ' + r['start'][:120]) if r.get('start') else ('first lines: ' + r['first_lines'])
        groups.setdefault(key, []).append(r['id'])
    lines.append('What still parts on state 0 or 1, the ten largest groups:')
    for k, ids in sorted(groups.items(), key=lambda kv: -len(kv[1]))[:10]:
        lines.append(f"- {len(ids)}: {k} ({' '.join(ids[:12])}{' …' if len(ids) > 12 else ''})")
    return '\n'.join(lines)


# ---- the table ----------------------------------------------------------------

def share(rows):
    whole = sum(r['verdict'] == 'whole' for r in rows)
    n = sum(r['verdict'] in ('whole', 'parted') for r in rows)
    return whole, n


def by(rows, key):
    out = {}
    for r in rows:
        out.setdefault(r.get(key, ''), []).append(r)
    return out


# Our client's own `the start:` words, most telling first: the class a
# game's start falls in, by the first phrase it holds.
START_WORDS = (
    ('has no composed chain', 'map style has no composed chain'),
    ('chain refused, Continents', 'map chain refused, Continents'),
    ('chain refused, Unported', 'map chain refused, Unported'),
    ('is not built', 'place_unit: a kind is not built'),
    ('Senate constant is not loaded', "the Iroquois' Senate constant is not loaded"),
    ('whose draws are not walked', 'init_starting_resources: a spread whose draws are not walked'),
)


def start_class(words):
    for needle, name in START_WORDS:
        if needle in words:
            return name
    return 'nothing said' if not words.strip() else 'other: ' + words[:80]


def start_table(rows, starts):
    """By the start's words: games, whole, parted on state 0, parted later,
    and the first lines' signatures."""
    out = {}
    for r in rows:
        if r['verdict'] not in ('whole', 'parted'):
            continue
        c = start_class(starts.get(r['id'], ''))
        t = out.setdefault(c, {'n': 0, 'whole': 0, 'at0': 0, 'later': 0, 'sigs': {}})
        t['n'] += 1
        if r['verdict'] == 'whole':
            t['whole'] += 1
        else:
            t['at0' if str(r['first_state']) == '0' else 'later'] += 1
            t['sigs'][r['first_lines']] = t['sigs'].get(r['first_lines'], 0) + 1
    return out


def report(rows, starts=None):
    lines = []
    w, n = share(rows)
    lines.append(f'Whole as found: {w} of {n}' + (f' ({100 * w // n}%)' if n else ''))
    for key in ('map', 'size', 'seats', 'start_age', 'difficulty', 'resources', 'reveal', 'teams', 'wide', 'human'):
        cells = []
        for v, rs in sorted(by(rows, key).items(), key=lambda kv: (len(kv[0]), kv[0])):
            a, b = share(rs)
            cells.append(f'{v}: {a}/{b}')
        lines.append(f'- by {key}: ' + ' · '.join(cells))
    if starts is not None:
        lines.append("By our start's own words:")
        for c, t in sorted(start_table(rows, starts).items(), key=lambda kv: -kv[1]['n']):
            sigs = ', '.join(f'{k} {v}' for k, v in sorted(t['sigs'].items(), key=lambda kv: -kv[1]))
            lines.append(f"- {c}: {t['n']} games, {t['whole']} whole, {t['at0']} part on state 0, "
                         f"{t['later']} later" + (f' ({sigs})' if sigs else ''))
    clusters = by([r for r in rows if r['verdict'] == 'parted'], 'first_lines')
    lines.append('Partings by the lines that part first:')
    for k, rs in sorted(clusters.items(), key=lambda kv: -len(kv[1])):
        lines.append(f'- {k or "-"}: {len(rs)} ({", ".join(r["id"] for r in rs)})')
    return '\n'.join(lines)


def md_share(rows, key, label, names=None):
    """A Markdown table: whole of scored, by one setting."""
    out = [f'| {label} | whole | scored | share |', '|---|---:|---:|---:|']
    for v, rs in sorted(by(rows, key).items(), key=lambda kv: (len(kv[0]), kv[0])):
        a, b = share(rs)
        name = f'{v} {names[int(v)]}' if names and v.isdigit() and int(v) < len(names) else v
        out.append(f'| {name} | {a} | {b} | {100 * a // b if b else 0}% |')
    return '\n'.join(out)


def first_print(gid):
    """A window's first parted lines, as print_ranges wrote them."""
    p = SURVEY / f'ranges/{gid}.print.txt'
    if not p.exists():
        return []
    keep = [l for l in p.read_text().splitlines()
            if l and not l.startswith(('resource budget', 'check.sh')) and 'holds no set' not in l
            and ' original range ' not in l and ' ours range ' not in l]
    return keep[:6]


def tables(rows, starts):
    """The audit document's tables, from the table on disk."""
    out = []
    w, n = share(rows)
    out.append(f'**Whole as found: {w} of {n}**' + (f' ({100 * w // n}%).' if n else '.'))
    quiet = [r for r in rows if start_class(starts.get(r['id'], '')) == 'nothing said']
    qw, qn = share(quiet)
    out.append(f'Of the games whose start our client says nothing of: **{qw} of {qn}** whole.')
    out.append('')
    out.append("### By our start's own words\n")
    out.append('| the start says | games | whole | part on state 0 | part later | first lines (count) |')
    out.append('|---|---:|---:|---:|---:|---|')
    for c, t in sorted(start_table(rows, starts).items(), key=lambda kv: -kv[1]['n']):
        sigs = '; '.join(f'{k} {v}' for k, v in sorted(t['sigs'].items(), key=lambda kv: -kv[1]))
        out.append(f"| {c} | {t['n']} | {t['whole']} | {t['at0']} | {t['later']} | {sigs} |")
    for key, label in (('map', 'map (MAP_STYLE)'), ('size', 'size (MAP_SIZE)'),
                       ('start_age', 'start age (STARTING_TECHNOLOGY)'), ('difficulty', 'difficulty'),
                       ('seats', 'seats'), ('human', 'human'), ('wide', 'wide')):
        out.append(f'\n### By {label}, every game\n')
        out.append(md_share(rows, key, label))
        out.append(f'\n### By {label}, quiet starts only\n')
        out.append(md_share(quiet, key, label))
    out.append('\n### The partings by signature (lines that part first, on the start or in play)\n')
    out.append('| signature | games | ids | window |')
    out.append('|---|---:|---|---|')
    parted = [r for r in rows if r['verdict'] == 'parted']
    windows = {w['id'] for w in read_tsv(SURVEY / 'windows.tsv')}
    for k, rs in sorted(by([dict(r, sig=signature(r)) for r in parted], 'sig').items(), key=lambda kv: -len(kv[1])):
        ex = [r['id'] for r in rs if r['id'] in windows]
        out.append(f"| {k} | {len(rs)} | {' '.join(r['id'] for r in rs)} | {' '.join(ex) or '-'} |")
    out.append('\n### Every parted game\n')
    out.append('| id | map | size | seats | start age | diff | human | last | early | first state | first lines | start says |')
    out.append('|---|---|---|---|---|---|---|---|---|---|---|---|')
    for r in sorted(parted, key=lambda r: r['id']):
        out.append(f"| {r['id']} | {r['map']} | {r['size']} | {r['seats']} | {r['start_age']} | {r['difficulty']} | "
                   f"{r['human']} | {r['last']} | {r['early']} | {r['first_state']} | {r['first_lines']} | "
                   f"{start_class(starts.get(r['id'], ''))} |")
    return '\n'.join(out)


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    sub = ap.add_subparsers(dest='cmd', required=True)
    p = sub.add_parser('plan'); p.add_argument('--n', type=int, default=240)
    p.add_argument('--first', type=int, default=1)
    p.add_argument('--seed', type=int, default=1223); p.add_argument('--coverage')
    p = sub.add_parser('draft'); p.add_argument('--upto', type=int, default=10**6)
    sub.add_parser('mint'); sub.add_parser('starts'); sub.add_parser('windows'); sub.add_parser('tables'); sub.add_parser('scorer'); sub.add_parser('report')
    p = sub.add_parser('worker'); p.add_argument('name')
    p = sub.add_parser('window'); p.add_argument('id')
    p = sub.add_parser('rescore'); p.add_argument('--out', required=True); p.add_argument('--jobs', type=int, default=6)
    p.add_argument('--audit-n', type=int, default=292); p.add_argument('--report', action='store_true')
    p.add_argument('--stale-client', metavar='WHY', help='rescore with a client older than the tree, and say why')
    a = ap.parse_args(argv)
    if a.cmd == 'rescore':
        # Writes under `--out` alone: the survey's directory is read, never touched.
        if a.report:
            print(rescore_report(read_tsv(Path(a.out) / 'rescore.tsv'), a.audit_n,
                                 [r['id'] for r in read_tsv(SURVEY / 'survey.tsv')]))
            return 0
        why = stale_client(INTEGRATION)
        if why and not a.stale_client:
            print(f'survey: refused: {why} (or --stale-client "<why>")', file=sys.stderr)
            return 2
        if why:
            print(f'survey: a stale client, by word: {a.stale_client} ({why})', file=sys.stderr)
        rev = subprocess.run(['git', 'rev-parse', '--short=9', 'HEAD'], cwd=INTEGRATION,
                             capture_output=True, text=True).stdout.strip()
        rescore(a.out, INTEGRATION, a.jobs, rev=rev)
        return 0
    for d in ('drafts', 'recordings', 'takes', 'logs', 'ranges'):
        (SURVEY / d).mkdir(parents=True, exist_ok=True)
    if a.cmd == 'plan':
        games = plan(a.n, a.seed, read_coverage(a.coverage), category_sizes(), a.first)
        kept = [g for g in read_tsv(SURVEY / 'plan.tsv') if int(g['id'][1:]) < a.first]
        with open(SURVEY / 'plan.tsv', 'w') as f:
            f.write('\t'.join(PLAN_COLS) + '\n')
            for g in kept:
                f.write('\t'.join(str(g[c]) for c in PLAN_COLS) + '\n')
            for g in games:
                f.write('\t'.join(str(g[c]) for c in PLAN_COLS) + '\n')
        print(f'planned {len(games)} games: {SURVEY / "plan.tsv"}')
    elif a.cmd == 'draft':
        done = {r['id'] for r in read_tsv(SURVEY / 'drafts.tsv')}
        for g in read_tsv(SURVEY / 'plan.tsv'):
            if g['id'] in done or int(g['id'][1:]) > a.upto:
                continue
            out = SURVEY / f'drafts/{g["id"]}.rcx'
            r = subprocess.run(draft_args(g, out), capture_output=True, text=True)
            said = [l for l in (r.stdout + r.stderr).splitlines() if l.startswith('client:')]
            word = 'drafted' if r.returncode == 0 and out.exists() else f'refused {r.returncode}: ' + ' '.join(said)[:200]
            append_tsv(SURVEY / 'drafts.tsv', ('id', 'word'), {'id': g['id'], 'word': word})
            print(g['id'], word)
    elif a.cmd == 'windows':
        # Every scored row asked again, in the table's order: a signature no
        # window holds yet is queued, to the cap.
        rows = read_tsv(SURVEY / 'survey.tsv')
        for r in rows:
            if queue_window(r, rows={x['id']: x for x in rows}):
                print('queued', r['id'], signature(r))
    elif a.cmd == 'starts':
        # Each planned game drafted again to a scratch file, its log kept:
        # the client's `the start:` lines say where our start stops.
        done = {r['id'] for r in read_tsv(SURVEY / 'start.tsv')}
        scratch = Path(tempfile.mkdtemp(prefix='survey-starts-'))
        for g in read_tsv(SURVEY / 'plan.tsv'):
            if g['id'] in done:
                continue
            r = subprocess.run(draft_args(g, scratch / f'{g["id"]}.rcx'), capture_output=True, text=True)
            (SURVEY / f'logs/draft-{g["id"]}.log').write_text(r.stdout + r.stderr)
            said = [l[len('the start: '):] for l in (r.stdout + r.stderr).splitlines()
                    if l.startswith('the start: ') and not l.startswith(('the start: anim:', 'the start: crafts:'))]
            append_tsv(SURVEY / 'start.tsv', ('id', 'exit', 'start'),
                       {'id': g['id'], 'exit': r.returncode, 'start': ' | '.join(said)})
        shutil.rmtree(scratch, ignore_errors=True)
    elif a.cmd == 'mint':
        games = read_tsv(SURVEY / 'plan.tsv')
        fight = ','.join(g['id'] for g in games if g['fight'] == '1')
        env = dict(os.environ, PATH=PATH, RON_INSTALL=str(INSTALL), RON_SURVEY_DRAFTS=str(SURVEY / 'drafts'),
                   RON_SURVEY_OUT=str(SURVEY / 'recordings'), RON_SURVEY_FIGHT=fight)
        r = subprocess.run(['zsh', 'tools/check.sh', 'test', '--release', '-p', 'rondata', '--lib', '--',
                            'survey_mint::tests::the_survey_s_files_are_minted', '--nocapture'],
                           cwd=ROOT, env=env, capture_output=True, text=True)
        (SURVEY / f'logs/mint-{time.strftime("%H%M%S")}.log').write_text(r.stdout + r.stderr)
        for line in r.stdout.splitlines():
            m = re.match(r'^SURVEY (\S+) (.*)$', line)
            if m:
                append_tsv(SURVEY / 'minted.tsv', ('id', 'word'), {'id': m.group(1), 'word': m.group(2)})
                print(m.group(1), m.group(2))
        print('mint exit', r.returncode)
        return r.returncode
    elif a.cmd == 'worker':
        return worker(a.name)
    elif a.cmd == 'scorer':
        return scorer()
    elif a.cmd == 'window':
        return window(a.id)
    elif a.cmd == 'tables':
        starts = {r['id']: r['start'] for r in read_tsv(SURVEY / 'start.tsv')}
        print(tables(read_tsv(SURVEY / 'survey.tsv'), starts))
    elif a.cmd == 'report':
        starts = {r['id']: r['start'] for r in read_tsv(SURVEY / 'start.tsv')}
        print(report(read_tsv(SURVEY / 'survey.tsv'), starts))
    return 0


if __name__ == '__main__':
    sys.exit(main())
