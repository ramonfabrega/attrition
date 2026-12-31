#!/bin/zsh
# The reflex lane: the paperwork guards, in debug, in seconds — run this
# between edits. `guard.sh [filter …]` also runs the named tests (the
# current item's), in `sim` and `rondata` both, and names a filter neither
# ran. The full `--release` diff suite stays the gate: before a commit and
# after a document rewrite. This script is the loop, not the definition of
# done.
#
# `guard.sh --pregate [filter …]` is a lane's before its gate: every step of
# the gate that takes seconds, from the gate's own list (`tools/pregate.py`).
#
# `RON_LANE=1` is a worker's: the tests that read the queue's handoff
# against a pin are the commander's to turn green at the merge
# (`tools/release_gate.py`, `COMMANDERS_LINES`), so a lane skips them here
# and runs everything else. `release_gate.py --lane` sets it.
#
# Run the same source checks as the release gate before building anything.
set -e
cd "$(dirname "$0")/.."
# Standalone guards join the same budget as gates, with the reflex's own
# reservation: 2 slots and 4 GiB (3 GiB measured), a 16 GiB ceiling for the debug rebuild an
# edit can cost (DECISIONS 75 — the first cut reserved the whole host and a
# lane's reflex waited behind every gate on the box). The 2 slots are its
# draw, not an under-count of `CARGO_BUILD_JOBS=8` (item 5357, at host load 58
# to 15): 1.33 cores on the wall's mean cold (160 CPU-s over 120 s, 3,704 MiB),
# 1.13 warm, 1.00 and 1.07 after a `sim` and a `rondata` edit, never more than
# three `rustc` at once. Eight jobs is a ceiling the debug chain does not
# reach, so a lower one would buy no core. Gate admission supplies
# the child-local marker to avoid acquiring a second lease while holding the
# first. This is a cooperative marker, not a security boundary.
export CARGO_BUILD_JOBS=8
export RUST_TEST_THREADS=2
# Before the admission: each of its steps takes its own.
if [ "$1" = "--pregate" ]; then shift; exec python3 tools/pregate.py "$@"; fi
if [ "$RON_GUARD_ADMITTED" != "1" ]; then
  exec python3 tools/resource_budget.py --cpu 2 --memory-mib 4096 --limit-mib 16384 -- \
    env RON_GUARD_ADMITTED=1 zsh tools/guard.sh "$@"
fi
# `--built` (the gate's guard step, the thirty-fifth steer): the guards on the
# release profile, using `--lib` so the `sim` and `rondata` library test
# binaries are built here and reused by the release step (the sweep integration
# targets, `rondata` bin, and `client` build in the release step's `--no-run`).
PROFILE=()
BUILT=
if [ "$1" = "--built" ]; then PROFILE=(--release); BUILT=1; shift; fi
# `--built --sim-left` (DECISIONS 197 §2): the gate of a lane that touches no
# path the sim crate is built from (`release_gate.py`'s `sim_crate_left`, the
# rule its release binaries follow) leaves the debug library below to the
# booking gate, which runs it on every merge.
SIM_LEFT=
if [ -n "$BUILT" ] && [ "$1" = "--sim-left" ]; then SIM_LEFT=1; shift; fi
# `release_gate.py` sets `RON_GUARD_PRIOR_STEPS_DONE=1` when its own `pins` and
# `fmt` steps each passed on this tree, and these three checks (~11 s) are then
# not run again. It does not wait for its `offline` step, which runs beside this
# one (item 5788) and has the five suites below: an offline red is the gate's
# own, and one a lane leaves to the booking gate has that step run the five.
# Standalone `guard.sh` and `guard.sh --built` run all three.
if [ "$RON_GUARD_PRIOR_STEPS_DONE" != "1" ]; then
  # The source pins, with nothing built (Loop 4070): 4063's builder ended a
  # production file in an inline test tail, this reflex reported nothing on
  # `diff::start`, and a whole gate went red on the pin at minute 49. Under a
  # second; `diff::floors::tests::the_pinned_shape_is_the_tree_s` stays the
  # authority and runs below and in the release suite.
  sh tools/source_pins.sh
  # The format, with nothing built (the pass of 2026-11-22, second; DECISIONS
  # 152 §6): an in-session builder never runs the gate, so this script is the
  # only place its tree is asked, and it was not. Item 4551's merge went red
  # on `cargo fmt --check` at the booking gate's fourth step. About a second.
  cargo fmt --check
  (cd tools/explore && python3 -m unittest -q test_brief test_queueledger test_guard_reflex test_corpus_pins test_sweep_gen.FamilyRegistrations)
