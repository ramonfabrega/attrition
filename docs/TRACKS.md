# The tracks

The finish line, decomposed into the avenues the loop can run, each with
the number a landing moves and the gate that says the move was real. The
steering pass maintains this page (`docs/LOOP.md`, "the passes"); the
queue books from it; no backlog file stands under it (`docs/DECISIONS.md` entry 125). A fresh
session reads the queue first and this page second, to know which track
its item serves. Written at the seventy-fourth pass, 2026-11-08, with Ramon
on the steer row (`docs/DECISIONS.md` entry 114); the milestone and the
order of play are the seventy-sixth's, 2026-11-09, also with Ramon (entry
116).

## The finish line (decided with Ramon, the seventy-fourth pass)

Our own app, no Wine. It opens in a moment. A lobby asks for a map, a
nation and computer opponents; one click, and the game is on screen fast,
drawn with the original's art, running smooth and light. You play a whole
game against the computer. Under the picture the rules are the original's
exactly: fed the same orders, Rise of Nations does the same thing frame for
frame. A game can be saved and replayed, by us and by the original.

**What "exactly" is counted in** (entry 132 §10, Ramon, 2026-11-13): zero
mismatched frames on the twelve state checksums over a declared set of
games. The original computes them every turn and prints them only in a dump
window; step H (item 4214) hooks them every frame. Until it prints, the
draw stream's floors stand in, and they are blind to state: two files three
units apart agree on every draw of 24,001 frames.

Not in it, by design: multiplayer, Conquer the World, the editor, new art.
Each is a finish line of its own, after this one is finished and tested.

## The milestone: one lobby, all the way through

**A game played here, on a start built here, is replayed by the original and
agrees with it for its full length.** One lobby — Great Lakes, the harness's
own — taken through every track it needs before any track goes wide:

1. **The start, built** from the lobby's choices with no dump of the
   original (`Start: 1 of 161`; 161 of 161 since item 4211).
2. **The game run from that start** in lockstep with the lobby's long
   capture, where it ran from an installed dump before.
3. **A recorded game written** in the original's container, and the
   original playing a file we wrote (`docs/RECGAME.md`, the playback
   preflight).
4. **Orders minted through `Command`** — a script first, the client's mouse
   after — carried in that file.
5. **The checksum**, ported, agreeing on the frames the playback prints.

Once a person plays, no capture of the original exists to diff against. The
original replaying our game is the only oracle left, and it scales to every
game anyone plays afterwards. So this is reached before the start block is
taken across the other 160 lobbies, before M is counted on a second lobby,
and before the census filler: breadth on a track is the filler, and the
chain is the headline. The steps are booked in `docs/QUEUE.md`; the driver
designs each as the one before it lands.

**Closed at the pass of 2026-11-18, second** (entry 143 §1): all five
steps, step 5 ratified with its limits named. The headline since is the
finish line's own counter, parity on the declared set (entry 143 §2).

## The tracks

