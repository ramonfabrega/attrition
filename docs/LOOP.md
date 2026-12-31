# The loop

The loop's machinery: the driver, the roster, the brief, the worker's
landing, the chain, and the passes. **Read by the driver; a worker reads
`CLAUDE.md` and its brief.** Amended in place. **"The commander" in a
clause below is the driver.**

**Each section stands alone and is read when it is needed.** Before a
commander's first brief: "The driver", "The brief", "The chain", and of
"The lanes" its last two parts, "A row's item, at its minting" and "Takes",
whose rules a brief's note carries. Before its first merge: "The worker's
landing" and the rest of "The lanes". "Ratification, and the passes" is the
pass's, and a commander does not read it.

**A clause here is the rule, its tool and its decision's number.** The case
that taught each one, and every clause that has retired, is
`docs/audit/2026-11-09-loop-retired-clauses.md`: the sections as they stood
on 2026-12-18 are there whole, and the case behind a clause is found by
its decision's number. A rule a tool or a guard holds is said once, by the
tool's name.

## The driver

**One session drives at a time** (DECISIONS 126, 130, 131 §8). The driver
is the `commander` row on Opus 5.6 (DECISIONS 207 §1) and the pass is the `steer` row on Fable
5.2, alternating on the integration worktree. The row that is live books,
merges, gates and pushes, holds the direction of the track it is driving
and spawns the workers; "the driver" below is that row. **Exactly one row
exists in the tree, and a handover is a spawn and a reap**:

- The row that hands over commits, writes the other's opener to a file and,
  as its last act on its whole gate's exit, runs `python3 tools/handover.py
  push <log> --then <commander|steer> --opener-file <file>`: the push and
  the handover (`to`) in one command. It refuses a tip past the gate and a
  command still running, reaps any other driver row, spawns the new one and
  its watcher. **Exit 6: pushed, and the handover it prints is owed.**
- The new row's first act is `python3 tools/handover.py reap <the old ref>`:
  stop, then forget, never `ccc rm`, which reaches the tree.
- **No prompt is typed into a pane and no row rests on its context.**
  `steer` writes in the tree only on a turn a handover opened.
- **A driver row whose turn ends on an API error is spawned fresh by the
  watcher** (`tools/driver_watch.py`, DECISIONS 178 §9, 179 §2), never
  prompted in its old conversation. A row born any other way than
  `handover.py to` runs `python3 tools/driver_watch.py start`; a row the
  watcher spawned reads `driver_watch.py notes <the old transcript>` first.
  A turn that ends on `Login expired` is told, never respawned: the marker
  `~/Library/Caches/attrition/login-expired`, one macOS notification, and
  the user's own command in `notify-cmd` beside it, when he has written one.

**`tools/gate_run.sh` asks before every gate, and its refusals are rules**:
exit 91, `--scope last` on a base that is no ancestor (DECISIONS 168 §5);
92, `origin/main` behind the pushed branch (151 §3); 93, a scoped gate past
the backstop (135 §1); 94, the driver past 450 k (135 §2); 95, two driver
rows in the tree (`handover.py check`); 90, `--lane` (DECISIONS 210 §5): a
lane gates in its own tree, by `release_gate.py --lane`, and never holds
the gate tree's lock ahead of a booking.

**Ramon steers at will, in this row.** A message he types here arrives
inside the running turn and is answered in it. A decision of his is written
to `docs/DECISIONS.md` before the next clear, because a clear forgets the
conversation. There is no rule against talking while workers are out.

**The driver banks, then clears itself.** Banked is all of: the tree
committed, the gate log's own `gate exit 0` read, the branch pushed and
`origin/main` fast-forwarded, the queue's handoff rewritten, and no
in-session builder in flight. A ccc lane may be out across a clear: the
handoff names it, its item and its waiter's arguments. Then the driver
reads `ccc clear <own ref> --status`, arms `ccc clear <own ref> --then "<the
queue's opener>"` as the turn's last act, and the turn ends. Its own row is
the only one it clears; the other row is spawned. An arm fires only on an
idle row, so nothing follows it, **and the arming turn's closing text asks
nothing** (DECISIONS 118): what is Ramon's goes in the handoff. An arm is
asked only with `--status`, never cancelled; a draft left in the prompt
box, which ccc never submits, is a permission-shaped block that goes to
Ramon in the closing message.

**It clears at a milestone of the track it is driving, at a supply
boundary, and whenever its next turn would carry more than 400 k**
(DECISIONS 131 §6). **What is dear is a read past the hour the cache
lives**: a row or a lane that will sit longer than that on a deep context
is cleared first. Idle compaction is the fallback, never the mechanism: a session that resumes
summarised re-reads the queue before it acts. **The line is asked at the
gate** (DECISIONS 135 §2): every gate log carries a `Driver:` line with the
row's context and the backstop's count. **Past 350 k the driver cuts no
in-session builder**: the chain's next step waits for the fresh row or goes
out as a ccc lane, which a clear survives. **At 400 k it banks on that gate
and clears.** At 450 k the gate is refused, and the way out is `python3
tools/handover.py to commander --opener-file <file> --ungated`: the tip
committed, nothing pushed, the fresh row told to gate it first. **A pass
asks it after its acts and before each fork or take** (`python3
tools/ctx.py`).

**Supply calls the pass, not a count** (DECISIONS 126 §4). `commander`
hands over to `steer` when the queue holds fewer designed items than the
workers it would feed, when the track's next step is undesigned, at a
milestone, when a finding changes the direction or the kill rule trips, or
on Ramon's word; twenty landings without one of those is also a boundary,
as a backstop. **The backstop is counted and refused** (DECISIONS 135 §1,
182 §2): a landing is an item whose journal was added after the commit that
added the newest pass record; `tools/brief.py` composes no brief at twenty
and the gate refuses a scoped run past it. The driver books what is out,
gates whole and hands over to `steer` with that gate's push. **The whole
gate runs once, after the last lane out is booked** (DECISIONS 170 §9). When Fable's week reads
at its stop the driver exports `ATTRITION_BACKSTOP_WAIVED="<the reading>"`
and the handoff says so. The pass is a fresh context by construction, and
the clear before it is what makes its scoring a second look.

**Who builds.** The driver holds the design and does not build in the
integration tree, where a half-done step would sit under every merge and
every gate. A build goes to a worker in a worktree of its own:

- **An in-session builder**: the Agent tool with `isolation: worktree`.
  Its brief is the driver's own (see "The brief"), never the frame. It
  builds red first, runs `tools/guard.sh` and its own tests, and hands back
  its branch and tip; it never runs the release gate. The driver merges it
  and gates once, at the merge; on a red gate it sends the builder the
  failing test. The harness pins a builder's writes to the worktree it was
  given, so it names its branch `worktree-att-<N>` there and cuts no second
  tree. lore does not index these spawns: their price is the weekly
  window's delta, read before and after.
- **A ccc lane**: `ccc spawn --name lane-<N> --worktree=att-<N> --model
  <m> --effort <e>`, briefed by `tools/brief.py`, gating itself with the
  lane gate and landing by the worker's contract below. **`--worktree` on
  every spawn**: without it a lane runs in the integration checkout.

The model of each worker is said in user-visible text at its spawn, and
verified from its transcript, never from the spawn line. A builder on
another model takes that model's own default effort, not the driver's.

**The roster is Ramon's, set at a steer** (DECISIONS 116; the Opus is 5.6,
`claude-opus-5-6`, since 2026-12-21, DECISIONS 207 §1):

- **The driver**: the `commander` row, Opus 5.6. **The pass**: the `steer`
  row, Fable 5.2, spawned at a boundary.
- **The chain** (start, checksum, orders and save on one lobby) closed at
  the milestone `docs/TRACKS.md` names, and the pilot ended there with
  every floor held (DECISIONS 143 §1, 199 §2). An in-session builder is
  still the driver's for a step it designs ("Who builds"): Opus 5.6 for a
  mechanical build, Fable 5.2 where the step is design.
