#!/usr/bin/env python3
"""Run the full local gate with an explicit install, including its data survey.

**Two gates, one script** (1567, `docs/DECISIONS.md` 63 amended). With no
flag this is the commander's booking gate: six steps, the whole release
suite, nothing forgiven. With `--lane` it is a worker's, and since the
twenty-seventh tranche it no longer runs the whole suite — every landing
ran it three times on one box (the worker's own run, its lane gate, the
booking gate), and a third word lane bought no wall clock for that reason.

The lane gate's release step runs:

  * every test of every crate that the timings file **does not name** —
    the file (`TIMINGS`, every rondata release test alone, one at a time)
    names the rondata tests it timed, and since the pass of 2026-11-13
    (second, DECISIONS 132) a lane's own budget is zero
    (`LANE_OWN_BUDGET_SECONDS`): every row it names is `--skip`ped by exact
    name, where the scoped booking gate skips only the rows over
    `LANE_BUDGET_SECONDS`. A test the file does not name (the worker's new
    widening among them) runs, and so do the crates it does not time; a
    paperwork guard (`PAPERWORK_GUARDS`: `writers::`, `ledger::`,
    `docs_guard`, `the_handoff_s_`) runs whatever its timing (item 3373),
    and so do the pins a lane's rows answer to (`LANE_PINS`: the floors
    guards and the census pin);
  * **the word's own tests**, `--tests FILTER ...`, which the brief names
    and the lane gate refuses to run without: a timed test that contains a
    filter is kept, however slow, and a filter that matched no test that
    ran turns the gate red — a typo is not a pass;
  * and **never** the two coverage pins or the rest of the slow walks
    (`coverage::every_key_the_dump_prints_is_read_or_pinned`, 118 s alone;
    `..._every_parsed_field_is_compared_by_the_instrument_or_pinned`, 393 s
    alone on 2026-10-27 — 345 s nine windows earlier, so about five
    seconds a window the coverage driver is handed, and four to five
    times that inside a whole gate at `--test-threads 8`, which is why its
    budget is `test_runtime.py`'s 3600 s and not the default 1800):
    those, and the whole suite, are the booking gate's, and the second is
    the whole gates' alone (DECISIONS 227). A worker whose landing reads a
    new key passes `--tests coverage::` and runs the first and the reader
    that stands for the second (`WINDOWS_READERS`).

A branch that can move a timed pin widens the lane gate to the whole
suite (`lane_widens`, Loop 2415); since the fifty-fifth pass a pair
stand-up's row-list edits — its `mod` line, its scored triple, its ledger
row, its new module, and since the fifty-sixth its coverage window line
and its two test-kit rows — do not (`row_only_edits`, Loop 3608 and its
sequel), and the receipt's `row_only` names them.
A lane whose item moves no test (a retirement, a tooling item) gates with
`--lane --whole` in place of `--tests`: every test, the timed ones
included, with the lane's forgiveness and `Lane verdict:` (Loop 3489). Since the fifty-seventh pass a lane that touches no path
under `crates/sim/` — nor the workspace manifest, the lock, the toolchain
pin or cargo's config — also leaves the sim crate's five test binaries — the four
emulator sweep targets and the lib — to the booking gate (`sim_crate_left`,
Loop 3653: 680 of a stand-up's 1,044 release seconds at four threads were theirs,
on binaries its branch cannot change), widened or not since the fifty-eighth
(the cut had been tied to the fast suite, and two stand-ups that widened on one
data-crate file each ran the binaries for eleven minutes apiece); the receipt's
`sim_crate` says which. On such a lane a `--tests` filter whose every
match is a sim test is dropped and named (`Lane filter dropped:`, Loop
3823) rather than turning the gate red for matching nothing that ran.
Since the pass of 2026-11-13 (second, DECISIONS 132 §6) a lane that touches
no path under `crates/client/` or `crates/render/` — nor the four workspace
inputs — leaves the client crate's targets, its wall-clock `clock` test
among them, to the booking gate the same way (`client_crate_left`; the
receipt's `client_crate`), and drops a filter whose every match is a client
test — since the pass of 2026-11-15, a filter whose every match lies in the
crates it leaves out, however many (item 4281: `ground::` in both). A path of
the branch that owes a test (`DIFF_OWES`; the pass of 2026-12-23) adds its
filter to the word's and says so on a `Diff owes:` line; of a crate left out,
the owed tests run and no other.

**The booking gate's two steps around its release step** (the pass of
2026-11-15): `merge pins` behind the guard and beside the release step
(`MERGE_PINS`, the pins a merge moves, half a minute; a red stops the
release step and names the test; item 5792),
and `clock` last — the client's wall-clock test, `--skip`ped in the release
step and run after it under a small lease beside load, and — only if that
is red — once more alone under a drained lease of the whole host budget,
whose verdict is the step's (`CLOCK_TEST`; the pass of 2026-11-16). A lane
gate has no `merge pins`; one that keeps the client crate runs `clock` after
its release step too, under the small lease alone: its red is printed and
left to the booking gate, and it never drains (the pass of 2026-11-23).

The packets' wiring pin runs in every lane gate too, and its red is the
worker's (the pass of 2026-11-17, second).
The census pin runs in every lane gate (a lane pin, `LANE_PINS`) and its red is
forgiven as the commander's line (Loop 2367); since the seventy-fifth pass
the forgiven verdict carries the measured (backed, port, functions) against
the pin's, read off the assertion's panic, so the journal's quoted verdict
hands the commander the re-pin (`census_moved`, Loop 4030).

The worker's own full run, measured on the tree after its last `ccc
update`, is still owed before the gate (the brief's "measure" rows); the
lane gate is the confirmation of the word and the paperwork, not the
search for a re-pin. Suites a landing: three to two.
"""
import argparse
from collections import Counter
import contextlib
import fcntl
import fnmatch
import functools
import hashlib
import io
import json
import os
from pathlib import Path
import re
import shutil
import signal
import subprocess
import time
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / 'tools'))
from offline_tests import suite_name, worker_batches
from test_runtime import DEFAULT_LIBRARY_SLOTS, LENT_LIBRARY_SLOTS, QUIET_LIBRARY_SLOTS, child_environment, allocator_policy
from resource_budget import CPU as HOST_CPU_SLOTS, MEMORY_MIB as HOST_MEMORY_MIB, OFF_MARKER, admission_off
from resource_budget import lent as lease_lent, status as lease_status
import host_creations
from steps_beside import CHILDREN, GateStopped, ends_with_its_children, run_beside, said_of
import walks
from reads import ENV_PREFIXES

# One whole lane gate at a time, host-wide (the tranche of 2026-11-12).
WHOLE_LANE_LOCK = Path.home() / 'Library/Caches/attrition/whole-lane.lock'
# Set by `tools/gate_run.sh` once it holds `<git-common-dir>/gate-run.lock` via
# `lockf -k` (and exported to child steps of a bare gate once `bare_gate_lock`
# acquires the same file).
GATE_RUN_LOCKED = 'GATE_RUN_LOCKED'
BARE_GATE_LOCK_FALLBACK = Path.home() / 'Library/Caches/attrition/gate-run.lock'
# At most two lane gates hold the release step at once, host-wide (item 5344).
LANE_RELEASE_SLOTS = 2
LANE_RELEASE_DIR = Path.home() / 'Library/Caches/attrition'
# Where a lane gate with `--item` keeps its report and its own log by default
# (item 5344, parked 5343b).
GATE_LOGS = Path.home() / 'Library/Caches/attrition/gates'

RUNNING = re.compile(r'^\s*Running (?:unittests )?\S+ \((\S+)\)$')
DOC_TESTS = re.compile(r'^\s*Doc-tests (\S+)$')
RESULT = re.compile(r'^test result: (ok|FAILED)\. (\d+) passed; (\d+) failed;')
FAILED_TEST = re.compile(r'^test (\S+) \.\.\. FAILED$')


def on_four_seats(command):
    return is_merge_pins(command) or list(command) == debug_command()


def phase_budget(command, *, drain=False):
    """Small already-built checks can coexist; builds reserve measured peaks
    while keeping their higher RSS ceilings in `phase_limit`."""
    if drain:
        return HOST_CPU_SLOTS, HOST_MEMORY_MIB  # the whole host: the clock's second attempt
    if is_clock(command):
        return CLOCK_BESIDE_LOAD  # the clock's first attempt, beside load (`CLOCK_TARGET`)
    if any(str(a).endswith('offline_tests.py') for a in command):
        return 4, 1024
    if any(str(a).endswith('source_pins.sh') for a in command) or 'fmt' in command or is_guard_suites(command):
        return 2, 1024
    if any(str(a).endswith('guard.sh') for a in command) and '--built' not in command:
        return 2, 4096  # the reflex's reservation (3 GiB measured); its rebuild ceiling is phase_limit's
    if on_four_seats(command):
        # Four seats do at a landing's gate what eight did (item 5792, two runs each on a quiet host): the pins 27.3
        # and 26.9 s for 26.9, 95 CPU-seconds; the sim's debug library 60.6 and 61.3 s for 59.7 and 58.3, 135
        # CPU-seconds. With the offline step's four they leave the release step's build its eight of the host's twenty.
        # At a whole gate, under the verifiers, that library is 172 s on four for 113 to 122 on eight, beside a
        # release step of 40 minutes (the pass of 2026-12-31).
        return 4, 8192
    if len(command) >= 2 and command[0] == 'cargo' and command[1] == 'run':
        return 2, 2048  # install survey: 115–1,007 MiB measured (waited 21.1 s at 32 GiB on gate-book-5290)
    # `--combined` runs `zsh tools/memcap.sh <cap_gib> cargo test --release ...`:
    # reserve the full cap `memcap.sh` allows instead of falling through to 8 GiB.
    for i, a in enumerate(command):
        if str(a).endswith('memcap.sh') and i + 1 < len(command) and str(command[i + 1]).isdigit():
            return 8, int(command[i + 1]) * 1024
    # Measured peaks on `gate-tier1-measure-1216b` / `gate-book-5290` / `gate-book-5289-5292` / `gate-pass-1216`:
    # clippy 10–1,983 MiB, guard --built 3,444–5,173 MiB, merge pins 4,202–4,902 MiB.
    # Reserve 8 GiB with a 32 GiB ceiling in `phase_limit`.
    return 8, 8192


def phase_limit(command, *, drain=False):
    """The sampled RSS ceiling where it is not the reservation."""
    if drain:
        return None
    if any(str(a).endswith('guard.sh') for a in command) and '--built' not in command:
        return 16384
    if len(command) >= 2 and command[0] == 'cargo' and command[1] == 'run':
        return 16384
    if any(str(a).endswith('offline_tests.py') for a in command):
        return 3072  # six workers' peaks sum to 760-1,055 MiB by how they fall together (gate-5696, red at 1,048 of 1,024)
    if any(str(a).endswith('memcap.sh') for a in command):
        return None
    if (not is_clock(command)
            and not any(str(a).endswith('source_pins.sh') for a in command)
            and 'fmt' not in command):
        return 32768
    return None


def run_logged(command, *, cwd, env, check, log=None, drain=False):
    """`subprocess.run`, or — with `log` — the same command with its output
    copied line by line to that file as well as to stdout. No shell pipe
    stands between the command and its exit status: a `| tee` launders
    `memcap.sh`'s 137 into a 0, and the release command's exit code is the
    gate's verdict. `drain` takes the whole host budget by draining it
    (`resource_budget.py --drain`): the clock's second attempt only."""
    dispatcher = any(str(a).endswith('tools/isolated_tests.py') for a in command)
    if env.get('RON_GATE_RESOURCE_POLICY') == '1' and not dispatcher:
        env = env.copy()
        cpu, memory = phase_budget(command, drain=drain)
        if any(str(a).endswith('guard.sh') for a in command):
            env['RON_GUARD_ADMITTED'] = '1'
            if '--built' in command:
                env['RON_GUARD_SIM_THREADS'] = str(cpu)
        if on_four_seats(command):
            env['CARGO_BUILD_JOBS'] = str(cpu)  # Its build keeps to its seats too.
        limit = phase_limit(command, drain=drain)
        command = [sys.executable, str(ROOT / 'tools/resource_budget.py'),
                   '--cpu', str(cpu), '--memory-mib', str(memory)] + \
            (['--limit-mib', str(limit)] if limit is not None else []) + \
            (['--drain'] if drain else []) + ['--'] + command
    if log is None:
        return subprocess.run(command, cwd=cwd, env=env, check=check)
    CHILDREN.check()
    # Unbuffered: `pins_built` reads it while its step runs.
    with open(log, 'wb', buffering=0) as sink, subprocess.Popen(
            command, cwd=cwd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT) as child, CHILDREN.of(child):
        for line in child.stdout:
            sys.stdout.buffer.write(line)
            sys.stdout.buffer.flush()
            sink.write(line)
    completed = subprocess.CompletedProcess(command, child.returncode)
    if check:
        completed.check_returncode()
    return completed


# Identity sentinel for `gate()` so a real invocation (`run=None` resolving to
# the unmodified `run_logged`) acquires `bare_gate_lock`, while a mock gate in
# `test_release_gate.py` (whether passed a mock `run=` or patching `run_logged`
# and invoking `main()`) never waits on the real lock.
_REAL_RUN = run_logged


def summarize_tests(log, *, release_completed):
    """Every `test result:` line in a release log, keyed by the binary that
    printed it, plus the name of every test that failed. `--no-fail-fast`
    makes cargo run every binary; this is what makes the run readable
    afterwards — a red rondata by design on a word-moving item, and the
    sim suite behind it, are two lines instead of one truncated run."""
    binaries, executables = [], []
    current = executable = None
    failed_tests = []
    # A library and a binary may share the same crate name. Reconcile
    # each heading separately before considering a lane exception; each
    # row's executable, by its file's name, stands at its place in `executables`.
    named = set()
    issues = []
    targets_failed = None
    for raw in Path(log).read_bytes().splitlines():
        line = raw.decode('utf-8', 'replace')
        running = RUNNING.match(line)
        docs = DOC_TESTS.match(line)
        if running or docs:
            if current is not None:
                issues.append(f'{current}: missing test result')
            named.clear()
            if running:
                name = Path(running.group(1)).name
                current, executable = name.rsplit('-', 1)[0] if '-' in name else name, name
            else:
                current, executable = f'doc-tests {docs.group(1)}', None
        elif match := FAILED_TEST.match(line):
            failed_tests.append(f'{current}::{match.group(1)}')
            if current is None:
                issues.append(f'{match.group(1)}: failure outside a binary')
            if match.group(1) in named:
                issues.append(f'{current}: duplicate failure {match.group(1)}')
            named.add(match.group(1))
        elif match := RESULT.match(line):
            status, passed, failed = match.group(1), int(match.group(2)), int(match.group(3))
            binaries.append({'name': current or '?', 'result': status, 'passed': passed, 'failed': failed})
            executables.append(executable)
            if current is None:
                issues.append('test result without a binary heading')
            if failed != len(named) or (status == 'FAILED') != bool(failed):
                issues.append(f'{current}: {status}, {failed} failed, {len(named)} named')
            current = executable = None
            named.clear()
        elif match := re.fullmatch(r'error: (\d+) targets? failed:', line):
            targets_failed = int(match.group(1))
    if current is not None:
        issues.append(f'{current}: missing test result')
    count = sum(row['failed'] > 0 for row in binaries)
    if targets_failed is not None and targets_failed != count:
        issues.append(f'cargo reported {targets_failed} failed targets, saw {count}')
    summary = {'schema': 1, 'release_completed': release_completed,
               'binaries': binaries, 'executables': executables,
               'failed_tests': failed_tests, 'binaries_failed': count}
    if issues:
        summary['inconsistencies'] = issues
    return summary


def summarize_requests(directory, *, release_completed):
    fixtures = {}
    requests = 0
    for path in sorted(Path(directory).glob('*.tsv')):
        with path.open() as stream:
            for number, line in enumerate(stream, 1):
                columns = line.rstrip('\n').split('\t')
                if not line.endswith('\n') or len(columns) != 3 or columns[0] not in ('0', '1'):
                    raise ValueError(f'malformed fixture audit: {path}:{number}')
                try:
                    name, test = (bytes.fromhex(value).decode('utf-8') for value in columns[1:])
                except ValueError as error:
                    raise ValueError(f'malformed fixture audit: {path}:{number}') from error
                if not name or not test:
                    raise ValueError(f'empty fixture or reader: {path}:{number}')
                item = fixtures.setdefault(name, {'present_requests': 0, 'missing_requests': 0, 'tests': set()})
                item['present_requests' if columns[0] == '1' else 'missing_requests'] += 1
                item['tests'].add(test)
                requests += 1
    rows = [{'name': name, **item, 'tests': sorted(item['tests'])} for name, item in sorted(fixtures.items())]
    return {'schema': 1, 'release_completed': release_completed,
            'observed_requests': requests, 'coverage_observed': bool(requests),
            'unique_fixtures': len(rows),
            'missing_fixtures': sum(row['missing_requests'] > 0 for row in rows),
            'complete_corpus_claim': False, 'fixtures': rows}


# **The commander's lines** (parked 969, the seventeenth pass): the tests
# that read `docs/QUEUE.md`'s handoff against a pinned constant, and the one
# that fails while an item is both booked and journalled. A worker re-pins
# the constant and may not write the line, so on a lane these are red by
# rule until the merge — and twenty of twenty worker gates of one tranche
# therefore exited 1, none reached `guard`, and four had a red of their own
# among the expected ones. `--lane` reads the release log and says which:
# red only on these, the gate goes on to `guard` and exits 0; red on
# anything else, it stops and names it. The commander's gate takes no flag
# and forgives nothing. `test_release_gate.py` pins that each name is a
# test that exists.
JOURNAL_QUOTE_GUARD = 'a_journal_quotes_its_lane_verdict_and_gate_minutes'
COMMANDERS_LINES = (
    'the_handoff_s_scoreboard_is_the_floors',
    # The blind list's line (Loop 3416, the forty-eighth pass).
    'the_handoff_s_blind_list_is_the_pinned_count',
    # The held-out battery's line (the forty-eighth pass).
    'the_handoff_s_held_out_line_is_the_pinned_battery',
    # The batteries' lines (DECISIONS 145 §1): the whole batteries' one
    # closed line, and each open battery's own (item 4566; 151 §6, 152 §4).
    'the_handoff_s_closed_parity_held_out_line_is_the_whole_batteries',
    'the_handoff_s_open_parity_held_out_lines_are_the_pinned_scores',
    # The unseated rows' order (the pass of 2026-11-25; DECISIONS 157 §2): a
    # landing that moves a row's first parting, or leaves it one line from
    # whole, moves where its item stands, and the paragraph is the
    # commander's to move at the booking.
    'the_handoff_s_unseated_rows_stand_in_the_seats_order',
    # The two that read the queue for the next battery's item (the pass of
    # 2026-12-08, DECISIONS 180 §6): a landing that takes the newest
    # battery to its trigger, or leaves fewer open rows than seats, turns
    # one red until the driver mints or seats that item. Item 5114 closed
    # row 12, the eighteenth read 4 of 8, and its lane landed on a
    # `red on the worker's own (1)`; item 5127's third red was the other.
    'a_battery_past_its_trigger_has_its_successor_in_the_queue',
    'a_free_seat_takes_the_successor',
    # Parity's own line (the pass of 2026-11-20, second; DECISIONS 147 §5).
    'the_handoff_s_parity_line_is_the_pinned_sample',
    # The game's end (item 5484): the closed games ours ends on the
    # original's tick, `game_end::GAME_END`, which `Parity:` cannot show.
    'the_handoff_s_game_end_line_is_the_pin',
    # The value sweep's line (DECISIONS 200 §2; the pass of 2026-12-20,
    # reader B's F4): item 5406 landed on `red on the worker's own (1)`,
    # this test, whose line is the driver's. The found column's own pin is
    # `the_value_sweep_s_found_column_stands_as_found`, a worker's.
    'the_handoff_s_value_sweep_line_is_the_pins',
    # The rubric's line (the forty-ninth pass, Ramon's: the steer's pin).
    'the_handoff_s_rubric_is_the_pinned_scorecard',
    # The structure track's line (item 4008, STRUCTURE §2); the pin's own
    # half, `the_pinned_shape_is_the_tree_s`, is a worker's and not here.
    'the_handoff_s_structure_line_is_the_pinned_shape',
    # The renderer track's line (the seventy-fifth pass, RENDERER §5.4).
    'the_handoff_s_renderer_line_is_the_pinned_counter',
    # The start track's line (item 4033, START §5).
    'the_handoff_s_start_line_is_the_pinned_counter',
    # The checksum track's line (item 4060, CHECKSUM §5).
    'the_handoff_s_checksum_line_is_the_pinned_counter',
    # The lobby page's line (item 4184, LOBBY §5).
    'the_handoff_s_lobby_line_is_the_pinned_counter',
    # The HUD's line (item 4197, HUD §5).
    'the_handoff_s_hud_line_is_the_pinned_counter',
    # The renderer's clock line (item 4161, RENDERER §3.11).
    'the_handoff_s_clock_line_is_the_pinned_ceilings',
    # The play list's line (item 5463, PLAY §1): split from
    # `the_play_list_is_as_pinned`, the worker's half, after 5312 and 5463
    # each landed `red on the worker's own` on the driver's line.
    'the_handoff_s_play_line_is_the_pin',
    'the_handoff_s_golden_line_is_the_pinned_word',
    'the_handoff_s_default_map_is_the_lower_word',
    'the_handoff_s_endpoint_is_the_pinned_counts',
    'an_item_number_is_minted_once_and_in_its_file_s_form',
    'the_handoff_s_second_pair_is_the_pinned_words',
    'the_handoff_s_third_pair_is_the_pinned_words',
    'the_handoff_s_third_map_is_the_pinned_word',
    'the_handoff_s_coverage_pair_is_the_pinned_word',
    'the_handoff_s_successor_pair_is_the_pinned_word',
    'the_handoff_s_peace_pair_is_the_pinned_word',
    'the_handoff_s_battery_word_is_the_pinned_word',
    'the_handoff_s_late_ages_are_the_pinned_words',
    # The melee's line (item 3733, GOLDEN §149).
    'the_handoff_s_melee_is_the_pinned_word',
    # The map generator's line (item 3776, MAPGEN §15).
    'the_handoff_s_mapgen_is_the_pins',
    'the_handoff_s_census_is_the_pinned_share',
    # The census's own pin (Loop 2367, the thirty-fourth pass): two sweep
    # lanes re-pinned `census::SIMULATION_BACKED` in the same landing and
    # seven of thirteen merges backed out on it. The shared pin is the
    # commander's at booking, with the `Census:` line; a lane reports the
    # count it measured.
    'the_census_s_simulation_share_is_pinned',
    # The live areas' sentence (the pass of 2026-12-27): the queue's and the
    # tracks' are the booking's, `docs/CLIENT_INPUT.md` section 145.5's table
    # is the lane's. `tools/guard.sh` holds the table's own half under
    # `RON_LANE`, a step before this forgiveness is read: a table that does
    # not parse stops the gate there.
    'the_areas_sentence_is_the_table_s',
    # The journal's gate quote (Loop 3277, the forty-fourth pass): the
    # guard asks the lane's journal to quote `Lane verdict:` and `Gate
    # minutes:`, lines that exist only once this gate has run, so fourteen
    # of twenty first lane gates were red on it alone. A line the worker
    # cannot write before the gate is forgiven on a lane and held at the
    # booking gate; the verdict says what to add.
    JOURNAL_QUOTE_GUARD,
    # Not forgiven, and not this one's to forgive (Loop 3449): the quote
    # this forgiveness waits for is written after the lane gate, and a
    # quote that cites a red by `name@address` is a citation
    # `blind::tests::the_blind_list_is_the_pinned_residue` reads — 3442's
    # booking gate was red on it alone. `blind::` is the worker's own red;
    # `tools/guard.sh`, the reflex run after the quote, runs it.
)
# **The lane gate's suite** (1567): the timed tests over this many seconds
# alone are the booking gate's. The file is the thirty-fifth pass's
# measure by `tools/suite_timings.py` (`docs/audit/2026-10-15-suite-timings.txt`,
# tree bb8dad3f: 849 rondata tests, 3,540 s in all, 323 under a second; 71
# were untimed by the file before it); the pass re-times it
# (`suite_timings.py --stale` says how far it has aged), and a newer
# measure is a new dated file this constant moves to. The memory column
# (`-suite-memory.txt`) is the tool's since this pass and lands with the
# next re-timing.
TIMINGS = ROOT / 'docs/audit/2026-10-15-suite-timings.txt'
# **Two budgets** (the pass of 2026-11-13 (second), DECISIONS 132). The
# scoped booking gate's is a second, as since 1567: a timed row over it is
# left to the next whole gate. A lane gate's own is zero: every row the
# file names is left to the booking gate unless a `--tests` filter names
# it, it is a paperwork guard, or it is a pin a lane's own rows answer to
# (`LANE_PINS`); a test the file has never timed — the lane's own new
# tests among them — still runs. Measured by the pass (four unwidened
# `--no-widen` lane gates of items 4200, 4201 and 4203, at four threads):
# release 11.0–12.6 minutes, of which the brief's filters were 645–740
# test-seconds and the paperwork 11–18; the rest, 1,258–1,690
# test-seconds and five to seven minutes of wall, was ~920 rows the file
# times under a second, which a loaded host ran at 1.6–2.0 s each — work
# the booking gate repeats on the merged tree. In 43 gate logs no red was
# a test a scoped gate would have skipped. A zero budget leaves a row the
# file timed at 0.00 too (`over_budget`): the file names it, so it is the
# booking gate's.
LANE_BUDGET_SECONDS = 1.0
LANE_OWN_BUDGET_SECONDS = 0.0
RAN_TEST = re.compile(r'^test (\S+) \.\.\. (?:ok|FAILED)$')
# **The paperwork guards run in every lane gate, whatever their timing**
# (item 3373, the forty-sixth pass): `writers::a_field_the_sim_writes_is_
# read_by_something` timed at 1.08 s, so `--lane --no-widen` left it to the
# booking gate, and 3362's booking gate went red on it after a green lane
# gate. A guard that reads the tree's own source or paperwork is cheap and
# is the worker's to keep green, so the budget never skips a test whose
# name contains one of these: the field-writer guards (`writers::`), the
# widening ledger (`ledger::`), the sim's paperwork guard (`docs_guard`,
# not timed today, named so a re-timing cannot skip it) and the handoff's
# readers of `docs/QUEUE.md` (`the_handoff_s_`, the commander's lines, which
# a lane forgives by name and still runs).
PAPERWORK_GUARDS = ('writers::', 'ledger::', 'docs_guard', 'the_handoff_s_')
# **And the pins a lane's own rows answer to, under the lane's zero budget**
# (the same pass). Under the second's budget every one of these ran in
# every lane gate, being under it, and two rules lean on that: a row-list
# edit does not widen a lane because the test-kit rows are held by "the
# fast floors guards every lane gate runs" (Loop 3608's sequel, above
# `ROW_LISTS`), and a forgiven census red hands the commander the re-pin
# only if the lane ran the census pin (Loop 4030 — 0.72 s alone; a sweep
# lane moves it and names no `census::`). `diff::floors::` is ~60 tests
# timed at 0.00–0.36 s each; kept, they cost seconds of wall. **The packets'
# wiring** (the pass of 2026-11-17, second; DECISIONS 140 §3): a lane that
# files a packet wires it or names it, the pin reads the tree's own ledger
# and is timed at 1.12 s, and gate-1117p went red on it at the booking gate
# after a green lane gate (4343's two packets). Its red is the worker's.
# **And the pins that count the shared corpus** (the pass of 2026-12-07,
# DECISIONS 178 §2): item 5099 filed two start dumps, its lane gates ran
# its filters green, and its booking gate went red twice: `diff::transfer`'s
# leaf pins read 24 more pairs each (gate-book-1206p, at the merge pins),
# then sixteen batteries' rule tests and the client's capital count
# (gate-book-1206q, 31 minutes in). A capture a branch heads joins every
# list its tree's ledger admits, whatever the lane's filters name. Three
# sentinels, under ten test-seconds: the transfer's leaves (8.0 s, a merge
# pin since gate-4205b), the lobby count (0.66 s, whose red names the six
# pins a new start dump moves) and the batteries' named list. Their reds
# are the worker's. `tools/explore/test_corpus_pins.py` holds every test
# that lists the corpus to this set or to a list with its reason.
CORPUS_PINS = ('diff::transfer::', 'lobby::tests::the_page_sets_every_lobby_on_disk',
               'the_rule_s_names_are_start_dumps_of_as_many_lobbies',
               'the_names_of_every_capture_on_disk')
