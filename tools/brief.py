#!/usr/bin/env python3
"""brief.py — compose a worker's brief from the frame and the queue.

    python3 tools/brief.py 1133 --kind residue --runs run423,run424 \\
        --section 'docs/AI.md §87' --read docs/journal/2026-09-28-item-1066.md \\
        --note-file notes-1133.md > brief-1133.md

A brief is four things, and this writes three of them:

- **the frame** (`tools/brief/frame.md`), which the steering pass writes and
  the brief checklist is held to — what every brief of a kind says;
- **the item, in the queue's own words**, quoted from `docs/QUEUE.md` and
  never retold, with the other open items as the other lanes' words;
- **what is reserved**: run numbers, section numbers and a park slot, the things two
  lanes can take in silence. Code is not fenced (`docs/DECISIONS.md` 55);
- **the commander's own note** (`--note-file`), which is where its judgement
  goes: what this item alone needs, in its own words, as short as it can be.

Kinds: `residue` — a word on the AI track, a pair's or the third map's;
`chapter` — the rules track's; `sweep` — a batch of never-backed functions;
`reading` — the never-entered functions a document cites, read into claims
that each name their falsifying capture (DECISIONS 84); `coverage` — a
pinned lobby's `cover=1` trace; `structure` — a `docs/STRUCTURE.md` §5
move, gated whole; `render` — a `docs/RENDERER.md` §6 item (Loop 4022); `start` — a
`docs/START.md` §5 lobby, gated on the tests that stand on the built start (DECISIONS 132);
`input` — a `docs/CLIENT_INPUT.md` item, the orders
track's (the steering pass of 2026-11-12). A refusal is a `ValueError` and exit 2: an
item the queue does not book has no brief, and a `--tests` filter that matches no test in the
workspace, or only `#[ignore]` ones, has no lane gate (Loop 3818, 3227); one whose every match is
in `crates/sim` is noted on stderr, since a lane that touches no sim path drops it (Loop 3823).

**It prices its reading** (the pass of 2026-12-23): under "Read first" stands each file and section
the brief sends the lane to, by `--read`, the item or the note, with its size at bytes / 4 and the
sum; past `READING_CEILING` it refuses unless `--reading-over "<why>"` is given, which it prints.

**It seats no item that says it was not run** (the pass of 2026-12-25; DECISIONS 212 §3): a row the
original was never run on is run before its item is seated, by whoever mints it. Where the item's
paragraph says `not run` or `none run` of anything but ours alone, or "the first act is which", "runs" or "names" (item 5567,
seated unrun on 2026-12-25 on those words), a refusal, unless `--unrun "<why>"` is given, which it prints.

**It seats a row's leaf on two takes of the original** (the pass of 2026-12-29): for each open row the
item's title names, its paragraph names the row's scored take and another of the same file that agree
through the row's first parting on the tree (`takes_agree.through`), or it refuses and says which take
to make; `--one-take "<why>"` seats it, and prints the reason.

Why (the nineteenth pass, 2026-09-29): a brief was the previous brief,
copied from the job's scratch directory and edited, and it had grown from
4,700 characters to 11,000 in ten days. `tools/explore/test_brief.py`.
"""
import argparse
import functools
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FRAME = ROOT / 'tools/brief/frame.md'
# The frame's size, in characters, and it may only fall (parked 1226, the
# twenty-first pass): a row added by a pass is paid for by one struck.
# 12,959 was the twentieth pass's; the twenty-first left it under 13,000.
FRAME_CEILING = 13_000
# The kinds that chase a word, a chapter or a blind row: they read
# `docs/METHOD.md`, the long middle's method moved out of `CLAUDE.md` by the
# seventy-sixth pass (DECISIONS 116). A structure or render lane does not.
METHOD_KINDS = {'residue', 'chapter', 'coverage', 'reading', 'sweep'}
QUEUE = ROOT / 'docs/QUEUE.md'

# The frame's sections a kind of brief carries, in the order they are read.
# `booked` is a residue item's booking (the frame and the draw delta, the
# unit by `TypeIndex`): a residue, chapter or reading item has one, and the
# other kinds are told nothing about it. `landing-word` is what a word's lane
# lands beside the common `landing` (the value diff and the widening, the
# trace's `runwiring.py`, the RUNS row), for the kinds that move a word, a
# sweep row or a trace (the docs-compaction pass of 2026-11-14, R13).
KINDS = {
    'residue': ('opening', 'booked', 'lanes', 'before-reading', 'reading',
                'capture', 'build', 'landing-word', 'landing'),
    'chapter': ('opening', 'booked', 'lanes', 'before-reading', 'reading',
                'chapter', 'capture', 'build', 'landing-word', 'landing'),
    # A sweep batch (DECISIONS 63 (iv), parked 1629): no word, no booking
    # paragraph — its section says how a fanned batch is cut and merged.
    'sweep': ('opening', 'lanes', 'sweep', 'landing-word', 'landing'),
    # A reading lane (DECISIONS 84): the decompile, for the functions its
    # document cites and no trace enters (`blind::NEVER`), into claims each
    # naming the capture that would falsify it. No capture, no packet, no
    # build rows: its section says what a claim carries.
    'reading': ('opening', 'booked', 'lanes', 'reading-item', 'landing'),
    # A coverage lane (the forty-eighth pass, Loop 3416): one pinned lobby
    # retaken at `cover=1` on the click-free pool, checked against its `cover=0`
    # twin and pinned into `blind::TRACES`, so the functions a reading's
    # captures-owed table names leave `blind::NEVER`. No word moves.
    'coverage': ('opening', 'lanes', 'capture', 'coverage-item', 'landing-word', 'landing'),
    # A structure move (Loop 4022; `docs/STRUCTURE.md` §1, §5): no behaviour
    # change, every floor unchanged, gated whole; its number is `shape.py`'s.
    'structure': ('opening', 'lanes', 'structure', 'landing'),
    # A render item (Loop 4022; `docs/RENDERER.md` §5.4, §6): K of M, the
    # oracle's rungs, and the render tests' preconditions (4018's Loop line).
    'render': ('opening', 'lanes', 'render', 'landing'),
    # A start item (the steering pass of 2026-11-12; `docs/START.md` §3, §5):
    # lobbies whose start block the builder reproduces from `GAMEINFO`, the
    # oracle each lobby's `[Start Game]` dump on disk; gated on the tests
    # that stand on the built start (`ALWAYS_TESTS`, DECISIONS 132).
    'start': ('opening', 'lanes', 'start', 'landing'),
    # An input item (the same pass; `docs/CLIENT_INPUT.md`): a person's events
    # minted as the script's orders, the original's playback of their file
    # the oracle, so it carries the capture rows.
    'input': ('opening', 'lanes', 'input', 'capture', 'landing'),
}
TRACKS = {'residue': 'the AI track', 'chapter': 'the rules track', 'sweep': 'the sweep track',
          'reading': 'the reading track', 'coverage': 'the coverage track',
          'structure': 'the structure track', 'render': 'the render track',
          'start': 'the start track', 'input': 'the orders track'}
# The lane gate's filters every word lane runs (parked 1623): a widening
# puts its window in the coverage driver, so `coverage::` is a word's own.
# And every lobby's `first_parting` (parked 1910, 2000, the thirty-first
# pass): 1937's fix moved Great Sahara and broke the coverage pair's first
# parting 4730 -> 4206, which took a capture to read; the three run in a
# dozen seconds together. A sweep moves no word and runs neither.
# And the held-out battery's floors (DECISIONS 77): a word lane's change can lower an unseen lobby.
# `blind::` in every kind (Loop 2989): the pinned never-executed list moves
# when a document or a sweep cites a function no trace enters, and 2976's
# lane gate (`--tests nations::`) left its re-pin to the booking gate; the
# pin is 0.4 s.
# And the audited guard in every word lane (Loop 3880): a melee or pair word
# that closes whole wants an `audited!` row or an `OWED` line, and 3862's and
# 3873's lane gates never ran it; the test alone, since `diff::audit::` also
# reads the long words' dumps and would add minutes. It reads the lane's own
# `AI_WORDS` pin beside the queue's line (Loop 3998: 3975's lane ran it green
# against the commander's unwritten `w744`), so `audit::` adds nothing here.
ALWAYS_TESTS = {'residue': ('coverage::', 'first_parting', 'battery_floors', 'blind::',
                            'audit::every_whole_scoreboard_word_is_audited'),
                # Loop 4029: `a_golden_widening` holds a closed chapter's
                # widening to its word and its walk's length — chapter 136
                # pinned `(599, 900)` for word 900 and its lane passed.
                'chapter': ('coverage::', 'first_parting', 'battery_floors', 'blind::',
                            'audit::every_whole_scoreboard_word_is_audited',
                            'a_golden_widening'),
                'sweep': ('sweep::', 'blind::'),
                # A reading moves no word and no sweep; its one pin is the
                # blind list it re-pins when it cites a never-entered
                # function (DECISIONS 84).
                'reading': ('blind::',),
                # A coverage capture moves the blind list alone; its word
                # check is `rngcmp.py` against the twin, a script, not a test.
                'coverage': ('blind::',),
                # A structure lane gates whole (`WHOLE`): it names no filter.
                'structure': (),
                # A render lane (the seventy-fifth pass's ruling): the render
                # crate's tests, `rondata`'s `free` and `artdata`, the coverage
                # and census pins. Never `render::`: cargo prints a crate's
                # tests crate-less (`camera::tests::…`), so that filter matches
                # nothing; the crate's modules are named instead.
                'render': ('free::', 'artdata::', 'bh3::', 'bha::', 'camera', 'chunk::', 'draw::',
                           'coverage::', 'census::', 'blind::'),
                # A start lane (the pass of 2026-11-13 (second), DECISIONS
                # 132; it gated whole until then): the tests that stand on the
                # built start — `diff::start` (the block, every lobby's, and
                # `start_walk`: the lobby walked from it and the original's
                # playback of our file), `lobby::` (the page's harness lobby,
                # both crates), `minted::` (the minted files walk from it),
                # `checksum_lines::packets::` (a word's game stands up from its
                # lobby's built start since item 4205) — and `mapgen::`, the
                # chains the builder composes (4186 and 4196 edited
                # `mapgen/lakes.rs`); the census and blind pins. The booking
                # gate runs the corpus.
                'start': ('diff::start', 'lobby::', 'minted::', 'checksum_lines::packets::', 'mapgen::',
                          'census::', 'blind::'),
                # An input lane: the client's `input::tests`, `rondata`'s
                # `diff::minted` (the script's and the clicked file's pins,
                # `CLICKED_WALKED`) and `recgame::tests`. Never `script::`:
                # `rondata::script` has no test of its own, and the filter
                # matches nothing (Loop 3818).
                'input': ('input::', 'minted::', 'recgame::', 'coverage::', 'blind::')}
