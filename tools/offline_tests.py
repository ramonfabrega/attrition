#!/usr/bin/env python3
"""Run the reviewed offline acquisition and gate tests without an install.

Use explicit module names: new experimental tests are not discovered implicitly.
The cleanup suite mocks live-session operations and uses authored temporary
profiles; its launch-argument test runs a temporary zsh helper and /usr/bin/true.
The gate suite substitutes its child runner, so it does not recurse into a gate.
The memcap suite uses fake RSS samples and small disposable child processes.
"""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import time
import unittest

SUITES = (
    'test_handover',  # 20.8 s quiet / 35.6 s loaded; first light batch so it never trails at the end
    'test_autostart_receipt',
    'test_replay_capture',
    'test_compare_unattended',
    'test_live_session',
    'test_rngcmp',
    'test_unattended_capture',
    'test_lane_lock',
    'test_capture_lanes',
    'test_census_layers',
    'test_viadriver',
    'test_waitwin',
    'test_startcapture',
    'test_brief',
    'test_gates',
    'test_lane_gates',  # item 5343, the gate lane: a lane's gates paired from its transcript
    'test_trace_report',
    'test_trace_records',
    'test_recomp_snapshot',
    'test_gamelog_checks',
    'test_tracer_stamp',
    'test_census',
    'test_queueledger',
    'test_release_gate',
    'test_steps_beside',  # item 5788: the steps beside a gate's release step, on real processes
    'test_refill',  # the sixty-second pass, Loop 3769
    'test_ctx',  # the pass of 2026-11-14, second: a lane reads its own context
    'test_census_marks',  # the forty-seventh pass, Loop 3405
    'test_census_cites',  # the forty-eighth pass, Loop 3415
    'test_census_territory',  # item 4039: the territory's kinds and marks
    'test_samegame',  # the forty-ninth pass, Loop 3435
    'test_poolshot',  # the fiftieth pass, Loop 3469/3451
    'test_retire',  # the fifty-first pass, Loop 3486 (tools/, the script's own directory)
    'test_killguard',  # the forty-seventh pass, Loop 3392/3394
    'test_reap_agents',
    'test_memcap',
    'test_guard_reflex',  # the pass of 2026-12-06, second: the reflex runs every test that reads the queue
    'test_corpus_pins',  # the pass of 2026-12-07: a lane gate runs every test that counts the shared corpus
    'test_driver_watch',  # the same pass, DECISIONS 178 §9: a driver row stopped on an API error is spawned fresh
    'test_hang_report',  # the pass of 2026-12-25, evening: a step's timeout names what was running
    'test_wait_on',  # the same pass, DECISIONS 216 §12: a wait on a pid or a line, under a ceiling
    'test_table_doors',  # item 5597: the tests that read a kept table past the fixture door

    'test_book',  # the pass of 2026-11-26, DECISIONS 159: a booking touches one item
    'test_isolated_tests',
    'test_runtime_policy',
    'test_lab_demo',
    'test_branch_experiment',
    'test_captures_union',
    'test_seams',
    'test_standing',
    'test_tranche',
    'test_lanewait',
    'test_waitrun',
    'test_mutate',
    'test_repin',
    'test_cant_reach_pins',  # the steering pass of 2026-11-15: --write keeps the table's comments
    'test_sweep_gen',
    'test_unitaddr',
    'test_unitat',
    'test_filerun',
    'test_split',
    'test_runwiring',
    'test_births',
    'test_recomp_flags',
    'test_hooks_stubs',
    'test_hover_hook',  # item 3494
    'test_issue_queue',  # item 3504
    'test_hold_hook',  # item 3502
    'test_suite_timings',
    'test_suite_groups',  # item 4216: the release suite's groups and the audit's comparison
    'test_buildat',
    'test_emu_receipts',
    'test_emu_env',
    'test_offline_tests',
    'test_archive_census',
    'test_rubric',  # the forty-eighth pass's scorecard
    'test_rubric_states',  # item 5034: a dump in pieces scans as the whole one
    'test_dumpfile',  # item 5097: tools/gamelog opens a dump through dumpfile
    'test_frame_cut',  # item 3977
    'test_nations_census',  # Loop 3972: the census's --check
    'test_paths',  # item 4008: the cited source paths, checked and moved
    'test_reads',  # item 5770: what a test binary reads, and a read outside its list
    'test_walks',  # item 5769: the walk ahead of a gate's tests
    'test_shape',  # item 4008: the structure track's six counts
    'test_disk_inventory',  # DECISIONS 173 §3: the classes, a twin counted once, the budget's rows
    'test_archive_dedup',  # DECISIONS 173 §2: a second copy becomes a link after a byte compare
    'test_pass_takes',  # DECISIONS 175 §3: the pass's takes launch nothing while a person is at the machine
    'test_disk',  # the steering pass of 2026-11-12: the gate's disk steps
    'test_repin_packets',  # the pass of 2026-11-19: the packets' PINNED from a print walk
    'test_archive_compress',  # the pass of 2026-11-23, third: one tree at a time, and the scan (DECISIONS 156 §6)
    'test_repin_held',  # the pass of 2026-11-27: a held-out row's moved score from the score test's print (DECISIONS 160 §3)
    'test_ledger',  # the pass of 2026-11-29, second: the readings' ledger on a row lane's desk (DECISIONS 165 §3)
    'test_prune_origin',  # 2026-11-30: only a merged branch no worktree holds is deleted on origin
    'test_adler_solve',  # the pass of 2026-12-01, third: the caution under a one-byte fit on a short line (DECISIONS 170 §2)
    'test_adler_take',  # item 5156: live and frozen takes, stale words
    'test_seam_table',  # the pass of 2026-12-07, second: a battery whose walk wrote no file is named (DECISIONS 179 §7)
    'test_freeze_booked',  # DECISIONS 186 §2: a booking gate's own takes go cold at its exit
    'test_trace_sums',  # item 5033: a trace log's sums file and the lister of what each test takes from a log (DECISIONS 173 §5)
    'test_ranges_slice',  # item 5036: a ranges record sliced to what its tests read, frozen and thawed (DECISIONS 173 §5)
    'test_takes_agree',  # the pass of 2026-12-11: the original's own takes of one game file compared (DECISIONS 183 §2)
    'test_against_original',  # item 5502: a person's kept game read against the original (CLIENT_INPUT §114.5)
    'test_archive_reap',  # DECISIONS 187 §2: a dead ranges record is deleted on a whole gate's proof, on nobody's word
    'test_runs_section',  # the pass of 2026-12-17, third: a take's ledger section from its receipt, every run one call (DECISIONS 192 §4)
    'test_pin_found',  # the pass of 2026-12-18, second: a declared battery's rows pinned as found from the score test's print (DECISIONS 198 §4)
    'test_survey',  # the night survey of 2026-12-18: a wide sample planned, scored and clustered outside the gate
    'test_wall_clock',  # the pass of 2026-12-20: no offline test's verdict rides on how fast the host is
    'test_fanout_budget',  # the pass of 2026-12-21: the emulator's fan-outs take their width from the host budget
    'test_host_creations',  # the host outage of 2026-12-21: every gate's receipt carries the creation rate
    'test_drag_form_pins',  # item 5489: a changed form in `drag_form.py`'s run exits 1, and its pins are §82.2's table
    'test_leaf_moves',  # the pass of 2026-12-23, second: a parted record's moves, a side
    'test_attack',  # item 5796: mutants put to the old tests and the readers, and the one the old side alone catches is printed
)