# **And the lister of raw opens** (the same pass, DECISIONS 178 §8): the
# pass's own whole gate went red on it, 42 minutes in, for a test that
# reads `docs/audit/rubric.tsv` and was not named in `READERS`. It reads
# the crate's source, 0.07 s, and a new open in any file moves it.
READERS_PIN = ('capture::readers::',)
LANE_PINS = ('diff::floors::', 'the_census_s_simulation_share_is_pinned',
             'every_packet_is_wired_to_its_game_or_named') + CORPUS_PINS + READERS_PIN
LANE_KEPT = PAPERWORK_GUARDS + LANE_PINS


def _timed_rows(timings):
    for line in timings.splitlines():
        if not line.strip() or line.startswith('#'):
            continue
        seconds, name = line.split('\t')
        yield float(seconds), name


def is_paperwork(name):
    return any(p in name for p in PAPERWORK_GUARDS)


def is_kept(name, kept=PAPERWORK_GUARDS):
    """Whether a budget never skips `name`: it contains one of `kept`."""
    return any(p in name for p in kept)


# Opt-in Tier-1 booking gate (`--tier 1` with `--scope`, default `--tier 2`
# unchanged): when a scoped booking gate widens on `crates/sim/` or a row list,
# Tier 1 keeps ALL non-held-out tests (unit, soak, mapgen, golden, 2017 sample,
# orders recordings, checksum lines, coverage, seams, floors, paperwork guards),
# ALL newly declared / open batteries (anything outside the closed list below,
# plus all of the twenty-eighth fighting-human battery), and a curated core
# subset of closed historical batteries (`TIER1_CORE_HELD_OUT`). All remaining
# closed historical `score_as_pinned` tests stay in Tier 2 (whole / drain / pass
# gates). Because the sim is deterministic, any closed-battery regression caught
# by Tier 2 is trivially bisectable.
TIER1_CLOSED_HELD_OUT_PREFIXES = (
    'diff::held_out::tests::',
    'diff::held_sixteenth::tests::',
    'diff::held_seventeenth::tests::',
    'diff::held_eighteenth::tests::',
    'diff::held_nineteenth::tests::',
    'diff::held_twentieth::tests::',
    'diff::held_twenty_first::tests::',
    'diff::held_twenty_second::tests::',
    'diff::held_twenty_third::tests::',
    'diff::held_twenty_fourth::tests::',
    'diff::held_twenty_fifth::tests::',
    'diff::held_twenty_sixth::tests::',
    'diff::held_twenty_seventh::tests::',
    'diff::held_thirty_third::tests::',  # closed at item 5452 (row 29 whole)
    'diff::held_thirty_fourth::tests::',  # closed at item 5453 (row 42 whole)
    'diff::held_thirty_seventh::tests::',  # closed at item 5532 (row 2015 whole)
    'diff::held_thirty_eighth::tests::',  # closed at item 5544 (row 2020 whole)
    'diff::held_thirty_ninth::tests::',  # closed at item 5603 (row 2024 whole)
    'diff::held_fortieth::tests::',  # closed at item 5629 (row 2037 whole)
    'diff::held_forty_first::tests::',  # closed at item 5641 (row 2043 whole)
    'diff::held_forty_second::tests::',  # closed at item 5673 (row 2055 whole)
    'diff::held_forty_third::tests::',  # closed at item 5699 (row 2056 whole)
    'diff::held_forty_fourth::tests::',  # closed at item 5707 (rows 2068 and 2069 whole)
    'diff::held_forty_fifth::tests::',  # closed at item 5725 (rows 2078 and 2079 whole)
    'diff::held_forty_sixth::tests::',  # closed at item 5743 (rows 2080 and 2081 whole)
    # Moved from the kept list by the pass of 2026-12-22, second (DECISIONS 210
    # §4): each closed tranches ago and stayed kept, six batteries of Huge
    # games a booking gate walked for nothing new. `Game end:`'s replay of
    # every     # every closed game stays whole in tier 1 and is their cover there (since
    # DECISIONS 226 its readers' there, off the walk's rows).
    'diff::held_twenty_ninth::tests::',
    'diff::held_thirtieth::tests::',
    'diff::held_thirty_first::tests::',
    'diff::held_thirty_second::tests::',
    'diff::held_thirty_fifth::tests::',
    'diff::held_thirty_sixth::tests::',
)

TIER1_CORE_HELD_OUT = (
    # Small-map anchor with scripted human building/researching.
    'diff::held_out::tests::the_fifteenth_held_out_games_score_as_pinned',
    # Standard-map 4-seat anchor.
    'diff::held_seventeenth::tests::the_seventeenth_held_out_games_score_as_pinned_row_29',
    'diff::held_seventeenth::tests::the_seventeenth_held_out_games_score_as_pinned_row_109',
    # Huge 8-seat anchor (the twenty-eighth fighting-human battery stays outside
    # TIER1_CLOSED_HELD_OUT_PREFIXES so all 8 of its rows always run in Tier 1).
    'diff::held_twenty_seventh::tests::the_twenty_seventh_held_out_games_score_as_pinned_row_6',
    'diff::held_twenty_seventh::tests::the_twenty_seventh_held_out_games_score_as_pinned_row_26',
)

# **Every battery's module is classified** (the pass of 2026-12-16): closed, and
# so left to tier 2 but for its core anchors, or kept whole in tier 1. A module
# in neither list is kept, the safe side, and `test_release_gate.py` is red on
# it: a battery that closes is moved to the closed list by the lane that
# closes it (`brief.close_lines`), or tier 1 grows by eight Huge games a battery and nothing says so.
TIER1_KEPT_HELD_OUT_MODULES = (
    'held_twenty_eighth',  # the first battery whose human fights
)

# Those of the kept that stay kept once closed, by decision. `book.py --check`
# refuses a queue while any other battery with every row whole is kept.
TIER1_KEPT_CLOSED = (
    'held_twenty_eighth',
)


def held_out_score_modules(root=ROOT):
    """The `diff::held_*` modules that declare a score test."""
    return sorted({name.split('::')[1] for name in held_out_score_tests_in_source(root)})


def tier1_unclassified(root=ROOT, closed_prefixes=TIER1_CLOSED_HELD_OUT_PREFIXES,
                       kept=TIER1_KEPT_HELD_OUT_MODULES):
    """Battery modules neither closed nor kept by name."""
    closed = {prefix.split('::')[1] for prefix in closed_prefixes}
    return [m for m in held_out_score_modules(root) if m not in closed and m not in kept]


_HELD_SCORE_FN = re.compile(r'fn\s+(the_\w+_held_out_games_score_as_pinned\w*)\s*\(')


def held_out_score_tests_in_source(root=ROOT):
    """Exact `diff::held_*::tests::...score_as_pinned...` names declared in
    source, so split tests are known before a timings refresh."""
    diff_dir = Path(root) / 'crates/rondata/src/diff'
    if not diff_dir.is_dir():
        return set()
    names = set()
    for path in sorted(diff_dir.glob('held_*.rs')):
        mod = path.stem
        for match in _HELD_SCORE_FN.finditer(path.read_text()):
            names.add(f'diff::{mod}::tests::{match.group(1)}')
    return names


def closed_prefixes_in(text):
    """`TIER1_CLOSED_HELD_OUT_PREFIXES` as a copy of this file's text lists
    it; `None` when the tuple is not found."""
    found = re.search(r"^TIER1_CLOSED_HELD_OUT_PREFIXES = \((.*?)^\)", text, re.S | re.M)
    if found is None:
        return None
    return tuple(re.findall(r"^\s*'(diff::\w+::tests::)'", found.group(1), re.M))


def pushed_closed_prefixes(root=ROOT, ref='origin/main'):
    """The closed list of the tree last pushed, which a whole gate proved;
    `None` when `ref` holds no readable copy of this file."""
    shown = subprocess.run(['git', 'show', f'{ref}:tools/release_gate.py'], cwd=root,
                           capture_output=True, text=True)
    return closed_prefixes_in(shown.stdout) if shown.returncode == 0 else None


def settled_closed_prefixes(closed=TIER1_CLOSED_HELD_OUT_PREFIXES, *, pushed):
    """The closed prefixes a tier-1 gate may leave to tier 2: those the tree
    under the gate lists **and the pushed tree lists too**. The booking that
    closes a battery adds its prefix and drops its row's merge pin in one
    commit, so its own gate ran neither (`gate-book-5452.log`, row 29; the
    pass of 2026-12-20, third, DECISIONS 203 §4): the prefix a gated tree
    adds is kept in tier 1 until a whole gate has pushed it. A pushed tree
    that cannot be read leaves nothing to tier 2."""
    if pushed is None:
        return ()
    return tuple(p for p in closed if p in set(pushed))


def tier1_skips(timings, *, root=ROOT, closed_prefixes=TIER1_CLOSED_HELD_OUT_PREFIXES,
                core=TIER1_CORE_HELD_OUT):
    """Closed historical `score_as_pinned` tests deferred from a Tier-1 scoped
    booking gate to Tier 2 (whole / drain / pass). Never skips non-held-out
    tests, open batteries, or `core` anchors."""
    candidates = {name for _, name in _timed_rows(timings)} | held_out_score_tests_in_source(root)
    # A core anchor is kept by its whole name (DECISIONS 197 §2): a substring
    # kept `..._row_66` beside `..._row_6` in every tier-1 booking gate.
    return sorted(
        name for name in candidates
        if 'held_out_games_score_as_pinned' in name
        and any(name.startswith(prefix) for prefix in closed_prefixes)
        and name not in set(core)
    )


# **The tests that read a walk's rows** (item 5769). No timings file names
# them, so each ran in every lane gate whatever its word, and walked its own
# games there. A lane's zero budget leaves them as it leaves a timed test,
# and the gate that runs them all walks once ahead of the tests.
ROW_TEST = re.compile(r'^( *)#\[test\]\n(?:\1#\[[^\n]*\n)*\1fn (\w+)\(\)[^\n]*\{\n(.*?)^\1\}', re.S | re.M)
READS_ROWS = re.compile(r'reader::rows\(|\brows_end\(|\bHELD\s*\.(?!asks\b)|\bsuper::(?:scores|ends)\(')


def row_readers(root=ROOT):
    """The exact names of the tests that read rows, off the source."""
    diff = Path(root) / 'crates/rondata/src/diff'
    return sorted(set().union(*(_row_readers_in(path.stem, path.read_text()) for path in diff.glob('*.rs'))))


@functools.lru_cache(maxsize=None)
def _row_readers_in(stem, text):
    """One file's, kept by its text: a gate asks three times, and its own tests stand
    a gate up some 250 times over the same source (item 5783)."""
    names = set()
    found = [name for _, name, body in ROW_TEST.findall(text) if READS_ROWS.search(body)]
    listed = re.search(r'^batteries! \{\n(.*?)^\}', text, re.S | re.M)
    inside = re.search(r'macro_rules! batteries \{.*?^\}', text, re.S | re.M)
    for name in found:
        if inside and f'fn {name}(' in inside[0]:
            names |= {f'diff::{stem}::{ordinal}::{name}'
                      for ordinal in re.findall(r'^\s*(\w+): \d+,', listed[1], re.M)}
        else:
            module = 'tests::' if re.search(r'^\s*(?:pub\(\w+\) )?mod tests \{', text, re.M) else ''
            names.add(f'diff::{stem}::{module}{name}')
    return frozenset(names)


def last_readers():
    """The tests that read what a run's other tests leave (`isolated_tests.LAST`)."""
    from isolated_tests import LAST
    return LAST


# **Old tests that run in the whole gates alone** (DECISIONS 225 §4, its second
# place), by exact name, each with the readers that stand for it alone at a
# landing's gate, a lane's or a scoped booking's (`*`: every battery's).
# `whole_gates_faults` holds each reader to `row_readers`, to `PINS_ALONE`
# beside one of those, or to `WINDOWS_READERS`, and each old name to a test in the
# source that is no reader. A pass moves a family here: the ends of the closed
# games, the ends and the arms of the thirty-ninth to the forty-fifth, the gates
# of the last three and the orders of the forty-third and the forty-fourth by
# DECISIONS 226, held assertion for assertion at a landing's stride; and by
# DECISIONS 227 the orders of the forty-fifth, the four families of the
# forty-sixth, the ends of the thirty-seventh and the thirty-eighth, and
# `coverage`'s own walk of every window.
#
# **Not here, by the ruling of 226:**
# - the 263 `...held_out_games_score_as_pinned...`: their reader holds what they
#   hold on a dense row only;
# - the three score games of no battery, `held_fought`'s one and `held_orders`'
#   two: they have no reader.
WHOLE_GATES_ALONE = {
    'diff::game_end::tests::every_game_the_original_closes_ends_on_its_tick_in_ours': (
        'diff::held_all::*::the_rows_end_as_the_original_s_games_do',
        'diff::game_end::tests::the_ends_pins_are_the_closed_rows',
    ),
    'diff::game_end::tests::the_chairs_rows_lose_who_the_original_s_coverage_says': (
        'diff::game_end::tests::the_chairs_rows_of_the_walk_lose_who_the_original_s_coverage_says',
    ),
    'diff::held_thirty_ninth::tests::the_thirty_ninth_s_files_end_in_ours_as_predicted': (
        'diff::held_thirty_ninth::tests::the_thirty_ninth_s_rows_end_as_predicted',
    ),
    'diff::held_fortieth::tests::the_fortieth_s_files_end_in_ours_as_predicted': (
        'diff::held_fortieth::tests::the_fortieth_s_rows_end_as_predicted',
    ),
    'diff::held_forty_first::tests::the_forty_first_s_files_end_in_ours_as_predicted': (
        'diff::held_forty_first::tests::the_forty_first_s_rows_end_as_predicted',
    ),
    'diff::held_forty_second::tests::the_forty_second_s_files_end_in_ours_as_predicted': (
        'diff::held_forty_second::tests::the_forty_second_s_rows_end_as_predicted',
    ),
    'diff::held_forty_third::tests::the_forty_third_s_files_end_in_ours_as_predicted': (
        'diff::held_forty_third::tests::the_forty_third_s_rows_end_as_predicted',
    ),
    'diff::held_forty_fourth::tests::the_forty_fourth_s_files_end_in_ours_as_predicted': (
        'diff::held_forty_fourth::tests::the_forty_fourth_s_rows_end_as_predicted',
    ),
    'diff::held_forty_fifth::tests::the_forty_fifth_s_files_end_in_ours_as_predicted': (
        'diff::held_forty_fifth::tests::the_forty_fifth_s_rows_end_as_predicted',
    ),
    'diff::held_thirty_ninth::tests::the_thirty_ninth_s_files_enter_each_kind_by_its_arm': (
        'diff::held_thirty_ninth::tests::the_thirty_ninth_s_rows_enter_each_kind_by_its_arm',
        'diff::held_thirty_ninth::tests::the_thirty_ninth_s_rows_enter_the_original_s_handlers',
    ),
    'diff::held_fortieth::tests::the_fortieth_s_files_enter_each_kind_by_its_arm': (
        'diff::held_fortieth::tests::the_fortieth_s_rows_enter_each_kind_by_its_arm',
        'diff::held_fortieth::tests::the_fortieth_s_rows_enter_the_original_s_handlers',
    ),
    'diff::held_forty_first::tests::the_forty_first_s_files_enter_each_kind_by_its_arm': (
        'diff::held_forty_first::tests::the_forty_first_s_rows_enter_each_kind_by_its_arm',
        'diff::held_forty_first::tests::the_forty_first_s_rows_enter_the_original_s_handlers',
    ),
    'diff::held_forty_second::tests::the_forty_second_s_files_enter_each_kind_by_its_arm': (
        'diff::held_forty_second::tests::the_forty_second_s_rows_enter_each_kind_by_its_arm',
        'diff::held_forty_second::tests::the_forty_second_s_rows_enter_the_original_s_handlers',
    ),
    'diff::held_forty_third::tests::the_forty_third_s_files_enter_each_kind_by_its_arm': (
        'diff::held_forty_third::tests::the_forty_third_s_rows_enter_each_kind_by_its_arm',
    ),
    'diff::held_forty_fourth::tests::the_forty_fourth_s_files_enter_each_kind_by_its_arm': (
        'diff::held_forty_fourth::tests::the_forty_fourth_s_rows_enter_each_kind_by_its_arm',
    ),
    'diff::held_forty_fifth::tests::the_forty_fifth_s_files_enter_each_kind_by_its_arm': (
        'diff::held_forty_fifth::tests::the_forty_fifth_s_rows_enter_each_kind_by_its_arm',
    ),
    'diff::held_forty_third::tests::the_forty_third_s_files_open_their_gates': (
        'diff::held_forty_third::tests::the_forty_third_s_rows_open_their_gates',
    ),
    'diff::held_forty_fourth::tests::the_forty_fourth_s_files_open_their_gates': (
        'diff::held_forty_fourth::tests::the_forty_fourth_s_rows_open_their_gates',
    ),
    'diff::held_forty_fifth::tests::the_forty_fifth_s_files_open_their_gates': (
        'diff::held_forty_fifth::tests::the_forty_fifth_s_rows_open_their_gates',
    ),
    'diff::held_forty_third::tests::the_forty_third_s_files_hold_only_what_a_person_can_send': (
        'diff::held_forty_third::tests::the_forty_third_s_rows_hold_only_what_a_person_can_send',
    ),
    'diff::held_forty_fourth::tests::the_forty_fourth_s_files_hold_only_what_the_original_takes': (
        'diff::held_forty_fourth::tests::the_forty_fourth_s_rows_hold_only_what_the_original_takes',
    ),
    'diff::held_thirty_seventh::tests::the_thirty_seventh_s_files_end_in_ours_as_predicted': (
        'diff::held_thirty_seventh::tests::the_thirty_seventh_s_rows_end_as_predicted',
    ),
    'diff::held_thirty_eighth::tests::the_thirty_eighth_s_files_end_in_ours_as_predicted': (
        'diff::held_thirty_eighth::tests::the_thirty_eighth_s_rows_end_as_predicted',
    ),
    'diff::held_forty_fifth::tests::the_forty_fifth_s_files_hold_only_what_the_original_takes': (
        'diff::held_forty_fifth::tests::the_forty_fifth_s_rows_hold_only_what_the_original_takes',
    ),
    'diff::held_forty_sixth::tests::the_forty_sixth_s_files_end_in_ours_as_predicted': (
        'diff::held_forty_sixth::tests::the_forty_sixth_s_rows_end_as_predicted',
    ),
    'diff::held_forty_sixth::tests::the_forty_sixth_s_files_enter_each_kind_by_its_arm': (
        'diff::held_forty_sixth::tests::the_forty_sixth_s_rows_enter_each_kind_by_its_arm',
        'diff::held_forty_sixth::tests::the_forty_sixth_s_rows_enter_the_original_s_handlers',
    ),
    'diff::held_forty_sixth::tests::the_forty_sixth_s_files_open_their_gates': (
        'diff::held_forty_sixth::tests::the_forty_sixth_s_rows_open_their_gates',
    ),
    'diff::held_forty_sixth::tests::the_forty_sixth_s_files_hold_only_what_the_original_takes': (
        'diff::held_forty_sixth::tests::the_forty_sixth_s_rows_hold_only_what_the_original_takes',
        'diff::held_forty_sixth::tests::the_forty_sixth_s_rows_hold_the_orders_past_the_parting',
    ),
    'diff::coverage::every_parsed_field_is_compared_by_the_instrument_or_pinned': (
        'diff::coverage_rows::every_parsed_field_is_compared_by_a_widening_or_pinned',
    ),
}
# A test that walks nothing and holds a pin its readers do not.
PINS_ALONE = ('diff::game_end::tests::the_ends_pins_are_the_closed_rows',)
# **A reader of the run's own rows, and the one old test it stands for** (DECISIONS
# 227): it reads what the widenings of its own run left (item 5780), so it says no
# walk's stride and is none of `row_readers`, and the runner starts it last
# (`isolated_tests.LAST`). It stands for no other test, and nothing else for its own.
WINDOWS_READERS = {
    'diff::coverage_rows::every_parsed_field_is_compared_by_a_widening_or_pinned':
        'diff::coverage::every_parsed_field_is_compared_by_the_instrument_or_pinned',
}


def named_whole(name, filters):
    """The filters that are a test's own name: the whole of it, or its last parts."""
    return [f for f in filters if f'::{name}'.endswith(f'::{f}')]


def old_named(word):
    """The old tests a lane's word runs: those a filter of it matches, and
    of a windows' reader's own only by its name. Any other filter that matches
    one (`coverage::`, which a brief names) asks for its reader."""
    of_windows = set(WINDOWS_READERS.values())
    return [name for name in WHOLE_GATES_ALONE
            if (named_whole(name, word) if name in of_windows else any(f in name for f in word))]


def windows_readers_left(filters):
    """The windows' readers a gate that leaves widenings out leaves with
    them: each would walk every window whose widening is left (item 5780). A
    filter that matches the reader, or its old test in part, keeps it."""
    return [reader for reader, old in WINDOWS_READERS.items()
            if not any(f in reader or (f in old and not named_whole(old, [f])) for f in filters)]


TAKES_WINDOWS = re.compile(r'\A\s*let dir = directory\(\);\n'
                           r'\s*let \(walks, \w+\) = taken\(WINDOWS, dir\.as_deref\(\)\).*^\s*judge\(&walks\);\s*\Z', re.S | re.M)
WALKS_WINDOWS = re.compile(r'^\s*let walks = walk_by_module\(&WINDOWS\.iter\(\)\.collect::<Vec<_>>\(\), \w+\(\)\);\n'
                           r'.*^\s*judge\(&walks\);\s*\Z', re.S | re.M)
# A macro's module is kept under its variable's name, which is no test's.
MODULE = re.compile(r'^( *)(?:\$\()?(?:pub(?:\([^)\n]*\))? )?mod (\$?\w+) \{$', re.M)


def tests_of(text):
    """`{[<module>::]<name>: body}` of a source file's tests, the modules those
    that stand open around each."""
    modules = []
    for module in MODULE.finditer(text):
        end = re.compile(rf'^{module[1]}\}}', re.M).search(text, module.end())
        modules.append((module.start(), end.start() if end else len(text), module[2]))
    return {'::'.join([*(name for start, end, name in modules if start < test.start() < end), test[2]]): test[3]
            for test in ROW_TEST.finditer(text)}


def tests_in_source(root=ROOT):
    """The whole paths of `rondata::diff`'s tests, `diff::<file>::[<module>::]<name>`."""
    diff = Path(root) / 'crates/rondata/src/diff'
    return {f'diff::{path.stem}::{name}' for path in diff.glob('*.rs') for name in tests_of(path.read_text())}


def not_in_source(names=WHOLE_GATES_ALONE, root=ROOT):
    """Those of `names` that are no test's whole path."""
    found = tests_in_source(root)
    return [n for n in names if n not in found]


def windows_faults(reader, old, read):
    """Where a windows' reader and its old test do not come to one judge over
    one list of windows; `read` gives the text of a file of `diff/`."""
    def body(name):
        _, stem, *rest = name.split('::')
        text = read(f'{stem}.rs')
        return text, tests_of(text).get('::'.join(rest), '')
    (text, takes), (_, walks) = body(reader), body(old)
    own = re.search(rf'^use super::{old.split("::")[1]}::\{{([^}}]*)\}};', text, re.M)
    shared = {'WINDOWS', 'judge'} <= set(re.findall(r'\w+', own[1])) if own else False
    return ([f"{reader}: takes no windows' rows to its old test's judge"] if not shared or not TAKES_WINDOWS.search(takes)
            else []) + ([] if WALKS_WINDOWS.search(walks) else [f'{old} does not end in the judge of every window'])


def whole_gates_faults(table=None, root=ROOT):
    """What is wrong with `WHOLE_GATES_ALONE`: an old name that is no test's or
    is a reader, which would then run at no landing's gate; an entry with no
    reader; a name given for one that reads no row; and a windows' reader that
    is not what `WINDOWS_READERS` says of it or stands for another's old test."""
    table = WHOLE_GATES_ALONE if table is None else table
    readers, diff = row_readers(root), Path(root) / 'crates/rondata/src/diff'
    pairs = WINDOWS_READERS.items()
    names = dict.fromkeys([*table, *PINS_ALONE, *(name for pair in pairs for name in pair)])
    gone = not_in_source(names, root)
    faults = [f'{n}: no test in the source' for n in gone]
    for reader, old in pairs:
        if reader not in last_readers():
            faults.append(f'{reader} is not in `isolated_tests.LAST`: it would start before its rows are there')
        if not {reader, old} & set(gone):
            faults += windows_faults(reader, old, lambda name: (diff / name).read_text())
    for old, stand in table.items():
        found = {name: fnmatch.filter(readers, name) for name in stand}
        if old in readers or old in WINDOWS_READERS:
            faults.append(f'{old} is a reader itself')
        own = {reader for reader, its in pairs if its == old}
        if own and set(stand) != own:
            faults.append(f"{old} has not its reader of the windows' rows alone beside it")
        if not own and not any(found.values()):
            faults.append(f'{old} has no reader of a row')
        faults += [f'{old}: {name} stands for {WINDOWS_READERS[name]} alone' for name in stand
                   if name in WINDOWS_READERS and name not in own]
        faults += [f'{old}: {name} reads no row' for name, of in found.items()
                   if not of and name not in PINS_ALONE and name not in WINDOWS_READERS]
    return faults


# The on-disk caches' verifiers, which a booking's whole gate runs (DECISIONS
# 75), and the paths that are the gate's own tools or lists: a lane that touches
# one gates with them on (225 §7; the drain of 2026-12-30 was red on four lists
# no lane's gate could have seen).
VERIFIERS = ('RON_VERIFY_ORACLE', 'RON_VERIFY_SETUP_OBSERVATIONS', 'RON_VERIFY_EMU')
# What a gate itself writes of the names a record holds (`reads.ENV_PREFIXES`), beside the walk's and its verifiers'.
GATE_WRITES = ('RON_INSTALL', 'RON_GATE_RESOURCE_POLICY', 'RON_GATE_SHADOW_FROM', 'ATTRITION_GATE_RUN', *walks.VARIABLES)


