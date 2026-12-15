# Gate performance: streaming checksums, tick caches, suite scheduling, and Pass 3 hot-loop optimization

*2026-12-15 · Gemini 4 Neon (Antigravity CLI) · branch `neon/gate-performance` (no item number; settled by `steer`)*

## Summary

Three performance passes targeting the whole required-fixture release gate (`tools/gate_run.sh`, `--test-threads 8`, `--require-fixtures`) while preserving every simulation rule, comparison assertion, and fixture check:

- **Pass 1 (`d318bdc24`, `f1c07a480`; settled on trunk at `f90441198`):** zero-allocation streaming Adler-32 checksum walkers across all twelve state lines and O(1) incremental tick caches in `Sim`. On a quiet host (`gate-neon-1215.log` vs `gate-pass-1214.log`), the whole required-fixture gate dropped **66.5 → 37.6 minutes**, release step **58.4 → 27.4 minutes**, guard **7.3 minutes**, offline **1.4 minutes**; 271,147 fixture requests, 0 missing; `Parity:` unmoved and no pin moved.
- **Pass 2 (`9400359e1` → `0bd3a3614` → `213a533c6`):** `steer`'s two Pass 1 review fixes, pathfinder open-list / collision-spiral / `Log` arena-pool / `compared` / `leader` / `load` optimizations, parallel `diff::game_end` and `free::ages` profile widths, `guard.sh` thread wiring, `resource_budget.py` `RLIMIT_NOFILE` floor, and `--batch-solo` module batching in `tools/suite_groups.py` (400 groups holding 2,977 tests).
- **Pass 3 (this commit):** isolated-profile refresh for 111 unprofiled solo tests (eliminating ~60 GiB of 8 GiB fallback reservations across all 27 `diff::held_*` batteries), 6-worker dynamic `offline_tests.py` scheduling, `[profile.dev.package.{flate2,miniz_oxide,crc32fast}] opt-level = 3` for debug sweep decompression, and two waves of `Sim::tick` + checksum hot-loop optimizations cutting Row 45+65 from **122.90 → 76.26 s** (−38.0% / 1.61×, bit-exact `24001/24001` & `14511/14511`).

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