| track | what "done" is | the number | its gate | where its state is read: its lines of `docs/QUEUE.md`'s scoreboard, and the newest pass's paragraph below |
|---|---|---|---|---|
| **rules** (phase 3) | every captured game replays in lockstep for its full length | the scoreboard's words, `rondata::diff`'s floors; entry 29's three counters | the release diff suite | **whole**: `Scoreboard:`, `Golden:`; no item stands, and a chapter is booked only when another track's frame needs one |
| **structure** | the sim crate has a public surface and subsystem boundaries, the tests and sweeps live outside the source, nothing is defined twice | `docs/STRUCTURE.md`'s shape counts (files in the flat root, lines of test code in `src/`, duplicated names, the `Sim` struct's fields), each falling to its target; **every floor unchanged on every landing** | the whole release gate, no behaviour diff | every target met: `Structure:`; a gate on every later move |
| **renderer** (phase 4) | a captured game drawn with the original's art, placed where the original would draw it | pieces in register K of M (`docs/RENDERER.md` §5.4); frames in register as its floor; the clock: seconds to lobby, seconds to frame zero, slowest-percentile frame milliseconds, peak resident memory | a `render` crate's pins, parsed as the queue's | `Renderer:`, `Clock:`; no seat |
| **start** | a game starts from a lobby's choices with no dump of the original: map generation's remaining chain and the frame-zero start builder | the start block equal to the original's on every lobby on disk (the dumps print it) | `rondata::diff` on the start blocks | **closed**: `Start:` |
| **checksum** | the original's full-state hash, ported, compared per frame against the original's own | ~~frames whose hash agrees, of the frames the original prints under `CHECKSUM=2`~~ the state lines that agree, of twelve, on the frames a `DUMP_ALL` window of the playback prints (entry 119: that setting prints no frame) | the diff suite | **the headline**: `Parity:` and the `Parity held out` lines; `Checksum:` |
| **orders** | a mouse and keyboard mint the same order stream the replays carry; the stream is the replay and, later, the network format | orders issued through the public `Command` API replaying in lockstep | the diff suite on a minted stream | **step 4 closed**: `Recording:`, `Orders parity:` |
| **lobby** | our own screen producing the start's choices | a page of client code; no counter | the client's tests | `Lobby:`, `Hud:` |
| **AI** (phase 5) | a computer opponent plays a whole game against a person in our client | the held-out battery, games nobody tuned for scored on their first try; then the original replaying games played here against the computer | the diff suite; the original on the capture lane | **ported as far as the captures reach**: `Held-out:`; what remains is the branches no capture entered, which a person's play will enter and the milestone's oracle will score |
| **save and replay** | a game saved as seed plus orders, replayable here and written back into the original's recorded-game container | a saved game replays to the same hash; the original replays one of ours | the diff suite; the original on the capture lane | **step 3 stands**: `Recording:` |
| **play** | a person plays a whole game in the window and nothing in it stops them | `Play:`, the rows of `docs/PLAY.md` a test holds, each seen red on the fault its row names | the client's tests | **open**: `Play:`, `Client fidelity:`; the rows a game finds are a person's to add |
| **census** | the territory count tells the truth about the original's 3,611 simulation functions | ported · replaced by design · open, the readers' marks landed row by row (`docs/audit/2026-11-06-territory-*.md`; lore's scoring of the `replaced` groups) | `tools/census.py`'s pins | `Rubric:`, `Census:`; filler for an idle lane |

Earlier passes' paragraphs, 2026-11-22 to 2026-12-18's second, are in their records under `docs/audit/` and in entries 152 to 198; the six from 2026-12-17, second, and the table's state column as it stood, dated 2026-11-14, are whole in `docs/audit/2026-12-18-tracks-history.md`.

**At the night of 2026-12-18 to 19** (entry 199 §5 to §7; no pass, the commander paused): **checksum** — parity 271 of
272, held out 263 of 264: the thirty-third's eight joined, row 129 whole, row 29 from 14,237 to 14,318; **start** — a
survey of 292 games over the whole lobby page came 27 whole as found, and 83 on the night's tree after the resources'
spread, the random styles, `scale_land_area` past its allowance and the team deal; the sweep 41 of 41; the survey is
an instrument and its line Ramon's; **play** — `client --drive FILE` draws a driven game with no window; the page's
Start, the build page's cells and the placement's inks mended by it; the keys 275 of 360, F15 Verified; **the loop** —
twelve rows in three hours on a reset's quota, the disk taken to its floor by cargo's incremental cache, five reds no
branch had alone, and no reader on the night's code.

**At the pass of 2026-12-19** (entry 200): **checksum** — parity 271 of 272, held out 263 of 264, unmoved: row 29 from
14,317 to 14,318, and its next item is sixteen readers of the slot's bit built at their addresses, where the last kept
five by a shrink against one state; the thirty-fourth opened on a sweep of 171 setting values no game held, 139 of 146
lobbies whole to state 254 as found, a scoreboard line now, and the pass took the seven partings' leaves (runs 2791 to
2794): a research's time under `TECH_COST`, the Nomad start's groups, the `GAME_RULES` 8 preset; **play** — 27 of 28,
the keys 275 of 360; F15 and F10 read Divergent on one definition, a row being its weakest claim: ours' game menu does
not hold the keys from the scroll, and the minimap's trader arm mints a move; **renderer** — no seat; **the loop** —
four landings on four scoped gates, none red, behind the night's sixteen at the backstop; three Opus 5.5 readers read
the night's code and item 5398's, nothing blocks, four rows on the ledger; the fifth seat stands empty with no item.

