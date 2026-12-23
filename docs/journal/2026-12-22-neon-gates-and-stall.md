# Side lane 1222: tranche 1232 gate audit, five proof-preserving cuts, and stalled-game sampler (2026-12-22)

*Side lane (`neon/gate-1222` off `origin/worktree-replan-pdb` at `d04576e9b`, later merged cleanly with
`origin/worktree-replan-pdb` at `24bb934bb` in `74a6f9988`), Gemini 4 Neon. Charter:
`~/Library/Caches/attrition/handover/opener-neon-1222.md`. Documents updated: `docs/TEST_PERFORMANCE.md`,
`docs/ORACLE.md`. No edits under `crates/sim/`, `crates/client/src/main.rs`, `tools/explore/tracer.c`,
`docs/QUEUE.md`, `docs/JOURNAL.md`, `docs/TRACKS.md`, `docs/DECISIONS.md`, or `CLAUDE.md`, and zero changes to what
any gate proves.*

## Summary of work

1. **Part 1 — Where a landing's minutes went (tranche 1232 read-only audit):**
   - Audited `~/Library/Caches/attrition/gates/tranche-1232-landings.txt`, `tranche-1232-gates.txt`, all 12
     `gate-book-*.log` files (219.2 min wall: 7 tier-1 at 22.0 min mean, 5 scoped at 13.0 min mean), all 27 lane gate
     logs under `gates/item-{5495..5522}/` (251.5 min wall), and 12,647 leases in
     `~/Library/Caches/attrition/resources-v3/ledger.jsonl`.
   - **Booking-gate admission wait:** 4,449.1 s summed (1,837 s sequential critical path + 1,930 s parallel `rondata`
     workers + drain retries); **lane-gate admission wait:** 5,852.6 s summed.
   - **Four critical-path bottlenecks found:** (a) `bin:app` (3.8 s run, 379–509 MiB peak; 21.8 min wait across 30 runs)
     and `doctests` (1.9 s run, 18–356 MiB peak; 9.2 min wait across 35 runs, longest 188.3 s) fell through to 8 CPU /
     32 GiB; (b) `bin:client` sat on the critical path of 17/22 lane gates and 5/5 scoped booking gates (93.4 min across
     29 runs, 200.6 s mean on booking gates); (c) `offline_tests.py --jobs 6` (72.6 min across 37 gates) serialized on
     unsharded `test_release_gate` (190 tests) and `OfflineEvidence` did not stub `gate.host_load`, hitting live 115–601 s
     `wait_for_quiet` sleeps whenever load exceeded 16 cores; (d) `guard.sh --built` (71.6 min across 39 gates) ran
     `sim --lib` debug at `--test-threads=2` inside an 8-slot lease and re-ran `pins`/`fmt`/5 Python suites already
     checked by the same gate; (e) 3,265 of 11,257 `rondata-isolated` leases reserved `UNKNOWN_MIB` (8,192 MiB) because
     192 solo tests in `gate-pass-1232` (+1 added in `gate-5532`) were absent from `2026-10-16-isolated-profile.json`.
   - **Duplication measured (documented for Ramon / `steer`, not changed):** 54 extra `guard.sh --pregate` runs
     (143.4 min, 23 blocks = 94.2 min immediately before lane gates); 79.1 % (9,382 / 11,867) of lane-gate `rondata`
     executions and 100 % of `offline`/`guard`/`beside` re-ran in booking gates; 358 worker `check.sh test` calls
     waited 191.8 min for 212.4 min of work at 8 slots / 32 GiB.