# The lab's suites (`docs/DECISIONS.md` entry 38: merged whole, its ledger
# not scanned) and the probes that need an install or a bottle: listed by
# name so that a new `test_*.py` under tools/explore is either run by the
# gate or named here with its reason — three of the last two passes' own
# suites (sweep_gen, runwiring, births) ran in no gate for a day (parked
# 1872, the thirtieth pass).
NOT_RUN = {
    'test_allocation_selection': 'the lab', 'test_autostart_abi': 'the lab',
    'test_bounded_call': 'the lab', 'test_capsule': 'the lab', 'test_congestion_probe': 'the lab',
    'test_coord_table_probe': 'the lab', 'test_frame_snapshot': 'needs a bottle',
    'test_frame_snapshot_stub': 'the lab', 'test_frame_state': 'the lab', 'test_hook_stub': 'the lab',
    'test_jev_evidence_lab': 'the lab', 'test_lobby_focus': 'needs a window',
    'test_memory_inventory': 'the lab', 'test_memory_payload': 'the lab', 'test_order_capsule': 'the lab',
    'test_path_capsule': 'the lab', 'test_path_counterexample': 'the lab',
    'test_register_image_stub': 'the lab', 'test_restore_context': 'the lab',
    'test_restore_prefix': 'the lab', 'test_resume_frontier': 'the lab', 'test_search_census': 'the lab',
    'test_search_graph': 'the lab', 'test_startup_abi': 'the lab', 'test_startup_evidence': 'the lab',
    'test_thread_context_probe': 'the lab', 'test_typed_coverage_report': 'the lab',
    'test_typed_guy_bridge': 'the lab', 'test_typed_height_precision': 'the lab',
    'test_typed_leader_bridge': 'the lab', 'test_typed_leader_inventory': 'the lab',
    'test_typed_leader_projection': 'the lab', 'test_typed_logger_compare': 'the lab',
    'test_typed_logger_inventory': 'the lab', 'test_typed_oracle_compare': 'the lab',
    'test_typed_pin_coverage': 'the lab', 'test_typed_state': 'the lab', 'test_typed_world_bridge': 'the lab',
    'test_wow64_fault': 'the lab',
}