# The kinds whose lane gate needs no filter from the commander: no word
# moves, and the kind's own (`ALWAYS_TESTS`) are its gate's.
NO_WORD = ('sweep', 'reading', 'coverage', 'structure', 'render', 'start', 'input')
# The kinds whose lane gate is `--lane --whole` (Loop 4022, the seventy-fifth
# pass): a structure move certifies no behaviour change by every test. A
# start lane gated whole from the 2026-11-12 pass until the pass of
# 2026-11-13 (second, DECISIONS 132): its whole gates sat 18–21 minutes on
# the host-wide whole-lane lock before a 20-minute run, and the corpus they
# ran is the booking gate's on every merge. It names its own filters now,
# as `render` and `input` do.
WHOLE = ('structure',)
# Rows of the checklist that are the commander's to follow in composing, or
# the pass's, and say nothing to a worker.
NOT_A_BRIEF_S = frozenset()
N = r'\d{1,4}(?!\d)'
# The seams print the brief carries whole; past it, a count (parked 1743).
SEAMS_LINES = 120


def lane_worktree(item):
    """Where ccc cuts item N's lane: `att-N` beside this worktree, or under
    the checkout's `.claude/worktrees` when this is the checkout."""
    base = ROOT.parent if ROOT.parent.name == 'worktrees' else ROOT / '.claude' / 'worktrees'
    return str(base / f'att-{item}')


def seams_print(code, text, item):
    """Loop 3537: a print that is a usage error (`seams.py --item 3529` exited
    2 on `no name given`, and the brief carried argparse's usage block as if
    it were the print, twice in one tranche) is one line that says so and
    names what the lane runs instead."""
    text = text.strip()
    if code != 0:
        last = [line for line in text.split('\n') if line.strip()]
        why = last[-1].strip() if last else 'no output'
        return (f'(seams.py --item {item} exited {code}: {why}. Run `python3 tools/seams.py <the '
                f'chain\'s function names>` or `--field <the first parted field>` yourself.)')
    return text or '(seams.py printed nothing)'


def run_seams(item):
    """`python3 tools/seams.py --item N` on this tree, its stdout and stderr."""
    out = subprocess.run([sys.executable, str(ROOT / 'tools/seams.py'), '--item', str(item)],
                         cwd=ROOT, capture_output=True, text=True, check=False)
    return seams_print(out.returncode, out.stdout + out.stderr, item)


def sections(frame):
    """`{name: body}` for every `## name` of the frame."""
    out = {}
    for m in re.finditer(r'^## ([a-z-]+)\n(.*?)(?=^## |\Z)', frame, re.S | re.M):
        out[m.group(1)] = m.group(2).strip('\n')
    return out


def open_items_text(queue):
    """`{number: the item's text as written}` for the queue's open items."""
    a = queue.index('## The queue\n')
    b = queue.find('\n## ', a + 1)
    body = queue[a:b if b > 0 else len(queue)]
    out = {}
    for m in re.finditer(rf'^({N})\. \*\*.*?(?=^{N}\. \*\*|\Z)', body, re.S | re.M):
        out[int(m.group(1))] = m.group(0).rstrip('\n')
    return out


def queue_mark(text):
    """`'whole'`, `'scoped'` or None: the queue's own mark on an item, read
    in the first parenthesis after its bold headline (`(rules; scoped; …)`,
    `(structure; **whole**; …)`). DECISIONS 133 §2: the mark decides the
    lane gate's widening before the kind does. Item 4204 was marked whole,
    went out on a start lane's filters with `--no-widen`, and its eight
    reds were the booking gate's to find; six residue lanes on scoped
    items skipped nothing (the pass of 2026-11-14)."""
    m = re.search(r'\*\*.*?\*\*\s*\((.*?)\)', text, re.S)
    if not m:
        return None
    # A comma separates the words too: the pass of 2026-11-16 wrote 4291 as
    # `(a rules item, whole; …)` and a split on `;` alone read no mark, so
    # its brief went out scoped (`--no-widen`) on an item marked whole.
    words = [w.strip() for w in re.split(r'[;,]', m.group(1))]
    if '**whole**' in words or 'whole' in words:
        return 'whole'
    if 'scoped' in words:
        return 'scoped'
    return None


def open_items(queue):
    """`[(number, headline)]`, the bold opening of each open item."""
    out = []
    for n, text in open_items_text(queue).items():
        head = re.search(r'\*\*(.*?)\*\*', text, re.S)
        out.append((n, ' '.join(head.group(1).split()) if head else ''))
    return out


# A Rust source with its comments, strings and char literals blanked, so a
# brace or a `fn` inside one is not read. The lookaheads are for speed alone.
RUST_NOISE = re.compile(r'(?=[/"\'br])(?://[^\n]*|/\*(?:[^*]|\*(?!/))*\*/|b?r(#*)"[\s\S]*?"\1'
                        r'|b?"(?:\\[\s\S]|[^"\\])*"'
                        r"|b?'(?:\\(?:u\{[0-9a-fA-F]*\}|x..|.)|[^'\\\n])')")
RUST_TOKEN = re.compile(r'(?=[m{}#f])(?:\bmod\s+([A-Za-z_]\w*)\s*\{|(\{)|(\})|#\s*\[\s*(test|ignore)\b'
                        r'|\bfn\s+([A-Za-z_]\w*))')
PATH_MOD = re.compile(r'#\[path\s*=\s*"([^"]+)"\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+([A-Za-z_]\w*)\s*;')
# A `macro_rules!` whose arm repeats `$($NAME:ident ...)` and writes
# `#[test] fn $NAME` (`diff::audit`'s `audited!`): each entry of its
# invocations is a test, named by the ident that opens the entry.
TEST_MACRO = re.compile(r'macro_rules!\s*([A-Za-z_]\w*)\s*\{\s*\(\s*\$\(\s*\$(\w+)\s*:\s*ident'
                        r'(?:(?!macro_rules!)[\s\S])*?#\s*\[\s*test\s*\]\s*fn\s+\$\2\b')


# One whose arm repeats `$($NAME:ident ...)` and writes `mod $NAME { ... }` (`diff::held_all`'s `batteries!`): each
# entry is a module of that name, and the tests in it stand under it and nowhere else.
MODULE_MACRO = re.compile(r'macro_rules!\s*([A-Za-z_]\w*)\s*\{\s*\(\s*\$\(\s*\$(\w+)\s*:\s*ident'
                          r'(?:(?!macro_rules!)[\s\S])*?(\bmod\s+\$\2\s*\{)')


def modules_written(clean):
    """`clean` with each `MODULE_MACRO`'s module written out where it is invoked, an entry each."""
    for m in reversed(list(MODULE_MACRO.finditer(clean))):
        depth, end = 1, m.end()
        while depth and end < len(clean):
            depth += {'{': 1, '}': -1}.get(clean[end], 0)
            end += 1
        body = clean[m.end():end]
        clean = clean[:m.start(3)] + clean[end:]
        clean = re.sub(rf'\b{m[1]}!\s*\{{([^{{}}]*)\}}', lambda call: ' '.join(
            f'mod {entry} {{{body}' for entry in re.findall(r'(?:^|[,;])\s*([A-Za-z_]\w*)\s*:(?!:)', call[1])), clean)
    return clean