2. **Five proof-preserving cuts landed (zero assertions dropped or weakened):**
   - **Cut 1 (`49f241670`) — Bounded `app` and `doctests` budgets (`tools/isolated_tests.py`):** `app` reserves
     `(min(test_threads, 2), 1024, 4096)` and `doctest_budget()` reserves `(min(test_threads, 2), 1024, 8192)` with
     matching `--test-threads`.
   - **Cut 2 (`ebb835ba6`) — Sharded `offline_tests.py` and isolated `OfflineEvidence` (`tools/offline_tests.py`,
     `tools/release_gate.py`):** round-robin shards `test_release_gate` (4 shards) and `test_isolated_tests` (2 shards)
     on wide runs (`--jobs > 2`, non-`--light`), checks shard completeness and rejects duplicate test IDs in
     `_check_offline_result`, moves `test_handover` to the head of `SUITES`, and patches `gate.host_load` in
     `OfflineEvidence.setUp`. Paired `--jobs 6` (4 CPU / 1 GiB lease): **80.83 s** wall (load `4.9 -> 6.0`, max worker
     80.7 s, 58.8 % efficiency, 1,678 tests, 6 skipped) → **57.93 s** wall at 3× heavier load (`18.6 -> 14.7`, max
     worker 30.2 s, 94.1 % efficiency, 1,681 tests, 6 skipped, 0 missing in differential ID comparison).
   - **Cut 3 (`665afa39b`) — `guard.sh --built` threads and in-gate dedup (`tools/guard.sh`, `tools/release_gate.py`):**
     exports `RON_GUARD_PRIOR_STEPS_DONE=1` on `guard` only when `pins`, `offline`, and `fmt` all ran in `reached`
     (skipping their ~11 s re-run inside the gate while preserving standalone `guard.sh` / `guard.sh --built`), and
     defaults `sim --lib` debug under `--built` to `${RON_GUARD_SIM_THREADS:-${RON_BUDGET_CPU:-2}}`. Same binary (8 CPU
     / 8 GiB lease, load `13.6 -> 11.6`, 0.0 s wait): **71.70 s** (`--test-threads=2`, 2,525 G ins, 2,691 MiB peak) →
     **62.07 s** (`--test-threads=8`, 2,527 G ins, 2,579 MiB peak; ~20.6 s/gate combined with dedup).
   - **Cut 4 (`a0f86daa2`) — `bin:client` test memoisation (`crates/rondata`, `crates/client`):** exposed `rondata`'s
     test-only `load::memo` (and `lobby::Roster::read` memo with canonical-path matching) behind dev-only feature
     `test-load-memo` enabled solely under `crates/client`'s `[dev-dependencies]`; derived `Clone` on `FreeRunner` and
     `roads::Pieces`; split `World::open_game` into `Arc`-shared `InstallArt`, `TilesetArt` (decoding each tree `.BH3`
     once instead of 3×, bypassed under `tint::UNTINTED`), and initial `FreeRunner` (memoised under `#[cfg(test)]` on
     the canonical install); memoised `input::tests`' `lobby()`, `run1164_walk()`, `recorded_walk()`, `install_roster()`,
     and `read_recgame()`. Honours `RON_LOAD_MEMO=off` and skips synthetic installs. Measured on `bin:client`
     (`--test-threads=4`, 4 CPU / 6,144 MiB lease):
     - Before (`5a89dba64`, load `14.23 -> 23.23`, wait 0.01 s): 599 passed, 1 ignored; **176.45 s** real, **764.5 CPU s**
       (645.2 u + 119.3 s), **14,060 G** instructions retired, 2,650 MiB sampled peak RSS.
     - After (`a0f86daa2`, load `15.77 -> 13.51`, wait 9.61 s): 601 passed, 1 ignored; **62.47 s** real (**−113.98 s,
       2.82×**), **270.5 CPU s** (256.8 u + 13.7 s, **−494.0 CPU s**), **5,594 G** instructions retired (**−60.2 %**),
       3,001 MiB sampled peak RSS.
   - **Cut 5 (`54b11e197`) — Isolated profile refresh (`docs/audit/2026-10-16-isolated-profile.json`):** added all 193
     unprofiled solo tests (`1,116 → 1,309`) from `gate-pass-1232` (`d04576e9b`) through `gate-5534` (`7e927b6a7`)
     `isolated/rondata/measurements.jsonl` (max measured RSS and elapsed time, 256 MiB floor where peak < 256 MiB).
     Summed reservation across these 193 tests drops from **1,581,056 MiB** to **51,584 MiB** (**30.7×** reduction) with
     zero process-grouping or assertion changes.

3. **Part 2 — Automated stall sampler (`5a89dba64`, DECISIONS 209 §1; `docs/ORACLE.md`):**
   - In `tools/explore/unattended_capture.py`, added `sample_stalled_game()` invoked before `os.killpg` whenever a
     launch hits `stalled before frame 0` (both first stall `stall-1` before relaunch and second stall `stall-2` before
     give-up): runs `/usr/bin/sample <pid> 5 -file <out>/<tag>-sample.txt`, `/usr/sbin/lsof -p <pid>` to
     `<tag>-lsof.txt`, and `/bin/ls -la <recorded_games>` with a 5 s timeout to `<tag>-recorded-games.txt`.
   - Records paths, exit codes, and `timed_out` flags in `receipt['relaunches'][-1]['stall_probe']` and
     `receipt['stall_probe_at_give_up']`; appends a Documents-consent clause to the give-up error if the folder listing
     times out; probe errors are captured without altering stall verdicts, relaunch, or restore behavior. No game launch
     performed; `tracer.c` untouched.

## Tests seen red

- **Cut 1 (`49f241670`):** `test_isolated_tests.TargetBudgets.test_target_budgets_preserve_requested_cpu_width` seen red
  before the edit (`(8, 32768, None) != (2, 1024, 4096)`); full `test_isolated_tests` (69/69) green after.
- **Cut 2 (`ebb835ba6`):** `test_offline_tests.Sharding.test_sharded_suites_partition_every_test_case_without_gaps_or_duplicates`
  and `test_worker_batches_emit_every_shard_for_wide_runs_and_none_for_narrow_or_light` seen red before the edit; full
  1,681-test offline suite green after.