def callers_own(environ, env, verify):
    """`NAME=value` of each variable of ours that `environ`, the caller's, had and the gate's `env`
    hands on as it was: `RON_LOBBY_ONLY` narrows a test that is then `ok` (item 5791)."""
    return [f'{name}={env[name]}' for name in sorted(env) if name.startswith(ENV_PREFIXES) and name in environ
            and name not in GATE_WRITES + (VERIFIERS if verify else ())]


GATE_S_OWN = ('tools/release_gate.py', 'tools/isolated_tests.py', 'tools/walks.py', 'tools/reads.py', 'tools/reads/',
              'tools/kept.py', 'docs/audit/reads/')


def verifiers_owed(touched):
    """The paths of a branch that put the verifiers on in its lane's gate; a
    branch that cannot be read owes them."""
    return [UNREAD_BRANCH] if touched is None else [p for p in touched if p.startswith(GATE_S_OWN)]


def verifiers_line(on, owed, lane):
    names = ', '.join(VERIFIERS)
    if on:
        return f"Verifiers: on ({names})" + (f': the branch moves the gate\'s own ({owed[0]}'
                                             f"{', …' if len(owed) > 1 else ''})" if owed and lane else '')
    return f'Verifiers: off, a whole booking gate runs them ({names}): this gate reads the caches unchecked'


def reader_filters(paths, root=ROOT):
    """The readers of the batteries whose pins or ends `paths` move, as filters
    of a lane: `held_all`'s module of each `held_<ordinal>.rs`, and every one for
    a file that is no one battery's (`held_out.rs`, `game_end.rs`, no branch)."""
    text = (Path(root) / 'crates/rondata/src/diff/held_all.rs').read_text()
    listed = re.search(r'^batteries! \{\n(.*?)^\}', text, re.S | re.M)
    ordinals = set(re.findall(r'^\s*(\w+): \d+,', listed[1], re.M))
    named = {Path(p).stem.removeprefix('held_') for p in paths}
    if not named <= ordinals:
        return ['diff::held_all::']
    return [f'diff::held_all::{ordinal}::' for ordinal in sorted(named)]


def walk_mode(*, whole_booking, skips, readers):
    """What the release step walks ahead of the tests (`tools/walks.py`)."""
    if whole_booking:
        return 'cold'
    every_game_s = {name for name in readers if name.startswith('diff::held_all::')}
    return 'off' if every_game_s & set(skips) or not every_game_s else 'landing'


def moved_pins(base, touched, run=subprocess.run):
    """`(runs, paths)`: the runs whose row entry a branch moves (a sampled walk
    could not hold a pin it makes whole; DECISIONS 224 §6), and the battery modules
    they stand in; `(['all'], [])` where the branch cannot be read: `game_end_moves`
    is what keeps a lane's readers there."""
    if touched is None:
        return ['all'], []
    held = [p for p in touched if HELD_MODULE.match(p)]
    if not held:
        return [], []
    try:
        fork = run(['git', 'merge-base', base, 'HEAD'], capture_output=True, text=True,
                   cwd=ROOT, check=True).stdout.strip()
    except subprocess.CalledProcessError:
        return ['all'], []
    moved = {path: entries_moved(fork, path, run) for path in held}
    return sorted({f'run{r}' for runs in moved.values() for r in runs}), [p for p in held if moved[p]]


def walk_red(log):
    """What the walk said where it was red, off a release step's log; None
    where it was not."""
    try:
        lines = Path(log).read_text(errors='replace').splitlines()
    except OSError:
        return None
    said = [line.split(': ', 1)[1] for line in lines if line.startswith('Walk red (')]
    return '; '.join(said) or None


def over_budget(seconds, budget):
    """A row a budget leaves: over it, and every row under a zero budget
    (DECISIONS 132), the file's 0.00 rows included."""
    return budget <= 0 or seconds > budget


def lane_skips(timings, tests, budget=LANE_BUDGET_SECONDS, kept=PAPERWORK_GUARDS):
    """The timed tests a gate leaves to the next gate: every name over
    `budget` (`over_budget`), which no word filter in `tests` names, and
    which `kept` does not keep (`PAPERWORK_GUARDS`; a lane's `LANE_KEPT`).
    `timings` is the file's text: `seconds<TAB>name` rows, `#` comments."""
    return sorted(name for seconds, name in _timed_rows(timings)
                  if over_budget(seconds, budget) and not any(f in name for f in tests)
                  and not is_kept(name, kept))


def kept_line(paperwork, kept=PAPERWORK_GUARDS):
    """The `Lane suite:` line's clause for the paperwork the budget kept."""
    if not paperwork:
        return ''
    why = 'item 3373' + ('; the lane pins, DECISIONS 132' if kept != PAPERWORK_GUARDS else '')
    return f"; {len(paperwork)} over budget kept as paperwork ({', '.join(kept)}; {why})"


def lane_paperwork(timings, budget=LANE_BUDGET_SECONDS, kept=PAPERWORK_GUARDS):
    """The timed tests over `budget` a gate keeps because `kept` names them
    — the count its `Lane suite:` line says."""
    return sorted(name for seconds, name in _timed_rows(timings)
                  if over_budget(seconds, budget) and is_kept(name, kept))


def budget_clause(skips, budget):
    """The `Lane suite:` line's count of what the budget left, naming the
    budget it used (DECISIONS 132)."""
    if budget <= 0:
        return (f"{len(skips)} timed tests — every row the timings file names that no filter, paperwork "
                "guard or lane pin keeps, under the lane's own budget 0 s (DECISIONS 132) — left to the")
    return f"{len(skips)} timed tests over {budget:g} s alone left to the"


# Loop 2415 (the thirty-fifth pass): the lane gate leaves the timed
# `diff::` tests to the booking gate (1567), and both kill rules of one
# tranche tripped by that one route — 2384's 144 `aggression` pins and
# 2400's floor 17379 → 14461 were red only at the booking. A branch that
# touches sim code outside `sweep/` or a `rondata::diff` row list can move
# those pins, so its lane gate skips nothing; one that touches neither — a
# sweep batch, a document — cannot, and keeps the fast suite. The
# whole-suite run before the gate (Loop 2409) is then the gate's own.
# The thirty-fifth steer widened the rule from sim and the `diff` row lists
# to every crate (a parser in `rondata` moves every pin) and the workspace
# files, less the three things a pin cannot see: a sweep test, the census
# count and the blind residue (`blind::NEVER`, the functions the documents
# cite and no trace enters — a sweep that cites one moves it; Loop 3087:
# three scoped gates of the fortieth tranche ran every timed test for it
# alone). `--scope` (below) reads the same rule for the booking gate.
# Item 4009 moved the standalone sweeps to `crates/sim/tests/sweep/`; their
# four integration targets are `crates/sim/tests/sweep_*.rs`.
# The pass of 2026-11-12 (DECISIONS 127): and the two leaves of the data
# crate. `TIMINGS` times `rondata` alone; nothing depends on `client`, and
# the painter (`render::silhouette`) is read by the client alone. Both
# facts are asserted by `test_a_leaf_of_the_data_crate_does_not_widen_a_gate`.
NEVER_WIDENS = ('crates/sim/src/sweep/', 'crates/sim/tests/sweep', 'crates/rondata/src/census.rs',
                'crates/rondata/src/blind.rs', 'crates/client/', 'crates/render/src/silhouette.rs')


def lane_widens(paths, row_only=()):
    """The paths of a branch that can move the timed `diff::` pins, less
    the row-list edits `row_only_edits` found (a lane gate's; the booking
    gate passes none)."""
    return sorted(p for p in paths
                  if (p.startswith('crates/') or p in ('Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml'))
                  and not p.startswith(NEVER_WIDENS) and p not in set(row_only))


# Loop 3608 (the fifty-fifth pass): eight of the fifty-fifth tranche's twenty
# landings stood an early-age pair up and touched no sim path, and every one
# of their lane gates ran the whole timed suite — release 16.0–17.7 minutes
# at four threads, the 788 tests over a second among them — for three
# row-list edits and a new file: the pair's `mod` line in `diff.rs`, its
# scored triple in `battery.rs`, its ledger row in `ledger.rs`, and the pair
# module itself. None can move another test's pin: a `mod` line declares, a
# new module is read by nothing that exists, the ledger's rows are the
# `ledger::` guards' (run in every lane gate whatever their timing) and a
# scored triple is read by the pair's own `is_no_other_lobby` (its `--tests`)
# and by the battery's held-out selection, which the booking gate keeps. So a
# lane gate reads the hunks: a path whose every changed line is one of these
# rows, with nothing removed, does not widen it, and a new `.rs` under
# `diff/` does not either. The booking gate's `--scope` keeps the path rule
# — a wrong triple is its to catch — and the policy receipt names the rows.
# The fifty-sixth pass (Loop 3608's sequel): every stand-up of the fifty-sixth
# tranche also added one window's line (`w!(<pair>::<window>),`; item 5780a) to the coverage
# driver and two literal rows to the test kit — the pair's `WIDENINGS` tuple
# and its `AiWord` — so the two paths widened every one of them and zero of
# twenty lane gates kept the fast suite (release 16–24 minutes in every
# journal; the dry run over the tranche's merges says eight of twenty would
# under this reading). The window line is read by the windows' reader, which a
# lane's `coverage::` keeps and its merge's booking gate runs whatever the word
# (that gate widens on the path; DECISIONS 227), the test-kit rows by the fast
# floors guards every lane gate runs; a removed line, a helper, a `use` or a field of another
# name is an edit.
ROW_LISTS = {
    'crates/rondata/src/diff.rs': re.compile(r'^(?:pub )?mod [a-z0-9_]+;$|^#\[cfg\(test\)\]$'),
    'crates/rondata/src/diff/battery.rs': re.compile(r'^\s*\(\d+, \d+, \d+\),$|^\s*//.*$'),
    'crates/rondata/src/ledger.rs': re.compile(r'^\s*\($|^\s*"[^"]*",$|^\s*\),$|^\s*//.*$'),
    'crates/rondata/src/diff/coverage.rs': re.compile(r'^\s*w!\([a-z0-9_]+::[a-z0-9_]+\),$|^\s*//.*$'),
    'crates/rondata/src/diff/testkit.rs': re.compile(
        r'^\s*//.*$|^\s*$|^\s*\($|^\s*\),$|^\s*AiWord \{$|^\s*\},$'
        r'|^\s*"[^"]*",$|^\s*\("[^"]*", \d+\),$|^\s*\d[\d_]*,$|^\s*None,$'
        r'|^\s*Some\("[^"]*"\),$|^\s*Some\(crate::diff::[a-z0-9_]+::[A-Z0-9_]+\),$'
        r'|^\s*crate::diff::[a-z0-9_]+::[A-Z0-9_]+,$'
        r'|^\s*(?:line|map|named|window|endpoint): (?:"[^"]*"|None|Some\("[^"]*"\)),$'
        r'|^\s*word: crate::diff::[a-z0-9_]+::[A-Z0-9_]+,$|^\s*length: \d[\d_]*,$'),
}
NEW_MODULES = 'crates/rondata/src/diff/'


def row_only_edits(base, run=subprocess.run):
    """The branch's paths that cannot move a pin by their content: a new
    module under `diff/`, and a row list (`ROW_LISTS`) whose hunks only add
    rows. Empty when `base` is not a ref this tree knows."""
    try:
        fork = run(['git', 'merge-base', base, 'HEAD'], capture_output=True, text=True,
                   cwd=ROOT, check=True).stdout.strip()
        status = run(['git', 'diff', '--name-status', fork, 'HEAD'], capture_output=True, text=True,
                     cwd=ROOT, check=True).stdout
    except subprocess.CalledProcessError:
        return set()
    found = set()
    changed = {}
    for line in status.splitlines():
        parts = line.split('\t')
        if len(parts) >= 2:
            changed[parts[-1]] = parts[0][:1]
    for path, kind in changed.items():
        if kind == 'A' and path.startswith(NEW_MODULES) and path.endswith('.rs'):
            found.add(path)
    for path, row in ROW_LISTS.items():
        if path not in changed:
            continue
        try:
            diff = run(['git', 'diff', '-U0', fork, 'HEAD', '--', path], capture_output=True, text=True,
                       cwd=ROOT, check=True).stdout
        except subprocess.CalledProcessError:
            continue
        lines = [l for l in diff.splitlines()
                 if (l.startswith('+') or l.startswith('-')) and not l.startswith(('+++', '---'))]
        if lines and all(l.startswith('+') and row.match(l[1:]) for l in lines):
            found.add(path)
    return found


# Loop 3653 (the fifty-seventh pass): every stand-up's lane gate of the
# fifty-seventh tranche fired Loop 3608's rule — 758 timed tests left to the
# booking gate, each gate's `gate-policy.json` says — and still ran 16–19
# release minutes, because `TIMINGS` times the data crate alone and the sim
# crate's five test binaries ran whole: in the pass's replay of 3626's gate
# at four threads, the four emulator sweep targets 583 s and the lib 98 s
# against the data crate's kept set 275 s and the build 84 s (release 17.4).
# A branch that touches no path under `crates/sim/` cannot change those
# binaries, so its lane gate leaves the sim crate to the booking gate, which
# runs it on every merge; the sim paperwork guards (`docs_guard`, `no_float`)
# run in the guard step (`guard.sh --built`) on every lane as before. A sweep
# lane touches `sweep/` and keeps them; a sim edit widened already.
# Widened or not (the fifty-eighth pass, Loop 3653's sequel): the cut was
# first tied to a lane keeping the fast suite, and two of the fifty-eighth
# tranche's nine stand-ups widened on one data-crate file each (3629 a
# comment moved in `battery.rs`, 3665 a debug print in `harness.rs`) and ran
# the five binaries for eleven minutes apiece — release 18.0 and 18.3
# against the cut stand-ups' 5.6–6.9. The sim crate depends on nothing in
# the workspace, so a data-crate edit cannot move them; what can besides a
# path under the crate is the workspace manifest, the lock, the toolchain
# pin and cargo's config, and those keep the crate.
# And `tools/emu/` (Loop 3777, the sixty-third pass): the emulator scripts,
# their shared modules and `sweep_obj.tsv` decide the sweeps' rows, and the
# emu cache keys on them, so a lane that edits only those moves the four
# sweep binaries' verdicts as surely as a crate edit; it keeps the crate.
SIM_CRATE = 'crates/sim/'
# And the two files its library tests read from outside the crate (item
# 5367, the review of 5363): `docs/NATIONS.md` (`cities::nations`' audit
# table) and `tools/memcap.sh` (`memcap_guard`). `docs/` is otherwise the
# paperwork guards', which the guard step runs on every lane. And the file a
# NATIONS row's `loaded at <f>` names under `crates/rondata/src/` (item 5368,
# the review of 5367): the same audit reads it for the field the row cites,
# twenty rows, all `load.rs`. Not the whole of `crates/rondata/src/`, which
# nearly every row lane touches; `TheGuardStepOnALane` reads the table and is
# red on a row naming a file this list does not hold.
# And the lists its binaries' reads are held to (the pass of 2026-12-30,
# fifty-sixth): a list is judged by the tests that ran (`reads.settle`), so a
# line taken out of one was red at the booking alone. No timings file names a
# test of the sim or the client, so a crate that is kept runs them all. The
# client's lists are beside its own inputs.
READS_LISTS = 'docs/audit/reads/'
SIM_BUILD_INPUTS = (SIM_CRATE, 'Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml', '.cargo/',
                    'tools/emu/', 'docs/NATIONS.md', 'tools/memcap.sh', 'crates/rondata/src/load.rs',
                    READS_LISTS + 'lib-sim.tsv', READS_LISTS + 'test-sweep_')


# **A `--no-widen` lane that moves the sim's own source keeps the widenings**
# (the pass of 2026-11-14, second). DECISIONS 83 left every timed pin to the
# booking gate because fifteen of twenty sim-touching lanes moved none. On
# parity's lanes the rate is the other way: two of four fixes (4231's and
# 4242's `get_num_cap` calls) each moved four widening pins, 4231's seen
# first by a red booking gate (15.8 minutes, then 14.7), 4242's seen by the
# lane only because the driver had written the widening run into its brief
# by hand. The 405 widenings are 919 s one at a time by the timings file;
# the census and the rest of the timed corpus stay the booking gate's. The
# sim's tests move no state a dump comparator reads, so they do not count.
# The pass of 2026-11-15: the two families named here first (`_word_frame_is_
# widened_whole`, `_gap_is_walked_whole`) were 405 of the 613 widenings the
# timings file holds, and item 4253's lane ran them and still met a booking
# gate red on 47 of the others (gate-4253: a closing frame's, a contact
# window's). The kept set is the suffix: 613 tests, 1,363 s one at a time.
SIM_WIDENINGS = ('_widened_whole', '_walked_whole')
# **And the harness lobby's start** (DECISIONS 198 §2): the start is state 0
# of every game and the sim builds it. Item 5371's setup rule flagged six
# water regions the original leaves 0; its row's lane gate was green and the
# booking gate went red 28.1 minutes on, on a test the timings file reads at
# 0.85 s, with a revert and two more red gates behind it. The two tests that
# hold the built start to the installed one run 1.6 s together.
SIM_START = ('start_walk::the_harness_lobby_s_',)
SIM_SOURCE = 'crates/sim/src/'


# **A lane's gate runs `game_end::` only where its branch can move it**
# (DECISIONS 197 §2, item 5363). Every row's brief named the filter after a
# booking gate went red on it (DECISIONS 181 §2), and it is about a fifth of
# a parity lane's library CPU (item 5343: 714 CPU-s of item 5337's 2,526).
# In 36 lane gates of the tranche of 2026-12-17 one was red on it, item
# 5315's, on the row it took whole. So the brief no longer names it, and the
# gate keeps it where the branch edits `game_end.rs` (its pins) or a battery
# module's added lines say a row's game ends otherwise in ours: a row whole
# (`first: &[],`, or every line agreed, `agreed: [N; 12],`), or our game over
# on a state (`over: Some(…)`). A new battery whose rows come whole as found
# adds those lines too. Elsewhere the booking gate runs it on the merged tree
# (whole, scoped and tier 1 alike: `held_out_games_score_as_pinned` is all
# tier 1 defers), and a red moves from before the merge to after it.
# Since DECISIONS 226 the filter this keeps runs the ends' pins and the rows'
# readers; the walk of every closed game is the whole gates' (`WHOLE_GATES_ALONE`),
# unless the lane's own word names it.
GAME_END_FILTER = 'game_end::'
GAME_END_SOURCE = 'crates/rondata/src/diff/game_end.rs'
HELD_MODULE = re.compile(r'^crates/rondata/src/diff/held_[a-z0-9_]+\.rs$')
ROW_ENDS = re.compile(r'^\s*(?:first: &\[\],?|agreed: \[[\d_]+; 12\],?|over: Some\(.*|last: Some\(.*)$')
# And a removed line that can move them (item 5367, the review of 5363): a
# row whose game no longer ends in ours (`over: Some(…)` gone), and a row
# the original no longer closes (`last: Some(…)` gone, the count's
# denominator). An added `last: Some(…)` above is a row it closes newly, a
# battery declared with none whole included.
ROW_ENDS_REMOVED = re.compile(r'^\s*(?:over|last): Some\(.*$')
# What `game_end_moves` names where the branch cannot be read (item 5367):
# kept, as every other unreadable case keeps it.
UNREAD_BRANCH = 'the base is not a ref this tree knows'
# **And a row the original closes whose pins the branch moves at all** (item
# 5375). `gate-book-5360` went red on `game_end::` that row 19's lane left:
# the row's first parting moved 0 -> 1 and its game no longer ended in ours,
# with no line the two patterns above match. Replayed over every merge from
# item 5035's to item 5374's, the two patterns left 104 landings that touched
# the sim or a battery, and 12 of them moved `ENDS` or `GAME_END`; 11 of the
# 12 changed a row whose entry carries `last: Some(…)`. A row entry is the
# lines from its `// runNNNN: row R` marker line (a parenthesis may follow:
# `// run2377: row 130 (run2353 …)`) to the next marker or the array's `];`,
# compared whole between the fork and the tip.
ROW_MARK = re.compile(r'^\s*// run(\d+[a-z]?): row \d+(?: \(.*\))?\s*$')
# `held_out.rs` writes its marker on two lines, a bare `// runNNNN` then
# `// row R, …` (the review of item 5375): its 120 rows, 51 of them closed.
RUN_ONLY = re.compile(r'^\s*// run(\d+[a-z]?)\s*$')
ROW_LINE = re.compile(r'^\s*// row \d+\b')
CLOSED_ROW = 'last: Some('


def game_end_moves(base, touched, run=subprocess.run):
    """The paths of a branch (`touched`, from `branch_paths`) that can move
    `diff::game_end`'s pins: `game_end.rs` itself, and a `held_*.rs` battery
    module with an added line `ROW_ENDS` matches or a removed line
    `ROW_ENDS_REMOVED` matches. A battery module whose hunks cannot be read
    counts, the safe side, and so does a branch that cannot be read at all
    (`touched` None), named by the one sentence `UNREAD_BRANCH` in place of
    a path."""
    if touched is None:
        return [UNREAD_BRANCH]
    found = {p for p in touched if p == GAME_END_SOURCE}
    held = [p for p in touched if HELD_MODULE.match(p)]
    if not held:
        return sorted(found)
    try:
        fork = run(['git', 'merge-base', base, 'HEAD'], capture_output=True, text=True,
                   cwd=ROOT, check=True).stdout.strip()
    except subprocess.CalledProcessError:
        return sorted(found | set(held))
    for path in held:
        try:
            diff = run(['git', 'diff', '-U0', fork, 'HEAD', '--', path], capture_output=True, text=True,
                       cwd=ROOT, check=True).stdout
        except subprocess.CalledProcessError:
            found.add(path)
            continue
        if any((l.startswith('+') and not l.startswith('+++') and ROW_ENDS.match(l[1:]))
               or (l.startswith('-') and not l.startswith('---') and ROW_ENDS_REMOVED.match(l[1:]))
               for l in diff.splitlines()):
            found.add(path)
        elif closed_rows_moved(fork, path, run):
            found.add(path)
    return sorted(found)


def row_entries(text):
    """A battery module's row entries, `{run: lines}`: each from its
    `// runNNNN: row R` marker, or the two-line `// runNNNN` and `// row R,
    …` that `held_out.rs` writes, to the next marker or a closing `];`."""
    entries, run_, lines = {}, None, []
    text_lines = text.splitlines()
    for i, line in enumerate(text_lines):
        mark = ROW_MARK.match(line) or (
            RUN_ONLY.match(line) if i + 1 < len(text_lines) and ROW_LINE.match(text_lines[i + 1]) else None)
        if mark or (run_ is not None and line.startswith('];')):
            if run_ is not None:
                entries[run_] = '\n'.join(lines)
            run_, lines = (mark.group(1) if mark else None), []
        elif run_ is not None:
            lines.append(line)
    if run_ is not None:
        entries[run_] = '\n'.join(lines)
    return entries


def closed_rows_moved(fork, path, run=subprocess.run):
    """Of `entries_moved`, those that carry `last: Some(…)` on either side: a
    row whose game the original closes and whose pins the branch moves (item
    5375)."""
    return sorted(r for r, sides in entries_moved(fork, path, run).items() if CLOSED_ROW in sides)


def entries_moved(fork, path, run=subprocess.run):
    """The runs of a battery module whose entry differs between `fork` and
    HEAD, each with both sides' text. A side that cannot be shown (a module
    new or gone) reads as no entries."""
    def show(rev):
        try:
            return run(['git', 'show', f'{rev}:{path}'], capture_output=True, text=True,
                       cwd=ROOT, check=True).stdout
        except subprocess.CalledProcessError:
            return ''
    before, after = row_entries(show(fork)), row_entries(show('HEAD'))
    return {r: before.get(r, '') + after.get(r, '') for r in set(before) | set(after)
            if before.get(r) != after.get(r)}


def game_end_line(ends):
    """The receipt's line for a lane whose brief did not name the filter."""
    if ends == [UNREAD_BRANCH]:
        return (f"Lane game end: {GAME_END_FILTER} kept — the branch cannot be read ({UNREAD_BRANCH}; "
                "DECISIONS 197 §2, item 5367)")
    if ends:
        return (f"Lane game end: {GAME_END_FILTER} kept — the branch can move its pins "
                f"({', '.join(ends)}; DECISIONS 197 §2)")
    return (f"Lane game end: {GAME_END_FILTER} left to the booking gate — the branch takes no row whole, "
            "ends no game otherwise, moves no row the original closes and leaves game_end.rs "
            "(DECISIONS 197 §2, item 5375)")


# **A lane's gate runs `coverage::` only where its branch can move it**
# (DECISIONS 198 §2; parked 5363a). The two coverage pins read the dump's
# keys against `rondata`'s readers and the sim's own fields, and `rondata`
# is built from itself, the sim, the render core and `fixed`: it never
# depends on the client. An `input` lane's brief names the filter
# (`brief.ALWAYS_TESTS`), and on the twelve kept client lane gates item 5363
# read it was 386 to 456 CPU-s, 79 to 80 % of the `rondata` library on nine
# of them. A lane whose word names the filter keeps it where its branch
# touches a path `rondata` is built from, or cannot be read; elsewhere the
# booking gate runs it on the merged tree, as it runs it for a row's lane
# (DECISIONS 197 §2).
COVERAGE_FILTER = 'coverage::'
COVERAGE_BUILD_INPUTS = ('crates/rondata/', 'crates/sim/', 'crates/render/', 'crates/fixed/', 'Cargo.toml',
                         'Cargo.lock', 'rust-toolchain.toml', '.cargo/')


def coverage_moves(touched):
    """The paths of a branch (`touched`, from `branch_paths`) that can move
    `diff::coverage`'s pins: any path `rondata` is built from. A branch
    that cannot be read (`touched` None) is named by `UNREAD_BRANCH`, kept."""
    if touched is None:
        return [UNREAD_BRANCH]
    return sorted(p for p in touched if p.startswith(COVERAGE_BUILD_INPUTS))


def coverage_line(moves):
    """The receipt's line for a lane whose word names `coverage::`."""
    if moves == [UNREAD_BRANCH]:
        return (f"Lane coverage: {COVERAGE_FILTER} kept — the branch cannot be read ({UNREAD_BRANCH}; "
                "DECISIONS 198 §2)")
    if moves:
        shown = ', '.join(moves[:3]) + (f' and {len(moves) - 3} more' if len(moves) > 3 else '')
        return (f"Lane coverage: {COVERAGE_FILTER} kept — the branch can move its pins "
                f"({shown}; DECISIONS 198 §2)")
    return (f"Lane coverage: {COVERAGE_FILTER} left to the booking gate — the branch touches no path "
            "rondata is built from (DECISIONS 198 §2)")


def sim_source_moved(touched):
    """The paths of a branch that are the sim's own source: under
    `SIM_SOURCE` and not a test file (`tests.rs`, `*_tests.rs`, a `tests/`
    directory)."""
    return sorted(p for p in (touched or [])
                  if p.startswith(SIM_SOURCE) and p.endswith('.rs')
                  and not p.endswith('tests.rs') and '/tests/' not in p)


