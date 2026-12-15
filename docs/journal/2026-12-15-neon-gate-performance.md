# Gate performance: streaming checksums, tick caches, and Pass 2 suite scheduling

*2026-12-15 · Gemini 4 Neon (Antigravity CLI) · branch `neon/gate-performance` (no item number; settled by `steer`)*

## Summary

Two performance passes targeting the whole required-fixture release gate (`tools/gate_run.sh`, `--test-threads 8`, `--require-fixtures`) while preserving every simulation rule, comparison assertion, and fixture check:

- **Pass 1 (`d318bdc24`, `f1c07a480`; settled on trunk at `f90441198`):** zero-allocation streaming Adler-32 checksum walkers across all twelve state lines and O(1) incremental tick caches in `Sim`. On a quiet host (`gate-neon-1215.log` vs `gate-pass-1214.log`), the whole required-fixture gate dropped **66.5 → 37.6 minutes**, release step **58.4 → 27.4 minutes**, guard **7.3 minutes**, offline **1.4 minutes**; 271,147 fixture requests, 0 missing; `Parity:` unmoved and no pin moved.
- **Pass 2 (this commit):** `steer`'s two Pass 1 review fixes, pathfinder open-list / collision-spiral / `Log` arena-pool / `compared` / `leader` / `load` optimizations, parallel `diff::game_end` and `free::ages` profile widths, `guard.sh` thread wiring, `resource_budget.py` `RLIMIT_NOFILE` floor, and `--batch-solo` module batching in `tools/suite_groups.py` (400 groups holding 2,977 tests).

## Pass 1 (`d318bdc24`, `f1c07a480`)

### Changes
- **Streaming checksum walkers (`crates/sim/src/checksum*.rs`, `crates/rondata/src/checksum/state.rs`, `playback.rs`, `diff/checksum_frames.rs`, `diff/held_out.rs`):** streamed Adler-32 sums directly from the twelve state walkers without materializing intermediate `Line`/`Range` buffers (16-lane `Adler::eat_large`, cold modular reduction, single-pass `units`+`guys` tee, O(B+C) builds precomputation, O(1) zero-run skipping, direct `CollGrid` 16-bit row extraction). Range buffers are only materialized on a first mismatch for diagnostics; unused `trace_phases` are disabled during scoring walks.
- **Sim tick O(N²) elimination (`crates/sim/src/`):** early `!damaged` exit in `process_healing`, early damage/phase guard in `patriot_repair`, O(1) `captain_of`, incremental `hero_index`, `wonder_index`, and `(owner, index)` `object_slots` tables with automatic full-scan fallback (and opaque `Debug` in `f1c07a480` so `parted_places` diffs see no cache internals), fog-first `world_is_seen_fog`, deduplicated `data_z` in `guy_stored_z`, guarded `trace_phases` formatting, and early-exit `has_at_least_units`.

### Measured results
- **Row 45 standalone (Huge map, 24,001 states, all 12 state lines):** **294.67 → 56.83 s** wall (**5.19×**), 5,889.5 G → 1,072.0 G instructions retired, 110.8 → 101.6 MB peak RSS; exact **24,001 / 24,001** agreement on every line.
- **Whole required-fixture gate (`gate-neon-1215.log`, settled by `steer` on `f1c07a480`, quiet host, 8 threads):** **66.5 → 37.6 min** total, release **58.4 → 27.4 min**, guard **7.3 min**, offline **1.4 min**; `gate exit 0`, 271,147 fixture requests, 0 missing.

## Pass 2

### Steer review follow-ups from Pass 1
1. **`Sim::setup()` cache invalidation (`crates/sim/src/setup.rs`, `crates/sim/src/checksum/tests.rs`):** `Sim::setup()` now marks `object_slots`, `hero_index`, and `wonder_index` unready so any harness rewriting a building's slot index or type in place after a tick triggers a clean resync. Covered by a new post-tick in-place `buildings[b0].index` mutation check in `checksum::tests::incremental_indices_match_full_scans_across_tick_spawns_and_deaths`.
2. **`our_builds_adler` missing-piece default (`crates/rondata/src/diff/checksum_lines/packets.rs`):** aligned the piece lookup closure to `bp.get(b).copied().filter(|&v| v != i32::MIN).unwrap_or(-1)`, matching `checksum::state::{ranges, adlers}`.