def module_of(path, crate):
    """The module path cargo prints a test file's tests under, crate left out:
    `src/a/b.rs` and `src/a/b/mod.rs` are `a::b`; `lib.rs`, `main.rs`, a
    `src/bin/` file and a `tests/` file are their binary's root."""
    rel = path.relative_to(crate)
    parts = list(rel.with_suffix('').parts)
    if parts[0] == 'tests' or parts[:2] == ['src', 'bin']:
        return []
    parts = parts[1:]
    if parts and parts[-1] in ('lib', 'main', 'mod'):
        parts = parts[:-1]
    return parts


def file_tests(text, prefix):
    """`{full test name: ignored?}` for a file's `#[test]` fns, named the way
    `cargo test -- --list` prints them: the file's module path, every inline
    `mod NAME {` enclosing the fn, the fn."""
    return dict(_file_tests(text, tuple(prefix)))


@functools.lru_cache(maxsize=None)
def _file_tests(text, prefix):
    prefix = list(prefix)
    clean = modules_written(RUST_NOISE.sub(' ', text))
    out, stack, depth, test, ignored = {}, [], 0, False, False
    for m in RUST_TOKEN.finditer(clean):
        if m.group(1):
            depth += 1
            stack.append((m.group(1), depth))
        elif m.group(2):
            depth += 1
        elif m.group(3):
            if stack and stack[-1][1] == depth:
                stack.pop()
            depth -= 1
        elif m.group(4):
            test, ignored = test or m.group(4) == 'test', ignored or m.group(4) == 'ignore'
        else:
            if test:
                name = '::'.join(prefix + [n for n, _ in stack] + [m.group(5)])
                out[name] = out.get(name, False) or ignored
            test = ignored = False
    for macro, _ in TEST_MACRO.findall(clean):
        for call in re.finditer(rf'\b{macro}!\s*\{{([^{{}}]*)\}}', clean):
            for entry in re.findall(r'(?:^|;)\s*([A-Za-z_]\w*)\s*:(?!:)', call.group(1)):
                out.setdefault('::'.join(prefix + [entry]), False)
    return out


# `#[cfg(all(test, feature = "seam-count"))] mod held_seams;` — a module
# behind a cargo feature is in no gate's build, so its tests are no filter's
# matches (the pass of 2026-11-25, DECISIONS 157 §8: items 4608 and 4618 were
# briefed with `held_seams`, and each lane's first gate exited 2 or ran
# nothing on it).
FEATURE_MOD = re.compile(r'#\[cfg\([^\]]*\bfeature\s*=[^\]]*\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;')


@functools.lru_cache(maxsize=None)
def test_fns(crates=None):
    """`{full test name: ignored?}` over the workspace's sources — the names
    `cargo test -- --list` prints, which a lane gate's `--tests` filter
    matches as a substring, and whether each is `#[ignore]` (Loop 3227:
    three briefs named `battery_measure`, which is, and a lane gate exited
    2 on it). A `#[path = ...] mod NAME;` file is named under `NAME` too.
    Read from the source, not from `cargo test -- --list` (Loop 3818: 0.6 s
    against 2.6 s on a built release tree, and minutes on one cargo would
    rebuild); on 2026-11-04 it held all 5,303 names that list printed, the
    doctests aside, and 1,447 more (a `#[path]` file under its own path too,
    a debug-only test), which can only let a filter through."""
    crates = [ROOT / c for c in crates] if crates else sorted(p for p in (ROOT / 'crates').iterdir() if p.is_dir())
    out, gated = {}, set()
    for crate in crates:
        for path in sorted(list((crate / 'src').rglob('*.rs')) + list((crate / 'tests').glob('*.rs'))):
            text = path.read_text(errors='replace')
            mod = module_of(path, crate)
            gated.update('::'.join(mod + [name]) for name in FEATURE_MOD.findall(text))
            for name, ign in file_tests(text, mod).items():
                out[name] = out.get(name, False) or ign
            for target, alias in PATH_MOD.findall(text):
                other = (path.parent / target).resolve()
                if other.is_file():
                    for name, ign in file_tests(other.read_text(errors='replace'), mod + [alias]).items():
                        out[name] = out.get(name, False) or ign
    return {name: ign for name, ign in out.items()
            if not any(name.startswith(g + '::') for g in gated)}


SIM_CRATE = 'sim'


def crate_tests():
    """`{crate: test_fns of that crate alone}` for every crate of the
    workspace — what says which crate's binaries a filter's matches run in
    (Loop 3823); `release_gate.py` reads the same."""
    return {p.name: test_fns((str(p.relative_to(ROOT)),))
            for p in sorted((ROOT / 'crates').iterdir()) if p.is_dir()}


def sim_only(tests, by_crate):
    """The filters whose every live match is a test of `crates/sim` — none
    elsewhere, at least one there (Loop 3823). A lane gate that leaves the
    sim crate to the booking gate (`sim_crate_left`, Loop 3653) runs none
    of their tests; one that matches nothing anywhere is not among them."""
    return only_in(tests, by_crate, SIM_CRATE)


def only_in(tests, by_crate, crate):
    """The filters whose every live match is a test of `crate` — the rule
    `sim_only` reads for the sim crate and `release_gate.py` for the client
    (`client_crate_left`, DECISIONS 132 §6)."""
    def live(c, t):
        return any(t in n and not ignored for n, ignored in by_crate.get(c, {}).items())
    return [t for t in tests if live(crate, t)
            and not any(live(c, t) for c in by_crate if c != crate)]


# A held-out row's lane (the pass of 2026-12-10, DECISIONS 181 §2). Two
# lanes each land a rule and the rows part on the merged tree where the rules
# meet: row 140 turned gate-5148-5146 red after 108 minutes, and the driver
# re-pinned rows 40 and 132 by hand (`19bab438b`). And a row that comes whole
# or ends on its own tick moves `GAME_END`, which turned three lane gates red
# after a whole release step (items 5132, 5146, 5149), and a battery's first
# leaf moves `SPENT` (`a_battery_with_a_row_s_leaf_test_is_spent`, item
# 5134). So a row's brief names every battery the scoreboard reads open, the
# game-end count and the batteries' own list guards, itself. **And the
# diplomacy walks** (the pass of 2026-12-12, DECISIONS 184 §3): they are the
# one family outside the batteries that pins a walk short of its game's end,
# so a right rule moves it. Item 5213's bell rule took run1646's word 5704 ->
# 6080, its lane gate never ran the module, and `gate-book-5213` was red
# after 47.8 minutes. Twenty-one tests, about eighty seconds.
# **Not `game_end::` and not `coverage::`, since DECISIONS 197 §2** (item
# 5363): the two were about 40 % of a parity lane's library CPU (item 5343)
# and one lane gate in 36 was red on either. The lane gate keeps
# `game_end::` itself where the branch can move it (`release_gate.py`'s
# `game_end_moves`: a row taken whole, a game ended otherwise, `game_end.rs`
# edited); a row moves no coverage window, and a lane that reads a new key
# names `coverage::` itself. The booking gate runs both on every merge.
ROW_ITEM = re.compile(r'\*\*Parity held out, [\w-]+: row')
OPEN_LINE = re.compile(r'^Parity held out, ([\w-]+): (\d+) of (\d+) whole', re.M)
ROW_TESTS = ('a_battery_', 'diplomacy_take::')
# A row's item the driver heads by its row alone (`**Row 2015: a defeated
# leader's queue ...**`, the tranche of 2026-12-22): its lane lands the leaf
# test that spends the battery, and items 5532 and 5539 never ran the test
# that says so. It reads source and costs nothing; the rest of `ROW_TESTS`
# and the open batteries stay the driver's to name for such an item.
ROW_HEAD = re.compile(r'^\d+\. \*\*Row \d+\b')
# The two tests a row's leaf turns red (the pass of 2026-12-29): the list's own, and `handlers::BEFORE`'s,
# whose first take moves when the battery folds. An item whose title names its rows after its rule (`…:
# rows 2086 and 2087`, item 5745) is a row's as much as one that opens with them.
SPENT_TEST = 'a_battery_with_a_row_s_leaf_test_is_spent'
BEFORE_TEST = 'the_kinds_entered_before_a_first_parting_are_the_pinned_ones'
# The third is `PLACES_TEST`, the leaves' registry: untimed it runs in every lane, and the re-timing that times it
# would leave a leaf with no line in `LEAVES` green in a row's own gate (the pass of 2026-12-30, fifty-sixth).
# An item that stands on a leaf: a row's, or one whose count is a parting
# moved (`first parting, 7,901 → the next`). Its brief carries the seams
# print: item 5559's went out `--no-seams`, and its leaf stood on a seam the
# code named (the pass of 2026-12-23). A refusal and not a `--field` print,
# since the queue names the leaf in prose, no key a tool can read off it.
LEAF_ITEM = re.compile(r'first\s+parting|(?:→|->)\s+the\s+next\b')


def on_a_leaf(item_text):
    return bool(ROW_ITEM.search(item_text) or ROW_HEAD.match(item_text) or LEAF_ITEM.search(item_text))


# The kind's own filters a row's brief does not add (DECISIONS 197 §2); the
# residue and chapter kinds keep them for a widening (parked 1623).
ROW_LEAVES = ('coverage::',)