# **A gate keeps four days of report directories** (Loop 4156; the pass of
# 2026-11-14, second). Each gate made one under the temp dir, up to 73 MB,
# and nothing removed any: 2,318 were swept by hand on 2026-11-11 and 295
# stood three days later. They are also the only record of a lane's gate,
# which a pass reads for its tranche (the tables of DECISIONS 133), so the
# sweep keeps what a pass can still want and runs where the directory is
# made. A gate runs under an hour; two days cannot touch a live one.
# **Two days since the pass of 2026-11-23, second** (DECISIONS 155 §6): 440
# stood at four, 21.3 GiB, and a pass has followed every tranche within a
# day since 2026-11-14. **And the diff viewer's exports go by the same age**
# (`rondata::debug_view::failure_path`'s directory): 851 stood, 8.9 GiB,
# 11 MB from its acceptance test on every release run since 2026-11-11.
# **One day since the pass of 2026-12-01** (DECISIONS 168 §6): two tranches
# a day since 2026-11-28, a pass within hours of each, and two days of them
# stood at 11 GB the drain cleared by hand (43 directories, 2.5 GiB, the
# hour after).
REPORT_KEEP_DAYS = 1
REPORT_PREFIX = 'attrition-gate-'
FAILURES_DIR = 'attrition-diff-failures'


def sweep_reports(tmp, now=None, keep_days=REPORT_KEEP_DAYS):
    """Remove the gate report directories under `tmp` last modified more
    than `keep_days` ago, and the diff viewer's `.html` exports of that
    age; the count removed. Never raises: a directory another process
    holds is left for the next gate."""
    now = time.time() if now is None else now
    removed = 0
    for path in sorted(Path(tmp).glob(REPORT_PREFIX + '*')):
        try:
            if path.is_symlink() or not path.is_dir() or now - path.stat().st_mtime <= keep_days * 86400:
                continue
            shutil.rmtree(path)
            removed += 1
        except OSError:
            continue
    for path in sorted((Path(tmp) / FAILURES_DIR).glob('*.html')):
        try:
            if path.is_symlink() or not path.is_file() or now - path.stat().st_mtime <= keep_days * 86400:
                continue
            path.unlink()
            removed += 1
        except OSError:
            continue
    return removed


def sim_crate_left(touched, *, lane, whole):
    """Whether a lane gate leaves the sim crate's test binaries to the
    booking gate: a lane, not `--whole`, whose branch (`touched`, None when
    the base is not a ref) touches nothing the binaries are built from
    (`SIM_BUILD_INPUTS`) — widened or not."""
    return bool(lane and not whole and touched is not None
                and not any(p.startswith(SIM_BUILD_INPUTS) for p in touched))


# **The client crate's targets, the same way** (the pass of 2026-11-13,
# second; DECISIONS 132 §6). The client's clock test
# (`crates/client/tests/clock.rs`) is a wall-clock ceiling test: it ran
# 218–362 s beside the rondata lib on lanes 4200 and 4203, and it is behind
# 2 of the 7 red gate logs on disk (4171, 4179), both under load — p99 over
# its ceiling, green on the next run. TIMINGS times the data crate alone, so
# no budget ever left it, and with a lane's own budget at zero the data
# crate's library no longer hides it: its side lane (the clock, the client
# lib's 43–75 s) becomes the release step's wall. A branch that touches no
# path under `crates/client/` or `crates/render/` (the painter the client
# draws with) — nor the workspace manifest, the lock, the toolchain pin or
# cargo's config — leaves the client's targets to the booking gate, which
# runs them on the merged tree; lane mode only, never under `--whole`, and
# widened or not, as the sim crate's cut. The render and fixed crates'
# own targets keep running: 0–239 s and 0–52 s on those lanes' report dirs,
# and a render lane's own.
CLIENT_PACKAGE = 'client'
CLIENT_BUILD_INPUTS = ('crates/client/', 'crates/render/', 'Cargo.toml', 'Cargo.lock', 'rust-toolchain.toml',
                       '.cargo/', *(f'{READS_LISTS}{name}.tsv' for name in ('bin-client', 'test-app', 'test-clock')))


def client_crate_left(touched, *, lane, whole):
    """Whether a lane gate leaves the client crate's test targets (its lib
    and `clock`) to the booking gate: a lane, not `--whole`, whose branch
    (`touched`, None when the base is not a ref) touches nothing under
    `CLIENT_BUILD_INPUTS` — widened or not (DECISIONS 132 §6)."""
    return bool(lane and not whole and touched is not None
                and not any(p.startswith(CLIENT_BUILD_INPUTS) for p in touched))


# **The booking gate measures the clock on a quiet host** (the pass of
# 2026-11-15). The clock test is a wall-clock ceiling (p99 frame 20 ms,
# `render::clock::CLOCK`) that ran inside the release step beside the gate's
# own eight test threads and beside lanes' gates, and broke booking gates
# 4255 ("first p99 frame 20.75 ms (host load 14.06); then 22.82 ms (host
# load 13.47)") and 4263 ("first 24.73 ms (host load 20.46); then 22.65 ms
# (host load 15.57)") this tranche, and 4171, 4179 and 4219 before; alone at
# load 7.5 it reads p99 14 ms. Its own rule waits only above the core count,
# and the breaks came at 13.5 to 15.6. So a booking gate (scoped or whole)
# `--skip`s it in the release step and runs it last, alone, under a lease of
# the whole host budget (`phase_budget`) taken by draining
# (`resource_budget.py --drain`: each slot it takes it keeps, so lanes'
# tests already admitted end into it and none is admitted beside it). The
# gate's own release step is over by then. ~~A lane gate is unchanged: one
# that touches the client runs the clock in its release step~~, one that does
# not leaves the client crate (`client_crate_left`).
#
# **A lane that touches the client runs it the same way, and never drains**
# (the pass of 2026-11-23). Inside a lane's release step the clock ran beside
# the lane's own four test threads and beside the other lanes: two of that
# tranche's five client lanes landed on a gate that exited 1 on it (4581: p99
# 28.41 ms at host load 24.6, then 27.30 at 15.7; 4582: 25.84 at 47.1, then
# 20.68 at 15.4) and argued the red away in their journals, which is a
# worker's own reading of a log (parked 969), while the thirteen booking
# gates of the same tranche read `Clock: green beside load` thirteen times.
# So a lane `--skip`s it in the release step and runs it after, under the
# same two-slot lease. A red there is printed on the `Clock:` line and left
# to the booking gate, which measures the merged tree alone: a drain from a
# lane would stall the booking gate and every other lane behind it, and a
# wall-clock ceiling read beside three lanes is not a measurement of the
# branch.
#
# **A green beside load is a green; only a red drains** (the pass of
# 2026-11-16). On the eight scoped booking gates after that pass (4284,
# 4283, 4159r12a, 4286, 4287, 4159r12b, 4288, 4159r12c) the drained lease
# waited 157, 0, 50, 774, 80, 1494, 0 and 1082 s — 60.6 of those gates'
# 193.3 minutes — for a clock that ran about 8 s each time: a drain waits
# for the longest lease admitted anywhere on the host (a lane's or a
# builder's whole test run), and admits no newcomer while it waits, so the
# lanes stalled behind it too. Foreign load can only slow a frame, so the
# `clock` step is two attempts in one step (`_run_clock`): first under a
# small ordinary lease (`CLOCK_BESIDE_LOAD`), and only if that is red,
# again under the drained lease of the whole host as above, whose verdict
# is the step's. The log says which on one `Clock:` line. The test's own
# rule (`crates/client/tests/clock.rs`) still runs inside each attempt: a
# broken first session waits for the one-minute load to fall to the core
# count, up to 30 s in a first attempt (a booking gate's or a lane's) and
# 600 s under the drained lease or in a hand run, before a second session
# is measured. **A lane's attempt takes the booking probe's 30 s** (item
# 5348): its red is left to the booking gate whatever the second session
# reads, so the 600 s bought no verdict, and item 5344's lane gate spent
# 10.7 minutes on it (red at load 24.86, 600 s beside load 41, red again). Only two broken
# sessions are red. The first attempt's reservation: the client's own
# session is one process whose peak resident set the ceilings pin at 320
# MiB (`render::clock::CLOCK`), beside a one-thread test harness and cargo's
# freshness check over binaries the release step already built — two slots
# and 2 GiB, the reflex's slots at half its memory.
CLOCK_TARGET = 'clock'
CLOCK_TEST = 'the_great_lakes_lobby_plays_under_the_clock_s_ceilings'
CLOCK_BESIDE_LOAD = (2, 2048)

# **A drained session on a host over its cores is unmeasured, and a scoped
# booking gate leaves it to the next whole gate** (the pass of 2026-12-20,
# second). `gate-book-5403` read p99 24.36 ms at load 48.79, drained, waited
# 225 s for the host to fall to 15.95 on 16 cores and read 25.17 ms as the
# second session ended at 16.52: over its cores by the test's own predicate,
# which the wait's end had stood in for. The gate went red, a hand run of the
# clock stayed at load 61.75 for its 600 s, and the tranche went on past the
# red on the driver's reading of it; the drain's whole gate, at load 4.4 to
# 10.6, read `Clock: green beside load`. The drain empties the leases; it
# cannot empty what no lease holds. So the test says `unmeasured, re-run` of
# a second session that ended over the cores as it does of a wait that ran
# out (`crates/client/tests/clock.rs`, `verdict`), and a **scoped** booking
# gate that reads those words in its drained attempt's log, and not the
# words of a break twice running, prints one `Clock:` line and goes on. A
# whole gate stays red on it: the handover's gate is the measurement, on a
# drained host, and a driver's reading of a red is no longer part of the
# chain.
CLOCK_UNMEASURED = 'unmeasured, re-run'
CLOCK_TWICE = 'breaks its ceilings twice running'


def _clock_unmeasured(log):
    """The drained attempt's own log calls its red a loaded host's."""
    try:
        text = Path(log).read_text(errors='replace')
    except OSError:
        return False
    return CLOCK_UNMEASURED in text and CLOCK_TWICE not in text


# **The offline step beside load** (the pass of 2026-12-20, second). Its
# wall-clock tests — a cancelled lease reaped in 5 s, a drain's 0.4 s
# patience, a mock gate back in 5 s, a hung mutant's grandchild in 12 — went
# red at host loads of 185 to 263 on 16 cores at three booking gates
# (`gate-book-5423`, `-5434`, `-5434b`) and at 49 to 103 at three of item
# 5440's lane gates, which stopped there and printed no `Lane verdict:`. Each
# passed alone. A red beside a host over its cores is therefore run once
# more, after the host falls under them or the wait runs out (`_run_offline`,
# the clock's two attempts); a red on a host within its cores is a red at
# once. A booking gate waits the clock's ten minutes and its second red is
# the step's. A lane waits the probe's 30 s, and one whose branch touches
# nothing under `tools/` (`offline_left`) leaves a second red on a host still
# over its cores to the booking gate, which runs the step on the merged tree.
OFFLINE_QUIET_BOOKING = 600
OFFLINE_QUIET_LANE = 30
QUIET_POLL = 5
OFFLINE_BUILD_INPUTS = ('tools/',)
quiet_sleep = time.sleep


def offline_left(touched, *, lane):
    """A lane whose branch (`touched`, None when the base is not a ref)
    touches nothing the offline step runs from."""
    return bool(lane and touched is not None
                and not any(p.startswith(OFFLINE_BUILD_INPUTS) for p in touched))


def wait_for_quiet(cores, within, *, load, poll=QUIET_POLL):
    """From a first reading `load`, poll the one-minute load until it is at
    or under `cores`, for at most `within` seconds: the seconds waited and
    the last load read."""
    waited = 0
    while load is not None and load > cores and waited < within:
        CHILDREN.check()  # Another step's red ends the wait.
        quiet_sleep(poll)
        waited += poll
        load = host_load()
    return waited, load


OFFLINE_RED = re.compile(r'^(?:(?:FAIL|ERROR|UNEXPECTED SUCCESS): (\S+) \(([\w.]+)\)|Offline (worker for .* exited -?\d+)$)', re.M)


def offline_reds(log):
    """What was red in an offline step's `log`, by name: its tests, a class's or a module's own
    fixture as `setUpClass of …`, and a worker that ended with no summary; else where to look."""
    with contextlib.suppress(OSError):
        names = [worker or (of if of.rpartition('.')[2] == test else f'{test} of {of}')
                 for test, of, worker in OFFLINE_RED.findall(Path(log).read_text(errors='replace'))]
        # A worker whose tests are named says no more than they do.
        if named := [name for name in dict.fromkeys(names) if not name.startswith('worker for ')] or list(dict.fromkeys(names)):
            return ', '.join(named)
    return f'no test named, see {log}'


def _run_offline(command, *, run, env, log, again_log, lane=False, left=False):
    """The offline step: once, and once more only after a red beside a
    host over its cores. One `Offline:` line says what the second came to.
    Whether it passed: False is a red left to the booking gate."""
    jobs = int(command[command.index('--jobs') + 1])
    try:
        run(command, cwd=ROOT, env=env, check=True, log=log)
    except subprocess.CalledProcessError as first:
        cores = os.cpu_count() or 0
        load = host_load()
        if load is None or not cores or load <= cores:
            raise
        head = f'Offline: red beside load {load:.1f} on {cores} cores'
        first_time = f'; red the first time: {offline_reds(log)}'
        print(f'{head} (exit {first.returncode}); running once more when the host falls under its cores',
              flush=True)
        waited, now = wait_for_quiet(cores, OFFLINE_QUIET_LANE if lane else OFFLINE_QUIET_BOOKING, load=load)
        said = f"load {'unread' if now is None else format(now, '.1f')} after {waited} s"
        try:
            run(command, cwd=ROOT, env=env, check=True, log=again_log)
        except subprocess.CalledProcessError:
            if left and now is not None and now > cores:
                print(f'{head}, then red again ({said}) — left to the booking gate: the host stayed over '
                      'its cores and this branch touches nothing under tools/ (the pass of 2026-12-20, second)' + first_time,
                      flush=True)
                return False
            print(f'{head}, then red again ({said}){first_time}', flush=True)
            raise
        _check_offline_result(again_log, jobs)
        print(f'{head}, then green ({said}){first_time}', flush=True)
        return True
    _check_offline_result(log, jobs)
    return True


def clock_command():
    """The quiet clock: the one test of `crates/client/tests/clock.rs`'s
    target, one thread. `--profile release` is cargo's long spelling of
    `--release` (the same profile and artifacts, built by the release step;
    `--workspace` keeps its feature set), and leaves `--release` the release
    step's own mark, which the gate's readers and the offline cases key on."""
    return ['cargo', 'test', '--profile', 'release', '--workspace', '--test', CLOCK_TARGET,
            '--', '--exact', CLOCK_TEST, '--test-threads=1']


def is_clock(command):
    # By the whole command: the release step names the test too (`--skip`).
    return list(command) == clock_command()


# **The pins a merge moves have a step of their own** (the pass of 2026-11-15). docs/LOOP.md
# told the driver to run them at a builder's merge, in prose, and booking
# gates went red on them after a whole release step: substrings of rondata's
# library tests (libtest's filters, no `--exact`), each with the red that
# taught it. 108.6 test-seconds in all by `TIMINGS`, the ages pin 90.8 of
# them; a booking gate builds them behind the guard and runs them beside its release
# step, which a red of theirs stops (item 5792), naming the test (`Merge pins:`). The release step's selection is what it
# was, so every audit of the suite counts them as before: the whole gate and
# a widened scope run them again there, and an unwidened scope still skips
# the ones over its second (`lane_skips`), where this step is now the run
# they get. The doors
# pin (`tools/explore/test_seams.py`) runs in the offline step and the seams
# count (`sim::docs_guard`) in the guard step, both before this one; the
# coverage pins are 266 s alone and no booking red on disk is theirs.
MERGE_PINS = (
    # gate-4159r12 (this tranche, release 10.2 minutes): the census moved.
    'census::tests::the_census_s_simulation_share_is_pinned',
    # gate-4272 (this tranche, release 10.9) and gate-4205b (20.7).
    'diff::checksum_lines::packets::every_packet_is_wired_to_its_game_or_named',
    # gate-4205 (release 19.8): a literal in `diff::floors`; 47 tests, 1.7 s.
    'diff::floors::',
    # gate-4205b: `the_held_leaves_transfer_on_the_original_s_printed_inputs`.
    'diff::transfer::',
    # gate-4208 (release 25.5): `AGES_RESOLVED` moved, and the free run's two
    # pins with it (DECISIONS 132 §4).
    'free::ages::the_draw_list_across_the_ages_resolves',
    'free::tests::m_is_counted_from_the_free_run_and_agrees_with_the_lobby_s_dumps',
    'free::tests::the_draw_list_s_frames_are_in_register',
    # gate-drain-1210b-red (the pass of 2026-12-10, second; release 51.1
    # minutes to two reds): the driver re-pinned the twentieth's row 110
    # whole, and its `_LINE` and the spent list stood as they were. The
    # batteries' lines, their list guards and the handoff's parity lines
    # read constants and the queue: 28 tests, about a second.
    'held_out_line_reads_as_pinned',
    'diff::held_out::tests::a_battery_',
    'diff::held_out::tests::the_handoff_s_',
    'diff::sample::tests::the_handoff_s_',
    # gate-book-5431 (the pass of 2026-12-20, second; release 24.5 minutes
    # to one red): two lanes each moved row 29 on a tree that had not the
    # other's code, and no path both touched said so. An open row's score
    # test stands here, `the_<ordinal>_held_out_games_score_as_pinned_row_<n>`,
    # and leaves with the row's item: `unpinned_rows` and `closed_row_pins`
    # hold the list to the queue both ways. None is open since item 5469.
)


def open_row_pins(queue_text):
    """The score test of each open held-out row the queue holds an item for:
    `N. **Parity held out, <ordinal>: row <n> …` names
    `the_<ordinal>_held_out_games_score_as_pinned_row_<n>`."""
    return [f"the_{ordinal.replace('-', '_')}_held_out_games_score_as_pinned_row_{row}"
            for ordinal, row in re.findall(r'^\d+\. \*\*Parity held out, ([a-z-]+): row (\d+)\b',
                                           queue_text, re.M)]


def unpinned_rows(queue_text, pins=MERGE_PINS):
    """The open rows' score tests that no entry of `pins` names. A row's pin
    is its test's name, bare or behind its module's path, so the row is the
    pin's whole last segment: asked as a substring, row 10 stood in row
    1059's pin (the pass of 2026-12-21, third)."""
    named = {pin.rsplit('::', 1)[-1] for pin in pins}
    return [row for row in open_row_pins(queue_text) if row not in named]


def closed_row_pins(queue_text, pins=MERGE_PINS):
    """The rows' score tests in `pins` whose row no queue item holds open
    (item 5489): each costs every booking gate 12 to 24 s for a row the
    release step scores anyway."""
    held = open_row_pins(queue_text)
    return [pin for pin in pins if re.search(r'_score_as_pinned_row_\d+$', pin)
            and pin.rsplit('::', 1)[-1] not in held]


def merge_pins_command():
    """`MERGE_PINS` on rondata's library, as `guard.sh --built` builds it
    (`-p rondata --lib`, the release profile), two threads (the floors'
    width pin allows two with no memcap)."""
    return ['cargo', 'test', '--profile', 'release', '-p', 'rondata', '--lib', '--', *MERGE_PINS,
            '--test-threads=2']


def is_merge_pins(command):
    # By the whole command: a scoped gate's release step `--skip`s the timed
    # pins by name.
    return list(command) == merge_pins_command()


# Loop 3823 (the sixty-fifth pass): `map_lakes` and `terrain_groups`, tests
# in `crates/sim` alone, passed 3819's brief — `brief.py` lists the whole
# workspace's tests (Loop 3818) — and its first lane gate exited 2 on them
# before its guard step: the branch touched no sim path, so the crate was
# left to the booking gate and the filters matched no test that ran. Seven
# of the tranche's twenty briefs named such a filter for a lane that
# touched no sim path. The lane drops it and names it; the exit 2 stays for
# a filter that matches nothing anywhere. The test list is `brief.py`'s.
def crate_tests():
    """`{crate: {test name: ignored?}}` over the workspace, `brief.py`'s lister."""
    import brief
    return brief.crate_tests()


def sim_only_filters(tests, by_crate):
    """The filters whose every live match is in the sim crate (`brief.sim_only`)."""
    import brief
    return brief.sim_only(tests, by_crate)


def client_only_filters(tests, by_crate):
    """The filters whose every live match is in the client crate (`brief.only_in`)."""
    import brief
    return brief.only_in(tests, by_crate, CLIENT_PACKAGE)


# Item 4281 (the pass of 2026-11-15): a docs-only lane left both crates, and
# its filters `ground::` and `roads::` matched tests in both and nowhere
# else; the drop read one crate at a time, kept them, and the gate exited 2
# on "matched no test that ran". A filter is dropped when every live match
# lies in crates this lane leaves out, however many; one with any live match
# in a crate that runs is kept. A crate's directory under `crates/` is its
# package name (`crate_tests`' keys are the directories).
LEFT_CRATES = {'sim': ('crates/sim', 'Loop 3823'), CLIENT_PACKAGE: ('crates/client', 'DECISIONS 132 §6')}


def left_only_filters(tests, by_crate, left):
    """`[(filter, [crates])]`: each filter whose live matches (not
    `#[ignore]`) all lie in the crates of `left`, with those crates in
    `left`'s order; a filter that matches nothing anywhere is not one."""
    found = []
    for t in tests:
        live = [c for c, names in by_crate.items() if any(t in n and not ignored for n, ignored in names.items())]
        if live and all(c in left for c in live):
            found.append((t, [c for c in left if c in live]))
    return found


# **A path that owes a test the lane's word does not name** (the pass of
# 2026-12-23). Item 5530 reworded the reason `rondata::input` gives for a
# skipped `chat`; the client's `driven::effects` pins it, the brief named no
# `driven::` filter, and the lane left the client crate whole, so
# `gate-5530-5555-5558` was red on that string after 24 minutes. Each row is a
# path of the branch's diff and the filters it owes, which join the lane's
# `--tests` (`Diff owes:`). Where the filter's crate is one the lane leaves
# out, that crate runs the owed tests and nothing else of its own
# (`owed_alone`); its binary is built either way. A row is a red some booking
# gate took, never a guess at one.
DIFF_OWES = {
    'crates/rondata/src/input.rs': ('driven::effects',),
    # gate-5568: a held-out take's trace filed under a map's word turned six
    # `great_lakes_s_*` red, and the section that files a take is all of the
    # branch that says so. The key is the path, so a reworded section owes
    # them too: 134 tests, 644 test-seconds, about three minutes at four threads.
    'docs/RUNS.md': ('mapgen::tests',),
    # gate-5782: two of a lane's new rows named the sim's tests by their file and
    # not by their module. A binary is held to its marked names where it runs, and
    # the lane ran rondata's alone: one short test of each other library runs it.
    'docs/audit/reads/always.tsv': ('tests::the_whole_run_is_deterministic', 'play::tests::the_play_list_is_as_pinned'),
    # Any other list is judged by its binary's tests, all of them: the sim's and
    # the client's keep their crates (`SIM_BUILD_INPUTS`), and this binary's one
    # is timed, so a lane left it. The one row here by a reading, no gate's red.
    'docs/audit/reads/test-walk.tsv': ('a_game_that_fails_is_its_own_red_row',),
}


def diff_owes(touched, tests):
    """`{filter: [paths]}`: what the branch's paths (`touched`, None when
    the base is not a ref) owe that the lane's word does not name."""
    owed = {}
    for path in sorted(set(touched or ()) & set(DIFF_OWES)):
        for f in DIFF_OWES[path]:
            if f not in tests:
                owed.setdefault(f, []).append(path)
    return owed


def owed_alone(owed, by_crate, left):
    """`(crates, skips)`: the crates of `left` an owed filter has a live
    match in, each with its filters, and the exact names of their other
    tests. A name another crate's tests bear too is not skipped: `--skip`
    knows no crate."""
    crates, skips = {}, []
    for crate in left:
        names = by_crate.get(crate, {})
        mine = [f for f in owed if any(f in n and not ignored for n, ignored in names.items())]
        if mine:
            crates[crate] = mine
            others = {n for c, ns in by_crate.items() if c != crate for n in ns}
            skips += [n for n in names if n not in others and not any(f in n for f in mine)]
    return crates, skips


def left_clause(crates):
    """(crates, why) for `dropped_line`: `crates/sim and crates/client`,
    each crate's own reason joined."""
    rows = [LEFT_CRATES.get(c, (f'crates/{c}', 'left')) for c in crates]
    return ' and '.join(d for d, _ in rows), ', '.join(w for _, w in rows)


def dropped_line(t, crate='crates/sim', why='Loop 3823'):
    return (f'Lane filter dropped: {t} — every match is in {crate}, which this lane left to the '
            f'booking gate ({why})')


def branch_paths(base, run=subprocess.run):
    """Every path the branch changed since it left `base`, or None when
    `base` is not a ref this tree knows."""
    try:
        fork = run(['git', 'merge-base', base, 'HEAD'], capture_output=True, text=True,
                   cwd=ROOT, check=True).stdout.strip()
        out = run(['git', 'diff', '--name-only', fork, 'HEAD'], capture_output=True, text=True,
                  cwd=ROOT, check=True).stdout
    except subprocess.CalledProcessError:
        return None
    return out.split()


# The commander's paperwork: paths a lane never edits or whose concurrent
# edits git merges clean, so an overlap on them alone is no reason to gate
# again. Loop 3401 (the forty-seventh pass): 3393's second to fourth lane
# gates ended on `Base moved:` and each forced a `ccc update` and another
# full lane gate (~55 minutes), yet every update merged clean — the third's
# and fourth's overlap was docs/PARKED.md alone, whose tail the commander's
# bookings append to while a lane renames its own reserved slot. QUEUE.md
# and JOURNAL.md are the commander's alone; RUNS.md merges by union
# (.gitattributes).
COMMANDER_PAPERWORK = ('docs/QUEUE.md', 'docs/PARKED.md', 'docs/JOURNAL.md', 'docs/RUNS.md')


def split_paperwork(overlap, row_lists=()):
    """(blocking, paperwork): an overlap parted into the paths that refuse a
    lane's done line and the commander's paperwork, which does not (Loop
    3401) — nor do the row lists `row_list_overlap` found (Loop 3694)."""
    overlap = list(overlap or [])
    paperwork = [p for p in overlap if p in COMMANDER_PAPERWORK]
    forgiven = set(paperwork) | set(row_lists or ())
    return [p for p in overlap if p not in forgiven], paperwork