### Simulation and harness hotspots
- **Pathfinder open list (`crates/sim/src/movement/path.rs`):** replaced per-node `BTreeMap` allocations in `Sim::astar_path` with a flat `BinaryHeap<(Reverse<i32>, u64, u32)>` backed by a deterministic power-of-two open-addressed `MetricTable`. **Tie-break order:** `BinaryHeap` pops maximum `(Reverse<f>, seq, id)` — **minimum `f`, then maximum (newest) `seq`** — preserving the exact LIFO tie-breaking of the original `BTreeMap<(i32, Reverse<u64>), u32>::pop_first()` (`docs/PATHFINDER.md` §2.1); stale relaxed heap entries are skipped when `MetricTable::pop_open` finds `slot.state != 1 || slot.seq != seq`. Suspended searches convert back via `into_btrees` so `Search` keeps its existing representation.
- **Collision spiral cache & unit lookups (`crates/sim/src/movement/collide.rs`, `units/store.rs`, `trace.rs`, `units/anim.rs`, `units/process.rs`):** cached `spiral_slice(r)` for `r <= 7` in a `OnceLock`, backed `Sim::unit_by_o` with `object_slots`, and replaced per-unit `format!("unit {}/{}")` with `Sim::mark_unit`.
- **Log arena pool & diff/load overhead (`crates/rondata/src/gamelog.rs`, `diff.rs`, `diff/leader.rs`, `diff/oracle/gc.rs`, `load.rs`):** added a bounded per-thread `Arena` chunk pool (up to 2 chunks per slab) so per-frame `Log::parse_eager` avoids unmapping/faulting ~3.1 MiB per frame under `MallocLargeCache=0`; switched `compared::Fields`/`Masks` to `FxHasher`; replaced `format!` index keys in `diff/leader.rs` with `fmt_idx`/`fmt_dot_idx`; added a thread-local fast path to `oracle::gc::mark`; and moved `sim.combat.table = self.table.clone()` ahead of `add_unit_type`/`add_build_type` in `Loaded::install_into`.
- **Parallelism, batching, and host budget (`crates/rondata/src/diff/game_end.rs`, `docs/audit/2026-10-16-isolated-profile.json`, `docs/audit/2026-11-13-suite-groups.json`, `tools/suite_groups.py`, `tools/guard.sh`, `tools/release_gate.py`, `tools/resource_budget.py`):**
  - `diff::game_end`: disabled unused `trace_phases`, sorted rows longest-first, and scaled threads via `RON_TEST_CPU`; pinned `cpu: 8` for `diff::game_end` and `cpu: 4` for `free::ages` in `2026-10-16-isolated-profile.json`.
  - `tools/suite_groups.py --batch-solo`: chunks fast ungrouped 1-slot tests (`<= 15 s`) by module into `batch:<mod>[:nn]` groups (400 groups holding 2,977 tests, largest 130; down from ~1,975 test processes to ~527), with per-batch `memory_mib` estimated at `2 × max(member RSS)` rather than the 8 GiB unknown-test fallback; singletons that cannot share a chunk within `target_seconds` stay solo.
  - `tools/guard.sh` + `tools/release_gate.py`: passes `RON_GUARD_SIM_THREADS` from `phase_budget` when running `guard.sh --built`.
  - `tools/resource_budget.py`: `ensure_nofile` raises soft `RLIMIT_NOFILE` automatically so `--drain` leases (404 lock FDs) do not fail under macOS's 256-FD non-interactive default.

### Standalone Pass 2 piece measurements (each measured alone)
- `diff::game_end::tests::every_game_the_original_closes_ends_on_its_tick_in_ours`: **261.1 → 82.0 s** wall (8 workers).
- `free::ages::the_draw_list_across_the_ages_resolves`: **140.3 → 34.1 s** wall (4 slots).
- `lobby::tests::the_page_starts_every_lobby_on_disk`: **121.8 s / 1.86 GB → 88.68 s / 0.62 GB** (−27% wall, −67% peak RSS).
- `diff::coverage::every_parsed_field_is_compared_by_the_instrument_or_pinned` (`RON_VERIFY_ORACLE=1`, cold): **259.5 → 222.8 s**.

### Validation
- Pre-gate checks on Pass 2: `cargo fmt --check` exit 0, `python3 tools/shape.py` exit 0 (`largest 3744`), `cargo clippy --all-targets -- -D warnings` exit 0, `cargo test --release -p sim --lib -- checksum::tests path` 94 passed (0 failed), Python harness tests (`test_suite_groups`, `test_guard_reflex`, `test_isolated_tests.Groups.test_the_groups_file_names_each_test_once_and_no_wide_test`) 18 passed (0 failed).
- Combined measurement and whole required-fixture gate via `zsh tools/gate_run.sh` (after merging `origin/worktree-replan-pdb`): pending — verdict and host-load notes to be recorded in the follow-up commit.