- **The lanes**: ccc lanes, Opus 5.6 at `--effort high`, under the frame;
  the count is `docs/TRACKS.md`'s, "The workers" (DECISIONS 129 §1, 196
  §2). **At most one lane holds an item the queue marks whole**; a scoped
  item that finds it must touch `crates/sim` says so before it builds,
  **and in its done line, and its gate stays the brief's** (DECISIONS 132
  §6: no lane gates whole but a `structure` lane, whose `--lane --whole`
  takes the host-wide lock and prints `Whole lane: waiting on <holder>`).
- Never Sonnet on a reading or an adjudication.

**One kill rule stands, and a soft stop with the week** (DECISIONS 121,
199 §2). The rule: a floor that falls with no named regression and is
pushed. On it Ramon is told at once.

- **The stop: 99 % of the weekly window**, Ramon's to move at will by a
  word on this row. **Fable's week stops at 90 %** (DECISIONS 134 §1): at
  it the steer row starts no pass, and one in flight writes its record and
  hands back.
- **The day's budget: about fourteen points of the week a day** (DECISIONS
  134 §1, 135 §5). The driver reads the week at each booking; when it
  reads more than fourteen times the days begun since the reset, it is
  ahead of the day's line and drains and banks as at the stop, until the
  next day begins. The line carries no margin and is cumulative: the
  driver refills while the week reads under it, and what is out when it is
  reached lands over it. `tools/brief.py` reads the week itself and
  composes no brief at or past the line, or with the week unread
  (`--past-line <why>`, the pass's); an in-session builder, which has no
  brief of the frame, is still the driver's own reading.
- **A wake is a spawn** (DECISIONS 135 §4, 136 §1): a driver ahead of the
  line banks and clears itself with `ccc clear <own ref> --then` a prompt
  that does one thing, `CronCreate` a one-shot for the next 06:07 −05:00
  whose whole prompt is "Run `python3 tools/handover.py wake` as your only
  act; if it exits non-zero, send one push notification quoting its last
  line; end the turn, asking nothing". The cron fires into the row as it
  then stands, and that row hands over to a fresh `commander` with the
  queue's own opener, the spawn saying `--allow-duplicate`. The opener
  itself is never a cron's prompt.
- **At or past the stop** the driver cuts no builder and refills no lane;
  what is in flight finishes and is booked; the driver banks and ends its
  turn with a report. Inside three points of it nothing is cut that cannot
  be booked before it. The wall is never met mid-work: it kills every
  agent in flight, and the resume is the dear part.
- The handoff reports the window's reading, the stop, the pace against the
  reset and what each step cost. No driver changes the roster or the
  worker count: it scores them and recommends under "For Ramon".

**A driver settles Codex's branch before it briefs a lane** (DECISIONS 142
§2): `brief.py` refuses while a `codex/*` branch is ahead of HEAD; one HEAD
is an ancestor of is fast-forwarded, gated whole and pushed first, and its
item numbers are taken.

**Three things reach Ramon at once**: the kill rule tripped, a
permission-shaped block, and a gate still red after its second commit.
**A gate's `Host creations:` line that says `STORM` or `RESTART` is the
second kind** (DECISIONS 206 §2).

**`origin/main` is the trunk, and it is always a gated tip.** The driver's
branch is `worktree-replan-pdb` for history's sake. After every green gate
it pushes the gated commit to that branch and to main (`python3
tools/handover.py push <log>`, a fast-forward only), because a harness-made
worktree branches from `origin/main`, and a main left behind starts a
builder on a stale base. The root checkout is Ramon's to pull. Renaming the
branch is his: a remote branch delete is refused from every row.

**The harness, as this file assumes it** (Claude Code 2.1.321, read on
2026-11-09): a clear does not kill a background agent's running commands,
so a gate under an armed clear keeps running and its exit reaches the
cleared session; **a message to a running background agent arrives at
once**, at a full context read, so a line to a lane whose gate is running
is sent only when the lane must act before its gate exits; a subagent on
another model takes that model's own effort; idle compaction summarises a
resting session over 200 k, and the driver clears before it rests.

## The brief

**A brief is composed by `tools/brief.py`**: the frame
(`tools/brief/frame.md`), the item in the queue's own words, what is
reserved, and the commander's note of what the item alone needs, never
the previous brief, copied and edited. The frame and the checklist
behind it (`docs/audit/README.md`, "The brief checklist") are the pass's
to write, and a test holds every row of the one to a section of the
other; a worker's "for the Loop" line that names a brief's omission is a
candidate row the pass reads in the journals (DECISIONS 125 §3). **The
kinds and their gates are `tools/brief.py`'s header.** **A need for the
queue lane again is a steer, never a lane's redirect** (DECISIONS 89).
**A brief carries the tranche's own `For the Loop` lines** (DECISIONS 180
§4), which the tool reads from the journals added since the newest pass
record. **The note of an item that builds names the files of each step
and the context its first commit is owed at** (DECISIONS 209 §5): three
build lanes ended near 200 k with nothing built, and the four briefed so
each built, first commits at 100 k to 130 k. **An item holds one build**:
a second folded into it at its seating is minted as its own item instead,
**and a client item names two sites at most** (DECISIONS 215 §6).
**And a run or a build, never both** (DECISIONS 210 §5): an item whose
first act is a run, a comparison or a reading that may refute it ends at
that answer, and the build is minted on it. Three client seats of one
tranche ended at the build's door past 200 k (5540, 5523, 5541), and the
two briefed as a build alone built. **The mark is counted from the
lane's first turn, 60 k past it** (DECISIONS 211 §5): two lanes owed a
first build at 90 k and 100 k stood at 64 k to 68 k before a line was
read, and their briefs named 7.0 k and 4.3 k of reading. **A list of
like builds is as many builds as it names**: six orders and six stream
arms were each minted as one item (5564, 5530) and each landed half;
such a list is minted by threes at most, one file and one instrument an
item. **Every `brief.py` call carries `--driver-ref <six digits>`**, the
driver's own row as `ListAgents` prints it, read at the row's first act
and again after a clear: a landing line sent to the row's name is
refused as ambiguous where an offline row of that name stands. `brief.py`
prices the reading a brief names and refuses past 40,000 without
`--reading-over`, and refuses an item whose paragraph says `not run` or
`none run` without `--unrun "<why>"` (DECISIONS 212 §3).

