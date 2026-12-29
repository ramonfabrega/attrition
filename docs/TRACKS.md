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
| **play** | a person plays a whole game in the window and nothing in it stops them | `Play:`, the rows of `docs/PLAY.md` a test holds, each seen red on the fault its row names | the client's tests | **open**: `Play:`, `Client fidelity:`; 32 of 32 live areas of the strip and the bar are drawn; 0 takes the mouse unseen and 0 act unseen (`docs/CLIENT_INPUT.md` §145.5); the rows a game finds are a person's to add |
| **census** | the territory count tells the truth about the original's 3,611 simulation functions | ported · replaced by design · open, the readers' marks landed row by row (`docs/audit/2026-11-06-territory-*.md`; lore's scoring of the `replaced` groups) | `tools/census.py`'s pins | `Rubric:`, `Census:`; filler for an idle lane |

Earlier passes' paragraphs, 2026-11-22 to 2026-12-23, second, are in their records under `docs/audit/` and in entries 152 to 212; those from 2026-12-17, second, on, and the table's state column as it stood, dated 2026-11-14, are whole in `docs/audit/2026-12-18-tracks-history.md`.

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

**At the pass of 2026-12-24, evening** (entry 214): **checksum** — parity 328 of 328 and the fortieth closed, from
320 and 2 of 8 in the tranche: eight rules, each one record wide; the forty-first is taken as it stood, 1 of 8 whole as
found, 42 % of its states: two rows at the ally mask's gate, one at the start itself, the empires' order under a team-8
seat, which a reader named before its game was scored, one under team style 7, and three whose causes are unread: six
items; ours ends 172 of the 175 games the original closes on its tick; six readers found no booked parity number wrong
for the fourth pass running, and one built arm and one pinned test that are; the readings' ledger is 46 open, 27 new,
eleven of them run in the original, and one row a landing struck is open again; a sweep's own writes are held by a
guard after a third stood in for the port, 22 runs unread; **the client** — fidelity 6, 11, 9, 13, 3, unmoved; 27 of 31
live areas of the strip and the bar are drawn, two more wearers of the progress button found; the score list draws its
9 pages, and a drive's stills show the queue's column and a site's panel; **renderer** — no seat; **the loop** — twenty
landings at 5.28 USD a landing, thirteen gates and one red; an expired login stopped every row for nine hours, and the
watcher tells it now; a lane's gate names the tree it read; sixteen items stand in the queue.

**At the pass of 2026-12-25** (entry 215): **checksum** — parity 335 of 336, from 329 at the forty-first's fold: six of
its seven parted rows closed in one tranche, each leaf one predicate wide; row 2043 stands on 1,433 and was run at the
pass, ours stopping at two sites; ours ends 174 of the 175 games the original closes on its tick; five readers found no
booked parity number wrong, the fifth pass running; the five seated items that said "read, not run" were each run
before a lane takes them, every reading held, and `brief.py` seats none so worded; the forty-second is listed: a solo
file can hold 7 of the 27 handlers no scored game enters, the ceiling 63 of 83, taken 2026-12-25 and
pinned as found, 0 of 8 whole; the readings' ledger is 46 open, 19 new, nine of them run by a reader; **the client** —
fidelity 6, 10, 10, 13, 3, F22 down on a building selection's cursor; the areas' count is held to its table by a test
(the play row above); a drive's still shows a building that holds somebody without its train buttons, the tranche's own
break and the client's first item; a decided game steps no frame in the original and ours runs on; **renderer** — no
seat; **the loop** — twenty landings at 4.35 USD a landing, twelve gates and one red; the ledger states no count, a take
says the defines it lacks and a game that stops ends itself; fifteen items stand in the queue.

**At the pass of 2026-12-25, evening** (entry 216): **checksum** — parity 340 of 344, from 335 of 336: row 2043 whole
and the forty-first closed, the forty-second declared, taken by the driver, pinned at 0 of 8 and 4 of 8 by the tranche;
its four open rows each have a cause run in the original (a Militia's stance byte, a Merchant's idle think on a
building, an attack that retargets a strafing plane), and all three leaves the driver minted from a printer were wrong
in a clause or in direction, so a leaf is run before it is seated whoever mints it; ours ends 177 of 177 games on the
original's tick; the forty-third's four terms are ruled and no draft walked; the readings' ledger is 39 open, 15 new,
11 of them run by a reader; the blind list is 46 open after 58 takes were measured against it; **the client** —
fidelity 6, 9, 11, 13, 4: F21 down on a cursor pin that was held to the reading ours was built from, 4 of 8 in the
original's run, and F43 new, the end window's reason line; `Play:` 31 of 33; a drive of 19 stills shows Spies that
cast nothing on a Tower; **renderer** — no seat; **the loop** — twenty landings at 5.44 USD a landing, seventeen gates
and three red, none on a landing's code; the pass stood 39 hours on two waits that matched each other, and a wait on a
name is refused, a bounded waiter stands in its place and the watcher wakes a wait that has stood three hours; fifteen
items stand in the queue.

**At the pass of 2026-12-27, evening** (entry 217): **checksum** — parity 348 of 352, from 340 of 344: the forty-second
closed on the original's own sums and the forty-third declared, taken and 4 of 8; its four open rows each have a leaf
run in the original, and two of its four terms are entered by no file (a city's close over a standing site, a
declaration on the person who leads), so a term's gate watches the state the file meets and both go to the
forty-fourth, whose four terms were each run before they were ruled and none walked; ours ends 179 of 179 games on the
original's tick; five readers found no booked parity number wrong; the readings' ledger is 29 open, seven new and one a
landing struck open again; **the client** — fidelity 6, 9, 12, 13, 3: F43 up to Divergent, its line drawn and a loser's
text wrong on 1,728 cells; four pins a lane lowered on a reading were right as they stood, the original sending a
squad's captain alone; 31 of 32 live areas drawn and 1 taking the mouse unseen, a row having been named for what ours
lays; `Play:` 31 of 33, P22 down on any plane; the game menu ruled to the original's seven items; all 27 stills moved;
**renderer** — no seat; **the loop** — twenty-one landings at 5.27 USD a landing, fifteen gates and three red, none on
a landing's code; a landing may be merged under a running gate, the gate's call stands alone, and `book.py` holds the
queue's section whole; fourteen items stand in the queue.

**At the pass of 2026-12-28, morning** (entry 218): **checksum** — parity 360 of 360, from 348 of 352: the forty-third
closed, the forty-fourth declared, taken, 1 of 8 as found and closed in a day, and no row is open; five readers and a
fork found no booked number wrong and 23 things ours does not do, 22 ratified at both sites; the forty-fifth's four
terms are ruled, each run in the original first (a patrol's ninth point, an `attack` that ignores Spies at the queue's
head, a level typed to its floor, a Disband of a Library and in a city just taken), a declaration's walk runs every
term's watcher on every file, and no ledger row a term stands on is built ahead of its pin; four rules the
forty-fourth's leaves built on a reading held when run past their instance; the readings' ledger is 36 open, eighteen
new; **the client** — fidelity 6, 10, 14, 12, 4: F43 up to Provisional, F26 down to Divergent on a run, two rows new;
area 11 has three causes where the queue named one, the count of areas unmoved; `Play:` 30 of 33, P15 down, its
sentence a feature of ours and false of the original; twelve parks and four drafts run before the mint, four struck;
21 of 27 stills came out the last pass's and a drive was written for what the tranche changed; **renderer** — no seat;
**the loop** — twenty landings at 5.90 USD a landing, twelve gates and one red, on no landing's code; the bound of two
ungated bookings counts past a running gate's commit while the last finished gate is green; fourteen items stand in
the queue.

**At the pass of 2026-12-28, evening** (entry 220): **checksum** — parity 368 of 368, from 360 of 360: the forty-fifth
declared, minted wrong in all eight files, minted again, 0 of 8 as found and closed the same day, and no row is open;
six readers and a fork found no booked number wrong and 33 things ours does not do, all ratified at both sites; three
checks stand between a mint and its games (a file held to its lobby, the first two games scored before the rest, a pin
that refuses rows parting as one); the forty-sixth's four terms are ruled, each run in the original first (a Recall at a
number taken again, a move's `disembark` byte, a `come_out` ashore, the Spanish map bit); a rule whose two sides stand
on disk is an item and no term (the lobby's population limit, read by nothing of ours), and a panic is mended first (a
Disband behind a technology on the first of two Libraries, read); four rules built on a reading held when run; the
readings' ledger is 41 open, twenty-one new; **the client** — fidelity 6, 10, 15, 12, 4: no row moved, F47 new; 32 of 32
live areas drawn; `Play:` 32 of 33, P22 and P15 held again; ten parks and four drafts run before the mint, five struck;
40 of 44 stills came out the last pass's, one drive had gone hollow and was mended, and a new one reaches the tranche;
**renderer** — no seat; **the loop** — twenty landings at 5.41 USD a landing, ten gates and none red; the close of a
battery is the closing lane's; fourteen items stand in the queue.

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
