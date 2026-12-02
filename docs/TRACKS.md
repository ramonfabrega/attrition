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

Earlier passes' paragraphs, 2026-11-22 to 2026-11-28, are in their records under `docs/audit/` and in entries 152 to 162.

**At the pass of 2026-11-29** (entry 164): **checksum** — parity 58 of 63, the seventh's row 48 whole in two landings on the new
order (item 4824); the sample parts first on ammo 17281, draws 17342; parity held out 8, 8, 8, 8, 8, 5 and 7 of 8 now; seventeen row
landings bought 3,759 states (rows 93, 53 and 88 to 9578, 6751 and 4953), and the five open games stand 19,380 states short by first
parting; by their lines rows 53 and 93 part on one leaf each and then agree to 10758 and 10819, so the five disagree on 14,239 states
on their worst lines; rows 133, 93 and 53 take three seats (items 4823, 4843, 4842) and the sample waits for the first a row frees
(item 4841); the readings' ledger stands at 19 open; the packets' lines 960 of 1,053; **orders** — whole by its counters; **start** —
the recording's rules section is built from the install whole, 1,024,660 of 1,024,660 bytes, and the window records with no donor
(items 4816 to 4834); **renderer** — the pass drew the binary's still with a selection: the draw a person gets has the debug lines
and the plain HUD's text boxes over the art and no fog, where the rows score a third composition; the client's seat takes the
window's own frame (item 4844).

**At the pass of 2026-11-29, second** (entry 165): **checksum** — parity 60 of 63, the sixth's rows 53 and 133 whole on the seats
entry 164 gave them (items 4848, 4857); the sample parts first on builds 18138, draws 18144; parity held out 8, 8, 8, 8, 8, 7 and 7 of 8
now; twenty row landings bought 10,098 states (rows 93 and 88 to 11501 and 6125), and the three open games stand 9,282 states short, row
93 one byte of one leader record from whole; each takes a seat (items 4861, 4862, 4863); three terms of `TypeData::get_cost` took five
landings and the readings' ledger had held one ratified, so the ledger's open rows are listed by function on a row lane's desk
(`tools/ledger.py`, 18 open), the function is listed whole by the first seat a row frees (item 4865), and the ledger's families take the
seats after it; the packets' lines 968 of 1,053; **orders** — whole by its counters; **renderer** — the window's own frame scored on
run1814b and its five cells take the press (items 4844, 4845), the clock re-pinned to 30 ms for a lobby's fog; the pass drew the
binary's still again: nine plain boxes stand where the photograph has none, and the client's seat takes their predicates from the
original's own option builders (item 4864), then the fog's plane and the clock (item 4866).

**At the pass of 2026-11-30** (entry 166): **checksum** — parity 61 of 63, the sixth's row 93 whole in two landings and the sixth
closed (items 4861, 4869); the sample parts first on units 18784, draws 18783; parity held out 8, 8, 8, 8, 8, 8 and 7 of 8 now; twelve
row landings bought 7,013 states (row 88 to 11992), and the two open games stand 2,270 states short, row 88 nine of them on one byte of
one unit's damage; each keeps its seat (items 4882, 4881); the readings' ledger is empty, eighteen rows built in five landings that moved
no game; the orders' files, played in lockstep by draws, were never scored on the twelve lines, and the ledger's seat scores them (item
4884); the packets' lines, 968 of 1,053, take the seat row 88 frees (item 4885); the eighth battery, eight passes past its trigger, is
booked with its human (item 4886), and a guard holds a battery past its trigger to an item in the queue; **orders** — whole by its
counters, which are draws and dump records: item 4884 reads them on state; **renderer** — the nine boxes off the capital's frame and the
HUD's mask at 367,470 of 370,292 on run1814b (items 4864, 4868), the clock's p99 at 22 ms (item 4866); the pass drew four selections
more than the photograph's: a unit's leaves the art's panel empty and lays the plain HUD's rows over the minimap, and the client's seat
takes a unit's selection, its photograph first (item 4883).

