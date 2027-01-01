# Test-suite performance

**What stands (2026-11-14).** The standing design is in three places: the
host budget and its figures, "Trial terms (2026-10-17, DECISIONS 75)" (twenty
CPU slots and 96 GiB in `resources-v3`; `tools/guard.sh` 2 slots and 4 GiB);
the suite's unit, "The group unit (item 4216, DECISIONS 132 §11)", which also
holds the kept walk (item 4219) and `harness::trunk` (item 4220); and what a
lane's own gate runs, DECISIONS 132 §6, measured in "The release step's lanes
(Loop 4042)". The sections before "The group unit", and the October ones
between it and "Trial terms", are the history of how it got there, kept as
written. The independent review they call owed is ruled:
the trial's verdict (DECISIONS 76) and a month of gates on that branch stand
for it, and no separate review is owed.

## Target and measurements

The user-authorized target is 10× lower complete-suite elapsed time, with lower
CPU work and peak memory, preserving fidelity checks. Report elapsed, user and
system CPU time, and peak resident bytes separately. `tools/suite_timings.py`
measures elapsed time in separate test processes, not CPU time or the wall time
of the concurrent suite. Its historical merged baseline is not a controlled
same-tree comparison. Keep concurrency, fixture availability, build profile,
and warm/cold input-cache state explicit. A local test gain is not a suite gain.

## Reading a gate profile

The last `clock` step measures a 600-frame lobby session. Read its small-lease
and drained-lease logs separately. Each supervisor prints `wait_seconds` for
admission and `run_seconds` for the admitted command. A broken frame-time
ceiling can make the command itself wait for host load to drop before measuring
again. That wait counts as run time. The whole-host clock gives already
running jobs time to finish and has priority over new ordinary leases.
The [clock journal](journal/2026-11-24-item-4638.md) records the controls.