# Loop 3694 (the fifty-ninth pass's finding, built by the sixtieth): the
# fifty-ninth's residue lanes ran their lane gate three to five times each
# on `Base moved:` — 908 of the tranche's 1,145 waiting minutes on the gate
# class while the door had room — because every landing touches the same
# paths: the rubric pin in `census.rs`, the item's section in `docs/AI.md`,
# the test-kit rows, the coverage driver's window line, a capture's row.
# The sixtieth's two lanes still took a `--keep-conflicts` update and a
# second gate on exactly those (3704 three gates, 3706 four, 3698 and 3700
# two). A path whose hunks on the base's side are rows a merge keeps both
# of cannot make the merged tree red where both sides were green: a row
# list's added rows (`ROW_LISTS`, the lane cut's own regexes), a document
# (the paperwork guards read it, and `guard.sh` runs after the update), a
# capture's row, and the census pin with its comment (re-pinned after the
# update, as every landing does). So the lane updates with
# `--keep-conflicts`, keeps both sides, re-pins, runs the guards and lands
# on this verdict; the scoped booking gate is the check on every merge. A
# removed row, an edit, or any other path still refuses as before.
ROW_LIST_CAPTURES = 'tools/gamelog/captures.txt'
ROW_LIST_CENSUS = 'crates/rondata/src/census.rs'
# Item 4598 (DECISIONS 154 §5): the held-out pins. Twelve lane gates of one
# tranche were refused on a moved base whose shared path was this file, each
# because another landing had re-pinned a row there. Its rows' tests now fail
# on a row's whole lines and first parting alone and print the rest as drift,
# so a merge git makes clean of it is a row list's merge: the lane lands on
# its verdict and the booking gate measures the merged pins. A conflict in it
# still refuses.
# The pass of 2026-12-08 (DECISIONS 180 §2): the rule named one file, and a
# battery since the sixteenth pins its rows in a module of its own. Ten of
# the twenty-one landings of the tranche of 2026-12-08 name a lane gate
# refused or voided on a moved base whose shared path was
# `held_eighteenth.rs`, thirteen gates, four of them after the release step
# had run (items 5120, 5124, 5127, 5129). Every battery's module scores through
# `held_out::tests::games_score_rows_as_pinned`, so the reason is the same
# one: the pin modules are named by their shape, the first table's file and
# each ordinal's. The probe and the seam walk beside them are not pins.
HELD_OUT_PINS = re.compile(r'^crates/rondata/src/diff/held_(?:out|[a-z_]+(?:st|nd|rd|th))\.rs$')


def merges_clean(base, path, run=subprocess.run):
    """Whether `git merge-tree` merges `path` of HEAD and `base` with no
    conflict (item 4598). False when the merge cannot be computed."""
    try:
        merged = run(['git', 'merge-tree', '--write-tree', '--name-only', '--no-messages', 'HEAD', base],
                     capture_output=True, text=True, cwd=ROOT)
    except (OSError, subprocess.CalledProcessError):
        return False
    if merged.returncode not in (0, 1):
        return False
    return path not in merged.stdout.splitlines()[1:]
# The blind list (the pass of 2026-12-22): item 5509's lane gated
# three times because 5495 and 5520 each added a row to `blind::NEVER` while
# it was out. Its rows are packed many to a line, so an added row is a
# removed line and an added one, and the two lists are compared, not their
# hunks. The list is a measurement, the functions `docs/` cites less those
# `blind::TRACES` enter: with the traces as they were, what each side's
# documents added to it is added on the merged tree too, so the merged list
# is the two sides' union, and `guard.sh`, which the lane runs after the
# update, measures exactly that (`the_blind_list_is_the_pinned_residue`)
# before it lands. No count is pinned beside it but the queue's `Blind:`
# line, the driver's. A row that left, a trace that joined, a residue row or
# any other edit is still a second gate.
ROW_LIST_BLIND = 'crates/rondata/src/blind.rs'
BLIND_NEVER = re.compile(r'^pub const NEVER: &\[u32\] = &\[\n((?:[ \t]*(?:0x[0-9a-f_]+,[ \t]*)*\n)*)\];$', re.M)


def blind_list(text):
    """`(NEVER's rows as a set, the file without them and its `///` lines)`,
    or None where the list cannot be read."""
    found = BLIND_NEVER.findall(text)
    if len(found) != 1:
        return None
    rest = BLIND_NEVER.sub('NEVER', text)
    return (set(re.findall(r'0x[0-9a-f_]+', found[0])),
            [l for l in rest.splitlines() if not l.lstrip().startswith('///')])


def blind_rows_added(fork, base, run=subprocess.run):
    """Whether `base` did nothing to the blind list since `fork` but add
    rows to `NEVER` and write its doc comment."""
    try:
        was, now = (blind_list(run(['git', 'show', f'{rev}:{ROW_LIST_BLIND}'], capture_output=True, text=True,
                                   cwd=ROOT, check=True).stdout) for rev in (fork, base))
    except subprocess.CalledProcessError:
        return False
    return was is not None and now is not None and was[1] == now[1] and was[0] <= now[0]


CENSUS_PIN_LINES = re.compile(r'^\s*///.*$|^pub const RUBRIC_UNIT_TYPES_SEEN: usize = \d+;$|^\s*$')
ANY_ROW = re.compile(r'^.*$')


def row_list_overlap(base, overlap, run=subprocess.run):
    """The overlap paths whose hunks on `base`'s side, since this branch
    left it, are rows a merge keeps both of (Loop 3694): a document under
    `docs/`, a `ROW_LISTS` file or the captures file whose hunks only add
    rows, the census file whose changed lines are the rubric pin and its
    comment, the blind list where rows of `NEVER` were only added
    (`blind_rows_added`), and the held-out pins where git merges them clean
    (item 4598).
    Empty when `base` is not a ref this tree knows."""
    overlap = [p for p in (overlap or []) if p not in COMMANDER_PAPERWORK]
    if not overlap:
        return []
    try:
        fork = run(['git', 'merge-base', base, 'HEAD'], capture_output=True, text=True,
                   cwd=ROOT, check=True).stdout.strip()
    except subprocess.CalledProcessError:
        return []
    found = []
    for path in overlap:
        if path.startswith('docs/') and path.endswith('.md'):
            found.append(path)
            continue
        if HELD_OUT_PINS.match(path):
            if merges_clean(base, path, run=run):
                found.append(path)
            continue
        if path == ROW_LIST_BLIND:
            if blind_rows_added(fork, base, run=run):
                found.append(path)
            continue
        row = ROW_LISTS.get(path)
        removals_ok = False
        if path == ROW_LIST_CAPTURES:
            row = ANY_ROW
        elif path == ROW_LIST_CENSUS:
            row, removals_ok = CENSUS_PIN_LINES, True
        if row is None:
            continue
        try:
            diff = run(['git', 'diff', '-U0', fork, base, '--', path], capture_output=True, text=True,
                       cwd=ROOT, check=True).stdout
        except subprocess.CalledProcessError:
            continue
        lines = [l for l in diff.splitlines()
                 if (l.startswith('+') or l.startswith('-')) and not l.startswith(('+++', '---'))]
        if lines and all((l.startswith('+') or removals_ok) and row.match(l[1:]) for l in lines):
            found.append(path)
    return found


def base_moved(base, run=subprocess.run):
    """(commits, overlap): the commits `base` has gained since this branch
    left it, and the paths both sides touched since — what a `ccc merge`
    will have to reconcile. (None, None) when `base` is not a ref here.
    Loop 3341 (the forty-fifth pass): 3335 announced its landing on a base
    four landings behind and 3338 on one two behind, and both merges backed
    out at `ccc merge` on the battery tables every promotion edits."""
    try:
        fork = run(['git', 'merge-base', base, 'HEAD'], capture_output=True, text=True,
                   cwd=ROOT, check=True).stdout.strip()
        commits = run(['git', 'log', '--format=%h %s', f'{fork}..{base}'], capture_output=True,
                      text=True, cwd=ROOT, check=True).stdout.splitlines()
        theirs = set(run(['git', 'diff', '--name-only', fork, base], capture_output=True, text=True,
                         cwd=ROOT, check=True).stdout.split())
        ours = set(run(['git', 'diff', '--name-only', fork, 'HEAD'], capture_output=True, text=True,
                       cwd=ROOT, check=True).stdout.split())
    except subprocess.CalledProcessError:
        return None, None
    return [c for c in commits if c.strip()], sorted(theirs & ours)


def head_now(run=subprocess.run):
    """This worktree's HEAD, short; `None` when git cannot say."""
    try:
        return run(['git', 'rev-parse', '--short', 'HEAD'], capture_output=True, text=True,
                   cwd=ROOT, check=True).stdout.strip() or None
    except subprocess.CalledProcessError:
        return None


def gated_line(began, ended):
    """The `Gated tree:` line a lane gate prints under `Base moved:`: the
    HEAD it ran on, which is what a landing quotes. Two lanes of the tranche
    of 2026-12-24 read the base's new tip off `Base moved:` as that tree."""
    if began is None:
        return 'Gated tree: HEAD could not be read when this gate began, so it names no commit'
    line = f"Gated tree: {began}, this worktree's HEAD when the gate began"
    if ended is None:
        return line + '; HEAD could not be read at its end'
    if ended != began:
        return line + (f'; HEAD moved during the gate, to {ended}: the steps after the move read that tree, '
                       'so this verdict is of neither commit alone')
    return line


def base_line(base, commits, overlap, row_lists=()):
    """The `Base moved:` line a lane gate prints after its steps: how far the
    base has moved since the branch left it and what that means for the done
    line. Its commits are the base's, never the tree gated (`gated_line`)."""
    if commits is None:
        return f"Base moved: {base} is not a ref here, so nothing was compared"
    if not commits:
        return f"Base moved: no — {base} has not moved since this branch left it"
    first = commits[0].split(' ', 1)[0]
    last = commits[-1].split(' ', 1)[0]
    line = (f"Base moved: {len(commits)} commit(s) on {base} since this branch left it "
            f"({first}{'..' + last if len(commits) > 1 else ''}, NOT in the tree this gate read); ")
    blocking, paperwork = split_paperwork(overlap, row_lists)
    row_lists = [p for p in (row_lists or ()) if p in set(overlap or [])]
    if blocking:
        shown = ', '.join(blocking[:4]) + (', …' if len(blocking) > 4 else '')
        forgiven = ([f"the commander's paperwork ({', '.join(paperwork)})"] if paperwork else []) + \
                   ([f"the row lists on the base's side ({', '.join(row_lists)})"] if row_lists else [])
        return line + (f"{len(blocking)} path(s) both sides touched ({shown}): take `ccc update <your ref>` "
                       "(`--keep-conflicts` on a conflict), gate again, and only then your done line — a "
                       "landing announced here backs out at `ccc merge` (Loop 3341)"
                       + (f"; {' and '.join(forgiven)} are no reason of their own (Loops 3401, 3694)"
                          if forgiven else ''))
    if row_lists:
        return line + (f"the only path(s) both sides touched are row lists on the base's side "
                       f"({', '.join(row_lists)})"
                       + (f" and the commander's paperwork ({', '.join(paperwork)})" if paperwork else '')
                       + ": take `ccc update <your ref> --keep-conflicts` at this gate's exit, keep both "
                       "sides' rows, re-pin `census::RUBRIC_UNIT_TYPES_SEEN` where it conflicted, "
                       + ("keep the union of both sides' `blind::NEVER`, ascending, and count its note again, "
                          if ROW_LIST_BLIND in row_lists else '')
                       + "run "
                       "`tools/guard.sh`, and land on this verdict quoting the `Gated tree:` line — the "
                       "booking gate is the check on every merge (Loop 3694)")
    if paperwork:
        return line + (f"the only path(s) both sides touched are the commander's paperwork "
                       f"({', '.join(paperwork)}): take `ccc update <your ref>` at this gate's exit and "
                       "land on this verdict if the update is clean, quoting the `Gated tree:` line "
                       "(Loop 3401)")
    return line + ("no path both sides touched: take `ccc update <your ref>` at this gate's exit and "
                   "land on this verdict if the update is clean, quoting the `Gated tree:` line")


def unmatched_filters(log, tests):
    """The word filters no test that ran contains — read off the release
    log's `test <name> ... ok|FAILED` lines, so an ignored test is not a
    match and neither is a filter cargo never saw."""
    ran = [m.group(1) for raw in Path(log).read_bytes().splitlines()
           if (m := RAN_TEST.match(raw.decode('utf-8', 'replace')))]
    return [f for f in tests if not any(f in name for name in ran)]


# What `cargo test` exits with when a test failed; a kill (memcap's 137) or
# a build error is not a red test and is never forgiven.
CARGO_TESTS_FAILED = 101


# Loop 3761: a lane gate wholly green printed no verdict, and docs_guard
# asks every journal to quote one.
LANE_GREEN = 'Lane verdict: green, nothing red'


# The pass of 2026-11-25 (DECISIONS 157 §4): a lane's gate that stops at the
# guard has run none of the lane's pins and prints no verdict. Item 4650's
# lane was cut off a booking commit whose queue was red there (the handoff
# over its ceiling, a line naming a function the export does not hold); its
# gate stopped at the guard twice, the lane ran its filters by hand and
# landed, and the booking gate went red 38.9 minutes later on two client
# pins no gate had run. The forgiveness of `COMMANDERS_LINES` is the release
# step's; `tools/guard.sh` leaves out two of them under `RON_LANE` and
# forgives the areas' sentence itself; a red here says what to do instead.
LANE_GUARD_RED = ('Lane guard: red before the release step, so this gate printed no verdict and ran none of '
                  "the lane's pins. A red that names `docs/QUEUE.md` is the base's and the driver's to mend: "
                  'send the driver one line naming the test, take `ccc update <ref>` when the base has moved, '
                  'and run this gate again. A lane lands on a `Lane verdict:` this gate printed, never on '
                  'filters run by hand (item 4650).')


# Loop 4030 (the seventy-fifth pass): 3995 wired a port-backed function and
# its lane gate ran the census pin — 0.72 s alone, under the lane budget, so
# every lane runs it — and forgave its red as the commander's line (Loop
# 2367), and the verdict its journal quoted named the test and never the
# count. The pin stood at 588 against a measured 589 until the booking gate
# went red on it alone, the seventy-fifth tranche's one red gate and the
# seventy-third's. The row was filed as "the lane's filters never reach
# `census::`"; they did, and a filter would have changed nothing. A forgiven
# census red now carries the measured triple against the pin's, read off
# the assertion's own panic, so the quoted verdict hands the commander the
# re-pin.
CENSUS_PIN = 'the_census_s_simulation_share_is_pinned'
CENSUS_MOVED = re.compile(r'the census moved:.*\n\s*left: \((\d+), (\d+), (\d+)\)\n\s*right: '
                          r'\((\d+), (\d+), (\d+)\)')


def census_moved(text):
    """((backed, port, functions) measured, the pin's) off the census
    pin's panic in `text`, or None when it is not there (Loop 4030)."""
    found = CENSUS_MOVED.search(text)
    if not found:
        return None
    numbers = tuple(int(n) for n in found.groups())
    return numbers[:3], numbers[3:]


def census_logs(release_log, report_dir):
    """The texts a census panic can be in: the release log (a combined run
    prints every failure's output there) and each failed test's own log an
    isolated run's `measurements.jsonl` names."""
    texts = [Path(release_log).read_text(errors='replace')] if Path(release_log).is_file() else []
    for rows in Path(report_dir).rglob('measurements.jsonl'):
        for line in rows.read_text().splitlines():
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if not row.get('success') and str(row.get('name', '')).endswith(CENSUS_PIN) \
                    and Path(str(row.get('log', ''))).is_file():
                texts.append(Path(row['log']).read_text(errors='replace'))
    return texts


def census_clause(census):
    """The forgiven verdict's census clause (Loop 4030)."""
    if census is None:
        return ('; the census moved and its measure is not in the log: run `python3 tools/census.py '
                '--layers --json` and say (backed, port, functions) in your done line — the commander '
                're-pins `census::SIMULATION_*` and the `Census:` line at the merge (Loop 4030)')
    (backed, port, functions), (pin_backed, pin_port, pin_functions) = census
    moves = [f'{what} {was} → {now}' for what, was, now in
             (('backed', pin_backed, backed), ('port', pin_port, port), ('functions', pin_functions, functions))
             if was != now]
    return (f'; the census moved ({", ".join(moves)}): measured (backed, port, functions) '
            f'({backed}, {port}, {functions}) against the pin\'s ({pin_backed}, {pin_port}, {pin_functions}) '
            '— say it in your done line; the commander re-pins `census::SIMULATION_*` and the `Census:` '
            'line at the merge (Loop 4030)')


def lane_verdict(failed_tests, census=None, *, inconsistencies=()):
    """(forgiven, line): whether every red test is one of the commander's
    lines, and the sentence the gate prints either way. `census` is
    `census_moved`'s reading, for a red census pin (Loop 4030)."""
    own = [name for name in failed_tests
           if name.rsplit('::', 1)[-1] not in COMMANDERS_LINES]
    if inconsistencies and not own:
        return False, 'Lane verdict: incomplete test evidence: ' + '; '.join(inconsistencies)
    if failed_tests and not own:
        remedy = ('; quote this gate\'s `Lane verdict:` and `Gate minutes:` lines in your journal '
                  'before your done line — the booking gate holds the quote (3277)'
                  if any(name.endswith(JOURNAL_QUOTE_GUARD) for name in failed_tests) else '')
        remedy += (census_clause(census) if any(name.endswith(CENSUS_PIN) for name in failed_tests) else '')
        return True, (f"Lane verdict: red only on the commander's lines "
                      f"({len(failed_tests)}): " + ', '.join(failed_tests) + remedy)
    return False, (f"Lane verdict: red on the worker's own ({len(own)}): "
                   + (', '.join(own) or 'no failed test named; the suite did not finish'))


# **An exit that is not the tests' still gets a verdict** (the host outage
# of 2026-12-21). Item 5480's lane gate `gate-20261221T110301-53152` ran its
# release step to the end — every binary, both reports, one client test red
# — and the step exited 125: two supervisors' `stop_group` raised when
# `pgrep` failed under the outage, over the client's own 101 and the
# doctests' 0. Only 101 reached the verdict, so the gate ended in a
# traceback with no `Lane verdict:`, where the same red one merge earlier
# printed one. Such an exit is never forgiven — the suite's own evidence
# does not explain it — but the line says what ran, what was red, and which
# binary's exit was not its tests', so a lane reads the cause off the gate.
EXIT_MEANINGS = {
    124: "a supervisor's timeout (`resource budget: execution timeout`)",
    102: 'a read outside a list (docs/audit/reads)',
    103: 'a kept row that is not what its walk says again (`tools/walks.py`)',
    104: "a window its widening left no row for, or a widening for one that had none (the `Windows red:` line)",
    105: "a test process that did not do as its record says, or no record held, or a store that stands set aside (the `Kept red:` lines, `tools/kept.py`)",
    125: "a process nobody can judge: a supervisor's own failure (the `resource budget:` lines above `Test summary:`), a read its recorder "
         "lost (`reads recorder:`), either of them in the library (the `ended badly:` line, its log beside it), verdicts that are not its tests' (the "
         "line that begins with its source file), a list of reads that is short or broken (`Reads: … left a record`, `… not a row of the recorder`), a "
         "binary that never ran (`release lanes:`), or one built anew under its own run, which no line says",
    130: 'a cancel',
    137: 'a kill: memcap or a supervisor\'s RSS ceiling (`resource budget: RSS`)',
}


def _isolated_exits(directory, tests):
    """`(ran, said, docs)` of an isolated release step: each test executable's exit as
    `targets.json` and `exit-codes.json` have it and as its block of the log gives it, two lists
    of `(file name, exit)`, and the one exit of all the doctests, had and given.

    **The order is no evidence of anything here.** The two files stand in Cargo's and the log
    in the order the blocks were printed: the library's first, and a kept library's client last
    (item 5789). So an exit is found by the file Cargo laid the test binary in, which also tells
    the rondata library from the binary of that name. Raises where the files cannot be read."""
    targets = json.loads((directory / 'targets.json').read_text())
    exits = json.loads((directory / 'exit-codes.json').read_text())
    if (not isinstance(targets, list) or not targets or not isinstance(exits, list)
            or len(exits) != len(targets) + 1 or any(type(rc) is not int for rc in exits)):
        raise ValueError('the target and exit lists are incomplete')
    ran = [(Path(executable).name, rc) for (executable, _), rc in zip(targets, exits)]
    wants = [(row['name'], executable, 101 if row['result'] == 'FAILED' else 0)
             for row, executable in zip(tests['binaries'], tests.get('executables', []))]
    said = [(executable or name, want) for name, executable, want in wants if not name.startswith('doc-tests ')]
    docs = [want for name, _, want in wants if name.startswith('doc-tests ')]
    return ran, said, (exits[-1], max(docs, default=0))


def _isolated_exit_mismatches(directory, tests):
    """The binaries whose isolated exit is not the one their test results
    give (`client exited 125 where its tests say 101`), in the log's order;
    empty when there is no isolated evidence or it cannot be read."""
    try:
        ran, said, (docs, docs_want) = _isolated_exits(directory, tests)
    except (OSError, ValueError, KeyError, TypeError):
        return []
    had = dict(ran)
    out = [f"{name.rsplit('-', 1)[0]} exited {had[name]} where its tests say {want}"
           for name, want in said if had.get(name, want) != want]
    if docs != docs_want and any(row['name'].startswith('doc-tests ') for row in tests['binaries']):
        out.append(f'the doctests exited {docs} where theirs say {docs_want}')
    return out


def lane_exit_verdict(returncode, failed_tests, mismatches=()):
    """The `Lane verdict:` of a lane's release step that ran its tests and
    exited other than `CARGO_TESTS_FAILED`: red, never forgiven, and saying
    what happened."""
    own = [name for name in failed_tests if name.rsplit('::', 1)[-1] not in COMMANDERS_LINES]
    theirs = len(failed_tests) - len(own)
    if failed_tests:
        tests = (f"{len(failed_tests)} failed, the worker's own ({len(own)}): " + (', '.join(own) or 'none')
                 + (f"; the commander's lines ({theirs})" if theirs else ''))
    else:
        tests = 'none failed'
    meaning = EXIT_MEANINGS.get(returncode, "read the step's log above `Test summary:` for what exited")
    return (f"Lane verdict: red on an exit not the tests' ({returncode}): the release step exited "
            f"{returncode} and a red test exits {CARGO_TESTS_FAILED}, so nothing is forgiven; its tests ran "
            f"and reported, {tests}"
            + (f"; not the tests' exit: {', '.join(mismatches)}" if mismatches else '')
            + f'; {returncode} is {meaning}. Mend that or wait it out, and gate again')


def journal_of(item, root=ROOT):
    """The journal files of an item in the tree, `docs/journal/<date>-item-N.md`."""
    return sorted(Path(root, 'docs/journal').glob(f'*-item-{int(item)}.md'))


# The release suite's width and its ceiling (the thirty-fifth steer, Ramon's
# word): four threads under 20 GiB is a lane's, three of which may gate at
# once; six or eight under 40 GiB is the booking gate's, which runs alone.
# The box has 128 GiB; the widest single test binary measured 11.8 GiB at
# four threads, and whether that is one test or four is the timing file's
# memory column to say.
WIDTHS = (2, 3, 4, 6, 8)
# The gate's steps (Loop 4070): pins, offline, clippy, fmt, survey, guard,
# release; a booking gate's also `merge pins` before its release step and
# `clock` after it (the pass of 2026-11-15), so the release step is found by
# its name (`step_name`), not by an index.


def memory_cap_gib(test_threads):
    return 20 if test_threads <= 4 else 40


# Loop 3489 (the fifty-first pass): a lane whose item moves no test — a
# retirement, a tooling item — had no lane gate that ran as briefed: `--lane`
# without `--tests` is refused, so it ran the unflagged booking gate, which
# forgives nothing. `--lane --whole` runs every test, the timed ones
# included, with the lane's forgiveness of the commander's lines and its
# `Lane verdict:`; the caches' verifiers stay the booking gate's.
def check_whole(*, lane, tests, whole, no_widen):
    """The `--whole` refusals, read before anything runs or prints."""
    if not whole:
        return
    if not lane:
        raise ValueError('--whole is a lane gate\'s (--lane --whole): the booking gate is already '
                         'the whole suite (Loop 3489)')
    if tests:
        raise ValueError('--whole runs every test, so it names no --tests: a lane with a word '
                         'gates with --tests (Loop 3489)')
    if no_widen:
        raise ValueError('--whole runs every test, the timed ones included; --no-widen would '
                         'skip them (Loop 3489)')


def check_combined(*, combined, lane, scope):
    """No whole gate runs combined. That runner has no walk step: its readers
    take what rows stand, sampled ones too, and compare none, under a log that
    would read as a whole gate's and prove a deletion (DECISIONS 225 §5)."""
    if combined and not lane and scope is None:
        raise ValueError('--combined is no whole gate: it walks no game cold and dense (DECISIONS 225 §5); '
                         'give it --scope or --lane')


def before_release(install):
    """Every gate's steps before its merge pins or its release step, in order.
    `tools/pregate.py` runs this same list before a lane's gate."""
    # **The pins that read the tree go first** (Loop 4070): 4063's inline
    # test tail was red on the structure pin at minute 49.5 of a whole gate,
    # a comparison that takes a second. `pins` is that comparison with
    # nothing built (`tools/source_pins.sh`, never forgiven, a worker's
    # half), and the guard step — the blind list, the paperwork guards, the
    # structure pin itself — runs before the release step, where `--lib`
    # builds the release `sim` and `rondata` library test binaries (the
    # remaining integration/client binaries build in the release step's
    # `--no-run`, measured 3,693 MiB on `gate-drain-1219.log`). A pin that
    # only the release step held was a pin only minute 49 held. The release
    # step still runs every one of them.
    return [
        ['sh', 'tools/source_pins.sh'],
        ['cargo', 'fmt', '--check'],
        [sys.executable, 'tools/offline_tests.py', '--jobs', '6'],
        ['cargo', 'clippy', '--all-targets', '--', '-D', 'warnings'],
        ['cargo', 'run', '-p', 'rondata', '--', str(install)],
        # The reflex script on the release profile (the thirty-fifth steer: a
        # debug build a gate was three minutes, forty-four gates a tranche);
        # before the release step since Loop 4070, so its library build is
        # reused by the release step and its reds come before the suite's
        # release run. It also runs the sim's library in debug (item 5096,
        # DECISIONS 177 §6), the one place a `debug_assert` a fixture trips is
        # a red.
        # The gate runs that library as a step of its own (`debug_command`): it
        # takes the debug build's lock and the rest of the guard the release one's.
        ['zsh', 'tools/guard.sh', '--built', '--sim-left'],
    ]


# **The steps that run beside the release step** (item 5788, DECISIONS 228 §4),
# off the table of its journal: what each holds while it runs. The offline step
# holds no lock of Cargo's; clippy, the survey and the sim's debug library hold
# `target/debug`'s, one after another, so none waits on it with its seats held.
# What takes `target/release`'s stays in line: the guard and the release step
# itself. The tree's pins and the format stay ahead of them all: they
# cost seconds, and no build is begun on a tree they are red on.
BESIDE = (('offline',), ('clippy', 'survey', 'debug'))
# **And the merge's pins, a booking gate's, behind the guard** (item 5792, DECISIONS 229 §7), whose
# build is their binary's: they hold `target/release`'s lock until Cargo has found nothing to build,
# and the release step waits for that (`pins_built`) and not for their tests.
BEHIND_THE_GUARD = 'merge pins'