# These suites spend most of their time waiting for disposable child
# processes. Together they occupied about half of the single-worker run.
PROCESS_SUITES = {'test_isolated_tests', 'test_memcap', 'test_mutate', 'test_waitrun'}

# Suites with multi-second subprocess/timer tests dispatched solo first under
# `--jobs > 2` so no worker accumulates a long serial tail.
HEAVY_SUITES = PROCESS_SUITES | {
    'test_viadriver', 'test_waitwin', 'test_unattended_capture',
    'test_release_gate', 'test_disk', 'test_census', 'test_pass_takes',
    'test_lane_lock', 'test_sweep_gen', 'test_driver_watch',
    'test_hang_report',  # three fakes stopped at a two-second timeout, and a sample
    'test_steps_beside',  # whole gates of stand-in steps, nine seconds
    'test_wait_on',  # real sleeps waited out, sixteen seconds
    'test_table_doors',  # item 5597: the tests that read a kept table past the fixture door

    'test_book',  # 21 s alone (2026-12-21); no other light suite is over 5
}

# Heavy suites whose single-worker tail dominated `offline_tests.py --jobs 6`
# across tranche 1232 (2026-12-22): test_release_gate took 65–167 s solo while
# 5 other workers sat idle after 33–49 s, and test_isolated_tests took 33–39 s.
# Sharded round-robin by canonical test id across wide (`--jobs > 2`) runs.
# `test_book`, 137 tests in one run of 170 s, started once a shard had ended and was the
# step's last 2.8 minutes on 2026-12-30 (item 5783).
SHARDED_SUITES = {
    'test_book': 4,
    'test_release_gate': 4,
    'test_isolated_tests': 3,
    'test_disk': 2,
}


def suite_name(entry):
    """Module name of a batch entry (`mod` or `mod#k/n`)."""
    return entry.split('#', 1)[0]


def parse_shard(entry):
    """Parse `mod#k/n` into `(mod, k, n)`, or `(entry, None, None)` if unsharded."""
    if '#' not in entry:
        return entry, None, None
    mod, spec = entry.split('#', 1)
    idx_s, sep, total_s = spec.partition('/')
    if not mod or not sep or not idx_s.isdigit() or not total_s.isdigit():
        raise ValueError(f'invalid shard spec: {entry}')
    idx, total = int(idx_s), int(total_s)
    if total < 2 or not (1 <= idx <= total):
        raise ValueError(f'shard index out of range: {entry}')
    return mod, idx, total