**A builder's brief is not composed from the frame.** The driver writes it:
the goal, the score, what is ruled out, where to read, the machine facts,
red first, what to hand back, and the lane's depth row (`python3
tools/ctx.py` after the first act; DECISIONS 135 §8). The frame's rows are
the method of a word lane, and a chain step is not one.

## The worker's landing

**A worker's landing is verified by refs and announced by the worker**
(DECISIONS 34). The frame's landing section says this to a lane; the
driver holds a lane to it:

- Before reporting, a worker states its tip SHA and that `git log
  <base>..<branch>` is non-empty (or, for a capture or a reading, where the
  product is), and then sends its commander a one-line done message. A
  session's state is not a signal.
- **It commits before it gates**: the verdict is a second commit or an
  amend, so a lane that dies mid-gate has its work on its branch.
- **Between the two, `RON_INSTALL=<install> zsh tools/guard.sh --pregate`
  is green**: the gate's steps that take seconds, from the gate's own list,
  every red step named. Exit 2 names a build to run first. It is no verdict
  (`docs/TEST_PERFORMANCE.md`, "The reflex before a gate").
- **A gate's exit is read before anything says pushed**: the gate is a
  background task whose exit ends the wait, and a wrapper that echoes the
  exit has hidden it.
- **A gate that is running is not stopped for a base that moved**
  (DECISIONS 56): the lane takes `ccc update` at the gate's exit, lands on
  that verdict if the update is clean and quotes the gate's `Gated tree:`
  line for what it ran on, never a SHA off `Base moved:`, whose commits the
  gate did not read, and gates again only if the update conflicted.
- **A conflicted update is taken with `ccc update <ref>
  --keep-conflicts`** (exit 3, the markers left in the worktree): the lane
  resolves, `git add`s and `git commit`s the merge itself. Its own `git
  merge` is what the classifier denies.
- **A `Base moved:` whose every shared path is a row list on the base's
  side lands on the gate's verdict**: the line names them (a row list's
  added rows, a document, a capture's row, the census pin, the blind list
  where `NEVER` only gained rows, which `guard.sh` measures again on the
  merged tree, and the held-out pins where git merges them clean:
  `held_out.rs` and each battery's own `held_<ordinal>.rs`, DECISIONS 180
  §2). The lane updates with
  `--keep-conflicts`, keeps both sides' rows, re-pins, runs
  `tools/guard.sh` and lands, quoting the `Gated tree:` line. A removed
  row or any other path is still an update and a second gate.
- **A message that arrives during a gate says it is to be applied after
  it**, and the worker holds its write-ups until the gate exits.
- **An instruction about what to start is never one about what to stop**:
  "pause new lanes" is answered by not spawning and "when is the capture
  lane free" with a time read off the lane lock, and neither by a message
  to a running worker.
- **An action announced in a closing message is performed in that turn or
  it has not happened.**
- A worker that has not landed **ninety minutes** after its spawn sends a
  one-line status instead: the item, the step it is on, whether a gate is
  running.
- **A lane lands on a `Lane verdict:` its gate printed** (DECISIONS 157
  §4): a gate that stops at the guard has run none of the lane's pins, and
  `docs_guard` refuses a lane's journal that quotes no printed verdict.
- **A row a lane's rule moved is the lane's to pin** (DECISIONS 161 §2):
  `tools/repin_held.py <log> --row N --write`; a lane refused that lands on
  that one red and names it, and the driver re-pins on the merged tree
  before the booking gate.
- **A worker's story is its own file**, `docs/journal/<date>-item-<N>.md`;
  it touches neither `docs/JOURNAL.md` nor `docs/QUEUE.md`, and the numbers
  it reports are the commander's to book and to write on the scoreboard
  line. **A number a worker reports is measured on the tree after its last
  `ccc update`**, or the report says which tree it was measured on.

**A word may fall on a named regression** (DECISIONS 104 §2; rule 864,
`docs/audit/README.md`): a landing whose value diff closes a standing row
on the widening, whose fall is named by its frame and cause with a probe
that reads above the old word, and whose new word books the next item,
lands with the floor re-pinned down and the queue's line reading "a named
regression from <old>" until the word passes it again. Holding the old word
by leaving a right arm out is the parity gate the thesis names; landing the
probe would pin what does not exist.

**An arm a lane cannot run is parked, not built** (DECISIONS 214 §6): a
lane whose rig faults on an arm writes the fault's site in its journal and
parks the arm; the booking strikes no ledger row for it. **A lane strikes
the ledger row it builds in the ledger's own file and quotes the row's
title in its journal; the driver strikes none, and `book.py` refuses a
booking whose journal says BUILT what the ledger holds open** (218 §5;
`--strikes-differ` waives it; a journal that names a row it does not
take says `"<its title>" stays RATIFIED`, 221 §5). **A mint may be cut
on a landing not yet merged, and its predictions are walked again on the
merged tree** (214 §10). **A sweep's own write names the port's function
that makes it** (214 §5; `sweep_guard`, `tools/sweep_standins.py`): a lane
that adds a `wr(m, …)` to a sweep's closure writes the comment or adds the
run to `UNREAD`, which falls only.

## The chain

Written for the commander; the driver runs it for every ccc lane. **Merge,
book, spawn, gate, push and reap are one chain**; a reap left for "before
the next spawn" is a reap that does not happen. The waiter's exits, and
what answers each, are `tools/lanewait.py`'s header, which is the
authority.

**The chain is ccc's, and it is one line**, in this order:

1. **A done line is checked against origin before anything is merged**:
   `git ls-remote origin refs/heads/<the lane's branch>` prints the tip the
   line names, or the lane is told to push and the waiter's `LANDED` is
   waited for.
2. `ccc merge <ref> --no-ff`, never a raw `git merge`, **and never over
   two bookings no green gate has read or a running gate is reading**:
   `python3 tools/gates.py ~/Library/Caches/attrition/gates --ungated`
   first, which exits 1 at two (DECISIONS 202 §5, 218 §5). It counts past
   the running gate's commit while the last finished gate is green; after
   a red, a stop or a gate that died it counts every booking past the last
   green one until a gate ends green, a running one or not, and its line
   names the case. Its 1 is answered by a gate, a red's fix or a line to
   Ramon, never by a third booking.
3. **The booking commit, its queue edit made by `python3 tools/book.py
   <item> --with <the next word's file> --line <old> <new> --message 'Book
   <item>: …'`** (DECISIONS 159 §3), **which makes the commit itself, the
   seats' hand edits in it (another file by `--also`), so no `git commit`
   follows it and a refusal leaves none**: a booking that would touch any
   other item is refused, **and so is one whose queue holds an item over
   its lines, a score line off the tree's pin or a section over its bytes**
   (`book.py --check` asks without booking; DECISIONS 203 §5). **The lane whose landing closes a battery moves its
   prefix to the gate's closed list, in its own tree before its gate** (its brief's "The battery's
   close"; the offline step's `test_book` is red until it does, 220 §6), a booking whose merge did not
   bring the move is refused (`--also tools/release_gate.py` writes it then; 218 §5), **and its
   own gate still runs the battery**: tier 1 leaves a prefix to tier 2 once the pushed tree lists
   it (203 §4). **No
   spawn and no `ccc update` between the merge and its booking commit**:
   the tree is red in that window. **A row's sibling is not booked while that row's lane is at its
   gate, where the two touch one file** (220 §6): the base moves under the gate and the lane gates
   again; the booking waits for the gate's exit, **and `book.py <item> --before-merge` is asked ahead of
   `ccc merge`: it names each lane at its gate whose branch changes a file this one changes** (221 §5;
   6 of 44 replayed merges; `--under-a-gate "<why>"` books it). **`book.py --message` prints the driver's context,
   and at 400 k that the clear is owed before another lane is merged** (220 §6); a gate's line for a
   note is `gates.py --minutes <log>`.
4. **The spawn that refills the lane, cut off that commit**: `python3
   tools/brief.py … > brief.md && [ -s brief.md ] && ccc spawn … - <
   brief.md`, because a brief the tool refused (exit 2, nothing on stdout)
   fed to `ccc spawn -` makes a promptless `draft` row that sits until a
   person looks (DECISIONS 88). `ccc spawn --json`'s answer is never
   filtered.
5. **The gate, to a file: `zsh tools/gate_run.sh <sha> <log> --scope last
   --test-threads 8`**, never the bare `release_gate.py`, which refuses a
   session (DECISIONS 135 §3). **Whole, no `--scope`, at the drain and at
   a pass** (DECISIONS 132 §5), **the drain's behind a tier-1 booking gate
   on the same commit** (229 §4; `docs/TEST_PERFORMANCE.md`). `last` is the commit the last green gate
   ran on, whole or scoped, never the pass's (168 §5); a scoped booking
   gate is tier 1 (189 §2) and leaves the closed batteries' score tests to
   the drain's whole gate, and a row's lane names its own row's test, one
   row a test. A booking gate forgives nothing. **The gate's call stands
   alone**: it prints its `gate exit <n>` last and exits it, and
   `killguard.py` refuses a command after it (217 §5). **A gate is waited on by
   `zsh tools/gate_wait.sh <log>`**, alone or last on its line, in the
   background lane (DECISIONS 211 §5): its exit is the gate's, and 3 is a
   gate that ended with no verdict. A wrapper that ended `; echo` read a
   red gate as exit 0, and the log's verdict comes minutes after
   `release_gate.py`'s last step.
6. **`python3 tools/handover.py push <the gate's log>`** (DECISIONS 177
   §5), which sends the commit the log's green verdict stands on to the
   branch and to `main` and refuses a red log, a lane's and a commit off
   HEAD's line; never `ccc push`, never a bare `git push`.
   **The drain's and the pass's says `--then` and runs last, after step 7.**
7. **`python3 tools/handover.py rm <ref> <the gate's log>`**, never a bare
   `ccc rm` and never a hand-rolled reap (DECISIONS 201 §6): it removes a
   lane's row only on the log of a booking gate that ended green on a
   commit holding the lane's branch, so a lane stands until its gate has
   exited and a red gate finds its owner there. `ccc rm` deletes only the
   worktree and the local branch: **the push deletes the lanes' merged
   branches on origin** (its `Pruned:` line, `tools/prune_origin.py
   --lanes`; DECISIONS 187 §3) and no hand does.