def pins_built(log):
    """Whether Cargo has let its lock go: it says what it runs once it has built it."""
    try:
        return any(RUNNING.match(line) for line in Path(log).read_text(errors='replace').splitlines())
    except FileNotFoundError:
        return False


def is_beside(command):
    return step_name(command) in (*sum(BESIDE, ()), BEHIND_THE_GUARD)


def debug_command():
    """The sim's library in debug, `guard.sh --built`'s own line (item 5096),
    which a test holds this to."""
    return ['cargo', 'test', '-q', '-p', 'sim', '--lib', '--', f'--test-threads={DEBUG_THREADS}',
            '--skip', 'docs_guard', '--skip', 'no_float']


DEBUG_THREADS = 4  # `phase_budget`'s seats for it.


# The suites of the offline step that `guard.sh` runs when that step has not
# passed. A lane whose offline red is left to the booking gate runs them again.
GUARD_SUITES = ('test_brief', 'test_queueledger', 'test_guard_reflex', 'test_corpus_pins',
                'test_sweep_gen.FamilyRegistrations')


def guard_suites_command():
    return ['zsh', '-c', f"cd tools/explore && python3 -m unittest -q {' '.join(GUARD_SUITES)}"]


def is_guard_suites(command):
    return list(command) == guard_suites_command()


def gate(install, *, report_dir=None, require_fixtures=False, test_threads=2, run=None,
         lane=False, tests=None, item=None, base='worktree-replan-pdb', scope=None, isolated=None,
         no_widen=False, whole=False, git=subprocess.run, whole_lock=None, gate_lock=None,
         shadow_from=None, library_slots=None, tier=2, release_slots=None, together=None):
    if run is None:
        run = run_logged
    mock_run = run is not _REAL_RUN
    # A mock's steps run one after another, in the list's order, by the same code.
    together = not mock_run if together is None else together
    # `git` runs the gate's own reads of the tree (`branch_paths`,
    # `base_moved`); the offline cases hand it a fixture so none reads the
    # tree the gate runs in (item 3366).
    # Parked 1713: two lanes `pkill -f release_gate.py`'d every gate on the
    # box to stop their own; a gate names its pid first so it can be killed
    # by it.
    check_whole(lane=lane, tests=tests, whole=whole, no_widen=no_widen)
    print(f"Gate pid: {os.getpid()} — kill this gate by its pid, never by `pkill -f` on a "
          'name every lane shares (parked 1713)', flush=True)
    if type(test_threads) is not int or test_threads not in WIDTHS:
        raise ValueError(f'test threads must be one of {WIDTHS}')
    if scope is not None and lane:
        raise ValueError('--scope is the booking gate\'s; a lane gate has --tests and --base')
    if type(tier) is not int or tier not in (1, 2):
        raise ValueError('tier must be 1 or 2')
    if tier == 1 and (lane or whole or scope is None):
        raise ValueError('--tier 1 requires a scoped booking gate (--scope); whole and lane gates keep tier 2')
    if isolated is None:
        isolated = True
    if library_slots not in (None, DEFAULT_LIBRARY_SLOTS, QUIET_LIBRARY_SLOTS):
        raise ValueError(f'library slots must be {DEFAULT_LIBRARY_SLOTS} or {QUIET_LIBRARY_SLOTS}')
    if not isolated and library_slots not in (None, DEFAULT_LIBRARY_SLOTS):
        raise ValueError('--library-slots requires the isolated runner')
    # Unsaid, the width is asked of the host as the library runs (item 5779).
    library_lend = LENT_LIBRARY_SLOTS if library_slots is None else 0
    library_slots = library_slots or DEFAULT_LIBRARY_SLOTS
    if shadow_from is not None and (scope is None or lane or not isolated or not require_fixtures):
        raise ValueError('--shadow-from requires an isolated --scope gate with --require-fixtures')
    tests = list(tests or [])
    if item is not None and not lane:
        raise ValueError('--item is a lane gate\'s: the booking gate reads the queue, not a journal')
    if lane and item is not None and not journal_of(item):
        # Parked 1699: a landing's chain died before its journal and the
        # gate ran and the done line went out without it.
        raise ValueError(f'no docs/journal/<date>-item-{item}.md in the tree: a landing writes '
                         'its journal before it gates (parked 1699)')
    if lane and not tests and not whole:
        raise ValueError("a lane gate names its word's tests: --tests FILTER [FILTER ...] "
                         '(the widening, the pinned walk); a lane whose item moves no test '
                         'gates with --lane --whole (Loop 3489)')
    if tests and not lane:
        raise ValueError('--tests is a lane gate\'s; the booking gate runs the whole suite')
    if no_widen and not lane:
        raise ValueError('--no-widen is a lane gate\'s: the booking gate always widens on a path that can move a pin')
    if any(not f.strip() for f in tests):
        raise ValueError('an empty --tests filter would keep every slow test')
    if lane:
        head = head_now(run=git)
        # Item 3366: 3360's refusal was one line at the log's foot, under
        # seven offline cases that had failed for reading the same moved
        # tree, and it read as a broken tool. The base is read before the
        # first step too; when both sides touched a path the gate says so
        # first and runs nothing. It is read again after the steps (below),
        # for a base that moves while the gate runs.
        # Loop 3401: an overlap on the commander's paperwork alone does not
        # refuse; the line after the steps names it.
        commits, overlap = base_moved(base, run=git)
        # Loop 3694: an overlap whose hunks on the base's side are rows a
        # merge keeps both of does not refuse either; the receipt names
        # the classes so the next pass can count what the rule forgave.
        row_lists = row_list_overlap(base, overlap, run=git)
        blocking, paperwork_overlap = split_paperwork(overlap, row_lists)
        base_overlap = {'blocking': blocking, 'row_lists': row_lists, 'paperwork': paperwork_overlap}
        if blocking:
            print(base_line(base, commits, overlap, row_lists), flush=True)
            raise ValueError(f"the base moved under this branch and both sides touched "
                             f"{', '.join(blocking)}: refused before the offline step, nothing ran; "
                             "take `ccc update <your ref>` and gate again (Loop 3341, item 3366)")
    skips, widened, touched, paperwork, row_only, sim_source = [], [], None, [], [], []
    game_end = coverage = None
    owes, dense_runs, readers_left, windows_left, old_left = {}, [], [], [], []
    # The budget the release step used: None where it skipped nothing
    # (`--whole`, a widened lane or scope, the whole booking gate).
    budget, kept = None, PAPERWORK_GUARDS
    if lane or scope is not None:
        touched = branch_paths(base if lane else scope, run=git)
        # Loop 3608: a lane's row-list edits and new `diff/` modules do not
        # widen it; the booking gate's scope keeps the path rule.
        row_only = sorted(row_only_edits(base, run=git)) if lane else []
        widened = lane_widens(touched or [], row_only=row_only)
        dense_runs, pin_paths = moved_pins(base if lane else scope, touched, run=git)
        own_word = list(tests)  # Before what the gate keeps for the branch.
        if lane and not whole and not any(GAME_END_FILTER in t for t in tests):
            game_end = game_end_moves(base, touched, run=git)
            if game_end:
                tests.append(GAME_END_FILTER)
            print(game_end_line(game_end), flush=True)
        if lane and not whole and (pin_paths or game_end):
            # A battery's ends and scores are its rows' readers' (item 5768), which
            # `game_end::` names none of.
            owed_rows = [f for f in reader_filters(set(pin_paths) | set(game_end or [])) if f not in tests]
            tests += owed_rows
            print(f"Lane readers: {', '.join(owed_rows) or 'the word names them'} kept: the branch moves a row's pins "
                  "or ends", flush=True)
        if lane and not whole:
            owes = diff_owes(touched, tests)
            tests += owes
            for f, paths in owes.items():
                print(f"Diff owes: {f} ({', '.join(paths)})", flush=True)
        if lane and not whole and COVERAGE_FILTER in tests:
            coverage = coverage_moves(touched)
            if not coverage:
                tests.remove(COVERAGE_FILTER)
            print(coverage_line(coverage), flush=True)
        # DECISIONS 83 (the forty-fourth steer): every lane of one tranche
        # touched a sim path and every lane gate ran the whole timed suite
        # at four threads (6–26 minutes, median 18.9) while fifteen of the
        # twenty moved no pin. The AI lane's brief widens; a sweep's or a
        # chapter's says `--no-widen`, and the booking gate holds the pins.
        if lane and no_widen and not whole:
            sim_source = sim_source_moved(touched)
            # Kept beside the word, not in it: the word's filters must each
            # match a test that ran, and that is the lane's own promise.
        if (not widened or no_widen) and not whole:
            # DECISIONS 132: a lane's own budget is zero, the scope's a second.
            budget, kept = ((LANE_OWN_BUDGET_SECONDS, LANE_KEPT) if lane
                            else (LANE_BUDGET_SECONDS, PAPERWORK_GUARDS))
            timings = TIMINGS.read_text()
            kept_filters = tests + (list(SIM_WIDENINGS + SIM_START) if sim_source else [])
            skips = lane_skips(timings, kept_filters, budget, kept)
            # The lane's as the scoped booking gate's, which left the old walk by
            # its timing and then walked 260 windows by the reader (DECISIONS 227).
            windows_left = windows_readers_left(kept_filters)
            if lane:
                readers_left = [name for name in row_readers() if name not in skips and not is_kept(name, kept)
                                and not any(f in name for f in kept_filters)]
                timed = sum(name in skips for name in row_readers())
                print(f"Lane readers: {len(readers_left) + timed} tests that read a walk's rows left to the booking gate; "
                      f'the timings file names {timed} of them, the rest are counted apart (item 5769)'
                      + ("; and the reader of the windows' rows (DECISIONS 227)" if windows_left else ''), flush=True)
            readers_left += [name for name in windows_left if name not in skips]
            paperwork = lane_paperwork(timings, budget, kept)
        elif scope is not None and tier == 1 and widened:
            timings = TIMINGS.read_text()
            skips = tier1_skips(timings, closed_prefixes=settled_closed_prefixes(
                pushed=pushed_closed_prefixes()))
    if lane or scope is not None:
        # Of the word as the gate runs it: a filter dropped for the branch names nothing.
        named = old_named([f for f in own_word if f in tests])
        old_left = [name for name in WHOLE_GATES_ALONE if name not in named]
        if WHOLE_GATES_ALONE:
            print(f'Old tests: {len(old_left)} of {len(WHOLE_GATES_ALONE)} left to the whole gates; a landing\'s '
                  'gate has their readers alone (DECISIONS 225 §4)'
                  + (f"; {len(named)} the word names run here: {', '.join(named)}" if named else ''), flush=True)
    sim_left = sim_crate_left(touched, lane=lane, whole=whole)
    sim_clause = ("; the sim crate's test binaries and its debug library left to the booking gate — no path under "
                  f"{SIM_CRATE} touched (Loop 3653, DECISIONS 197 §2)" if sim_left else '')
    client_left = client_crate_left(touched, lane=lane, whole=whole)
    client_clause = ("; the client crate's test targets left to the booking gate — no path under "
                     "crates/client/ or crates/render/ touched, and its clock test is a wall-clock "
                     "ceiling a loaded host fails (DECISIONS 132 §6)" if client_left else '')
    left_packages = (['sim'] if sim_left else []) + ([CLIENT_PACKAGE] if client_left else [])
    install = Path(install).resolve()
    if not (install / 'Data/rules.xml').is_file():
        raise ValueError(f'not an install: missing {install / "Data/rules.xml"}')
    by_crate = crate_tests() if left_packages and tests else {}
    owed_crates, owed_skips = owed_alone(owes, by_crate, left_packages)
    left_packages = [p for p in left_packages if p not in owed_crates]
    if CLIENT_PACKAGE in owed_crates:
        client_clause = (f"; of the client crate {', '.join(owed_crates[CLIENT_PACKAGE])} alone, the rest and its "
                         "clock left to the booking gate (`Diff owes:`)")
    # The word's own filters are asked of the crates the lane keeps, as ever.
    left_only = left_only_filters([t for t in tests if t not in owes], by_crate,
                                  left_packages + list(owed_crates)) if by_crate else []
    tests = [t for t in tests if t not in dict(left_only)]
    for t, crates in left_only:
        print(dropped_line(t, *left_clause(crates)), flush=True)
    dropped = [t for t, _ in left_only]
    if report_dir is None:
        swept = sweep_reports(tempfile.gettempdir())
        if swept:
            print(f"Reports: {swept} gate report director{'y' if swept == 1 else 'ies'} older than "
                  f"{REPORT_KEEP_DAYS} days removed from the temp dir (Loop 4156)", flush=True)
        report_dir = Path(tempfile.mkdtemp(prefix=REPORT_PREFIX))
    else:
        report_dir = Path(report_dir).resolve()
        report_dir.mkdir(parents=True, exist_ok=False)
    audit_dir = report_dir / 'fixture-requests'
    audit_dir.mkdir()
    env = child_environment(dispatcher=isolated)
    env.pop('RON_FIXTURE_AUDIT_DIR', None)
    env.pop('RON_GATE_SHADOW_FROM', None)
    if shadow_from is not None:
        env['RON_GATE_SHADOW_FROM'] = str(Path(shadow_from).resolve())
    env.pop('RON_TEST_MEMCAP_GIB', None)
    # Each step's lease tells its own child its slots (`resource_budget.INSIDE`).
    env.pop('RON_BUDGET_CPU', None)
    env['RUST_TEST_THREADS'] = '2'
    env['RON_INSTALL'] = str(install)
    env.pop('RON_GUARD_ADMITTED', None)
    env['RON_GATE_RESOURCE_POLICY'] = '1'
    env['CARGO_BUILD_JOBS'] = '8'
    # The whole gate — every third landing and the drain (DECISIONS 72) — runs
    # the on-disk caches' verifiers: each cached oracle frame and setup record
    # is compared with a fresh parse, so a schema hash that missed a parser's
    # file is caught on that schedule and not by a wrong floor (DECISIONS 75).
    booking_whole = scope is None and not lane
    owed_verify = verifiers_owed(touched) if lane else []
    verify = booking_whole or bool(owed_verify)
    if verify:
        env.update({name: '1' for name in VERIFIERS})
    print(verifiers_line(verify, owed_verify, lane), flush=True)
    # The walk of the held-out games, ahead of the release tests. The word is
    # the gate's: what the shell held of it is dropped and named.
    # Of every test it leaves: a timings file that names the readers puts them in
    # `skips`, and a walk nobody reads is an infrastructure red.
    walk = (walk_mode(whole_booking=booking_whole, skips=skips + readers_left, readers=row_readers())
            if isolated else 'off')
    env, shell_s = walks.scrubbed(env, walk, dense_runs)
    for one in shell_s:
        print(f'Walk: the shell had {one}; the gate says its own', flush=True)
    if theirs := callers_own(os.environ, env, verify):
        print(f"Shell: the caller had {', '.join(theirs)}, and the tests are given {'it' if len(theirs) == 1 else 'them'}: "
              'no gate says so, and one may narrow a test', flush=True)
    print({'cold': 'Walk: every held-out game, cold and dense, ahead of the release tests',
           'landing': f"Walk: the held-out games whose rows do not stand, ahead of the release tests, at "
                      f"`{env['RON_WALK_STRIDE']}`",
           'off': f"Walk: none, {'the combined runner has no step for it' if not isolated else 'the gate leaves readers off'}; "
                  f"a reader that runs walks its own games, at `{env['RON_WALK_STRIDE']}`"}[walk]
          + (f"; asked dense, the pins the branch moves: {', '.join(dense_runs)}" if dense_runs else ''), flush=True)
    policy ={'schema': 1, 'walk': {'mode': walk, 'stride': env['RON_WALK_STRIDE'], 'dense': dense_runs}, 'release_test_threads': test_threads,
              'test_allocator': allocator_policy(env),
              'verify_caches': verify,
              'memory_cap_gib': 32 if isolated else min(32, memory_cap_gib(test_threads)),
              'shared_admission': {'global_cpu_slots': HOST_CPU_SLOTS, 'global_reserved_mib': HOST_MEMORY_MIB,
                                   'cargo_build_jobs': 8, 'all_phases': True,
                                   'off_marker': str(OFF_MARKER), 'off': OFF_MARKER.exists()}}
    if isolated:
        policy['isolated'] = {'slots': library_slots, 'lend': library_lend, 'global_cpu_slots': HOST_CPU_SLOTS, 'global_reserved_mib': HOST_MEMORY_MIB}
    if not lane:
        # The pass of 2026-11-15: the booking gate's merge pins and quiet clock;
        # the pass of 2026-11-16: the clock beside load first, drained only
        # after a red.
        policy['booking'] = {'merge_pins': list(MERGE_PINS), 'quiet_clock': CLOCK_TEST,
                             'clock_beside_load_lease': {'cpu': CLOCK_BESIDE_LOAD[0],
                                                         'memory_mib': CLOCK_BESIDE_LOAD[1], 'drain': False},
                             'quiet_clock_lease': {'cpu': HOST_CPU_SLOTS, 'memory_mib': HOST_MEMORY_MIB,
                                                   'drain': True, 'when': 'only after a red beside load'}}
    if scope is not None:
        # The thirty-fifth steer (Ramon's word): a booking gate scoped to the
        # merges since the last whole one runs the timed tests only when one
        # of them can move a pin; every third landing, and the drain, take
        # the whole gate with no --scope. Forgives nothing, as ever.
        policy['scope'] = {'base': scope, 'widened': widened, 'tier': tier, 'skipped': len(skips),
                           'budget_seconds': budget, 'readers_left': len(readers_left),
                           'timings': str(TIMINGS.relative_to(ROOT))}
    if lane:
        policy['lane'] = {'tests': tests, 'timings': str(TIMINGS.relative_to(ROOT)), 'no_widen': bool(no_widen),
                          'whole': bool(whole),
                          'budget_seconds': budget, 'skipped': len(skips), 'readers_left': len(readers_left), 'old_left': len(old_left),
                          'paperwork_kept': len(paperwork), 'base': base, 'head': head, 'widened': widened,
                          'row_only': row_only, 'dropped': dropped, 'sim_source': sim_source,
                          'game_end': game_end, 'coverage': coverage,
                          'sim_debug': 'left to the booking gate' if sim_left else 'run',
                          'base_overlap': base_overlap,
                          'sim_crate': 'left to the booking gate' if sim_left else 'run',
                          'owes': owes,
                          'client_crate': ('run' if not client_left else 'left to the booking gate'
                                           if CLIENT_PACKAGE not in owed_crates else
                                           f"{', '.join(owed_crates[CLIENT_PACKAGE])} alone, the rest left to the "
                                           'booking gate'),
                          'clock': ('left to the booking gate' if client_left else
                                    'after the release step, beside load; a red is printed and left to '
                                    'the booking gate')}
    (report_dir / 'gate-policy.json').write_text(json.dumps(policy, indent=2) + '\n')
    # No game launch: rondata surveys the user's data files.
    #
    # clippy and fmt run **before** the release suite (parked 639, the
    # thirteenth pass): a worker whose suite is red only on the queue's
    # lines — the commander's half, by rule — stopped here before clippy
    # ever ran, reported "red only on your lines", and the commander's
    # booking gate then failed on a `collapsible_if` in that worker's own
    # code. The cheap checks go first so a paperwork-red gate has still
    # said everything it can about the code; and the steps line at the
    # end says which steps ran, so "red only on X" is read off the gate
    # and never inferred.
    # The steps before the release step are `before_release`'s, the list the
    # lane's reflex before a gate reads too (`tools/pregate.py`).
    commands = before_release(install)
    if not sim_left:
        # A lane that leaves the sim crate's release binaries leaves its debug
        # library too (DECISIONS 197 §2): no path it builds from moved.
        commands.insert(-1, debug_command())
    # The booking gate's two (the pass of 2026-11-15): the pins a merge moves
    # before its release step (`MERGE_PINS`), and the clock after it
    # (`clock_command`; beside load first, alone under a drained lease only
    # after a red, the pass of 2026-11-16), which the release step therefore
    # skips.
    # A lane that keeps the client crate runs the clock the same way, after
    # its release step, and never drains (the pass of 2026-11-23).
    clock_step = not (lane and client_left)
    old_skips = [name for name in old_left if name not in skips]
    release_skips = skips + readers_left + old_skips + owed_skips + ([CLOCK_TEST] if clock_step else [])
    if isolated:
        release = ([sys.executable, 'tools/isolated_tests.py', '--release',
                    '--output', str(report_dir / 'isolated'), '--test-threads', str(test_threads),
                    '--slots', str(library_slots), '--lend', str(library_lend), '--walk', walk]
                   + (['--walk-dense', *dense_runs] if dense_runs else [])
                   # No budget, no timed test left, and so no widening.
                   + (['--every-widening'] if budget is None else [])
                   + ([] if lane else ['--booking'])
                   + [a for p in left_packages for a in ('--exclude-package', p)]
                   + [arg for name in release_skips for arg in ('--skip', name)])
    else:
        release = (['zsh', 'tools/memcap.sh', str(min(32, memory_cap_gib(test_threads))), 'cargo', 'test',
                    '--release', '--no-fail-fast']
                   + (['--workspace'] + [a for p in left_packages for a in ('--exclude', p)] if left_packages else [])
                   + ['--', f'--test-threads={test_threads}']
                   + (['--exact'] + [arg for name in release_skips for arg in ('--skip', name)]
                      if (lane or scope is not None or release_skips) else []))
    commands += ([release] + ([clock_command()] if clock_step else []) if lane
                 else [merge_pins_command(), release, clock_command()])
    if booking_whole:
        # `gates.py` reads `whole` off this line and off no line's absence.
        print('Booking gate whole: every test and every held-out game, cold and dense', flush=True)
    if scope is not None:
        if widened and tier == 1:
            print(f"Booking gate scoped to {scope} (tier 1): {len(skips)} closed held-out score tests "
                  f"left to tier 2 — core held-out, open batteries, and all non-held-out tests kept "
                  f"(widened on {len(widened)} path(s): {widened[0]}{', …' if len(widened) > 1 else ''})",
                  flush=True)
        else:
            print((f"Booking gate scoped to {scope}: " +
                   (f"every timed test — a merge touches {len(widened)} path(s) that can move the pins ({widened[0]}"
                    f"{', …' if len(widened) > 1 else ''})"
                    if widened else
                    f"{len(skips)} timed tests left to the next whole gate" +
                    (", and the reader of the windows' rows with them (DECISIONS 227)" if windows_left else '') +
                    (f"; {scope} is not a ref here, so nothing widened" if touched is None else ''))), flush=True)
    if lane and whole:
        old = f' but {len(old_left)} old one{"s" if len(old_left) != 1 else ""} left to the whole gates' if old_left else ''
        print(f"Lane suite: every test{old}, the timed ones included (--whole, a lane whose item moves no "
              "test; Loop 3489); the commander's lines forgiven as on any lane", flush=True)
    elif lane and widened and no_widen:
        print(f"Lane suite: {budget_clause(skips, budget)} "
              f"booking gate by the brief's --no-widen, though the branch touches {len(widened)} path(s) "
              f"that can move a pin ({widened[0]}{', …' if len(widened) > 1 else ''}); the booking gate "
              "holds the pins (DECISIONS 83)"
              + (f"; the widenings and the harness lobby's start kept ({', '.join(SIM_WIDENINGS + SIM_START)}): the branch moves the sim's source "
                 f"({sim_source[0]}{', …' if len(sim_source) > 1 else ''}; the pass of 2026-11-14)"
                 if sim_source else '')
              + kept_line(paperwork, kept) + client_clause, flush=True)
    elif lane and widened:
        print(f"Lane suite: every timed test — the branch touches {len(widened)} path(s) that can move "
              f"the diff:: pins ({widened[0]}{', …' if len(widened) > 1 else ''}; Loop 2415); "
              f"the word's: {', '.join(tests)}" + sim_clause + client_clause, flush=True)
    elif lane:
        print(f"Lane suite: {budget_clause(skips, budget)} "
              f"booking gate ({TIMINGS.relative_to(ROOT)}); the word's: {', '.join(tests)}"
              + (f"; base {base} is not a ref here, so nothing widened" if touched is None else '')
              + kept_line(paperwork, kept) + sim_clause + client_clause, flush=True)
    reached = []
    seconds = {}  # By the command's identity: the steps end in no order.
    verdicts = []
    held = whole_lane_lock(lane=lane, whole=whole, item=item, path=whole_lock)
    gate_held = (None if (mock_run and gate_lock is None)
                 else bare_gate_lock(lane=lane, env=os.environ, path=gate_lock))
    if gate_held is not None:
        env[GATE_RUN_LOCKED] = '1'
    load_at_start = host_load()
    creations_at_start = creations_reading()
    top_at_start = host_top()
    threads_at_start = host_threads()
    lease_at_start = host_lease()
    # Item 5344: a mock gate takes no real slot (it runs inside a real
    # gate's offline step, which would hold one); a test names its own files.
    slots = (None if not lane or (mock_run and release_slots is None)
             else (release_slots or lane_release_slot_paths()))
    release_slot = (None if slots is None
                    else lambda: lane_release_slot(lane=lane, item=item, paths=slots, sleep=CHILDREN.sleep))
    gate_began = time.monotonic()
    try:
        with ends_with_its_children():
            _run_steps(commands, run=run, env=env, audit_dir=audit_dir, report_dir=report_dir,
                       require_fixtures=require_fixtures, reached=reached, lane=lane, word=tests,
                       seconds=seconds, verdicts=verdicts, release_slot=release_slot,
                       whole=booking_whole, offline_left=offline_left(touched, lane=lane), together=together)
        if lane:
            # Loop 3341: the base is read after the steps, so the line is
            # the freshest a lane can have before its done line.
            commits, overlap = base_moved(base, run=git)
            row_lists = row_list_overlap(base, overlap, run=git)
            print(base_line(base, commits, overlap, row_lists), flush=True)
            print(gated_line(head, head_now(run=git)), flush=True)
            blocking, _ = split_paperwork(overlap, row_lists)
            if blocking:
                raise ValueError(f"the base moved under this branch and both sides touched "
                                 f"{', '.join(blocking)}: take `ccc update <your ref>` and gate again "
                                 "before your done line (Loop 3341)")
            # A forgiven red's line waits with the green one: a step beside, the
            # clock or the base may still be red, and a log has one verdict (pass 1256).
            print(verdicts[0] if verdicts else LANE_GREEN, flush=True)
    except GateStopped as stopped:
        print(f'Gate red: stopped by {signal.Signals(stopped.signum).name}; its children ended with it', flush=True)
        raise
    except Exception as failure:
        if lane and (who := getattr(failure, 'beside', None)):
            print(f'Lane verdict: red in the {who} step, beside the release step ({said_of(failure)})', flush=True)
        raise
    finally:
        # Item 5353: above the receipt's tail, which readers take by position
        # (`Gate steps:` fourth from last, `Host top:` last).
        print(host_creations.line(creations_at_start, creations_reading()), flush=True)
        print(threads_line(host_threads(), threads_at_start), flush=True)
        print(lease_line(host_lease(), lease_at_start), flush=True)
        # In the list's order, whichever began first.
        ran = [c for c in commands if any(c is r for r in reached)]
        ordered = ran + [c for c in commands if not any(c is r for r in ran)]
        print(minutes_line([step_name(c) for c in ordered], [seconds.get(id(c), 0.0) for c in ran],
                           wall=time.monotonic() - gate_began,
                           beside=[step_name(c) for c in ran if is_beside(c)] if together else ()),
              flush=True)
        print(steps_line(ordered, ran), flush=True)
        print(admission_line(admission_summary(report_dir)), flush=True)
        print(load_line(load_at_start, host_load(), os.cpu_count() or 0), flush=True)
        print(top_line(host_top(), top_at_start), flush=True)
        if gate_held is not None:
            free_slot(gate_held)
        if held is not None:
            free_slot(held)
    return report_dir