### Validation (combined validation per `AGENTS.md`)
- **Pre-gate checks (`9400359e1` → merged `origin/worktree-replan-pdb` at `f0912267d`):** `cargo fmt --check` exit 0, `python3 tools/shape.py` exit 0 (`largest 3744`), `cargo clippy --all-targets -- -D warnings` exit 0, `cargo test --release -p sim --lib -- checksum::tests path` 94 passed (0 failed), Python harness tests (`test_suite_groups`, `test_guard_reflex`, `test_isolated_tests.Groups.test_the_groups_file_names_each_test_once_and_no_wide_test`) 18 passed (0 failed).
- **First whole gate (`gate-neon-pass2-1215.log` on `f0912267d`, exit 1 at step 6 `guard`):** 3,016 of 3,017 `sim --lib` debug tests passed; sole failure `movement::collide::tests::a_walking_animal_in_the_way_is_not_waited_for`, which mutates `sim.units[y].owner` directly after `sim.tick()` without `Sim::setup()` and calls `sim.resolve_unit_collision(x)` outside `Sim::tick()`. Fixed in `0bd3a3614` by scoping `object_slots` lookups (`unit_by_o`, `object_holding`, `unit_holding`, `building_holding`) to `ObjectSlots::in_tick` (set at `Sim::tick` entry, cleared at exit), keeping O(1) lookups inside `Sim::tick` while falling back to linear scans outside it.
- **Complete required-fixture whole gate (`gate-neon-pass2b-1215.log` on `0bd3a3614`, `zsh tools/gate_run.sh 0bd3a3614 ... --require-fixtures`, 8 threads, shared host with 3 live commander lanes and 2 Wine traces):** exited 1 at step 8 (`release`) with **7,940 of 7,941 tests passing** (all 224 parity games, all 3,057 `sim`, 1,349 `sweep_*`, 344 `client`, 69 `render`, 13 `fixed`, 4 `clock` unit tests, 3 doctests, `diff::coverage` under `RON_VERIFY_ORACLE=1`, and all 400 `suite-groups` batches; **269,265 fixture requests, 0 missing**). In particular, all 224 corpus games held exact draw and checksum parity under the new `BinaryHeap` + `MetricTable` A\* pathfinder, confirming LIFO tie-breaking (`min f`, `max seq`) across the full corpus.
  - **Timings under heavy shared host load (`Host load: 20.6 at start, 11.0 at end` on 16 cores; 2 Wine traces + commander lanes active):** `Gate minutes: pins 0.4, offline 2.0, clippy 0.5, fmt 0.1, survey 0.3, guard 4.5, merge pins 0.6, release 27.0` (`Admission wait: 20.9 s over 564 leases, longest 16.9 s` vs Pass 1's `2,012` leases; unique `rondata` processes **~1,975 → 528**, `sum proc elapsed` **10,241.8 → 5,412.9 s**, `sum cpu` **7,370.8 s**; `diff::coverage` **2,082.7 → 1,919.1 CPU s**, `diff::game_end` **858.7 → 801.2 CPU s**, `guard` **7.3 → 4.5 min**).
  - **Sole failure:** `rondata::free::ages::the_draw_list_across_the_ages_resolves` exited 137 (`stopped_mib: 3871` vs `limit_mib: 3840`, `reservation_mib: 2560`), caused solely by our new `rss_bytes: 2684354560` (2.5 GiB) estimate in `docs/audit/2026-10-16-isolated-profile.json`.
- **Corrective diff (this commit, profile metadata + verdict docs only — zero simulation or comparison logic changed):** raised `rss_bytes` for `free::ages::the_draw_list_across_the_ages_resolves` in `docs/audit/2026-10-16-isolated-profile.json` from `2684354560` (2.5 GiB) to `5368709120` (5.0 GiB → `5120 / 7680 MiB`).
- **Follow-up exits (all exit 0):**
  - `free::ages::the_draw_list_across_the_ages_resolves` via `tools/resource_budget.py --cpu 4 --memory-mib 5120 --limit-mib 7680` (`RON_TEST_CPU=4`, real install): **1 passed in 33.58 s** (vs 128.3 s before Pass 2; `sampled peak 4394 MiB`), exit 0.
  - Unreached step 9 `clock::the_great_lakes_lobby_plays_under_the_clock_s_ceilings` via `tools/resource_budget.py --drain` (after failing beside `host load 20.01`): **1 passed in 20.15 s** (`frame_zero 526.7 ms`, `p99 17.669 ms` vs 22 ms ceiling, `max 159.881 ms`, `peak RSS 314 MiB` vs 352 MiB, `wait_seconds 322.0 s`), exit 0.
  - `cargo fmt --check`, `python3 tools/shape.py` (`largest 3744`), `python3 tools/queueledger.py`, `cargo clippy --all-targets -- -D warnings`, `cargo test --release -p sim --lib -- docs_guard`, and Python harness guards (`test_suite_groups`, `test_guard_reflex`, `test_isolated_tests.Groups`): all exit 0.
  - This is combined validation reusing the passing results of `gate-neon-pass2b-1215.log`, not a claim that `gate-neon-pass2b-1215.log` itself exited 0; `steer` runs a clean quiet-host whole gate at settlement.

## Pass 3

### Harness, build profile, and memory-budget scheduling
- **Isolated profile refresh (`docs/audit/2026-10-16-isolated-profile.json`):** added measured RSS and duration rows for all 111 unprofiled solo tests observed in `gate-neon-pass2b-1215.log` (`attrition-gate-397n7awu`), including all 27 `diff::held_*` batteries (`total = 989` profiled tests). Previously each unprofiled `diff::held_*` test fell back to the 8,192 MiB reservation while using ~115 MiB; sizing at `max(256 MiB, 2 × measured RSS)` frees ~60 GiB of phantom host-budget reservation during `release`.
- **Dynamic offline test pool (`tools/offline_tests.py`, `tools/release_gate.py`, `tools/explore/test_release_gate.py`):** generalized `--jobs` to `1..8` using a `ThreadPoolExecutor` that dispatches `HEAVY_SUITES` solo first and batches light suites in groups of 4; wired `--jobs 6` (`phase_budget` `(4, 1024)`) into `release_gate.py`.
- **Debug sweep decompression (`Cargo.toml`):** set `[profile.dev.package.{flate2,miniz_oxide,crc32fast}] opt-level = 3` so debug `sweep::` tests inside `tools/guard.sh --built` (`sim --lib`) do not spend ~40 s in unoptimized gzip inflation.

### `Sim::tick` and checksum hot loops (Wave 1 & Wave 2)
- **Dense per-leader tick slot tables (`crates/sim/src/core/frame.rs`):** replaced 20 per-tick `BTreeMap<i16, usize>` allocations in `Sim::tick()` with dense per-leader `Vec<u32>` slot tables (`Sim::tick` self samples **822 → 356** on Row 45+65).
- **Batched world checksum sections (`crates/sim/src/checksum/world.rs`):** packed 64 × 21-byte cell records per `Adler::eat` in `WorldOutput::cells_section` and skipped empty collision runs via `Adler::eat_zeros` alongside 108-byte packed present blocks in `WorldOutput::blocks_section` (`checksum_world_adler` samples **956 → 536**).
- **Flat-triangle terrain height fast path (`crates/sim/src/world.rs`, `crates/sim/src/checksum/tests.rs`):** bit-exact flat-triangle shortcut in `World::data_z` when all three triangle corners share the same finite `Single` (`(base.bits() & 0x7f80_0000) != 0x7f80_0000 && h1 == base && h2 == base`).
- **Open-addressed piece/gaia lookup cache (`crates/sim/src/units/slots.rs`, `crates/sim/src/units.rs`, `crates/sim/src/lib.rs`, `crates/sim/src/core/frame.rs`, `crates/sim/src/setup.rs`, `crates/sim/src/units/anim.rs`, `crates/sim/src/checksum/tests.rs`):** flat open-addressed `PieceCache` with a `gaia_min_ty..=gaia_max_ty` guard (invalidated on `Sim::setup` and rebuilt cleanly on `Sim::tick`), eliminating nested `BTreeMap` and `BTreeMap::range` lookups in `slot_length`, `packet_has`, and `knows_gaia` (`set_anim` inside `unit_step` dropped **250 → 76** samples).
- **Stack collision scratch (`crates/sim/src/movement/step.rs`):** replaced per-unit heap `Vec<usize>` in `process_movement` with a `[usize; 16]` stack buffer.
- **Persistent pathfinder search state (`crates/sim/src/movement/path.rs`):** stored `SearchHeap` (`BinaryHeap`) and `MetricTable` directly in `path::Search`, removing `MetricTable::into_btrees` and `BTreeMap` resume conversions on suspended searches.
- **Cached Aircraft Carrier role (`crates/sim/src/tech.rs`, `crates/sim/src/tech/gain.rs`, `crates/sim/src/orders/moving.rs`):** cached `"Aircraft Carrier"` `TypeId` in `TechTree::roles` (guarded by `aircraft_carrier_len == types.len()`), removing per-`do_attack` linear ASCII case-insensitive scans.
- **Owner-bucketed territory distance checks (`crates/sim/src/territory.rs`):** pre-bucketed territory sources by owner (`[Vec<OwnerSource>; 8]`) and bounding-box rejected before `vector_dist` in `compute_region_territory_won`.
- **Single-pass scholar militia & dense pieces vector (`crates/sim/src/checksum/leaders.rs`, `crates/rondata/src/checksum/state.rs`):** precomputed `scholar_militia: [i32; 8]` in one pass inside `LeadersPrecomp`, and replaced two-pass `HashMap`/SipHash lookup in `build_pieces_vec` with a single-pass dense per-player table.

### Standalone Pass 3 measurements
- **Row 45+65 (`diff::held_twenty_first::tests::the_twenty_first_held_out_games_score_as_pinned_rows_45_and_65`, `RON_REQUIRE_FIXTURES=1`, 38,512 states across 2 full games, all 12 checksum lines):** **122.90 s** (Pass 2) → **91.64 s** (Wave 1, under host load 46) → **76.26 s** (Wave 1 + Wave 2, host load `8.69`, **−38.0% / 1.61×**), exact **24,001 / 24,001** (Row 45) and **14,511 / 14,511** (Row 65) agreement.
- **`sim --lib` debug (`guard.sh --built` target):** **108.37 → 70.17 s** (−35.2%).
- **`tools/offline_tests.py --jobs 6`:** **86–120 s → 50.86 s** (1,315 tests, 0 failures).

### Pre-gate checks (whole required-fixture gate pending)
- `cargo fmt --check`: exit 0.
- `python3 tools/shape.py`: exit 0 (`largest 3744`).
- `python3 tools/queueledger.py`: exit 0.
- `cargo clippy --all-targets -- -D warnings`: exit 0.
- `cargo test --release -p sim --lib -- --test-threads=4`: 3,055 passed (the 2 `memcap_guard` tests require `ps` outside sandbox and run in the whole gate), including 34/34 `docs_guard` and new `PieceCache` + `World::data_z` unit tests.
- Python harness tests (`test_suite_groups`, `test_guard_reflex`, `test_offline_tests`, `test_release_gate`, `test_isolated_tests.Groups`): 134 passed, 0 failed.
- Whole required-fixture gate (`zsh tools/gate_run.sh ... --require-fixtures`): pending; verdict will be recorded in a follow-up commit after the gate finishes.

