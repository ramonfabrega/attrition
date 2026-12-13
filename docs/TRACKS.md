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

| track | what "done" is | the number | its gate | state at the pass of 2026-11-14 (earlier states in the passes' records under `docs/audit/`) |
|---|---|---|---|---|
| **rules** (phase 3) | every captured game replays in lockstep for its full length | the scoreboard's words, `rondata::diff`'s floors; entry 29's three counters | the release diff suite | **whole** (`Scoreboard:`, `Golden:`): every word at its length, 130 chapters closed; no item stands; a chapter is booked only when another track's frame needs one |
| **structure** | the sim crate has a public surface and subsystem boundaries, the tests and sweeps live outside the source, nothing is defined twice | `docs/STRUCTURE.md`'s shape counts (files in the flat root, lines of test code in `src/`, duplicated names, the `Sim` struct's fields), each falling to its target; **every floor unchanged on every landing** | the whole release gate, no behaviour diff | every target of `docs/STRUCTURE.md` met (`Structure:`), and a gate on every later move; item 4224, one walk a game, is booked under its kind, whole |
| **renderer** (phase 4) | a captured game drawn with the original's art, placed where the original would draw it | pieces in register K of M (`docs/RENDERER.md` §5.4); frames in register as its floor; the clock: seconds to lobby, seconds to frame zero, slowest-percentile frame milliseconds, peak resident memory | a `render` crate's pins, parsed as the queue's | `Renderer:` K 59 of M 60 (4208's birds), frames 35 of 35; the rows read the client's still (4171), and the ground, the coast, the land's light and tint, the trees, the ring, the paved base and the trees' shadows have landed on it (4173 to 4223); the lake lit in HDR with its surf (4232 to 4239) and the fire's particles, light and bloom (4233 to 4241); the pass of 2026-11-14, second, looked and booked the buildings' colour, the mountain and the map's edge (4245 to 4247) |
| **start** | a game starts from a lobby's choices with no dump of the original: map generation's remaining chain and the frame-zero start builder | the start block equal to the original's on every lobby on disk (the dumps print it) | `rondata::diff` on the start blocks | **closed**: `Start: 161 of 161 lobbies` (4034, 4186, 4196, 4211), the harness's lobby walked from it for 24,000 frames |
| **checksum** | the original's full-state hash, ported, compared per frame against the original's own | ~~frames whose hash agrees, of the frames the original prints under `CHECKSUM=2`~~ the state lines that agree, of twelve, on the frames a `DUMP_ALL` window of the playback prints (entry 119: that setting prints no frame) | the diff suite | **open**, the milestone's step 5 (`Checksum:`): state 8 of 12 lines, lines 422 of 1,053; the leaders line the last that counts, `LEADERS_HELD_OUT` 23 (item 4159); parity 0 of 1 games, step H printing every frame (4214, run1578), its first partings units 6907, guys 7273, builds 7383, groups 8206 (items 4243, 4244) |
| **orders** | a mouse and keyboard mint the same order stream the replays carry; the stream is the replay and, later, the network format | orders issued through the public `Command` API replaying in lockstep | the diff suite on a minted stream | **step 4 closed** (`Recording:`): clicks, right presses, a box, an attack and a follow, each minted here and played by the original (4149 to 4202); item 4249 counts the order kinds the client mints, toward a game a person plays (entry 134 §11) |
| **lobby** | our own screen producing the start's choices | a page of client code; no counter | the client's tests | `Lobby:` 161 of 161; a plain HUD, the menu and the panel (`Hud:`; 4197, 4198, 4203) |
| **AI** (phase 5) | a computer opponent plays a whole game against a person in our client | the held-out battery, games nobody tuned for scored on their first try; then the original replaying games played here against the computer | the diff suite; the original on the capture lane | **ported as far as the captures reach**: the computer's decisions are computed here, not replayed, in every lockstep game on the scoreboard, at four difficulties (`Held-out:` 8 of 9 whole). What remains is the branches no capture entered, which a person's play will enter and the milestone's oracle will score |
| **save and replay** | a game saved as seed plus orders, replayable here and written back into the original's recorded-game container | a saved game replays to the same hash; the original replays one of ours | the diff suite; the original on the capture lane | **step 3 stands** (`Recording:`): every recording on disk round-trips, and the original plays our order-free file for 24,000 of 24,000 frames (4058, run1560) |
| **census** | the territory count tells the truth about the original's 3,611 simulation functions | ported · replaced by design · open, the readers' marks landed row by row (`docs/audit/2026-11-06-territory-*.md`; lore's scoring of the `replaced` groups) | `tools/census.py`'s pins | `Rubric:` 574 open of 3,611, 569 of them carrying a reader's ruling (entry 132); filler for an idle lane |

Earlier passes' paragraphs, 2026-11-22 to 2026-12-06 and 2026-12-10 to 2026-12-11, are in their records under `docs/audit/`
and in entries 152 to 177 and 181 to 183.

**At the pass of 2026-12-07** (entry 178): **checksum** — parity 136 of 136: three row landings closed the sixteenth, 8 of 8 (row 107 on
two rules, row 67 on one; items 5091, 5092, 5098), every game of the sixteen closed batteries whole; the seventeenth was declared and
taken on the sixteenth's recipe, 6 of 8 whole as found from the sixteenth's 3 (item 5094), and the pass took its two open rows: row 29 is
six units' height for three states and row 109 one unit's order (runs 2198, 2199; items 5104, 5105); a battery's rule reads its lobbies
by name (`lobby::rule::NAMES`), after two start dumps shifted every battery's rows at a booking gate; the eighteenth is booked on the Huge
map with eight seats (item 5103), Ramon's word, and the row rule ends with it; **start** — the starts are
counted by size: 90 of 90 lobbies built at the six other sizes, the Standard 14 of 15 whole at state 0 and the other five 63 of 75 (items
5095, 5099, 5100), and the units line at state 0 takes the client's seat (item 5101); **renderer** — nothing drawn and no seat; **the
loop** — every lane gate runs the pins that count the shared corpus (`release_gate.CORPUS_PINS`), held to the tests that list it; the
dumps' split is taken again behind item 5097's one door; the territory's pins are held to the rubric's record; nine booking gates took
ten landings, 295.6 minutes against 416.4 over ten, and a lane waited 122.9 minutes a landing against 115.5.

**At the pass of 2026-12-07, second** (entry 179): **checksum** — parity 144 of 144: four row landings closed the seventeenth, 8 of 8 (row
29 on a nuke's crater, row 109 on a wonder site's rival and a held Supercollider's market clamp; items 5104 to 5108); the eighteenth was
declared and taken on the Huge map with eight seats, 1 of 8 whole as found (item 5103), and the pass took its seven open rows (runs 2221
to 2227): five leaves, each one or two fields, rows 72 and 32 one shape and rows 52 and 92 one byte (items 5109 to 5115); a battery's
rows are a residue at a map size, held by two tests, and the nineteenth is booked on the eighteenth's recipe at its 4 of 8, its shape
Ramon's; **start** — whole: `Start:` 164 of 164 and the six size lines 90 of 90 (items 5101, 5107), no item stands; **renderer** —
nothing drawn and no seat; **the loop** — the watcher's first firing was false, a second `steer` beside the driver off a session file a
`/clear` had left behind, and three things hold it; the seam table names a battery whose walk wrote no file, after the eighteenth's
outran its runner; three booking gates took seven landings, 132.4 minutes; the whole gate's release step read 33.7, 55.3 and 38.6
minutes on three tips, so the eighteenth costs it about five.

**At the pass of 2026-12-08** (entry 180): **checksum** — parity 150 of 152, held out 142 of 144: twenty-one landings took the
eighteenth from 1 to 6 of 8 (rows 32, 72, 52, 12 and 112 whole; rows 92 and 132 open, from 10439 and 3465; items 5109 to 5131), and the
nineteenth, residue 0 on the Huge map with eight seats, was declared and pinned as found, 1 of 8 (item 5126); the pass took its seven
open rows (runs 2276 to 2282): five leaves, two of them launch points, rows 20 and 140 one word of a leader's record, and row 80's named
by the seam walk as well (items 5134 to 5140); rows 160 to 163 of the lobbies stand outside every battery, by the rule's eight; **start**
— whole, no item stands; **renderer** — nothing drawn and no seat; **the loop** — the gate bound the tranche: a lane waited 192.3
minutes a landing on 13.5 of work, 103.6 of them on its own gate, every row lane's gate running every timed test (14,363 s alone over
3,027 tests); a clean merge of a battery's own pin module now lands on its verdict, a lane's guard step runs its cheap pins first, and
a brief carries the tranche's own `For the Loop` lines; `step4.py` seats the TEB from the packet; the readings' ledger reads 2 open;
eighteen booking gates took twenty-one landings, 1,027.0 minutes.

**At the pass of 2026-12-12** (entry 184): **checksum** — parity 189 of 192, held out 181 of 184: the Huge map's six batteries came 1,
1, 4, 4, 6 and 4 of 8 whole as found (the eighteenth to the twenty-third) and the first five are closed, 176 of 176 over twenty-two
batteries; twenty landings closed the twenty-first (rows 45, 65, 85 and 105 in nine) and the twenty-second, declared 6 of 8 (rows 95
and 115 in three), and took the twenty-third, declared 4 of 8, to 5 (row 43; items 5197 to 5220); the pass took rows 123 and 103 (runs
2419, 2420): row 123 is one unit's search that takes a target in theirs alone, row 103 one word of a world block, and row 63 one
group's `form`; the twenty-fourth is booked on the same recipe, residue 13, its shape Ramon's (item 5218); **renderer** — nothing drawn
and no seat, a thirteenth pass; **the loop** — item 5204 took a held-out score from 343.5 to 233.0 and 551.5 to 329.3 user seconds, and
a green booking gate fell from 63.3 minutes to 52.3 with sixteen more Huge games in its set; a row's brief runs the diplomacy walks, an
open battery's line is computed from its rows, and `docs/RECGAME.md` holds a stub pool; sixteen gates took twenty landings,
815.3 minutes against 1,114.9 over nineteen.

**The order of play** (the seventy-sixth pass, entry 116). The milestone
first, one lobby deep, on the driver's own builders; the renderer beside it
on one lane, taking textures and team colours next; then the lobby screen
and the client's input, which the milestone's steps 3 and 4 make
checkable; then breadth — the other lobbies' start blocks, M on more
lobbies, the census filler — as filler for an idle worker. The rules track
is whole and stays whole: its floors run on every gate forever.

**The workers** (entries 116, 126, 128 §4, 129 §1, 134 §2): three gating
seats since 2026-11-14, on a day's budget of about fourteen points: since
2026-11-15, with parity's four lines whole, one lane on render, one on the
client's input, and the driver's builders on the chain's leaders line. At
most one lane holds an item the queue marks whole. No lane gates whole but
a `structure` lane since entry 132 §6: a lane's gate runs its brief's
filters and the booking gate, scoped, runs the corpus. The count is
Ramon's, and a pass moves it only by recommending; he may add a fifth or
sixth mid-tranche on the booking gate's minutes.