What holds round those steps:

- **The booking gate takes every landing that is merged when it starts**
  (DECISIONS 131 §4): the driver merges and books every lane and builder
  that is done, then gates the tip once and pushes it. **A landing that
  arrives while a gate runs may be merged and booked under it** (DECISIONS
  217 §6): the gate runs in its own tree on its own commit, `handover.py
  push` pushes that commit alone, and what was merged after it stays local
  until a gate of its own. **A parting is scored on the tree with every
  landed, unmerged lane's rule before it is given a runner** (217 §7).
- **The spawn follows the booking commit, and the gate runs beside the new
  worker**: the turn that books a landing refills its lane with the
  queue's first unstarted item on that track, before its own gate, **and
  only while the landings so far plus the lanes live are under twenty**
  (`brief.py` counts both, 217 §5), so the tranche drains together and no lane runs alone (DECISIONS 77). **A
  seat is free at its lane's landing, not at its booking** (DECISIONS 216
  §6): a lane that has landed, its tip verified by refs, and whose merge
  waits behind a gate, frees its seat at once, and the driver refills it off
  the newest booking commit with the queue's next item; never with that
  row's next leaf, which waits for the booking. **The driver's own commit is
  one line behind the guard**, `zsh tools/guard.sh && git commit …`: a
  commit on a line of its own after a piped guard went in over a red one
  (216 §8). **A leaf is run before it is seated** (DECISIONS 216 §2): the
  driver spawns a runner on the print in its own session, under
  `tools/brief/runner-frame.md`, and the item is the runner's paragraph;
  which side acted is said only off the take's own records of the state
  before; `brief.py` refuses a paragraph whose first act is a run. **The
  lane that takes a row's leaf prints the row's next window itself**, and
  the driver takes the ranges while it scores (216 §7).
- **A red at the booking gate names its test**, and the driver reads which
  merge moved it before it sends anyone a line. The fix is its owner's
  second commit, with one line to every live lane to take `ccc update`; a
  merge whose fix is not in hand is reverted (`git revert -m 1`) and lands
  again with it. **A booking
  commit is never amended once another lane is live.** **A timed test that
  fails "unmeasured, re-run" is the host, not the client** (DECISIONS 129
  §3): the gate is re-run when the load has fallen, and nothing is
  diagnosed. **The gate says which a red is** (DECISIONS 202 §5): a
  scoped booking gate leaves a drained clock its test calls unmeasured to
  the next whole gate, on one `Clock:` line; the offline step runs once
  more after a red beside a host over its cores; an open row's score is a
  merge pin. A red the gate still prints is a red, and a driver's reading
  of one is no part of the chain.
- **Nothing under `docs/` is edited while a gate runs**: the handoff is
  rewritten before the gate, not during it.
- **A reap that refuses is a lane with work on the floor**: a handoff
  never says a lane produced nothing until `git status` in that lane has
  said so.
- **A spawn is followed by a wait on the lanes**: `python3
  tools/lanewait.py <every live lane> --deep 400` (DECISIONS 131 §6),
  backgrounded and re-armed at its every exit. Three rules the tool cannot
  hold: **an exit is answered in its turn**; **a done line that arrives
  while a wait runs stops the wait (`TaskStop`) and re-arms it without
  that lane in the same turn**; and **a message is never sent to a lane
  beside an armed clear**, since it lands in the fresh session as its
  second turn, which obeys it.
- The turn does not end with a lane empty and the queue not, and it never
  asks whether to continue: the queue's opener is the answer.

**What a brief reserves, and whose a line is.**

- **A brief reserves what two lanes could take in silence**: the run
  number, and the section number when another lane is in the same
  document; **a booking that names a stub another item holds is refused,
  and an item that means another's section says `, amended in place`**
  (217 §5). **A reserved section is one of the document's stub pool**:
  `## N. Reserved for the next item on the <track> track`, landed six deep
  at a tranche's opening and refilled when two remain, assigned by number
  in the queue's words and never by an edit to the document (`docs_guard`
  holds the pool at two in `AI.md`, `GOLDEN.md`, `RECGAME.md` and
  `CLIENT_INPUT.md`; DECISIONS 184 §5, 192 §3). An item names its stub,
  the brief passes it as `--section`, and a row's next word takes the
  lowest unassigned stub.
- **A sub-section's number is the lane's that lands first** (DECISIONS 201
  §6): two lanes under one section each wrote a `196.1`, git merged both in
  silence and the code's citation named the second. `docs_guard`'s
  `no_specification_numbers_a_section_twice` is red at the merge, and the
  lane that lands second renumbers its section and every citation of it.
- **Code is not fenced** (DECISIONS 55): two lanes in one module merge, or
  conflict out loud at `ccc update` or at the gate; the lane that lands
  second takes the update before its gate; a brief says where the other
  lane's word sits as information, no grant is asked or given, and **a
  worker never hands its word over for where the code sits**.
- **A finding goes in the lane's own journal** (DECISIONS 125): a
  `## Parked` row, `- **<item><letter>. title**`, and one line under the
  mechanic's "What is not established" when it is about one. There is no
  parked file. **A worker parks what names the headline's frame, and the
  commander books it at the merge.**
- **A pinned constant and its comment are the worker's to re-pin; the
  queue's lines are the commander's to write.** A worker whose gate is red
  only on those lines has done its half, **which its gate says, under
  `--lane`, in a `Lane verdict:` line the landing quotes**, never the
  worker's own reading of a log. **The areas' table is the lane's and its
  sentence the booking's** (217 §5). **A pin that moves down against a file
  or a table the original wrote is a claim about the original: its function
  is run before the pin moves** (217 §1). The re-pin is split on purpose: **the
  word's delta in the constant's comment, the word's block in the widening
  test, and each says which.**

**What a gate does by itself, and prints.** None of this is the driver's
to do by hand; each is a line of the log the driver reads beside `gate exit
0`.

- **A booking gate**: the pins a merge moves run first, as a step ahead of
  the release step (`release_gate.py`'s `MERGE_PINS`; `diff::coverage` is
  not in the list); the clock test runs last, beside load first and alone
  only after a red (DECISIONS 136 §2; the `Clock:` line).
