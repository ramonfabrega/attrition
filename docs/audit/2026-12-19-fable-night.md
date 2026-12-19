# The night of 2026-12-18 to 19: four rows off the loop, and two rows read at the address

*2026-12-18 from 17:11 −05:00, the `steer` row (84f41756) on Fable 5.2, a
fresh row off the pass of 2026-12-18, second (`6125ab724`,
`gate-pass-1223.log`). No commander was out: Ramon paused the loop for the
night's quota (his word on the row, about 17:05 −05:00). `night-1223/`
below is `~/Library/Caches/attrition/night-1223/`, outside both archives.
The pass before it is `2026-12-18-fable-pass-thirty-fourth.md`.*

## For Ramon

(written at the handover)

## What each row delivered

### `night-look` (52477551, Fable 5.2 by its transcript): the client, looked at

Landed 17:43 −05:00, 33 minutes after its spawn. `worktree-att-night-look`
to `5c5e44731`, one journal file (`docs/journal/2026-12-18-night-look.md`),
merged at `c885faa88`. Its report is `night-1223/night-look.md` and its
pictures `night-1223/look/` (about 130 stills, and pairs with the
original's photograph on the left). It changed no code and no counter.
This row read three of its pictures against its words (`act2/page.png`,
`act1/pairs/1715-scaffold.png`, `act2/g/s-1280x720.png`): each shows what
the report says.

**No order was driven.** The binary draws a still of an idle game only;
the tests' driver draws nothing; a real window needs a hand, and the
survey held the display's one pointer. So everything under a hand (its
§2.8: an order, a placement, the menu, save, diplomacy, the end banner, a
hover, the cursor, the camera, every sound) was seen by no eye again.

