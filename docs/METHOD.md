# The method

How the long middle was run: the rules for booking an item against a score,
for pinning a word with its widening, for captures and for readings.
`CLAUDE.md` keeps each rule in a sentence, and **this file keeps what a
`residue`, `chapter`, `coverage`, `reading` or `sweep` item needs beyond
those sentences**: such an item reads it before its first probe, and its
brief says so. The driver reads it when it books one. Where this file and
`CLAUDE.md` differ, `CLAUDE.md` is the rule. Amended in place. "The
commander" in a clause below is the driver (`docs/LOOP.md`, "The driver").

**The clauses as they stood to 2026-12-18, each with the case that taught
it, are whole in `docs/audit/2026-12-18-method-as-it-stood.md`**, with the
four sections that only repeated `CLAUDE.md` (the definition of done, the
behavioural check, the conventions, most of the tooling). They were moved
out of `CLAUDE.md` by the seventy-sixth pass, 2026-11-09 (`docs/DECISIONS.md`
entry 116).

## Booking an item

- **An item is booked with the score it moves**: the headline, or a
  sub-score the queue names, and the item nearest the headline's first
  divergence is the default. **A finding that names no score parks in its
  item's journal** (`docs/DECISIONS.md` entry 125): the queue holds only
  what names the headline's frame, a floor, or a takes-chain to one. A
  residue or chapter item books only when another track's frame needs one
  (entry 133 §7).
- An item that turns out to be something else writes its successors in its
  own journal, and a session that moved no score says so in the handoff.
- **A word that moved lands with the value diff beside it**, in the dump's
  own coordinates on the frame it moved, because a draw stream can agree on
  a wrong destination for a long time. **A widening's row count is not
  one**: the value diff names the record, the field and both sides' values
  on the word's frame or, where nothing dumped parts there, on the frame
  the state first parted, walked back from it. This is the stopping rule
  for the long middle: only the number says whether the whole is
  converging.
- **A residue item is booked by its frame and its draw delta**; a
  mechanism its title names is the previous item's hypothesis and is
  written as one (entry 42). **A hypothesis the floor kills is not built by
  the item that killed it**: it parks with its kill, and the booking is a
  frame, never a promise to build a name.
- **A capture is a draw-stream trace first, detail on demand** (entry 41):
  whole length at `cover=0`, then a windowed re-run sized to the word,
  **from the last dumped block when a gap leaves it near**; the click-free
  lane unless it needs the mouse. Overlap the neighbours, six blocks each
  end; `samegame.py` exits 0 on nothing in common, so assert the count; **a
  detached capture waits on `waitrun.sh`**; **a `cover=1` twin passes
  `--twin <its sibling's dir>`**. **A value question takes a packet before
  the first print.**
- **Grep for the derived quantity, the SHAPE and the GATE**: a term zero in
  every dump is zero-valued or switched off; **a never-cleared field
  asserts a CHANGE, not a value**.

## Diffs before readings

**Prefer a diff to a reading, and convert readings into diffs.** Reading is
how we find out what to check; a differential check against the original's
own dump is how we *know*, and it keeps knowing on every later commit.

- **When the original dumps a record, diff the whole record**: every slot,
  every field, **and every unit on the frame, not the ones the brief
  names**. A call chain names a function, never a cast, and the whole cast
  either side of a frame answers "who changed" without a hypothesis. **A
  row is a field, never a unit**: a key that collapses a record's fields
  hides all but the first for the rest of the run. The blocks a residue
  count gates on the position are read again at the parting, because the
  frame a position parts is the frame a word is read on.
- **A word is pinned with its widening.** The first item on a new word
  compares every dumped record on the word's own frame, both directions,
  and the pin names that test (`rondata::diff::testkit::WIDENINGS`) or the
  item that owes it; no item that names a mechanism runs on a word whose
  widening is not on file. A value diff read a few frames past the word is
  not the widening.
- **A widening's own framing is a hypothesis** too: a stanza writes what
  would kill each reading before the run, **and a killer tests the claim's
  own unit, never the first row**. **A payoff probe changes only the frames
  under test.** **A probe of a decision the original makes mid-frame runs
  inside the decision**, never at the frame boundary. **A dumped record's
  slot index is not an identity**; compare on what the slot holds.
- **A finding that can become an assertion must become one before its
  audit is closed.** A second reading's budget is best spent on *what to
  assert*, not on more prose.
- **Diff first, then read what no run reaches.** Before a blind reading,
  widen every dumped record the mechanic touches; then brief the readers
  with the mechanic's *never-executed* functions, not the whole mechanic,
  and ask each claim to name the capture that would falsify it: the ini
  category, the frame, the field. The soak tests the simulation against
  itself (determinism and termination, never fidelity) and stays for that.