fi
if [ -n "$RON_LANE" ]; then
  # The journal's gate quote cannot exist before the lane's gate has run (3277).
  cargo test -q "${PROFILE[@]}" -p sim --lib docs_guard -- --skip an_item_number_is_minted_once_and_in_its_file_s_form --skip a_journal_quotes_its_lane_verdict_and_gate_minutes --skip the_areas_sentence_is_the_table_s
  # The live areas' sentence (the pass of 2026-12-27): a lane moves
  # `docs/CLIENT_INPUT.md` section 145.5's table, and the queue's and the
  # tracks' sentence are the booking's. Lane 5676's gate stopped here with no
  # `Lane verdict:`. Forgiven only where the test read the table and says its
  # counts: a table that does not parse is the lane's own red.
  if ! areas=$(cargo test -q "${PROFILE[@]}" -p sim --lib docs_guard::the_areas_sentence_is_the_table_s 2>&1); then
    print -r -- "$areas"
    [[ "$areas" == *"section 145.5 counts ["* ]] || exit 1
    owed=$(print -r -- "$areas" | grep -oE '`[0-9]+ of [0-9]+ live areas[^`]*`' | head -1)
    print -r -- "Lane guard: forgiven, the areas' sentence of docs/QUEUE.md and docs/TRACKS.md, the driver's to write at the booking: ${owed:-the counts above}. Say it in your done line"
  fi
else
  cargo test -q "${PROFILE[@]}" -p sim --lib docs_guard