**A drain yields past 300 s** (item 5368, `resource_budget.DRAIN_PATIENCE`; 180 s until item 5374).
The thirteen drained clocks kept before `gate-book-5358-5364` waited 26.6 to
145.8 s (median 91.8). That gate's waited 1,274.9 s, on one lease: a worker's
debug `check.sh test -p client --bins`, eight slots, admitted nine minutes
before the drain began and ended by its own 1,800 s timeout. While a drain waits
it holds `whole-drain.lock`, which refuses every newcomer, so every lane waited
with it: item 5359's `game_end::` 1,298 s, its side lane 1,340, and item 5367's
guard step 1,349. Past the patience a drain prints `waiting on supervisor …`
for each lease still holding a slot (its slots, its command and its directory,
which a lease's slot record now carries), lets every slot go, waits holding
nothing until those leases end, and drains again. It yields at most twice
(`DRAIN_YIELDS`), then holds as before, so it always completes. The clock is
measured under the same lease, the whole host, alone. What it saves is the
lanes' wait, not the booking gate's own: that gate still waits for the lease it
names.

**The patience is above every lane gate's own lease, and every lease leaves a
line** (item 5374). `tools/drain_replay.py` replays a drain begun at any instant
against the leases on record: the host ledger (`resources-v3/ledger.jsonl`,
written by `supervise` at every lease's end since item 5374, rotated past 32 MiB)
and, before it, the lane gates' kept reports. It does not reproduce
`gate-book-5358-5364`'s drained wait from those records (item 5375, off the
reader of item 5374): `--at 09:54:40` alone replays 4 s. With the worker's lease
passed by hand (`--lease`, its end entered as 10:16:00) it reads 1,280 s, which
is that entered end less the drain's start. What it shows is that the logged
1,274.9 s fits a worker lease killed at its 1,800 s timeout. Over 08:43 to 11:43 on
2026-12-18, a drain begun every 10 s (1,082 instants):

| leases | patience | booking gate, p99 / max | lanes frozen, p99 / max |
|---|---|---|---|
| the gates' own | none (held) | 205 / 275 s | 205 / 275 s |
| the gates' own | 180 | 321 / 520 s | 255 / 373 s |
| the gates' own | 300 | 205 / 275 s | 205 / 275 s |
| and the worker's 1,800 s | none (held) | 1,700 / 1,800 s | 1,700 / 1,800 s |
| and the worker's 1,800 s | 180 | 1,700 / 1,800 s | 255 / 373 s |
| and the worker's 1,800 s | 300 | 1,700 / 1,800 s | 300 / 300 s |

At 180 s the drain yielded on the gates' own guard steps and release builds
(the tranche's longest was item 5365's guard step, 284 s), where holding would
have ended sooner. The second drain then waited on the lanes admitted in the
meantime: 22 instants yielded, and the second drain froze the lanes a median
75 s more. At 300 s no gate lease yields. All but five of the 9,572 kept are
shorter: four lane clock steps of 628 to 640 s (items 5344 to 5352, the clock's
600 s wait that item 5348 cut to 30) and one 391 s release build. Beside a lease outside the gates, the lanes wait the
patience once. Unlimited yields need at most three attempts on this window, the
same as two yields, so the bound of two did not bind. What a drain cannot save
is the booking gate's own wait: 1,280 s at every patience, the remaining length
of the hand-passed lease outside the gates.

What is not established: the replay keeps each lease's real start, so a lane
that a real drain refused starts later in the record than it would have beside
a yielding one. Worker leases before the ledger have no record (the tranche's
twelve worker `guard.sh` runs are in transcripts, without their lengths), so
the gates-only rows are a floor on what a drain meets.

**A lane's clock waits 30 s, not 600** (item 5348). A lane's attempt is the
first attempt alone, and its red is left to the booking gate whatever the
second session reads, so the test's 600 s wait for a quiet host bought a lane
no verdict. It now sets `RON_CLOCK_BOOKING_PROBE=1`, the booking gate's own
first-attempt bound. Over the 28 landings since `f6bbf114a`, eight lane gates
ran the clock for 42.8 minutes; a quiet green is 0.2. Item 5344's 10.7 was the
whole wait: red at load 24.86, 600 s beside load 41, red again, left
(`gates/item-5344/gate-2.log`). A hand run and the booking gate's drained
attempt keep the 600 s. What is not established: how often a lane now reads a
red the 600 s would have turned green. That red is printed and booked by no
one, as before.

**`Host lease:` says whose the load is** (item 5353). `Host top:` names
commands, not leases, so item 5348 could not tell whether the 80.4 load at
`gate-book-5339-5341`'s start was the lanes' own unbudgeted builds (parked
5348a). The receipt now prints, above `Gate minutes:`, the same `ps` CPU split
in two at the gate's end and start. The first part is the processes under a
held slot's supervisor or child, their process groups and descendants, as
`resource_budget.rss_for_roots` counts a lease's memory. The second is the
rest, with its three largest commands. It is a receipt line: no step or
verdict moves. `ps`'s `pcpu` is a decaying average, so a short-lived `rustc`
reads low. Item 5353's journal has the tranche reading. The lanes' transcripts
held 5 bare `cargo` runs, 2.7 minutes in all, against 118 `check.sh` runs. A
live `top` at load 54–69 found the host 0 % idle. The CPU was two leased
`rustc`s of the `rondata` crate, at 5–6 cores each, one of them a lane gate's
`--no-run` build in its 8-slot lease.

Cargo exits 0 when an exact filter selects no test. For a green clock
the successful attempt's own `clock.log` or `clock-drained.log` must
show the clock binary, one selected test, the exact `CLOCK_TEST` passing
and a complete one-pass libtest result. Missing or inconsistent evidence
stops the gate, including a lane. A nonzero first exit still follows
the existing retry or lane policy. See [item 5281](journal/2026-12-16-item-5281.md).

For checksum playback, time the complete scorer with the gate's recorded CPU
reservation. The held-out test visits every scored state of eight recordings.
Its printed result includes counts and first divergences. To compare changes
inside the scorer, also compare the ordered range bytes and twelve line sums
at every state. The [checksum scoring journal](journal/2026-11-20-item-4452.md)
records the differential run and how to reproduce it.

### Scoped reuse experiment

Add `--shadow-from PRIOR_REPORT` to an isolated `--scope REF --require-fixtures`
booking gate to measure a prediction for the draw-list census across the ages.
The gate runs its ordinary selection and records the observed verdict. If the
scope selects the census, its worker writes `isolated/rondata/ages-forecast.json`
before starting the test. An older report with fixture requests can seed the
experiment. To test a prediction, point a later gate at the seeded gate.
`python3 tools/scoped_shadow.py score REPORT` compares the recorded prediction
with the live result, reports any missed failure and checks input stability.

The pilot hashes the test executable, the installation, the captures requested
by this test in the previous gate, their index sidecars and the setup observation
cache. It includes the request counts, the supervised test command, the
runner sources, runtime switches and platform in the
key. The previous test must have passed with stable inputs and the expected
fixture requests. A missing fixture, unstable input or unsupported archive
mapping leaves the verdict to the running test. Hashing uses a separate lease
and timeout. A prediction has no role in selection or the gate's exit.

Item 4408's matched trial read 38.2 GB in 22.8 seconds to predict one
pass, confirmed by the live census. Charging that cost across fifteen
historical scopes yielded about ten seconds of modeled net release
savings. The experiment stays opt-in. The [item journal](journal/2026-11-19-item-4408.md)
records the paired gates, field totals and missed-failure control.

Camera packet and sweep binaries run one test thread each. The render library
uses up to two. All three reserve 512 MiB and retain their 32 GiB RSS ceiling.
The ages census decodes the farm art lazily once per lobby's tileset and
applies the result, including a failed decode, to each field in each frame.

### Timing and native samples

`python3 tools/gate_profile.py REPORT` reads an existing isolated gate report.
The release log also prints which lane finished last and the five largest
rondata processes by CPU seconds. Group members share a process, so the
ranking sums their attributed CPU. A test's wall time can overlap several
others. The offline step prints its slowest cases on Python 3.12 and later.
The gate runs `python3 tools/offline_tests.py --jobs 6` within a four-slot
reservation (`--jobs 1..8`). Heavy process-supervision suites launch solo
first, the longest in shards (`SHARDED_SUITES`), while light modules run in
batches of four. Each prints its complete
results, and any worker's failure fails the step. Omit `--jobs` to run serially.
On 2026-12-30 one module of 137 tests held the step at 215 s in a quiet gate; its
work done over was cut before it was split ([item 5783](journal/2026-12-30-item-5783.md)): 310 s and 673
CPU-seconds before, 85 and 308 after, in turn on one busy host.

Each selected module must supply at least one test during normal unittest
loading. Each background worker reports its ordered list of loaded modules,
success, test count and skips. A zero exit needs a readable report matching
the assigned batch, an explicit success, a positive integer test count and
a nonnegative integer skip count. The supervisor prints all worker logs
even on a bad report and prints the aggregate only after validation.
See the [offline worker controls](journal/2026-12-16-item-5284.md).

Before clippy, the release gate checks the combined `offline.log` in
dispatch order. Each batch needs unique verbose unittest rows covering
its assigned modules, a matching test count and an OK result whose
skips and expected failures agree with the rows. The final total must
match the tests, skips and requested worker count. A child failure keeps
its exit code. See the [offline log controls](journal/2026-12-16-item-5285.md).

To check offline resource ownership, run the affected modules with
`-W always::ResourceWarning` and a new empty `TMPDIR`. Check the log
and the directory after the worker exits. A successful unittest exit
can still leave open streams, children waiting to be reaped, or test
repositories on disk. The [resource checks](journal/2026-12-16-item-5286.md)
compare the same cases before and after cleanup, including failure paths.

The isolated library uses eight CPU slots by right, and by default is lent up
to four more while the host leaves them idle ("Shared isolated runner"). Its
log says what it held: `Library pool: 9.3 cores busy on the mean over …`, and
`isolated/rondata/summary.json` the seconds at each width. `--library-slots 8`
pins the eight. For a quiet host, `--library-slots 12` books twelve for field coverage, then uses the same
pool for the remaining library tests. Wider field coverage reserves its
entire 4,608 MiB ceiling. `--test-threads` selects the width of the other
release binaries. Both pools participate in the shared 20-slot admission
limit. See the [width measurements](journal/2026-11-24-item-4640.md).

On macOS, copy the printed `--sample TEST_OR_GROUP` command to sample the
process under its recorded CPU reservation, memory ceiling, allocator setting,
install, fixture directories and cache verifiers. The command checks the executable's SHA-256.
Use `--binary PATH` for a saved matching binary after a rebuild. The profile
goes into a new temporary directory by default. Use `--output NEW_DIR` to
retain it, `--seconds N` for the sample length and `--delay-seconds N` to
sample later in the run. The process runs to completion. With a booking gate's
fixture audit present, its per-test requests and their presence must match.
The raw macOS sample retains all threads and waits. The terminal shows the
highest self counts within the test executable. Selecting a group or one of its members runs its full recorded membership
with the same walk-sharing setting. Reports predating that setting can
reproduce solo tests.

The queue ledger and source-shape check are the gate's first phase. The guard
also runs them on the working tree before invoking Cargo. The isolated pool
runs jobs that occupy all its slots first, then orders other jobs by estimated
duration. A test without a timing gets the median of the selected, measured
tests for scheduling. Reservations and timeouts still use their own policies.

The leader-record verifier indexes one block's borrowed field values by
name. It preserves file order for repeated keys, the first value for a
scalar, and the read recorder's actual requests, including missing keys.
Each widening reads its own raw frames and compares its own complete state.
Rounds and the auxiliary reader may share a raw frame within that walk.
Coverage workers reuse replay state within each consecutive run of windows
from one module. Each new run starts independently, even if the worker
happens to pick up the same game twice. The loaded installation stays warm.
The journal for item 4407 records the paired runs and corruption control.

## Scoped replay reuse

The coverage driver may open a thread-local `harness::prefix::Scope` over
immutable finalized fixtures and an unchanged installation. Each worker can
retain the previous end state, its ordinary starting state and one intermediate
state, plus the loaded installation. A subsequent widening can move
one of those complete states forward only when its ordered base/trace/sibling paths,
lengths, modification times, and installation root agree, and its first compared
block is strictly after the retained simulation frame. All observation streams,
links and simulation state travel together. The intermediate state is taken
512 frames before the tail on a long walk with another window in its group.
It can move the normal starting state forward when the next window overlaps.
The ordinary fallback stays available. A replayed quit closes eligibility for
subsequent snapshots, and a new group clears all three states. Missing inputs
are part of the key. Every window reads its own comparison capture. Every requested
block and all existing comparisons still execute. Per-window result accumulators
start empty. No verdict, comparison result, or recorded coverage is cached.

The guard drops all retained state, including on unwind, and cannot move between
threads. Normal standalone tests retain their from-zero execution. Watched-prefix
diagnostic modes disable reuse. The batch assumes installation files remain
unchanged while it runs; this is not a persistent cross-version replay cache.
`RON_DISABLE_PREFIX_REUSE=1` supplies the independent replay path.
`RON_VERIFY_PREFIX_REUSE=1` compares each optimized widening's complete report,
checkpoints and independently recorded field set with a fresh from-zero walk.
`RON_PROFILE_REPLAY=1` reports the ordinary stages plus the first compared block,
elapsed time approaching it and ticks saved by the intermediate state. The
generic window advanced `tail - start` ticks, including
`max(first - 1 - start, 0)` before comparison. The independently verified walk
reports its own timings. See the [field-coverage journal](journal/2026-11-19-item-4409.md).
An audit is followed by the ordinary coverage test, so the legacy walk cannot
supply missing coverage to a normal passing verdict.

Unit, object and figure records read their optional integer fields together.
They retain the first occurrence, including a malformed first value. The
field recorder still registers exactly the keys each reader requests. The
[parser measurements](journal/2026-11-24-item-4640.md) compare the previous
and current generations' serialized records as well as the two replay walks.

## Coverage recording

The comparison recorder stores static `(record, field)` schema names, deduplicated
as pairs, and formats `Record.field` only when returning the result. The caller
still notes a field only when both sides exist. It retains no fixture text and
preserves the public sorted label set. A differential unit test compares with
the previous string-set algorithm, including duplicates, disabled recording and
nested audit recording. This is allocation reduction, not sampled coverage.

Static pairs now use pointer-and-length identities in an internal HashSet.
Only immutable static schema strings qualify. Final labels are still canonical
by text, so equal strings at different addresses cannot alter coverage results.
`RON_DISABLE_FAST_COMPARE_NOTES` selects the old pair tree;
`RON_VERIFY_COMPARE_NOTES` checks both complete sets. No sampled registration,
persisted pointer identity, fixture value, or verdict enters this recorder.

Direct widening rows retain a static label base and optional figure index;
they allocate the diagnostic string when values differ. All values and presence
guards still run. `RON_DISABLE_LAZY_ROW_LABELS` provides eager reference labels;
`RON_VERIFY_ROW_LABELS` compares complete per-frame results, row counts,
divergence maps and registered fields against that mode. The ordinary required
fixture gate must also pass without either audit. Stage profiling now separates
decoding, values, groups and leaders/gaia from setup and ticking.
See [coverage journal](journal/2026-10-16-coverage-walk.md) for measurements and
validation status. Warm coverage CPU falls21–25%; four/six-suite samples save
15%/14% CPU and16%/18% elapsed. Memory falls6% in the four-suite sample and
is flat in the six-suite sample; no consistent memory-reduction claim.
~~Independent review of these optimizations remains owed.~~ (ruled 2026-11-14: see What stands)

**A window is replayed once, by its own widening** (item 5780). `coverage`'s walk replays 436 windows and 434 of them
are a widening's own (`diff::coverage::WINDOWS`). The two functions every widening replays through
(`widen_on_siblings_with_checkpoints`, `widen_east_indies_on`) record what they register where `RON_WINDOW_ROWS` names a
directory and the test holds its pins; the guard leaves a row a window when the test ends green
(`diff::coverage_rows`): the window by all its replay was given, its blocks, the fields, the mask words' bits, the
skipped keys. `every_parsed_field_is_compared_by_a_widening_or_pinned` reads them, walks what has none, and judges by
the old test's own function.

- **Rows are of one run**: `isolated_tests.isolated` makes the directory, each row is headed by the executable's device,
  inode, size and time, and the reader (`isolated_tests.LAST`) starts when no other test is left.
- **A missing row is walked and named; a row that is empty, cut short, or another executable's or window's is red.**
  The runner prints the reader's line at the end of the library: `Windows: N of 436 read off their widenings' rows, M
  walked in S s, W at once: …`. A gate that leaves widenings out leaves the reader with them, a lane's and a scoped
  booking's alike, and says so; a lane whose word is `coverage::` keeps it, at its old test's width, and it walks there
  what has no row (DECISIONS 227).
- **In a gate that leaves no widening out the windows walked are two, by name** (`isolated_tests.NO_WIDENING`,
  `--every-widening`): another, or a row for one of the two, is exit 104 and a `Windows red:` line.
- `RON_VERIFY_WINDOW_ROWS=1` has the reader walk all 436 besides and hold each row to its walk, field for field.

## Decoded containers and visibility ticking

Owned decoding reuses optional heap values, arrays and tuples. Stable ordered
map keys are checked byte for byte before retaining their String buffers and
tree nodes; every value is decoded anew. Changed or reordered schemas use the
original decoder, including duplicate-key rejection. Input, allocation and
retained-capacity bounds are unchanged. `RON_DISABLE_DECODE_REUSE=1` selects
original nested-container decoding. The complete oracle audit remains available.
The visibility predicate checks a sufficient live fog bit before scanning live
wonders and units, with the unchanged function as fallback and test reference.
No simulation state, draw, comparison, verdict or field coverage is skipped.

## Test-process allocator policy

On macOS, `RON_TEST_ALLOCATOR=auto` is the default. Combined-process test
children use `MallocLargeCache=0`; isolated children use it only for parsed-field
coverage and the third-pair test group, where repeated walks showed substantial
retention. Other isolated tests retain the system allocator policy. The isolated
gate dispatcher leaves this choice to each child rather than forcing a setting
onto every test. Native heap/VM measurements found roughly 60 MiB of live
malloc data while freed large allocations accounted for gigabytes of footprint.
This child-local policy releases those allocations sooner; it changes no host
configuration or simulation semantics. Explicit `MallocLargeCache` values are
preserved. `RON_TEST_ALLOCATOR=bounded` forces reclamation for all children;
`RON_TEST_ALLOCATOR=system` opts out. Other operating systems receive no setting. Unknown modes fail rather than silently selecting a policy.
The gate manifest and each isolated result record the effective setting.
Direct cargo/binary invocations must set the variable themselves to reproduce it.

The same original coverage binary drops from 2.25–2.37 GB peak RSS to 0.856 GB
with this policy, without an observed CPU penalty. With both binaries bounded,
container reuse and visibility reordering reduce coverage CPU about 11–13%.
The initial coverage candidate with the system allocator increased RSS; it is
not a coverage-memory improvement without the measured policy. Applying bounded
reclamation to every isolated test added about 4% CPU versus the same candidate
with the system policy. The scoped automatic policy avoids that broad cost.
One complete warm rondata comparison saves about 2% CPU/time; its aggregate peak
memory varies upward 5%, so do not extrapolate the contention memory saving to
one complete suite. New or renamed isolated tests use the system policy until
measurements justify inclusion; ordinary resource caps still apply. See the
[ticking/decoding journal](journal/2026-10-16-ticking-decoding.md) for differential
checks, contention results and landing validation. ~~Independent review remains owed.~~ (ruled 2026-11-14: see What stands)

The final required-fixture gate passes on `3b7e6846`: 427.11 seconds,
1,438.50 CPU seconds, 8,089 MiB sampled tree peak. Compared with the preceding
recorded gate, time/CPU are roughly flat and peak memory is 18% lower. The selected
four/six-suite contention samples save 6%/7% CPU and 15%/20% memory; six-suite
elapsed falls 9%, four-suite elapsed is flat. All fixture request multisets match.
These observations preserve the unmet 10× target ~~and outstanding independent review~~ (ruled 2026-11-14: see What stands).

## Trace frame lookup

A parsed trace records whether draw frame numbers are nondecreasing. For that
case `frame_draws` uses binary bounds and filters sync draws within the matching
span; duplicate frame labels and file order are preserved. Unordered diagnostic
traces retain the original full-vector filter. `Trace::draws()` exposes a read-only
slice instead of a public mutable vector, preventing an ordering fact from going
stale. This requires no extra per-draw or per-frame index allocation. Synthetic
tests cover unordered inputs, duplicates, missing frames and non-sync draws;
fixture tests partition every draw of run53, run54 and run600 in one independent
pass and compare every frame group. All named-site and value assertions remain.

## Rejected field lookup experiment

An eight-record, 32 KiB field-position index was differentially correct but
increased coverage time and retired instructions. It was removed; the original
linear field lookup remains. The journal retains measurements and the experiment
patch location so this hypothesis need not be repeated without new evidence.

## Parsed oracle windows

The generic widening harness can read immutable decoded observations beside each
canonical source, in `.ron-oracle-v1`. The original text remains authoritative.
`RON_ORACLE_CACHE_DIR` redirects entries to an external experiment directory;
`RON_DISABLE_ORACLE_CACHE=1` forces the original parser. Entries contain original
derived data and must stay outside git. Other walkers remain on their existing
readers. This source-keyed implementation does not merge captures by lobby.

Every entry identifies the held source path/size/mtime, frame position and byte
range, and a parser/schema fingerprint. Duplicate frame labels remain distinct.
The payload contains the complete owned Frame, pool groups and normalized
original leader rows; no simulation state or comparison verdict. Exhaustive
schemas make omitted new owned fields a compile error. Entries are bounded,
compressed with the existing safe LZ4 dependency, checksummed and strictly
decoded; invalid entries fall back to source parsing. Publication never replaces
an existing file. Entries sit in `.ron-oracle-v1/<generation>/`, the generation
being the parser fingerprint (item 3353): a parser edit strands its predecessor
as one directory, and `rondata <install> --gc-oracle <dir>` removes every
generation but the build's own (the pre-3353 flat entries count as one). Since
2026-11-12 the booking gate runs it: `tools/gate_run.sh` calls `tools/disk.py --gc`
after every green gate, on the golden archive and `~/ron-data`, from the gated
tree on the survey step's debug binary, so the generation kept is the booked
commit's. ~~A lane on another parser fingerprint pays one cold read: its next read
misses and re-decodes from the dump.~~ **Measured on the next tranche, it paid one
after every green gate**: each gate removed 130 to 239 generations over 133 caches,
one or two whole generations in-flight workers were reading, and twice raced a
writer into `Directory not empty`. Since the pass by load (DECISIONS 129 §2;
`oracle/gc.rs`) a reader touches `<generation>/.in-use` once a process and the
sweep keeps a foreign generation whose mark or directory is under twelve hours old
(`IN_USE`); a failed removal is reported (`K in use kept, F failed`) and the sweep
goes on. The collector is its own file because `oracle.rs` is a schema source. Just before it, `tools/disk.py --sha` reaps
every merged `agent-*` builder tree (its tip an ancestor of the gated commit, off
its first-parent line): a clean one loses tree and branch (`git branch -d`), a
dirty one only its `target/`. A red gate runs neither step, so a just-merged
builder keeps its tree to fix the failing test in. The log carries both steps'
lines and `Disk: <N> GB free` above its last line, `gate exit <code>`.
The source must remain finalized, as required by the offset reader.

`RON_VERIFY_ORACLE=1` checks warm records against fresh whole-record parsing and
compares complete reports, checkpoints and compared-field sets against uncached
walks. Raw-key instrumentation always bypasses the store. Ordinary warm runs
must separately pass, with hit/miss/write counts proving actual cache use.
Cold creation and warm operation are separate measurements. Scratch buffers
are bounded and reused within a widening; one record buffer is rewritten on each frame, with a retained-capacity limit.

See `journal/2026-10-16-parsed-oracle.md` for experiment results and validation.
The complete warm record/report audit passes. Warm coverage improves time/CPU
but still peaks above its cache-off memory baseline after allocation fixes.
The required four-thread gate passed: rondata 396.15 → 383.16 s, sampled tree
RSS 9,879 → 10,025 MiB. This is a small observed time gain and no memory win;
no 10× result is established. A fresh full profile is the next decision point.

## Evidence and limitations

See `journal/2026-10-16-suite-replay-batch.md` for measurements, executable audits
and validation state. No claim of 10× is established yet. Scope compatibility is
also reviewed directly in code; ~~independent review remains owed~~ (ruled 2026-11-14: see What stands). Future shared
replays must distinguish different corrections, interventions and tuning. The
parsed store is initially limited to generic widening windows.

## Raw auxiliary reader projections

Golden's raw `near` reader retains only its four output keys. It keeps the
previous raw lexical semantics (including first valid duplicate field, nested
lines, incomplete-record omission and last duplicate unit). It does not replace
this reader with a differently scoped tree walk. Ammo parsing starts at the
complete line containing the first possible literal `BEGIN AMMO`; the unchanged
state machine handles that line and every later line. A false substring marker
is harmless. No marker means the old state machine could never open a record.
Record widths, nesting, ordering, values and comparison sites remain unchanged.

`RON_VERIFY_GOLDEN_READERS=1` independently compares every complete near map
and every ordered ammo record/width vector with the old readers.
`RON_DISABLE_GOLDEN_READERS=1` selects the originals for paired measurements.
These readers are stateless; there is no new cache or fixture substitution.

## Setup-only consumers

World, order, build, city, leader and army tests use `testkit::replay_initial`
where setup does not consume frame_bodies. This calls the existing replay
reader, retaining every seeding, animation, object, map and sibling-borrowing
input. Explicit figure-position audits and full-reader reference assertions
continue to call `Log::initial`. Source text lifetimes are unchanged in this
migration: it eliminates unused body decoding/retention, not every whole read.

`RON_VERIFY_REPLAY_SETUP=1` compares the entire optional Initial against the
original reader after clearing only reference frame_bodies. It also compares
absence rather than silently accepting missing setup. `RON_DISABLE_REPLAY_SETUP=1`
selects the original full reader for controlled measurements. Neither mode
changes simulation stepping, comparisons, assertions or fixture selection.

## Process isolation experiment

On2d61d180, the ordinary four-thread rondata suite took375.88 s; the full
release process tree peaked at 10562 MiB. Running every nonignored rondata test
in a fresh process with at most eight slots, a 6 GiB estimated-RSS scheduling
budget and an 8 GiB enforced cap took236.87 s and 6211 MiB. All 876 tests passed;
test/ignored manifests and every fixture-request row matched the ordinary run.
Four-slot isolation took392.17 s and 5659 MiB. CPU seconds were essentially equal
between isolated runs; concurrency reduces latency, not underlying CPU work.

The prototype is retained in the journal's evidence directory. It is not the
default gate, and covers rondata library tests only. A production runner needs
failure/manifest/resource-policy tests and must retain all other gate phases.
Unknown-test memory estimates need a conservative policy; measured estimates
are hints, not a substitute for the enforced cap. See the journal and
`docs/audit/2026-10-16-isolated-runner.json` for the complete measured limits.
Never compare historical serial totals with parallel wall time to claim10×.

## Shared isolated runner

`release_gate.py INSTALL --test-threads 4 --require-fixtures`
defaults to process isolation with shared host admission. `--combined` selects
the reference in-process runner under the same host budget. The complete initial isolated gate and subsequent
monitor correction measurements are recorded in the shared-runner journal.
Final same-commit gates on `575bad00` passed all six phases and identical fixture
request multisets: ordinary455.87s/1529.20CPU versus isolated285.65s/1540.76CPU.
Sampled tree peaks10473MiB (ordinary release) and9029.5MiB (whole isolated gate).
This is1.60× full-gate latency, with roughly unchanged CPU; rondata itself
342.02→176.80s uses four versus eight workers. The four-suite contention sample
established no aggregate throughput improvement. See
`docs/audit/2026-10-16-shared-runner-final.json` for scope and limitations.
Cargo discovers every workspace release test executable; all non-rondata
executables and all workspace doctests still run. ~~Each nonignored rondata library
test runs in a fresh process~~ (since item 4216 a group's selected tests share one
process and only a test no group names runs alone: The group unit, below) with
exact-name selection and one test thread.
A successful zero-test execution cannot pass. Manifests, individual logs,
measurements and failures are retained in a fresh report directory. Assertions,
fixture auditing, survey, offline checks, clippy, formatting and guards remain.
Scoped/lane gates pass their unchanged exact skip list to this runner. New tests
still run; manifests record selected, ignored and filtered names. `--combined`
retains the original combined execution and identical selection. A whole gate is
refused it: it has no walk step, so its log would read whole over rows it never compared (DECISIONS 226).

Every cooperating worktree shares ~~`~/Library/Caches/attrition/resources-v1`:
sixteen CPU slots and 32 GiB reserved RSS~~ `~/Library/Caches/attrition/resources-v3`:
twenty CPU slots and 96 GiB reserved RSS (DECISIONS 78; Trial terms, below), with
admission serialized by flock.
Each suite's library holds at most eight seats by right and four lent (item 5779, below). An immutable policy file rejects
worktrees configured with different limits. Workloads run at nice+10, preserving
the existing monitor's preference for interactive/capture work.
Builds, clippy, survey and unknown executables reserve eight CPU slots and ~~all
32 GiB, draining concurrent workloads~~ 32 of the 96 GiB (`release_gate.phase_budget`). Offline checks and formatting reserve two slots/1 GiB; ~~guards reserve eight slots/32 GiB because they can rebuild after source edits~~ `tools/guard.sh` reserves 2 slots / 4 GiB under a 16 GiB ceiling for its rebuild (Trial terms, below).
Fixed and sim binaries reserve their requested thread width and 512 MiB/4 GiB
respectively, allowing smaller checks from different suites to coexist. Known
tests reserve measured RSS rounded to 256 MiB (minimum 256 MiB), with a separate
per-test ceiling of 1.5 times that reservation, capped by the host budget.
Unknown tests reserve all memory. Estimates affect scheduling only, never
inclusion. Each supervisor
samples its tree and the union of all active workload trees/groups every two
seconds, counting each process once. It stops its owned workload on a per-test
or aggregate host ceiling breach, unavailable monitoring, or execution timeout
(30 minutes, excluding admission wait). This is a sampled ceiling: brief overshoot is possible. CPU slots bound known test workers,
not OS CPU consumption or arbitrary descendants. Unmodified gates and unrelated
processes do not participate. Rollout to other worktrees is required to control
the user's simultaneous suites; this branch cannot throttle unmodified scripts.

`python3 tools/resource_budget.py --status` reports kernel-held slots and owner
metadata; stale metadata alone never establishes ownership. Token files are
never removed. Inherited kernel locks retain reservations while
an orphaned workload runs; normal cancellation terminates owned processes and
reaps the direct child. No stale-PID deletion protocol or shared capture lock is
used. Admission is opportunistic, with no strict fairness guarantee. A malformed
manifest, absent counters, nonzero child exit, changed executable or incomplete
result set fails. Build revision and executable SHA256 digests are retained;
assertion logs are read in bounded chunks.
No result or comparison verdict is reused. ~~Independent review remains owed.~~ (ruled 2026-11-14: see What stands)

**What holds the library at 7.5 cores is the pool's width** (item 5779). Two whole gates of 2026-12-30
(`attrition-gate-vasfaokz`, `-cjlm55q3`; 1,300 processes, 15,316 and 15,296 CPU-seconds, 2,040 and
2,036 s) held 8 of 8 seats nearly throughout, 7.51 cores on the mean, and waited 13 s in all for admission:
neither the leases, nor the memory, nor a group's threads, nor a long tail. So up to four more are lent it.

**A process pays for the seats held beside it.** Two gates of that day ran the same 1,300 processes on the same
instructions (1.002), 15,970 CPU-seconds for 15,296, one of them with seats lent. Over the 660 processes of three CPU-seconds or
more: from eight seats held to twelve a process takes 2.6 % more CPU and 3.3 % more seconds, and from twelve to sixteen 13.0 % and 17.7 %
more again (a slice beside a gate's walkers had said 15.5 and 23). The host has twelve fast cores, so lending stops at twelve
(`LEND_TO`, the driver's ruling on 5779a, kept by DECISIONS 227): sixteen would hold up whatever gates beside it.

`python3 tools/pool_replay.py <report dir> [--seconds <another gate's>]` packs a gate's own processes into another pool, each taken
back to eight seats by what was held as it ran, with the lane's leases and the gaps between them off its logs. On
the drain of 2026-12-30 (`attrition-gate-1zrv0g0s`, 1,674 s) and the pass's gate after it (`-z332t1dr`, 1,661 s), each ordered by the other's seconds:

| The library's pool | The drain | The pass's gate | Past twelve | Tail |
| --- | ---: | ---: | ---: | ---: |
| eight by right alone | 2,099 s | 2,067 s | 0 s | 24 s |
| four lent, as both gates ran | 1,693 s | 1,687 s | 412 and 535 s | 37 s |
| and the lane beside held to its end | 1,781 s | 1,778 s | **0 s** | 37 s |
| and the longest started first | **1,723 s** | **1,728 s** | **0 s** | **0 s** |

**The lane beside the library holds its seats until it has ended** (item 5783; `isolated_tests.Beside`). It runs one binary at a time and holds
no lease between two. Counted until its first binary alone, its four idle seats were lent in each gap, and the next binary's four
landed on top: 13 to 16 seats held for 441 s of the drain by the ledger. So item 5779's "373 s shorter for 134 CPU-seconds" was measured as
362 s for 683, those stretches in it; the clean number is the next whole gate's. The lane now counts as the widest binary it has left or
what it holds, the larger, and the seats a wide test waits for at the head are lent to nobody. The gate's line says
both: `… 12 at the most; … ; the host held 12 at the most, 0 s past twelve`, the second read off the host's locks twice a second, other jobs among them.
**Past twelve it says whose** (item 5787): `37 s past twelve, 0 of them on its own seats alone; the others there: guard.sh in att-5786 37 s`. The first
number after it is the gate's own fault and is to be 0; the pool's and the lane's leases are known by their tags.

**With the library kept, the client's binary runs last and on eight** (item 5789). A client landing is then that binary, 96.5 s of T3's 136.7 on
the four seats the pool left it. It goes behind the lane's others, waits for the pool's last closed lease and not for the library's judging, and takes the eight that
pool had (`Beside.short`, `Beside.closed`, `target_budget`'s `alone`); while it waits it counts for no seat, so the pool may be lent four. The order is Cargo's and the width four where nothing of the library is kept, where the client's own
record replays (its marked tests are 3 s), and where the pool's units have more than `CLIENT_WAITS`, 40 s, left in it by the last whole gate's seconds: beside a longer pool the client on four is hidden. What a pool has left is the longer of all its units over its seats and its longest unit (`pool_left`, item 5795): by the first alone one test of 300 s read as 37.5. T3's had 15 s left by those
seconds and took 13.9. A pool that never opens has closed, and one that is stopped starts no client (`and not started`). The width is no key of a record, so what four seats left is kept at eight. `Release lanes:` ends on it:
`; the client last, 1.7 s in wait of the library's pool and then 8 wide`, or, with something of the library kept and the client not last, on why: `; the client not put last: the library's pool had
278.0 s left and it waits for 40 at the most (2 of the pool's 41 tests timed by a whole gate)`, or `its own record is kept`. `Library pool:` looks at the host while the pool stands and so says nothing of the client's eight: the budget's ledger does.

**Every test binary has a row in `isolated_tests.target_budget`** (item 5787): one that nobody named booked eight seats, sixteen by right with the
library's. A new `tests/*.rs` or crate is red in the offline step, and stops the release step, until it is given the seats and memory it was measured at.

**The pool starts its longest first by the last whole gate's own seconds**: a green run that left no test out writes
`library-seconds.json` beside the budget's ledger, in no tree. Before, the order was the profile's and the timings file's of 2026-10-15, where eight
score tests of 11 to 37 s stand at 0.01, and those ran alone at the end. A test no gate has timed keeps those files' seconds, or the
median; a group's allowance stays by them. A run that timed fewer than nine tenths of the tests that file names leaves it as it stands and says so on stderr
(`isolated_tests.keep_seconds`): on 2026-12-31 a rig of 140 tests, run by hand on the host's own directory, had taken 3,895 tests' seconds.

**A lent seat is no job's to wait for.** `resource_budget.LEND_TO` is twelve: the seats held and lent on the host
together, at the moment one is lent. A lent seat is a lock of its own (`lent-N.lock`) outside the twenty, so a job that asks is
admitted as beside the eight-wide pool, and what was lent runs to its end and is not followed: until then the host
is that much over its budget, four seats at most a pool. None is lent while a job waits or a drain is under way, or
where fewer than 32 GiB would stay free after its memory, which is reserved as any other's. A lent seat takes the
first one-seat process waiting, never the head's turn. A killed supervisor's child holds its lock and runs on, and is counted. The
field-coverage test is offered the four once, at its start: so in a whole gate it runs at eight, and at twelve where nothing runs beside. It is told its width then
and runs at the width it got under its whole ceiling; a test the profile gives eight runs at eight. With admission off
nobody can be asked and none is lent.

**Memory was the next thing to bind.** 489 of the 1,300 ran alone and unknown to the profile, so each booked
8,192 MiB, and none of them passed 939 MiB (the median 87): twelve such are the whole 96 GiB, and beside a lane's 32 the
replay refused 808 lends for it. Such a test now books 1.5 times the peak a gate measured for it (`alone_mib` in the
groups file, `tools/suite_groups.py --peaks`), under the unknown test's ceiling as before; one no gate has measured still books 8,192.


## The group unit (item 4216, DECISIONS 132 §11)

**What it is.** The isolated runner's unit was one process a test, so nothing the code
caches in a process was ever shared: each of map generation's 131 tests read the 1,203
kept preambles again, and every test of a kept game stood the game up from frame 0. A
**group** is the tests of one game, or of one corpus sweep, and its selected members run
in one process: `<binary> --exact a b c --test-threads=1`, on libtest's own threads, each
named after its test, so the fixture audit and the ground guard read the names they
always did. A test no group names, a group with one selected member and a test the
profile runs wider than one slot run alone, as before.

**Where the groups come from.** `tools/suite_groups.py --from <report>` writes
`docs/audit/2026-11-13-suite-groups.json` from a gate's own fixture audit, never from a
rule on names: a game's tests are those joined by a draw-site trace they both ask for,
among the tests that ask for at most 20 files and 2 traces (one endpoint test asks for
eleven traces, and without the bound it joined 157 tests of six modules); a sweep is a
module's tests that each ask for more than 100 files. Today: 145 groups hold 1,274 tests
(`sweep:mapgen` 129; 144 games, the largest 43). A test the audit never saw is in no
group and runs alone, so a stale file costs seconds and never a verdict.

**Verdicts.** A test's row is green on its own `... ok` line, or on libtest's result line
counting every listed test passed. A test its process never reached is **not run** and
red; a group that exits zero one verdict short is 125. A test that printed `ok` in a
process that was then stopped stays red: a stopped process prints no clock, and a row
with no clock is not green. The runner prints `Suite: N processes for T tests: G groups
hold K, A ran alone; C test CPU-seconds`.

**Memory.** A group's process holds what each of its tests left in the code's caches.
The 145 groups peaked at a median 1.7 times, and up to 3.7 times, their largest member
alone (4,130 MiB the largest), and the first cut's ceiling of 1.5 times a member's
profile row stopped `game:run346` (28 tests) at 789 MiB. A group reserves 1.5 times its
own measured peak (`memory_mib` in the groups file, `suite_groups.py --peaks <report>`),
or the unknown test's 8 GiB when no run has measured it, under the unknown test's 32 GiB
ceiling: a stale number then costs admission and never a verdict.

**What a cache owes the audit.** In one process the first test fills a cache and the
rest read it, and the fixture audit (which test asked for which kept file, how many
times) would keep only the first test's rows. `testenv::Shared` keeps a fill's requests
and writes them again, once, under each other reader's name. Map generation's five
corpus caches and `harness::closing_quit`'s per-capture cell are `Shared`. The rule for
a new process-wide cache over fixtures: make it a `Shared`, or the audit comparison
below turns red on the tests that read it second.

**The kept walk (on since item 4219).** `harness::prefix` hands the state a widening
leaves to the next test of the process (`RON_SHARE_WALKS=on`, which the runner says to a
group: `isolated_tests.SHARE_WALKS`, and `RON_SUITE_SHARE_WALKS=off` for a run without
it). A lone test's process is told nothing and shares nothing. The rule is the
coverage batch's: the same inputs by path, length and time, and a first block strictly
after the retained frame; no verdict, comparison or recorded field is shared. The
stand-up's fixture requests travel with the state and are replayed to the test that
resumes it, and the ground guard is answered at the hand-back by the test that walked.
A state past a replayed quit is no other walk's prefix and is never kept. One game is
kept: a widening of other inputs retires the state, and a window that starts at or
before the kept frame falls back to the state the last walk started from, then to a
stand-up.

**The install's load.** `load::load` keeps the canonical test install's load and clones
it after (`load::memo`, tests only; another root is read every time;
`RON_LOAD_MEMO=off`). Seen red on a perturbed kept copy.

**The trunk (item 4220).** `harness::trunk` keys a checkpoint by the state itself. A
state fresh from its stand-up is printed whole (its derived `Debug`, hashed, 6 MB and
10 ms on run1429's game), and a silent run-up from an equal state takes the highest
rung at or before its frame: `trunk::advance`, which is `while frame < to { tick }` and
nothing else to a caller. Three shapes ride it: a closing state's walk
(`endpoint::walk_to_close`), a packet's walk (`trunk::Rider`, one descent over several
frames) and a window's approach to its first block when the kept walk hands it nothing.
The walk to the word compares every frame and resumes nothing, but leaves rungs as it
ticks (`trunk::Leaves`). A rung is a clone on a multiple of the cadence (256 frames,
doubled each time a trunk would pass 12 rungs; two trunks a process). The test still
stands its own game up, so its fixture rows are its own; the ground guard's count
travels in the state. Sound because `Built::tick` reads nothing but the state: the
simulation holds no hash map and no mutable static, and the diagnostics that read the
environment turn sharing off. A staged walk rides nothing. **The standing check** is
the whole gate's: under `RON_VERIFY_ORACLE` (or `RON_VERIFY_PREFIX_REUSE`) a run-up that
took a rung also ticks its own state from where it stood, and the two prints must be
equal; `RON_TRUNK_LOG=<dir>` writes one line a rung taken, which is how a run counts
what its verifier checked. `RON_DISABLE_TRUNK` is a hand's.

**A game's two stand-ups ride one trunk** (item 4224; item 4220 found them two). The
closing state, the walk to the word and the packets stand up one state (the whole
capture through `Log::initial`); a window another, from the capture's replay setup: on
run1429 it prints 143 KB less, in `frame_guys` (the guys of frames no word is installed
on), in `sim.roster.art.lengths` (51 lengths the later frames show) and in one note.
The key (`trunk::Root`) is the frame-0 print less those: the guys of unseeded frames
(a tick reads `frame_guys` only beside a word), the lengths and the notes, none of
which a tick writes. A rung the other stand-up left carries the taker's own three from
there (`Rung::carry`). The lengths are read by a tick, so the join stands on the
verifier and not on construction. Measured on one binary, all 144 game groups at one
slot each, the gate's own environment: 39,228 G and 1,952 CPU-seconds before, 36,561 G
and 1,815 after; 169 rungs taken across the two stand-ups, the run-ups that found no
rung 205 (1,146,221 frames) to 79 (222,481).

**Which gate does what.** Groups are on wherever the library runs through the isolated
runner: a lane's gate, a scoped booking gate and the whole gate alike, each over the
tests it selects (a group's *selected* members share a process), and the kept walk is
on in each. No gate turns either off; `RON_SUITE_GROUPS=off` and
`RON_SUITE_SHARE_WALKS=off` are a hand's. The whole booking gate alone sets
`RON_VERIFY_ORACLE`, under which every widening is walked a second time, uncached and
fresh from frame 0, and compared whole: **the whole gate is the kept walk's standing
check, and a lane's or a scoped gate is not.**

**What the whole gate's verifiers cost** (the updated tree's binary, the library as the
whole gate runs it, the kept walk on, 2,371 of 2,371 green): 184,176 G and 9,707 test
CPU-seconds, against 76,124 G unverified (item 4219's lane gate, sixteen commits of the
base later and four tests more), so the second walks are about 108,000 G, 1.4 times the
suite they check. One process a test they were 113,157 G
(226,747 against 113,590): grouping and the kept walk took nothing off them, because a
verifying walk shares nothing by design. By unit, verified against unverified: the
coverage walk 54,717 G against 11,874 G, the games' groups 91,308 G against 41,013 G,
the lone tests 36,410 G against 21,493 G, map generation 1,741 G against 1,745 G. The cheaper verifier,
`RON_VERIFY_PREFIX_REUSE` (the second walk keeps the on-disk oracle cache), is 111,652 G
whole: it checks the kept walk and not the cache.

**Measured** (2026-11-13, the whole library through the runner at 8 slots with the
fixture audit on and no verifiers, beside other lanes' gates at a load of 20 to 40; the
first three rows are one binary of `901f866c9` less the load memo, the last two that
commit's own. **Instructions retired are the record**, summed over every test process's
`time -l`: a CPU-second on this host is worth less under load, and the wall does not
rank at all):

| run | processes | instructions | test CPU-seconds | map generation | the games' groups | alone |
|---|---|---|---|---|---|---|
| `RON_SUITE_GROUPS=off` | 2,361 | 113,766 G | 6,091 | 1,574 | 2,784 | 1,733 |
| groups | 1,232 | 88,163 G | 4,805 | 109 | 2,891 | 1,806 |
| groups, kept walk on | 1,232 | 79,589 G | 4,129 | 123 | 2,235 | 1,771 |
| groups, load memo | 1,233 | 82,771 G | 4,126 | | | |
| groups, kept walk on, load memo | 1,233 | 75,814 G | 3,798 | 98 | 2,030 | 1,669 |

The first three and the last green, 2,361 and 2,362 of them; the fourth ran while its
tree was updated under it and five tests that read the tree's own files were red. The
lane gates, on the updated tree at 4 threads: item 4216's, the kept walk off, `Suite:
1242 processes for 2371 tests: 145 groups hold 1274, 1097 ran alone; 4570 test
CPU-seconds` and 83,019 G; item 4219's, the kept walk on, `Suite: 1246 processes for
2375 tests: 145 groups hold 1274, 1101 ran alone; 3875 test CPU-seconds` and 76,124 G. **The fixture audit, test for test as multisets**
(`suite_groups.py --audit`, 1,924 tests with rows): groups against off, one test
differs, the coverage test (8 against 7 requests of two files of one game), which is
wider than a slot and ran alone in its own process in both runs; kept walk against off,
none differ, on either binary. With the kept walk on and `RON_VERIFY_PREFIX_REUSE=1`,
the whole library is green: 508 tests' widenings each walked a second time fresh from
frame 0 and compared whole (their audit rows doubled, which is how they are counted).
On `game:run1149` (28 tests, one process, instructions retired): 1,217 G alone, 1,208 G
grouped, 1,017 G with the kept walk, 922 G with the load memo beside it.

**What the numbers say.** Stage 1's whole gain is map generation (14 times less). One
process for a game's tests buys nothing by itself: the cost is the walks, not the
processes. The kept walk takes a fifth off the games' groups, and it helps only the
widened windows, which are 12 of that group's 28 tests and a quarter of its time; the
walk-to-the-word, closing-state, audit, stride and packet shapes each still stand the
game up and walk it whole.

**The trunk, measured** (item 4220; one binary of `8fb040c69`, the whole library
through the runner at 8 slots beside other lanes' gates, the fixture audit on): trunk
off 76,463 G, the games' groups 41,063 G; trunk on **73,611 G, the games' groups
38,248 G**; the lone tests, the coverage walk and map generation do not move (20,600,
12,908 and 1,893 G against 20,644, 12,868 and 1,851). The audit, on against off: 1,933
tests in both, none differ. Under `RON_VERIFY_PREFIX_REUSE` with the tally on, 2,381 of
2,381 green and 113,066 G: **140 rungs taken, 691,526 frames not ticked, 140 of 140
print-equal to the test's own walk.** The groups' peaks were rewritten from the
trunk-on run (largest 3,936 MiB, from 3,751; nine groups peak over 1.5 times their old
number, `game:run1256` 1,717 to 3,689 MiB): a rung holds every frame's sites so far.
On `game:run1149`: 914 G off, 908 G on; its Russian closing state runs before its word
walk and finds no rung. The lane gate on the merged tree (`751f9deba`, 18 tests of the
base's more, all alone): `Suite: 1264 processes for 2393 tests: 145 groups hold 1274,
1119 ran alone; 4062 test CPU-seconds`, 78,470 G, the games' groups 38,156 G.

**Not established.** (0) The updated tree's groups-off number: stage 1's audit equality
was taken before 51 commits of the base were merged; none of them adds a process-wide
cache (grepped), and the kept walk's equality was retaken after them. (1) The wall: three runs on a loaded host do not rank, and groups
are long serial units that may pack worse than single tests. (2) Why the coverage
test's own rows differ run to run; it was not a group's doing, since it never runs in
one. (3) libtest runs a filter's tests in name order, so a window that starts before
the kept frame falls back to the last walk's start or to frame 0: on `game:run1149` the
twelve windows walked 26,638 frames where one ascending walk a game is 9,232 and twelve
stand-ups are 42,631. An order the process imposes is not built; the trunk serves the window the kept walk
hands nothing, from its own stand-up. (3a) Whether a window's stand-up and the closing
state's are one trajectory on every game: equal less three fields on run1429's, and
the trunk does not assume it. (3b) A closing state that runs before its game's word
walk (9 of 121 in item 4219's gate) walks whole. (4) `checksum_lines::
ours_at_packet` and `transfer::corpus_records` are process-wide caches over fixtures
that are not `Shared`; their tests are in no group today. (5) The isolated profile
(`2026-10-16-isolated-profile.json`) is stale by about 1,500 tests; a group's memory no
longer reads it, a lone test's still does.

## The rondata library's length (item 4072, Loop 4042)

**What was measured.** The whole gate on `dc1e1fd39` (2026-11-09, `--test-threads 8`,
report `attrition-gate-v93am7t9`): release 49.9 minutes, of which the isolated
`rondata` library is 2,519.1 s for 2,181 tests. Each test's start is its log's birth
time and its end the log's last write (`isolated/rondata/tests/NNNN.log`; the span
reproduces `summary.json`'s 2,519.1 s to the tenth).

- **Occupancy.** 10,004 of the 8 × 2,519.1 = 20,153 slot-seconds held a test: 49.6 %.
- **What a held slot did.** CPU (user + system) 9,965 s against 10,004 s of wall:
  0.996. The tests were computing, not waiting on I/O or the host; the runner's own
  overhead (a test's wall less the budget's `run_seconds`) is 161 s in all, 74 ms a
  test, and admission waited 16.3 s in all, 0.15 s at most.
- **What an idle slot waited on: nothing — the queue was empty.** One test,
  `diff::coverage::every_parsed_field_is_compared_by_the_instrument_or_pinned`, ran
  from second 0 to second 2,519.1: 2,156.6 s user, 254.5 s system, 1,364 MiB. The
  other 2,180 tests held 7,485 s, the last started at second 1,068.6 and ended at
  1,070.5 — 6.99 slots busy beside the coverage pin for the first 1,070 s, then seven
  slots idle for 1,449 s (10,140 slot-seconds).
- **The bound is that one test's serial walk.** It walks 436 windows one after
  another; on 2026-10-15 it walked 61 and ran 202 s alone, the row the timings file
  still carries (`docs/audit/2026-10-15-suite-timings.txt`: `--stale-only` re-times
  only untimed tests, so a test that grew keeps its old row). Each chapter's landing
  adds its window, and the test's isolated ceiling is 3,600 s (`tools/test_runtime.py`,
  Loop 3681): at 2,519 s it was some tens of chapters from being killed.
- **The hypothesis killed.** The park row's estimated-RSS budget does not bound
  anything here: admission waited 16.3 s over 2,202 leases, and for the first
  1,070 s all eight slots were held. Doubling the budget would change no start.
- **The alone-timed sum is stale.** The 2,171 tests the table times sum 5,105 s
  alone; the same tests held 9,995 s of the gate's slots (CPU 9,959 s). The coverage
  pin accounts for 2,317 of the 4,890 s difference; the rest is spread over the
  1,416 tests between 0.5 s and 5 s alone (3,171 s alone, 5,638 s in the gate, CPU
  close to wall), which ran about 1.8× their alone time — under the whole gate's
  verifiers (`RON_VERIFY_*`), at a host load of 3.0–4.8, or grown since timed; this
  gate cannot tell which. So "the work of 2.1 slots" was the stale sum's reading:
  the library's real work is 9,965 CPU-seconds, and its floor on eight slots, fully
  packed, is 1,246 s (20.8 minutes), not 17.

**What moved.** The coverage walk runs on `RON_TEST_CPU` walker threads (default the
host's parallelism, at most four). A walker takes the next run of consecutive windows
of one module, in order, under its own replay prefix batch and recorder, so within a
module a walker's prefix reuse is the serial walk's; the field registrations, mask
words and skipped keys are unions, merged after the walk. Walker threads carry the
test thread's name, which is what the fixture audit records. The isolated runner
reads a profile row's `cpu: k`, reserves k slots in its pool and k CPU slots in the
host budget, and passes `RON_TEST_CPU=k`; the head of the queue starts when its
width fits (first in, first out, so a wide test is never starved). The coverage row
carries `cpu`, and its `elapsed` and `rss_bytes` are re-measured so it sorts first.
Red first: `tools/explore/test_isolated_tests.py`'s `Width` fixture, where the
booked runner gave the wide test one slot (`{'wide': 1}` against `{'wide': 4}`).

**Measured (2026-11-10, this branch, release, the whole gate's `RON_VERIFY_*` set, run as the runner runs a
test under `/usr/bin/time -l` and the shared budget).** Eight walkers: **347.5 s** wall, passed, 2,339.9 s
user + 319.1 s system, 3,109 MB maximum resident (2,409 MiB sampled), 52.65 × 10¹² instructions retired. The
serial walk in the gate retired 52.44 × 10¹² in 2,519.0 s. So the parallel walk does the same work, within
0.4 %: module-grouped prefix reuse lost nothing measurable. The CPU-seconds rose 10 %, which reads as
contention (load 7–16), not work. A four-walker run at a host load of 40 hit the 600 s cap I set and gave no
verdict. The profile row is `cpu: 8`, `elapsed: 347.52` (it sorts first), and `rss_bytes` from this run, which
reserves 3,072 MiB under a 4,608 MiB ceiling. **Projected from this gate's rows** (a projection, not a
measurement): 347.5 s with the pin holding the pool, then the other 7,485 slot-seconds over eight slots in about
936 s, so the library takes about 1,283 s (21.4 minutes) where it took 2,519 s. The release step comes to about
29 minutes and the whole gate about 31, against 49.9 and 52.1.

**What is not established.** The whole-gate number: the library's new length is a
projection from this gate's per-test rows and one measured walk, not a measurement;
the driver's booking gate is the measurement. The walk at four walkers (no verdict). Why the mid-sized tests ran 1.8× their
alone time (verifiers, load, or growth). Whether the walk scales past four walkers
on a quiet host. The rest of the isolated profile is a month stale (876 rows for
2,181 tests; 1,305 reserve the unknown 8 GiB), harmless while admission does not
bind, and not refreshed here. ~~The non-`rondata` binaries (sweeps 387 s, `sim`
64 s, the rest about 10 s) still run after the library, serially; overlapping them
with the library's last minutes is the next scheduling move, worth at most their
7.7 minutes.~~ They ran serially, but on `0e28830d6`'s build before the library, not
after it; they now run beside it: "The release step's lanes (Loop 4042)", next.

## The release step's lanes (Loop 4042)

**What was measured.** The whole gate on `0e28830d6` (2026-11-10, `--test-threads 8`, report
`attrition-gate-7_l8tlgl`, host load 8.0 at the start and 44.6 at the end). I read each binary's span off its
`resource budget timing` receipt in `release-tests.log` and the report files' birth and modification times. The
release step is 1,711 s, from 01:17:04 to 01:45:35:

| span | seconds |
|---|---|
| build (`--no-run`, already built by the guard step) | 2 |
| the binaries Cargo lists **before** the library, one after another: `sweep_a_f` 85.5, `sweep_p_t` 74.0, `sim` 63.6, `sweep_u_z` 175.4, `sweep_g_o` 55.5, the `rondata` bin 0.0 | 453.9 |
| the isolated `rondata` library, 2,183 tests, 10,230 CPU-seconds | 1,250.0 |
| the small binaries after it (`camera_packet`, `camera_sweep`, `render`, `fixed`, `client`, 2.6 s) and the doctests | 5 |

The library's own pool was full. From each test's log (birth to last write, the 4072 method), 9,927 of the
8 × 1,250 slot-seconds held a test, or 99.3 %. Every minute averaged 7.75 to 8.00 busy slots, and so did the last
50 s. The coverage walk ran eight-wide from 0 to 345.7 s. Admission waited 14.7 s over 2,205 leases, 0.1 s at
most. The tail was therefore not where the 4072 section put it: Cargo's artifact order put the sweeps and `sim`
**before** the library on this build. A later build, the scoped gate on `38726faf9`, put them after it. Either
way they ran serially, so the move is the same.

A second gate shows how much of this the verifiers cost. The scoped booking gate on `38726faf9` ran every timed
test without `RON_VERIFY_*` (a scoped gate does not verify). There the library took 609.4 s and 5,172
CPU-seconds, against 1,250.0 s and 10,230 with the verifiers. The sweep and `sim` binaries took about 74 s in all,
against 454. Its release step was 691 s.

**What moved.** `tools/isolated_tests.py`'s `release` now runs two lanes. The first is the isolated library on its
pool, as before. The second runs every other binary one at a time, at the gate's width and under the reservations
`target_budget` already gave them, so the gate holds 8 + 8 of the budget's 20 CPU slots while both run where it
held 8. The second lane starts once the library's head test is running, meaning its log shows libtest's banner or
it has finished, so the eight-wide coverage walk is admitted before an eight-wide sweep can take its slots. Each
binary's output goes to its own log, `isolated/beside/NN-name.log`. The runner prints that log whole, header
first, after the library's block. That way `summarize_tests` keys every verdict and every `FAILED` line to its
own binary.

The runner now refuses two silent outcomes:

- A binary that exits 0 without exactly one `test result:` line is 125.
- If any executable Cargo built has no exit, the step is 125 and the runner names that executable.

Some behaviour is unchanged. A signal stops both lanes and is still 130, and a 137 keeps its own exit. The
doctests run after both lanes. `exit-codes.json` keeps Cargo's order. The lanes' spans are written to
`isolated/lanes.json`, and the step prints them as one line beginning `Release lanes:`, so the booking gate
measures the overlap. `--lane` and `--scope` pass the same skip selection to both lanes, and
`--exclude-package sim` leaves those binaries out of the second lane.

The fixtures are `tools/explore/test_isolated_tests.py`'s `Lanes`. They were red first on the booked runner:

- The first binary started 1.84 s before the library, where the fixture requires it to start after.
- A zero-verdict binary passed: `0 != 125`.
- A cancelled library let a 30 s binary run out its time: 33.5 s against a 10 s bound.

**Projected** (a projection, not a measurement; the booking gate is the measurement):

- **Whole gate, from `0e28830d6`'s rows.** The step becomes the build, the library and the doctests: 2 + 1,250 +
  about 2.5 = **about 1,255 s (20.9 minutes)** against 1,711 (28.5). The binaries beside the library total
  456.5 s, so they finish 794 s before it. Contention is the caveat. The gate now has 16 CPU-bound threads
  runnable on 12 performance and 4 efficiency cores. If every thread advanced at 12/16 while both lanes ran, the
  second lane would last 608 s and cost the library 152 s, for about 1,406 s (23.4 minutes). So the release step
  is projected at 20.9 to 23.4 minutes. Adding the other steps' 3.3 minutes on that gate, the whole gate comes to
  24.2 to 26.7 minutes, against 31.8.
- **Scoped gate with every timed test, from `38726faf9`'s rows.** About 2 + 609 + 2 = 613 s (10.2 minutes)
  against 691 (11.5).

**Item 5344: at most two lane gates in the release step** (item 5343's lever 1(a),
`docs/journal/2026-12-18-item-5343.md`). Over the tranche booked after the pass of 2026-12-17, fourth, a full
lane gate took 12.1 minutes beside fewer than 1.5 other gates and 30.1 beside two or more
(`tools/lane_gates.py --base f6bbf114a`). Under saturation the gates' summed CPU is the throughput, so a third
gate on the host adds wall to all three and finishes none sooner. A lane gate now takes one of two host-wide
flocks (`~/Library/Caches/attrition/lane-release-{0,1}.lock`, `LANE_RELEASE_SLOTS`) before its release step
and frees it after; a third prints `Lane release: waiting, 2 of 2 lane gates hold the release step: <holder>;
<holder>`, polls every 5 s and takes the first slot freed. The wait is outside the step's clock, so
`Gate minutes:` stays the steps' own and the wait has its own `Lane release: waited N s` line. No step,
filter, order or verdict moved: the release step runs the same tests, later. A booking gate takes no slot
(it holds the gate lock), nor does a mock gate or the admission kill switch. **Not measured yet**: what the
cap saves. The first tranche under it is the measure, with `lane_gates.py`'s `beside` column.

**What is not established.**

- **The contention.** No library ran beside a sweep here, so the 12/16 dilation is a bound I chose, not a
  measurement.
- **The host share.** For about eight minutes of a whole gate, the gate holds 16 of 20 CPU slots. A lane gate
  admitted then may wait longer than it did. ~~Nothing here measured those waits.~~ Item 5343 measured them
  (a full lane gate 12.1 minutes beside fewer than 1.5 other gates, 30.1 beside two or more), and item 5344
  caps the lane gates in the release step at two (the paragraph above).
- **Why the verifiers double the library's CPU.** The 609 s gate and the 1,250 s gate also differ in host load
  (26 to 14 against 8 to 44), so not all of the 2× is the verifiers. I did not split it by test.
- **A real run of the new step.** The runner has run only on fixtures and on one real libtest binary: `fixed`,
  13 tests, one verdict read through the shared budget.

## Persistent setup observations

Indexed setup can load the complete source-derived seed sequence, animation
lengths and FrameGuys from `.ron-observations-v1` beside the canonical source.
`RON_SETUP_OBSERVATIONS_DIR` redirects entries; `RON_DISABLE_SETUP_OBSERVATIONS=1`
disables disk reuse while preserving the previous small in-process cache.
Raw-key recording bypasses both observation caches. No comparison verdict,
simulation state, lobby merge or borrowed observation stream is persisted.

The key binds canonical path, logical/stored lengths, held-source mtime and a
fingerprint of parser, codec, index, observation logic and physical/archive I/O.
Finalized-source validation runs before and after use. This retains the existing
metadata boundary; it does not authenticate a source or defeat adversarial edits
that preserve all metadata. Corrupt/stale/incompatible entries fall back to the
original frame/sibling walk. Existing entries are never overwritten or pruned.

The stream contains seeds, animation rows and each ordered clock frame as
separate bounded LZ4 chunks. Duplicate frames and every FrameUnit/Guy field
survive; exhaustive record patterns make added fields a compilation error.
Writing borrows each row, with no whole-sequence clone or encoded buffer.
Reading moves owned observations into Initial. Bounds:32 MiB decoded per chunk,
64 MiB decoder allocation per chunk,100,000 clock frames,512 MiB entry bytes
and512 MiB accumulated observation heap (plus one bounded decoding chunk).
The checksum covers identity, lengths, chunk order and payload; it detects
accidental corruption, not hostile forgeries. Publication explicitly flushes a
create-new temporary file then links it without replacing an existing entry.
Only that invocation's temporary file is removed. Optional write failures leave
source parsing authoritative. The prior8 MiB/32-entry in-process bound is unchanged.

The safe owned-record codec is shared with the parsed oracle. Its source now
participates in both fingerprints; existing oracle generations are retained,
and the move creates a new generation rather than trusting old schema keys.
`RON_VERIFY_SETUP_OBSERVATIONS=1` compares the entire Initial with independently
rebuilt fresh observations. `RON_PROFILE_SETUP_OBSERVATIONS=1` reports disk
hits/misses/publication. Whole original-reader comparisons additionally cover
all87 Golden source entries in fresh processes, with confirmed disk hits.
Source observations remain outside git. See the shared-runner journal for cold,
warm, CPU, RSS and final gate evidence; local setup speedups are not a10× suite
claim. ~~Independent review remains owed.~~ (ruled 2026-11-14: see What stands)


## Third-pair window replay

The group/projectile test visits the same 24 windows in source-pair/ascending
frame order and keeps one movable Built between nonoverlapping windows. It
rebuilds on source identity/horizon changes or overlap. The locally loaded
install and RON tuning remain fixed for the test; no process-global replay is
retained. Source keys include canonical path, length, mtime and optional-trace
presence. Keys are checked again after each window. This is the existing
finalized-fixture metadata boundary, not protection against metadata-preserving
edits. Missing fixtures retain the previous audit/skip behavior.

A pair is built with observations through its largest requested window end.
Correction inputs are consumed by exact current frame in Built::tick; no future
correction is applied early. The seed-qualified sibling merge needs special
care: this claim is differentially established for every current window, not
assumed for arbitrary captures. The disabled path retains original window order,
per-window observation cutoffs and fresh-from-zero replay. The same setup/lobby/
seed identity assertions run whenever a Built is constructed; immutable identical
setup is not rechecked by rebuilding it for every window. All frame/group-dumper,
ammo-field, key, count, presence, difference and unmodelled-field assertions are
unchanged. Every source/trace fixture request is still recorded per window.

`RON_DISABLE_THIRD_PAIR_REUSE=1` selects that reference path. Global
`RON_DISABLE_PREFIX_REUSE` and the existing debug/trace diagnostic environment
switches also disable reuse. `RON_PROFILE_THIRD_PAIR=1` prints setup/tick/window
times and resumed frames. `RON_VERIFY_THIRD_PAIR_REUSE=1` additionally rebuilds
each window with its original cutoff and ticks from zero. At every compared
frame it checks exact seed/clock input prefixes and the complete Built Debug
value representation, including full Sim, maps, notes, RNG history and correction
state. Future input arrays are temporarily moved out and restored; no state hash
or selected-field projection is used. Existing Debug semantics (including
nonsemantic order-head identity normalization) apply. This audit intentionally
costs extra CPU/memory and is not the normal execution mode.

Focused tests reject incompatible identities, horizon changes and overlap;
mutation killers cover RNG state, draw history, object maps, notes, seed order,
clock omission and site history. Performance and final gate verdict are recorded
in `docs/journal/2026-10-16-third-pair-replay.md`. ~~Independent review remains owed;~~ (ruled 2026-11-14: see What stands);
no simulation behavior, fidelity pin or value floor is intentionally changed.

Measured third-pair result:24 windows/360 compared frames,256890→23016 ticks;
36.65–38.29→4.97–4.99CPU seconds and3.37–4.26→0.74–0.76GiB peak RSS in two
alternating warm repeats. A four-suite/eight-test sample falls481.34→326.81CPU
seconds and18503→11896MiB sampled tree RSS, while elapsed remains52.4→52.3s.
Coverage is its remaining critical path. Full release ran with one helper-ledger
registration omission; the four-line correction and all affected checks passed
under the documented combined-validation rule. The original gate exit remains1.
See `docs/audit/2026-10-16-third-pair-replay.json` and the journal for the exact
validation scope; this is not a10× full-suite claim.

## Repeated live-unit/radius scans: measured and rejected

The scoped compact-body and bounded-candidate experiments preserved full
replay diagnostics and fixture multisets, but complete isolated suite time/CPU
were flat:165.18→165.57 seconds,1,190.57→1,191.85 CPU seconds. Four/six-suite
samples saved only1.1%/1.6% CPU, with elapsed flat. The simpler axis-only control
also failed to improve coverage CPU. Production simulation and tests remain
unchanged. The negative result and a reproducible candidate patch are retained
in the [radius journal](journal/2026-10-16-radius-scans.md). No memory or10×
improvement is claimed. Next: profile repeated setup/replay across Golden and
harness tests, which together consume about560 of1,191 isolated CPU seconds;
module totals alone do not identify their internal bottleneck.

## Validation entry points and different revisions

All release-gate modes now use shared admission for every phase. Complete,
worker and scoped gates default to isolated test execution. `--combined` keeps
an executable reference; its wide-run ceiling is now32 GiB under the shared
budget rather than the historical40 GiB. Gate selection, widening, missing
fixture rejection and lane failure classification are unchanged. Compiler jobs
are capped at8. Standalone `tools/guard.sh` joins the same budget, and a gate marks
its admitted guard child. `guard.sh --pregate` is a lane's before its gate (the last section).

Use `zsh tools/check.sh test -p sim FILTER` (or `build`, `check`, `clippy`, `run`)
for standalone Cargo work. It preserves Cargo arguments, sets2 default test
threads and8 compiler jobs, and reserves8 CPU slots/32 GiB. Raw `cargo`, native
test binaries and old worktrees still bypass cooperation; the emulator's parallel pools under `tools/recomp/` joined
it on 2026-12-21 (`resource_budget.fanout`, the last section); this is not a kernel
CPU quota or interception of arbitrary commands. Do not wrap a gate/guard/isolated
dispatcher in another whole-budget reservation. No cache of test verdicts or
shared target directory is introduced. Different revisions run their own binaries.
`check.sh test` alone passes `--test-count-timeout` (item 3974: the whole
rondata lib was killed at the fixed 1800 s, `third_pair::run661`): the
execution timeout is 2 s times the timed tests its Cargo arguments select in
the lane gate's timings file (`release_gate.TIMINGS`; libtest's filters,
`--exact` and `--skip`; another package selects none), 1800 s the floor, and
the budget prints the figure. The whole lib reads 2,108 timed tests, 4,216 s;
a one-test filter keeps 1800. The gate, guard and isolated runner pass no flag.

Every gate phase now retains a log. Supervisors print a JSON timing receipt
separating shared-admission wait from admitted execution (including launch and
cleanup). Isolated per-test rows retain that receipt alongside CPU/RSS. Neither
wait time nor execution wall time is CPU time. The existing fixed policy and
opportunistic admission remain; fairness and short-guard priority are not promised.
Conservative compilation reservations can increase waiting. Measure the queue
before changing budgets or adding priorities. See the
[workflow journal](journal/2026-10-16-validation-workflow.md) for adoption limits,
crate-boundary findings and the required-fixture gate verdict.

### Reading a gate log (item 5275)

A step counts as run even if it fails. In a wrapper log only the last line
can supply the runner's exit. A nonzero exit prevents green even when all
steps ran and the release tests passed. The three stop codes retain their
own verdict. For stopped and unfinished runs the table discards nested
test receipts, including load and failure names.

The JSON table distinguishes zero missing fixtures from an unknown count.
It accepts one audit between the previous and final step receipts when the
final receipt reached release. The text table shows positive missing counts
beside the verdict. A successful non-strict gate can have missing fixtures.
The archive tool reads the same receipt and requires an explicit commit,
a recorded start, positive requests and zero missing fixtures. A start
estimated from elapsed minutes or a file timestamp cannot prove that a
gate began after an archive move. See the [log comparison](journal/2026-12-15-item-5275.md).

The last attempted step contributes its duration even if later steps
never ran. The table reads the measured prefix of the last timing line
in the final step block and uses the sum only when there is no recorded
start. Append `branch gate exit N` as a separate last line after a direct
run, using the process's actual exit status.
This line cannot close a wrapper log or make a branch eligible for push
through the wrapper. See the [timing differential](journal/2026-12-16-item-5277.md).

The offline tests label simulated gate and Cargo output with `[mock gate]`.
The label keeps diagnostics in the log while reserving the start of the
line for the real gate's receipts. It applies outside the tests' own
captures. The byte-copy test verifies the raw echo against the file
before printing a labelled copy. See the [log comparison](journal/2026-12-16-item-5287.md).

For a direct booking log opening with `Gate pid:`, a second gate PID
(including a labelled PID after a unittest name) or the offline
supervisor's summary means the reader needs a terminal status.
Until then it reports `unfinished` and withholds step and audit data. The
summary separates offline test output from the outer run. A branch exit
alone cannot validate a mock success before that boundary. Older runs with
the runner's `gate exit N` retain their receipts, including those predating
the offline summary. Lane logs and plain historical excerpts keep their
existing completion rules. See [the 35 interruptions](journal/2026-12-16-item-5283.md).

In a red gate with steps beside the release step, `Step stopped: <step>` is a step another's red ended, and
names the file of what it had said where there is one; `Step not begun: <step>` is one whose command was never
started, and what was said ahead of it, a lane's wait for its slot, is above the line. A step that ended is
printed whole and has neither. See [item 5801](journal/2027-01-01-item-5801.md).

### Matching a fixture report to a gate (item 5276)

The gate prints the SHA-256 of the exact bytes written to
`fixture-coverage.json`. The log reader takes the digest from the same
block as the audit. Duplicate or malformed digests leave the counts visible
but disqualify the file for archive work. Before planning or moving files,
`archive_reap.py` checks the digest and reads the same bytes. It checks
that each unique fixture has positive requests and no misses, that the
row totals agree with the JSON and the log, and that the report references
runs under the chosen archive root. An unreadable or blank queue stops
both commands before the archive walk.

For historical logs without a digest, an alternate copy must match the
original if still available. If the original is gone the tool warns that
only the request count links the copy to the log. The separate proof for
deletion remains the later whole gate's log. See the
[report comparison](journal/2026-12-16-item-5276.md).

### Comparing raw audits (item 5278)

Use `python3 tools/suite_groups.py --audit A B --exact` for two reports
that should cover the same readers. For each test name (including
`unnamed`), the key is the fixture name and whether it was present.
File order, request order and process boundaries do not matter. A changed
count or a reader seen by just one audit exits 1. An empty audit,
a malformed request, an unterminated row or a saved count-only JSON
file exits 2. Either directory can be the report or its `fixture-requests`.

Exit 0 means the observed request multisets agree. Both can be incomplete.
Keep the required-fixture gate and its separate test summary. Tests that
make no requests are invisible to the comparison. The default comparison
continues to compare request counts for common readers across different
suites. See [the two controlled differences](journal/2026-12-16-item-5278.md).

### Release failures and incomplete reports (item 5279)

The release step attempts both reports independently. A malformed audit
row identifies the file and line. No requests means coverage is unobserved.
If one report fails, check the other for results already written by the
child. A report error stops a successful child from advancing and preserves
an existing child failure, including a cargo 101 under lane review.

In either JSON file, `release_completed` describes the child's successful
exit. A zero exit with a named failure, a positive failed count or a
`FAILED` binary still stops the gate before the clock. See the
[controlled failures and replay checks](journal/2026-12-16-item-5279.md).

### Accounting for failed binaries (item 5280)

Each release heading opens one test result. Failed names must be distinct
within it, their count must match the failed total and the verdict must
agree. A second heading cannot finish the first, even for the same crate.
When Cargo prints a failed target count it must also agree. A discrepancy
adds `inconsistencies` to `test-summary.json` and stops the release step.
The gate only considers a paperwork exception on consistent evidence.

The isolated runner keeps all exits in Cargo order with the aggregate
doctest exit last. An infrastructure failure takes priority over test
exit 101. When the isolated directory exists the gate pairs
`targets.json` with `exit-codes.json`, moves the rondata library first
to match the log, then checks names and exits against binary results.
See [the failure probes](journal/2026-12-16-item-5280.md).

### Verifying merge pins (item 5282)

Cargo treats the merge-pin substrings as alternatives. Before release the
gate reads `merge-pins.log` and requires a passing name for **each** filter.
One name may satisfy several. Ignored tests count toward the total and
cannot satisfy a filter. The rondata library heading, selected count,
distinct names and final totals must agree. A long-running notice needs a
subsequent result. This check cannot detect an omitted member of a group
if another member passed and all printed counts agree. See the
[controlled omissions and full-set comparison](journal/2026-12-16-item-5282.md).

### Queue history reads

The ledger guard reads every historical QUEUE body through one streaming
`git cat-file --batch` child, and the parked file's last revision once
(`docs/DECISIONS.md` entry 125; its whole history until 2026-11-12), with a child-local 16 MiB delta cache.
History order and all accounting checks remain unchanged; no verdicts are cached.
On the measured 2,208-body history this reduces wall30.10→2.13s and CPU27.47→2.08s,
with peak RSS50.03→55.38MiB. An exhaustive body comparison against the original
reader and authored deletion failures are recorded in the
[workflow journal](journal/2026-10-16-validation-workflow.md). This is a guard
component improvement, not a measured 10× complete gate.

The default full required-fixture gate passed on `980efbd5`:271.25s wall,
1509.62 CPU seconds,8169MiB sampled tree peak; fixed13/rondata890/sim2586/doctests3
pass,6 unchanged ignored. Exact3276 fixture requests and ordered rondata test
manifest match the reference. The earlier combined gate took427.11s/1438.50CPU/
8089MiB: wall improves with the default executor, while CPU and memory do not.
This is not a new replay speedup or a 10× full-suite result. Warm standalone guard
execution is27.98→4.29s. See the workflow journal for attribution and review limits.

## Incremental release builds

The release profile now uses incremental compilation and256 code-generation
units, retaining optimization level3 and overflow checks. Two small-edit samples
reduce test-only rebuild wall25–26→16–17s/CPU103–108→20s, and sim-edit rebuild
wall44–47→19s/CPU277–289→108–109s. Build memory also falls in those samples.
This adds roughly1.7GiB of local compiler cache in the measured target; fresh
worktrees pay the initial build. No test verdicts or mutable replays are cached,
and no cross-worktree cache hit is assumed. Larger edits may invalidate more work.
The8-test runtime screen retains all458 fixture requests and shows no regression;
the full required-fixture gate passes on `b8494d23`. Whole gate266.23s/1463.74CPU/
9028MiB versus prior271.25s/1509.62CPU/8169MiB: runtime tree peak increases10.5%,
so no full-suite memory reduction is claimed. Exact tests and3276 fixture requests
are retained. See [build journal](journal/2026-10-16-build-invalidation.md)
and [audit](audit/2026-10-16-build-invalidation.json). Reference compiler settings:
`CARGO_INCREMENTAL=0 CARGO_PROFILE_RELEASE_CODEGEN_UNITS=16`.

## Sweep test partitions

Independent sweep tests now compile in four alphabetical integration targets:
`sweep_a_f`, `sweep_g_o`, `sweep_p_t`, `sweep_u_z`. All736 extracted tests retain
their exact names, original bodies and source paths;1850 other sim tests remain
in the library, preserving2586 total. Shared oracle/install helpers are unchanged.
The sweep generator routes new independent tests; normal guards reject missing,
duplicate or incorrectly mounted registrations. A sweep edit measured21.95→2.21–2.78s,
CPU103.49→2.76–2.83s, sampled build peak1971→212–268MiB. This is8–10× for that
rebuild, not a full-suite10×. Complete required-fixture gate passes on `69e343a3`:
262.15s/1443.50CPU/8360MiB sampled tree. All tests and3276 fixture requests are
preserved; full-suite execution is roughly flat.

Use `zsh tools/check.sh test -p sim --release FILTER` for cross-target selection,
or add `--test sweep_u_z` for a known partition. `--lib` no longer includes these
sweeps and is not a complete sim suite. The release gate still discovers/runs
all targets and applies the same exact filters. See the
[family journal](journal/2026-10-16-test-families.md) and
[audit](audit/2026-10-16-test-families.json) for evidence and limitations.

### Public-API extension

A compiler-checked follow-up moves196 more unchanged sweeps into the same four
partitions via test-only re-exports of the existing public sim API. No production
APIs are widened. Sim totals remain2586: library1654, partitions251/270/190/221.
New generated `crate::` tests still start conservatively in the library; manual
promotion requires compilation. The guard requires the public API bridge where
used, while Rust rejects private access. Regeneration retains ownership.
The newly extracted corner-tile edit measures14.37→2.47s, CPU16.59→13.98–14.00s,
sampled build memory1071→400–404MiB; an existing independent sweep edit remains
2.15s/2.76CPU/229MiB. Full required-fixture gate passes on `f4e683b6`:
255.00s/1396.42CPU/8369MiB; all tests and3276 fixture requests retained. See the
[public-API journal](journal/2026-10-16-public-sweeps.md) and
[audit](audit/2026-10-16-public-sweeps.json). No whole-suite gain claimed.

### The emulator rows cache (2026-10-19)

`emu_rows` caches each script's rows under `~/Library/Caches/attrition/emu-cache/` (results under 16 MiB, `RON_EMU_CACHE_MAX_BYTES`; the 136 largest sweeps' rows were 20 GiB after one gate and run uncached), keyed on the
inputs' SHA-256s (`docs/EMULATOR.md` §1.1). Measured on two real sweeps, debug,
`RON_INSTALL` set, `uv` already warm, `zsh tools/check.sh test -p sim --
sweep::wall_update_local_seen sweep::object_is_peasant`: the first run (empty
cache, both scripts run and written) took 1.96 s (`object_is_peasant`, library
binary) and 1.46 s (`wall_update_local_seen`, `sweep_u_z`), 5.01 s of budgeted
run; the second (two hits) 0.49 s and 0.64 s, 1.55 s of budgeted run. What a
hit still costs is one debug-build SHA-256 of the 9.9 MB executable per test
binary (memoized for the process), so the saving grows with the number of
sweeps a binary runs. The whole gate sets `RON_VERIFY_EMU`, so it runs every
script as before and gains nothing there; every other run takes the hits.

## Golden replay case modules

The211 golden test bodies now live in ten chapter-based child modules, called
once by wrappers retaining every original `diff::golden::*` test name. Helpers,
private APIs, compared recorder, fixture audit and runner remain shared in the
same rondata crate. All original bodies are byte-identical; no profiles, filters,
assertions or expected values change. Add a new case to its chapter module and
add a same-named `#[test]` wrapper in `diff/golden.rs`; registration checks reject
missing, duplicate, orphan and misdirected cases. Rebuild measurements show
setup-case edits10.27→3.01–3.12s/CPU24.22→3.66–3.69s and a case in the largest
chapter group10.44→4.38s/CPU24.57→6.42s. Shared-helper CPU stays roughly flat.
Combined validation after the complete required-fixture run: three source-scanner
failures corrected and retested, all original checks/3276 fixture requests retained.
One source-guard test added. Final corrected case builds are2.99s/3.50CPU/818MiB
and4.35s/6.35CPU/803MiB. The original gate exited1; no full-gate speedup claimed.
Source guards reconstruct the bodies from the frozen checkout. See the
[replay-boundary journal](journal/2026-10-16-replay-boundary.md) and
[audit](audit/2026-10-16-replay-boundary.json).

## Harness replay case modules

Eighty-five ordinary harness test bodies now use nine source groups beneath
`diff/harness/tests/`, with original wrappers and attributes in `harness.rs`.
An inner module keeps every original body byte, including string indentation.
Shared widening helpers stay in the parent. Names, fixture labels, comparison
coverage, profiles and runner selection remain unchanged. Nested source guards
reconstruct the original logical bodies; registration guards reject missing,
duplicate and misdirected cases. Add tests with a same-named wrapper and body.

The measured run57 diagnostic edit rebuild goes19.52→15.30s, CPU52.64→20.95s,
sampled tree1566→1209MiB. Seventeen and85 groups do not materially beat nine.
This reduces build pressure; no shared-helper, concurrent-worktree or whole-suite
speedup is inferred. The complete required-fixture gate passes on `5491fe87`:
271.28s/1472.54CPU/8864MiB,892 rondata and2586 sim tests, exact3276 fixture
requests retained. Whole-gate cost rises versus the previous successful run;
this is a rebuild improvement, not a suite-runtime gain. See the [harness journal](journal/2026-10-16-harness-boundary.md) and
[audit](audit/2026-10-16-harness-boundary.json). ~~Independent review remains owed.~~ (ruled 2026-11-14: see What stands)

## Golden near and East Indies observation reuse

Chapter two near reads indexed frame-plus-sibling spans through the original
parser. East Indies uses bounded setup and persistent frame/group/leader/region
observations, with region mode included in cache identity. Every simulation tick
and comparison still runs. Optional `RON_VERIFY_EAST_REUSE` compares complete
reports and setup; `RON_VERIFY_GOLDEN_NEAR` compares each near map. Existing
`RON_VERIFY_ORACLE` and `RON_VERIFY_GOLDEN_SETUP` audit underlying observations.
`RON_DISABLE_EAST_REUSE` and `RON_DISABLE_GOLDEN_NEAR_INDEX` retain raw fallbacks.
The oracle schema change requires one-time repopulation; old caches are preserved.

All45 affected replay tests pass differential auditing. Two new guards fail under
intentional faults and pass after restoration. Local baseline→warm examples:
near10.60→0.59s,1410→398MiB RSS; run2277.63→1.95s,381→256MiB;
run2994.48→2.11s,384→262MiB. Full required-fixture gate passes on `55793bfc`: 894
rondata and2586 sim tests; original3276 fixture requests retained. Complete warm
rondata161.22→145.58s, CPU1158.05→1037.78 (about10% lower); sampled tree8186MiB.
Schema repopulation makes the gate rondata phase165.20s/1185.64CPU. Whole-suite
10×, sub-minute/sub-GiB and concurrent-agent capacity remain unproven.
See [journal](journal/2026-10-16-golden-replay.md) and
[audit](audit/2026-10-16-golden-replay.json). ~~Independent review remains owed.~~ (ruled 2026-11-14: see What stands)

## Golden civilian observations

Civilian widening now optionally decodes persistent near, cycle/visibility,
world-plane, goods and ammunition observations alongside the existing frame,
leader and pool records. Every simulation tick and comparison still runs.
Ammunition inclusion is part of cache identity; civilian reader source is hashed.
`RON_DISABLE_GOLDEN_ORACLE` retains eager parsing; existing raw-reader opt-outs
and whole-report audit flags remain effective. Raw-key coverage bypasses caches.

All72 affected cases pass complete civilian/pool differential auditing. Three
new guards cover values, bounded codecs and cache-mode separation; deliberate
faults fail. Warm chapter36 improves8.89→1.72s/CPU8.22→1.67; memory765→763MiB.
First-use cost rises to12.21s/1141MiB; this is not a cold-cache memory saving.
Full required-fixture gate passes on `571c0298`;897 rondata and2586 sim tests,
exact3276 fixture requests preserved. A second72-case audit verifies persisted
decodes against raw readers. Complete warm rondata145.58→134.05s,
CPU1037.78→934.29; golden CPU283.12→164.85. Sampled tree memory rises8186→8541MiB;
no aggregate memory improvement is claimed. Whole-suite10× remains unmet. See
[journal](journal/2026-10-16-golden-civilian.md) and
[audit](audit/2026-10-16-golden-civilian.json). ~~Independent review remains owed.~~ (ruled 2026-11-14: see What stands)

## Bounded whole-capture consumers

City goods/trade, run56 figures and two animal tests now consume bounded setup
and indexed frames. Every original tick/comparison remains; adjacency follows
positions within each file, including duplicate/gap/empty frames. Figure bodies
retain frame-minus-one, first nonempty duplicate and last nonempty position.
`RON_DISABLE_WHOLE_CAPTURE` selects eager parsing; `RON_VERIFY_WHOLE_CAPTURE`
compares full observations with original parsing. Two fault-tested guards added.
Local OS RSS falls2131→398MiB,2053→206MiB and2030→22MiB; four competing copies
of these four tests use28853→1265MiB sampled tree, wall7.54→5.16s andCPU50.26→41.64s.
This selected pressure experiment is not four complete suites. Full required-fixture
gate passes on `d68ee904`:899 rondata/2586 sim; exact3276 requests retained.
Complete warm suite134.05→132.21s, CPU934.29→924.28s; sampled tree8541→7184MiB
(16% lower). Whole-suite10× remains unmet. See [journal](journal/2026-10-17-whole-capture.md)
and [audit](audit/2026-10-17-whole-capture.json). ~~Independent review remains owed.~~ (ruled 2026-11-14: see What stands)

## Bounded world and harness consumers

Five world/harness tests use bounded sibling setup; farm/fog readers stream
positional frame-plus-sibling spans and run69 uses the existing indexed replay.
All comparison/tick/floor assertions remain. Complete Initial/observation/Report
audits agree, and deliberate truncation faults fail. Forced failure-artifact
replay reproduces the complete report. Local RSS1790–1924→394–436MiB.
Four competing copies of these five tests: sampled memory26769→1840MiB,
wall7.94→4.46s, CPU58.88→25.35s. This is a subset, not four full suites.
Full required-fixture gate passes on `7deda699`:900 rondata/2586 sim and exact3276
fixture requests retained. Complete warm suite132.21→132.86s, CPU924.28→923.69;
sampled peak7184→7813MiB (no full-suite memory win). Nearby original-binary control:
133.53s/930.32CPU/7384MiB. Whole-suite10× remains unmet. See
[journal](journal/2026-10-17-world-harness.md) and
[audit](audit/2026-10-17-world-harness.json). ~~Independent review remains owed.~~ (ruled 2026-11-14: see What stands)

## Trial terms (2026-10-17, DECISIONS 75)

The branch above is on trial for the thirty-eighth tranche, adapted at four
points: the host budget is 32 CPU slots and 96 GiB in `resources-v2` (three
heavy phases coexist; the budget bites on a fourth) — **20 slots in
`resources-v3` since the fortieth steer** (DECISIONS 78: at 32, five lanes'
gates all ran at half speed and the door never waited; a booking gate and
three lane gates fit, the fourth queues); `tools/guard.sh` reserves
2 slots / 4 GiB (3 GiB measured) under a 16 GiB ceiling — its draw, measured at item 5357: 1.00 to
1.33 cores on the mean over cold, warm and edited debug builds, never more than three `rustc` at once
under `CARGO_BUILD_JOBS=8`, 3,704 MiB sampled peak cold; a test the committed profile does not
know reserves 8 GiB under a 32 GiB ceiling; the whole gate sets
`RON_VERIFY_ORACLE=1` and `RON_VERIFY_SETUP_OBSERVATIONS=1`. Every gate ends
with an `Admission wait:` line and writes `admission.json` to its report — the
seconds its leases waited, summed over the receipts its logs carry. The kill
switch is `touch ~/Library/Caches/attrition/admission-off` (every worktree at
once) or `RON_NO_ADMISSION=1` (one process): admission is skipped, the
ceilings and the timeout stay, and the receipt says `"admission": "off"`.
The caches' schema is a hand-listed `include_str!` hash, complete on this day
and guarded by nothing; the verifiers on the whole gate are the check until a
whole-tree hash replaces the list. Cache files beside the captures are never
pruned; about 1.3 GB stood under `~/ron-golden` at adoption.

**The verdict (the thirty-eighth pass, DECISIONS 76).** Waiting a landing
32.0 minutes over the tranche's first twenty and 35.2 over its twenty-three,
against 36.5; the admission waited 2 to 41 s a gate, about three minutes
summed over the tranche. Both low: the admission stays, and the clause in
`CLAUDE.md` reads so. The branch's own measure on this tree:
`diff::coverage::every_parsed_field_is_compared_by_the_instrument_or_pinned`
alone ran 38.5 s at 2.42 GB maximum resident (`/usr/bin/time -l`,
2026-10-17) against 199.8 s and 2.70 GB on 2026-10-15 (Loop 2763, closed).
The budget sampler skips a slot whose owner record it cannot read for one
sample instead of raising (Loop 2788); the trial's one admission failure was
the probe race fixed at `a8883529`.

## Streaming checksums, tick caches, and fast-test batching (2026-12-15, `neon/gate-performance`)

Four passes by Gemini 4 Neon (Antigravity CLI), settled by `steer` (see
[journal](journal/2026-12-15-neon-gate-performance.md)):

- **Pass 1 (`d318bdc24`, `f1c07a480`, settled at `f90441198`):** zero-allocation
  streaming Adler-32 checksum walkers across all twelve state lines (materializing
  `Range` buffers only on a first mismatch), `trace_phases` disabled during
  scoring walks, and O(1) incremental `hero_index`, `wonder_index`, and
  `object_slots` tick caches in `Sim` alongside early exits in `process_healing`
  and `patriot_repair`. Row 45 standalone (24,001 states, all 12 lines) dropped
  **294.67 → 56.83 s** (5.19×, 110.8 → 101.6 MB RSS, 24,001/24,001 exact). On a
  quiet host (`gate-neon-1215.log` vs `gate-pass-1214.log`, `tools/gate_run.sh`,
  8 test threads, required fixtures, 271,147 fixture requests, 0 missing), the
  whole gate fell **66.5 → 37.6 minutes**, release step **58.4 → 27.4 minutes**,
  guard **7.3 minutes**, offline **1.4 minutes**; `Parity:` and all pins unmoved.
- **Pass 2:** `Sim::setup()` invalidates all three tick caches and
  `our_builds_adler` matches `state::adlers`'s `-1` unpieced-building default;
  `Sim::astar_path` replaces per-node `BTreeMap`s with a `BinaryHeap` +
  open-addressed `MetricTable` preserving exact LIFO tie-breaking (`min f`,
  `max seq`); `collide::spiral_slice` caches `r <= 7`; `gamelog::Arena` pools up
  to two chunks per slab per thread; `compared` uses `FxHasher` and `leader`
  avoids `format!` index strings; `Loaded::install_into` installs the combat
  table before adding types; `diff::game_end` and `free::ages` reserve their
  `RON_TEST_CPU` widths (`cpu: 8` and `cpu: 4`) in
  `2026-10-16-isolated-profile.json`; `tools/suite_groups.py --batch-solo`
  chunks fast ungrouped tests into module batches (`400` groups holding `2,977`
  tests with `2 × max(member RSS)` reservations); `tools/guard.sh --built`
  threads follow `phase_budget`; and `tools/resource_budget.py` raises
  `RLIMIT_NOFILE` automatically for `--drain` leases. Standalone piece timings:
  `diff::game_end` **261.1 → 82.0 s**, `free::ages` **140.3 → 34.1 s**,
  `lobby::tests::the_page_starts_every_lobby_on_disk` **121.8 → 88.68 s**
  (RSS **1.86 → 0.62 GB**), `diff::coverage` under `RON_VERIFY_ORACLE=1` (cold)
  **259.5 → 222.8 s**. On the whole required-fixture gate
  (`gate-neon-pass2b-1215.log` on `0bd3a3614`, 8 threads, shared host under
  heavy load `20.6 → 11.0` with 3 commander lanes and 2 Wine traces): **7,940 of
  7,941 tests passed** (269,265 fixture requests, 0 missing; all 224 parity
  games held under the `BinaryHeap` A\* pathfinder), leases dropped **2,012 →
  564**, unique `rondata` processes **~1,975 → 528**, `sum proc elapsed`
  **10,241.8 → 5,412.9 s** (`sum cpu` **7,370.8 s**), `guard` **7.3 → 4.5 min**,
  `release` **27.0 min** under contention (`diff::coverage` **2,082.7 → 1,919.1
  CPU s**, `diff::game_end` **858.7 → 801.2 CPU s**). The sole failure was a
  memcap kill on `free::ages` (`3871 / 3840 MiB`) from underestimating its new
  profile `rss_bytes`; raising that row to 5.0 GiB (`5120 / 7680 MiB`) passed
  `free::ages` in **33.58 s** (`4,394 MiB` peak) and the unreached `clock` step
  under `--drain` (`p99 17.669 ms`, `314 MiB` peak) with all guards green
  (combined validation; quiet-host whole gate owed at `steer` settlement).
- **Pass 3 (`4af2a4eb7` → merged `origin/worktree-replan-pdb` at `37ad99dd4`):**
  refreshed `2026-10-16-isolated-profile.json` with all 111 unprofiled solo
  tests from Pass 2b (`total = 989`, freeing ~60 GiB of 8 GiB fallback
  reservations across all 27 `diff::held_*` batteries); generalized
  `tools/offline_tests.py` to dynamic `--jobs 1..8` and wired `--jobs 6` into
  `release_gate.py` (**86–120 → 50.86 s**, 1,315 tests); added
  `[profile.dev.package.{flate2,miniz_oxide,crc32fast}] opt-level = 3` cutting
  debug `sim --lib` (`guard.sh --built`) **108.37 → 70.17 s** (−35%); and
  optimized `Sim::tick` + checksum hot loops (dense per-leader tick slot tables,
  batched `WorldOutput` cells/blocks Adler hashing, flat-triangle `World::data_z`
  fast path, open-addressed `PieceCache` + gaia type bounds, stack collision
  scratch, persistent `SearchHeap`/`MetricTable` in `path::Search`, cached
  `"Aircraft Carrier"` `TypeId`, owner-bucketed territory bounding-box checks,
  single-pass `scholar_militia`, and dense per-player `build_pieces_vec`). Row
  45+65 standalone (38,512 states, all 12 lines, `RON_REQUIRE_FIXTURES=1`)
  dropped **122.90 → 76.26 s** (−38.0% / 1.61×, exact `24001/24001` &
  `14511/14511`). Whole required-fixture gate (`gate-neon-pass3-1215.log` on
  `37ad99dd4`, 8 threads, shared host load `8.2 → 13.3` with a live Wine trace,
  after ~18 min initial `gate-run.lock` wait): **`gate exit 0`**, **9 of 9
  steps green** in **28.7 minutes** (`pins 0.0`, `offline 0.5`, `clippy 0.4`,
  `fmt 0.1`, `survey 0.2`, `guard 4.0`, `merge pins 0.5`, `release 22.8`,
  `clock 0.2` green beside load in `10.59 s`; **7,952 / 7,952 tests passed**,
  **269,545 fixture requests, 0 missing**; `Admission wait: 17.6 s over 568
  leases, longest 3.8 s`; `rondata` `sum proc elapsed` **4,088.8 s**, `sum cpu`
  **7,370.8 → 5,741.1 s** / −22.1%, `diff::coverage` **1,685.5 CPU s**,
  `diff::game_end` **548.2 CPU s**, `free::ages` **28.6 s** wall / `4,078 MiB`).
- **Pass 4 (`adc911af1` → merged `origin/worktree-replan-pdb` at `b46be62d6`):**
  byte-native `gamelog::{fill, index_tail}` + chunk-slice/precheck
  `Block::{named, indexed_fields}` + `Arena::from_pool()` in `Log::parse` +
  bounded 32 MiB thread-local frame scratch buffer
  (`IndexedCapture::with_frame_text` / `with_frame_and_siblings_text`); `u64` +
  `round64` fast paths in `Single`; bit-exact clamped single-vertex
  `find_closest_coordinfo` (25× fewer evaluations per coastal cell);
  `RON_TEST_CPU`-parallelized `lobby::tests::the_page_starts_every_lobby_on_disk`
  (`cpu: 4`, `5.0 GiB` in `2026-10-16-isolated-profile.json`); O(log B)
  `by_cell` + O(1) `building_holding` in `SimFindBuilds`; and reused/filtered
  `Sim::guys_inc_time`. Standalone: `lobby` **117.9 → 18.33 s wall (6.43×)** /
  **110.3 → 69.16 CPU s (−37.3%)**, `diff::coverage` (cold oracle cache,
  `RON_VERIFY_ORACLE=1`) **232.5 → 209.43 s wall** / **1,685.5 → 1,601.11 CPU s**
  (page reclaims **41.67M → 29.98M**, −28.0%), Row 45+65 **69.35 → 66.31 s**.
  Whole required-fixture gate (`gate-neon-pass4b-1215.log` on `b46be62d6`, 8
  threads, shared host load `14.0 → 24.4`, `Admission wait: 969.5 s over 568
  leases, longest 355.5 s`, warm build from interrupted `gate-neon-pass4-1215.log`):
  **`gate exit 0`**, **9 of 9 steps green** in **24.9 minutes** (`pins 0.0`,
  `offline 0.5`, `clippy 0.0`, `fmt 0.1`, `survey 0.1`, `guard 2.0`, `merge pins
  0.6`, `release 21.4`, `clock 0.2` green beside load in `10.20 s`; **7,954 /
  7,954 tests passed**, **269,688 fixture requests, 0 missing**; `rondata`
  `sum proc elapsed` **4,088.8 → 3,655.8 s**, `sum cpu` **5,741.1 → 5,561.8 s**,
  `diff::game_end` **510.8 CPU s**, `lobby` **24.7 s** wall / `2,524 MiB`,
  `free::ages` **29.6 s** wall / `4,858 MiB`).

## One row a test, and tier 1 at a booking gate (2026-12-16, `neon/gate-performance`; DECISIONS 189 §2)

**One row a test.** The sixteenth to the twenty-eighth scored two to eight
games in one `#[test]`, so the slowest test of the suite was a pair of Huge
games walked one after the other while cores stood idle. Each is now one
row (`the_<ordinal>_held_out_games_score_as_pinned_row_<N>`), the same
helper on the same row index; the twenty-ninth followed at the pass. 59
score tests became 127 and nothing a gate proves changed: the pass's
drift step ran them all green in 381 s where the 59 took 362. The suite's
file reads 13,223 s over 3,193 tests, from 24,205 over 3,118, most of the
fall being figures taken before the streaming checksums and never
re-timed.

**Tier 1.** A scoped gate that widens ran every timed test, the 224 closed
games among them, on every merge that touched the sim. `release_gate.py
--tier 1` leaves the closed batteries' score tests
(`TIER1_CLOSED_HELD_OUT_PREFIXES`) to the next whole gate and keeps
everything else: every test that is not a battery's score, the batteries
kept by name (`TIER1_KEPT_HELD_OUT_MODULES`: the open one and the first
whose human fights) and five anchors (`TIER1_CORE_HELD_OUT`).
`gate_run.sh` gives a scoped gate the tier unless it names one. A whole
gate takes no tier.

| gate | scope | minutes | release | host load |
|---|---|---|---|---|
| `gate-book-5273` | scoped, widened, every timed test | 18.6 | 14.5 | 5.3 → 15.5 |
| `gate-book-5274` | scoped, widened, every timed test | 18.3 | 13.6 | 6.8 → 8.8 |
| `gate-tier1-measure-1216b` | scoped, tier 1, 105 score tests left | 13.8 | 9.8 | 3.2 → 9.1 |

One measure, on the pass's own commit and a quiet host: 4.5 minutes off a
booking gate, not the fifteen the branch's note estimated. The release
step still took 9.8 minutes with the load under 10 on 16 cores, and the
guard step 2.3; what holds the release step there is not measured.

**What it costs.** A regression in a closed battery is not seen at the
merge that makes it. It is seen at the drain's whole gate, at most a
tranche later, and found by bisecting the tranche's merges on that row's
test alone.

**What holds the lists.** `test_every_battery_module_is_closed_or_kept_by_name`
is red on a battery module in neither list, and
`test_every_core_anchor_names_a_test_in_source` on an anchor that names no
test (both seen red). `tools/gates.py` reads a tier-1 gate's first line as
`scoped, tier 1, N left`: before the pass it matched nothing and the row
said `whole`, which `tools/archive_reap.py` takes as proof for a deletion.

**Not established.** ~~That the five anchors enter what the closed batteries
enter: they were chosen by hand. What a tier-1 gate costs beside four
lanes.~~ Both measured on 2026-12-16 in the two sections below.

## Tier-1 booking gate floor, admission starvation, and sample/trace cuts (2026-12-16, `neon/lab-1217`)

**What a tier-1 booking gate cost beside four lanes** (`python3 tools/gates.py ~/Library/Caches/attrition/gates --since gate-pass-1216.log`, read off the isolated reports of `gate-tier1-measure-1216b.log`, `gate-book-5290.log`, `gate-book-5289-5292.log`, and `gate-pass-1216.log`):

| gate | scope | wall | release | guard | merge pins | clock | admission wait (longest) | host load | `rondata` CPU s |
|---|---|---:|---:|---:|---:|---:|---:|---|---:|
| `gate-tier1-measure-1216b` | tier 1, quiet | 13.8 m | 9.8 m | 2.3 m | 0.5 m | 0.2 m | 4.9 s (0.1 s) | 3.2 → 9.1 | 4,059.9 s (`513` procs) |
| `gate-book-5290` | tier 1, 4 lanes | 25.0 m | 17.5 m | 2.7 m | 0.5 m | 2.4 m | **1,547.6 s (411.9 s)** | 11.4 → 9.9 | 4,217.5 s (`513` procs) |
| `gate-book-5289-5292` | tier 1, 4 lanes | 23.9 m | 15.5 m | 2.7 m | 3.5 m | 0.7 m | **1,885.6 s (205.5 s)** | 21.5 → 14.1 | — |
| `gate-pass-1216` | whole, quiet | 24.8 m | 21.5 m | 1.9 m | 0.5 m | 0.2 m | 7.5 s (0.2 s) | 4.2 → 9.5 | 9,702.0 s (`616` procs) |

**Two causes held the tier-1 floor:**

1. **Admission over-reservation and 8-slot cliff starvation under load.** On `gate-book-5290` and `gate-book-5289-5292`, small and medium phases reserved `8 CPU / 32,768 MiB` while peaking at `0–5,173 MiB`, and 134 newly-split/unprofiled `rondata` processes (44 in tier 1) fell back to `UNKNOWN_MIB = 8,192 MiB` while using `95–827 MiB`:
   - `cargo test --workspace --release --no-run`: reserved `8 CPU / 32,768 MiB` (sampled peak `3,329–4,702 MiB`), waited **282.6 s** on `gate-book-5290` and **48.3 s** on `gate-book-5289-5292`.
   - `merge pins`: reserved `8 CPU / 32,768 MiB` (peak `4,202–4,902 MiB`), waited **176.3 s** on `gate-book-5289-5292`.
   - Side-lane `clock` (`0.3–0.4 s`, `0 MiB`) and `rondata` bin (`0.1–0.3 s`, `0 MiB`) fell through to `8 CPU / 32,768 MiB` (waited **58.8 s**, **98.2 s**, and **87.9 s**).
   - Side-lane `sweep_*` requested `8 CPU` beside `rondata`'s 8-slot pool on the 20-slot host, starving behind active lanes (**411.9 s** wait on an `8.2 s` `sweep_p_t` in `gate-book-5290`, pushing `client` past `library`'s end `639.5 → 723.4 s`; **205.5 s** + **74.8 s** in `gate-book-5289-5292`).
   - `doc-tests` (`1.7 s`, `18–440 MiB`) waited **68.3 s** at `8 CPU / 32,768 MiB`; `survey` (`2.6–6.7 s`, `115–1,007 MiB`) waited **21.1 s**.
2. **Where tier 1's `4,059.9 CPU s` (`548.6 s` quiet wall, `98.7 %` 8-slot utilization) actually goes** (`gate-tier1-measure-1216b` `measurements.jsonl`):
   - `diff::game_end`: **565.7 CPU s (13.9 %)** — 1 test re-walking all 110 closed games on every tier-1 gate (and duplicating them on whole gates).
   - `held_* score_as_pinned`: **444.8 CPU s (11.0 %)** — 22 kept score tests (28th, 29th, 5 anchors, etc.).
   - `held_*` non-score: **419.0 CPU s (10.3 %)** — 397 tests; 228 of 243 `held_*.rs` tests calling `recording_start()` left `trace_phases = true` and accumulated `600–815 MiB` of unread RNG trace strings (e.g. `held_eighteenth::row_132_*`).
   - `diff::coverage`: **367.5 CPU s (9.1 % of tier 1)**, jumping to **1,803.2 CPU s (18.6 % of whole)** under `RON_VERIFY_ORACLE=1`.
   - `diff::sample`: **223.7 CPU s (5.5 %)** — 11 `the_sample_s_ranges_*` tests walked with `trace_phases = true`, calling `stream_at` (`format!("{:08x}")` + `BTreeMap<String>` per range) and materializing all 12 lines even for partial `kept` masks.
   - `diff::golden` (`166.4`) + `diff::harness` (`151.7`) + `diff::checksum_lines` (`147.1`) + `diff::audit` (`141.5`) + `mapgen::tests` (`100.6`) + `diff::diplomacy_take` (`94.3`) + `diff::start` (`93.0`) + `free::ages` (`92.9`): **987.5 CPU s (24.3 %)**.
   - Fixed non-release steps (`pins`, `offline`, `clippy`, `fmt`, `survey`, `guard`, `merge pins`, `clock`): **3.8–4.0 m** quiet.

**Fixes landed on `neon/lab-1217` (zero change to what any gate proves, zero `crates/sim` edits):**

- **Profile & group-peak refresh (`7c7a7da1b`):** added `127` unprofiled solo tests to `docs/audit/2026-10-16-isolated-profile.json` (`989 → 1,116`) and `7` missing `memory_mib` group peaks to `docs/audit/2026-11-13-suite-groups.json` (`393 → 400`), eliminating all `134` `8,192 MiB` fallback reservations.
- **Measured reservations with high ceilings (`7c7a7da1b`):** in `tools/isolated_tests.py`, gave `clock`/`rondata` bin/`fixed` `(1, 512, 4096)`, `client` `(min(t, 4), 6144, 16384)`, capped side-lane `sweep_*` and `sim` at `4` CPU slots so `library (8) + side (4) = 12/20` coexists with active lanes, and reserved `8,192 MiB` (ceiling `32,768`) for `--no-run`. In `tools/release_gate.py`, reserved `(2, 2048)` (ceiling `16,384`) for `survey`, `(4, 2048)` (ceiling `16,384`) for `--doc`, and `(8, 8192)` (ceiling `32,768`) for `clippy`/`guard --built`/`merge pins`. In `tools/guard.sh`, added `--lib` to `docs_guard`, `no_float`, `blind`, and `the_handoff successor`. Verified `201/201` ok (`test_guard_reflex`, `test_isolated_tests`, `test_release_gate`).
- **Quiet `recording_start` and zero-alloc `diff::sample` range checks (`d471605f8`):** `checksum::playback::recording_start` now sets `trace_phases = false` (all 7 of 262 call sites touching trace/draws already toggle it explicitly); `trace::ranges::Record::ranges_by_line` reuses caller buffers (same `body` fixture-audit row and header-only slice refusal); `diff::sample::walk_kept_ranges` disables `trace_phases`, skips unkept lines via `our_line_at`, and compares every range byte-for-byte via `compare_raw_line` without per-range `String`/`BTreeMap`/`Vec<u8>` allocations. Both new unit tests seen red on mutation. Standalone measurements (`--test-threads=1`):
  - `row_132_s_army_3_5`: `18.2 → 15.80 s`, RSS **`815 → 89.5 MiB` (9.1× less RAM)**
  - `the_sample_s_ranges_to_8000`: `29.8 → 13.31 s` (**2.24×**), RSS `107 → 70.4 MiB`
  - `the_sample_s_ranges_from_11501_to_19001`: `43.2 → 24.84 s` (**1.74×**), RSS `190 → 74.3 MiB`
  - Combined 3-test run: `82.19 → 52.68 s` (`1.56×`).
- **Additional tranche-1217 observations for `steer` (not changed here):**
  - Across all 6 completed booking gates since `gate-pass-1216.log` (`gate-book-5290`, `5289-5292`, `5291-5293`, `5291-5293b`, `5296`, `5295`), summed `Admission wait:` reached **9,400.9 s** (longest **411.9 s**); `gate-book-5295` (quietest, 16.3 m, `81.9 s` wait, load `12.8 → 24.6`) confirms the pre-fix floor under light contention.
  - **Whole-gate lock bypass & unbudgeted `emu` fan-out (`load 278.87`):** `tools/gate_run.sh` takes `<git-common-dir>/gate-run.lock`, not `tools/release_gate.py` and not a host-wide path under `~/Library/Caches/attrition/`. During tranche 1217's drain, a direct `python3 tools/release_gate.py --require-fixtures` from a separate Codex worktree (`~/.codex/worktrees/4d4f`) ran simultaneously with `gate-drain-1217.log` (`14` concurrent `rondata` release binaries + unbudgeted `uv run ... tools/emu/sweep_obj.py` side-lane workers), driving `uptime` load to **`278.87`** and stretching `gate-drain-1217.log` past `43 m`. Moving whole-gate locking into `release_gate.py` (host-wide under `~/Library/Caches/attrition/`, with an env handoff from `gate_run.sh`) and budgeting `sweep_obj.py` workers would prevent two whole gates from ever colliding. (The `tools/recomp/` pools take their width from the budget since 2026-12-21: the last section.)

**Settled by the pass of 2026-12-17** (`docs/DECISIONS.md` entry 190 §2; one Opus 5.5 reader,
`~/Library/Caches/attrition/pass-1217/neon-lab-review.md`). What a file on disk shows: the two gates' wait
totals, every single wait and peak quoted but two (the reader found 4,472 MiB where this reads 4,702, and 4,762
where it reads 4,902), the "before" memory of the three tests, the 262 call sites. What stands on its author's
word: the "after" timings, and "seen red on mutation". **"Zero change to what any gate proves" named no
comparison, and one thing had changed**: `ranges_by_line` dropped a range on a line past the fifteen where the
reader it replaced stopped on it. The pass made it an error again, added the differential walk the change to
`recording_start` did not have (`a_recording_walks_the_same_states_traced_and_untraced`: row 111's game, traced and
untraced, the twelve sums equal on 6,001 states; red on state 1 with `guys_inc_time`'s filter changed) and the
assert that holds the fast walk's line pairing (`the_state_lines_are_the_checksum_lines_first_twelve_in_order`).
`guard.sh`'s `--lib` drops only binaries that ran no test under those filters (`gate-book-5290.log`'s guard
step), so the guard step no longer builds the sweeps' test binaries and the release step's `--no-run` build
does: **that build's peak on this tree is not measured**, and its reservation, 8 GiB, was read off gates that
ran the old guard. The `--doc` reservation in `release_gate.py` is reached by no command, and `--combined`
reserves 8 GiB for a suite `memcap.sh` lets reach 20 or 32. Both are the lab's to mend. The 127 rows and 7
peaks added to the two audit files came from a measurement their headers do not name.

**Follow-up mends (2026-12-17, `neon/lab-1220`):**
- Measured `--no-run` peak on the `--lib` guard tree: `3,693 MiB` in `40.4 s` on `gate-drain-1219.log` (whole gate on `222906a45`, merge pins `4,050 MiB`), and `1,583–1,998 MiB` on `gate-neon-sound-{p7b,p20,p24b}.log` — confirming `8,192 MiB` reserves >2× the post-`--lib` build peak.
- Removed the unreachable `--doc` branch in `release_gate.py`'s `phase_budget`/`phase_limit`, added a `memcap.sh` branch so `--combined` reserves its full `20`/`32 GiB` cap (`test_release_gate.py`), updated the stale `--built` comments in `tools/guard.sh` and `tools/release_gate.py`, and recorded `supplemental_source` provenance in `docs/audit/2026-10-16-isolated-profile.json` and `docs/audit/2026-11-13-suite-groups.json`.
- **Tranche-1217 bare-gate collision documented & locked inside `release_gate.py`:**
  - **The two colliding whole gates (33m17s overlap, `2026-12-16 23:55:46` – `2026-12-17 00:29:03 -0500`):**
    1. Bare `python3 tools/release_gate.py --require-fixtures` from Codex worktree `/Users/rf-studio/.codex/worktrees/4d4f/attrition` (a git worktree of `/Users/rf-studio/code/fun/attrition`, so `<git-common-dir>` is the same `.git/`): `/Users/rf-studio/Library/Caches/attrition/gates/trace-records/gate.log`, `Gate pid: 11756` (no `Gate tree:`/`Gate start:` header because `gate_run.sh` was bypassed; started `~23:50:45`, `38.3 m` total, finished `00:29:03`; first `clock` attempt failed on `host load 114.95` / `109.54` / `103.27 on 16 cores for 30 s`, then passed under drained lease).
    2. Commander drain gate through `tools/gate_run.sh` (`lockf` on `.git/gate-run.lock`): `/Users/rf-studio/Library/Caches/attrition/gates/gate-drain-1217.log`, `Gate pid: 14402`, `Gate start: 1797483346 2026-12-16 23:55:46 -0500`, finished `00:38:57` (`43.2 m` wall, `release 36.3 m`, `Admission wait: 4037.0 s over 667 leases, longest 1158.9 s`, `Host top` at start showed PID `11756`'s `rondata-584e20e9b6354029 750.4, client-b6904411fca651ed 310.7`).
  - **Where `load 278.87` was read:** live `uptime` + `ps` snapshot at `2026-12-17 00:06:23 -0500` (`/Users/rf-studio/.gemini/antigravity-cli/brain/1a6a8c61-fb14-4f3b-9b51-f4937765a1a1/.system_generated/logs/transcript.jsonl`, line 542: `0:06  up 12 days, 15:04, 5 users, load averages: 278.87 183.91 99.24`), showing PID `11756` (`16:41` elapsed, bare `release_gate.py`), PID `97574`/`97665`/`14402` (`10:53`/`10:44` elapsed, `lockf .../gate-run.lock ... gate-drain-1217.log`), and four concurrent `uv run ... ~/.codex/worktrees/4d4f/attrition/tools/emu` `sweep_obj.py` workers (`78521`, `79567`, `79623`, `79644`).
  - **The lock:** `tools/release_gate.py` now acquires `<git-common-dir>/gate-run.lock` (`bare_gate_lock`, verified against inode replacement) for any real non-lane gate not already handed `GATE_RUN_LOCKED=1` by `tools/gate_run.sh`, and `tools/gate_run.sh` passes `-k` to `/usr/bin/lockf` so the shared lock inode is never unlinked. Mock gates (`run is not _REAL_RUN`, whether called via `gate()` or via `main()` with a patched `run_logged`) skip the lock and return at once even while it is held (`test_release_gate.BareGateLock`, seen red on mutation). `sweep_obj.py` worker budgeting remains a separate follow-up after measuring its over-lease draw.

## Tier-1 core coverage by measure (2026-12-16, `neon/lab-1217`)

~~**Not ratified** (the pass of 2026-12-17, entry 190 §2): `scratch/tier1-cov/summary.json` is in no tree and no
cache the pass's reader could find, so every line count below stands on its author's word; the tables' sums
re-add and nothing else of them was checked. The section counts 111 closed tests, its `game_end` line 110 closed
games and the gate's own line 105 closed score tests left to tier 2: three counts, unreconciled.
`TIER1_CORE_HELD_OUT` stands as it is until the summary is filed where a reader can open it.~~ Filed, below; the
paragraph was deleted by `neon/lab-1220` and is put back struck (the pass of 2026-12-17, fourth). **Filed and its
headline read, not ratified**: the pass opened `summary.json` and its `counts` are the headline's (127 held tests,
111 closed, 82,010 and 81,921 lines, the gap of 2,796, 138.8 CPU seconds for the five anchors, 51 and 55 tests for
a full cover), with 135 tables under `per_test/`. No reader re-ran the measure or re-derived a table from the
per-test lines. `TIER1_CORE_HELD_OUT` is unmoved: a move changes what a booking gate proves, which is a write-up
for Ramon and not a settlement's to take.

**Filed & reconciled (2026-12-17, `neon/lab-1220`):**
- Durable summary filed at `/Users/rf-studio/Library/Caches/attrition/neon/tier1-cov-2026-12-16/summary.json` (with measurement script `measure_tier1_core.py` and all 135 `per_test/*.json` line tables in the same directory). `TIER1_CORE_HELD_OUT` remains unchanged awaiting pass ratification.
- **Reconciliation of 111 / 110 / 105:**
  - **111** is the count of closed held-out score test functions across batteries 1–27 (`15` in `held_out.rs`: `the_held_out_games_score_as_pinned` plus `the_second`..`the_fifteenth`; and `96` row tests across `held_sixteenth`..`held_twenty_seventh`, `12 × 8`).
  - **105** is the count of closed score tests `tier1_skips` leaves to tier 2 (`gate-tier1-measure-1216b.log:6`): `111` minus the `5` `TIER1_CORE_HELD_OUT` anchors minus `diff::held_twenty_seventh::tests::the_twenty_seventh_held_out_games_score_as_pinned_row_66` (which matched `..._row_6` by substring `c in name` in `release_gate.py:552`, keeping `6` closed tests rather than `5`).
  - **110** in the `diff::game_end` bullet above is a separate count: the `110` early-ending games in `game_end::ENDS` as of `gate-tier1-measure-1216b` (games ending before frame 24,000, not closed score test functions; `124/126` after batteries 30–31).

Measured with item 5009's `-C instrument-coverage` (`llvm-cov export -format=lcov` over `crates/sim/src`, `RUSTFLAGS='-C instrument-coverage'`) across all **127** `held_out_games_score_as_pinned` tests (all **232** held-out games, batteries 1–29) plus the **8** always-run headline games (`mesa_game`, `demand` run1691, 4 live windows, minted run1578, 2017 sample run1662): **135 of 135 passed**, 0 skips, `3,292.8 s` across 4 single-slot workers (`/Users/rf-studio/Library/Caches/attrition/neon/tier1-cov-2026-12-16/summary.json`; plain CPU seconds from `gate-pass-1216`).

**Headline numbers:**
- All 127 held-out tests execute **82,010** lines of `crates/sim/src`; the **111 closed** tests (`2,033.2 CPU s`) execute **81,921**.
- **Kept batteries 28 & 29 + the 8 always-run headline games** already execute **79,125** of those `81,921` closed lines (**96.59 %**), leaving a gap of **2,796** lines.
- **71 of the 111 closed tests (64.0 %)** execute **0 unique lines** not entered by at least one other held-out test (`69` against closed tests alone). Full 100 % cover of the closed union requires `51` tests unweighted (`55` CPU-weighted over the gap).

**Current 5 hand-picked anchors (`TIER1_CORE_HELD_OUT`, `138.8 CPU s`):**

| anchor | plain CPU | total lines | gap lines hit | unique (of 127) |
|---|---:|---:|---:|---:|
| `held_out::the_fifteenth_...` | 27.9 s | 74,516 | 289 | 132 |
| `held_seventeenth::..._row_29` | 6.8 s | 68,391 | 287 | 0 |
| `held_seventeenth::..._row_109` | 4.0 s | 56,627 | 169 | 0 |
| `held_twenty_seventh::..._row_6` | 13.3 s | 64,033 | **4** | 0 |
| `held_twenty_seventh::..._row_26` | **86.9 s** | 73,550 | 848 | 11 |
| **Combined (with 28/29 + 8 headline)** | **138.8 s** | **80,423 / 81,921** | **1,298 / 2,796** | **98.171 %** (`1,498` left) |

**Top 10 closed tests by unique lines (not entered by any other held-out test):**
`the_fifteenth` (132, 27.9 s), `the_thirteenth` (132, 56.3 s), `held_eighteenth::row_12` (68, 12.9 s), `held_twentieth::row_10` (50, 37.2 s), `held_nineteenth::row_120` (37, 19.4 s), `held_twenty_third::row_103` (27, 39.7 s), `the_ninth` (25, 25.2 s), `the_eleventh` (21, 61.5 s), `held_twenty_seventh::row_26` (11, 86.9 s), `held_nineteenth::row_40` (10, 32.9 s).

**Proposed CPU-weighted greedy set cover over the `2,796`-line gap (`closed \ (28/29 ∪ 8 headline)`):**

| rank | test | +gap lines | cum % of closed (81,921) | left | CPU s | cum CPU s |
|---:|---|---:|---:|---:|---:|---:|
| 1 | `held_sixteenth::..._row_27` | +569 | 97.282 % | 2,227 | 3.1 s | 3.1 s |
| 2 | `held_twenty_second::..._row_95` | +224 | 97.555 % | 2,003 | 5.1 s | 8.2 s |
| 3 | `held_out::the_second_...` | +255 | 97.866 % | 1,748 | 10.0 s | 18.2 s |
| 4 | `held_out::the_fifth_...` | +241 | 98.160 % | 1,507 | 10.8 s | 29.0 s |
| 5 | `held_out::the_held_out_...` | +115 | **98.301 %** | **1,392** | 7.3 s | **36.3 s** |
| 6 | `held_seventeenth::..._row_9` | +25 | 98.331 % | 1,367 | 2.0 s | 38.3 s |
| 7 | `held_seventeenth::..._row_29` | +79 | 98.428 % | 1,288 | 6.8 s | 45.1 s |
| 8 | `held_twenty_sixth::..._row_18` | +103 | 98.553 % | 1,185 | 11.4 s | 56.5 s |
| 9 | `held_twentieth::..._row_130` | +135 | 98.718 % | 1,050 | 16.6 s | 73.1 s |
| 10 | `held_out::the_fifteenth_...` | +227 | **98.995 %** | **823** | 27.9 s | **101.0 s** |
| 11 | `held_sixteenth::..._row_67` | +25 | 99.026 % | 798 | 4.0 s | 105.0 s |
| 12 | `held_eighteenth::..._row_12` | +70 | **99.111 %** | **728** | 12.9 s | **117.9 s** |
| 13 | `held_nineteenth::..._row_100` | +30 | 99.148 % | 698 | 6.7 s | 124.6 s |
| 14 | `held_out::the_thirteenth_...` | +213 | **99.408 %** | **485** | 56.3 s | **180.9 s** |

**Recommendation for the next pass** (left unchanged in `tools/release_gate.py` per charter): replacing the 5 hand-picked anchors (`138.8 CPU s`, `98.17 %`, `1,498` left) with the **top-12 measured anchors** (`117.9 CPU s`, **`99.11 %`**, `728` left) cuts uncovered closed-battery sim lines in half while saving `20.9 CPU s` (and drops the `86.9 s` single-test `row_26` tail). If the pass also wants `99.41 %` (`485` left), take top-14 (`180.9 CPU s`); if it wants a tighter budget, top-5 beats the current 5 on coverage (`98.30 %` vs `98.17 %`) at **3.8× lower CPU** (`36.3 s` vs `138.8 s`). Separately, `diff::game_end` (`565.7 CPU s`, `13.9 %` of tier 1) currently re-walks all 110 closed games on every tier-1 booking gate; scoping it to tier-1 kept/anchor games is a separate pass/Ramon decision.

## A lane's gate runs what its diff can move (item 5363, DECISIONS 197 §2)

The pass ruled four levers on a lane's gate and item 5363 built them in `tools/` alone. None changes a booking gate's
selection except the fourth, which leaves one more closed row to tier 2.

1. **`game_end::` is the gate's, not the row brief's.** `tools/brief.py`'s `ROW_TESTS` no longer names it. A lane
   gate (not `--whole`) whose brief does not name it asks `release_gate.game_end_moves`: the branch edits
   `crates/rondata/src/diff/game_end.rs`, or a `held_*.rs` battery module gains a line that says a row's game ends
   otherwise in ours (`first: &[],` or `agreed: [N; 12],`, a row whole; `over: Some(…)`, ours over on a state;
   `last: Some(…)`, a row the original closes) or loses one (`over: Some(…)` or `last: Some(…)` removed, item 5367),
   or changes a row entry that carries `last: Some(…)` (`closed_rows_moved`, item 5375: an entry runs from a
   `// runNNNN: row R` marker, or `held_out.rs`'s two-line `// runNNNN` and `// row R, …`, to the next marker or the
   array's `];`; over the 21 modules, 256 entries, 128 closed). Where one does, the gate appends `game_end::` to the word's filters. Either way it prints `Lane game end:` and the
   receipt's `lane.game_end` lists the paths (`null` where the brief named the filter; where the branch cannot be read, the one sentence `UNREAD_BRANCH`, item 5368). A module that cannot be read
   counts, the safe side, and so does a branch that cannot be read (item 5367). `over: Some` is one clause wider than the ruling's words: a game ended on another state
   moves `ENDS` as surely as a row taken whole.
2. **`coverage::` leaves the row brief** (`ROW_LEAVES`). The residue and chapter kinds keep it for a widening
   (parked 1623), and a row that reads a new key names it, which keeps it.
3. **The guard step's debug sim library follows the release binaries.** Where `sim_crate_left` holds (a lane, not
   `--whole`, no path under `SIM_BUILD_INPUTS`, which since item 5367 names the two files the sim's library tests
   read outside the crate, `docs/NATIONS.md` and `tools/memcap.sh`), the guard step is `guard.sh --built --sim-left`, and the script
   skips its one debug `-p sim --lib` run. Every other line of the step runs as before.
4. **`tier1_skips` keeps a core anchor by its whole name.** Row 66 of the twenty-seventh left tier 1.

**What each takes off, measured on the kept lane gates** (`gates/item-N/gate-*/isolated/rondata/measurements.jsonl`,
user plus system CPU, 21 gates of items 5344 to 5357):

| lever | the test(s) | CPU-s a gate, median (min–max) | wall a gate, median (min–max) | gates it reaches |
|---|---|---|---|---|
| 1 | `diff::game_end::…ends_on_its_tick_in_ours` | 788 (701–818), n 9 | 136 s (90–485) | a row lane's that takes no row whole |
| 2 | `diff::coverage::` (two slow pins and the rest) | 432 (378–447), n 21 | 143 s (93–346) | a row lane's |
| 2 | `sahara_coverage::`, matched by the same filter | 8 (7–9), n 21 | 11 s (9–57) | a row lane's |
| 3 | `sim --lib` in debug, 3,055 tests | 135 | 62.5 s | a lane gate off the sim: 12 of the 21 |
| 4 | `…score_as_pinned_row_66` | 13 (12–14), n 9 | 16 s (12–34) | a tier-1 booking gate |

Lever 3's row is one run on this worktree at host load 11 to 13, by `/usr/bin/time -l` over a built binary:
130.89 user, 4.04 sys, 2.57 GB peak, 2.2 cores on the mean under an eight-slot lease. The 12 kept guard steps it
reaches read 59.8 to 72.5 s for the same run. On a cold tree the step also built that binary, 21.5 s here.

A row lane's rondata library was 2,526 CPU-s in item 5343's measure (item 5337's gate 4). Levers 1 and 2 take
about 1,228 of it, 49 %. Under the default eight library slots that is about 2.6 minutes of the release step's wall
if the step is CPU-bound, against row lanes' release steps of 12.1 and 14.3 minutes this tranche (`lane_gates.py
--base cd4a0e992`: 5339, 5346). The wall on a contended host is not that division. A gate beside two others ran 28.9
minutes and one beside fewer ran 14.0 in that tranche, and the CPU-seconds one gate gives up go to the gates beside it.
**The count, a lane's wait a landing, is the next tranche's measure.** These are CPU-seconds, not minutes on it.

**What lever 1 cost, and the clause it lacked** (item 5375). `gate-book-5360` went red on `game_end::`, which row
19's lane had left: the row's first parting moved 0 → 1 and its game no longer ended in ours, with no line lever 1's
patterns match. It cost about 21 booking-gate minutes and a second booking gate, against about 4.5 lane minutes the
lever saved this tranche. The predicate, replayed over the 271 `att-N` merges after item 5035's, to item 5374's, with
`game_end.rs` taken out of each branch's paths (so a lane's own re-pin does not answer for it):

| predicate | landings left | of them, touching the sim or a battery | left, and `ENDS` or `GAME_END` moved |
|---|---|---|---|
| item 5363's patterns | 181 | 104 | 12 (6.6 %) |
| and a moved closed row (item 5375) | 137 | 60 | 1 (0.7 %) |

The 77 landings that touch neither moved nothing. The one miss left is item 5249, a game-end item whose own branch
re-pins `game_end.rs`, which keeps the filter. Of the 12, 11 changed a row the original closes: 5360's, nine row
lanes of 2026-12-07 to 2026-12-14 (items 5106 to 5258), and item 5093's declaration. The 44 landings the clause adds keep the filter,
and 33 of them moved nothing. **What the lever saves net**, at 136 s a gate (the table above) and 19 lane gates over
12 landings (item 5374's count): item 5363's patterns save about 650 lane minutes over the 271, against about 470
booking-gate minutes for twelve reds at 21 minutes and a second gate of about 18 each (`gate-book-5360`'s length). With the clause they save about 490,
against none. A booking-gate minute holds every landing behind it, so the clause is the larger saving.

**What a gate proves less.** A row lane's gate no longer shows that every closed game ends on its tick, unless its
branch could move that, and no longer shows that every key the dump prints is read. A lane off the sim no longer runs
the sim's `debug_assert`s. The booking gate runs all three on every merge, whole, scoped and tier 1 alike
(`GameEndOnALane.test_every_booking_gate_runs_game_end_and_coverage`; the guard step's `--sim-left` is a lane's
alone, `TheGuardStepOnALane`). Item 5363's first act showed the booking gate's release selection red on a moved
`GAME_END` pin. Tier 1 no longer runs row 66, which the drain's whole gate and tier 2 still do.

## A replay's long tail, measured in instructions (2026-12-18, the `night-perf` row)

One night row on Fable 5.2 with two builders on Opus 5.5, asked to make a replay several times faster with no
byte of state changed ([journal](journal/2026-12-18-night-perf.md)). It is 1.30× on the corpus and 1.37× on
the reference game, not several times, and this section says why.

**The measure.** The host ran at load 12 to 199 all night, and wall, user seconds and cycles moved with it: the
corpus oracle (`held_out_games_score_as_pinned`, 159 tests, 6 threads) read 624 s on the base tree and 758 s on a
faster one. Every figure here is **instructions retired** by the scoring process itself (`/usr/bin/time -l` on the
binary), which moved under 0.3 % between runs of one binary. For the record, the branch's corpus run took 434 s of
wall at load 9 to 11 (2,535 s user against the base's 3,876).

| | base `6125ab724` | the branch | |
|---|---:|---:|---:|
| the reference game (the thirty-third's row 69, 24,001 states) | 1,043.3 G | 758.9 G | −27.3 % |
| the corpus, 159 score tests, every row as pinned | 51,795 G | 39,750 G | −23.3 % |

**Where a replay's time is.** On the reference game (eight seats, Huge) the tick is 63 % and the scorer's twelve
sums 37 %; reading the original's take is under 1 %. **Across the corpus the sums are the larger half (51 %)**: a
small game carries the same fixed-size lines as a Huge one, so the leaders line is 12 % of the corpus and the world
line 9 %, twice their share of the reference game. A profile of one game is a poor guide to the suite; the
corpus-wide one is `sample` on the oracle's own process across its threads.

**Nothing holds a tenth.** The tick steps a live unit in 0.85 µs, and the sums cost about 5 ns a world cell and
38 ns a collision block. What was there to take was a long tail, and three kinds of it:

- **Walks over everything ever born.** A dead unit keeps its slot (the reference game ends with 6,836 units and
  1,999 open), and a dozen per-unit questions walked the whole roster or every building: a reused building
  number (3.3 % of the reference game), the rally armour's hero (3.2 %), the ring search's square and its two
  lists a cell, the repair circle, the wonder backstop, the hero walks, a hero type's record.
- **Lookups by name and containers by key**: the leaders walk matched each leaf's name against 205 strings (a
  `memcmp` that was 1.9 % of the corpus); the pathfinder's validity memo was a `BTreeMap`; the groups line found
  each pool slot's holders by scanning, 512 slots a state.
- **Small pieces fed one at a time**: Adler's short ranges now go through a buffer to the 16-byte kernel (4 % of
  the reference game on its own); the terrain height under a figure is memoised (by the sloped triangle's five
  inputs, and by point with the corner grid's three writers invalidating); the cell records are built in step.

Every change but one keeps the code it replaces as a reference and asserts against it under `cfg(test)` at the
call, so the sim's tests check it on each call they make, and each assert was seen red on a named mutation. The
one is the world line's cell records, which have no reference at the call: a test of their own holds the streamed
record to the named ranges' walk, every field apart. None of these asserts is compiled into the corpus, where the
sim is a plain dependency: there the sums are compared with the original's on every state, and the tick's changes
are shown equal only on the states the games reach.

**Tried, measured, not kept.**

- *The build profile.* Incremental off with 16 units −1.1 % instructions, one unit −3.7 %, fat LTO −3.7 %, thin
  −1.2 %: not worth a lane's incremental rebuild.
- *Summing the world line's rows apart* (each writer of the collision grid marking its row, an unmarked row's sum
  taken by Adler's linearity): −0.6 %. Some 300 blocks change a state, spread over most rows, and a cache carries
  a false-green risk (a missed writer serves a stale sum that agrees) the walk does not.
- *A cache of unchanged records*: dead on arrival, because every figure's animation clock moves each frame. Of
  the world line's 828 KB a state 14 % changes, of the leaders' 234 KB 83 % (eight 27 KB images, each touched).
- *Sorting key tuples* in place of `sort_by_key` through the roster: +0.3 %.

**What three times and ten would take** (argued from these measurements, not established):

- Inside one replay, another night of the same work is perhaps another tenth. The remaining tail is in
  `night-1223/perf/builder-A.md` and `builder-B.md`; across the corpus the units walk is still 18 % of the work,
  the world line 11 %, the leaders line 7 % and the pathfinder's search 7 %.
- *One walk a game* across the tests that replay it: the batteries' non-score tests are 1,504 s of the suite's
  14,042 s timed, and `game_end::` 788 CPU-seconds a gate. About a sixth, if all of them rode the score's walk.
- *Choosing the games a diff can reach, by coverage*: measured and small. Of the 36 sim landings since
  `d471605f8`, mapped onto the 135 per-game line tables of 2026-12-16, 21 touch a line every game executes, and
  the mean landing still re-runs 78 % of the corpus' CPU (`night-1223/perf/selection_estimate.py`).
- **Ten is a ruling**: fewer games a gate, or fewer gates a landing. Nothing measured here reaches it by doing
  the same work faster or once.

**Not established.** The corpus figure is the score tests alone; the other tests that tick the sim (the
widenings, the packet and start walks) were not measured and should fall by about the tick's share. Wall time on
a quiet host was not taken. `World` is `!Sync` since the height memos (two `Cell` tables behind `&self`); `Sim`
already was, and the workspace type-checks.

## Emulator fan-outs join the budget, and a gate after a killed build (the pass of 2026-12-21)

**What happened.** Lane 5468 ran `tools/recomp/box_walk.py` for two seats side by side. Each opened a fixed
`ThreadPoolExecutor(8)`, every worker a `uv run step4.py`, and every `step4.py` compiled its lift with a pool of
`os.cpu_count()` clang processes: eight emulators and up to 128 compiles a seat, none of them leased. The host
reached load 346.2 on 16 cores (`Host load:` of `gate-book-5464-5465.log`, its top `clang 171.9`, `python3 89.3`)
and that booking gate's guard step was killed at its 1,800 s timeout while cargo built `rondata`'s release test
library. The next gate in the same tree (`gate-book-5464-5465b.log`) failed to link that library on 180 undefined
symbols, every one LLVM-local (`….llvm.<n>`), until `cargo clean --release -p rondata` was run there by hand.

**A pool's width comes from the budget.** `resource_budget.fanout(wanted)` is a context manager that yields the
width: `with resource_budget.fanout(8) as width, ThreadPoolExecutor(width) as pool:`. Outside a reservation it
leases CPU slots for the pool's lifetime (and `FANOUT_MIB_EACH`, 512 MiB, a worker: unmeasured, an admission share,
not a peak), narrowed to the slots free now when the budget is crowded and waiting as `supervise` does when none is
free or a drain is under way; it leaves a ledger line (`"admission": "fanout"`). Inside one it reserves nothing
and is no wider than it was left: `supervise` now tells its child its slots in `RON_BUDGET_CPU`
(`resource_budget.INSIDE`), and a fan-out sets it to `1` for its own children, so a `step4.py` launched by a leased
`box_walk.py` compiles one-wide. Two seats side by side share the 20 slots rather than add. The kill switch gives
every pool its old width. The five pools under `tools/recomp/` take their width from it (`box_walk.py`,
`left_click.py`, `right_drag.py`'s search, `step4.py`'s and `scan.py`'s compiles); `tools/emu/` opens none, its
one child (`hooks.py`) being sequential. `tools/explore/test_fanout_budget.py` holds the helper to its cases and
fails on any pool, thread or `Popen` under those two directories whose width is not a name an enclosing
`fanout(…)` binds. What it is not: an RSS ceiling or a timeout (a fan-out has neither), or a cap on a script
launched twice by hand outside the budget's knowledge of the first (each leases its own, and the budget bounds both).

**A half-written cache is cleaned once, and said.** `release_gate.stale_link` reads a failed step's log for the
whole signature: a link error, at least one undefined symbol and every one `.llvm.<n>`, one package that could
not compile, and no other `error` line. LLVM names a function local to one codegen unit so when another unit of
the same build calls it; no source asks for such a name, so only objects of two builds can disagree on one. On it
the gate prints a `Stale build cache:` line naming the package, the profile and the symbols, runs `cargo clean
[--release] -p <package>` (`stale-cache-clean.log`), keeps the first attempt as `<step>-stale-cache.log`, and runs
the step once more; a second failure is the step's verdict. A real compile or link error is never retried, nor a
release step that recorded a fixture request (it ran tests). Chosen over a marker a killed step leaves because it
needs no state across gates and covers a build killed by any hand, not only the gate's own timeout. Not covered:
the clock and offline steps, which run through their own wrappers.

## The reflex before a gate (the pass of 2026-12-21, third)

**What it is.** `RON_INSTALL=<install> zsh tools/guard.sh --pregate [filter …]` runs `release_gate.before_release`, the
list every gate takes its steps other than the release step from, with two cuts: the offline step leaves out
`offline_tests.HEAVY_SUITES` (15 suites, `test_book` new among them at 21 s) and the sim's debug library, a gate's own
step since item 5788, is left out. It runs them one after another; a gate runs the offline step, and clippy, the
survey and the debug library in line, beside the steps that take `target/release`'s lock (`release_gate.BESIDE`), and a
booking gate its merge pins beside the release step, begun once the guard has built them (`BEHIND_THE_GUARD`, item 5792). So it runs the source pins, the other 88 offline suites, clippy, the format, the survey and `guard.sh
--built` with a lane's own pins, on the release profile. It runs every step and names each red one, though `guard.sh`
itself still stops at its first. `test_guard_reflex.BeforeTheGate` reads a mock lane gate's steps and holds the two
lists equal. With no `RON_INSTALL` it refuses. With no release build of the two libraries it runs the rest, names the
build and exits 2. The plain reflex between edits stays in debug, and its last line says what it left.

**What it takes**, on a quiet host (load 3 to 5, 16 cores), on this tree:

| the tree | seconds |
|---|---|
| built, nothing edited | 45 (pins 2, offline 8, clippy 0.2, format 4, survey 2.5, guard 28) |
| one `rondata` file edited, red in the guard step | 75 |
| one `sim` file edited | 73 and 95 |
| no release build: everything but the guard step | 17, then the build it names, 82 from nothing |

The build is the gate's own and the gate reuses it. The tranche's gates ran on a busier host.

**What it would have caught.** The tranche's lanes left 44 gate logs, and 20 of them ended before the release step's
verdict. By each log's red, 17 of the 20 are this reflex's: `docs_guard` 5, the blind list 4, the offline
suites 3 (`test_seams`, `test_recomp_flags`, `test_offline_tests`), clippy 2, the lister of raw opens 2, the structure
pin 1. Two of the 17 were stopped by hand on a fault the lane had just learned of (5484's fourth, 5493's third). The
other three are not: a base that moved, a load flake in `test_lane_lock`, and a gate relaunched with no red.

**Ten of the 17 the old reflex already held** (`docs_guard`, the blind list, the structure pin), and no lane's
transcript shows it run before that gate: the brief's frame said "commit, then gate, no suite first". The frame now
names this reflex between the two. The other seven no reflex held, and two of those lanes had run it green first (5484,
5488). The 17 gates ran 67.5 minutes of wall between them. That is not the saving: a reflex costs its own minute or
so each time, and a lane with several faults in the guard step meets them one run at a time here too.

**Not established**: its seconds beside four lanes, and the tranche's count of stopped gates with it in the frame.

## Tranche 1232 landing audit and five proof-preserving cuts (2026-12-22)

**Audit.** Across tranche 1232's 12 booking gates (`gate-book-*.log`, 219.2 min wall; 7 tier-1 at 22.0 min mean, 5
scoped at 13.0 min mean) and 27 lane gates (`gates/item-{5495..5522}/`, 251.5 min wall), plus 12,647 leases in
`resources-v3/ledger.jsonl`:

- **Admission wait** summed to 4,449.1 s on booking gates (1,837 s on the sequential critical path, 1,930 s across
  parallel `rondata` workers) and 5,852.6 s on lane gates. Two short binaries that lacked specific budgets in
  `tools/isolated_tests.py` fell through to the 8-slot / 32 GiB fallback: `bin:app` (3.8 s run, 379–509 MiB peak RSS;
  21.8 min wait across 30 runs) and `doctests` (1.9 s run, 18–356 MiB peak RSS; 9.2 min wait across 35 runs, including
  the tranche's single longest wait of 188.3 s). Additionally, 3,265 of 11,257 `rondata-isolated` leases reserved
  `UNKNOWN_MIB` (8,192 MiB) because 192 solo tests in `gate-pass-1232` (+1 added in `gate-5532`, primarily batteries
  30–38) were absent from `docs/audit/2026-10-16-isolated-profile.json`.
- **`bin:client`** (4 slots / 6 GiB) sat on the critical path of 17 of 22 lane gates and all 5 scoped booking gates
  (93.4 min across 29 runs, 200.6 s mean on booking gates). `rondata::load::memo` was gated on `#[cfg(test)]` inside
  `crates/rondata`, so `crates/client`'s ~600 tests re-parsed the install XMLs on every call, re-decoded all tileset
  TGAs and BH3 models on every `World::open_game` (~150+ calls per run), re-walked `run1164`'s 4,528-frame game 18
  times, and re-decompressed the ~50 `.rcx` corpus files across 30+ test loops.
- **`offline` (`tools/offline_tests.py --jobs 6`)** took 22.4 min on booking gates (1.9 min mean) and 50.2 min on lane
  gates because `test_release_gate` (190 tests) ran unsharded on a single worker while the other 5 workers sat idle
  after 33–49 s. Separately, `test_release_gate.OfflineEvidence.setUp` did not stub `gate.host_load`, so whenever live
  host load exceeded 16 cores, `test_nonzero_child_remains_primary` entered `_run_offline`'s live 600 s
  `wait_for_quiet` loop (verified in 48 recent gate logs, sleeping 115–601 s per gate).
- **`guard` (`tools/guard.sh --built`)** took 40.4 min on booking gates (3.4 min mean) and 31.2 min on lane gates: it
  reserved 8 CPU slots / 8 GiB, yet ran `sim --lib` debug with `--test-threads=2` (~60–72 s) and re-ran
  `source_pins.sh`, `cargo fmt --check`, and 5 Python unittest modules (~11 s) already checked by steps 1, 2, and 4 of
  the same gate.

**Five proof-preserving cuts landed** (zero assertions dropped or weakened; same-commit paired measurements):

1. **Bounded `app` and `doctests` budgets (`tools/isolated_tests.py`, `49f241670`):** `app` now reserves
   `(min(test_threads, 2), 1024 MiB, 4096 MiB ceiling)` and `doctest_budget(test_threads)` reserves
   `(min(test_threads, 2), 1024 MiB, 8192 MiB ceiling)` with `--test-threads={min(test_threads, doc_cpu)}`, removing
   both from the 8-slot / 32 GiB fallback cliff while keeping doctests last after both lanes.
2. **Sharded `offline_tests.py` and isolated `OfflineEvidence` (`tools/offline_tests.py`, `tools/release_gate.py`,
   `ebb835ba6`):** On wide (`--jobs > 2`, non-`--light`) runs, `test_release_gate` shards into 4 round-robin batches
   and `test_isolated_tests` into 2 (`mod#k/n` selectors verified in `_check_offline_result` with duplicate-ID rejection);
   `test_handover` moves to the front of `SUITES`; `OfflineEvidence.setUp` stubs `gate.host_load` to `1.0`.
   Same-commit `--jobs 6` (4 CPU / 1 GiB lease): **80.83 s** wall (load `4.9 -> 6.0`, max worker 80.7 s, 58.8 %
   6-worker efficiency, 1,678 tests, 6 skipped) → **57.93 s** wall even at 3× heavier load (`18.6 -> 14.7`, max worker
   30.2 s, 94.1 % efficiency, 1,681 tests, 6 skipped, 0 missing in differential test-ID comparison).
3. **`guard.sh --built` threads and in-gate dedup (`tools/guard.sh`, `tools/release_gate.py`, `665afa39b`):**
   `release_gate` sets `RON_GUARD_PRIOR_STEPS_DONE=1` on `guard` only when `pins`, `offline`, and `fmt` each passed
   (never an offline red left to the booking gate), skipping their ~11 s re-run inside `guard.sh` (standalone `guard.sh` / `guard.sh --built` still runs all
   three). `guard.sh --built` defaults `sim --lib` debug to `--test-threads=${RON_GUARD_SIM_THREADS:-${RON_BUDGET_CPU:-2}}`.
   Same binary (8 CPU / 8 GiB lease, load `13.6 -> 11.6`, 0.0 s wait): **71.70 s** (`--test-threads=2`, 2,525 G ins,
   2,691 MiB peak) → **62.07 s** (`--test-threads=8`, 2,527 G ins, 2,579 MiB peak; −9.6 s + ~11 s dedup ≈ −20.6 s/gate;
   the ~58 s tail is single-threaded `soak`).
4. **`bin:client` test memoisation (`crates/rondata`, `crates/client`, `a0f86daa2`):** Exposed `rondata`'s test-only
   `load::memo` (and `lobby::Roster::read` memo with canonical-path matching) behind a dev-only Cargo feature
   `test-load-memo` enabled only under `crates/client`'s `[dev-dependencies]`; derived `Clone` on `FreeRunner`; split
   `World::open_game` into `Arc`-shared `InstallArt`, `TilesetArt` (decoding each tree `.BH3` once instead of 3×,
   bypassed when `tint::UNTINTED` is set), and initial `FreeRunner` (memoised under `#[cfg(test)]` on the canonical
   install); and memoised `input::tests`' `lobby()`, `run1164_walk()`, `recorded_walk()`, `install_roster()`, and
   `read_recgame()`. Honours `RON_LOAD_MEMO=off`, skips synthetic installs, and is verified by differential tests
   `memoized_world_open_equals_fresh_open` and `memoized_input_fixtures_equal_fresh_reads` (both on and under
   `RON_LOAD_MEMO=off`). Measured on `bin:client` (`--test-threads=4`, 4 CPU / 6,144 MiB lease):
   - Before (`5a89dba64`, load `14.23 -> 23.23`, wait 0.01 s): 599 passed, 1 ignored; **176.45 s** real, **764.5 CPU s**
     (645.2 u + 119.3 s), **14,060 G** instructions retired, 2,650 MiB sampled peak RSS.
   - After (`a0f86daa2`, load `15.77 -> 13.51`, wait 9.61 s): 601 passed, 1 ignored; **62.47 s** real (**−113.98 s,
     2.82×**), **270.5 CPU s** (256.8 u + 13.7 s, **−494.0 CPU s**), **5,594 G** instructions retired (**−60.2 %**),
     3,001 MiB sampled peak RSS.
5. **Isolated profile refresh (`docs/audit/2026-10-16-isolated-profile.json`, `54b11e197`):** Added all 193 unprofiled
   solo tests (`1,116 → 1,309`) from `gate-pass-1232` (`d04576e9b`) through `gate-5534` (`7e927b6a7`)
   `isolated/rondata/measurements.jsonl` (max measured RSS and elapsed time with a 256 MiB floor where peak < 256 MiB).
   Eliminates all 193 `UNKNOWN_MIB` (8,192 MiB) fallback reservations (summed reservation across those 193 tests:
   **1,581,056 MiB → 51,584 MiB**, **30.7×** reduction) and restores longest-first `elapsed` weights (28 tests take
   15–61.5 s) with zero process-grouping changes.

**Not established / left for ruling.** Whole-tranche booking/lane savings under live contention are extrapolated from
the paired measurements above rather than measured across a full tranche yet. Changes that would alter what a gate
proves (`game_end` tier-1 scope at 775–843 CPU s/gate, lane-gate reuse of same-commit `pregate` receipts, `check.sh
test` 8-slot/32 GiB default reservation) were not landed and remain documented in the tranche handover note. See
`journal/2026-12-22-neon-gates-and-stall.md`.

## One walk a game: the measures, and the design put to Ramon (the pass of 2026-12-29, afternoon; DECISIONS 223)

**Measured**, on the gated tip `63089f951`, the Studio (12 performance cores, 4 efficiency), beside another
project's tests (load 7 to 18, so each figure is a ceiling). The builds are `cargo test --release --no-run` on a warm
tree after a one-line edit of one function's body; the walks are a scratch test over `held_out::BATTERIES`, twelve
threads, one process, never committed.

| what | wall | CPU-s | note |
|---|---|---|---|
| build, one line in `crates/sim`, every workspace test binary | 26 to 29 s | 137 to 176 | 3 crates |
| the same, rondata's library tests alone | 21 s | 42 | |
| the same, the sim's library tests alone | 23 s | 105 | |
| build, one line in `crates/client`, every workspace test binary | 9 to 17 s | 25 to 83 | 1 crate |
| build, a new test file in rondata | 44 s | 283 | rondata and the client |
| build, this tree as the tranche left it (ten landings behind) | 124 s | 935 | 7 crates |
| **every held-out game walked once, no sums** | **207 s** | **2,463** | 368 games, 5,480,985 states, 575 MB peak |
| **the same with the twelve sums compared on every state** | **406 s** | **4,846** | 368 of 368 whole, 1.7 GB peak |
| both walks, the binary built with 16 code-generation units and no incremental cache | 200 s, 408 s | 2,392, 4,849 | its cold build 85 s: the profile is no lever |
| both walks, that binary with thin link-time optimisation too | 202 s, 404 s | 2,404, 4,813 | cold build 76 s; a rebuild after one line in the sim 76 to 90 s against 21 |

A state costs 0.45 ms to tick and 0.43 ms to sum. The slowest game is 73 s with sums (24,001 states on a Huge
map), the median 9.4 s.

**Where the drain's gate went** (`gate-drain-1245`, whole and alone on the host, its `measurements.jsonl`): the
rondata library is 15,538 CPU-seconds in 1,151 processes and 2,112 s of wall, 7.4 cores on the mean.

| share | CPU-s | what |
|---|---|---|
| the 36 battery modules | 8,293 | the scores 4,608 in 266 tests; the arms 892, the ends 800, the gates 353, the orders held 252 (batteries 39 to 46 alone); the rest 1,387 |
| the nations' pairs, words and melees | 1,899 | 952 tests over the kept captures |
| `diff::coverage` | 1,837 | one test is 1,794: the corpus walked again |
| `diff::game_end` | 867 | the 179 closed games walked again |
| `diff::golden`, `diff::harness` | 949 | |
| everything else | 1,693 | 2,300 tests |

Beside the library: the client's binary, 912 tests in 278 s; the sim's library, 3,394 in 123 s; the four emulator
sweeps, 109 to 338 s each; the tools' own tests 3.4 minutes and the guard step 3.3. Of the 244 landings since
2026-12-22, 121 moved the sim, 30 rondata outside `diff/`, 6 `diff/` alone, 76 the client alone, 10 the tools
alone and 1 the documents alone.

**What the measures say.**

1. **One walk a game halves the held-out cost and no more.** Batteries and `game_end` are 9,160 CPU-seconds; one
   dense walk is 4,846. (~~10,997 with `coverage`~~: its long test walks the captures' windows and no held-out
   game, DECISIONS 224 §1.) The five walks of a late battery share a start and not a trajectory
   (~~"follow one trajectory"~~, read and wrong, 224 §1): they stop on three different states, feed the stream
   two ways and look at two points of a frame. Each is a rider on one spine with a horizon of its own (224 §2). The arms' rider clones the state on a frame with a named
   order: 113 CPU-s on the forty-fifth against 96 for its plain end walk.
2. **The sums are half of a walk.** Compared on every sixteenth state, the first and the last, the arithmetic is
   2,463 + 2,383 / 16, about 2,600 CPU-seconds, 3.7 minutes on twelve cores. Not run.
3. **No gate of a sim change is under a minute on this host while it walks every game**: 21 to 29 s of build and
   3.5 minutes of ticking are the floor, sums or none. What is under a minute is a build and a part of the corpus.
4. **A third of landings (87 of 244) move nothing a walk reads**, and their walks today cost what a sim landing's do.

**Built for the forty-fifth's eight** (item 5767, 2026-12-29; `crates/rondata/src/walk.rs`, `src/bin/walk.rs`, `walk/reader.rs`). One dense walk
with five riders is 213 CPU-seconds and 32 s of wall on eight threads, 382 MB at its peak, where the module's tests are 604. The ticking is
106; by the walk without it the sums are 89, the arms 25, and the gates, the end and the orders inside the runs' own spread. **Four lines are 95 % of the
sums**: units with guys 33 s, world 21, leaders 16, builds 12.5; the other seven are 4.7 s together. So a stride is a line's and stands in the ask. No old test is gone. The table, the
mutants and what a reader refuses are `docs/journal/2026-12-29-item-5767.md`.

**Built for the 368's sums and ends** (item 5768, 2026-12-29; `diff/held_all.rs`). One walker on twelve threads, beside other lanes' gates: dense
5,572 CPU-seconds, 508 s, 1.76 GB; the five dear lines on every sixteenth state 3,178, 285 s, 1.79 GB; every row whole and every close on its
tick at both. The arms, the gates and the orders of batteries 39 to 46 are 227 of those CPU-seconds. In that item's own gate, dense and
on demand, the same walk was 4,525 beside the 5,502 of the old scores and `game_end`. A game has one ask, its battery's module's
or the default, and the stride is the run's (`RON_WALK_STRIDE`). **The blind spot was seen**: a mutant that parts `leaders` on 3971 alone is red dense and
green at a landing's ask. A gate should run one walker and give its rows to the readers (`RON_WALK_ROWS`; 96 of them in 2.7 s); the command line,
and what the readers cost until the old tests go, are `docs/journal/2026-12-29-item-5768.md`.

**The forty-sixth, and the ends of the thirty-seventh and thirty-eighth** (item 5774, 2026-12-30; `diff/held_rows.rs`). With them every battery whose games were
played back for arms, gates, orders or ends beside their scores is read from its rows. **The orders held of the forty-sixth have two horizons**: the row holds each line
of the file to our close, and what the original takes is asked up to the state the row first parted on as found, as its old test does; `FORTY_SIXTH_PAST` pins
how many lines stand past it. A battery that pins its ends alone is `Held::of_ends`. A closed game ours ends off the original's tick is named by its run in
`game_end::OFF_TICK`, and one named that ends on it is red. The thirty-eighth's drafts stay forks. The count and the runs are `docs/journal/2026-12-30-item-5774.md`.

**The design.** Five parts; the first is ruled (DECISIONS 222: a game is walked once in a run), the third and
fourth Ramon ruled that afternoon, each as written here (DECISIONS 223 §6).

1. **`walk`: a game is stood up once and ticked to its end with every rider on it**, in one process on every
   core, and leaves one row: the twelve lines' agreement and first parting, the state it is over on and who fell,
   each kind's arm, each gate's opening, the orders held, the handlers and keys entered. A test reads rows. No
   test ticks a kept game itself, and a new check on a walked game is a rider or a reader. The kept captures (the
   pairs, the words, the golden chapters) take the same form after the held-out games.
2. **The sums are compared sparse where speed is the point and dense where proof is**: a reflex and a landing's
   gate on every sixteenth state, the first and the last; the pass on every state. A row red on a sparse walk is
   walked again dense for its first parting. What a sparse walk cannot see is a line that parts and heals
   between two samples; the pass's dense walk is its check, and how often that has happened is counted there.
3. **A row is kept under the hashes of what made it** (ruled, 223 §6; `Cargo.toml` said never): the walker's
   executable, the recording, the take, the install's files. The walker is a binary of its own outside
   `#[cfg(test)]`, and a battery's pins are data it reads, so a client, tools, documents or pins landing leaves
   its hash where it was and walks nothing. The standing check: the pass walks every game with nothing kept and
   a differing row is a red of its own kind, and each gate walks eight kept rows again, drawn by the commit's hash.
   The same rule keeps a test binary's verdict under its own hash and its fixtures' (the fixture audit already
   lists them), which is what lets a client landing leave the sim's 3,394 tests and the sweeps alone.
4. **One gate a landing, at the merge** (ruled, 223 §6): the merged commit is built and gated in the gate's tree, alone
   on the host, one at a time, and the branch moves on green. A lane runs the same command as a **reflex**: its
   build, its own tests and the games its item names first, then a fixed short list, stopping at the first red;
   it writes no receipt and proves nothing to anyone but the lane. The pass's gate is the second kind and runs
   once a tranche: every game dense with nothing kept, the verifiers, the clock, the mutants.
5. **The gate holds its own ceilings**: the stand-ups of a kept game in a run equal the games (the fixture audit
   counts them), and a walk's instructions a state and a gate's CPU-seconds are pinned numbers that fall freely
   and rise by a ruling. A landing that adds a walk is red.

**A closed battery is eight rows of data and its files**; a new one is rows, files and at most a rider. Its
module's tables and pins move to a table the walker reads; `held_gates.rs`' rules stay code.

**Projected, none of it run**: a reflex, 21 to 29 s of build and 30 s of walking (about 90 of the shorter games
on twelve cores); a landing's gate with the walker unchanged, the changed crate's build and tests, under two
minutes if the client's 278 s of tests are run twelve wide; a landing's gate with the walker changed, about
3.7 minutes of sparse walking, the captures beside it and a build, five to eight minutes; the pass's gate, about
7 minutes of dense walking and the rest, under twenty. Today's are 18 (a lane's median), 30 (a booking's) and
44 (whole).

**How the old tests retire.** ~~One mutant seen red by both.~~ By its assertions (DECISIONS 224 §7): they are
listed by family, the unsaid ones included; on the unchanged sim every value the old test observes equals the
row's, dense and cold; every family is seen red on both sides at the same coordinate, the reader's by perturbing
the row or the pin and the walker's by a mutant of the sim a rider; and the outside attacks are ruled on. A
family with no witness keeps its old test.

**Not established.** The riders' cost over the 368 (measured on eight); the sparse walk's
time over them; ~~whether a line has ever parted and healed inside sixteen states~~ (it has: 34 of 1,725 parted lines
disagreed on fifteen states or fewer and two games on one state alone, 224 §1);
the captures' cost walked once (their 2,848 CPU-seconds today are under the kept walk and the whole gate's
verifier); whether the walker's executable is byte-identical across two builds of an unchanged tree in two
worktrees (it need not be for part 3 to be sound, only for a lane to share the gate's rows); the client's tests
twelve wide.

**What two outside readings changed** (the pass of 2026-12-29, evening; DECISIONS 224; each claim's verdict is
`docs/audit/2026-12-29-tests-design-readings.md`). The parts stand; four of their sentences did not.

- **Part 1**: a check on a kept game is a rider (reads, may clone, never ticks), a reader (reads a row or joins
  it with evidence outside the walk, and always runs) or a registered fork (ticks off the spine, counted apart).
  The guard counts the games and the forks.
- **Part 2**: a row says its stride and holds the twelve lines' agreement state by state; a moved pin's row and
  an open row are dense at the landing's gate; what a sparse walk missed is placed by walking that one game on
  each landing between. Which lines are dense at a landing waits on the sums' cost a line.
- **Part 3**: a row is kept under the walker's executable, its ask, every file opened with its role and hash,
  every absence branched on, and its stride. An expected answer is never in it. **A test binary's verdict is not
  kept** until an opener lists what the binary reads and fails a read outside it: the fixture audit is
  test-only code in rondata and lists nothing for the client, the sim or the sweeps.
- **Part 4**: the gate's script reserves from the host's one budget, caps a reflex under it, and reads a row
  for every game asked or is red (224 §9).

## What a test binary reads, and the list it is held to (item 5770)

DECISIONS 224 §5 keeps no test binary's verdict until what the binary reads is listed and a read outside the list fails.
This is that list. It keeps no verdict and skips no test.

**A recorder stands in front of the reads.** `tools/isolated_tests.py` loads `tools/reads/recorder.c` into every test
binary (`DYLD_INSERT_LIBRARIES`, set by `env` as the last word before the binary, since the programs a gate wraps it in
are Apple's and drop the variable). It stands in front of the libc calls that take a path, a variable or a child, makes
the real call and writes a row. No test is changed. `tools/reads.py` judges the rows when the binary ends.

**The declared list** is `docs/audit/reads/<binary>.tsv`, a line a read: a role (`tree`, `install`, `ron-data`,
`ron-golden`, `export`, `cache`, …) and the path under that role's root, `*` inside a component, `/**` for a whole tree.
A third word, `always`, keeps a row for the tests of `always.tsv`: the guards read the whole repository. A third word,
`asked`, lets any test ask for a path and list it, and open nothing of it: the walk's readers stat every source under
`crates/`, so a new guard that opens one is red until it is marked. No row holds a new guard over `tools/emu/` or
`tools/gamelog/`, which the emulator's children open. **The record** is what the run did read, each with its hash, in
`<report>/isolated/reads/<binary>.tsv.gz`; a kept verdict would be keyed on the record and never on the list.

| what a run can depend on | held |
|---|---|
| a file opened | yes, with its hash; over 64 MiB by its stamp: size, time, inode and the inode's change time (item 5785) |
| a library loaded | yes, with its hash: the binary's or a child's, linked or by `dlopen` |
| a file found absent | yes, whichever call asked |
| a file that was refused | red, whoever made the file, until a row `refused` `<role>/<path>` says it is meant; declared, it still keys nothing |
| a file asked about | its stamp at the call, which a mode or a link count moves too; `there` where the call says only that it stands; `directory` for one, whose time is no value; an `@` after any of them where the name is now itself a link. **The walker's file, which Cargo lays anew at every call, is said by its hash, size, time and mode, and not by its inode or change time** (`reads.LAID_ANEW`, item 5792) |
| a link a call was told of, `realpath`'s and `readlink`'s on their way too | `link:` and where it leads, held to the call (item 5785) |
| a directory listed | yes, with the hash of its names, held to the directory's time at the call |
| a program along `PATH`, a file looked for over the tree | the place it was found, and each place before it where it was not |
| a variable | each one the binary asks for by name; and every `RON_` and `ATTRITION_` variable it was started with. The values are the process's own, hashed by the recorder, never the runner's. A child's own questions are not seen |
| the binary, and what was asked of it | its hash, and a row `selection` for each process's arguments |
| a child's program | its hash, held to its stamp as it started |
| a child's reads | where the recorder could enter it (`uv`, Homebrew's `python3`, our own binaries), through any number of processes. **Not in an Apple program** (`/bin/zsh`, `/bin/sh`, `/usr/bin/git`) **nor in anything it starts** |

The walker is such a child, and its reads are its tests'. Rows walked before the tests and handed to them
(`RON_WALK_ROWS`) are read as files, and what their walker read is in no record: a gate that walks first runs the walker
under the recorder too (`reads.recorded`), and keeps the rows' directory where the list has it (`target/release/walks`).

A child that never said it had started is `opaque`: the list names it (`opaque`, `zsh`), and a test that starts one is
in `always.tsv` or the binary is red. So a list with an `opaque` row is whole only for a run without the tests marked.
Not held at all: the clock, the process table, the network, the GPU, the host's core count. Apple's sealed volume is one row, its build.

**What is red, and how.** A read no row holds, an opaque child of an unmarked test, a marked test the binary no longer
has, a binary with no list, and an import of a libc call the recorder does not cover (`reads.UNSEEN`, a list by hand):
exit 102, which no failed test gives, so a lane forgives nothing. A run with no record, fewer records than processes, a
record with no `start` row or a row that cannot be read is 125, an infrastructure failure; so is a variable whose answer
is not what the process was given and that it did not set itself. `UNSEEN` is asked of the test binary, of no child. The recorder stops the process (125) if it cannot write a row.

**`always.tsv`** marks the guards (the tests whose subject is the repository), the tests that start an opaque child and
the one that times the host. A later gate that keeps a verdict runs these in a process of their own and records the rest
without them: a cache one test fills and another reads is credited to the first alone.

**The record says what forbids keeping it** (item 5781), in rows `unkept <why> <how many>` that a keeper reads first: `failed`
(a process that ended badly after its last test's `ok` too),
`always` (tests of `always.tsv` that ran), `opaque`, `unsaid` (a verdict not told by its test's name), `moved` (a file that changed
between the call and the end), `replaced` (one the run read and then put its own in the place of, as the walker does), `refused`,
`red`, and each `RON_VERIFY_` variable: such a run is a cache's check, and the next one is to check it again. The rows `verdict`
hold the exit, the counts and each test's own word. A read under a run's own directory (`PER_RUN`) is of a path a process of that
run made, or it is a complaint; a hard link the run made is a read of its file; the host's temporary directory is listed by no test.
**A name in the temporary directory that a run found absent and then made is a row** (item 5790), held by no list: a file of a fixed name
left there is another answer the next time, and the unit runs. So a test that leaves litter is never kept; the check between two records leaves such rows out, for Python draws its names by letters.
**A program or a library is a row by the name it was asked for by too**, a `stat` beside the `program` or `library` row of what stood behind it: a spawn and dyld
follow a link and tell nobody. Where nothing is there the row is `absent`
(item 5798), and a link that leads nowhere keys nothing. A name by `@rpath`, or a bare one, is not asked.

**A test is given the variables named for it and no other**: `reads.ENVIRONMENT`, and the `env` rows of its binary's list, which
hold what its children ask for too. Every one given is filed with its value's hash, and `environ` with the hash of the names. A
test that needs a new variable is red (`asks for env NAME`) until its list has it; **a script's `os.environ` is not seen**, so a
name only a Python child reads is added by hand. A binary beside the library skips only names it holds. A width
(`reads.WIDTHS`, a reason each) is a row `width`, beside the key and not in it.

**A verdict is kept by the process, at a booking gate** (items 5782 and 5786, `tools/kept.py`; its `KEEPING` was turned on by the pass of
2026-12-31, DECISIONS 229 §1, and only a pass's edit turns it). Each process of rondata's library has a record of its own, and a group's marked tests run in one beside it. The
last green record of each unit of one binary stands in `target/reads/kept`; it is replayed against the host row by row,
and the gate says `Kept: N of M units were not run` (a gate that keeps none: `would keep N of M units, S of T CPU-seconds`), with why the others were not. **The standing check**
holds each such unit's run to its record, verdict by test and read by read: at a whole gate a difference exits 105 and sets
every record aside; those of another binary or another recorder are a miss and no red. What such a gate says otherwise is `kept.WHOLE_SAYS` and `WHOLE_READS`, a reason each, for the check alone.
**What the check says of the odd ones** (item 5791). A row the host changed under the run is no miss, nor what the run then read of that place, or of a name new in a
directory whose listing moved; the unit's verdicts and every other row of it are held all the same (`N in part`). A binary beside the library held to
nothing is named, with why (`Kept: held to nothing:`). `tools/gates.py`'s `held/kept` is of those kept since the last whole gate, each held on the binary it was kept on.
**Which tests were not run** is `<log>.kept` beside a booking gate's log, a line a test: in the log each is a line `ok` as one that ran.
A group that ends badly after its last `ok` is said (`ended badly:`), and is exit 125 where it ended on that. `Shell:` names each `RON_` and `ATTRITION_` variable the
caller had and the gate did not write, for one of them may narrow a test.

**When a record does not stand** (item 5786). *A red unit has none*: as a test's `FAILED` is seen, its process still running (item 5797), a line of its moment and its name goes into the store's `red`,
whatever the gate then ends on, and no record that holds it is read again; so for a unit that a gate which is not whole finds unlike its record.
A gate that files takes out only the names whose units it wrote, so another gate's in the tree stands; where a name cannot be written, or `red` be read (it is put aside as `red.unread-…`), that binary's records go.
*The tools and the lists head the store*: one digest of `kept.py`, `reads.py`, `isolated_tests.py`, `test_runtime.py`, `lib-rondata.tsv` and
`always.tsv`, and under another it is empty. *While `target/reads/kept-drift` stands* nothing is kept or filed and every whole gate exits 105, with what was
found in it: **whoever mends the recorder removes the directory by hand**. *A verdict is kept at a booking gate alone* (`--booking`), and only of a unit
that a gate with no test left out has too, for a whole gate holds no other to its record. What a kept unit left in the run's directories is put back and is the run's own; two units that left one window's row put it back once, and where the rows differ the later unit runs (`another row of one window`).

**The drain's sequence** (DECISIONS 229 §4). A whole gate holds a kept unit to its record only where a landing's gate left that record on the same binary under the same
tools: on a commit no booking gate ran it holds none, and is red on nobody. So at the drain: a booking gate at tier 1 on the drained commit, scoped to a base that moves
`rondata`'s crate (so that every unit of a whole gate is asked), and then the whole gate on that commit. Where the drained commit is the one the last landing's booking gate
ran on, that gate is the first half. `target/reads/kept-drift` in the gate tree stops every whole gate until a hand that has read what was found in it removes it.

**A whole gate's own red is told from the keeper's by a run** (items 5794 and 5800, DECISIONS 231 §2): the unit once more, as its record's gate said
the verifiers and the stride, under `again/` of the report. The record's rows and verdict again: 101, no store aside. `FAILED` by its tests, or green by other reads: 105.
A run not made, one that ended on another exit, or one red by a row that had moved by then tells nothing: 101, `not told apart`. **A stop under it loses the check**: its
`Kept: not held:` lines name the tests to run by hand. What follows from a row that moved is not compared, and the record goes; a row nothing explains is said in that line.

**A binary beside the library is a unit too** (item 5787), under the same word and the same rules; one keeper, and a store of its own for each under
`target/reads/kept/<binary>`, with its own list in the head. It runs as two processes, its tests in `always.tsv` and the rest (`isolated_tests.halves`), at every kind of
gate: the first always, the second where its record does not replay. The first is asked for by name and the second by what it leaves
out, so a test nobody named is run; a process that said another number of tests than it was asked, or another's name, is exit 125. The gate's log has one block and one
`test result:` a binary, kept or run, and `Release lanes:` says how many were kept. A record short of a test's verdict, or the library's of a measurement, is none (item 5797); two test binaries of one Cargo kind and name stop the gate, for a list, a record and a store go by it. **A whole gate is red for a binary none of whose records could be held**, unless a row of it moved.
Under `RON_VERIFY_EMU` a sweep runs the emulator again on a hit, so it reads some 600 rows more than its record holds, `uv`'s and Python's own: `kept.EMULATOR_RUN` names
them, for the check alone and one way, and a script of `tools/emu` or a file of the install read beside them is red as before; so is an answer of its cache that the record does not name.
What a gate says of its units, and what it files, comes once, after the last binary.

**The tests' `PATH` is the gate's** (`test_runtime.TESTS_PATH`, set in `child_environment`), not its caller's: each session's shell had another, and it is a
row of every record. A program a test comes to need elsewhere is an entry there. **What says who launched the gate is given to no recorded test** (the library, the binaries beside it and the walk; the offline, debug, guard, merge-pin, clock and doc-test steps still have the caller's, and none of them is kept; `reads.WITHHELD`: `LANG`, `LC_*`,
`TERM`, colours, `CI`, proxies, `RUST_*`, `PYTHON*`, `UV_*`, `XDG_*`): a terminal's gate keeps what a session's left. A name a list comes to hold is ours, the machine's (`reads.ENVIRONMENT`) or withheld, and a test holds each list to that.

**What is held, and what grew.** The release step ends with two lines. `Reads: 13 of 15 binaries held to their lists by all
their tests` names the two others at a whole gate: `bin-rondata` has no test, and the clock's one game is played in the
`clock` step by plain Cargo, unrecorded, so five tests that read nothing hold its list (`tools/reads.py run test-clock`
judges it). `Lists: +N -M rows since <base>` counts the rows a
branch added, and names each whole tree it opened to every test.

**The archive is one root.** `ron-golden **` and `ron-data **` stand for rondata and the client: exact, the list was
102,951 lines and each new capture a red. The record names every file of it all the same.

**What it costs**: nothing measurable in the tests (the coverage walk 262 s of user time recorded, 247 and 281 bare),
and 30 s to judge rondata's library when they are done.

**To add a read**: add its line, or run the binary (`python3 tools/reads.py run <binary> <executable>`) and
`python3 tools/reads.py learn <binary> target/reads/<binary>.rows.gz`, which keeps the patterns that still hold something.
A run under another selection reads less, so `learn` is for a whole run. **And for both gates' runs**: a
whole booking gate sets `RON_VERIFY_EMU`, `RON_VERIFY_ORACLE` and `RON_VERIFY_SETUP_OBSERVATIONS` and a lane's does not,
and under the first each sweep starts `uv` on a cache hit too; `learn` takes the rows of both. A red binary prints twenty
complaints, each a line its list lacks, and a count. A red binary's rows are kept
(`<report>/isolated/beside/<binary>.rows.gz`, `…/rondata/reads/*.rows.gz`), so a gate that was red teaches the list
without another; a green one's are deleted and its record stays. `learn` never writes a `refused` row: that one is for a
hand.

**The sandbox was tried first and holds less.** Under `sandbox-exec` a refused read reaches the test as an ordinary
error, which many tests here take for "missing, skipping"; a file that is not there is never refused, `ENOENT` coming
back before the policy is asked; `SIGKILL` on a denial names neither path nor test; and the host's log gave no line.

## The finished walk, measured and read (the pass of 2026-12-30; DECISIONS 225)

**Measured** on the gated tip `769586d0c` with no lane out: the gate tree's own walker, twelve threads, under the host's
budget, five readers reading beside it.

| the 368, one walker | wall | CPU-s | peak | instructions |
|---|---|---|---|---|
| a landing's ask, `16 on units, guys, world, leaders, builds` | 258 s | 2,946 | 1.76 GB | 41.99 × 10¹² |
| dense | 448 s | 5,064 | 1.85 GB | 70.32 × 10¹² |
| `100000 on` every line, with its asks and two readers | 232 s | not timed | 1.70 GB | not timed |

368 rows at each and none red. The landing's walk was projected at 228 s and read 285 s beside three lanes (item 5768).
All twelve lines on every state at a landing is 190 s more. The third row is the floor: ticking and two states a line.

**Rows are kept, and were unchecked.** `walk/reader.rs` (`rows_in`) keeps what it walks under `target/release/walks` and
takes a row again whenever its head is equal, so a gate at an unchanged walker walks nothing: the drain's second whole
gate read the first's rows, its readers 174 CPU-seconds of a library of 15,384. The pass's cold dense rows are those
kept rows byte for byte, 368 of 368; a row of the landing's ask differs from its dense one. ~~No gate makes that
comparison yet~~: the walk's step does (below).

**The walk is a step of the gate** (item 5769; `tools/walks.py`, called by `tools/isolated_tests.py` between the
workspace's build and the first test). The tests' own binary writes the asks and counts them against the batteries' 368;
the walker that build left leaves a row for each under the recorder and the budget; the tests get `RON_WALK_ROWS`.

| the gate | the step (`--walk`) | what is checked of a kept row |
|---|---|---|
| a booking's whole one | `cold`: every game, dense, in a directory of its own, whose rows then stand | every one |
| a booking's scoped one, a lane's `--whole`, a lane widened | `landing`: the games whose rows do not stand | eight, walked again, drawn by the commit's hash |
| a lane that names its tests | `off`: the readers are left with the timed tests; one the word keeps walks its own | none |

- **Its reds are its own and no test runs after one**: 125 for a walker that did not exit 0, a game with no row, a row
  with no body or of another ask; 103 for a kept row that is not what its walk says again, and all that stood are then
  set aside; 102 for a read outside `docs/audit/reads/bin-walk.tsv`. A row a sim's panic made red is a game's.
- **A landing's walk takes the seats nobody else holds** (item 5802). Its lease is the eight seats by right, asked and held as
  before; where more games are due than that, a crew in it runs about 130 walkers, the dearest first by the `states` of the
  row that stood, and one more on each seat the host lends. The seats it is lent are asked again each second, so it grows
  when the merge's pins end. A whole gate's walk, and a landing's that keeps its rows, are run as they were.
- **The stride is the gate's word**, whatever the shell held, and each test process that reads rows is held to it
  by what it says under `RON_WALK_SAID`. At a
  landing's a game is asked dense where its pin parts, where it has none, and where the branch moves its entry
  (`RON_WALK_DENSE`). A dense row answers a landing's ask on the states that asks for (`walk/reader.rs`,
  `into_a_landing_s`), so a landing after a whole gate walks nothing at the same walker; a sampled one answers no dense ask.
- A sampled row that parts is walked again dense, for the state it parts on.
- **No row of a walk that ended red is the next gate's** (the pass of 2026-12-30, second; DECISIONS 226): on any of those
  exits what the step put in place or walked again is set aside, `walks-red-<commit>-<pid>`. Before, a 102 and a 125 were
  green at the next gate. A gate killed by `kill -9` ahead of its receipt still leaves what it had walked.
- **The processes that read rows are counted** against `release_gate.row_readers` less those the gate leaves, and any
  other number is 125; a game asked with no take, whose sums nobody scores, is named.
- **Twenty-nine old tests run in the whole gates alone** (`release_gate.WHOLE_GATES_ALONE`, each beside its readers): the
  ends of the closed games, the ends of the thirty-seventh to the forty-sixth, the arms of the thirty-ninth on, the gates
  and the orders of the forty-third on, and `coverage`'s walk of every window, whose one reader reads the run's own rows
  (`WINDOWS_READERS`). A lane whose own word names one runs it, and the windows' walk by its own name alone.

**A row's key is what its walk read** (item 5777; `walk.rs`, `walk/reader.rs`; the readers' A3 to A6 and A9). Its head
names the walker's executable, the install, the recording and the take by their bytes, and the ask by its text.

- **The install is the bytes of what a walk opens** (`walk::OPENED`: `masks.txt`, thirteen tables of `Data/`, the
  scripts, the animations and the `_disp_` heights of `art/`, the map styles, the cliffs, the tribes) and the names of
  what it only asks for (`walk::ASKED`, the `.bh3` a building's `zbuffer` names). No time is in it and no other file of
  the 12,601. The lists are by directory and pattern, so they hold a few files that no walk opened yet.
- **The list is held by the recorder**: the install's rows of `bin-walk.tsv` are those two lists and a test says so. A
  file a walk comes to open is exit 102 at the gate until it is in the head. Of the archive it may open a recording and a
  take's `rontrace.log` or its `.sums`, the head's own words, and the same test asserts the list's five roles (item 5778).
- **The walker is no older than its build's own files**: `Cargo.lock`, the five manifests, the toolchain and
  `.cargo/config.toml` are sources of the crate by `include_str!`, so rustc's dep-info names them to the reader's
  `newer` and to Cargo alike. In `newer` alone, a comment in a manifest would leave a walker that no build makes newer.
- **A red the play did not make is no answer**: `red ahead of an answer: …`, for a walk past its limit, tables that did
  not open, a panic ahead of the first frame, a file changed under the walk. Whoever reads next walks it again. A panic
  of the play stands, on demand; the gate's step walks every red again.
- **The head is made ahead of the walk**, and the files are held to their inode, length and time of change when it
  ends. A reader does the same for the walker it started.
- **The walker's environment is by name on demand too**, the gate's list. Of the four variables it reads beside, three
  print a line and `RON_LOAD_MEMO` reads the same tables again: none is in the head and none reaches it.
- **No rider asks what writes** (`walk/writes.rs`): 26 functions of the sim put a copy in the pathfinder's cell behind
  `&self`. Nothing of the crate that a walk runs calls one, and a new cell in the sim's structs is red until ruled.

**Nothing made a walk dense, and nothing bounded the stride.** ~~Any width over 1 is legal; a green prints none~~: since
item 5776 two are legal, dense and `walk::LANDING`, any other `RON_WALK_STRIDE` is red, a sampled row's lines are held to
the ask's stride and not to their own, and every process that reads rows prints `WALK STRIDE …`, green or red. The third
row above was the proof: the tenth battery's two readers passed on rows of two states a line. ~~What a gate asks is still
the shell's; a pin a landing moves to whole still passes sampled~~: the gate says the word, and asks that row dense.

**Where the drain's library went, by family** (`gate-drain-1247b`, user plus system, the rows kept so no walk in it):

| CPU-s | tests | what | at a landing's gate, by DECISIONS 225 |
|---|---|---|---|
| 174 | 186 | the readers | every gate; their walk is the gate's step, 2,946 where a row is not kept |
| 4,504 | 273 | the old scores | tier 2 already, but the anchors; gone after the attacks |
| 841 | 3 | the old `game_end` | tier 2 once its count is held and its winner seen red |
| 2,275 | 27 | the old arms, ends, gates and orders held | tier 2 by family (225 §4) |
| 1,297 | 551 | the batteries' other tests: forks, files, pages | as today |
| 1,797 | 6 | `coverage` | as today; it falls when the captures are walked once |
| 3,232 | 1,532 | `golden`, `harness`, the pairs, words, melees, the sample | as today |
| 1,263 | 1,285 | the rest | as today |

The library took 2,094 s of wall for those 15,384 CPU-seconds: 7.3 cores busy of sixteen. Beside it and one after
another: the client 216 s, the four sweeps 692 s with their verifier on, the sim 125 s. **What packs the library so
loosely is not measured**, and at twelve cores busy it would be 21 minutes for 35.

**What the readers changed in this document's earlier sections.** "15 of 15 binaries" (item 5770) is 14 and an empty
one: the clock's test is skipped where a clock step follows. "A kept verdict would be keyed on the record": the record
is no key yet. A library loaded by dyld is in no row; a refused read is a file that stood; the variables are the
runner's; a program earlier on `PATH` moves nothing (item 5778). "266 score tests" beside the 368 are 263 and three of
no battery. The findings, each with its lines, are `docs/audit/2026-12-30-tests-walk-readings.md`.