def iter_cases(suite):
    """Yield leaf unittest.TestCase instances in discovery order."""
    for item in suite:
        if isinstance(item, unittest.TestSuite):
            yield from iter_cases(item)
        else:
            yield item


class SuiteLoader(unittest.TestLoader):
    """Record each nonempty selection during unittest's normal load."""

    def __init__(self):
        super().__init__()
        self.loaded = []

    def loadTestsFromName(self, name, module=None):
        if module is None and '#' in name:
            mod, idx, total = parse_shard(name)
            full = super().loadTestsFromName(mod, module=None)
            cases = sorted(iter_cases(full), key=lambda c: c.id())
            if len(cases) < total:
                print(f'Offline shard {name} has only {len(cases)} tests', file=sys.stderr)
                return unittest.TestSuite()
            selected = [case for i, case in enumerate(cases) if i % total == idx - 1]
            suite = unittest.TestSuite(selected)
        else:
            suite = super().loadTestsFromName(name, module)
        if suite.countTestCases():
            self.loaded.append(name)
        else:
            print(f'Offline suite {name} selected no tests', file=sys.stderr)
        return suite


def run_modules(names):
    if not names:
        # With no explicit names unittest would discover arbitrary modules.
        print('Offline tests require a nonempty suite list', file=sys.stderr)
        return dict(suites=[], ran=0, skipped=0, success=False)
    sys.path.insert(0, str(Path(__file__).resolve().parent / 'explore'))
    sys.path.insert(0, str(Path(__file__).resolve().parent / 'viewer'))
    loader = SuiteLoader()
    timing = ['--durations', '10'] if hasattr(unittest.TestResult, 'addDuration') else []
    result = unittest.main(module=None, argv=[sys.argv[0], *timing, *names],
                           testLoader=loader, verbosity=2, exit=False).result
    success = result.wasSuccessful() and result.testsRun > 0 and loader.loaded == list(names)
    return dict(suites=loader.loaded, ran=result.testsRun, skipped=len(result.skipped), success=success)


def worker_counts(path, names):
    """An exit of zero does not establish that a worker ran its assigned suites."""
    try:
        counts = json.loads(path.read_text())
        if not isinstance(counts, dict) or counts.get('suites') != names:
            raise ValueError('expected the assigned suite list')
        if counts.get('success') is not True:
            raise ValueError('worker did not report success')
        if type(counts.get('ran')) is not int or counts['ran'] <= 0:
            raise ValueError('expected a positive test count')
        if type(counts.get('skipped')) is not int or counts['skipped'] < 0:
            raise ValueError('expected a nonnegative skip count')
        return counts
    except (OSError, ValueError) as error:
        print(f"Invalid offline worker summary for {', '.join(names)} ({path.name}): {error}", file=sys.stderr)
        return None


def worker_batches(jobs, light_only=False):
    """Dispatch order is also the order of the combined log. `light_only` leaves
    the `HEAVY_SUITES` out: `tools/pregate.py`'s half of the gate's list."""
    process = [name for name in SUITES if name in PROCESS_SUITES]
    other = [name for name in SUITES if name not in PROCESS_SUITES]
    if jobs == 2:
        batches = [b for b in (other, process) if b]
    else:
        heavy = [name for name in SUITES if name in HEAVY_SUITES]
        light = [name for name in SUITES if name not in HEAVY_SUITES]
        if light_only:
            batches = []
        else:
            sharded = [
                [f'{name}#{k}/{SHARDED_SUITES[name]}']
                for name in heavy if name in SHARDED_SUITES
                for k in range(1, SHARDED_SUITES[name] + 1)
            ]
            solo = [[name] for name in heavy if name not in SHARDED_SUITES]
            batches = sharded + solo
        for i in range(0, len(light), 4):
            batches.append(light[i:i + 4])
    return batches