- **Part 2 (`5a89dba64`):** three new fake-stall tests in `tools/explore/test_unattended_capture.py` (relaunch probe,
  give-up probe + Documents-consent timeout note, and probe error resilience) seen red before `sample_stalled_game()`
  existed; `test_unattended_capture` + `test_wall_clock` (73/73) green after.
- **Cut 3 (`665afa39b`):** two new tests in `tools/explore/test_guard_reflex.py` (`TheGuardStep`) seen red before the
  edit; `test_guard_reflex` + `test_release_gate.TheGuardStepOnALane` (23/23) green after.
- **Cut 4 (`a0f86daa2`):** `tint::tests::the_grass_s_hue_on_three_photographs` failed red when `TilesetArt` memoisation
  did not bypass `tint::UNTINTED`, directly proving the guard is live; differential tests
  `memoized_world_open_equals_fresh_open` and `memoized_input_fixtures_equal_fresh_reads` verified green both with
  memoisation enabled and under `RON_LOAD_MEMO=off`.
- **Cut 5 (`54b11e197`):** `tools/explore/test_isolated_tests.py` (69/69 ok, 38.5 s) verified profile/groups consistency
  after adding all 193 solo tests.

## Proof-changing options left for Ramon / `steer`

Not landed (documented in `~/Library/Caches/attrition/handover/neon-for-steer-1222.md`):

- **Tier-1 `game_end` scope** (775–843 CPU s / ~105 s wall per tier-1 booking gate replaying all 166 closed games,
  including closed tier-2 batteries).
- **Lane-gate reuse of same-commit `pregate` receipts** (23 pregate blocks = 94.2 min immediately before lane gates in
  tranche 1232).
- **`check.sh test` focused reservation tier** (358 worker/mutation calls waited 191.8 min for 212.4 min of work at
  8 slots / 32 GiB).

## The gate

Lane gate on `86f84b630` (merged with `origin/worktree-replan-pdb` at `24bb934bb`, `zsh tools/gate_run.sh HEAD ~/Library/Caches/attrition/gates/gate-neon-1222b.log --lane --tests load:: lobby:: free::tests:: --test-threads 4`), **`gate exit 0`**:

- `Lane verdict: green, nothing red`
- `Gate minutes: pins 0.0, offline 1.0, clippy 3.4, fmt 0.1, survey 0.2, guard 3.4, release 21.8, clock 0.9`
- `Gate steps: 8 of 8 ran (pins, offline, clippy, fmt, survey, guard, release, clock)`
- `Admission wait: 922.2 s over 848 leases, longest 181.5 s`
- `Host load: 11.1 at start, 24.3 at end, on 16 cores`
- `Host creations: 232,569 over 1,848 s, 126/s (113,272 processes); counter 14,593,910 of 2,147,483,648 (0.7 %)`
- `Fixture audit: 311990 requests, 0 missing fixtures`
- `Test summary: rondata ok 3386 passed; sim ok 3261 passed; camera_sweep ok 1 passed; camera_packet ok 1 passed; render ok 69 passed; fixed ok 13 passed; sweep_a_f ok 293 passed; sweep_g_o ok 388 passed; sweep_p_t ok 254 passed; sweep_u_z ok 414 passed; app ok 2 passed; clock ok 5 passed; rondata ok 0 passed; client ok 615 passed; doc-tests fixed ok 0 passed; doc-tests render ok 0 passed; doc-tests rondata ok 3 passed; doc-tests sim ok 0 passed` (`8,705/8,705` passed; `rondata` widened to the full 3,386-test library because `tools/release_gate.py` and `crates/rondata` changed)
- `Clock: red beside load (exit 101) — left to the booking gate, which measures it alone; a lane never drains the host (the pass of 2026-11-23)` (host load `27.57` / `24.32` on 16 cores from concurrent loop lanes)
- `Base moved: 46 commit(s) on worktree-replan-pdb since this branch left it (c0324b85e..1fefe4bb3); no path both sides touched`
- **All five cuts verified live in `gate-neon-1222b.log` (`/var/folders/.../attrition-gate-yysq3i2v`):**
  - `offline`: `1,687` ran in `59.53 s` with 6 workers (`6` skipped, `0.005 s` wait).
  - `guard`: `sim --lib` debug `3,217` passed in `63.02 s` on 8 slots (prior `pins`/`offline`/`fmt` steps skipped).
  - `bin:app`: `2` passed in `2.87 s` (`0.004 s` wait, `2` CPU / `1,024 MiB`, `429 MiB` sampled peak).
  - `bin:client`: `615` passed in `119.04 s` (`2.11 s` wait, `4` CPU / `6,144 MiB`, `2,004 MiB` sampled peak) under load `11.1 -> 24.3` beside `rondata`'s 3,386 tests.
  - `rondata` isolated: **`0` of `3,386`** tests fell back to `8,192 MiB` (`UNKNOWN_MIB`).