- **A lane's gate** runs its brief's filters, the paperwork guards and
  whatever the timings file has never timed (DECISIONS 132 §6), its own
  cheap pins before its release step (180 §3), **and the tests its diff
  can move** (DECISIONS 197 §2, 198 §2): it reads the branch, never the
  brief, for `game_end::`, `coverage::`, the widenings (every test ending
  `_widened_whole` or `_walked_whole`; 134 §3, 135 §6), the harness
  lobby's start and the guard's debug sim library, and it keeps the pins
  that count the shared corpus (`release_gate.CORPUS_PINS`, 178 §2),
  whose reds are the worker's. **A path that owes a test no brief
  named is a row of `release_gate.py`'s `DIFF_OWES`**, printed as `Diff
  owes:` and written when a booking gate goes red on it (DECISIONS 211
  §5; its first row is `crates/rondata/src/input.rs`, which owes the
  client's `driven::effects`). **A lane's scoring of the closed rows
  names `--test-threads 6` and is queued when it is ready**: the budget
  admits it beside a booking gate and no message holds it for one (it ran
  two threads on eight slots, 24.5 minutes where six take 9.5, and the
  turns it took were the driver's messages, never a lock). A
  lane that keeps the client crate runs the clock beside load, never
  drains, and leaves a red there to the booking gate (154 §4). The rest is
  the booking gate's, on the merged tree. A test that lists the corpus is
  classed in `tools/explore/test_corpus_pins.py` before a gate is green.
- **A row's item is marked scoped, and its brief names every open battery,
  the game-end count and the batteries' list guards itself** (DECISIONS 181
  §2): the driver passes no `--tests` for a row and mints a row's next word
  scoped; at the second booking gate of a tranche red on a test a whole
  mark would have run in the lane, it writes the open rows' marks back to
  whole. An item whose diff touches no crate is marked scoped.
- **A built example runs as `zsh tools/check.sh probe <name> …`, one slot
  of the twenty** (DECISIONS 181 §3).
- **A tree's corpus is what its own ledger names** (DECISIONS 132 §3, 171
  §3; `rondata::corpus`): a capture or a held-out row's take counts in a
  tree's tests only when that tree's `docs/RUNS.md` heads a section with
  its exact run token, and is skipped and printed by every other tree
  until the filing branch merges. Each run token takes its own heading or
  is named in one, and a range is not expanded; a tree that heads a
  held-out run owes its pin in the same commit; a capture that plays a
  file removes the `.rcx` it left in `Logs\`, or says so.
- **The gate clears the disk** (DECISIONS 128 §1, 129 §2, 164 §6):
  `tools/disk.py` after a green gate (the stale oracle cache generations,
  the merged and clean builder trees) and `disk.py --lanes` before any
  (the `target/` of merged, clean lane trees), **and `disk.py --lanes
  --landed` at each landing held behind a gate**, which takes a landed,
  unmerged lane's `target/`, landed by its journal's quote of its lane
  gate and never by a push (221 §5: a pushed bank cost a live lane its
  build): five lane trees and two gates read 89 GB
  under a floor of 100, and three landings gave 13, 19 and 10 GiB back
  (the tranche of 2026-12-28, DECISIONS 218 §6). The log's `Disk:` lines say
  what went and what is free, `LOW` under 30 GB, **and `Host top:` beside
  `Host load:`** what loads the host. A capture is never removed this way
  (DECISIONS 84 (iv)), and is filed once: `filerun.py` makes the archive's
  name a hard link to the take's file (155 §6).

## The lanes

**The worker count is Ramon's** (DECISIONS 114, 116, 129 §1, 196 §2): a
pass reports the shape of the waiting and recommends; it does not move the
count. **Lanes are independent**: each lands, is chained and is refilled
without reference to another's state, and the only coupling is the merge
and what the brief reserves.

### What the driver carries to a pass

- **A finding the driver would raise at a pass is written in the turn it is
  noticed, in the journal file of the item it came from or in the
  handoff's `For the pass` part, never in a pass record of its own
  making**: adding one zeroes the backstop's count (DECISIONS 135 §1). A
  journal's own "for the Loop" line stays in the journal (DECISIONS 125).
- **A handoff banked for a pass carries a `For the pass` part, and its
  counts are the tables'**: `tools/gates.py <tmp> --since <the last pass's
  gate log>` and `tools/tranche.py --base <base>`, pasted after `lore
  index`, never a count from memory, **and the tables' files go beside the gate logs**
  (`~/Library/Caches/attrition/gates/`), never in the job's temp
  directory, which the new row's reap removes (DECISIONS 154 §8).

### The stop rule

**The stop rule is the driver's to count** (DECISIONS 145 §4): a lane
lands one act, and two landings running on one item's line that move no
number end the line. The driver says so at the second booking and seats
what the queue's order names next. **The count is of builds** (DECISIONS
157 §3): a landing that ends at its first act under entry 134 §9 and names
a term with both sides' values is not one of the two, the item after it
builds before it reads, and three landings running with no build end the
line. **The count of games whole is never the number** (DECISIONS 151 §1):
a landing that moves its row's first parting has moved one. **A measure an
item carries beside its build, left unbegun by two landings, is minted as an item of its own** (DECISIONS 169 §6). **An
instrument that is not on disk at an item's minting is the whole item, its count the table as found, and its build is
minted at its booking** (DECISIONS 208 §3). **A
fidelity item names in its first act the comparison that moves its row**
(DECISIONS 197 §6), **and a row's state is its weakest claim inside its
question** (DECISIONS 200 §5; `docs/CLIENT_FIDELITY.md` §1). **A landing
that moves a row toward Verified answers three things in its journal before
the row moves** (DECISIONS 201 §5; five rows moved up in two tranches were
taken down by the pass that read them): each part of the cell that is a
reading; each window, arm or form of ours inside the question that its
comparison does not run; and what it cut out, with the row that took it. A
comparison whose expected side is a stub written from the documentation
ours was written from is a reading. **An arm a row's section lists as not
established, whose answer is a line of the original's own handler, is a
counterexample**, and **a row whose question is one field of the
original's is built as that field, never a latch a counterexample**
(DECISIONS 203 §3; F09 came down twice in two passes, each time on the
arms beside the one its item had mended). **An instrument's setting that
decides an arm is named in the row's cell as not run, and an instrument
of a row that turns on which window holds the mouse or the keys runs the
window's routing, never one handler** (DECISIONS 205 §5). **A fidelity
row moves up at the pass that read its landing, never at a booking**
(DECISIONS 206 §3): the item's count is the ledger's rows it strikes.

### The seats

Three of these a guard holds, and says so when it is red:
the unseated rows' order (`the_handoff_s_unseated_rows_stand_in_the_seats_order`),
a free seat's successor (`a_free_seat_takes_the_successor`) and a battery
past its trigger (`a_battery_past_its_trigger_has_its_successor_in_the_queue`).

- **The seats go by states short of the end** (DECISIONS 157 §2, 163 §2):
  a game one line or one field from whole first, then the game with the
  fewest states between its first parting and its last state. The queue's
  unseated row items stand in that order, and the booking that moves a
  row's first parting, or leaves it one line from whole, moves its
  paragraph. A row's seat is refilled with
  the row's next word while its column moves. **A row that shares its
  seat's leaf takes that seat next and opens on its score on the seat's
  tree** (DECISIONS 179 §5).
- **Before that order, an item whose first act an instrument on disk has
  already named, a probe's table or a seam no whole row enters, takes a
  seat**, the one that reaches the most open rows first (DECISIONS 156
  §2), **when a row enters its hook before its first parting or within 100
  states past it** (DECISIONS 157 §5); **and an item whose term a reading
  has named on disk with both sides' values seats ahead of the order**
  (DECISIONS 162 §2).
- **A seat that finds no row takes the next battery's item first, and an
  instrument's after it** (DECISIONS 166 §4, 169 §4, 172 §2, §4). A shape
  put to Ramon is his to change until the declaration's commit and holds
  no seat; a pass that finds the newest battery one row from its trigger
  books the successor's item itself. An instrument is an item that reads
  the original's answer over a whole domain with no game: a table swept on
  a packet, a decision function's candidates on the packets, a measure of
  our own walk. A row takes a freed seat ahead of an instrument's next
  item, but for a leaf the instrument named with both sides' values.
- **With no row's item unseated, a freed seat takes the readings' ledger,
  a family an item** (DECISIONS 165 §4): the driver mints it from `python3
  tools/ledger.py`'s print, scored by `ledger.py --count`, each row built
  red first against the original's own function under
  `tools/emu/callfn.py` or a capture the row names, and struck in the
  journal's words, **by the lane that built it, whatever its kind**
  (DECISIONS 210 §5: the lane holds the commit a strike cites, and the
  booking's `book.py` runs the ledger's test). **A row the original was
  never run on is run before its item is seated, by whoever mints it**
  (DECISIONS 212 §3). **The ledger states
  no open count and a lane that strikes a row writes none** (the pass of
  2026-12-25): `ledger.py --count` prints it. **An item that names the ledger's section holds
  those rows** (DECISIONS 202 §3): every other row lane's brief says
  whose they are, and a row whose site is an open row's leaf is that
  row's item's. **With the ledger empty it takes a score that stands
  open on disk, named by a pass** (DECISIONS 166 §4): a file the original
  has played that no state score has read, then the packets' lines.
- **A client item books a row of `docs/PLAY.md`** (DECISIONS 189 §4): held
  by a test seen red on the fault the row names, the mutation and its red
  quoted in the journal, `play::PLAY_ROWS` and the `Play:` line moved with
  it; one owner of `crates/client/src/main.rs` at a time, the second
  seat's lane updating on the first's landing.

### The batteries

- **A held-out game's found column is never re-pinned** (DECISIONS 144 §2,
  145 §2): a worker moves `SCORES[k].moved`, and the driver writes the
  `Parity held out, <ordinal>:` line.
- **A battery's declaration lands with its mint** (DECISIONS 197 §4): the
  landing that declares pins the wars, the files reach the shared archive
  in the step that pushes the pin, and a declared battery whose wars read
  `None` is red in its own lane.
- **A declared battery's games are taken and pinned by the driver at the
  declaration's booking** (DECISIONS 215 §3, amending 198 §3:
  `tools/battery_takes.sh`, `tools/pin_found.py`, which prints the acts
  the pinning owes, then each parted row's
  window and `leaf_moves.py`'s print into its leaf's item; a pass that
  finds them owed takes them), and an untaken declared row files no fixture
  request. `battery_takes.sh` holds the takes' rules (DECISIONS 188 §4,
  §5; a pair may name its own file's stem), **and a take is filed before
  it is scored: an unfiled take's score test skips** (213 §6).
- **A battery's first leaf is seated after its last row is pinned as
  found, and the battery joins `SPENT` at that leaf, never at its
  declaration** (DECISIONS 151 §2, 170 §3, §4; held by
  `a_battery_with_a_row_s_leaf_test_is_spent`): **the lane that lands a
  row's first leaf adds the battery, a pin and so the worker's, in its
  brief's own bytes whether or not another lane adds it (218 §5), and the
  booking writes `Parity:`** (DECISIONS 210 §5; the lane's gate forgives the
  queue's line and no pin, `brief.py` names the test in a row's filters,
  and `book.py --check` prints what a fold owes: `SPENT`, `Parity:`,
  `order-handlers.tsv`, the handlers' pin, and at its close the gate's
  closed list). **A battery whose
  eight read whole as found folds at its last row's pin, on
  `held_out::WHOLE_AS_FOUND`** (DECISIONS 176 §2; held by
  `a_battery_whole_as_found_folds_at_its_last_pin`). **A set that reads
  whole is read by its next battery as found** (DECISIONS 167 §2).
- **A swept value is declared under the setting that reads it**
  (DECISIONS 205 §2): a battery's lister names, at the original's lines,
  the gate each value is read under, and a value read under another
  setting's value is declared with that value. **A declared game whose
  take equals an earlier declared game's on every frame is a twin**
  (205 §3; `takes_agree.py`): named, and no new game in a count.
- **A sweep's found column is never re-pinned either, and its line is the
  queue's** (DECISIONS 200 §2): a landing that moves a swept value adds a
  row to `VALUE_MOVED`, the driver writes `Value sweep:`, and
  `the_handoff_s_value_sweep_line_is_the_pins` holds the two together. A
  parted value's leaf is the pass's to take (`tools/pass_takes.sh`, values
  that part on one state and one set of lines sharing a take), and a value
  whose draft our page refused asks the fixture audit for nothing.

### A row's item, at its minting

- **The solve is the driver's** (DECISIONS 167 §6, 170 §2): `python3
  tools/adler_solve.py <rcx> <take> <lines> <state>`, three seconds, its
  print pasted into the item; an item whose print fits nothing, on a row
  with no ranges to its last state, opens on its ranges take, and a
  one-byte fit on a line under 65,521 bytes is a candidate the tool marks.
- **A lone range in a row's print carries ours' name for it and its uid**
  (DECISIONS 193 §4): a record one side alone holds is read by that note
  before it is called a unit made or a unit lost, and the driver's note
  says so. **The note names `seams.py --field` with the leaf's own field**
  (DECISIONS 153 §9).
- **A leaf's paragraph is `python3 tools/leaf_moves.py --run`'s print over
  the three states that end on its parting, and it names no site**
  (DECISIONS 212 §2): the fields that differ and the moves one side alone
  makes, a nation's record at a time; `--types` names a parted byte's
  field. **A driver's note on a leaf carries the print and no
  cause** (213 §8). **An item of a layout, or of more than four sites, is
  minted with its facts run or read at a pass, and a draft says under
  `PASS:` what is neither** (213 §7).
- **A row whose print and score disagree, or whose parting no reading
  explains, asks its takes first** (DECISIONS 183 §2): `python3
  tools/takes_agree.py --of <take>`; where two part, a third take decides,
  the battery's `runs` names the take two agree with, and the odd take
  scores nothing.
- **The states round a row's leaf are `print_ranges`' and its pin is
  `repin_held.py`'s** (DECISIONS 160 §3; `docs/RECGAME.md` §15): no probe
  test is carried from one landing to the next, and a row's item names the
  example with its take and its states.
- **A leaf whose fix moves one read from a cache to its source is booked
  with a lister of every such read, crate-wide** (DECISIONS 162 §3, 163
  §3), **and a function two landings have each built one term of is booked
  as a lister of the whole function** (DECISIONS 165 §4).
- **A spelling two landings have each mended at one site is read at every
  site before a third** (DECISIONS 203 §2): the driver or the pass sends
  readers over every production site of it, a row a site at the address,
  their files beside the gate logs, and the family is one item whose first
  act is the lister's row for each.
- **A predicate the address settles is built at every site the address
  names, never only at the sites a shrink kept** (DECISIONS 200 §3): a mask
  shrunk against a row's state says where that row's word is. The family's
  other sites are read at their addresses and built in the same item, each
  with a unit test, and the row is scored after.

### Takes

- **The launch line holds the display awake for the game's life**
  (DECISIONS 206 §2; `winelaunch.sh`): the original stalls before frame 0
  while the display sleeps. **A take waits while the host's load is over
  60, and one that waited asks the console again** (DECISIONS 212 §7).
- **Nothing is launched while a person is at the console** (Ramon,
  DECISIONS 174 §1, 175 §3): a lane asks `zsh tools/gamelog/away.sh`
  first, and waits or parks its take on exit 1. **A capture that is
  running is never stopped halfway**: a reprioritisation stops future
  captures only.
- **A row's ranges take runs to the row's last state and is taken once**
  (DECISIONS 158 §2): an item books a take only for a row with no ranges
  record to its last state, and a window is a packet's or a log's. A row
  that holds sums alone at a pass is taken by the pass (act 9).
- **It starts at its word, keeps every line to 12,000 states, and past
  that the lines of the row's first parting and the next two to part**
  (DECISIONS 173 §4, 170 §5, 180 §7): `--tracer-def RNG_FROM=<the word's
  state less four>`, `RNG_MASK=0xfff` or the three lines' mask, by the
  arguments `score_recording` prints, and the original's own close allowed
  (`--allow-early-end`, DECISIONS 175 §3). **A take that starts at frame 0
  keeps only the lines its score parts on, never all twelve** (DECISIONS
  148 §4). A record ends at the tracer's 20 GiB, 4,400 to 5,300 states of
  an eight-seat game on the Huge map, and a row's item names where its
  take ends (DECISIONS 182 §7). A take's end may run past the first
  parting it is taken for (DECISIONS 149 §2).
- **The runner refuses a ranges take on its raw peak** (DECISIONS 159 §2):
  it asks for the peak above the disk tool's low mark of 30 GB before it
  takes the lane. The disk's floor is 100 GB free, read by `python3
  tools/disk_inventory.py --check` (DECISIONS 173 §3).
- **A take with no recording holds lane 1 and waits for it** (DECISIONS
  168 §6); a recording carries its own lobby and plays on either. **A
  recording's state take plays fast** (DECISIONS 189 §1), the runner's
  default; a photograph, a card probe and a render probe name `--pace
  real`.
- **A lane that needs one take launches it with `RON_LANE_WAIT=3600` and
  is served between a battery's takes; a lane state that reads held parks
  no take** (DECISIONS 167 §5). **A lane pinned by `RON_CAPTURE_LANE` waits
  too** (DECISIONS 170 §8). **A script of several takes waits on each**
  with `waitrun.sh` (DECISIONS 153 §7).
- **The driver takes the next leaf's ranges when a lane reports the
  parting, before the lane has landed** (DECISIONS 211 §5): a 255-state
  window from four states before it, two minutes, by `pass_takes.sh`'s
  line.
- **A take's section is `python3 tools/runs_section.py`'s, every run of a
  battery in one call** (DECISIONS 192 §4). **A run the queue names is a
  filed run** (DECISIONS 191 §1; `tools/queueledger.py` refuses): whoever
  takes a run files it, a pass as a lane, and a run not yet taken is said
  so where it is named (`run2509 reserved`).

## A leaf's takes, a battery's file and the archives

What the pass of 2026-12-29, morning, ruled (DECISIONS 221), kept apart
because "The lanes" and the passes' section stand at their bound.

- **A leaf is seated where two takes of the original agree through its
  first parting, the row's scored take and the window its print needs,
  both named in its paragraph** (221 §2: three takes among 190 files
  played twice are odd; `takes_agree.py <a> <b> --through <state>`;
  `brief.py` refuses without, `--one-take "<why>"` seats it). Two that
  part before the leaf's state: one is odd, and a third whole take
  decides. A whole row on one take stands.
- **From the forty-seventh a leaf's test stands in `diff/held_leaves.rs`,
  under `// row <N>'s leaves`, and its name under the same line in that
  file's `LEAVES`; the declaration lays both lines a row, no battery has a
  module for them, and `held_out.rs` takes `SPENT`'s line alone** (221 §5,
  224 §10, item 5784: three lanes of one battery met in that file at every
  merge).