- **Grep the dump before booking a reading**, and **grep this crate for a
  field before reading the original's writers of it**: a comparison against
  a field this crate does not carry is a comparison against nothing.
- **Read what the tree says it left out, by name, before the original.**
  `tools/seams.py` prints the live `SEAM`s and the "not modelled"
  paragraphs that name a word's chain; `tools/standing.py` puts a
  widening's standing keys beside who in `sim` reads them (entry 56).
- **A quiet field is checked against the reader before it is called
  agreeing.** A key the dump prints that nothing parses cannot part;
  `rondata::diff::coverage` pins every such key on the headline windows, a
  reader added to the harness is added to its driver, and a key a landing
  reads leaves the pin in the same landing. **A word's widening puts its
  window in the coverage driver**: the pin walks only the windows it is
  handed. **And the compared pin walks the newest word's window**: a field
  pinned as uncompared on a closed pair's window is a field nobody watches
  on the open one.
- **Grep the disk before booking a capture.** Book the capture only for
  what no record already on disk can answer, and **the booking cites what
  the disk could not answer**. It orders the *booking*, not the screen: an
  idle screen may still run the capture lane. **A field is cited for a
  question only when its write condition can answer it**: a footprint
  written on one branch is silent on the other.
- **Where a reading's product is a formula, the implementation is a pass
  of the audit**, so build before ratifying, or alongside: a row read as
  "additions, as cited" is exactly the row nobody re-derived. A mechanic
  whose reading yields predicates and call graphs does not have to wait.
  This one is a **default, not a gate**.
- **A claim that needs a behavioural check is written into the document's
  open questions with the check named**, and when the check is the cheapest
  way to settle it, it is run rather than deferred (the recipe is
  `docs/ORACLE.md`, "Running a check: the recipe in one place").

- **A parting on several lines is asked "one cause or two" by a splice,
  before a build.** Hand ours the original's act as commands in a copy of
  the recording: the lines that then agree followed from the one cause, and
  a line that still parts is a second leaf with its own state. Row 2056's
  parting on 23,113 was eight lines and one cause, shown so in thirteen
  minutes (the tranche of 2026-12-28, `gates/pass-1242-runner-1.md`).

The reason reading does not go away is coverage, and it is measurable: the
trace's report (`tools/trace/report.py … blind docs/`) lists the functions
`docs/` cites that have never executed in any traced game. A diff can only
check what a run reaches, so for those the reading is the only evidence
there is. **Every behavioural run shrinks that list**, so the list is the
queue of runs, and a run that lights up a whole family is worth more than
one that lights up a function.

## Tooling, beyond what `CLAUDE.md` says

- **Ghidra** is 12.1.3 (`brew install ghidra`, a formula; it wants
  `openjdk@21`). `tools/ghidra/run.sh` runs the one-off scripts that
  `analyze.sh` and `export.sh` do not.
- **The original**: free WineHQ Stable 11.0 with DXVK-macOS for the one
  D3D11 device the game asks for. `tools/gamelog/prefix.sh` builds the
  prefix and `focus.sh` is the single window query; System Events clicks do
  not reach the game, `cliclick` does (`docs/ORACLE.md`, "Off CrossOver";
  `docs/DECISIONS.md` 32). The lane lock is keyed on the capture script's
  pid and the game's, carries each pid's start time, and releases itself
  when both have exited.
- **`tools/emu/callfn.py`** runs under `uv run`. It is free for a pure
  function and an hour of synthesized state for one that reads a singleton.
- **A packet** (`tools/explore/frame_snapshot.py`, a `RON_STATE_FRAME`
  tracer build; entry 47) **is taken at the word's own frame, read as a
  logger frame**; it is a second game on the single capture lane, about 4
  minutes and 843 MB. `tools/recomp/step4.py` runs a function on it with
  its writes watched; `tools/recomp/lift.py` is the native twin for a pure
  function and the float oracle on chosen inputs. Not for "why did it
  diverge", which is the draw stream's.
- **The lab**'s claim ledger is `docs/lab/LEDGER.md`. Its click-free
  capture lane is a `RON_AUTOSTART` tracer build and starts most pairs
  rather than all of them.
- **A release backtrace prints no frames** unless the probe's run sets
  `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only` (DECISIONS 148 §7).
- **A render item on a particle-shaped effect reads the packet's emitter
  lists first**, keyed `(who, o)`, with each emitter's `start_time` and
  `end_time` (`frame · 67`) set beside our walk's state, before it reads
  `UnitData` or builds (items 4482, 4490).