**At the pass of 2026-11-30, second** (entry 167): **checksum** — parity 63 of 63, the seventh's row 88 whole in one landing and the
2017 sample in six (items 4882, 4899), the seventh closed; seven row landings bought the last 2,270 states; the count says every game
that was read is mended and nothing of a game nobody read: the fifth, sixth and seventh batteries each came 1 of 8 whole as found, the
set's games stop at 12,000 and 24,000 frames, and the draws battery's ninth game, read by no pass since it was taken, still parts on
15754; the eighth as found is the next number (item 4886, the chain's seat) and the Mesa game is taken on state (item 4905); the
packets' lines 1,044 of 1,053, sixty-four of the seventy-six turned by walking a packet from its built start (item 4902 holds the
nine left); a row that holds sums opens on the Adler solve; **orders** — the files scored on state, 24 of 27 whole, three on one
leaf, a group's `form` (item 4904); **renderer** — a Citizen's and the Scout's selections read as the game on the binary's still
(items 4887 to 4901: the bar's cells for 67 of 67 land units), a group's still lays the plain HUD over the minimap, and the client's
seat takes it, a unit's photograph first (item 4903).

**At the pass of 2026-12-01** (entry 168): **checksum** — parity 69 of 72: the eighth battery came 3 of 8 whole as found, 42 of 96
lines and 72 % by reach, where the fifth, sixth and seventh each came 1 of 8, and reads 5 of 8 (rows 138 and 38 whole, items 4919, 4921);
seven row landings bought 6,277 states; the Mesa game, 24,000 frames, came whole in two builds and is counted (items 4905 to 4916), and
the draws battery's ninth reads 24000 of 24,000 with it, spent; the packets' lines whole, 1,053 of 1,053 (item 4907); rows 78, 58 and 98
keep the three rules seats, each on a leaf the pass printed (items 4922, 4924, 4925), and the ninth is declared as the eighth behind them
with a measure of which order kinds take effect (item 4923); what the headline is after it is Ramon's, asked with the pass's
recommendation, parity until a battery reads six of eight as found; **orders** — the files whole on state, 27 of 27 (item 4906);
**renderer** — a group's panel, the Camp's boxes off, the spell cell and the figure line (items 4903 to 4913); the pass drew six buildings
more: the Library lays thirty plain boxes across the HUD, and the client's seat takes its page, its photograph first (item 4926); **the
loop** — a booking gate's scope is the commit the last green gate ran on (`--scope last`), after a tranche whose seventeen booking gates
each ran every timed test.

**At the pass of 2026-12-01, second** (entry 169): **checksum** — parity 74 of 80: the eighth's rows 78 and 58 whole (items 4922 to
4944; thirteen row landings, 9,995 states), the ninth declared as the eighth and taken, 2 of 8 whole as found, 50 of 96 lines and 75 %
by reach, and spent at its first leaf (row 126, item 4942), which the fold's guard missed by a test's name; the eighth and the ninth are
one rule taken twice, 5 of 16 whole as found, and by the age a lobby starts in they are two counts, first-age starts 5 of 9 and
later-age starts 0 of 7, pinned (`as_found_reads_by_start_age`); the ninth's rows 66 and 46 and the eighth's row 98 keep the three
rules seats (items 4946, 4948, 4947), rows 106, 26 and 86 part on one state after the human's attack order and stand on one take
(item 4949, run1945), the kinds measure is an item of its own (4950), and the tenth is booked as the ninth at 24,000 frames (item
4951), its shape Ramon's until its declaration; **renderer** — the Library's window and a group's panel read as run1935's and run1936's
photographs (items 4926 to 4943); the pass drew ten stills: a raze button missing beside a building's picture, a plain `BUILD` box on a
mixed group and four plain sale boxes on a Market, the client's seat's (item 4945); **the loop** — `--scope last` scored, 416 minutes
of booking gates against 480 and a lane's wait 67 minutes a landing against 82.

**At the pass of 2026-12-01, third** (entry 170): **checksum** — parity 78 of 80, corrected from the handoff's 79 of 88: the tenth was
added to the headline's set in the commit that declared it, six of its rows untaken and no leaf read off it, and it folds at its first
leaf as every battery has (`a_battery_with_a_row_s_leaf_test_is_spent` holds the list both ways); the ninth reads 7 of 8 whole from 2 as
found (rows 46, 106, 66 and 26: thirteen row landings, 9,217 states, four games; items 4946 to 4967), its row 86 from 3685 on its own
take (item 4969, run1958) and the eighth's row 98 on one world block on 9730 (item 4972); the tenth's row 16 came whole for the ninth's
whole length and parts on 12001, on an order to a Citizen the script had disbanded, and row 36 whole to its end; its six untaken rows
are pinned as found before a leaf is built off it (item 4971 before item 4973); the plain-region reads are a lister (item 4974);
**renderer** — the Library's window, five Citizens and the Market's grid read as run1935's, run1936's and run1947's photographs (items
4945 to 4966); the pass drew ten stills: four plain sale boxes across the bar and one line of the Market's text missing, the client's
seat's (item 4970); **the loop** — the solve is the driver's at the minting, three seconds, where three landings ended at a first act;
the disk is the lanes' build trees, about 14 GB a lane against 59 free at rest, put to Ramon; 369 minutes of booking gates against 416.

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