def gate_run_lock_path(root=ROOT):
    """The shared gate lock `<git-common-dir>/gate-run.lock`, matching
    `tools/gate_run.sh` so a bare `release_gate.py` and `gate_run.sh` serialize
    on the same file across every worktree of the repository."""
    try:
        done = subprocess.run(['git', 'rev-parse', '--git-common-dir'],
                              cwd=root, capture_output=True, text=True, check=True)
        common = Path(done.stdout.strip())
        if not common.is_absolute():
            common = (Path(root) / common).resolve()
        return common / 'gate-run.lock'
    except (OSError, subprocess.SubprocessError):
        return BARE_GATE_LOCK_FALLBACK


def bare_gate_lock(*, lane, env=None, path=None, clock=time.monotonic):
    """Serialize any non-lane gate not already handed the lock by `gate_run.sh`
    (`GATE_RUN_LOCKED`) on `<git-common-dir>/gate-run.lock`.

    Tranche 1217 collision (2026-12-16/17): a bare `release_gate.py` from a
    Codex worktree (`trace-records/gate.log`, pid 11756, ~23:50:45–00:29:03)
    overlapped `gate-drain-1217.log` (pid 14402, 23:55:46–00:38:57) for 33m17s
    because `refuse_a_bare_booking_gate` only checks `CLAUDE_CODE_SESSION_ID`.
    Taking an exclusive flock on the same `gate-run.lock` (verified against
    inode replacement in case an older `lockf` without `-k` unlinked it) makes
    bare gates and `gate_run.sh` queue cleanly without touching mock gates.
    Returns the held fd, or None."""
    if lane:
        return None
    env = os.environ if env is None else env
    if env.get(GATE_RUN_LOCKED):
        return None
    path = Path(path or gate_run_lock_path())
    path.parent.mkdir(parents=True, exist_ok=True)
    while True:
        fd = os.open(path, os.O_RDWR | os.O_CREAT, 0o600)
        try:
            fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError:
            holder = os.pread(fd, 512, 0).decode(errors='replace').strip() or unnamed_holder(path)
            print(f"Gate lock: waiting on {holder}", flush=True)
            started = clock()
            fcntl.flock(fd, fcntl.LOCK_EX)
            print(f"Gate lock: waited {clock() - started:.0f} s", flush=True)
        try:
            if os.stat(path).st_ino == os.fstat(fd).st_ino:
                break
        except FileNotFoundError:
            pass
        os.close(fd)
    os.ftruncate(fd, 0)
    os.pwrite(fd, f"pid {os.getpid()} started {time.strftime('%Y-%m-%dT%H:%M:%S%z')}\n".encode(), 0)
    return fd


def unnamed_holder(path):
    """The waiting line's holder when the lock file is empty (Neon's B2 on
    DECISIONS 193 §2): a bare gate empties the file when it lets go, so an
    empty file under a held lock is `gate_run.sh`'s `lockf -k`, which writes
    no name. It used to name the last bare gate to hold it, a dead pid."""
    return f"{path}, held by a holder that wrote no name (a gate_run.sh gate: lockf writes none)"


def whole_lane_lock(*, lane, whole, item=None, path=None, off=None, clock=time.monotonic):
    """The tranche of 2026-11-12: two lanes ran `--lane --whole` gates beside
    a builder's whole diff:: runs and the booking gate, the budget's 20 slots
    interleaved them test by test (admission 5,466 s summed on one booking
    gate) and the host's load reached 50.9 on 16. A whole lane gate takes an
    exclusive flock on `WHOLE_LANE_LOCK` before its first step and holds the
    fd to its exit; one that finds it held names the holder and blocks. A
    booking gate and a worded lane gate take none, nor does the admission
    kill switch. The file is never unlinked (`resource_budget.py`'s
    discipline: an unlinked lock is two locks). Returns the held fd, or None."""
    if not (lane and whole):
        return None
    if admission_off() if off is None else off:
        return None
    path = Path(path or WHOLE_LANE_LOCK)
    path.parent.mkdir(parents=True, exist_ok=True)
    fd = os.open(path, os.O_RDWR | os.O_CREAT, 0o600)
    try:
        fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        holder = os.pread(fd, 512, 0).decode(errors='replace').strip() or 'a holder that wrote no name'
        print(f"Whole lane: waiting on {holder}", flush=True)
        started = clock()
        fcntl.flock(fd, fcntl.LOCK_EX)
        print(f"Whole lane: waited {clock() - started:.0f} s", flush=True)
    os.ftruncate(fd, 0)
    os.pwrite(fd, f"pid {os.getpid()} item {item if item is not None else 'unnamed'} started "
                  f"{time.strftime('%Y-%m-%dT%H:%M:%S%z')}\n".encode(), 0)
    return fd


def lane_release_slot_paths(directory=None, slots=LANE_RELEASE_SLOTS):
    """The host-wide slot files a lane gate's release step takes one of."""
    directory = Path(directory or LANE_RELEASE_DIR)
    return [directory / f'lane-release-{i}.lock' for i in range(slots)]


def lane_release_slot(*, lane, item=None, paths=None, off=None, clock=time.monotonic,
                      sleep=time.sleep, poll=5.0):
    """Item 5344, item 5343's lever 1(a): a full lane gate took 12.1 minutes
    beside fewer than 1.5 other gates and 30.1 beside two or more
    (`tools/lane_gates.py --base f6bbf114a`); three lanes launched within a
    minute of 17:11 on 2026-12-18 took 37–40 minutes each. Under saturation
    a third gate on the host buys no throughput, so a lane gate takes one of
    `LANE_RELEASE_SLOTS` exclusive flocks before its release step and frees
    it after; one that finds every slot held names the holders, polls, and
    takes the first slot freed. It changes no step, no filter and no
    verdict: the release step runs the same tests, later. A booking gate
    takes none (it holds the gate lock), nor does the admission kill
    switch. The files are never unlinked, and a freed slot is emptied, so a
    waiting line never names a gate that has gone. Returns the held fd, or
    None."""
    if not lane:
        return None
    if admission_off() if off is None else off:
        return None
    paths = [Path(p) for p in (paths or lane_release_slot_paths())]
    fds = []
    for path in paths:
        path.parent.mkdir(parents=True, exist_ok=True)
        fds.append(os.open(path, os.O_RDWR | os.O_CREAT, 0o600))
    started, said = None, None
    try:
        while True:
            for i, fd in enumerate(fds):
                try:
                    fcntl.flock(fd, fcntl.LOCK_EX | fcntl.LOCK_NB)
                except BlockingIOError:
                    continue
                for other in fds[:i] + fds[i + 1:]:
                    os.close(other)
                fds = [fd]
                os.ftruncate(fd, 0)
                os.pwrite(fd, f"pid {os.getpid()} item {item if item is not None else 'unnamed'} started "
                              f"{time.strftime('%Y-%m-%dT%H:%M:%S%z')}\n".encode(), 0)
                if started is not None:
                    print(f"Lane release: waited {clock() - started:.0f} s for slot {i + 1} of {len(paths)}", flush=True)
                else:
                    print(f"Lane release: slot {i + 1} of {len(paths)}, taken at once", flush=True)
                return fd
            holders = [os.pread(fd, 512, 0).decode(errors='replace').strip()
                       or 'a holder that has written no name yet' for fd in fds]
            if holders != said:
                print(f"Lane release: waiting, {len(fds)} of {len(paths)} lane gates hold the release step: "
                      + '; '.join(holders), flush=True)
                said = holders
            if started is None:
                started = clock()
            sleep(poll)
    except BaseException:
        for fd in fds:
            os.close(fd)
        raise


def free_slot(fd):
    """Empty a held lock file and let it go (item 5344; Neon's B2): the
    next waiter reads no name rather than this gate's."""
    try:
        os.ftruncate(fd, 0)
    finally:
        os.close(fd)


def host_load():
    """The one-minute load average, or None where the platform has none."""
    try:
        return os.getloadavg()[0]
    except (OSError, AttributeError):
        return None


def load_line(start, end, cores):
    """Loop 3091 (the forty-first pass): the admission receipt says what a
    gate waited at the door and nothing about what it ran into once
    admitted — the fortieth tranche's lane gates ran 18–32 minutes against
    9.5 while the receipt read seconds, and Ramon read a load of 32 on
    sixteen cores off `top` (Loop 3143). The box's load at the gate's start
    and end, beside its cores, is the contention a pass reads off the gate
    itself; a load past the cores is dilation, whatever the receipt said."""
    def part(v):
        return 'n/a' if v is None else f'{v:.1f}'
    return f"Host load: {part(start)} at start, {part(end)} at end, on {cores} cores"


def creations_reading():
    """The host's process-creation counters now (`tools/host_creations.py`),
    or None. The host outage of 2026-12-21: the kernel's per-boot 32-bit
    count of process creations neared 2^31 and launchd refused every new
    process until a reboot, after a test binary had created about 8,000 a
    second for days with no receipt showing a rate. `Host creations:` is
    that rate over the gate and where the counter stands against 2^31 —
    the pid-version counter, which binds; the module says why. It is
    printed above the positional tail with `Host threads:` rather than
    beside `Host load:`, which would move `Gate steps:` off fourth from
    last. A reader that fails, however it fails, prints n/a: a gate's exit
    never rides on this instrument."""
    try:
        return host_creations.read()
    except Exception:  # noqa: BLE001 — an instrument, never a verdict
        return None


def host_top():
    """The five commands with the most summed CPU, or None where `ps`
    cannot be read."""
    try:
        out = subprocess.run(['ps', '-Ao', 'pcpu=,comm='], capture_output=True, text=True, timeout=20)
    except (OSError, subprocess.SubprocessError):
        return None
    return host_top_summary(out.stdout) if out.returncode == 0 else None


def host_top_summary(ps_text, n=5):
    """The pass of 2026-11-12: two timing tests went red at a load of 46
    to 51 on 16 cores, and the receipt's `Host load:` said how much and
    nothing about what. `ps -Ao pcpu=,comm=`'s text, summed by the
    command's basename (a cargo test run is many `rustc`s, a gate many
    test binaries), the `n` largest first, each to one decimal."""
    sums = {}
    for line in ps_text.splitlines():
        parts = line.strip().split(None, 1)
        if len(parts) != 2:
            continue
        try:
            cpu = float(parts[0])
        except ValueError:
            continue
        name = os.path.basename(parts[1].rstrip('/')) or parts[1]
        sums[name] = sums.get(name, 0.0) + cpu
    ranked = sorted(sums.items(), key=lambda kv: (-kv[1], kv[0]))[:n]
    return [(name, round(cpu, 1)) for name, cpu in ranked]


def host_threads():
    """The host's runnable threads and the five commands that hold the
    most, or None where `ps` cannot be read."""
    try:
        out = subprocess.run(['ps', '-AM', '-o', 'comm='], capture_output=True, text=True, timeout=20)
    except (OSError, subprocess.SubprocessError):
        return None
    return host_threads_summary(out.stdout) if out.returncode == 0 else None


def host_threads_summary(ps_text, n=5):
    """The pass of 2026-12-20, second: three receipts read a host load of
    187.9 to 278.1 on 16 cores beside a `Host top:` whose five commands
    summed under nine cores. The load average counts runnable threads and
    a CPU share cannot. `ps -AM -o comm=`'s text: a process's first row
    opens with its user and ends with its command (nine columns before
    it), each further thread's row opens blank with its pid, share and
    state. The threads whose state opens with `R`, summed by the command's
    basename: the total, and the `n` largest."""
    counts, total, name = {}, 0, None
    for line in ps_text.splitlines():
        if not line.strip():
            continue
        if line[:1].isspace():
            parts = line.split()
            state = parts[2] if len(parts) > 2 else ''
        else:
            parts = line.split(None, 9)
            if len(parts) < 10 or parts[0] == 'USER':
                name = None
                continue
            state = parts[4]
            name = os.path.basename(parts[9].strip().rstrip('/')) or parts[9].strip()
        if name is not None and state.startswith('R'):
            counts[name] = counts.get(name, 0) + 1
            total += 1
    ranked = sorted(counts.items(), key=lambda kv: (-kv[1], kv[0]))[:n]
    return total, ranked


def threads_line(end, start):
    """`Host threads: 212 runnable (client-… 96, rustc 40, …) at end; … at
    start` — printed above the receipt's tail, which readers take by
    position."""
    def part(threads):
        if not threads:
            return 'n/a'
        total, ranked = threads
        named = ', '.join(f'{name} {count}' for name, count in ranked)
        return f'{total} runnable' + (f' ({named})' if named else '')
    return f"Host threads: {part(end)} at end; {part(start)} at start"


def top_line(end, start):
    """`Host top: cargo 812.3, rustc 400.1, … at end; … at start` — the
    receipt's second contention line, beside `Host load:`, whose shape
    `tools/gates.py` parses and which this line leaves alone."""
    def part(top):
        return 'n/a' if not top else ', '.join(f'{name} {cpu:.1f}' for name, cpu in top)
    return f"Host top: {part(end)} at end; {part(start)} at start"


def host_lease():
    """`host_lease_summary` of the live host, or None where `ps` or the
    budget's slots cannot be read."""
    try:
        out = subprocess.run(['ps', '-axo', 'pid=,ppid=,pgid=,pcpu=,comm='], capture_output=True, text=True,
                             timeout=20)
        held = lease_status() + lease_lent()
    except (OSError, ValueError, subprocess.SubprocessError):
        return None
    return host_lease_summary(out.stdout, held) if out.returncode == 0 else None


def host_lease_summary(ps_text, held, n=3):
    """Item 5353 (parked 5348a): `Host top:` names commands, not whose lease
    they run under, so a gate that started at load 80.4 could not say whether
    the lanes' own builds were outside the budget. This splits `ps`'s CPU
    (`pid ppid pgid pcpu comm`) into the processes under a held slot (each
    owner's supervisor and child, their process groups and descendants, as
    `resource_budget.rss_for_roots` counts a lease's memory) and the rest.
    `(leased cores, CPU slots held, unleased cores, the n largest unleased
    commands)`; `ps`'s `pcpu` is a decaying average, so a short-lived
    process reads low on both sides alike."""
    table = {}
    for line in ps_text.splitlines():
        parts = line.split(None, 4)
        if len(parts) != 5:
            continue
        try:
            pid, parent, group, cpu = int(parts[0]), int(parts[1]), int(parts[2]), float(parts[3])
        except ValueError:
            continue
        table[pid] = (parent, group, cpu, os.path.basename(parts[4].strip().rstrip('/')) or parts[4].strip())
    roots = set()
    for slot in held:
        owner = slot.get('owner')
        if isinstance(owner, dict):
            roots.update(p for p in (owner.get('supervisor_pid'), owner.get('child_pid'))
                         if type(p) is int and p > 0)
    leased = set(roots) | {pid for pid, row in table.items() if row[1] in roots}
    children = {}
    for pid, row in table.items():
        children.setdefault(row[0], []).append(pid)
    pending = list(leased)
    while pending:
        for child in children.get(pending.pop(), []):
            if child not in leased:
                leased.add(child)
                pending.append(child)
    rest = {}
    for pid, row in table.items():
        if pid not in leased:
            rest[row[3]] = rest.get(row[3], 0.0) + row[2]
    top = sorted(rest.items(), key=lambda kv: (-kv[1], kv[0]))[:n]
    return (sum(table[p][2] for p in leased if p in table) / 100, len(held), sum(rest.values()) / 100,
            [(name, round(cpu / 100, 1)) for name, cpu in top if round(cpu / 100, 1) > 0])


def lease_line(end, start):
    """`Host lease: leased 7.1 cores over 20 slots, unleased 2.1 (rustc 1.2, …)
    at end; … at start` — beside `Host top:`, the share of the host's CPU the
    budget admitted (item 5353)."""
    def part(split):
        if split is None:
            return 'n/a'
        leased, slots, unleased, top = split
        named = f" ({', '.join(f'{name} {cpu:.1f}' for name, cpu in top)})" if top else ''
        return f'leased {leased:.1f} cores over {slots} slots, unleased {unleased:.1f}{named}'
    return f"Host lease: {part(end)} at end; {part(start)} at start"


def admission_summary(report_dir):
    """The trial's second number (DECISIONS 75): the seconds this gate's
    leases spent waiting for host admission, summed over every `resource
    budget timing:` receipt the report's logs carry — the isolated runner's
    per-test logs and the steps' own — written to `admission.json`."""
    waits = []
    for log in sorted(Path(report_dir).rglob('*.log')):
        with open(log, errors='replace') as stream:
            for line in stream:
                if line.startswith('resource budget timing: '):
                    try:
                        waits.append(float(json.loads(line.split(': ', 1)[1])['wait_seconds']))
                    except (ValueError, KeyError, TypeError):
                        pass
    summary = {'schema': 1, 'leases': len(waits), 'wait_seconds': round(sum(waits), 1),
               'longest_wait_seconds': round(max(waits), 1) if waits else 0.0,
               'admission_off': OFF_MARKER.exists()}
    (Path(report_dir) / 'admission.json').write_text(json.dumps(summary, indent=2) + '\n')
    return summary


def admission_line(summary):
    return (f"Admission wait: {summary['wait_seconds']} s over {summary['leases']} leases, "
            f"longest {summary['longest_wait_seconds']} s" + (' (admission off)' if summary['admission_off'] else ''))


def step_name(command):
    """The step a gate command is, in the words the handoff uses."""
    if is_clock(command):
        return 'clock'
    if is_merge_pins(command):
        return 'merge pins'
    if command == ['sh', 'tools/source_pins.sh']:
        return 'pins'
    if 'tools/offline_tests.py' in command:
        return 'offline'
    if 'clippy' in command:
        return 'clippy'
    if 'fmt' in command:
        return 'fmt'
    if command[:3] == ['cargo', 'run', '-p']:
        return 'survey'
    if is_guard_suites(command):
        return 'guard suites'
    if list(command) == debug_command():
        return 'debug'
    if '--release' in command:
        return 'release'
    if any(str(a).endswith('guard.sh') for a in command):
        return 'guard'
    return command[-1]


def minutes_line(names, seconds, wall=None, beside=()):
    """`Gate minutes: offline 0.3, clippy 1.9, …; not reached: …` — where a
    gate's minutes went, step by step (the forty-second pass: the lane gate
    is two thirds of what a landing waits, and the receipt said only that
    its steps ran). `wall` is the gate's own, which its steps no longer sum to
    since some run `beside` the rest (item 5788): named, and past a `;`."""
    ran = [f'{n} {s / 60:.1f}' for n, s in zip(names, seconds)]
    rest = names[len(seconds):]
    line = 'Gate minutes: ' + (', '.join(ran) or 'none ran')
    if wall is not None:
        line += f'; wall {wall / 60:.1f}' + (f", with {', '.join(beside)} beside the rest" if beside else '')
    if rest:
        line += f"; not reached: {', '.join(rest)}"
    return line


def steps_line(commands, reached):
    """`Gate steps: <ran>; not reached: <rest>` — the last line a gate prints.

    A step that ran and failed is on the ran side (its own output says
    so); the point of the line is the other side: what a red gate never
    got to, which is what a worker's "red only on my lines" claim has to
    be checked against.
    """
    names = [step_name(c) for c in commands]
    ran = names[:len(reached)]
    rest = names[len(reached):]
    line = f"Gate steps: {len(ran)} of {len(names)} ran ({', '.join(ran) or 'none'})"
    if rest:
        line += f"; not reached: {', '.join(rest)}"
    return line


def merge_pins_line(log, returncode):
    """`Merge pins: red on …` — the tests the merge-pins step failed, read
    off its log, or its exit when it names none (a build error, a kill), and what
    its red is to the release step it runs beside (item 5792)."""
    beside = ': the release step beside them is stopped for it, or never began'
    try:
        failed = summarize_tests(log, release_completed=False)['failed_tests'] if Path(log).is_file() else []
    except (OSError, ValueError) as error:
        return f'Merge pins: exit {returncode}, cannot read {log}: {error}{beside}'
    return ('Merge pins: ' + (f"red on {', '.join(failed)}" if failed else f'exit {returncode}, no test named') + beside)


def _check_offline_result(log, jobs):
    """Reconcile verbose unittest rows, ordered worker results and the supervisor total."""
    try:
        lines = Path(log).read_text(errors='replace').splitlines()
    except OSError as error:
        raise ValueError(f'{log}: cannot verify offline tests: {error}') from error
    batches = worker_batches(jobs)
    batch = ran = skipped = 0
    batch_skips = expected_failures = 0
    names = set()
    seen_all = set()
    pending = None
    need_ok = finished = False
    for line in lines:
        if row := re.match(r'^test\w* \((\w+\.[^()]+)\)', line):
            if pending or need_ok or batch >= len(batches) or row[1] in names or row[1] in seen_all:
                raise ValueError(f'{log}: unexpected offline test {row[1]} after {batch} batches')
            pending = row[1]
            names.add(pending)
            seen_all.add(pending)
        # Docstrings, warnings and output from a case can separate its name and status.
        if pending and (status := re.search(r'(?:^| \.\.\. )(ok|skipped .+|expected failure)$', line)):
            batch_skips += status[1].startswith('skipped ')
            expected_failures += status[1] == 'expected failure'
            pending = None
        elif line.startswith('Ran '):
            count = re.fullmatch(r'Ran (\d+) tests? in \d+(?:\.\d+)?s', line)
            if (not count or pending or need_ok or batch >= len(batches)
                    or not names or int(count[1]) != len(names)):
                raise ValueError(f'{log}: incomplete offline batch {batch + 1}, {len(names)} rows, {line}')
            modules = {name.split('.', 1)[0] for name in names}
            expected_modules = {suite_name(entry) for entry in batches[batch]}
            if modules != expected_modules:
                raise ValueError(f'{log}: offline batch {batch + 1} expected {sorted(expected_modules)}, got {sorted(modules)}')
            ran += len(names)
            names.clear()
            need_ok = True
        elif line.startswith(('OK', 'FAILED')):
            details = []
            if batch_skips:
                details.append(f'skipped={batch_skips}')
            if expected_failures:
                details.append(f'expected failures={expected_failures}')
            expected = 'OK' + (f" ({', '.join(details)})" if details else '')
            if not need_ok or line != expected:
                raise ValueError(f'{log}: unexpected offline batch {batch + 1} result {line}, expected {expected}')
            skipped += batch_skips
            batch_skips = expected_failures = 0
            batch += 1
            need_ok = False
        elif line.startswith('Offline tests:'):
            total = re.fullmatch(r'Offline tests: (\d+) ran in \d+\.\d+s with (\d+) workers, (\d+) skipped', line)
            if (finished or batch != len(batches) or not ran or not total
                    or tuple(map(int, total.groups())) != (ran, jobs, skipped)):
                raise ValueError(f'{log}: {batch}/{len(batches)} batches, {ran} tests, {jobs} workers, '
                                 f'{skipped} skipped disagree with {line}')
            finished = True
    if not finished:
        raise ValueError(f'{log}: missing offline total after {batch}/{len(batches)} batches')


def _check_merge_pins(log):
    """Cargo unions the substring filters. Its exit and the total alone
    cannot tell us whether any particular filter selected a live test."""
    try:
        lines = Path(log).read_text(errors='replace').splitlines()
    except OSError as error:
        raise ValueError(f'{log}: cannot verify merge pins: {error}') from error
    evidence = [line.strip() for line in lines
                if line.lstrip().startswith(('Running ', 'running ', 'test '))]
    if len(evidence) < 3:
        raise ValueError(f'{log}: incomplete merge pin results')
    heading, count, *rows, result = evidence
    binary = RUNNING.match(heading)
    if not (binary and heading.startswith('Running unittests ')
            and Path(heading.split()[2]).parts[-2:] == ('src', 'lib.rs')
            and Path(binary.group(1)).name.rsplit('-', 1)[0] == 'rondata'):
        raise ValueError(f'{log}: expected the rondata library, got {heading}')
    passed, ignored, pending = set(), set(), set()
    for row in rows:
        if slow := re.fullmatch(r'test (\S+) has been running for over \d+ seconds', row):
            pending.add(slow[1])
            continue
        match = re.fullmatch(r'test (\S+) \.\.\. (ok|ignored(?:, .*)?)', row)
        if not match:
            raise ValueError(f'{log}: unexpected merge pin result: {row}')
        name, status = match.groups()
        if name in passed or name in ignored:
            raise ValueError(f'{log}: duplicate merge pin result: {name}')
        if not any(pin in name for pin in MERGE_PINS):
            raise ValueError(f'{log}: unselected merge pin: {name}')
        (passed if status == 'ok' else ignored).add(name)
        pending.discard(name)
    if pending:
        raise ValueError(f"{log}: unfinished merge pins: {', '.join(sorted(pending))}")
    missing = [pin for pin in MERGE_PINS if not any(pin in name for name in passed)]
    if missing:
        raise ValueError(f"{log}: no passing test for merge pins: {', '.join(missing)}")
    total = len(passed) + len(ignored)
    if (count != f'running {total} test{"s" if total != 1 else ""}'
            or not re.fullmatch(rf'test result: ok\. {len(passed)} passed; 0 failed; {len(ignored)} ignored; '
                                r'0 measured; \d+ filtered out; finished in \d+(?:\.\d+)?s', result)):
        raise ValueError(f'{log}: inconsistent merge pin totals: {count}, {result}')


def _check_clock_result(log):
    """Cargo exits zero even when --exact selected nothing. Require the
    target, test and single pass in this attempt's own libtest output."""
    expected = f'{log}: expected one passing {CLOCK_TARGET} test {CLOCK_TEST}'
    try:
        lines = Path(log).read_text(errors='replace').splitlines()
    except OSError as error:
        raise ValueError(f'{expected}: {error}') from error
    evidence = [line.strip() for line in lines
                if line.lstrip().startswith(('Running ', 'running ', 'test '))]
    if len(evidence) == 4:
        heading, count, test, result = evidence
        binary = RUNNING.match(heading)
        if (binary and Path(binary.group(1)).name.rsplit('-', 1)[0] == CLOCK_TARGET
                and count == 'running 1 test' and test == f'test {CLOCK_TEST} ... ok'
                and re.fullmatch(r'test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured; '
                                 r'\d+ filtered out; finished in \d+(?:\.\d+)?s', result)):
            return
    raise ValueError(f'{expected}, observed {evidence[:5]}')