def open_batteries(queue):
    """The ordinals of the batteries the queue's scoreboard reads open, in
    the file's order (`Parity held out, eighteenth: 6 of 8 whole`)."""
    return [o for o, n, m in OPEN_LINE.findall(queue) if int(n) < int(m)]


def row_filters(item_text, queue):
    """What a row's lane gate names beside the driver's own, or nothing for
    an item that is no row's."""
    if not ROW_ITEM.search(item_text):
        return []
    # The module's name: `twenty-first` is `held_twenty_first` (the tranche
    # of 2026-12-11, items 5194 to 5196 refused at the hyphen).
    fns = test_fns()
    of = [battery_filter(o.replace('-', '_'), fns) for o in open_batteries(queue)]
    return [f for f in of if f] + list(ROW_TESTS)


def battery_filter(name, fns):
    """The filter an open battery's own tests answer to, or None where the source has none of it: its module, and
    from the forty-seventh, which is rows of data and has no module (DECISIONS 223 §3), its readers' in `held_all`.
    One made of the ordinal alone matched no test, and `filters` refused every row lane's brief on it."""
    for f in (f'held_{name}::', f'held_all::{name}::'):
        if any(f in n and not ignored for n, ignored in fns.items()):
            return f
    print(f"note: the {name.replace('_', '-')} is open and no test of the source is its own: neither held_{name}:: nor "
          f'held_all::{name}:: matches one, so this gate names none', file=sys.stderr)
    return None


def filters(kind, tests, row=False):
    """The lane gate's `--tests` for a brief: what the commander names,
    and the kind's own always among them (1623: 1611's lane gate never ran
    the coverage pins its widening moved, and the booking gate was red),
    less `ROW_LEAVES` for a row's (DECISIONS 197 §2) unless the commander
    names one. A filter that matches no test is refused (3818), and so is
    one whose every matching test is `#[ignore]` (3227)."""
    tests = [t for t in (tests or ()) if t]
    if kind in WHOLE:
        if tests:
            raise ValueError(f"a {kind} lane gates --lane --whole, every test: it names no --tests "
                             f"({' '.join(tests)}) (Loop 4022)")
        return []
    if kind not in NO_WORD and not tests:
        raise ValueError("a word's brief names its lane gate's filters: --tests FILTER [FILTER ...]")
    fns = test_fns()
    for t in tests:
        hits = [n for n in fns if t in n]
        if not hits:
            raise ValueError(f"--tests {t} matches no test in the workspace: the lane gate exits 2 on it "
                             "(Loop 3818); name a test or a module that has one")
        if all(fns[n] for n in hits):
            raise ValueError(f"--tests {t} matches only #[ignore] tests ({', '.join(sorted(hits))}): "
                             "the lane gate exits 2 on it; name a live test, or say the measurement is by hand")
    # Loop 3823: a note, not a refusal — 3819's first lane gate exited 2 on
    # `map_lakes` and `terrain_groups`, its branch touching no sim path; the
    # gate now drops such a filter there and names it.
    for t in sim_only(tests, crate_tests()) if tests else ():
        print(f'note: --tests {t} matches tests in crates/sim only; moot on a lane that touches '
              'no sim path (Loop 3823)', file=sys.stderr)
    return tests + [t for t in ALWAYS_TESTS[kind] if t not in tests and not (row and t in ROW_LEAVES)]


def run_numbers(text):
    """The run numbers a text names: `run423`, `run 423`, `--runs 423`."""
    return set(re.findall(r'\brun ?(\d{3,4})\b', text))


def filed_runs(runs_text):
    """The run numbers `docs/RUNS.md` holds a section for (`## run1578 —`;
    a twin's letter is its number's)."""
    return set(re.findall(r'(?m)^## run(\d+)', runs_text))


def reserved_once(item, runs, note, briefs, filed=()):
    """Loop 3176: a run number is reserved by `--runs` and nowhere else.
    A note that names a run the list does not carry is refused — two
    notes offered run 923 "if needed" and a third brief reserved it — and
    a run another item's brief on the box names is refused. **A filed run
    is a reference** (the pass of 2026-11-14, second; items 4231, 4234): a
    note may name one, and `--runs` refuses it, since a reservation is a
    number no capture has."""
    mine = {re.sub(r'\D', '', r) for r in runs}
    taken = sorted(mine & set(filed))
    if taken:
        raise ValueError(f"run{', run'.join(taken)} is a filed capture (docs/RUNS.md): --runs reserves "
                         "a number no capture has; name a filed run in the note")
    loose = run_numbers(note) - mine - set(filed)
    if loose:
        raise ValueError(f"the note names run {', '.join(sorted(loose))} and --runs does not: "
                         "a note's run goes through --runs (Loop 3176)")
    for name, text in sorted((briefs or {}).items()):
        if re.search(rf'(?<!\d){item}(?!\d)', name):
            continue  # the item's own earlier brief
        for line in text.splitlines():
            if 'Run numbers' not in line:
                continue
            taken = run_numbers(line) & mine
            if taken:
                raise ValueError(f"run{', run'.join(sorted(taken))} is reserved by {name}; "
                                 "a run number is reserved once (Loop 3176)")


def landed_items(journals):
    """The items whose story is written: `docs/journal/<date>-item-<N>.md`
    reaches this tree at the lane's merge and at nothing sooner."""
    return {m.group(1) for name in journals for m in [re.search(r'-item-(\d+)\.md$', name)] if m}


def standing(briefs, landed):
    """The briefs whose lanes are still out. **A reservation ends with its
    lane** (the pass of 2026-12-17): the driver's directory keeps every
    `brief*.md` it ever composed, so item 5289's brief held run2490 after
    5289 had landed and refused item 5295's spawn until the driver moved
    the file aside by hand. A brief that names no item in its file name
    stands, as before."""
    return {name: text for name, text in (briefs or {}).items()
            if not set(re.findall(r'\d+', name)) & set(landed)}


LANE_FLAG = re.compile(r'(?<![\w-])--lane(?![\w-])')


def note_gates_run(note):
    """Loop 3489: `release_gate.py --lane` with neither `--tests` nor
    `--whole` is refused by the gate (exit 2), so a note that briefs one
    hands the lane a gate that cannot run — and a lane whose item moved no
    test ran the booking gate, which forgives nothing. A gate line is read
    as one inline code span (which may wrap) or, outside code, one line."""
    spans = re.findall(r'`([^`]+)`', note)
    spans += re.sub(r'`[^`]*`', ' ', note).splitlines()
    for span in spans:
        if LANE_FLAG.search(span) and '--tests' not in span and '--whole' not in span:
            line = ' '.join(span.split())
            raise ValueError(f"the note's gate `{line}` names --lane with neither --tests nor --whole, "
                             'and the gate refuses it (exit 2): a lane whose item moves no test gates '
                             'with --lane --whole (Loop 3489)')


# What the tranche's own lanes wrote under `## For the Loop` (the pass of
# 2026-12-08, DECISIONS 180 §4). A journal is read by the pass, a day later;
# a lane briefed an hour after a landing reads none of them. Item 5127 wrote
# the poke that takes `step4.py` past `find_upath`'s static guard at 17:07
# and item 5130's tick stopped there at 19:30, its landing a first act; item
# 5122 spent two runs on `adler_solve.py`'s `SOLVE` prefix and item 5124
# found it again. The lines ride every brief through the next pass and until
# the tranche after it has written past the size, newest first.
LOOP_NOTES_CHARS = 3000
LOOP_SECTION = re.compile(r'^## For the Loop[^\n]*\n(.*?)(?=^## |\Z)', re.S | re.M)
NOTHING = re.compile(r'^[-*\s]*none\.?$', re.I)


def loop_notes(journals):
    """`[(item, line)]`, newest item first: each bullet or paragraph a
    journal wrote under `## For the Loop`, on one line. `journals` is
    `{file name: text}`; a section that says `none` gives nothing."""
    out = []
    for name, text in journals.items():
        m, n = LOOP_SECTION.search(text), re.search(r'item-(\d+)\.md$', name)
        if not (m and n):
            continue
        entries, current = [], []
        for line in m.group(1).splitlines() + ['']:
            if not line.strip() or line.startswith('- '):
                if current:
                    entries.append(' '.join(current))
                current = [line[2:].strip()] if line.startswith('- ') else []
            else:
                current.append(line.strip())
        out += [(int(n.group(1)), e) for e in entries if e and not NOTHING.match(e)]
    return sorted(out, key=lambda row: -row[0])


EMPTY_TREE = '4b825dc642cb6eb9a060e54bf8d69288fbee4904'