- **A filed packet is read-only** (221 §4): at its filing and after the
  compressor, and `disk_inventory.py --check` fails on one that is not. A
  refusal to open one for writing is the rig's argument wrong, never a
  mode to change.
- **An agent's name and its report's path are ones no file has; it writes
  nothing under either archive, gives a rig its output by a flag, and
  ends its rigs before it hands back** (221 §4: a packet written over, a
  report written over and an emulator left at 38 GB in one morning; the
  frames under `tools/brief/` hold the sentences).
- **A measure names the binary it ran**: `survey.py rescore` drafts with
  the tree's own `target/release/client` and refuses one older than the
  tree's last commit to `crates/` (221 §5).

## Ratification, and the passes

An Opus adjudication is acceptable under the marker discipline: append each
verdict as it is settled, and mark what cannot be settled `FABLE:` rather
than guess. **Ratification runs in batches, over what is marked**, rather
than gating every mechanic on its own pass: markers and code-changing
verdicts accumulate, and a pass takes the accrued set. How large a batch and
how often is deliberately not fixed yet; what is fixed is that a mechanic is
not blocked waiting for one, and that nothing marked is quietly dropped.

**A ratification pass is not a subagent: it is the session.** A fork of
the pass's own row, which inherits its context and runs on its model,
may carry the reading at the addresses, its rows appended to a file
outside the repo as each is settled and its model read from its
transcript (DECISIONS 162 §4). Its brief is a **charter, not a checklist**:
the verdicts and markers are the floor, the mandate is what the earlier
passes missed, and a pass fenced to the floor can only ever agree with the
framing that fenced it.