def _run_clock(command, *, run, env, log, drained_log, lane=False, whole=True):
    """The booking gate's `clock` step (the pass of 2026-11-16): one attempt
    beside load under a small lease (`CLOCK_BESIDE_LOAD`); only if it is
    red, a second alone under the drained lease of the whole host, whose
    exit is the step's. One `Clock:` line says which happened. A lane's is
    the first attempt alone (the pass of 2026-11-23): its red is printed and
    left to the booking gate, and the step goes on."""
    try:
        # The first attempt, a lane's too, waits the booking probe's 30 s (item 5348).
        run(command, cwd=ROOT, env=dict(env, RON_CLOCK_BOOKING_PROBE='1'), check=True, log=log)
    except subprocess.CalledProcessError as first:
        if lane:
            print(f'Clock: red beside load (exit {first.returncode}) — left to the booking gate, which '
                  'measures it alone; a lane never drains the host (the pass of 2026-11-23)', flush=True)
            return
        print(f'Clock: red beside load (exit {first.returncode}); measuring once more alone under the '
              'drained lease', flush=True)
        try:
            run(command, cwd=ROOT, env=dict(env, RON_CLOCK_BOOKING_PROBE='0'),
                check=True, log=drained_log, drain=True)
        except subprocess.CalledProcessError:
            if not whole and _clock_unmeasured(drained_log):
                print(f'Clock: red beside load (exit {first.returncode}), then unmeasured under the drained '
                      'lease (the host stayed over its cores) — left to the next whole gate, which measures '
                      'it on a quiet host (the pass of 2026-12-20, second)', flush=True)
                return
            print(f'Clock: red beside load (exit {first.returncode}), then red alone under the drained lease',
                  flush=True)
            raise
        _check_clock_result(drained_log)
        print(f'Clock: red beside load (exit {first.returncode}), then green alone under the drained lease',
              flush=True)
        return
    _check_clock_result(log)
    print('Clock: green beside load', flush=True)


def _isolated_exit_issue(directory, tests):
    """What is wrong between the exits of an isolated release step and its log, or None: each
    executable is once on each side, the same ones on both, and each exit is the one its test
    results give; the last exit covers all doctests together. What each side holds is asked
    and never its order, which says nothing here (`_isolated_exits`). A combined run has no
    isolated directory."""
    if not directory.exists():
        return None
    try:
        ran, said, (docs, docs_want) = _isolated_exits(directory, tests)
    except (OSError, ValueError, KeyError, TypeError) as error:
        return f'isolated exit evidence unreadable: {error}'
    had, wants = dict(ran), dict(said)
    wrong = [f'{name} is there twice by {where}' for where, side in (('targets.json', ran), ('the log', said))
             for name, many in Counter(name for name, _ in side).items() if many > 1]
    wrong += [f'{name} has an exit and no result in the log' for name in had if name not in wants]
    wrong += [f'{name} has a result in the log and no exit' for name in wants if name not in had]
    wrong += [f'{name} exited {had[name]} where its tests say {want}' for name, want in wants.items()
              if had.get(name, want) != want]
    if wrong:
        return f"isolated exits disagree with test results: {'; '.join(wrong)}"
    if docs != docs_want:
        return f'isolated doctest exit {docs} disagrees with test results'
    return None


def _release_reports(audit_dir, report_dir, log, completed):
    """Save both reports even if one source or destination is unusable."""
    audit_error = None
    try:
        summary = summarize_requests(audit_dir, release_completed=completed)
        output = report_dir / 'fixture-coverage.json'
        coverage = (json.dumps(summary, indent=2) + '\n').encode()
        output.write_bytes(coverage)
        print(f"Fixture audit: {summary['observed_requests']} requests, "
              f"{summary['missing_fixtures']} missing fixtures; {output}", flush=True)
        print(f"Fixture SHA-256: {hashlib.sha256(coverage).hexdigest()}", flush=True)
        for row in summary['fixtures']:
            if row['missing_requests']:
                print(f"  missing: {row['name']}", flush=True)
        if not summary['coverage_observed']:
            print('Fixture coverage is unobserved: no requests recorded', flush=True)
    except (OSError, ValueError) as error:
        print(f'Fixture audit failed: {error}', flush=True)
        audit_error = error

    try:
        tests = summarize_tests(log, release_completed=completed) \
            if Path(log).is_file() else \
            {'schema': 1, 'release_completed': completed, 'binaries': [],
             'failed_tests': [], 'binaries_failed': 0}
        if issue := _isolated_exit_issue(report_dir / 'isolated', tests):
            tests.setdefault('inconsistencies', []).append(issue)
        (report_dir / 'test-summary.json').write_text(json.dumps(tests, indent=2) + '\n')
        print('Test summary: ' + ('; '.join(
            f"{row['name']} {row['result']} {row['passed']} passed"
            + (f" / {row['failed']} failed" if row['failed'] else '')
            for row in tests['binaries']) or 'no test result observed'), flush=True)
        for name in tests['failed_tests']:
            print(f"  failed: {name}", flush=True)
    except (OSError, ValueError) as error:
        print(f'Test summary failed: {error}', flush=True)
        raise
    if audit_error is not None:
        raise audit_error
    return summary, tests


# **A half-written build cache is cleaned and the step run once more** (the
# pass of 2026-12-21, T2). `gate-book-5464-5465.log`'s guard step was killed
# at its 1,800 s timeout while cargo built `rondata`'s release test library
# under load 346; the next gate in that tree (`gate-book-5464-5465b.log`)
# failed to link it on 180 undefined symbols, every one `.llvm.<n>`, until
# `cargo clean --release -p rondata` was run there by hand. Such a symbol is a
# name LLVM gives a function local to one codegen unit when another unit of
# the same build calls it: no source asks for one, so only objects from two
# different builds of the crate can disagree on it. The signature is the
# whole failure: a link error, at least one undefined symbol and every one
# LLVM-local, one package that could not compile, no other `error` line. A
# real compile or link error has a name the source asks for, or an
# `error[E…]`, and is never retried.
STALE_LINK = re.compile(r'^error: linking with `[^`]+` failed')
STALE_UNDEFINED = 'Undefined symbols for architecture'
STALE_SYMBOL = re.compile(r'^\s+"([^"]+)", referenced from:$')
LLVM_LOCAL = re.compile(r'\.llvm\.\d+$')
COULD_NOT_COMPILE = re.compile(r'^error: could not compile `([A-Za-z0-9_-]+)`')
BUILD_PROFILE = re.compile(r'/target/(release|debug)/deps/')
STALE_CLEAN_LOG = 'stale-cache-clean.log'


def stale_link(text):
    """`(package, profile)` when a failed step's log is a half-written build
    cache's link failure and nothing else, else None."""
    lines = text.splitlines()
    start = next((i for i, line in enumerate(lines) if STALE_LINK.match(line)), None)
    if start is None or not any(STALE_UNDEFINED in line for line in lines[start:]):
        return None
    symbols = [m.group(1) for line in lines[start:] if (m := STALE_SYMBOL.match(line))]
    if not symbols or not all(LLVM_LOCAL.search(symbol) for symbol in symbols):
        return None
    failed = [(i, m.group(1)) for i, line in enumerate(lines) if (m := COULD_NOT_COMPILE.match(line))]
    if len(failed) != 1 or failed[0][0] < start:
        return None
    if any(line.startswith('error') and not STALE_LINK.match(line) and not COULD_NOT_COMPILE.match(line)
           for line in lines):
        return None
    profiles = {m.group(1) for line in lines[start:failed[0][0]] for m in BUILD_PROFILE.finditer(line)}
    if len(profiles) != 1:
        return None
    return failed[0][1], profiles.pop()


def _run_cleaning_a_stale_cache(command, *, run, env, log, report_dir, audit_dir, is_release):
    """`run` once; on the half-written cache's signature alone (`stale_link`),
    clean that package's artifacts of that profile and run once more. The
    first attempt's log is kept as `<step>-stale-cache.log`. A release step
    that recorded a fixture request had run tests, and is never run twice."""
    try:
        return run(command, cwd=ROOT, env=env, check=True, log=log)
    except subprocess.CalledProcessError:
        try:
            text = Path(log).read_text(errors='replace')
        except OSError:
            text = ''
        found = stale_link(text)
        if found is None:
            raise
        package, profile = found
        name = step_name(command)
        clean = ['cargo', 'clean'] + (['--release'] if profile == 'release' else []) + ['-p', package]
        if is_release and any(Path(audit_dir).iterdir()):
            print(f'Stale build cache: the {name} step failed to link `{package}` ({profile}), but it ran '
                  f"tests before it failed, so it is not run again; `{' '.join(clean)}` in this tree "
                  f'clears it', flush=True)
            raise
        symbols = sum(1 for line in text.splitlines() if STALE_SYMBOL.match(line))
        print(f'Stale build cache: the {name} step failed to link `{package}` ({profile}) on {symbols} '
              f'undefined symbol(s), every one LLVM-local (`.llvm.<n>`): objects of two builds, which a '
              f'build killed mid-write leaves, never a source error (the pass of 2026-12-21). Cleaning '
              f"with `{' '.join(clean)}` and running the step once more; the first attempt's log is "
              f'{Path(log).stem}-stale-cache.log', flush=True)
        os.replace(log, Path(log).with_name(Path(log).stem + '-stale-cache.log'))
        clean_env = {k: v for k, v in env.items() if k != 'RON_GATE_RESOURCE_POLICY'}
        run(clean, cwd=ROOT, env=clean_env, check=True, log=str(Path(report_dir) / STALE_CLEAN_LOG))
        try:
            return run(command, cwd=ROOT, env=env, check=True, log=log)
        except subprocess.CalledProcessError:
            print(f'Stale build cache: the {name} step failed again after the clean; that failure is its '
                  f'verdict, and it is not run a third time', flush=True)
            raise


def _run_steps(commands, *, run, env, audit_dir, report_dir, require_fixtures, reached,
               lane=False, word=(), seconds=None, verdicts=None, release_slot=None,
               whole=True, offline_left=False, together=False):
    """The steps in line, `BESIDE`'s chains beside those that follow them, and the
    merge's pins beside the release step (`BEHIND_THE_GUARD`);
    the clock is last and alone, since it measures the host."""
    passed = set()

    def step(command, exited=lambda red: None):
        is_release = step_name(command) == 'release'
        # Item 5344: the wait for a slot is before the step's clock starts,
        # so `Gate minutes:` stays the steps' own.
        slot = release_slot() if is_release and release_slot is not None else None
        try:
            _run_step(command, run=run, env=env, audit_dir=audit_dir, report_dir=report_dir,
                      require_fixtures=require_fixtures, reached=reached, lane=lane, word=word,
                      seconds=seconds, verdicts=verdicts, is_release=is_release,
                      whole=whole, offline_left=offline_left, passed=passed, exited=exited)
        finally:
            if slot is not None:
                free_slot(slot)

    chains = [[c for c in commands if step_name(c) in names] for names in BESIDE]
    of_chains = [c for chain in chains for c in chain]
    if not together or not of_chains:
        for command in commands:
            step(command)
        return
    ahead = commands[:next(i for i, c in enumerate(commands) if step_name(c) in sum(BESIDE, ()))]
    rest = [c for c in commands if not any(c is x for x in ahead + of_chains)]

    def front(at, begin, exited):
        for command in rest:
            if step_name(command) == BEHIND_THE_GUARD:
                begin([command], lambda log=step_log(report_dir, command): pins_built(log))
            elif not is_clock(command):
                at(command)
                step(command, exited)
    for command in ahead:
        step(command)
    run_beside(chains, step, front, name=step_name, where=lambda c: step_log(report_dir, c))
    for command in rest:
        if is_clock(command):
            step(command)


def step_log(report_dir, command):
    name = step_name(command)
    return report_dir / ('release-tests.log' if name == 'release' else name.replace(' ', '-') + '.log')


def _run_step(command, *, run, env, audit_dir, report_dir, require_fixtures, reached,
              lane, word, seconds, verdicts, is_release, whole=True, offline_left=False, passed=None,
              exited=lambda red: None):
    """`passed` gathers the names of the steps that passed: `reached` holds
    every step begun, an offline red left to the booking gate among them.
    `exited(red)` is called where the step has exited by itself, before what it left is read."""
    passed = set() if passed is None else passed
    began = time.monotonic()
    child_env = env.copy()
    completed = False
    held = None
    if is_release:
        child_env['RON_FIXTURE_AUDIT_DIR'] = str(audit_dir)
    else:
        child_env.pop('RON_GATE_SHADOW_FROM', None)
    if step_name(command) == 'guard':
        if lane:
            child_env['RON_LANE'] = '1'
        # The offline step is every gate's, beside this one: its red is the
        # gate's, and one left to the booking gate runs these suites itself.
        if {'pins', 'fmt'} <= passed:
            child_env['RON_GUARD_PRIOR_STEPS_DONE'] = '1'
    extra = {'log': str(report_dir / 'release-tests.log' if is_release else step_log(report_dir, command))}
    try:
        reached.append(command)
        ok = True
        if is_clock(command):
            _run_clock(command, run=run, env=child_env, log=extra['log'],
                       drained_log=str(report_dir / 'clock-drained.log'), lane=lane, whole=whole)
        elif step_name(command) == 'offline':
            ok = _run_offline(command, run=run, env=child_env, log=extra['log'],
                              again_log=str(report_dir / 'offline-again.log'), lane=lane, left=offline_left)
            if not ok:
                run(guard_suites_command(), cwd=ROOT, env=child_env, check=True,
                    log=str(report_dir / 'guard-suites.log'))
        else:
            _run_cleaning_a_stale_cache(command, run=run, env=child_env, log=extra['log'],
                                        report_dir=report_dir, audit_dir=audit_dir, is_release=is_release)
            if is_merge_pins(command):
                _check_merge_pins(extra['log'])
        completed = True
        exited(False)  # Green, and no step beside that is red from here on stopped it (parked 5793a).
        if ok:
            passed.add(step_name(command))
    except subprocess.CalledProcessError as failure:
        CHILDREN.check()
        exited(True)  # Before what it left is read: a step beside that is red meanwhile is the second (item 5793).
        failure.walk_red = walk_red(extra['log']) if is_release else None
        if is_merge_pins(command):
            print(merge_pins_line(extra['log'], failure.returncode), flush=True)
        if lane and step_name(command) == 'guard':
            print(LANE_GUARD_RED, flush=True)
        if not (lane and is_release):
            raise
        held = failure
    finally:
        if seconds is not None:
            seconds[id(command)] = time.monotonic() - began
        # A release step stopped for another's red has no verdict of its own.
        if is_release and not CHILDREN.stopped():
            try:
                summary, tests = _release_reports(audit_dir, report_dir, extra['log'], completed)
            except (OSError, ValueError) as error:
                # Report errors stop a successful run. A failed child
                # stays the primary failure, even on a lane that would
                # otherwise consider forgiving cargo exit 101.
                if completed:
                    raise
                if held is not None:
                    raise held from error
                # A child exception already in flight resumes here.
    if held is not None and held.returncode != CARGO_TESTS_FAILED:
        if not tests['binaries']:
            if said := held.walk_red:
                line = f'Lane verdict: red in the walk ahead of the tests ({held.returncode}), and no test ran: {said}'
                print(line, flush=True)
                if verdicts is not None:
                    verdicts.append(line)
            raise held
        line = lane_exit_verdict(held.returncode, tests['failed_tests'],
                                 _isolated_exit_mismatches(Path(report_dir) / 'isolated', tests))
        print(line, flush=True)
        if verdicts is not None:
            verdicts.append(line)
        raise held
    if held is not None:
        census = None
        if any(name.endswith(CENSUS_PIN) for name in tests['failed_tests']):
            census = next(filter(None, map(census_moved, census_logs(extra['log'], report_dir))), None)
        forgiven, line = lane_verdict(tests['failed_tests'], census=census,
                                      inconsistencies=tests.get('inconsistencies'))
        if verdicts is not None:
            verdicts.append(line)
        if not forgiven:
            print(line, flush=True)
            raise held
    if is_release:
        if not summary['observed_requests']:
            raise ValueError('release produced no fixture audit; coverage is unobserved')
        if not tests['binaries']:
            raise ValueError('release printed no test result; the suite is unobserved')
        if completed and (tests['failed_tests'] or tests['binaries_failed']
                          or any(row['result'] == 'FAILED' for row in tests['binaries'])):
            raise ValueError('release exited successfully but reported failures; see test-summary.json')
        if tests.get('inconsistencies'):
            raise ValueError('inconsistent release results: ' + '; '.join(tests['inconsistencies']))
        if require_fixtures and summary['missing_fixtures']:
            raise ValueError('requested fixtures are missing; see fixture-coverage.json')
        if word and (missed := unmatched_filters(extra['log'], word)):
            raise ValueError(f"the word's filters matched no test that ran: {', '.join(missed)}")


STALE_AGENT_HOURS = 6


def stale_agent_worktrees(porcelain, age_hours, *, limit=STALE_AGENT_HOURS):
    """Loop 2724: the `agent-*` worktrees `git worktree list --porcelain`
    names whose age (`age_hours(path)`, None when unknown) is past the limit,
    each as `(path, age, head)`.
    The harness cuts a subagent's worktree under the main checkout's
    `.claude/worktrees/`, every lane's in one directory; a sweep's go with
    its landing (the frame's row), and three of the thirty-fifth tranche's
    stood a day, two with unmerged tips, named by nothing."""
    out = []
    for block in porcelain.strip().split('\n\n'):
        lines = block.strip().split('\n')
        if not lines[0].startswith('worktree '):
            continue
        path = lines[0][len('worktree '):].strip()
        if '/.claude/worktrees/agent-' not in path:
            continue
        head = next((l[len('HEAD '):].strip() for l in lines[1:] if l.startswith('HEAD ')), '')
        age = age_hours(path)
        if age is not None and age > limit:
            out.append((path, age, head))
    return out


def refuse_stale_agent_worktrees(stale, *, lane, merged):
    """The booking gate refuses a stale tree whose tip is not in the gated
    commit's history (`merged(head)` false): that is work nothing names,
    which is what Loop 2724 was written for. A merged one is clutter and is
    printed, never refused (Loop 4090): since the chain is built by the
    driver's in-session builders every step leaves one, the driver's reap of
    it is refused by the classifier and by the harness's own lock, and a
    gate that stops on it stops on something no session can clear. A lane
    gate never looks, because the directory is every lane's and a red would
    land on the wrong lane."""
    if lane or not stale:
        return
    def names(rows):
        return ', '.join(f'{Path(p).name} ({h:.1f} h)' for p, h, _ in rows)
    done = [row for row in stale if merged(row[2])]
    open_ = [row for row in stale if not merged(row[2])]
    if done:
        print(f'Agent worktrees: {len(done)} merged agent-* tree(s) stand past {STALE_AGENT_HOURS} h: '
              f'{names(done)} — clutter, reaped at a pass (`python3 tools/reap_agents.py --yes`)')
    if open_:
        raise ValueError(f'{len(open_)} stale agent-* worktree(s) under the main checkout, past '
                         f'{STALE_AGENT_HOURS} h, with a tip this commit does not hold: {names(open_)} — '
                         f'a sweep\'s go with its landing (Loop 2724); merge or read each, then '
                         f'`git worktree remove` it')


def stale_agent_worktrees_now():
    porcelain = subprocess.run(['git', 'worktree', 'list', '--porcelain'], cwd=ROOT, check=True,
                               capture_output=True, text=True).stdout
    now = time.time()

    def age_hours(path):
        try:
            return (now - os.path.getmtime(path)) / 3600
        except OSError:
            return None
    return stale_agent_worktrees(porcelain, age_hours)


def agent_tip_is_merged(head):
    """Whether `head` is in the history of the commit the gate runs on."""
    return bool(head) and subprocess.run(['git', 'merge-base', '--is-ancestor', head, 'HEAD'], cwd=ROOT,
                                         capture_output=True).returncode == 0


# A session's booking gate runs through `tools/gate_run.sh`, which asks the
# rows, the backstop and the driver's depth first, runs the gate in the gate
# tree and clears the disk after a green one (DECISIONS 135). The tranche of
# 2026-11-15 ran 34 booking gates bare, on the command the queue still gave.
GATE_RUN = 'ATTRITION_GATE_RUN'


def refuse_a_bare_booking_gate(lane, env):
    if lane or env.get(GATE_RUN) or not env.get('CLAUDE_CODE_SESSION_ID'):
        return
    raise ValueError("a session's booking gate runs through `zsh tools/gate_run.sh <sha> <log> [--scope <tip>]` "
                     '(the rows, the backstop, the gate tree, the disk step; docs/LOOP.md, "The chain"); '
                     "a worker's gate is `--lane`")


def kept_report_dir(item, root=None, now=None):
    """Item 5344, parked 5343b: 23 of a tranche's 36 lane-gate logs were gone
    a day later, in jobs' tmp dirs, and the per-test measurements
    (`isolated/*/measurements.jsonl`) with them; item 5343's measure could
    read them for one item. A lane gate that names its item and no
    `--report-dir` keeps its report under `gates/item-<N>/gate-<stamp>-<pid>/`
    and its own output beside it as `<that>.log`. A path, not yet made."""
    stamp = time.strftime('%Y%m%dT%H%M%S', time.localtime(now))
    return Path(root or GATE_LOGS) / f'item-{item}' / f'gate-{stamp}-{os.getpid()}'


class _TeeBuffer(io.BufferedIOBase):
    """A binary stream that writes to the stream it wraps and to a file."""

    def __init__(self, raw, sink):
        super().__init__()
        self._raw, self._sink = raw, sink

    def writable(self):
        return True

    def write(self, data):
        self._raw.write(data)
        self._sink.write(data)
        return len(data)

    def flush(self):
        self._raw.flush()
        self._sink.flush()


def keep_log(path):
    """Copy everything this process writes to stdout and stderr — its own
    lines and every step's, which `run_logged` writes through
    `sys.stdout.buffer` — to `path` as well. The caller's own redirect is
    unchanged."""
    path = Path(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    sink = open(path, 'ab', buffering=0)
    for name in ('stdout', 'stderr'):
        stream = getattr(sys, name)
        stream.flush()
        setattr(sys, name, io.TextIOWrapper(_TeeBuffer(stream.buffer, sink), encoding=stream.encoding,
                                            errors=stream.errors, line_buffering=True, write_through=True))
    print(f"Gate log: kept at {path} and its report beside it (item 5344, parked 5343b)", flush=True)
    return path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('install', type=Path, help='owned install directory; always exported as RON_INSTALL')
    parser.add_argument('--report-dir', type=Path, help='fresh output directory; defaults to '
                        'gates/item-<N>/gate-<stamp>-<pid>/ under the cache for a lane gate with --item '
                        '(its log beside it), else a retained temporary directory')
    parser.add_argument('--require-fixtures', action='store_true', help='fail if any observed fixture request was missing')
    parser.add_argument('--test-threads', type=int, choices=WIDTHS, default=2,
                        help='release width: 2-4 under 20 GiB in combined mode, 6/8 under 32 GiB; '
                             'isolated rondata tests each use one thread; default: 2')
    parser.add_argument('--library-slots', type=int, choices=(DEFAULT_LIBRARY_SLOTS, QUIET_LIBRARY_SLOTS),
                        help='isolated rondata CPU slots, fixed for the run (unsaid: 8, and up to 12 while the '
                             'host leaves seats idle, tools/resource_budget.py)')
    execution = parser.add_mutually_exclusive_group()
    execution.add_argument('--isolated', action='store_true', default=None,
                           help='isolate rondata tests (default for all gate modes)')
    execution.add_argument('--combined', action='store_false', dest='isolated',
                           help='reference combined runner; still shares host resource admission')
    parser.add_argument('--lane', action='store_true',
                        help="a worker's gate: the suite without the slow timed tests, plus --tests; "
                             "red only on the commander's lines goes on to guard and exits 0")
    parser.add_argument('--tests', nargs='+', metavar='FILTER',
                        help="with --lane, required: the word's own tests, kept however slow; "
                             'each must match a test that ran')
    parser.add_argument('--no-widen', action='store_true',
                        help="with --lane: leave the timed tests to the booking gate even on a branch that can "
                             "move a pin — the sweep and chapter kinds' (DECISIONS 83); the AI lane widens")
    parser.add_argument('--whole', action='store_true',
                        help="with --lane, in place of --tests: every test, the timed ones included, with "
                             "the lane's forgiveness and verdict — a lane whose item moves no test (Loop 3489)")
    parser.add_argument('--item', type=int, metavar='N',
                        help='with --lane: the item; the gate refuses a tree with no '
                             'docs/journal/*-item-N.md (parked 1699)')
    parser.add_argument('--scope', metavar='REF',
                        help='the booking gate\'s: the commit the last green gate ran on (`gate_run.sh … --scope '
                             'last` resolves it); the timed tests run only when a merge since it can move a pin')
    parser.add_argument('--tier', type=int, choices=(1, 2), default=2,
                        help='with --scope: tier 1 defers closed historical held-out score tests to tier 2 '
                             '(whole/drain/pass) while keeping core held-out, open batteries, and all '
                             'non-held-out tests; default: 2 (full timed suite on widen)')
    parser.add_argument('--shadow-from', type=Path, metavar='REPORT',
                        help='measure an ages-test reuse prediction during a required-fixture scoped gate')
    parser.add_argument('--base', default='worktree-replan-pdb', metavar='REF',
                        help='with --lane: the branch the lane was cut from; a branch that touches '
                             'sim code outside sweep/ or a rondata::diff row list since it runs every '
                             'timed test (Loop 2415); default: worktree-replan-pdb')
    args = parser.parse_args()
    held = None
    try:
        check_whole(lane=args.lane, tests=args.tests, whole=args.whole, no_widen=args.no_widen)
        check_combined(combined=args.isolated is False, lane=args.lane, scope=args.scope)
        refuse_a_bare_booking_gate(args.lane, os.environ)
        refuse_stale_agent_worktrees(stale_agent_worktrees_now(), lane=args.lane, merged=agent_tip_is_merged)
        # Neon's B3 (DECISIONS 193 §2): a bare scoped gate planned its skip
        # list from git and only then waited on the gate lock, so a merge
        # landed in the wait was planned without. The lock comes first; a
        # mock gate (`run_logged` patched) still never waits on it.
        if run_logged is _REAL_RUN:
            held = bare_gate_lock(lane=args.lane, env=os.environ)
            if held is not None:
                os.environ[GATE_RUN_LOCKED] = '1'
        report_dir = args.report_dir
        if report_dir is None and args.lane and args.item is not None:
            report_dir = kept_report_dir(args.item)
            keep_log(report_dir.with_suffix('.log'))
        gate(args.install, report_dir=report_dir, require_fixtures=args.require_fixtures,
             test_threads=args.test_threads, lane=args.lane, tests=args.tests, item=args.item,
             base=args.base, scope=args.scope, isolated=args.isolated, no_widen=args.no_widen,
             whole=args.whole, shadow_from=args.shadow_from, library_slots=args.library_slots,
             tier=args.tier)
    except ValueError as exc:
        parser.error(str(exc))
    except subprocess.CalledProcessError as failure:
        # The walk's own red is the gate's exit, and the last thing it says.
        said = getattr(failure, 'walk_red', None)
        if said is None:
            raise
        print(f'Gate red in the walk ahead of the tests, exit {failure.returncode}: {said}', flush=True)
        sys.exit(failure.returncode)
    except GateStopped as stopped:
        # As the signal would have ended it, which `gate_run.sh` writes as `gate exit`.
        signal.signal(stopped.signum, signal.SIG_DFL)
        os.kill(os.getpid(), stopped.signum)
    finally:
        if held is not None:
            free_slot(held)


if __name__ == '__main__':
    main()