**At the pass of 2026-12-20** (entry 201): **checksum** — parity 271 of 272, held out 263 of 264, unmoved: row 29
stands on 14,318 after two builds, and two probes of the pass (the army's count on the slot's bit, a prune at
`Group::add`'s head) moved no line, so its item opens on the original's own search run on a packet; the thirty-fourth is
declared, 6 of 8 whole as found, and its two rows have their leaves (runs 2818, 2819): one unit's `cavarch_o` on row 79,
a group the original splits on row 42; the sweep took the human's 22 nations, 161 of 168 whole; the thirty-fifth is
eight swept values to 24,000; **play** — 27 of 28, the keys 285 of 360; three of five fidelity rows the tranche moved up
came down by the definition (F15 on ctrl Q's question, F10 on the trader's press search, F04 on forms no host parsed),
and a landing that moves a row now answers three questions first; **renderer** — no seat; the stills are the last
pass's to the byte, and a second drive holds an arrow under the menu; **the loop** — twenty landings on four seats in
7.9 hours, nineteen scoped gates, two red; four Opus 5.5 readers read the tranche by crate, nothing blocks, five rows on
the ledger; a lane's row is reaped on its gate's green log, a specification numbers a section once, the sweep's found
column has its own pin; the fifth seat stands empty with no item.

**At the pass of 2026-12-20, second** (entry 202): **checksum** — parity 278 of 280, held out 270 of 272: row 79 whole
(a Bribe's pair written before the liveness kill) and the thirty-fourth on `SPENT`; row 29 moved four times, 14,318 to
14,573, and the pass's take (run2823) puts its leaf on one unit's path, five waypoints stored end for end; row 42
stands on 5,349 after three probes of two passes; the sweep reads 166 of 168; **play** — 27 of 28, the keys 292 of 360;
two more fidelity rows came down on arms read at the address (F10 on the trader search's visibility, F09 on a right
press over an empty selection), 6, 9, 9, 13, 2; **renderer** — no seat; a drive holds an arrow under ctrl Q's question,
which ours draws as a line of text; **the loop** — twenty landings in 5.9 hours, ten gates and five red, none green
after 05:28, so thirteen landings stand on the drain's whole gate alone; the gate now runs the offline step again
beside a loaded host, calls a drained clock over its cores unmeasured, pins an open row's score at the merge and names
the runnable threads, and the chain asks what stands ungated before a merge; a tool's count asks the stop line.

**At the pass of 2026-12-20, third** (entry 203): **checksum** — parity 280 of 280, held out 272 of 272: rows 29 and 42
whole and the thirty-third and thirty-fourth closed, the value sweep 168 of 168; four of row 29's landings were one
shape, and five readers read all 237 of the sim's `.alive()` sites at the address: the original asks the slot's bit at
169 and hit points at none, the flip built alone holds every game, and the family is one item; **the client** —
fidelity 6, 10, 8, 13, 2: F09 is Divergent again on four arms beside the one its item mended, and its next item
builds the original's `dragging` field; **renderer** — no seat; the stills are the last pass's to the byte, and a
third drive holds a right press over an empty selection; **the loop** — thirteen landings on four seats in 6.1 hours,
thirteen gates, three red; a tier-1 gate runs the battery its own booking closes, the freeze never takes a log a test
asked for, the booking tool refuses before it writes, and the tests of elapsed time are listed; every seat has an item.

**At the pass of 2026-12-21** (entry 205): **checksum** — parity 287 of 288, held out 279 of 280, and 284 of 285 by
games: three of the thirty-fifth's whole rows are the thirty-third's row 9 on every frame of the original's own sums,
each game's one swept value moving no state (`docs/RECGAME.md` §208); row 1169 whole, row 1059 from 7,719 to 21,876, and the pass's take puts
its leaf on one guy's `avg_speed`; the thirty-sixth is each end condition under the `VICTORY` that reads it, eight
games, and ours has no arm for the score, the time limit, the chairs or the economy; **the client** — an app that
finds the install, `Play:` 28 of 29; fidelity 6, 10, 10, 13, 3: F09 falls a third time, on the mouse's capture beside
the field its item built, and F38 on Space over a focused button, each next built as the original's field; F06's
oracle holds on two packets and the row waits on three arms no packet reaches; **renderer** — no seat; **the loop** —
fifteen landings in 8.0 hours, thirteen gates and four red, none a lane's code; the booking tool now refuses the
tranche's four slips, an emulator's fan-out joins the host budget, and the census reads no lister, port 747.

**At the pass of 2026-12-21, second** (entry 206): **checksum** — parity 296 of 296, held out 288 of 288, 291 of 291
by games; the thirty-sixth taken and whole on every line to each close, and ours over on the original's tick on two of
its eight: `GAME_END` 145 of 151, the score goal, the time limit, the chairs and the income unbuilt, items 5484 to
5486; the thirty-seventh is the ways of the end arms no game fired; **the client** — `Play:` 28 of 29; fidelity 6, 10,
10, 13, 3: F09, F41 and F42 down on rows read at the address, and a row now moves up at a pass alone; the ledger
holds nineteen rows; a reading has the live pump dropping orders the keys mint; **renderer** — no seat, the stills the
last pass's to the byte; **the loop** — fifteen landings in 8.6 hours, thirteen gates and four red; the client tests'
process storm ended at its source, every gate prints the host's creations, a capture's launch holds the display awake.

**At the pass of 2026-12-21, third** (entry 208): **checksum** — parity 296 of 296, unmoved, and `GAME_END` 151 of 151
by the tranche (the score goal, the income, the time limit and the chairs built); the thirty-seventh is declared and
untaken: the original did not start on the capture lane from 23:19, three launches on both lanes, the cause not found;
the supply is the ends outside `process_victory` (every declared game holds one `ELIMINATION` value) and the order
handlers no scored game enters, 50 of 83 on the pinned traces; **the client** — `Play:` 30 of 31, P21 310 of 360 as a
count of table rows, a press through the window its next instrument; fidelity 6, 10, 10, 13, 3: F09 falls a fifth time,
on the panels the original's hit test names and ours does not, F06 and F38 beside it; a person's game is kept and read
against the original by one command, which now reads the build that played it; **renderer** — no seat, no stills drawn;
**the loop** — twenty landings in 5.8 hours on Opus 5.6, eleven gates and none red, six landings an instrument with no
build; a drain's push makes its handover, an instrument and its build are two items, and a lane's reflex before a gate
reads the gate's own list.

**At the pass of 2026-12-22** (entry 209): **checksum** — parity 296 of 296 over the closed batteries, and rows again:
the original started on the capture lane after a login at the console, the cause of the stall not found, and seventeen
games were taken; the thirty-seventh is 7 of 8 whole as found and the thirty-eighth 4 of 8, `GAME_END` 164 of 166; the
one game whose human gives eighteen kinds of order parts on `leaders` at 1721 and on `units` at its first `patrol`, where
342 of the 652 scored takes have a human who orders nothing, so a battery's page names its human's rule from here and
the thirty-ninth is that rule on eight declared rows; **the client** — `Play:` 31 of 32; the keypad arrives folded by
the window's procedure and four sites of the tranche were built on the other side, `PRESSED` 308 by the original's
route; fidelity 6, 11, 9, 13, 3: F42 up on its reader's run, F09 down a sixth time on buttons nobody had named, and its
instrument is now the hit test over the whole frame; **renderer** — no seat; the stills at rest are the last drawn set's
to the byte and a drive shows a right click on the help button moving the Scout; **the loop** — nineteen landings in 8.2
hours, twelve gates and none red; the booking tool makes its commit, the brief reads the week, a lane lands over the
blind list's added rows, the readers' frame is kept, and the ledger holds 18 open rows.

**The order of play** (the seventy-sixth pass, entry 116). The milestone
first, one lobby deep, on the driver's own builders; the renderer beside it
on one lane, taking textures and team colours next; then the lobby screen
and the client's input, which the milestone's steps 3 and 4 make
checkable; then breadth — the other lobbies' start blocks, M on more
lobbies, the census filler — as filler for an idle worker. The rules track
is whole and stays whole: its floors run on every gate forever.

**The workers** (entries 116, 126, 128 §4, 129 §1, 134 §2, 196 §2): five
seats since 2026-12-18, two on parity, two on the client and one on the
gate itself, Ramon's word; three gating
seats since 2026-11-14, on a day's budget of about fourteen points: since
2026-11-15, with parity's four lines whole, one lane on render, one on the
client's input, and the driver's builders on the chain's leaders line. At
most one lane holds an item the queue marks whole. No lane gates whole but
a `structure` lane since entry 132 §6: a lane's gate runs its brief's
filters and the booking gate, scoped, runs the corpus. The count is
Ramon's, and a pass moves it only by recommending; he may add a fifth or
sixth mid-tranche on the booking gate's minutes.

## What stands closed, as the code pins it

Chapters no landing has moved since 2026-11-20 (`docs/DECISIONS.md` entries 133 §6, 186 §6). **Each count is a
constant in the code, read against its pin at a pass, and the constant is the count.** The two paragraphs that
listed them here to 2026-12-18, each count with its items and runs, are whole in
`docs/audit/2026-12-18-tracks-history.md`; a landing that moves one changes the constant and its scoreboard line.

- **The milestone, one lobby all the way through** (entry 143 §1; steps 3 and 4: `docs/RECGAME.md` §8 and §9,
  `docs/CLIENT_INPUT.md` §5; step 5: `docs/CHECKSUM.md`, entries 119 and 120). The minted orders are `INPUT_*` in
  `crates/client/src/input.rs` (`Recording:`, `Hud:`). The state lines on the packets are `PACKETS_SCORE` in
  `crates/rondata/src/diff/checksum_lines/packets.rs` and `LEADERS_HELD_OUT` in `checksum_lines.rs` (`Checksum:`).
- **The renderer's rows** (entries 129, 133 §5, 139 §1; `docs/RENDERER.md` §5.4) are constants named for their
  photograph (`RUN1559B_3279_*`, `RUN1564_3279_*`, `RUN1564_3294_*`, `RUN1570_*`, `RUN1665_3279_*`) in
  `crates/client/src` (`borders.rs`, `dead.rs`, `fire.rs`, `goods.rs`, `ground.rs`, `minimap.rs`, `patch.rs`,
  `roads/tests.rs`, `selection.rs`, `shadows.rs`, `weathering.rs`; `GRASS_HUE` in `tint.rs`) and
  `crates/render/src/silhouette.rs` (`Renderer:`). What a pass saw that no row counts is in that pass's record
  under `docs/audit/`, "What the pass looked at", and the open differences are `docs/RENDERER.md`'s.
- **The orders' parity**: 28 of 28 files of a person's orders whole on the twelve lines, `ORDERS_LINE` in
  `crates/rondata/src/diff/recording_orders.rs` (item 5266 the last). Its scoreboard line left the queue on 2026-12-21,
  where `Game end:` took its place under the handoff's bound.