**An unattended pass has a fence.** It measures the tranche, ratifies the
marked rows, rules what the tranche's journals and its own record raise,
strikes on its ledger each ratified row the tranche built (a grep of each
open row's site on the tip, DECISIONS 163 §5, 165 §3: `python3
tools/ledger.py` lists the open rows, `tools/brief.py` puts them on a row
lane's desk, and `--count` says how many), builds
the loop's tools and guards, and rewrites the queue and the loop's own
clauses in this file: one commit a person can revert. **A pass that may
meet a line starts its machine work first and leaves `STATE.md` in its
directory** (DECISIONS 195 §5).

Its first acts. **Acts 1, 2, 3, 7, 9, 10 and 11 are one script**, `zsh
tools/pass_acts.sh <pass dir> "<the pass's name>" [--clean-under GB]`,
backgrounded, the open rows in `<pass dir>/rows.tsv` and the summary in its
`acts.log` (DECISIONS 166 §6), **and it reads the draws battery's measure**
(`battery_measure`, an ignored test; DECISIONS 167 §3: a pin a landing
moved turns it red there, exit 101, and the pass re-pins it with the move's
reason, 168 §3):

1. **The archives' compression, backgrounded**: `python3
   tools/archive_compress.py`, never beside a gate or a take, **and never
   `afsctool` on both trees in one run** (DECISIONS 77, 149 §1, 156 §6).
   **Nothing of the pass writes under either tree until it exits**
   (DECISIONS 158 §5). It stops an `afsctool` that hangs, by the tree's size, mends that tree and
   goes on, exit 3 (220 §6: one sat 30 minutes at 0 % CPU on a 36 MB tree, and the acts behind it).
2. **The suite's re-timing beside it**: `python3 tools/suite_timings.py
   <install> --stale-only`, committed (DECISIONS 132 §6).
3. **The integration tree's debug profile cleaned beside it, when `df -g
   ~` reads under the last pass's figure**: `cargo clean --profile dev`
   (DECISIONS 104 §6).
4. **The lane rows a drain left idle reaped at the pass's start**, `ccc rm
   <ref>` on a merged row, **and the builder trees the reaped driver's lock
   held**, `python3 tools/reap_agents.py --yes`: a lock that names a dead
   process is stale; a tree it refuses as `not in HEAD` is read first, and
   its tip is pushed to its branch on origin before the tree is removed
   (DECISIONS 151 §7).
5. **Its subagents' worktrees removed at their merge**: `git worktree
   remove`, before the pass's gate.
6. **Its table of the tranche's gates**, `python3 tools/gates.py
   ~/Library/Caches/attrition/gates --since <the last pass's gate log>`
   (DECISIONS 80), **and of its lanes**, `python3 tools/tranche.py --base
   <the last pass's tip>`.
7. **Its rubric**: `python3 tools/rubric.py --record "<the pass>"`, the
   content view as a row in `docs/audit/rubric.tsv` and a table against
   the pass before, in the record beside the clock. The `--record` row,
   `census::RUBRIC_*` and the queue's `Rubric:` line are the pass's to
   re-pin from it and never a booking's (DECISIONS 88), but for
   `RUBRIC_UNIT_TYPES_SEEN`, which the worker re-pins and the commander
   writes at the booking (DECISIONS 90). A test holds the territory's pins
   to its last row (178 §8).
8. **Its blind list's open rows scanned for references**:
   `tools/trace/report.py <exe> refs -` over `blind::NEVER` net of
   `RESIDUE`, **and the dead ratified by family, each row with the scan's
   reason** (DECISIONS 89); a residue row is a claim no capture can break,
   and one the console's `!eval` or an `@` line can reach is struck, never
   restated on scope. **It is run when the open count has moved since the
   last scan or an item books a capture against the list** (175 §6, 191
   §6).
9. **Its held-out rows scored by leaf**: `score_recording` on every row
   not whole. A row whose ranges take is on disk names its leaves; a row
   that holds sums is solved first (`tools/adler_solve.py`, DECISIONS 167
   §6) and prints the one take its parted lines ask for when the solve
   fits nothing.
   - **A declared battery is pinned on the tree as it stands when its
     games are taken** (DECISIONS 214 §2): a rule known to be missing is the
     battery's first leaf and is never built ahead of the pin. **A
     declaration that plays a setting no declared game held lists that
     setting's readers in the setup and the loaders too** (214 §3), and
     `Game end:` is pinned as walked at the pin (214 §4). **A declared row
     whose take does not enter its term is said so at its pinning, by the
     take's own ranges, and the term goes to the next battery; a term's
     gate watches the state the file meets, never an act of ours'**
     (DECISIONS 217 §2). **A term is run in the original before it is
     ruled** (217 §3). **A declaration's walk runs every term's watcher
     on every file, and each row's prediction is the first state any of
     them opens on** (218 §2): row 2066 met another term's rule 12,648
     states before its own gate, in a file whose fall ours had itself
     predicted, because each row was watched for its own term alone. **A
     rule a row's file meets that is neither its term's nor built is its
     second leaf and is said at the declaration**, and the readers'
     ledger rows a file's orders can enter are read against each draft
     before it is minted. **Three checks stand between a mint and its games** (220 §2):
     `battery_takes.sh` holds each file to its lobby before the first launch; the first two
     games, of two terms, are scored before the other six; `pin_found.py` refuses rows that
     part as one or ahead of their gates. **A rule whose two sides stand on disk is an item
     and no term; a game ours cannot play to its end is mended first** (220 §3).
   - **The pass takes it**, at once where the row holds no ranges at its
     word and after act 10's walk where it holds some (168 §11, 183 §4),
     **through `zsh tools/pass_takes.sh <pass dir> --wait <seconds>`**
     (DECISIONS 175 §3: `takes.tsv` names each run, file, end frame and
     word; a row whose score's take holds sums alone names its ranges take
     in `rows.tsv`'s fourth column). The script holds the rest: one game
     at a time behind the compressor, the record from four states before
     the word, the original's own close allowed, `away.sh` asked before
     every game (Ramon's rule, 174 §1), each take's tree compressed at
     its filing (212 §6), and a take that lacks a define its row's newest
     take carried refused before the launch (217 §5).
   - **Each take is read against the row's others as it is filed**
     (`takes_agree.py --of`, 183 §2) and **filed in `docs/RUNS.md` by the
     pass** (191 §1; `tools/runs_section.py`, 192 §4).
   - **Rows that part on one state and one set of lines take one take
     between them, the shortest game's first** (169 §3). **A take's
     `--end-frame` is the game's own last state plus one**, never the
     file's requested length (171 §4). **A row that runs to 24,000 holds no
     ranges take while the disk reads under that**: its item opens on a
     packet at its first parting.
   - **Pasted into the items it books**: the lines whole beside each first
     parting (157 §2) and the states each line agrees on (164 §2; 146 §2,
     148 §3).
   - **Read off the lines**: each battery's reach, the states its games
     run before their first parting (147 §2, 148 §2), and its games whole
     as found by the age each lobby starts in
     (`as_found_reads_by_start_age`; 169 §2).
   - **The leaves are then read against each other, and against the table
     a fix would add a row to** (DECISIONS 152 §2, §3): two rows that name
     the same fields take one seat; a leaf whose fix is a table row is
     booked as every row the games on disk ask of that table; the listers
     and the seat ahead of the order are "The lanes"' (162 §2, §3, 163 §3,
     165 §4).
   - **A new battery's walks get the print on `launch_point`'s fallback**
     (DECISIONS 153 §5; the patch is
     `~/ron-data/lab-experiments/2026-11-22-pass-third/bay-probe.patch`,
     and its count is read beside the run's exit code).
   - **The drift is re-pinned there** (DECISIONS 160 §3): the batteries'
     `the_rows_score_as_pinned`, dense, under `--nocapture`, then `python3
     tools/repin_held.py <log> --write`, so a drift line a lane's first
     score prints is its own build's.
10. **Its seam table**: `RON_SEAMS_DIR=<the pass's directory> zsh
   tools/check.sh test --release -p rondata --features seam-count --
   held_seams --test-threads 6`, about four minutes after its build, then
   `python3 tools/seam_table.py <the pass's directory>`: the hooks an open
   row enters and no whole row does, nearest its parting first (every
   battery is walked, and a guard reads the file for it, 168 §11). A hook
   marked `=` or `<` on a parted row that no whole row also enters is
   pasted into that row's item with the note's own sentence, **and a hook
   marked `=` whatever the whole rows enter** (DECISIONS 155 §9); **a hook
   no whole row enters that an open row enters before its first parting is
   minted as an item of its own** (DECISIONS 157 §5); and the fallback's
   pin is re-pinned there. No gate builds the feature, so nothing holds
   this between passes (DECISIONS 154 §2).
11. **The disk against its budget**: `python3 tools/disk_inventory.py
   --check`, its rows in `acts.log`: what the project holds by class
   against `BUDGET`, the project's ceiling and the free floor (DECISIONS
   173 §3). A row outside it is the pass's first ruling: what is
   regenerable it clears, a second copy it folds (`tools/archive_dedup.py`,
   in the script after the compressor and never beside it, 173 §2), and
   what is neither it books ahead of a row or puts to Ramon with the
   figure.
12. **The trace logs' freeze, last and alone**: `zsh tools/pass_freeze.sh
   <pass dir> <the drain gate's temp dir>` (DECISIONS 175 §6, 176 §5). A
   log a test asked the door for and read nothing of lists as `asked` and
   is never taken (203 §5).
13. **The gate lane's branch settled** (DECISIONS 188 §2): merged, gated
   whole, read by one reader (the pass, where no code moves: 191 §3),
   pushed, its next opener written. **A branch that touches `tracer.c` is
   held to a take against a take**, one file before and after, the ranges
   compared less their addresses (190 §1); **a table a gate's list would
   move on is filed where a reader can open it** (190 §2); **the guards
   run on the merged tree before the reader is waited on** (193 §1). A
   speed change inside `crates/sim` lands with a differential test against
   the code it replaces, and what changes what a gate proves is a write-up
   for Ramon and never a landing (188 §2; the queue's Neon paragraph to
   2026-12-18).
14. **Landings that reached the tree with no reader are read** (DECISIONS
   200 §4): Opus readers by crate, a charter each, reading only, their
   reports beside the gate logs and their frame `tools/brief/reader-frame.md`. A code-changing row the pass has read
   again at the address goes on the ledger as `RATIFIED`, a `FABLE:` row
   as written, and a test fix-after is written into the item that will
   touch its file, never onto the queue's lanes line (DECISIONS 206 §5). Such landings count against the
   backstop's twenty. **What a pass mints, it runs first** (DECISIONS 215 §2): Opus runners under
   `tools/brief/runner-frame.md` run each item's unrun rows in the original and rewrite its paragraph, and
   `brief.py` seats no item that says `not run`. **A reader of a landing that rests on a sweep reads the sweep's closure and view** (214
   §5), **a finding on a poked object says so** (214 §7), and **a pass whose stills did not reach the tranche
   writes the drive that does** (214 §11; `tools/drives/queue-site.drive`, and `hold-somebody.drive`, the pass's from 215 §8).

**It never moves what is the user's**: the roster, the worker count, the
phase, the finish line, the thesis, a hard constraint, or anything a
decision entry reserves. Those it writes as recommendations at the top of
its record, under "For Ramon", in twelve lines or fewer, with the tranche's
landings a day, its list price and what the pass changed, and it sends one
push notification saying the record is there. **Three things reach the user
at once, from the commander or the pass**: the kill rule tripped, a
permission-shaped block, and a booking gate still red after its second
commit. The user's silence is consent to nothing on the fenced list.

**A pass that designs a render step looks first** (DECISIONS 127): it draws
the client's still at each photograph's camera (`client --frame N --still`)
and sets it beside the photograph before it reads a score. **It uploads the
pairs it drew** (DECISIONS 140 §6): one folder, `share <dir>
attrition/pass-<date>/`, the link in the record's "For Ramon". No lane
uploads, and nothing of it enters the repo. **A pass that names the
client's word draws the binary's own stills with a selection, through `zsh
tools/pass_look.sh <pass dir> --upload attrition/pass-<date>/`** (DECISIONS
164 §3, 190 §5), which carry the HUD the window's draw composes, **and more
than the selection the photograph holds**: the capital, a Citizen, a
military unit, a box of several and a building that is not the capital
(DECISIONS 166 §5). **A pass whose stills come out the last pass's to the
byte across a tranche that changed the client writes the drive that reaches
the change** (DECISIONS 201 §7; `tools/drives/menu-hold.drive`), and reads
the drive's own lines for what a still cannot show. **A still that equals the last pass's is asked what it shows
before it is counted** (DECISIONS 220 §7): `presses.drive` pressed cells a landing had moved, hit none, and drew a
building with nothing done to it for three passes.

Launch a fan-out in waves, not whole; readers write to durable storage from
their first finding; verify which model actually ran from the transcript,
never from the spawn parameter. **A wait is on a pid or on a line of a
file, bounded, through `zsh tools/wait_on.sh`** (DECISIONS 216 §12): the kill
guard refuses a `pgrep -f` in a loop's condition, since two waiters that
hold the same words wait on each other; the Bash tool's `timeout` does not
bind a backgrounded command; a brief that says "not while X runs" gives X's
pid or its log's last line; and a subagent that ends its turn on a wait has
handed back, so a hand-back that says it waits on its own background work
is looked at within the hour. The watcher wakes a row under which a wait
has stood three hours with nothing but waiters beneath it. Rationale in `docs/DECISIONS.md` entries 22
and 23; the operating checklist in `docs/audit/README.md`.