fi
cargo test -q "${PROFILE[@]}" -p sim --lib no_float
# The census of the liveness and slot reads (the pass of 2026-12-28, evening):
# a new caller of `Unit::alive` owes a row in `core/sibling_reads/alive.rs`,
# and only the sim's debug library asked, at the gate's guard step, which
# `--pregate` leaves out: item 5725's first gate was red on it. About a second
# on the library just built.
cargo test -q "${PROFILE[@]}" -p sim --lib core::sibling_reads
# The blind list (Loop 3449, the fiftieth pass): `blind::` reads every
# `name@address` citation under docs/, a journal's included, and 3442's
# booking gate was red on it alone — its journal, written after its lane
# gate, quoted the earlier red by `name@address`, and this reflex, the one
# a lane runs after writing the quote, never ran it. It skips itself
# without the Ghidra export or the kept traces; with them it is ~2 s in
# debug, so `RON_DIFF_DEBUG` lets it past the debug door (`testenv::dump`).
RON_DIFF_DEBUG=1 cargo test -q "${PROFILE[@]}" -p rondata --lib blind::tests::the_blind_list_is_the_pinned_residue
# The rest of the pins that read the tree, not a game (Loop 4070): the
# structure pin itself, the field-writer guards and the widening ledger
# (`release_gate.py`'s `PAPERWORK_GUARDS`), ten tests in ~6 s debug on the
# library the blind list just built. They read source, never a kept dump, so
# no `RON_DIFF_DEBUG`: one that ever reaches a dump refuses here, loudly.
cargo test -q "${PROFILE[@]}" -p rondata --lib -- writers:: ledger:: diff::floors::tests::the_pinned_shape_is_the_tree_s
# The queue's lines against their pins, the driver's: `the_handoff`, and the
# battery's successor and the free seat (the pass of 2026-12-06, second: a
# booking's title missed the successor's form and its gate went red on the
# release step, 44 minutes in, where this step is minutes in).
# `tools/explore/test_guard_reflex.py` holds the filters to the tests.
# `capture::readers::` beside them (the pass of 2026-12-17): the lister of
# raw opens reads source alone, and a side branch the driver merges brings
# its tests with it. `neon/lab-1217`'s tip read a record with `std::fs::read`
# in a test; the reflex was green on the merge and the pass's whole gate red
# at its release step, 27 minutes in.
if [ -z "$RON_LANE" ]; then cargo test -q "${PROFILE[@]}" -p rondata --lib -- the_handoff successor capture::readers::; fi
# The play list against its pin, the driver's too (the pass of 2026-12-17):
# `play::tests::the_play_list_is_as_pinned` reads `docs/PLAY.md`, and
# `the_handoff_s_play_line_is_the_pin` the queue's `Play:` line (item
# 5463); both live in the client, which this script never built. The driver's own P21 cell passed the reflex and turned a booking
# gate red at its release step, 34 minutes in (`gate-book-5291-5293.log`).
if [ -z "$RON_LANE" ]; then cargo test -q "${PROFILE[@]}" -p client --bins -- play::; fi
# The nations census round-trips (Loop 3972): `docs/NATIONS.md`'s generated
# tables are what `nations_census.py` emits on this tree, so a lane that runs
# `--write` to re-pin its row carries no churn it did not cause. ~3 s; it
# skips, exit 0, without the decompile export or the install's rules.
python3 -I tools/nations_census.py --check
# The sim's library in debug, a gate's step of its own since item 5788 (item 5096, DECISIONS
# 177 §6): a `debug_assert` is a guard the release suite compiles out, and
# four fixtures stood red against two of them (`coll_add`'s second disc,
# `PathData::assign`'s short source) while every gate was green. ~2 min on
# the profile the reflex already builds (2,886 tests, 108 s with the
# install); the reflex itself stays seconds and never runs it. `docs_guard`
# and `no_float` ran above on the release profile.
if [ -n "$BUILT" ] && [ -z "$SIM_LEFT" ]; then cargo test -q -p sim --lib -- --test-threads="${RON_GUARD_SIM_THREADS:-${RON_BUDGET_CPU:-2}}" --skip docs_guard --skip no_float; fi
# A lane's own cheap pins, in its gate's guard step (the pass of 2026-12-08,
# DECISIONS 180 §3): the packets' wiring, the pins that count the shared
# corpus and the lister of raw opens, `release_gate.py`'s `LANE_PINS` less
# the driver's (`diff::floors::` holds the handoff's lines, the census pin is
# re-pinned at the booking). Each is the worker's red and under ten
# test-seconds between them, and each stood in the release step alone: items
# 5127, 5128 and 5130 named a packet their take had filed only after that
# step had run, 34 to 48 minutes in. A booking gate runs them in its merge
# pins. `tools/explore/test_guard_reflex.py` holds the line to the list.
if [ -n "$BUILT" ] && [ -n "$RON_LANE" ]; then cargo test -q --release -p rondata --lib -- every_packet_is_wired_to_its_game_or_named diff::transfer:: lobby::tests::the_page_sets_every_lobby_on_disk the_rule_s_names_are_start_dumps_of_as_many_lobbies the_names_of_every_capture_on_disk capture::readers::; fi
# The item's filters, each against both crates (Loop 4040, the seventy-sixth
# pass): this ran `-p sim` alone, so a filter whose tests live in `rondata` —
# every render and diff item's — ran nothing and the reflex exited green. A
# filter no test in either crate matched is named and the reflex exits 1, as
# `release_gate.py`'s `unmatched_filters` names one; a test counts when it
# passed or failed, never when it was ignored. A `rondata` filter that reaches
# a kept dump refuses in debug by design (`testenv::dump`): run it with
# `--built` after a release build, or `zsh tools/check.sh test --release`.
setopt pipefail
unmatched=()
for f in "$@"; do
  log=$(mktemp -t guard-filter)
  cargo test -q "${PROFILE[@]}" -p sim -p rondata "$f" 2>&1 | tee "$log"
  ran=$(awk '/^test result:/ { for (i = 1; i < NF; i++) if ($(i+1) == "passed;" || $(i+1) == "failed;") n += $i } END { print n + 0 }' "$log")
  rm -f "$log"
  if [ "$ran" -eq 0 ]; then unmatched+=("$f"); fi
done
if [ ${#unmatched} -gt 0 ]; then
  echo "guard.sh: the filter(s) matched no test in sim or rondata: ${unmatched[*]}" >&2
  exit 1
fi
if [ -z "$BUILT" ]; then
  echo "guard.sh: green on the source pins, the format, the paperwork guards and ${#@} filter(s), in debug. Left out: what \`zsh tools/guard.sh --pregate\` runs before a gate, and the gate."
fi
