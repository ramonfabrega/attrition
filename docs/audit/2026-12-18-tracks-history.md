# The tracks' history, moved out on 2026-12-18

Moved whole from `docs/TRACKS.md` by the night row `night-docs` (Fable 5.2,
2026-12-18, off `6125ab724`; `docs/journal/2026-12-18-night-docs.md`). A
fresh session reads `docs/TRACKS.md` second, to know which track its item
serves, and three parts of it were history that session paid for: the
table's state column, dated 2026-11-14 and five weeks stale; the paragraph
of each pass since 2026-12-17's second, which each pass's own record holds;
and two paragraphs of counts that a constant holds. Nothing here is live
state. The text is byte for byte as it stood.

## The tracks' table, as it stood on 2026-12-18 (its state column dated 2026-11-14)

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
| **play** | a person plays a whole game in the window and nothing in it stops them | `Play:`, the rows of `docs/PLAY.md` a test holds, each seen red on the fault its row names | the client's tests | **open** since the pass of 2026-12-16 (entry 189 §4): 1 of 26; the rows a game finds are a person's to add |
| **census** | the territory count tells the truth about the original's 3,611 simulation functions | ported · replaced by design · open, the readers' marks landed row by row (`docs/audit/2026-11-06-territory-*.md`; lore's scoring of the `replaced` groups) | `tools/census.py`'s pins | `Rubric:` 574 open of 3,611, 569 of them carrying a reader's ruling (entry 132); filler for an idle lane |

## The passes' paragraphs, 2026-12-17's second to 2026-12-18's first

**At the pass of 2026-12-17, second** (entry 191): **checksum** — parity 246 of 248, held out 238 of 240: seven landings closed
the twenty-ninth 8 of 8 (row 101 a building's under-attack marks, row 21 the warship arm's sea average) and took the thirtieth,
spent and in the count, to 6 of 8 (row 131 a Persian loser's plunder; items 5294 to 5302); row 31 moved 5,785 → 10,947, the last
2,107 states on the merged tree and in no lane; the pass took its ranges (run2508): one group record, a member the original holds
and ours does not; row 111 is a blow a tick sooner in theirs; the thirty-first waits on the first row to land; **play** — 19 of
26: P23 held on 1,813 of 1,813 keyed buttons' help, 21 of the original's 416 keys answered; Home on an empty selection becomes
the original's nothing in the landing that answers the original's key to the city; saving and diplomacy in the window have no
seat; **renderer** — no seat; **the loop** — a run the queue names is a filed run (three passes had filed none of nine takes);
Neon's lab settled to `afdabad73`, its tier-1 table still in no file; a lane waited 26.3 of 37.3 minutes a landing against 73.8
of 86.9, and a booking gate beside four building lanes lost 819 s of admission against 1,440 to 2,894.

**At the pass of 2026-12-17, third** (entry 192): **checksum** — parity 247 of 248, held out 239 of 240: seven landings closed
row 31 (a building group's member is its number, so a Farm that takes a closed city's number stays in the group), moved row 111
3,415 → 4,554 (Spain halves the Sniper's hold) and declared the thirty-first, 5 of 8 whole as found, its eight takes two side by
side in 33 minutes (items 5300 to 5310); the pass took the four open rows' ranges (runs 2517 to 2520) and read the leaves against
each other, four seats: row 57 one unit's speed on one state, row 157 a Fishermen the original makes and ours does not, row 37
one computer's march, row 111 an Assault Infantry the original holds; the thirty-second waits until two rows or fewer stand
open; **play** — 19 of 26: 53 of the original's 416 keys answered and the cursor's first two words (the ground, one's own unit,
an enemy, a tree, a mountain); **saving from the menu takes the client's second seat, Ramon's word**, a save being the recording
so far, and diplomacy waits on it; **renderer** — no seat; seven stills, each the pass before's to the byte; **the loop** — the
client's document has a stub pool after two conflicts in four landings; a take's section is one call of a tool, after a lane's
shell loop read as blocked to a person; Neon is restarted for about two runs, sound first; a lane waited 31.7 of 43.7 minutes a
landing and no booking gate went red.

**At the pass of 2026-12-17, fourth** (entry 193): **checksum** — parity 247 of 248, held out 239 of 240, unmoved: seven landings
moved row 57 9,310 → 11,912 in two (a bribe's swap copies the figure's place; an open slot asks no army) and built row 157's open
slot past its hits with no count; four rows stand open, each leaf as its item reads, no take owed, and the print now names a
record one side alone holds by its uid (row 111's unit is alive in the original at 59 of 180); **play** — 23 of 28: saving from
the menu held, Neon's three sound rows merged on a reader, that reader's two misreadings of the original added as rows and given
to Neon by Ramon's word; the keys' M ruled 403, thirteen entries no input reaches; diplomacy takes the client's second seat ahead
of the keys; **renderer** — no seat; seven stills, each the pass before's to the byte; **the loop** — a tranche stops at the
backstop of twenty again, the seventh landing having been one opener's arithmetic copied by four; a settlement runs the guards on
the merged tree before its reader, after a side lane's last commit turned one red; Neon's second run changes nothing a gate
proves; a lane waited 34.5 of 44.1 minutes a landing, 21.7 in its own gate, and no booking gate went red.

**At the pass of 2026-12-17, fifth** (entry 195): **checksum** — parity 254 of 256, held out 246 of 248: twenty landings closed
rows 157 and 37 of the thirty-first (the open boat past its hits walked, fished, seen and counted as the original's is; a march
reads the type's `is_city`), took row 57 11,912 → 20,382 and row 111 4,554 → 16,311, and every game the headline counts ends on its
tick, `GAME_END` 126 of 126; the pass took both rows' ranges (runs 2525 and 2526): row 57 parts on one unit's path and stands one
line from whole, row 111 on fourteen units holding an order the original's do not; the thirty-second is seated; **play** — 26 of
28: the cursor's reach and oil and diplomacy played back by the original held in the tranche, a fight heard only where seen and
near the camera merged from Neon on a reader; Astra's gestures and scroll merged, the first of the client held to decisions run in
the installed image, the edge band the original's 2 px in a window the pointer leaves, and its fidelity inventory re-taken at the
merge, 4 verified of 37; **renderer** — no seat; seven stills, each the pass before's to the byte; **the loop** — the pass stopped
at Fable's 99 % nine minutes in with its acts, takes and readers running, and a cleared row resumed it from a note after the
window's reset; the seat guard counts the two parity seats; a lane waited 42.9 of 53.0 minutes a landing, 24.6 in its own gate,
with the lanes', Neon's and Astra's gates on one lock, and the disk read under its floor three times.

**At the pass of 2026-12-18** (entry 197): **checksum** — parity 256 of 256, held out 248 of 248: twenty landings closed the
thirtieth and the thirty-first (row 57 a push's group planning in army mode, row 111 a blow that spills onto a city's
repairers before the capture) and took the thirty-second, the eight settings a lister found least covered, 5 of 8 whole as
found, the same rate as the row rule's last sixteen; two of its three partings are on state 0, on a map and a reveal setting
no game had held; the pass took each open row's ranges (runs 2535 to 2537): row 114 is one unit's target, the nearer of two in
the original, row 160 a bit ours sets in one leader and twelve bytes of the map's seen marks, row 19 six of eight seats
starting somewhere else on Warring States at the Huge size; the thirty-third opens on a start sweep, every undeclared lobby
taken to state 254, before residue 9; **play** — 27 of 28: P28 held, the keys 185 of 403, F16 verified against Wine's rule run
under unicorn; three landings on the click's and the box's scorers moved no state, and the second seat takes a pick fault seen
at the opening, then another slot's objects in a selection; the keys' next is the 114 entries with no option, the largest
group and unread; **renderer** — no seat; **the loop** — five seats landed twenty in 6 h 10, the four that hold a score
fifteen, 2.4 an hour against 3.3 on four seats; a lane waited 52.8 of 64.9 minutes a landing, 38.8 in its own gate, and the
gate lane's own whole gates were a term of it; a row lane's gate now runs `game_end::` and `coverage::` only where its diff
can move them, the gate lane is scoped, a booking gate gets no priority because it blocks no refill, and the slots stay
Ramon's; a battery's declaration lands with its mint after a mint turned the trunk red.

## "What stands closed, as the code pins it", as it stood on 2026-12-18

Moved whole from the queue's handoff by the pass of 2026-12-13 (`docs/DECISIONS.md` entry 186 §6): chapters no
landing has moved since 2026-11-20, each count a constant in the code and read against its pin at a pass
(DECISIONS 133 §6). A landing that moves one changes it here; the handoff carries where the work stands.

**The milestone is closed, one lobby all the way through** (`docs/TRACKS.md`; DECISIONS 143 §1). **Step 4 is closed, 24,000 of 24,000 frames: the original plays a file carrying a person's orders, minted here, in lockstep with our walk** (4059, run1561; RECGAME.md §9), **and one minted by clicks at the client's opening camera** (4149, run1563; CLIENT_INPUT.md §5): `INPUT_CLICKED` 3 of 3 (main view, 4194), `INPUT_RIGHT_PRESSED` 5 of 5 (4179), `INPUT_BOXED` 6 of 6 (4180), `INPUT_ATTACKED` 10 of 10 (4195, run1571), `INPUT_FOLLOWED` 12 of 12 (4202, run1573), `INPUT_GATHERED` 14 of 14 (4249, run1598: 7,000 of 7,000 frames, 300 records whole), `INPUT_CHATTED` 15 of 15 (4250, run1599), `INPUT_PAUSED` 18 of 18 (4252, run1601), `INPUT_MARKETED` 20 of 20 and `INPUT_TRADED` 46 of 46 (4259, run1604), `INPUT_CITY_GATHERED` 21 of 21 (4261, run1605), `INPUT_UNQUEUED` 22 of 22 (4265, run1606), the repeated group (4267, run1607), `INPUT_RENAMED` 23 of 23 (4268, run1609), a hot key (4270, run1610), `INPUT_GARRISONED` 25 of 25 (4273, run1613), `INPUT_BUILDMASKED` 27 of 27 (4276, run1614), come_out (4280, run1616), `INPUT_STANCED` 29 of 29 (4282, run1617), `INPUT_TOGGLED` 30 of 30 (the console's `ai off`, 4283, run1618), `INPUT_DISBANDED` 31 of 31 (the DISBAND button, 4287, run1623), `INPUT_AUTO_EXPLORED` 32 of 32 (the AUTO EXPLORE button, 4288; played in lockstep, 4291, run1627), `INPUT_LEADER_OPTIONS` 50 of 50 and `INPUT_KINDS` 26 of 26 (the frame-0 order from the client's own prefs, the fresh profile the original's default; 4289), `INPUT_WHOLE` 50 of 50 (orders shown 363 → 2,429, missed 990 → 0 of 2,429: 4289, the panel's whole roster, 4290, `INPUT_ROSTER_QUEUES` 257 of 257, the shift's queue, 4293, the right drag's facing, 4295, the attack-move, 4297, the object's gather point, 4301, the turn's one package, 4302, the spy arms, 4303, the drag's press point, 4304, and the form orders by hand, 4318), `INPUT_PLAYED` 24,000 of 24,000. **Step 3 stands** (4058, run1560; RECGAME.md §8): our order-free file played for 24,000 of 24,000, every recording on disk round-trips (parked 4058a, 4058b). **Step 5's lines are whole, 9 of 12, the other three empty on frame 91 (4060 to 4392; CHECKSUM.md; DECISIONS 119, 120; ratified, 143 §1):** the minted file's playback prints the windowed record (run 1562: a packet and an `@dumpall` on frame 91) and the original's fifteen walks on that packet reproduce it line for line; **our walk's items, cities, goods, builds, guys, units and groups lines are the original's there — 72,387 bytes, groups 556 of 556 ranges, Adler 3941922214 with nothing substituted.** Walls, ammo and deaths are empty there and not counted. **The leaders line joined them** (4392, run1683): `LEADERS_HELD_OUT` 1 → 0, `tribute_demanded` released; the demand's game (Great Lakes 12345 d2, style 0, minted by 4387 after the war's seed was mended to the lobby's) agrees on all twelve lines for 6,401 of 6,401 states and parts on 6081 with the leaf held. **The world line is whole** (4131 to 4150; CHECKSUM §21): 7,994 of 7,994 ranges, 294,769 bytes, Adler the printed 3643872705, and on frame 92 the printed 2695435849 too. **Nine of twelve lines are the original's on frame 91; walls, ammo and deaths are empty there.** **Steps P and S** (4188, 4205; CHECKSUM §23): 107 of 119 packets on their own frame, 87 walked from the built start, 892 of 1,053 lines agree (4396 to 4412, +82; 4415, 4420 and 4428, guys' `cur_time`, `turret_inc` and `z`, +26; 4422 and 4425, groups' `form` and `off_x`, +55; 4455+, +75); none seated.

**The renderer: K 59 of M 60**: frames 35 of 35, pieces 1,465 of 1,478; the map's trees stand where the original's do, lit and tinted, 56 of 56 on the still. **The pass looked** (DECISIONS 129, 133 §5): the land agrees in colour on all three photographs (item 4212); **the lake is lit and blended in HDR and carries the floor's mottle** (item 4232: texture `OCEAN` 21 → 232 of 437), and the surf drawn from the client's own shore (item 4239: sandy 573 → 653 of 772), without the photograph's fine streaks; the fire's particles are drawn (item 4233: plume 336 → 9,138 of 19,378 on run1559b, 316 → 9,232 of 18,871 on run1570) and lit in HDR (item 4237: 9,728 and 9,403; dense 487 and 770 of 2,415 and 2,470) and emitted off the node with the original's seed (item 4240: 11,251 and 11,547; dense 876 and 942); the fire tone-mapped after the white with the original's bloom (item 4241: the flame row 163 → 206 of 699 on run1559b, 245 → 346 of 627 on run1570). **The rows, as the code pins them today** (each a constant under `crates/client/src` or `crates/render/src`; a count here is checked against its pin at a pass, DECISIONS 133 §6): on run1559b's frame 3279 `_TRACED` 33 of 33, `_COLOUR` 21, `_DEVICE_STATE` 33; on the still `_TRACED_STILL` 32 of 33, `_COLOUR_STILL` 19, `_LUMA` 19 (a named fall from 20, 4286), `_BUILDINGS_WARMTH` 2 of 2, `_GROUND_STILL` 1,105 of 1,109, the still's ground luma 1,109 of 1,109 (from 1,031, items 4269, 4272, 4275, 4279, 4284 and 4292: the plain ground takes the land's light); `_SHADOW` hue 77 (a named fall from 82, 4292) and luma 87 of 104; `_RING` hue 22 of 24 (4781) and `RUN1570_RING` 23; `_PLAZA` 18 of 18 and `RUN1570_PLAZA` 19 of 19. On run1564: `RUN1564_3279_GROUND` 1,015 of 1,920 (named falls from 1,233, 4223, 4348), `RUN1564_3279_GROUND_STILL` 1,855 of 1,921 (plain 679 of 679, rock 32 of 32, sandy 717 of 772 (4338), ocean 422 of 437; the surf drawn, item 4239), `RUN1564_3279_TEXTURE_STILL` ocean 252 of 438 (4379), rock 32 of 32, `RUN1564_3294_COAST_PATCH` 439 of 439, `GRASS_HUE` 959, 676, 1,041 of 986, 679, 1,073 (named falls from 678 and 1,042, 4292). The opening camera finds slot 0's capital, 95 → 161 of 161 (4437). **Borders, by value on our strip's footprint** (4385): `RUN1665_3279_BORDER` 1,425 of 1,466 (bare 456; by colour 138 of 262), `_ERROR` 10.7; `RUN1564_3279_BORDER` 502 of 1,466; the HUD's mask takes 0. **The cracked ground:** `RUN1564_3279_ROUGH` 2,287 of 2,387 (4309, 4319; parked 4319a). **What the pass saw that no row counts** (the record, "What the pass looked at"): on run1559b the city's buildings read grey where the photograph's are lit sandstone (closed: items 4245, 4286, the sprites tinted at load, `RUN1559B_3279_BUILDINGS_WARMTH` 0 → 2 of 2), the mountain's pallor is closed (items 4272 to 4284: under a mountain 70 → 106 of 106), and the ground past the map's edge is black where theirs is dark terrain (item 4247: `RUN1559B_3279_PAST_THE_EDGE` 0 → 162 of 162 blocks (4311); 4281: the packet holds both skirts whole and nothing reads them, the photograph's surface is the ground's mottle at about 36 % to the screen's corner; parked 4281a, a card probe keeping every draw's stream after 3279); on run1564 the whitecaps are faint where theirs are bright white, the fish are white over the water where theirs are dark under it, and the west rim's breakers are heavier (the pass of 2026-11-17, DECISIONS 139 §1; item 4335).

## The paragraph of the pass of 2026-12-18, second, as it stood (moved by the pass of 2026-12-21)

**At the pass of 2026-12-18, second** (entry 198): **checksum** — parity 264 of 264, held out 256 of 256: twenty landings
closed the thirty-second (row 160 a revealed map that runs no resync, row 114 a raider's weight read off the unit's own
mask, row 19 the seats' empire slots by active rank and a setup flag on the land regions alone), swept the 41 lobbies no
battery held at the Huge size, 40 whole to state 254, and declared the thirty-third; the pass took its eight games, 6 of 8
whole as found, and each open row's ranges (runs 2582 to 2591): row 129 is one unit's order on 3,744, row 29 one group
that holds a member more in the original on 14,237; the thirty-fourth is the lister's eight behind a sweep of setting
values; **play** — 27 of 28: the keys 269 of 403, the cell now held to its pin, and 43 entries no game of v1 reaches
leave the count once a test holds them; F10 Provisional on the original's handler run on a packet, 8 rows divergent; the
second seat takes F15; **renderer** — no seat; seven stills, each the pass before's to the byte; **the loop** — a lane
waited 40.9 minutes a landing against 52.8 with the gate lane's levers built, the four score seats landed 2.7 an hour
against 2.4, and four of ten booking gates went red; a lane's gate now keeps `coverage::` and the harness lobby's start
by its diff; a declared battery a drain finds owed is taken and pinned by the pass, after the drain ran twice on eight
runs reserved and not taken; the fifth seat stands empty with no item.

## The paragraphs of the night of 2026-12-18 to 19 and the passes of 2026-12-19 and 2026-12-20, as they stood (moved by the pass of 2026-12-22, second)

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