def tranche_journals(root=ROOT):
    """`{file name: text}` for the journals added since the commit of the
    pass record **before the newest**: this tranche's and the one the last
    pass closed. Empty when no record was added. The carry began at the
    newest record until the pass of 2026-12-11 (DECISIONS 183 §7): the first
    lanes after a pass then read none of what the lanes before it wrote on
    the same rows, and the pass copies no line into the frame. `loop_lines`
    cuts newest first, so the older tranche leaves as this one writes."""
    sys.path.insert(0, str(ROOT / 'tools'))
    import handover
    shas = subprocess.run(['git', 'log', '--diff-filter=A', '--format=%H', '-2', 'HEAD', '--',
                           handover.PASS_RECORDS], cwd=root, capture_output=True, text=True).stdout.split()
    if not shas:
        return {}
    sha = shas[1] if len(shas) > 1 else EMPTY_TREE
    names = subprocess.run(['git', 'diff', '--name-only', '--diff-filter=A', sha, 'HEAD', '--', 'docs/journal'],
                           cwd=root, capture_output=True, text=True).stdout.split()
    return {Path(n).name: (Path(root) / n).read_text() for n in names if (Path(root) / n).is_file()}


def loop_lines(notes, ceiling=LOOP_NOTES_CHARS):
    """The section's bullets, newest first, cut at `ceiling` characters with
    the count left out named."""
    lines, used = [], 0
    for k, (item, text) in enumerate(notes):
        line = f'- {item}: {text}'
        if lines and used + len(line) > ceiling:
            lines.append(f'- … {len(notes) - k} older line(s), in the journals of the items before {item}')
            break
        lines.append(line)
        used += len(line)
    return lines


# What a brief may send a lane to read, in tokens (bytes / 4), before its
# first probe (the pass of 2026-12-23). Items 5531 and 5564 came to their
# first builds at 165 k and 143 k of context against marks of 100 k and 90 k.
READING_CEILING = 40_000
SECTION = r'§\s*(\d+(?:\.\d+)*)'
# `docs/X.md`, `docs/X.md`'s backticks closed, or the bare `RECGAME` an item
# writes, then the sections it cites: `§214.7`, `§120.2, §127 and §128`.
CITED = re.compile(r'(?<![\w/.-])(?P<path>(?:~?/|docs/|tools/|crates/)[\w./-]+\.\w+|[A-Z][A-Z_]+(?:\.md)?)`?'
                   rf'(?P<at>,?\s*{SECTION}(?:(?:,|;|\s+and|\s+to|,\s+and)\s+{SECTION})*)?')
HEADING = re.compile(r'^(#{2,6}) §?(\d+(?:\.\d+)*)[.:]?\s', re.M)


def section_text(text, number):
    """Section `number` of a document with its subsections, or None."""
    heads = list(HEADING.finditer(text))
    for i, h in enumerate(heads):
        if h.group(2) == number:
            end = next((x.start() for x in heads[i + 1:] if not x.group(2).startswith(number + '.')), len(text))
            return text[h.start():end]
    return None


def cited(text):
    """`[(path, section or None)]` a text names, in order, each once: a
    document in capitals with no section and no `.md` is a word, not a file."""
    out = []
    for m in CITED.finditer(text):
        path, at = m.group('path'), re.findall(SECTION, m.group('at') or '')
        if path[0].isupper():
            if not at and not path.endswith('.md'):
                continue
            path = f"docs/{path.removesuffix('.md')}.md"
        out += [(path, n) for n in at] or [(path, None)]
    return list(dict.fromkeys(out))


