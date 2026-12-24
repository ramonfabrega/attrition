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

Earlier passes' paragraphs, 2026-11-22 to 2026-12-20's second, are in their records under `docs/audit/` and in entries 152 to 202; the nine from 2026-12-17, second, and the table's state column as it stood, dated 2026-11-14, are whole in `docs/audit/2026-12-18-tracks-history.md`.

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

**At the pass of 2026-12-22, second** (entry 210): **checksum** — parity 312 of 312 and no battery open: the
thirty-seventh and thirty-eighth closed in the tranche that found them, `GAME_END` 166 of 166, four of five rows on one
family, a defeated leader read by the wrong bit, which a reader then ran at every site: the landings' sites match and
three older ones do not; the human's file was taken a second time, with its `reject` mended, and parts where the first
does, on the patrol's body at 2,501 and one frame after the human's `accept` at 3,843, so the thirty-ninth is declared
now and taken once both leaves land; **the client** — `Play:` 31 of 32, P32 485 of 485, 293 of them now on a side
generated from the original; fidelity 6, 11, 9, 13, 3, unmoved: the arms that held F38 and F41 are built and each row
stays on another that was run, F09 on the score list's lines, which no packet holds; the grid's last 16 cells are half
a pixel; **renderer** — no seat; the stills at rest are the last drawn set's to the byte and a drive shows shift V on
the capital queueing nothing; **the loop** — twenty landings in 9.8 hours, fifteen gates and two red, both paperwork;
Neon's and Astra's branches merged behind a reader that found the stall sampler sampling a shell; a lane adds its own
battery to `SPENT`, an item holds a run or a build, a lane gates in its own tree, and the ledger holds 19 open rows.

**At the pass of 2026-12-23** (entry 211): **checksum** — parity 312 of 312 and the thirty-ninth open at 0 of 8 as
found, the first battery whose human gives every kind of order: its games reach 31 % of their states and 87 % of the
first 6,001, the original closes two of them on the ticks ours predicted (`GAME_END` 168 of 168), and its eight leaves
are five items once read against the seam walk: five rows part on a turret's angle on the state ours first asks a pivot
node its table lacks, four more lines on the launch table's fallback, one on a computer's peace gift, one on a blow's
damage, one on a job a computer queues; the human's two older files went 2,501 → 7,809 and 8,344 in the tranche; the
order handlers a scored game enters are 56 of 83, from 50 and never from 32, and that count says nothing past a take's
first parting; **the client** — `Play:` 31 of 32, P21 318 of 360, the gate on bound keys 2,048 of 2,048; fidelity 6, 11,
9, 13, 3, unmoved: F38 stays on the end window's release over ctrl Q's question and F41 on a solo game that plays on
under a modal window, both run; the minimap's quad is one map's; **renderer** — no seat; the stills at rest are the last
drawn set's to the byte and a drive shows the strip's three keys change its layout and the bar's change nothing; **the
loop** — twenty landings in 5.7 hours at 9.14 USD a landing, ten gates and two red, neither a behaviour; a first build's
mark counts from the lane's first turn, a list is minted as the builds it names, `main.rs` is carved before the client's
seats fill, and the ledger holds 21 open rows.

**At the pass of 2026-12-23, second** (entry 212): **checksum** — parity 316 of 320 and the thirty-ninth 4 of 8, from
312 and 0 in the tranche, its reach 31 → 82 % of states: ten rules the first human to order every kind was the first to
reach, and four rows and two files still part, each leaf printed; five readers found no booked number wrong; the
readings' ledger is 25 open, fifteen new, and of thirteen of its own rows read through to their callers two fell and two
fell in part, so a row is now run before its item is seated; the fortieth is owed and holds two assassin lobbies, a
rule no declared game plays; **the client** — `Play:` 31 of 32, P21 318 of 360; fidelity 6, 11, 9, 13, 3, unmoved: F38
now stays on a declaration unanswered at a game's end and F41 on the game's keys under a diplomacy screen; the play
clock under a window is run; 17 of 28 live areas of the strip and the bar are drawn and 8 take the mouse unseen;
**renderer** — no seat; every still differs from the last set's: the score list draws its players' lines and alt I
closes the bar; **the loop** — twenty landings in 7.2 hours at 10.03 USD a landing, eleven gates and two red, neither a
behaviour; a leaf's paragraph is a printer's and names no site, a take waits on the host's load and is compressed at
its filing, and the booking's check reads the batteries' guards.

**At the pass of 2026-12-24** (entry 213): **checksum** — parity 320 of 320 and the thirty-ninth closed, from 316 and
4 of 8 in the tranche: four rules, each one record wide, and run2877's file whole; the fortieth is taken, 2 of 8 whole as
found, 61 % of its states, and its six leaves are six items, none shared: two Bombers the original makes as an age lands,
a path's near node, one field on state 0, a capital's all-clear, three unit cells and a Submarine's flag; five readers
found no booked number wrong for the third pass running; the readings' ledger is 40 open, 26 new, nine of them run in
the original; of the port's own "never" notes eight are stale and six switch off a branch the original takes, and the
seam walk now plays the two files with a person's orders; a third name asked of the install's tables that resolved to
nothing is mended and every such name is held; **the client** — fidelity 6, 11, 9, 13, 3, unmoved; 25 of 28 live areas
of the strip and the bar are drawn, not the 23 the tranche counted, 2 take the mouse unseen, and a site's progress
button is a 29th; the score list draws 8 of 9 pages, each seen on a drive's stills; **renderer** — no seat; **the
loop** — twenty landings at 6.58 USD a landing, nine gates and one red, the driver's own omission, which the booking's
check now refuses; an item of a layout is minted with its facts run, and the queue is at its eighteen.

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