**What a person would hit, worst first** (its §3.1, cut to what this row
would put before Ramon; "held by" is the report's reading of the rows):

| # | what | evidence | held by |
|---|---|---|---|
| 1 | The opening page says "ENTER OR CLICK START TO PLAY" and draws no Start: 51 rows, the cursor on row 0, Start below the fold at 1920 × 1080 and at 1280 × 720 | `act2/page.png` | nothing; P6 and P18 pass |
| 2 | A window of any size but 1920 × 1080 draws the buildings at the wrong scale and the name plates and hit bars at their 1920 × 1080 pixels | `act2/g/s-*.png`, three sizes | nothing |
| 3 | The screen never says what is happening: no message log, no tip line; a Farm is razed and the capital lost in silence | run1559b's photograph against ours | nothing |
| 4 | Every construction site is flat red where run1715's photograph shows planks on thin poles and a yellow crane | `act1/pairs/1715-scaffold.png` | its place is counted (`docs/RENDERER.md` §3.5); its colour by nothing |
| 5 | No Armageddon clock, no wonder icons, no garrison cell on a city's panel | run1559b's photograph | nothing |
| 6 | A building dies with no fire, collapse or rubble; a captured city loses its name plate | `act2/d-raid.png`, `act2/s-sheet.png` | nothing |
| 7 | A fight has no flash, dust, floating text or light on the General | run1559b's photograph | read in §3.13 and §3.17, not drawn |
| 8 | The ground under every tree is bare; edges are hard; the lake is a flatter blue | run1814b's and run1564's photographs | the last two are open rows of `docs/RENDERER.md` |

**What the counters say is done that the pictures say is not** (its §3.2):
`Play:` holds P6 and P18 while the page shows no Start; `Hud:`'s panel row
is another capture, and on run1559b's photograph the city's panel has a
garrison cell ours lacks; `Hud:`'s clock row is three other photographs,
and on run1814b's ours reads a second and one of each stockpile ahead;
`Renderer:`'s register is 1920 × 1080's alone.

**The pass's own stills were unreadable against the disk** (its §1.0): the
seven are the lobby's idle game at its opening camera, and no photograph
shares it; the two late ones drew no HUD. `tools/pass_look.sh` is changed
by this row: the late two select the capital, and an eighth still,
`twin-run1814b`, is frame 3294 at run1814b's camera.

**Rows proposed for `docs/PLAY.md`, none added** (a row a game finds is a
person's to add):

- The page's Start is drawn when the page opens, at every window size.
- A window of another size keeps the world, the plates and the bars in
  register (or the window does not resize).
- A site's scaffold is the photograph's: planks on poles, the crane yellow.
- The screen says an attack on the capital and a building lost.
- The Armageddon clock, the wonder icons and a city's garrison cell are
  drawn where a game holds them.

**The instrument it lacked, and this row's recommendation for the fifth
seat**: a flag on the binary that reads a list of events and frames and
writes a still at each (`client --drive FILE`, the tests' driver under the
still's draw). With it a pass or a lane sees every row a hand reaches,
with no grant and no display.

### `night-docs` (5ec9bbc4, Fable 5.2 by its transcript): what every session pays to read

Landed about 17:47 −05:00. `worktree-att-night-docs` to `b191ed012`, eight
commits, merged at `b382c6fed`. Its report is `night-1223/night-docs.md`,
its journal `docs/journal/2026-12-18-night-docs.md`. It ran two Opus 5.5
readers of its own over the cut (277,316 tokens by its count), which found
twenty rules lost, weakened or wrong, all mended before it landed.

| file | bytes before | after |
|---|---|---|
| `docs/LOOP.md` | 68,539 | 48,932 |
| `docs/QUEUE.md` | 41,438 | 18,786 |
| `docs/TRACKS.md` | 26,291 | 11,778 |
| `docs/METHOD.md` | 20,203 | 9,894 |

Measured by `wc -c` on the merged tree; the session figures below are the
row's own, from its report's §8, and were not re-derived here.

| session | bytes read before its first act, before | after |
|---|---|---|
| a commander, before its first brief | 169,372 | 90,700 (54 %) |
| a commander, by its first merge | 169,372 | 101,111 |
| a row's lane | 69,310 | 56,749 |
| a client lane | 42,521 | 40,269 |
| a subagent | 25,984 | 25,984 (`CLAUDE.md` alone) |

**The aim was half, and a commander reads 54 %.** What is left is
`CLAUDE.md` (26 KB), the pass's opener (7 KB) and the scoreboard a guard
parses (6 KB). Nothing was deleted: the sections as they stood are whole
in `docs/audit/2026-11-09-loop-retired-clauses.md`, `2026-12-18-queue-
history.md`, `2026-12-18-tracks-history.md` and `2026-12-18-method-as-it-
stood.md`.

**How this row settled it.** It composed the briefs for items 5381 and
5379 before and after the merge (`night-1223/steer/briefs/`): each differs
in the base's SHA alone. It read the cut `docs/LOOP.md`, `docs/QUEUE.md`,
`docs/METHOD.md` and `docs/TRACKS.md` whole, and the retired file's table
of the queue's forty-one clauses against where each now lives: every
clause the table calls in force is in `docs/LOOP.md` where the table says,
and the five it calls dead name batteries and rows that are closed.
`zsh tools/guard.sh` and `python3 tools/queueledger.py` exit 0 on the
merged tree. The rulings on what it left are entry 199 §2.

**Built on its recommendation**: the queue's sections are bounded in bytes
(`QUEUE_SECTION_BYTES`), since the line pin is what let one line reach
8,791 bytes. **Not built**: the `Recording:` and `Hud:` lines in the
closed form. **Ramon's**: its proposed `CLAUDE.md` diff, 25,984 → 23,761
bytes in six hunks (`night-1223/claude-md-proposed.diff`, not applied),
and "Ratification, and the passes" to a file of its own, which that
file's table would have to name.

### `night-perf` (cbdcf1e7, Fable 5.2 by its report, two Opus 5.5 builders): a replay costs a quarter less

Landed 19:32 −05:00 at `ef5062fea` (30 commits: 16 its own, 11 and 3 of
its builders), merged at `1c24575a2`; a second tip, `6de34cac7`, answered
the reader's notes at 19:54 and is merged at `b6e151e49`. Its report is
`night-1223/night-perf.md`, its story `docs/journal/2026-12-18-night-
perf.md`, the mechanic's section the last of `docs/TEST_PERFORMANCE.md`.

| what | before | after | |
|---|---:|---:|---|
| the reference game (`item5377-row069-24000.rcx`, 24,001 states), instructions | 1,043.3 G | 758.9 G | −27.3 %, 1.37× |
| the same, wall | 68.7 s | 49.6 s | |
| the corpus (159 score tests, six threads), instructions | 51,795 G | 39,750 G | −23.3 %, 1.30× |
| the whole gate's release step beside the survey's Wine games | 35.8 min (`gate-night-1.log`, load 14.8 → 11.8, four rows building) | 25.1 min (`gate-night-2.log`, load 5.3 → 15.3) | |
| the same with no game beside it | 25.9 min (`gate-pass-1223.log`, load 9.2 → 12.8) | not measured | |

The first three rows are the row's own measurements (its report's §6);
the gates' minutes are read off the three logs. **Instructions are the
like-for-like number**: no two gates of the night stood beside the same
load, and 25.1 against 35.8 flatters the branch by the four rows that were
building during the first. Every corpus row of its table reads 159
passed, every game as pinned, and `gate-night-2.log` is whole with
`--require-fixtures` (9 of 9 steps, 283,040 requests, 0 missing).

**Three times is not there, and the row says why.** The profile is flat:
nothing holds a tenth. What is left across the corpus is the units walk
18.5 %, the world line 11 %, the leaders line 7.2 %, the pathfinder's
search 6.6 % (its §6). Another night inside one replay is perhaps another
tenth. Above it the row measured two wishes and killed both (the build
profile; selection by coverage: the mean sim landing re-runs 78 % of the
corpus' CPU). One it left standing: one walk a game for the tests that
replay the same game, about a sixth of the 14,042 s timed. **Ten times is
a ruling, fewer games a gate or fewer gates a landing, and Ramon's.**

**How this row settled it.** The guard on each merged tree (exit 0
twice). One Opus 5.5 reader (by its transcript: 216 records of
`claude-opus-5-5`; 247,054 tokens over both readings), briefed with the
range and told to hunt a behaviour change the corpus could miss, a
differential test that cannot fail, a float and a weakened pin. Its
report is `night-1223/steer/perf-review.md`: **merge as is, no blocker,
six notes**. It read every changed function as equal for every input it
could build, turned the leaders line's old name arms into the new index
arms mechanically and diffed them, and listed each memo the branch adds
with its writers. It ran no test.

- Two reference asserts could not fail (each compared a value with where
  it came from): deleted in the second tip.
- A type table sized to the largest type index: bounded at `u16::MAX`,
  the old walk answering past it. The reader's second reading: the cap
  bounds memory, never behaviour, and its test cannot catch an off-by-one
  under five. Left as a note.
- **No reference check of the sim's runs inside the corpus**: they are
  `cfg(test)` of `crates/sim` and run in its own tests and the soak; the
  corpus holds the branch by the games' twelve sums alone. The branch's
  prose said otherwise and is corrected.
- `World` is `!Sync` since the two height memos (`Cell` tables behind
  `&self`); `Sim` already was, and the compiler holds it.

## Two rows read at the address, and a start read off its own log

The two open rows of the thirty-third, read by this row while the four ran,
and the start item behind them. Nothing was built. Each reading names the
functions, both sides' values on the row's first parting, and what would
kill it.

### Row 22 of the start sweep (item 5378): the harness refuses East Meets West under teams; the size is not the cause

**The draft's own log names where ours' start stops**
(`~/Library/Caches/attrition/gates/item-5362/draft-022.log`):

    the start: the map: the chain refused, Unported("East Meets West's sides in a team game")
    the start: build_cities: no village type or no start cell 0

The refusal is `crates/rondata/src/mapgen/lakes.rs`, the `EastMeetsWest`
arm: any seat on a team returns `Refusal::Unported`, because the game's
`num_sides` under teams was unread when item 3941 ported the style (`docs/
MAPGEN.md` §24: one lobby, two seats, no teams). Every lobby of the sweep
carries teams (`--team 0=0 --team 1=1 --team 2=0 --team 3=1 --team 4=2
--team 5=3 --team 6=2 --team 7=3`), so row 22 is the first East Meets West
lobby with a team, at any size. **The item's title names the Huge size;
the cause is the teams.**

**`num_sides` under teams is already held by this crate.** `Game::
init_teams` (0058ae70) counts the lobby teams 0 to 3 that hold a seat plus
every seat on no team, and `Sim::get_armageddon` (`crates/sim/src/combat/
nuke.rs`) computes it so, held by row 92 of the eighteenth (eight seats on
four teams). `sim::mapgen::map_east_west::east_west_make_continents`
already takes `sides` and `teams` and holds the team arm as §22 read it (a
seat on a team takes the first continent whose centroid's region is that
of `cont[team]`'s); no take has run that arm.

**First act for the lane**: lift the refusal, pass `sides` as that count
(four on the sweep's teams), and score run2543 (the whole take; run2581 is
its ranges from state 0). **Not established**: that `num_sides` is written
before the map is made in the original's start (`init_teams` against the
generation's order was not read), and anything of the team arm's draws.
**What would kill it**: the refusal lifted and state 0 still holding no
unit. **Standing**: the log on disk and a reading; no build.

### Row 129 from 3,744 (item 5381): an armed trainee that finds an enemy's unit on its point attacks it

**The parting is the seam `crates/sim/src/cities/rally.rs` names under the
third re-seat** (`gather_route_last`, the unit arm; the hook is
`found_enemy_armed`, which `seam-table.txt` lists as entered by this row
alone, first on 3,744).

`Unit::come_out` (00617c10), `619c10` to `619d6f`, the export's lines 1072
to 1127: once `ObjectsData::find_unit_with_radius` has answered and the
third re-seat is taken, a trainee whose type's `+0x1e8` is nonzero and
whose found unit's owner (`objects +0x200`, read straight after the find)
`LeaderData::is_enemy` takes `add_attack_order(found, its who, QUEUE_LAST,
m, m)`, itself first and then down its `+0x90` chain, and leaves for
`LAB_00619fe2`. `m` is 1 where the point's action (`local_9f0`) is nonzero
and 0 where it is zero. Nothing after it runs: no fourth re-seat, no move
order. `Unit::add_attack_order` (005e5410) writes its fourth argument to
the record's mandatory byte (`+0x1c`) and reads its fifth for the action
bit (flag 4) and the defensive test.

Both sides on 3,744, who 0's `o` 16 (unit slot 255, type 50, a Citizen):

| | the original | ours |
|---|---|---|
| order type, flags | 10, 0 | 1, 4 |
| order's target | `o` 0x0e of who 3, uid 0x17 (range 387's ten bytes) | the point (46152, 10488) |
| attack record | mandatory 0, defensive 0, def (−1, −1), `new_ord` 1 (range 388's thirteen bytes) | none |
| stands at | (46056, 10440), its own `orders_x`, `orders_y` | (46104, 10536) |

The original's values are the zero-action arm's: mandatory 0 and flag 4
clear. Ours went on to the fourth re-seat and the move order, which is
where its two tiles come from. The other eight ranges of the print (slot
171's and who 3's `o` 10's `up`, the two world cells) are the position's.

Ours' twin is `add_attack_order(f, Obj::Unit(found), QueuePos::Last, m,
m)` over the captain and then its squad, then a return, in the place the
SEAM comment stands. **What would kill it**: the arm built and the row's
first parting not past 3,744, or the original's Citizen holding a move
order on a state after 3,744 (run2590 holds its ranges to 3,994).
**Standing**: a reading and the print; no build, no diff. **Built by item 5381**
(`docs/RECGAME.md` §193): the row whole, 7,332 of 7,332 states on the
twelve checksums.

### Row 29 from 14,237 (item 5382): a group keeps a member whose slot is open, whatever its hits

**The item's question is reversed by the print.** `print_ranges --rec
groups:259` over 14,233 to 14,237 on run2591 (`night-1223/steer/
row029-groups259.txt`): who 4's group 259 (army 2) holds `num` 88 with
member 0x2a at `list[17]` on both sides on 14,234, 14,235 and 14,236. On
14,237 ours holds 87 and the original 88. Nothing put the member into the
original's group; ours took it out.

**The member** is who 4's `o` 42 (type 272), `--rec units:42` over 14,235
to 14,241 (`row029-units42.txt`): all 151 fields of its record agree on
both sides on every one of those states. On 14,237 its `myhits` falls 240
→ 200 on both sides with `damage` 210 unchanged and `damage_frame` unmoved
(13,276): a rescale of its hits, not a blow. Its `flags` read −127 (bit 0
set) and its `group` 259 on both sides throughout, and its attack order on
`7/2030` runs on.

**The functions.** `Group::get_num` (00714700), for a group of four or
more, drops a member whose object's `+8 & 1` is clear, and nothing else.
`Group::normalize` (00711540) tests the same bit first. Neither reads hit
points. Ours' `seat_get_num` and `seat_normalize`
(`crates/sim/src/groups/group/pool.rs`) drop a member on
`!self.units[u].alive()`, which is `health > 0`. This crate already holds
the case the two part on: a rescale under the damage leaves the slot open
(`Unit::open_past_hits`, set in `economy/rares.rs` by item 5319, `docs/
RECGAME.md` §171), and `Unit::open` is the reader the slot's bit wants. So
on 14,237 ours' unit is open at `health` −10, `alive()` answers no, and
the group's count drops it; the original's bit is set and it stays.

**What follows it**: units part on 14,241, where who 4's `o` 122 holds
`collide_o` 42 of who 4 in the original and −1 in ours, and twelve orders
against ours' two.

**Not established**: which of ours' callers dropped it on 14,237 (the
count's arm for four or more is the candidate at `num` 88; `groups/group/
query.rs`'s keep filter and `seat_add`'s `o_down` test read `alive()`
too). No probe ran inside the decision. **First act for the lane**: a
lister of every `alive()` read under `crates/sim/src/groups/` and the
army's group code whose original reads `+8 & 1`, then `open()` at each,
red first on the row. **What would kill it**: `open()` at the count and
the normalize, and the row's first parting not past 14,237.
**Standing**: a reading and two prints; no build, no diff.

## What did not work

- **The first night row spent its context reading.** Row 84f41756 reached
  386 k of context 95 minutes after its start (17:11 to about 18:46
  −05:00, its own `night-1223/steer/STATE.md` and its opener for the next
  row): it read the cut `docs/LOOP.md`, `docs/QUEUE.md`, `docs/METHOD.md`
  and `docs/TRACKS.md` whole and three rows' reports whole, on the main
  thread. It handed over to a second row (6874c2f3, Fable 5.2) at 18:55
  with two rows still out. The second row reads a report's summary and
  hands a diff to an Opus 5.5 reader.
- **The night's stops were set too late and moved.** The pass's briefs
  stopped each row at 05:30 −05:00, half an hour before the reset. A whole
  gate beside the survey's takes is 47 minutes of wall
  (`gate-night-1.log`), and a code branch wants a reader, perhaps a mend
  and a second gate. At 18:50 the first row told `night-perf` to land by
  03:30 and `night-survey` its branch and document by 04:00.
- **`night-look` drove no order.** Its list is of what an idle game's
  still shows; nothing under a hand was seen (its section above). The
  instrument it lacked is named there and is Ramon's to seat.
- **The whole gate's clock went red beside load.** `gate-night-1.log`:
  the clock's test red while three Wine games ran, green alone; release
  35.8 minutes against 25.9 on `gate-pass-1223.log` with no game beside
  it. A gate's minutes read beside a capture lane are not the suite's.