def run_workers(jobs, light_only=False):
    from concurrent.futures import ThreadPoolExecutor
    start = time.monotonic()
    batches = worker_batches(jobs, light_only)
    if len(batches) <= 1:
        return int(not run_modules(batches[0] if batches else ())['success'])
    if jobs == 2:
        fg, bg = batches[0], batches[1:]
        with tempfile.TemporaryDirectory() as directory:
            summary = Path(directory) / 'worker.json'
            with tempfile.TemporaryFile(mode='w+', encoding='utf-8', errors='replace') as log:
                with subprocess.Popen(
                    [sys.executable, __file__, '--worker-summary', str(summary), *bg[0]],
                    stdout=log, stderr=subprocess.STDOUT,
                ) as worker:
                    try:
                        res = run_modules(fg)
                        code = worker.wait()
                    finally:
                        if worker.poll() is None:
                            worker.terminate()
                        worker.wait()
                        log.seek(0)
                        shutil.copyfileobj(log, sys.stderr)
            if code:
                return code
            counts = worker_counts(summary, bg[0])
            if counts is None or not res['success']:
                return 1
            print(f"Offline tests: {res['ran'] + counts['ran']} ran in {time.monotonic() - start:.2f}s "
                  f"with two workers, {res['skipped'] + counts['skipped']} skipped", flush=True)
            return 0
    with tempfile.TemporaryDirectory() as directory:
        # `RON_OFFLINE_LOGS`, a directory: the workers' logs stand there, so a
        # caller whose timeout kills this run can read what had not finished.
        # A suite that runs this runner again is not told, or its workers'
        # logs would be written over these.
        logs = Path(os.environ.get('RON_OFFLINE_LOGS') or directory)
        env = {k: v for k, v in os.environ.items() if k != 'RON_OFFLINE_LOGS'}

        def run_batch(item):
            idx, names = item
            summary = Path(directory) / f'worker-{idx}.json'
            log = logs / f'worker-{idx}.log'
            with log.open('w', encoding='utf-8', errors='replace') as out:
                proc = subprocess.run(
                    [sys.executable, __file__, '--worker-summary', str(summary), *names],
                    stdout=out, stderr=subprocess.STDOUT, env=env)
            return proc.returncode, summary, log

        with ThreadPoolExecutor(max_workers=jobs) as pool:
            results = list(pool.map(run_batch, enumerate(batches)))
        failed = False
        total_ran = 0
        total_skipped = 0
        for names, (code, summary, log) in zip(batches, results, strict=True):
            sys.stderr.write(log.read_text(encoding='utf-8', errors='replace'))
            if code:
                print(f"Offline worker for {', '.join(names)} exited {code}", file=sys.stderr)
                failed = True
                continue
            counts = worker_counts(summary, names)
            if counts is None:
                failed = True
            else:
                total_ran += counts['ran']
                total_skipped += counts['skipped']
        if failed:
            return 1
        print(f"Offline tests: {total_ran} ran in {time.monotonic() - start:.2f}s "
              f"with {jobs} workers, {total_skipped} skipped", flush=True)
        return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--jobs', type=int, choices=range(1, 9), default=1)
    parser.add_argument('--light', action='store_true',
                        help='leave out HEAVY_SUITES, the ones over a few seconds; wants --jobs 3 or more')
    parser.add_argument('--process-worker', type=Path, help=argparse.SUPPRESS)
    parser.add_argument('--worker-summary', type=Path, help=argparse.SUPPRESS)
    parser.add_argument('suites', nargs='*', help=argparse.SUPPRESS)
    args = parser.parse_args()
    if args.process_worker or args.worker_summary:
        names = [name for name in SUITES if name in PROCESS_SUITES] if args.process_worker else args.suites
        result = run_modules(names)
        with (args.process_worker or args.worker_summary).open('x') as summary:
            json.dump(result, summary)
        return int(not result['success'])
    if args.light and args.jobs < 3:
        parser.error('--light wants --jobs 3 or more')
    if args.jobs > 1:
        return run_workers(args.jobs, args.light)
    return int(not run_modules(SUITES)['success'])


if __name__ == '__main__':
    sys.exit(main())