def reading(kind, read, item_text, note, root=ROOT):
    """`([(what, tokens)], [what is not counted, and why])` for a brief.

    Counted: the queue's handoff, `docs/METHOD.md` for its kinds, every
    `--read` (whole where it names no section), and each section or journal
    the item or the note cites. A document those two name with no section
    is said and not counted: a lane greps it. So is a section
    that is not on the tree, most often the lane's own to write. A tool or a
    source they name is neither."""
    rows, left, seen = [], [], []

    def take(path, number, told):
        name = path + (f' §{number}' if number else '')
        file = Path(path).expanduser() if path[0] in '~/' else Path(root) / path
        # A section inside one already counted is not read twice.
        if any(path == p and (n is None or number == n or (number or '').startswith(n + '.')) for p, n in seen):
            return
        if not told and not path.startswith('docs/'):
            return  # a tool or a source the item works on, not a page it is sent to
        if not file.is_file():
            left.append(f'`{name}`: no such file here')
            return
        text = file.read_text(errors='replace')
        if number:
            text = section_text(text, number)
            if text is None:
                left.append(f'`{name}`: no such section yet')
                return
        size = len(text.encode()) // 4
        if number is None and not told and not path.startswith('docs/journal/'):
            left.append(f'`{name}`: {size:,} whole, named with no section')
            return
        seen.append((path, number))
        rows.append((name, size))
    queue = Path(root) / 'docs/QUEUE.md'
    if queue.is_file():
        rows.append(('docs/QUEUE.md, its handoff', len(queue.read_text().split('\nScoreboard:')[0].encode()) // 4))
    seen.append(('docs/QUEUE.md', None))
    if kind in METHOD_KINDS:
        take('docs/METHOD.md', None, True)
    told = [(c, True) for r in read for c in cited(r) or [(r.strip('`'), None)]]
    named = [(c, False) for c in cited(item_text + '\n\n' + note)]
    # Shorter section numbers first within each, so `§214` holds `§214.7`.
    for (path, number), is_told in (sorted(told, key=lambda c: len(c[0][1] or ''))
                                    + sorted(named, key=lambda c: len(c[0][1] or '~~~~'))):
        take(path, number, is_told)
    return rows, left


def reading_lines(rows, left, over='', ceiling=READING_CEILING):
    """The brief's own lines for `reading`'s answer; past the ceiling with
    no reason given, a refusal that names the dearest."""
    total = sum(n for _, n in rows)
    if total > ceiling and not over:
        dear = '; '.join(f'{what} {n:,}' for what, n in sorted(rows, key=lambda r: -r[1])[:4])
        raise ValueError(f'the brief sends its lane to {total:,} tokens of reading, past {ceiling:,}: {dear}. Name the '
                         'section a lane needs in place of the whole, or say why with --reading-over "<why>"')
    out = [f'**The reading above and in the item and the note, priced** (bytes / 4): {total:,} tokens in all.', '']
    out += [f'- `{what}`: {n:,}' for what, n in rows]
    if left:
        out += ['- Not counted, to grep and not to read through: ' + '; '.join(left) + '.']
    if total > ceiling:
        out += [f'- **Past the {ceiling:,} a brief may ask, and why**: {over}']
    return out


# "read, not run", "read and not run", "All read, not run", "none run": the
# queue's spellings, over a line's wrap (DECISIONS 212 §3).
# And a first act that is the run itself: "the first act is which gate" (item 5567, seated unrun on
# 2026-12-25), "runs the search", "names the pass". "The first act is the lister" is an instrument's.
UNRUN = re.compile(r'\b(?:not|none)\s+run\b|\bthe\s+first\s+act\s+(?:is\s+which|runs|names)\b', re.I)
# Whose run (the pass of 2026-12-29): item 5739 was refused over "Ours, read, not run", the original run
# 308 of 308 in the line before. The words are ours' where their clause opens with ours, says no more ahead
# of them than "read", and names neither the original nor theirs before it ends. "which ours never does:
# read, not run" (5574) is of the original's arm, and refuses.
OURS_UNRUN = re.compile(r"(?:^|[.;:(\u2014]\s*)(?:ours'?|our)(?:\s+side)?(?:\s+is)?,?"
                        r'(?:\s+(?:both\s+)?read(?:\s+once)?,?(?:\s+(?:and|but))?)?\s+$', re.I)
THEIRS = re.compile(r'\b(?:the\s+original|theirs)\b', re.I)


def of_ours(text, m):
    """Whether `UNRUN`'s match `m` is a `not run` said of ours alone."""
    rest = re.match(r'[^.;:]*', text[m.end():]).group(0)
    return bool(m.group(0).lower().endswith('run') and OURS_UNRUN.search(text[:m.start()]) and not THEIRS.search(rest))


def unrun_lines(item, text, why=''):
    """The brief's line for an item seated though its paragraph says it was
    not run, or gives its lane the run as a first act; with no reason
    given, a refusal that quotes the words. The rule is of the original's
    run, so a sentence about ours alone (`of_ours`) is none."""
    m = next((m for m in UNRUN.finditer(text) if not of_ours(text, m)), None)
    if not m:
        return []
    if not why.strip():
        words = ' '.join(text[max(0, m.start() - 60):m.end() + 40].split())
        raise ValueError(f'item {item} says it was not run, or that its first act is the run: "… {words} …". '
                         'A row the original was never run on is run before its item is seated, by whoever mints it (DECISIONS 212 §3): run it and write what it '
                         'answered into the item, or say why with --unrun "<why>"')
    return ['**Seated though the item says it was not run, or leaves the run to its first act** (DECISIONS 212 §3): '
            + why.strip(), '']


TITLE = re.compile(r'\d+\. \*\*(.*?)\*\*')
TITLE_ROWS = re.compile(r'\brows? (\d{2,4}\b(?:(?:, | and |, and | to )\d{2,4}\b(?!,\d))*)', re.I)


def titled_rows(item_text):
    """The rows an item's title names (`rows 2062 and 2063`, `rows 2072 to
    2075`: item 5723's four read as one, and its siblings' briefs said "no
    item" of three)."""
    title, out = TITLE.match(' '.join(item_text.split())), set()
    for run in TITLE_ROWS.findall(title.group(1) if title else ''):
        for a, b in re.findall(r'(\d+)(?: to (\d+))?', run):
            out |= set(range(int(a), int(b) + 1)) if b else {int(a)}
    return out


WINDOW = 250  # a window's states past its parting (`tools/pass_takes.sh`)


def runs_said(text):
    """`{'run3062', …}` a paragraph names, a span (`run3055 to run3062`) whole."""
    spans = re.findall(r'\bruns? ?(\d{3,4}) to (?:run ?)?(\d{3,4})\b', text)
    return {f'run{n}' for n in run_numbers(text)} | {f'run{n}' for a, b in spans for n in range(int(a), int(b) + 1)}


def two_takes(item, items, partings, roots, why=''):
    """The brief's lines on a row's leaf: the item's paragraph names two takes
    of the original that agree through the row's first parting, its scored
    take one of them, or this refuses (the pass of 2026-12-29). Row 2087's
    second leaf, 18,982, was the odd take's own (run3062); three files of 190
    played twice have one. `partings` is `book.row_partings`: a row whole, or
    in no battery, asks nothing."""
    import takes_agree
    text = ' '.join(items[item].split())
    said, refused, agreed = runs_said(text), [], []
    rows = [n for n in sorted(titled_rows(items[item])) if n in partings]
    held = list(takes_agree.receipts(roots)) if rows else []
    for row in rows:
        run, state = partings[row]
        sha, rcx = next(((s, name) for d, s, name in held if d.name == run), (None, "the row's file"))
        others = sorted({d.name for d, s, _ in held if s == sha and d.name != run}) if sha else []
        verdict = {o: takes_agree.through(run, o, state, roots) for o in others}
        good = [o for o in others if verdict[o][0] == 'agree']
        named = [o for o in good if o in said]
        if named and run in said:
            agreed.append(f'row {row}, {run} and {named[0]} agree through state {state:,}')
            continue
        odd = [f'{o} part on state {verdict[o][1]:,}' for o in others if verdict[o][0] == 'part']
        if good:
            refused.append(f'row {row} parts on state {state} and its paragraph does not say its witnesses: name both, '
                           f'{run} and {good[0]}, which agree through it')
        elif odd:
            refused.append(f"row {row} parts on state {state} and one of its takes is odd: {run} and {' and '.join(odd)}. "
                           f'A third take of {rcx} decides, whole, and the row is scored on one of the two that agree')
        else:
            refused.append(f'row {row} parts on state {state} and one take of the original is its witness, {run}'
                           + ('' if sha else ' (no receipt of it is on this machine)')
                           + f'. Make the second, the window its print needs: {rcx}, --end-frame {state + WINDOW}, every '
                             f"line's ranges from four states before (RNG_FROM={max(state - 4, 0)}), a line of `takes.tsv` for "
                             f'`tools/pass_takes.sh`; then `takes_agree.py {run} <it> --through {state}`, and name both')
    if refused and not why.strip():
        raise ValueError(f'item {item}: ' + '; '.join(refused) + '. A leaf is seated where two takes of the original agree '
                         'through its first parting, or say why not with --one-take "<why>"')
    out = [f"**The leaf's two takes**: {'; '.join(agreed)} (`tools/takes_agree.py --through`).", ''] if agreed else []
    if refused:
        out += [f'**Seated on one take of the original**, and why: {why.strip()}. What it wants: {"; ".join(refused)}.', '']
    return out


# Item 5725's lane was told by the driver to leave the lists to the booking,
# and its fifth gate stopped at `offline` on them (2026-12-28).
CLOSE_IS_THE_LANE_S = ("**The close is the lane's and never the booking's**: a word that leaves these lists to the driver "
                       'is answered with this line. `python3 tools/explore/test_book.py` says in seconds, on your merged '
                       "tree, whether it is owed; the queue's lines stay the driver's")


def close_lines(item, items, batteries, owed):
    """What a row item's battery owes at its close (the pass of 2026-12-27):
    lane 5673 landed the forty-second's last row, and its second gate was red
    on `release_gate.py`'s two lists. `batteries` is `book.battery_rows`,
    `owed(rows)` the paragraph `book.py --check` prints once `rows` are whole.
    **A battery with rows open in other lanes is said too**, as what the last
    to land owes: 5673 was seated with two others' rows open and was last."""
    mine, out = titled_rows(items[item]), []
    for module, rows in batteries.items():
        still = {n for n, whole in rows.items() if not whole}
        said = owed(still) if mine & still else []
        if not said:
            continue
        left = sorted(still - mine)
        if left:
            whose = {n: next((i for i, text in items.items() if i != item and n in titled_rows(text)), None) for n in left}
            named = ', '.join(f'{n} ({"item " + str(whose[n]) if whose[n] else "no item"})' for n in left)
            head = (f'**The last lane of `{module}` to land closes it, and it may be yours**: beside your rows {named} '
                    f'{"is" if len(left) == 1 else "are"} open. Where every row reads whole on your tree after a '
                    '`ccc update`, this is yours to write before the gate that follows')
        else:
            head = (f'**Your rows are the last open of `{module}`**: once they are whole the battery closes, and this is '
                    'yours to write before your first gate')
        out += ['', "## The battery's close", '', f'{head} (the offline step is red until it is): ' + ' '.join(said) + '. '
                + CLOSE_IS_THE_LANE_S + '.']
    return out


def spent_lines(item, items, batteries, unspent):
    """That a row item's lane adds its battery to `SPENT` itself (the pass of
    2026-12-28). `unspent` is `book.unspent`: a battery no leaf has been read
    off on the base, and the line the list takes. Every lane with a row of it
    is told the same bytes, since two identical additions merge clean and a
    lane told to leave the line to another (5707) is red at its own gate."""
    mine, out = titled_rows(items[item]), []
    for module, entries in unspent.items():
        if not any(n in mine and not whole for n, whole in batteries.get(module, {}).items()):
            continue
        out += ['', '## The battery is spent by your leaf', '',
                f'No leaf has been read off `{module}` on your base. The commit that lands your `row_<N>_s_…` test, or a '
                f'row whole, adds the battery to `SPENT` in `crates/rondata/src/diff/held_out.rs` **yourself**, as the '
                f"list's last line: `{SPENT_TEST}` is red without it, and red on the line with no leaf beside it. Write "
                'exactly this and no word in the comment above the list:', '', '```', *entries, '```', '',
                'Any other lane on this battery adds the same bytes, and two identical additions merge clean: never '
                'leave it to that lane or to the booking.', '',
                # Items 5744 and 5745 (2026-12-29) met it at the gate, one stopped and one red.
                f'**`BEFORE` in `crates/rondata/src/diff/handlers.rs` moves in the same commit**: the line puts the '
                "battery's takes ahead of the open batteries' in `scored_takes`, so a kind of order's first take can "
                f'change while its two counts stand. `{BEFORE_TEST}` prints the rows as they are now (`zsh '
                f'tools/check.sh test --release -p rondata -- {BEFORE_TEST}`, a release test and none of the reflex\'s): re-pin '
                'the first take where it differs, before your gate. A row scored on a take that is new wants that take\'s line in '
                '`~/ron-golden/order-handlers.tsv` too, by `tools/trace/handlers.py` over it alone, appended: other '
                'trees read that file.']
    return out


# Where a battery's leaf tests stand from the forty-seventh on (the pass of 2026-12-29; item 5784): under a line of
# its row's own in `held_leaves.rs`, never appended to `held_out.rs`, where three lanes' leaves conflicted at every
# merge. A row has the line twice there, in the table `LEAVES` and in `tests`, and no battery is asked for a module.
# The line is `// row <N>'s leaves`: a battery's tables hold a bare `// row <N>` over each entry already.
PLACES_TEST = 'a_battery_s_leaf_tests_are_registered_by_their_rows'
LEAVES_RS = 'crates/rondata/src/diff/held_leaves.rs'
# Both of the queue's spellings: item 5746 was `to be declared`, its rows inside a sentence; 5766 is `declared`, and
# its `Rows` open one. The second was laid no line, and nothing said so (the pass of 2026-12-30, fifty-sixth).
DECLARES = re.compile(r'\d+\. \*\*Parity held out, ([\w-]+), (?:to be )?declared\b')
DECLARED_ROWS = re.compile(r'\brows (\d{4}) to (\d{4})\b', re.I)


def row_marks(rows):
    return [f"    // row {row}'s leaves" for row in rows]


def leaf_lines(item, items, batteries, source):
    """Where a row item's leaf test goes. `source` is `held_leaves.rs`' text:
    a row it holds no line of (the forty-sixth's and before) says nothing."""
    whole = {n for rows in batteries.values() for n, is_whole in rows.items() if is_whole}
    here = [n for n in sorted(titled_rows(items[item])) if n not in whole and row_marks([n])[0] + '\n' in source]
    if not here:
        return []
    return ['', "## Your leaf's place", '',
            f"A leaf test of yours stands in `{LEAVES_RS}` and never in `held_out.rs`. Your row's line ("
            + ', '.join(f'`{row_marks([n])[0].strip()}`' for n in here) + ') stands there twice, and you write straight under '
            f'each: in the table `LEAVES`, `({here[0]}, "row_{here[0]}_s_…"),`, one line a test; and in `tests`, the test. It '
            'calls `super::super::held_out::tests::window_agrees` (or walks its ranges take itself), so two lanes on one '
            f'battery merge clean. `{PLACES_TEST}` is red on a leaf absent, doubled, misplaced or unregistered.']


def declare_lines(item, items):
    """What the lane that declares a battery lays for its rows' lanes."""
    paragraph = ' '.join(items[item].split())
    m = DECLARES.match(paragraph)
    span = m and DECLARED_ROWS.search(paragraph)
    if not span:
        return []
    return ['', "## The rows' lines, for the lanes behind you", '',
            f'The battery is rows of data and has no module for its leaves (DECISIONS 223 §3). In `{LEAVES_RS}` lay these '
            'lines twice, at the end of the table `LEAVES` and at the end of `tests`, in the commit that puts the battery on '
            f"`BATTERIES`: a row's leaf goes under its own. `{PLACES_TEST}` is red without them. Nothing goes on `SPENT`: its "
            "line is the first leaf's to add, never the declaration's (DECISIONS 170 §3).", '',
            '```', *row_marks(range(int(span[1]), int(span[2]) + 1)), '```']


# A ledger row's status once a lane has built it, as `tools/ledger.py` reads it.
STRUCK_AS = 'BUILT `<sha>` (item {item}; <document and section>)'


def driver_address(ref=''):
    """What a lane puts in `SendMessage`'s `to`, as the brief says it (the
    pass of 2026-12-23: `commander` was refused as ambiguous, an offline
    row of the name standing on Remote Control). **The ref is the one
    `ListAgents` prints, six digits**, on its first line for the row that
    asks; no tool here can compute it. It is not ccc's, which
    `handover.own_ref` reads from the job directory: that one is eight, and
    `SendMessage` resolves only a ref a listing or its own error shows.
    Without one the brief says how the refusal is answered."""
    ref = ref.strip().strip('[]')
    if not ref:
        return ('`commander` (refused as ambiguous, the error lists each `commander [ref]`: '
                'send to the one "on this machine")')
    if not re.fullmatch(r'[0-9a-f]{6}', ref):
        raise ValueError(f"--driver-ref {ref} is no ref of `ListAgents`' (six hex digits, on its first line for "
                         "this row); ccc's own, eight, is not an address `SendMessage` takes")
    return f'`commander [{ref}]`'


def compose(item, kind, *, queue, frame, base, model, runs, sections: list, read, note, tests=(),
            park=None, seams=None, briefs=None, filed=(), ledger=None, loop=None, price=None,
            no_seams=False, driver_ref='', unrun='', close=None, leaf=None):
    if kind not in KINDS:
        raise ValueError(f'no such kind of brief: {kind}; one of {sorted(KINDS)}')
    reserved_once(item, runs, note, briefs, filed)
    note_gates_run(note)
    items = open_items_text(queue)
    if item not in items:
        raise ValueError(f'docs/QUEUE.md books no item {item}; its open items are {sorted(items)}')
    seated = unrun_lines(item, items[item], unrun) + (leaf(items) if leaf is not None else [])
    tests = [t for t in (tests or ()) if t]
    rows = row_filters(items[item], queue)
    tests = filters(kind, tests + [t for t in rows if t not in tests], row=bool(rows))
    if tests and (ROW_HEAD.match(items[item]) or titled_rows(items[item])):
        tests += [own for own in (SPENT_TEST, BEFORE_TEST, PLACES_TEST) if not any(t in own for t in tests)]
    body = globals()['sections'](frame)
    missing = [n for n in KINDS[kind] if n not in body]
    if missing:
        raise ValueError(f'tools/brief/frame.md has no section {missing}')

    # The widening: the queue's mark first, the kind's default without one.
    mark = queue_mark(items[item])
    widen = {'whole': '', 'scoped': ' --no-widen'}.get(
        mark, '' if kind == 'residue' else ' --no-widen')

    row = driver_address(driver_ref)

    def fill(text):
        if kind in WHOLE:
            text = text.replace('--tests {tests}{widen}', '--whole')
        return (text.replace('{item}', str(item)).replace('{model}', model)
                .replace('{row}', row)
                .replace('{base}', base).replace('{track}', TRACKS[kind])
                .replace('{tests}', ' '.join(tests))
                .replace('{widen}', widen))

    others = [(n, h) for n, h in open_items(queue) if n != item]
    # The other sweep lanes' worktrees, for `census.py --unbacked --claimed`
    # (Loop 2926: two sweep lanes swept one function twice in a tranche,
    # and the commander's note of the other lane's names dropped a line).
    claims = [lane_worktree(n) for n, h in others if kind == 'sweep' and 'sweep' in h.lower()]
    out = [fill(body['opening']), '']
    out += ['## The item, as the queue books it', '', items[item], ''] + seated
    if 'booked' in KINDS[kind]:
        out += [fill(body['booked']), '']
    out += ['## Read first', '']
    # The docs-compaction pass of 2026-11-14 (R0): a lane read `head -60` of
    # the queue, 18 KB of which its own item, already above, was 600 B. The
    # frame's opening said the same as this line, and the frame stands at its
    # ceiling, so the line alone says it.
    out += ['- `docs/QUEUE.md`: its handoff to the `Scoreboard:` line (the dated line and the two '
            'bullets: the headline and who is out), then what the item cites; the lines below the '
            'handoff are pins a test reads, not reading.']
    if kind in METHOD_KINDS:
        out += ['- `docs/METHOD.md`, before your first probe: the booking, widening, capture and '
                'reading clauses `CLAUDE.md` keeps in a sentence each.']
    out += [f'- `{r}`' if not r.startswith('`') else f'- {r}' for r in read]
    out += ['- `docs/audit/README.md`, "The brief checklist": the story behind any row '
            'below, by its number, when a row is not clear.', '']
    if price is not None:
        out += price(items[item]) + ['']
    out += ['## The other lanes', '', fill(body['lanes']), '']
    out += [f'- **{n}**: {h}' for n, h in others] or ['- None is booked.']
    if claims:
        out += ['', '- **The other sweep lane\'s claims**: your batch is `python3 tools/census.py --unbacked '
                + ' '.join(f'--claimed {w}' for w in claims)
                + '`, re-read at every `ccc update` — a function a sweep test on that tree cites is `claimed` '
                  'and hidden, committed or not (Loop 2926: two batches of one tranche built one function twice).']
    out += ['', '## Reserved for you', '']
    out += ['- **Run numbers**: ' + (', '.join(runs) if runs else 'none; ask for one before a capture') + '.']
    out += ['- **Sections**: ' + ('; '.join(sections) if sections else
                                  'amend your documents\' sections in place; name a new '
                                  'section to me before you write it') + '.']
    # There is no parked file (DECISIONS 125): it grew to 1.49 MB as the one
    # place every lane appended to. A finding that names no score stays with
    # the item that found it, and `park` is accepted and reserves nothing.
    out += [f'- **Parking**: a finding that names no score is a row of your own journal file, under '
            f'`## Parked`, as `- **{item}a. <title>**`, then `{item}b`; when it is about a mechanic, add one '
            'line under that document\'s "What is not established". There is no parked file to append to '
            '(DECISIONS 125); the old rows are `docs/audit/parked-archive.md`.']
    # Lanes 5635 and 5693 (the pass of 2026-12-28) said it in their journals
    # alone; 5693's paragraph names no ledger row, so every brief says it.
    out += ["- **A row of the readings' ledger that you build is struck by you, in the file**, whether or not your item "
            'names it: in `docs/audit/2026-11-28-readings-1128.md`, on the row\'s own line, the status between `** — ` '
            f'and `. Read at:` goes from RATIFIED to {STRUCK_AS.format(item=item)}, and '
            '`python3 tools/ledger.py --count` falls by the rows you struck. Your journal quotes the row\'s title; '
            'the strike is never left to the journal alone and never to the booking.']
    if close is not None:
        out += close(items)
    if no_seams and kind in ('residue', 'chapter') and on_a_leaf(items[item]):
        raise ValueError(f'item {item} stands on a leaf, and its brief carries the seams print: --no-seams is for '
                         'an item with none (item 5559: its leaf stood on a seam the code named)')
    if seams is not None and kind in ('residue', 'chapter'):
        lines = seams(item).rstrip('\n').split('\n')
        shown, rest = lines[:SEAMS_LINES], len(lines) - SEAMS_LINES
        out += ['', '## Seams, read for you', '',
                f'`python3 tools/seams.py --item {item}` on the base, so the frame\'s step 7 is on your '
                'desk before you read (parked 1743: the step ran in one journal of nine). Re-run it with '
                '`--field <the first parted field>` once you have one.', '', '```']
        out += shown
        if rest > 0:
            out += [f'… {rest} more lines; run it yourself for the rest']
        out += ['```']
    if ledger is not None and kind in ('residue', 'chapter'):
        # DECISIONS 165 §3: item 4852 spent a first act reading a listing
        # the ledger had held ratified, with its rule, for a day.
        out += ['', "## The readings' ledger, read for you", '',
                '`python3 tools/ledger.py` on the base: the second readings\' rows a pass ratified at the '
                'address and no landing has built. A leaf whose writer sits in one of these functions is '
                'that row\'s term until a diff says otherwise: `python3 tools/ledger.py <function or '
                'address>` prints the row whole, with its rule and ours\' site, **before you read the '
                'listing**; a landing that builds one strikes it in the file, as said above.', '', '```']
        out += ledger()
        out += ['```']
        # The pass of 2026-12-20, second: items 5431 and 5436 built one site.
        # An item that names the ledger's section (`the ledger's A-13`) holds
        # those rows, and every other row lane's desk says whose they are.
        holders = sorted(n for n, text in items.items() if n != item and re.search(r"[Tt]he ledger's A-\d+", text))
        for n in holders:
            out += ['', f'**Item {n} holds rows of this ledger**: read it in `docs/QUEUE.md` before you build a '
                        'row above. A row it names is its to build and yours to take at `ccc update`; a leaf of '
                        'yours that lands on one is a line to the driver, never a second build.']
    notes = [row for row in (loop() if loop is not None else []) if row[0] != item]
    if notes:
        out += ['', '## For the Loop, this tranche', '',
                'What the lanes landed in this tranche and the one before it wrote under `For the Loop`, newest first: a '
                "tool's stop and its way round, read before you meet it. A line is another lane's reading; "
                'its journal is `docs/journal/*-item-<N>.md`.', '']
        out += loop_lines(notes)
    titles = {'before-reading': 'Before any reading', 'reading': 'Reading the original',
              'capture': 'A capture or a packet', 'chapter': 'A chapter', 'sweep': 'The sweep',
              'reading-item': 'A reading item', 'coverage-item': 'A coverage capture',
              'structure': 'A structure item', 'render': 'A render item',
              'start': 'A start item', 'input': 'An input item',
              'build': 'Build', 'landing-word': "A word's landing", 'landing': 'Landing'}
    first_landing = next(n for n in KINDS[kind] if n in ('landing-word', 'landing'))
    for name in KINDS[kind]:
        if name in ('opening', 'booked', 'lanes'):
            continue
        if name == first_landing and note.strip():
            out += ['', '## This item', '', note.strip()]
        out += ['', f'## {titles[name]}', '', fill(body[name])]
    return '\n'.join(out) + '\n'


def item_first(argv):
    """`argv` with the numbers among `--tests`' words moved to its front: an
    item is a number and no filter is, and `--tests` takes every word up to
    the next option, the item that follows them with the rest."""
    items, rest, filters = [], [], False
    for word in argv:
        if word.startswith('-'):
            filters = word == '--tests'
        (items if filters and word.isdigit() else rest).append(word)
    return items + rest


def arguments(argv):
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('item', type=int)
    ap.add_argument('--kind', choices=sorted(KINDS), required=True)
    ap.add_argument('--runs', default='', help='comma-separated run numbers reserved for the item')
    ap.add_argument('--section', action='append', default=[], dest='sections',
                    help='a section reserved for the item, repeatable')
    ap.add_argument('--read', action='append', default=[],
                    help='a document or journal to read first, repeatable')
    ap.add_argument('--note-file', type=Path, help="the commander's own note for this item")
    ap.add_argument('--model', default='Opus 5.6')
    ap.add_argument('--tests', nargs='+', default=[],
                    help="the lane gate's filters for the word; `coverage::` is added (1623); "
                         "a sweep or a reading names none; one that matches no test is refused (3818)")
    ap.add_argument('--park', help='accepted and unused: there are no park slots since DECISIONS 125')
    ap.add_argument('--no-seams', action='store_true', help='leave out the seams.py print (parked 1743); refused for an item that stands on a leaf')
    ap.add_argument('--briefs', type=Path, default=Path(os.environ['CLAUDE_JOB_DIR']) / 'tmp' if os.environ.get('CLAUDE_JOB_DIR') else None,
                    help="the directory of the other lanes' briefs (brief*.md), whose run numbers are taken (Loop 3176); "
                         "$CLAUDE_JOB_DIR/tmp when set")
    ap.add_argument('--past-line', default='', metavar='WHY',
                    help="compose with the week at or past the day's line, or unread; for the pass, and the reason is printed")
    ap.add_argument('--driver-ref', default='', metavar='REF',
                    help="this row's own ref as `ListAgents` prints it on its first line (`c01e44`): where a lane "
                         "announces its landing; without it the brief says how an ambiguous name is answered")
    ap.add_argument('--reading-over', default='', metavar='WHY',
                    help=f'compose with more than {READING_CEILING:,} tokens of named reading; the reason is printed in the brief')
    ap.add_argument('--unrun', default='', metavar='WHY',
                    help='seat an item whose paragraph says it was not run (DECISIONS 212 §3); the reason is printed in the brief')
    ap.add_argument('--one-take', default='', metavar='WHY',
                    help="seat a row's leaf that two takes of the original do not witness; the reason is printed in the brief")
    return ap.parse_args(item_first(argv))


def main():
    args = arguments(sys.argv[1:])
    # The backstop (DECISIONS 135): no lane is refilled at twenty landings
    # since the last pass, the lanes out counted with them. A refusal is exit 2 with nothing on stdout, which
    # the chain's `[ -s brief.md ]` already stops on.
    sys.path.insert(0, str(ROOT / 'tools'))
    import handover
    waiver, live = os.environ.get(handover.WAIVER), ()
    if not waiver:
        try:
            live = handover.lanes_live(handover.roster(), item=args.item, cwd=ROOT)
        except (SystemExit, OSError, ValueError) as e:
            print(f"brief.py: the lanes out are not read, and the backstop counts the landings alone: {e}", file=sys.stderr)
    ok, line = handover.brief_line(handover.landings_since_pass(cwd=ROOT)[0], waiver, live)
    if not ok:
        print(f'brief.py: {line}', file=sys.stderr)
        sys.exit(2)
    # Codex's branch first (DECISIONS 142 §2): a lane briefed on a tree a
    # codex/* branch is ahead of reuses its item numbers and its ground.
    ok, line = handover.astra_line(handover.astra_ahead(cwd=ROOT), os.environ.get(handover.ASTRA_WAIVER))
    if not ok:
        print(f'brief.py: {line}', file=sys.stderr)
        sys.exit(2)
    # The week, read here and not by the driver's memory (the pass of
    # 2026-12-22): every ccc lane's brief is composed by this.
    ok, line = handover.week_line(handover.week_reading(), args.past_line.strip())
    print(f'brief.py: {line}', file=sys.stderr)
    if not ok:
        sys.exit(2)
    briefs = {f.name: f.read_text() for f in sorted(args.briefs.glob('brief*.md'))} if args.briefs and args.briefs.is_dir() else {}
    briefs = standing(briefs, landed_items(f.name for f in (ROOT / 'docs/journal').glob('*-item-*.md')))
    import ledger as readings
    import book

    def close(items):
        try:
            tree = book.Tree()
            rows = book.battery_rows(tree)
            return (close_lines(args.item, items, rows, lambda whole: book.kept_closed(tree, whole))
                    + leaf_lines(args.item, items, rows, tree.read(LEAVES_RS))
                    + spent_lines(args.item, items, rows, book.unspent(tree)) + declare_lines(args.item, items))
        except book.Refused as e:
            print(f"brief.py: what a battery's close and its first leaf owe is not read: {e}", file=sys.stderr)
            return []
    def leaf(items):
        import takes_agree
        try:
            partings = book.row_partings(book.Tree())
        except book.Refused as e:
            print(f"brief.py: the open rows' partings are not read, and no leaf is asked for its takes: {e}", file=sys.stderr)
            return []
        return two_takes(args.item, items, partings, takes_agree.ROOTS, args.one_take)
    base = subprocess.run(['git', 'rev-parse', '--short=8', 'HEAD'], cwd=ROOT,
                          capture_output=True, text=True, check=True).stdout.strip()
    note = args.note_file.read_text() if args.note_file else ''
    try:
        text = compose(args.item, args.kind, queue=QUEUE.read_text(), frame=FRAME.read_text(),
                       base=base, model=args.model,
                       runs=[r for r in args.runs.split(',') if r],
                       sections=args.sections, read=args.read,
                       note=note,
                       tests=args.tests, park=args.park,
                       seams=None if args.no_seams else run_seams, no_seams=args.no_seams,
                       driver_ref=args.driver_ref, unrun=args.unrun, briefs=briefs,
                       filed=filed_runs((ROOT / 'docs/RUNS.md').read_text()),
                       close=close, leaf=leaf, ledger=readings.desk, loop=lambda: loop_notes(tranche_journals()),
                       price=lambda text: reading_lines(*reading(args.kind, args.read, text, note),
                                                        over=args.reading_over.strip()))
    except ValueError as e:
        print(f'brief.py: {e}', file=sys.stderr)
        sys.exit(2)
    sys.stdout.write(text)


if __name__ == '__main__':
    main()
