# The start of a game

How frame zero is built from a lobby's choices, with no dump of the
original: the start track's specification (`docs/TRACKS.md`, the start
row; `docs/DECISIONS.md` entry 115 §3). The walk was first read for the
harness in `docs/ORDERS.md` §9.1–9.4, which stays the reading of record
for each function's body; this document is the walk as a build order —
what runs, in what order, what each step draws, which of them this crate
carries, and what the comparison against the installed start says.

The oracle is the start block the original dumps at `GameLog::begin_game`
(`[Start Game]`, frame 0, after `Setup::build_game` and before any
`do_frame`; ORDERS §9.1). `rondata::diff::setup::build_sim` installs that
block into a `Sim` today; the start track replaces the installer with a
builder, lobby by lobby, and `rondata::diff::start` compares the two.

## 1. The draws are the spine

The setup path's checksum trace (`docs/ORACLE.md`, "The setup path's
checksum trace is the RNG state", run11) is the walk's own ledger: every
`say_checksum` on the path prints `game_random`'s word, so the number of
draws each step spends is counted, not inferred. On the harness lobby
(seed 12345, Great Lakes, Small, two players, Standard resources):

| step | draws | where |
|---|---|---|
| `init_rules_and_teams` — the AI's random nation | 1 | `rand % 24` (`init_tribes`) |
| `Setup::build_game` re-seeds from `info.seed`; `world->seed` | 1 | `rand % 0xffff + 1` |
| `Map::make` | 3, 5568, 1016, 3, 1824, 231, 2920 | the map maker (`docs/MAPGEN.md` §2) |
| `make_rivers`; `Terrain::init` | 173; 0 | |
| the start permutation | 8 | `rand & 7`, re-drawn until fresh |
| `Leader::init`, the AI; the human | 20; 0 | `random_personality` |
| the two `build_empire`s | 1293 | the placer, `place_unit`, the pasture |
| `Herd::create_units` | 44 | |
| the rest of `Game::init` | 0 | |

A builder that reproduces the walk lands on the trace's last word
(`0x3bd39ae9` here) and hands it to frame 0; one that spends a different
count anywhere parts on every draw after. The re-seed matters: the nation
roll and `init_starting_resources` (inside `init_rules_and_teams`) and
everything from the map on are **two walks of the same seed**, not one
stream (ORDERS §9.2, S1).

## 2. The walk, step by step

Each step names what it writes, how the claim was established, and whether
`rondata::diff::start::from_lobby` carries it (**built**) or stops before
it (**not built**).

1. **The extent — `Game::init@0058c480`.** `World::init@006b76f0(n, n)`,
   `n` the `rules.xml` `mapsizes` row `MAP_SIZE` indexes (the record's
   `DATA`, read at `+0x3c` of a 0x58-byte record); on map style 16 `n × 11
   / 10`, rounded up to even and capped at 100; halved (rounded up to even)
   when the game's `semaphore[1] & 2` is set, which is not a lobby field.
   *Read* (the decompile, lines 386–399), *diff-backed* on one lobby (60 on
   Small); the style-16 and half-size arms are read only. **Built**
   (`world_extent`), the half-size arm not.
2. **`Game::init_rules_and_teams@00589bb0`** — in order: the starting age
   (`starting_technology == 9` is random), `Map::set_map@006a1340` (a
   random style draws, `docs/MAPGEN.md` §38; a fixed
   style draws nothing), `Game::init_starting_resources@0058a500` (ORDERS
   §9.4: a draw per good only when the lobby row has a spread),
   `Leaders::init`, the team assignment (`Game::init_teams@0058ae70`), the
   handicaps, and the nations (`rand % 24` for a random one). **Built**:
   the lobby, the nations off the `PLAYER` rows, the human bit (`flags &
   4`), the opening techs and the goods (`Sim::new`'s `starting_goods`). The
   nation draw is not walked: `build_game` re-seeds right after, so nothing
   at frame 0 observes it. The age's and the resources' draws are §8, the
   style's `docs/MAPGEN.md` §38, the team assignment §10. (The war matrix is not this step's: it is
   `Leader::init`'s, step 6.)
3. **`Setup::build_game@005ac190`'s head**: re-seed from `info.seed`,
   `frame = tick = 0`, the market tables, `Objects::clear@0065d740` (per
   player `unit_mark = 0`, `build_mark = 2000`, `wall_mark = 3000`), and
   `world->seed = rand % 0xffff + 1`. **Built**; *diff-backed* (`WORLD
   seed` 7236 on both sides).
4. **The map — `Map::make@0068bc90`, `Terrain::init@00850f70`,
   `mark_forest`.** The start cells are the map maker's (`world->start_x/
   start_y`). Every phase of fifteen styles is ported and checked at its
   own checkpoint (`docs/MAPGEN.md` §15, the `Mapgen:` line), each driven
   from the trace's 7805 word and the start dump's `World.seed`.
   **Built for Great Lakes** (item 4047, `rondata::mapgen::lakes`): the
   chain on one stream from `setup.cpp` 716, `load_map_data`'s two
   tileset draws and `base_edge` walked forward (`tileset_draw`), then
   `Terrain::mark_forest` (`MapGrid::mark_forest`: a forest tile of a
   FOREST cell gives 0x8 to twelve tiles up-left of it, the offsets read
   off the PE). `world_from_grid` stands the `Sim` on the grid as
   `world_from` stands it on a dump. *Diff-backed* on the harness lobby:
   seed and parts 2, 5, 6 and 10–13 at all 19 checkpoints 7805 → 884
   (part 5 at 7805 excepted: `World::init`'s cells, which
   `make_continents` overwrites). **Built for East Indies and Great
   Sahara** (item 4186), **and for Southwest Mesa and the eleven styles
   `mapgen`'s chain walk carries** (item 4196: Old World, Amazon Basin,
   Himalayas, African Watering Hole, Mediterranean, Australian Outback,
   New World, Colonial Powers, East Meets West, Sea Power, Nile Delta).
   Past Great Lakes' and East Indies' order, every style takes the
   chain walk's tail: `Terrain::init` without heights when no cell
   opens the half-land gate, Great Lakes' half-land path when one does,
   the rivers, the heights on the grid the rivers left, the troughs with
   `move_goody`'s good arm, `adjust_for_mountains` and `Cliffs::init`.
   Its mining lists are laid on a Mesa map (`Sim::place_cliffs`), and
   are inert elsewhere. `Map::make` also copies the style's six
   territory limits into `world+0x38..+0x4c`. Each
   `PLAYER_/COLONIZED_TERRITORY_{BASE,CIVIC,CITY}_HARD_LIMIT` the file
   names is written by `Map::init_map_data@0069f250` over the rules'
   `TERRITORY_LIMIT_*` (`rondata::mapgen::territory_limits`; Nile
   Delta and Sea Power 48/8/8, New World 44/4/4 and 32/4/4). East Meets
   West takes a team game's sides (§2.1), and Colonial Powers refuses
   team style 7 (read, not built). Warring States and British Isles are composed by
   their own mask ports (item 4211, `docs/MAPGEN.md` §37) on the same
   shared tail; Warring States' mask writes `randomize_starts` 0 too, so
   step 5 draws nothing there. Both refuse a lobby past the map size's
   allowance, and Warring States a seat no walk end seats.
5. **The start permutation**: `Game::start_list[k]`, a random permutation
   when the map randomises starts (`rand & 7`, 8 draws here), else
   identity; teammates placed consecutively in a team game unless `world
   +0x30 == 0x16` (ORDERS §9.2, S5). The installer recovers the visiting
   order from the trace (`leader_visit_order`). Both keep it in the lobby,
   for the assassin's rule (`docs/RECGAME.md` §243.1). `randomize_starts` is
   `Map::Map@006a06e0`'s 1. Only East Meets West's
   `make_continents@00696640` writes it again, to 0, at its head
   (`Map+0x2ec`, the type record; item 4196). There the permutation is
   the identity and draws nothing. *Diff-backed* on run1524's lobby: with
   the randomised permutation its seats swap, `BUILD 0/2000 pos` ours
   28512 30816 against theirs 11616 12384. **Built** (`start_permutation`,
   item 4047), randomised; *diff-backed*: the eight draws from 894's word are
   4, 7, 6, 1, 0, 3, 2, 5, each fresh first time, landing on 955's
   `0x9991b076`. ~~Teammates: not built (no team game on disk).~~
   **Teammates built** (item 4336, `empire_order`): `build_game`'s empire
   loop builds each seat in the permutation's order and, unless the
   map's type (`World+0x30`) is 0x16, every unbuilt seat `is_team` names
   at once after it, in the same order; the slot `build_empire` takes is
   a counter of empires built where `randomize_starts` is set, and else
   the seat's rank among the active seats (`empire_slot`, item 5360,
   `docs/RECGAME.md` §187).
   *Diff-backed* on the 2017 sample (run1650, `docs/RECGAME.md` §7): the
   person alone on team 0 at who 3, four computers on team 1; without
   the pull seats 2, 3 and 4 sit a cell round (`BUILD 2/2000 pos` ours
   10848 10080 theirs 5472 30816, 17,163 of 18,315), with it 18,315 of
   18,315.
6. **`Leader::init@006e3930(who, tribe, who)`** for every active player:
   the leader's records, and for a computer leader the personality roll
   (`Personality::roll`, 20 draws here) and the script choice. The roll is
   ported and reproduces the trace's far word from its near one (ORACLE);
   what it needs is the stream's word at its bracket, which steps 4–5
   produce. **Built** (item 4047): `init_leader_ai` for each computer
   seat in the permutation's order, after `load_scripts`; *diff-backed*:
   seat 1 lands on 13457's `0xf2299eda` and its `PERSONALITY` agrees.
   **The diplomacy row** is the same call's, and draws nothing: for each
   other leader `u`, `diplos[u]` (`LeaderData +0x74`, written as
   `puVar23[-0x18]` off a cursor at `good_deeds`, `+0xd4`, lines 199–227 of
   the decompile) is left alone in a conquest game (`semaphore[2] & 2`);
   else 2 when `LeaderData::is_team@006ebd30(u, 0)` holds at frame 0 (the
   same `PLAYER` `team` in `0..4`, refused under team style 7 to a seat on
   team 8); else 1 when `RUSH_RULES` is above the leader's `starting_age`;
   else 0, war, when `Game::teams_locked@00594880` (team style not 0, 8 or
   11), and 1 otherwise. Then `semaphore[1] & 2` forces 0 off the
   diagonal, which no lobby field sets. **Built** (`Sim::init_diplos`,
   item 4046); the `semaphore[1]` arm not. **Item 4388 moved it into
   this step's loop over `start_list`**, before each computer's AI tail,
   because the same loop's `ally_mask` (`+0x6929`) takes a slot only
   when `LeaderData::is_ally` holds, and that reads both leaders' rows:
   a teammate initialised later is left out (the 2017 sample: 2, 3, 7
   and 0x17 on leaders 1, 0, 2 and 4). `random_personality`'s rival
   pass reads `is_ally` too. An unseated slot is `get_player`'s record 0,
   and its row (`diplos`, `treaties`, `aggression`) is kept. *Diff-backed*
   (`SAMPLE_RANGES`, `docs/RECGAME.md` §7).
7. **`Setup::build_empire@005abb80(who, slot)`** for each player in start
   order: `Setup::build_cities@005ab910` (the village at the start cell,
   `Build::init` + `Build::activate(0, 0, 0)`, finished and active; then
   `Setup::small_city_buildings@005aae10` or the large list, then
   `Setup::build_civ_specific@005ab760`); every pre-placed building through
   `Leader::produce_building@006e1400`'s frame-0 arm (the spiral, a
   `rand % 500` per candidate, the woodcutter's forest cube, the 2 × 2
   jitter; `Objects::init_build` + `Build::activate(0, 1, 0)`); then
   `Setup::build_units@005aafc0` — `Setup::get_starting_citizens@005aaf50`'s
   `(n, ordered)`, the scout through `Setup::place_unit@005abca0` (up to 60
   tries, `rand % circle_radius[r]` each), and the citizens at their
   buildings with a `GATHER` each (ORDERS §9.3). The ids are
   `Objects::find_free@0065ad60`'s: scout `0`, citizens `1..`, city
   `2000`, buildings `2001..` in production order. The installer carries
   the citizens' assignment rule (`start_of_game`) and takes every position
   from the dump. **Built through the pre-placed buildings** (item 4047):
   the k-th empire built takes start cell k; `build_cities`' village
   (`snap_center` of the cell's corner, `init_build`, `activate(b, false,
   false)`) and its `compute_all_territory` (`sync_territory`,
   `settle_borders`; the walk's fixes leave the oil to the call, after
   the city's `update_seen(0)`, item 4397); `pre_placed_buildings` — the Small Town list and
   `build_civ_specific` through `produce_building`'s frame-0 arm (a forward
   on the setup door). The draws, against run100's draw-site trace of the
   same lobby: the village none; the camp's `Objects::init_build` 244
   (`Build::find_gather_tiles`); each farm its candidates
   (`produce_building+0xc99`), jitter (`+0x1805`) and `Farms::add`; the
   library its jitter and `find_road`'s 189 for the city's roads. The
   computer's six sites and the stream after each are the original's.
   **`build_units` built** (item 4063, `diff::start::build_units`), inside
   each empire after its buildings: `(n, ordered)` and the lobby's and the
   Lakota's adjustments; the scout (`SCOUT` through the graft and
   `current_upgrade`, `leader_unit_type`) through `Sim::place_unit` — the
   anchor the city's own point, sixty tries of `rand % circle_radius[2]`,
   the cell test (`place_unit_admits`: the anchor's region, `flags` 0x30,
   0x100 and 0x8000 clear, `land` not 1 or 2, no object on the cell, the
   centre tile's mask without bit 14 or low bits 3), `init_unit` at the
   cell centre and no `come_out`; then each citizen at its building by
   §9.3's four steps, born on the building's point, stepped off by
   `Sim::come_out_own_point` (`Unit::come_out(u, 0)`'s no-host arm: the
   sweep round its own point from `block_radius` out
   `UNIT_DISEMBARK_DISTANCE`, `FILTER_NOT_ME`, then collision-off), and
   given its `GATHER`. The draws, against run100: the computer's scout 2
   tries, the human's 3, then `Guy::init_real` 7 an empire — every word
   the trace's, through seat 0's last unit (1148's `0x1675cd7d`).
   **The nation arms built** (item 4186; the constants `rules.xml`
   ships, now in `Tuning` and its drift check): past a Nomad start the
   Spaniards' `SPANISH_EXTRA_SCOUT` (1) more scouts, and one more under
   `reveal_map > 1`, and the Dutch two `MERCHANTDUTCH` (`TypeIndex` 62),
   each through `place_unit` from the city's cell after the first scout;
   the Koreans' `KOREAN_CITIZENS[0]` (1) more citizens; the Americans'
   farms, `AMERICANS_STARTING_FARMS` (3) of them in
   `small_city_buildings` whatever bonus 0x13 says, and `n − 3 + farms`
   citizens on a Small Town only past 3 (inert as shipped). The Greek
   scholars' arm is inert while `GREEK_START_SCHOLARS` is 0, as shipped;
   its `go_inside` is refused by name past 0.
   **The Nomad start, `Build::train` after sixty refusals and the
   Iroquois' Senate are built** (§2.1). **The Large Town list built** (item
   4211): `large_city_buildings@005aac80` — the Woodcutter's Camp, five
   Farms unless bonus 0x13, four `TOWER` (0x1b7), the Library — then
   `build_civ_specific`, as `build_cities` calls them; `build_units`
   already carried town 3 (10 citizens, 5 ordered). **The
   pasture built** (item 4034): a starting farm `Farms::add`'s coin makes
   type 1 is stocked inside its `Build::activate` — five owner-9 animals,
   four draws each — because the builder walks the setup stream
   (`CitiesState::walks_setup`); the installer, which does not, still borrows
   them. *Diff-backed* on 16 Great Lakes lobbies: on 15 the dump's
   `FARMS` `farm_type` and the trace's sync word, on run1515b's (neither
   printed) every building and unit placed after it.
8. **`World::analyze_map@006b58b0`, `World::compute_all_territory@006b5700`,
   `Herd::create_units@007417f0`** (44 draws here), the scripts.
   **`compute_all_territory` built** (item 4063: `sync_territory`,
   `settle_borders`; it changes no owner here — `build_cities`' own pass
   is the last writer of every one, but past the colonized reach on a
   style with an override: `docs/RECGAME.md` §12.6). **Its per-cell goods scan, the
   rares' half, built** (item 4093): before the first frame
   `settle_borders` runs `Sim::claim_rares_from_owners`, here and at
   `build_cities`' own call, so a rare on a cell a leader owns and has
   seen goes to `new_rare` and takes the leader's `ever_seen` bit by
   region and cell (`docs/ECONOMY.md`, "Setup's goods scan"). On this
   lobby the setup scan meets good 15 for seat 1 (`AMBER`, cell
   (52, 18)), and frame 0's `GOOD` `ever_seen` is run9's on all 35 printed
   goods. **`analyze_map` built** (item 4147, `docs/MAPGEN.md` §36): its
   ten tallies kept on `World::record`, the region bits 4 and 8 and the
   sea class; the ten equal the function counted over the installed
   start's frame-0 state (`diff::start_walk`), and the start dump prints
   eight of them. **The herds built** (item 4063):
   `MapGrid::herds`, one per herd good `init_good` makes, dead ones
   keeping their number (§5, item 5101); then `Setup::build_game@005ac190`'s own loop over the herd list (the
   body of `Herds::start_herds`, inlined: the function itself is entered
   only by the scenario editor's load) founds each live one through
   `Sim::found_herd`, the crate's view over item 3391's swept
   `herd_create_view` (owner 8, `init_unit` at the cell centre, one
   `Guy::init_real` draw, `find_nearby_spot(…, 0xc0, -1, 0, 0x55555555,
   FILTER_NOT_ME, …)`, the angle draw for a type that is neither fish nor
   whale). On this lobby 13 herds — one of sheep (4 animals, 4 angle
   draws), twelve of fish (3 each) — 40 animals, 44 draws, landing on
   1240's `0x3bd39ae9`.

Then `Setup::reinit_game_units` re-reads every object's `z` from the
terrain, and `begin_game` dumps. **Built** (item 4397,
`Sim::reinit_game_units`): every live building's `z` off the ground the
whole start leaves; units read their tile and carry no field.
*Diff-backed*: run1678's Farms `0/2003` 142|145, `3/2002` 316|330.

9. **`Game::run@00584590:720–722`, past `build_game` and before the
   loop**: `Leaders::init_production_script`, then
   `GameDaemon::calc_danger` and `update_all_seen`. **`calc_danger` built**
   (item 4218, `Setup::calc_danger`, the last of `from_lobby`'s steps): it
   draws nothing, the `[Start Game]` block prints no danger, and the
   checksum's world line before frame 0's tick does (`docs/CHECKSUM.md`
   §24.4: section 8 was the zeros' sum ours, the record's now).
   `update_all_seen` is not run here; the world line agrees without it.

## 2.1 Step 7's arms built for item 5388, and East Meets West's sides

Read at the address and built on the night of 2026-12-19, off the survey's
drafts (`tools/survey.py`); §6 says what a take backs.

**The Nomad start and the tries' end** (arm d).
`Setup::build_cities@005ab910` builds no city on `starting_town` 0: it
writes the leader's `home_reg` from the start cell's region and
returns −1, and `build_units` then places every citizen (three, and
the lobby's and the Koreans' additions; no scout) through `place_unit`
with no city. There `Setup::place_unit@005abca0` takes the start
cell's centre for its anchor and up to 500 tries, each `rand %
circle_radius[8]` while the leader's `active` (+0x93c, its count of
live units, which `Unit::set_type` raises for a type with population)
is 0 and `rand % circle_radius[0x18]` after, so the first citizen is
drawn near and the rest wide; the cell test is the same. With every
try refused and no city the unit is born on the anchor and steps off
by `Unit::come_out(u, 0)`; beside a city (sixty tries on ring 2, which
a City-only start with the larger citizen counts runs out of) it is
`Build::train(city, type)`, `Sim::build_train`. The start builder
founded a village on every start before this and refused in
`place_unit`. **`pop_cap` is 0 for every leader of such a start**, whatever
technology it starts with: `Leader::init@006e3930:623` writes it past every
setup technology (reader B's B1, the pass of 2026-12-28, evening, read; the
survey's s030 parts by 7 × 200 on state 0). Ours keeps the cap of a start
that holds a Military level (the ledger's A-27).

**A Citizen `Build::train` lets out here keeps its birth point as its
orders' place** (item 5611). `Unit::init` ends in `update_action`, which
writes `orders_x/y` (+0x70, +0x74) with the building's point.
`Unit::come_out@00617c10` then moves the unit and writes them in two
places only: the wipe a computer's unit takes, which spares 0x32 to 0x35
(`006187f9`), and the EXIT order its tail adds
(`add_spec_anim_order@005e4160`), asked only when `Game::frame` is not 0
(`619ff2`). A Citizen born at its building has them rewritten by its
`GATHER`; one from `Build::train` has no order. *Diff-backed* on row
2034 (run2948): of the start's 241 units, the 127 herd animals and the
Citizen `1/15` stand away from their orders' place in the original,
`1/15` at (56952, 24888) with (56952, 23928).

**The Iroquois' Senate** (arm b). `Setup::build_civ_specific@005ab760`'s
last arm is
`has_tribe_bonus(0x12)` and `IROQUOIS_SENATE` not 0, then a Senate
(0x1b6) through `produce_building`. The constant ships 0 (now in
`Tuning` and its drift check), so the arm is inert, and the refusal it
replaces ran after every other arm and skipped nothing: four Iroquois
takes of the survey were whole on state 0 with it standing (s106,
s124, s217, s241).

**East Meets West under teams** (item 5378). The mask takes its sides
from `Game::init_teams`' `num_sides`, which `init_rules_and_teams` writes
ahead of `Map::make` (`docs/MAPGEN.md` §24.1); a seat on the random team
is refused by name. Colonial Powers' outsiders under team style 7 are
read and not built (§32.5).

## 2.2 Team style 7: a team, then a neutral, by turns

*Item 5630, 2026-12-24. Read at `Setup::build_game@005ac190` :738 to :851 and built in `empire_order`.*

`build_game`'s empire loop goes over `start_list` again and again until every seat in play is built. Under team style 7 its first seven
passes hold a turn:

- **A seat is admitted only where the turn asks for it**: first a seat on a team, then a seat on team 8 (no team), and so on. The
  team is the seat's own `PLAYER team`.
- **Each seat so admitted turns it over.** A teammate built at once after its seat does not, and a seat on team 8 pulls none.
- **The turn holds across the passes.** The same pass goes on down the list after a turn, so one pass can build several.
- **From the eighth pass the turn is not asked**, and every seat left is built in the list's order, its teammates at once after it.

A turn that can no longer be met keeps every seat out until then. So with nobody on team 8 the order is the other styles':
the first seat and its teammates, then the rest on the eighth pass. The `k`-th empire built takes start cell `k` as before (§2 step 5).

**Row 2043** (Mediterranean, teams 0 0 1 1 8 8 2 2), its list 7 6 1 0 3 2 5 4 off run2957's eight draws at `build_game+0xc37`:

| start cell | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
|---|---|---|---|---|---|---|---|---|
| the original, by run2964's units on state 0 | 7 | 6 | 5 | 1 | 0 | 4 | 3 | 2 |
| ours before | 7 | 6 | 1 | 0 | 3 | 2 | 5 | 4 |

*Diff-backed* there, whole: every line of run2964's ranges on states 0 to 250. The row takes three passes (7 6 5, then 1 0 4, then
3 2), so the turn's carry from pass to pass is backed too. A list whose turn lapses is a reading, held by a test of ours alone. **The bound of seven shows nowhere**: over all 390,625 deals of eight seats to
teams 0 to 3 and 8, by a transcription of the loop, no seat is admitted by the turn after the fifth pass, and any bound from the fifth pass on gives one order.

## 3. The start block, as compared

`rondata::diff::start::start_block` reads a `Sim` at frame 0 as records in
the walk's order, the same projection for both sides:

- `LEADER w`: `tribe`, `human`, `bucket` (the six goods), `ages`, `techs`
  (the count owned), `at_war` (the row over the players);
- `WORLD`: `xs`, `ys`, `seed`;
- `CELL x y`: `land`, `flags`, `val`, `region` (whether the cell has one —
  the two sides number regions differently), in row-major order;
- `LEADER w`: `personality`, for a computer leader;
- `BUILD who/o`: `type`, `pos`, `active`, every live building of a player;
- `UNIT who/o`: `type`, `pos`, `health`, `orders` (the list's order
  indices) — the players' units, then gaia's (owners 8 and 9);
- `CELL x y`: `owner` (the territory);
- `GAME`: `rng`, the word frame 0 draws from.

`compare_start` lists every field the two disagree on, in the installed
block's order, then the records only the built side holds. **A field the
installer does not take from the dump compares the crate with itself**:
`bucket`, `ages` and `techs` are `Sim::new`'s and `start_techs`' on both
sides, so their agreement is quiet, not proven. The dump-backed fields are
`tribe`, `human`, `at_war` (the dump's `diplos`), the extent and seed, the
cells (`WORLD=6`), the cities, buildings and units with their orders, the
personality (from the trace's bracket) and the sync word.

**And the reverse: a field the installer cannot take from the dump is
its own stand-in**, so a parting there is no parting. The every-lobby
count (§5) drops and counts three, per lobby: a starting pasture's five
(owner 9, which no dump prints) when no trace lends their seeds; the sync
word when no setup trace for the lobby is on disk; and a computer
leader's personality when neither a trace bracket nor the start dump's
own `PERSONALITY` block (`LEADERS=9`) holds it — where the block is
printed, the built side is held to it. It adds one record the block does
not carry: `FARM who/o farm_type`, each farm against the dump's `FARMS`
list, which is what backs a pasture's existence.

## 4. The harness lobby, compared

`rondata::diff::start::tests::the_harness_lobby_s_start_built_from_its_choices`
builds run9's lobby (`gamelog-run9-world6.txt`, `WORLD=6`, with run11's
setup trace and run3's heights borrowed) from its `GAMEINFO` block alone
and compares it with `build_sim`'s install of the same capture;
`RON_START_DIFF=1` prints the value diff (`=all`, every parted field).
**All 18,264 fields agree** (item 4063; 9,087 at item 4033, 9,089 at
4046, 18,039 at 4047), and the herd list equals the start dump's
`HERDS` (13 herds, every cell, walk centre, type and alive bit, in
order). Its sibling `the_harness_lobby_s_map_is_the_traced_setup_path`
holds the composed map against run11's setup trace at every checkpoint,
the stream at 955, 13457, 1032, 1148, 1169, 1240 and 1244, and both
`build_empire`s — each building and each empire's units — against
run100's draw sites.

- **The war matrix agrees** (item 4046; 4033 had it first parted, ours
  `[false, false]`, theirs `[false, true]`). Its writer is `Leader::init`'s
  diplomacy row (§2 step 6), found by counting the writers of `+0x74` on a
  leader record in every spelling: `diplos[` (no writer by name),
  `field_0x74 +` on `leaders.list` (`Leader::set_diplo@006ec6a0`, whose
  callers are live play, the console, CtW and scenarios; the scenario
  editor; `ScenarioRead::load_leader_chunk`, the scenario path), the bulk zeroing
  (`Leaders::clear@006ed5d0`'s `memset` of each record's first `0x6929`
  bytes, and `Leader::init`'s own fresh arm, `param_2 < 0`), and the
  cursor spelling `puVar23[-0x18]` inside `Leader::init`'s per-leader loop.
  `Game::do_frame`'s `set_diplo(…, 0)` (the end of a rush's peace) runs
  after the dump. On this lobby (`TEAM_STYLE 1`, `RUSH_RULES 0`, both seats
  on team 8) the row is 0 off the diagonal.
- **The map agrees** (item 4047): every cell's `land`, region, `val` and
  `flags` as the map maker and `mark_forest` leave them, 8,056 fields.
  Then the personality (1), the villages' wear on the values and the
  territory (314 `val`, 527 `owner`, 8 flags, 6 `BUILD` fields), and the
  computer's six pre-placed buildings and the human's camp (32 fields).
- **No row parts** (item 4063). At item 4047 the first was `CELL 2 37
  flags`, ours 512 theirs 640: the human's farms, library and market
  stood elsewhere (`BUILD 0/2002 pos` ours `2112 31104` theirs `2688
  32064`) because the computer's `build_units` spent 2 + 7 draws ahead
  of them; after it 11 flags, 5 positions, all 52 units on every field
  and the sync word. `build_units` and the herds closed all 225.

## 5. The counter

`Start: <built> of <N> lobbies` (`rondata::diff::floors::start_line`):
`START_BUILT` lobbies whose whole start block the builder reproduces, of
`START_LOBBIES` lobbies on disk with a `[Start Game]` dump. **0 of 161**
at item 4033. N is `tools/start_lobbies.py`'s scan of the kept captures:
a capture counts when its `GAME` block carries start records ahead of its
first frame (a `WORLD`, `UNITDATA`, `BUILDDATA` or `FULL DUMP`); its lobby
is its `GAMEINFO` block's text, `same_lobby`'s key — 645 captures, 161
lobbies. **1 of 161** at item 4063: the harness lobby.

**The harness is every lobby** (item 4034,
`diff::start::tests::every_lobby_s_start_built_from_its_choices`): for
each lobby `lobby::lobbies_on_disk` finds, its richest capture (cells,
then a setup trace, then objects) is installed by `build_sim`, the
lobby's other captures lent by `borrow_from_siblings`, against
`from_lobby` of its `GAMEINFO`, by §3's rules. `START_BUILT` is the count
whose list parts nowhere, and `START_CENSUS` pins every other lobby's
first parting by record and field; `RON_START_LOBBY=n,…` with
`RON_START_DIFF=1` (or `=all`) prints one lobby's value diff. **35 of
161** at item 4034: 14 Great Lakes lobbies already whole but never
compared, 16 a starting pasture released, 4 whose one parting was a
personality no dump holds, and the harness lobby. Of the other 126, 117
are the fifteen styles with no composed chain (East Indies 53, Great
Sahara 47), parting at their first cell; 8 are the Great Lakes lobbies
with a Spanish (3), American (2), Dutch, Korean or Greek seat; one is
4033a's scratch capture, whose dump prints neither cells nor `diplos`.
**114 of 161** at item 4186: the chain composed for East Indies (42 of
its 53 lobbies) and Great Sahara (37 of 47) by the same walk
(`rondata::mapgen::lakes::composed_map`). Of the 47 left, 29 are the
nation arms at a `CELL flags` (Great Lakes 8, East Indies 11, Great
Sahara 10: a Spanish, American, Dutch, Korean or Greek seat, or a lobby
with one among several), 17 the fourteen styles still without a chain at
their first cell, and one 4033a's. **143 of 161** the same item: the
nation arms (§2 step 7) release all 29. **158 of 161** at item 4196:

- Southwest Mesa composed (3), then the eleven chained styles (one lobby
  each, 7 on the first walk).
- Nile Delta, Sea Power and New World once the style's territory limits
  are read, and East Meets West once its permutation is the identity
  (§2 steps 4 and 5).
- 4033a's thin lobby.

A dump that prints no cells, no `diplos`, or a building without its
`orig_type` leaves the installer on its own defaults there. Those rows
are stand-ins. The rows such a dump does print stay compared: on the
thin lobby, the buildings' places and the units. A one-unit nudge to
either parts it. **161 of 161** at item 4211: Warring States (lobby 19,
run1122) and British Isles (lobbies 24 and 119, run1127 and run316), which
parted at `CELL 0 0 land`, ours 0 theirs 2 (9,778, 9,112 and 9,107
fields agreeing), on their mask ports (`docs/MAPGEN.md` §37). Lobby 24 was
whole on the mask; lobby 119 is a Large Town and needed its list (§2
step 7). Lobbies 19 and 119 then each parted from the installer on one
cell's `ROAD` bit (`CELL 7 38 flags` ours 0 theirs 128, `CELL 15 21
flags` ours 512 theirs 640). The dump prints 0 and 512 there, ours: the
installer's `activate` lays the city's roads again on the dump's cells.
So the census holds every `CELL flags` row to the dump's printed word, not the
installer's. That moved no other lobby.

**The client starts all 161 from the install alone** (item 4780; the
`Lobby:` line's clause, `rondata::lobby::LOBBY_FROM_INSTALL`, 0 -> 161):
each lobby's page choices opened as the window's Start opens them
(`World::open_game` of `Game::Page`) with the logs directory empty, and
walked 600 frames (`client` `lobby::tests::every_lobby_starts_from_the_install_alone`,
28 s on four threads). The census of the logs directory's reads from the
page's Enter to frame 600, before the change:

- the headless `--lobby`'s `Game::Lobby`: run53's dump
  (`rondata::script::LOBBY_DUMP`), its `GAMEINFO` block and `PLAYER` rows
  alone, through `FreeRunner::from_lobby` — the start's. It is now
  `Game::Page` of `Choices::harness`, which `LOBBY_STARTS` already holds
  whole against run53's built start on frames 0 and 600; `Game::Lobby`
  stays as the tests' door.
- `open_game`'s ground fallback: the pair's start dump
  (`world::START_DUMP`), read when a built start had no ground of its own
  — the start's (its art, not its simulation). It is now the pair's alone;
  a built start whose chain refused draws no ground art.
- `--record`'s donor recording (`recording::Recording::open`, a finished
  `.rcx` under `--logs` or `RON_RECGAME_DIR` for the header) — the
  recording's, outside the count (item 4780's journal, 4780a).
- `--page-of`'s named capture — the person's choice of a capture, outside
  the count.

None is the simulation's: nothing the walk reads after frame 0 comes from
the directory. The tests keep their reads (`gamelog_dir`, `LOBBY_DUMP`,
`START_DUMP`) as comparisons.

**A whole game from the page, on each map** (item 4799; the `Lobby:`
line's clause, `rondata::lobby::LOBBY_WHOLE_GAMES`, 0 -> 15 of 15): for
each of the fifteen styles the `Mapgen:` line composes
(`WHOLE_GAME_STYLES`), the first lobby on disk of that `MAP_STYLE`, opened
from its page choices as the 600-frame walk above opens it, with the logs
directory empty, and walked `WHOLE_GAME_WALK` = 24,000 frames or to
`Sim::game_over`, no input (`client`
`lobby::tests::a_whole_game_from_the_page_on_each_map`, 22.6 s on four
threads, sampled peak 1,408 MiB). A panic is caught, with the frame it
stopped on and its message, and the count pins what walks. Fourteen run
to 24,000; Great Sahara's (run1000's lobby) ends on **19,484**, the frame
the original's own game of that lobby closes after (run1000b's last
`BEGIN FRAME 19484`, then `GameInfo closing`), pinned in
`WHOLE_GAME_ENDS`. The first act: the harness lobby (`Choices::harness`)
walked 24,000 frames in 4.5 s, opened in 0.66 s, the game not over
(`the_harness_lobby_s_page_start_walked_a_whole_game`, ignored). None of
the fifteen panicked, hit an `unreachable!` or stalled a frame. What the
count does not reach: the other 146 lobbies past frame 600, British Isles
and Warring States, a person's orders, and any comparison past the end
frame — a walk that agrees with no capture on its way is only a walk that
did not stop.

**The start, by size** (item 5095; DECISIONS 177 §7). Every lobby above
is `MAP_SIZE 2`, 60 by 60, but the sixteenth's eight. The census
(`diff::start::by_size`) takes the harness lobby, sets `MAP_STYLE` to
each of the fifteen maps and `MAP_SIZE` to each of the other six sizes,
and adds computers up to `Map::get_player_overage`'s nations for the
size (Tiny and Arena 2, Standard 4, Large 6, Huge and Big Huge 8;
`ADDED_TRIBES` 20, 21, 12, 10, 14, 7, no teams). **`from_lobby` builds
90 of the 90** (`BY_SIZE_BUILT`), every step carried, each at its side
(40, 50, 70, 80, 90, 100; New World 44, 56, 78, 88, 100, 100) and with
a start cell for each seat. Seen red: the map step refused past 80 a
side reads 60 of 90, and New World capped at 90 parts the extent. The
Standard size's fifteen were then drafted by the client
(`--page-of <run53's capture> --set MAP_STYLE=<s> --set MAP_SIZE=3 --seat
20 --seat 21 --frame 100`), each file's start equal to the census's
field for field (`each_standard_file_is_the_census_s_lobby`), and taken
once to frame 100 (run2098 to run2112). **State 0 agrees on all twelve
lines on 13 of the 15** (`STANDARD_STATE0`): Mediterranean parted on
`items` alone, and New World (78 a side) on `units`, `items` and
`goods`. The takes hold sums only, so they did not name the parting
fields.

**14 of 15** at item 5099, from the two lobbies' start dumps (run2113,
run2114; `START_LOBBIES` 161 → 163, both whole on the start block,
25,290 and 31,214 fields, `START_BUILT` 163). Neither parting was in
the block. Both were an index, after a slot the original keeps dead:

- **Mediterranean, `items`**: the dump prints 33 goody boxes, and slot
  16 at cell (42, 51) has `flags 0`. Ours laid 32 live boxes, so our
  boxes 16 to 31 were the original's 17 to 32, one index low.
  `Terrain::move_goody@0084a3d0` closes the box (its vtable +0x90)
  before it searches `move[9..25]`. It re-opens the same slot (+0x8c)
  only on a cell that takes it. A box with nowhere to go stays dead in
  its slot, where it stood, and no cell marks it any more. Our
  `move_any` now records such a box (`MapGrid::dead_boxes`), and
  `lay_map_objects` lays it dead at its index. Run2106 then agrees on
  all twelve lines.
- **New World, `goods`**: the dump prints 93 goods, and slot 83 has no
  type line, `flags 0` and `x_internal −1`. That is the dead slot the
  grid already keeps as `None`, an oil `World::set_oil_at` made and
  unmade. `lay_map_objects` used to skip it, so the nine fish after it
  sat one index low. It is now laid dead, as oil, at (−1, −1).
  `herd_goods_of` counts dead slots too. New World's `items` closed
  with Mediterranean's: it has a dead box as well.
- **New World, `units`**: still parted, ours 1193826507 against the
  original's 1336432870. The start block's unit fields all agree. The
  dump installer is no oracle for the line's other fields: built from
  run2113's own dump, its units line parts from ours on the
  Mediterranean too, where ours is the original's.

The other five sizes were drafted and taken the same way (item 5100;
`--set MAP_SIZE=<k>` with the size's added seats; run2120 to run2189 and
run2200 to run2204), every file the census's lobby
(`each_other_size_s_file_is_the_census_s_lobby`). **State 0 agrees on
all twelve lines on 63 of the 75** (`OTHER_STATE0`, `other_line`): Tiny
12, Arena 14, Large 14, Huge 13, Big Huge 10 of 15. Before item 5099's
dead slots, 52: its fix closed every `items` and `goods` parting of the
75 (eleven `items` alone, among them Nile Delta at all five sizes; and
`goods` on four, `items` on two beside `units`). Ten part on `units`
alone: Great Lakes at Tiny and Large, New World at Tiny and Arena, East
Indies at Huge and Big Huge, East Meets West at Huge and Big Huge,
Australian Outback and Sea Power at Big Huge. That is the line New World
at the Standard still parts on. **Two part on a line neither Standard
parting touches**: Mediterranean at Tiny (run2128) on eight lines, `units`,
`builds`, `guys`, `leaders`, `cities`, `items`, `goods` and `world`, and
Great Sahara at Big Huge (run2182) on `units` and `world`. A `world`
parting is the composed map itself, so those two lobbies' maps are not
the original's at state 0.

**The `units` line at state 0** (item 5101): **Standard 15 of 15, the
other five 74 of 75** (Tiny 14, Arena 15, Large 15, Huge 15, Big Huge
15). Two ranges takes of the files themselves named the fields, every
range of all twelve lines on states 0 to 3 (run2217, run2108's New World
Standard; run2218, run2166's East Indies Huge; `print_ranges`). **Two
fields, not one:**

- **A dead herd keeps its number** (run2217): the 27 animals of New
  World's nine fish herds (type 411, `who` 8) part on `UnitData+0x86`,
  the herd tag, ours 42 to 50 and the original's 43 to 51. Run2114's
  start dump prints the herd that is missing: herd 42, `t` 411,
  `good_o` 83, `herd_flags` 0, at cell (56, 57). `init_good` founded a
  fish herd for good 83 inside `Terrain::init`, and the good's
  `Good::close` closed it; good 83 is the dead slot item 5099 laid. Ours
  numbered the herds over the live herd goods alone. `MapGrid::herds` now
  keeps the original's list (§2 step 8). This rule closes the four
  four-seat-or-fewer rows: New World at the Standard, Tiny and Arena, and
  Great Lakes at Tiny and Large.
- **A cell's `down_who` is a `short`** (run2218): East Indies at Huge
  parted on 21 fish's `down_who` (`UnitData+0x2e`), ours −128 to −108
  and the original's 128 to 148. A fish founded on its good's cell
  chains onto the good, and `World`'s cell kept `WData.down_who` (+0xa,
  `short` in the type record) as a byte, so a good past index 127
  wrapped. It is an `i16` now. That closes the six eight-seat rows, and
  Great Sahara at Big Huge's `world` with them: the world line reads the
  same word through the cell's object head.

**Mediterranean at Tiny** (item 5107): **Tiny 15 of 15, the other five
75 of 75.** Its start dump (run2219, `START_LOBBIES` 164) first parted at
`CELL 7 1 val`, 6,730 of 8,208 fields agreeing. The setup trace placed
it in the mask: at 7807 the seed agreed, and so did all 5,311 mask draws,
site and word, but part 2 (the starts) and part 5 did not. A seat's
start walk turns the angle slot that the seat loop steps
(`MapMediterranean::make_continents@0069add0`, `addl` at 0x69b1f9 and
0x69b23e), so the next seat starts from the turned angle. The port
restarted from the untouched one. At 40 a side, the first seat turns
once to (9, 36). The second then walked to (29, 3), where the
original's is (34, 2). run1531 and run2113 never turn. With the turn
carried, run2219 is built whole (8,208 of 8,208, `START_BUILT` 164), the
Mediterranean chain holds at every checkpoint of the three traces, and
run2128 agrees on all twelve lines.

## 6. Confidence, and what is not established

- **Diff-backed** (the comparison above): the extent on Small, the
  nations and human bits from `PLAYER`, `world->seed` after one nation
  draw and the re-seed, the war matrix; the Great Lakes map composed from
  the lobby (19 checkpoints of run11's trace, and every cell of the start
  block), the start permutation and the personality (the trace's words
  at 955 and 13457), the villages and the territory, both empires'
  pre-placed buildings, `build_units` on a Small Town (the scout's
  `place_unit`, the citizens' assignment, `Unit::come_out(u, 0)`'s
  no-host arm, the `GATHER`s) and the herds (the start block, run100's
  draw sites, run11's words at 1148, 1169, 1240 and 1244, and the start
  dump's `HERDS`). The diplomacy row's formula was
  also scored against **every start dump on disk** (item 4046, a scratch
  scan of each log's `GAMEINFO` against its `LEADERDATA diplos[scan]`):
  633 logs, 1,334 ordered pairs, every one predicted — 1,322 at war under
  `TEAM_STYLE 1`, 12 at peace under `RUSH_RULES 10`.
- **Read once, from the decompile**: the extent's style-16 and half-size
  arms (a random style's New World keeps the unwidened grid, held by six
  takes: `docs/MAPGEN.md` §38.4); that `GAMEINFO`'s `PLAYER tribe` is the nation *after* the random
  roll — which is what the builder takes; the roll's one draw is spent
  on a stream the re-seed discards, so whether a nation was chosen or
  rolled changes nothing at frame 0.
- **Read only**: ~~the diplomacy row's team arm (2),~~ its unlocked styles
  (0, 8, 11), its conquest and `semaphore[1]` arms, and the style-7
  refusal — no capture on disk has an unlocked style. The team arm is
  *diff-backed* on the 2017 sample's start dump (run1650, team style 12:
  the computers' `diplos` 2 to each other and 0 to the person; item
  4336).
  The style-7 refusal is equivalent at frame 0 (a seat on team 8 already
  fails the `0..4` test), so no lobby can tell it apart.
- **Two allied computers under `TEAM_STYLE 1` part the leaders line at
  state 0** on one take of four (item 4527, `docs/RECGAME.md` §12.3): run1774, Atlantic
  Sea Power with the two computers on team 1, ours 569079079, theirs
  568292647. The other three with the two computers on team 1 (run1776,
  run1778, run1780) and the four with the human and a computer on team 0
  agree on leaders at state 0. No leaf is named: the take holds sums only.
- **Diff-backed on 35 lobbies** (item 4034, §5): Great Lakes at 34
  lobbies besides the harness's, among them every starting age 0 to 7,
  difficulties 0 to 5, `STARTING_RESOURCES` 7 (19 lobbies) and AI seats
  of seventeen nations; the starting pasture on 16 (its `FARMS`
  `farm_type` and the trace's sync word; the five animals' species and
  places are in no dump, 4034b).
- **Diff-backed on 79 more** (item 4186): East Indies and Great Sahara
  composed from `setup.cpp` 716 on one stream, each lobby's every cell,
  building, unit and the setup trace's sync word. Great Sahara's
  `init_map_data` draws on its one `TILECHANCE` (`GS_Desert` 100): the
  gate is the chances' sum, `T − 1 < 1`, not the entry count; with the
  count's gate restored, lobby 3 (run1000) parts at `CELL 35 0 flags`,
  ours 512 theirs 0, 12,045 of 18,136 agreeing.
- **Diff-backed on 29 more** (item 4186): the Spanish, Dutch, Korean and
  American arms on Great Lakes, East Indies and Great Sahara, every
  building and unit and the sync word; each arm's mutation parts its
  lobbies (the item's journal). The Greek lobbies (6) are backed only in
  that the arm is inert at 0 scholars; the `reveal_map > 1` scout is read
  only — every Spanish lobby on disk is `REVEAL_MAP` 1.
- **Diff-backed on 14 more** (item 4196): Southwest Mesa (3) and the
  eleven chained styles, one lobby each. On each lobby every cell,
  building and unit agrees, and so does the setup trace's sync word.
  The territory limits are backed on Nile Delta, Sea Power and New World,
  which part on cell owners without them. East Meets West's permutation
  is backed on run1524, whose seats swap with it randomised. A Mesa
  map's mining lists equal those `build_sim` lays from the trace's 7805
  word, but that is the crate against itself, held to the trace's word:
  no dump prints `cliff_mining_data`.
- **Thin, on 1** (4034a, item 4196): 4033a's scratch lobby, whose dump
  prints no cells, no `diplos` and no building types. Its 13 buildings'
  places, its units, the extent and the seed are backed; its cells, war
  row and three buildings' types (0/2005, 0/2006, 1/2005, which
  `start_of_game`'s object-number list does not name) are stand-ins
  (4,330 rows).
- **Diff-backed on 3 more** (item 4211): Warring States and British
  Isles composed, every cell, building and unit of lobbies 19, 24 and
  119, and run316's sync word (the only one of the three with a setup
  trace); each mask's draws site for site against its trace (§37 there).
  The Large Town list on lobby 119's buildings and units. `CELL flags` on
  every lobby that prints cells is now the dump's own word.
- **Diff-backed by sums at the Standard size, on 13 maps** (item 5095,
  §5): one lobby each, four seats, state 0's twelve checksums. That is
  the line, not the record: no start dump of these lobbies is on disk.
- **Diff-backed by sums at the other five sizes, on 63 of 75** (item
  5100, §5): Tiny 12, Arena 14, Large 14, Huge 13, Big Huge 10 of 15,
  state 0's twelve checksums, one lobby each; the line, not the record.
- **Diff-backed by range at state 0 to 3, on two lobbies** (item 5101,
  §5): run2217 (New World, Standard) and run2218 (East Indies, Huge),
  every range of the twelve lines, field by field. The herd list is held
  to every start dump's `HERDS` inside the census. The other ten rows
  item 5101 moved, of twelve, are sums.
- **Not established**: ~~the five other sizes past the census (built, never
  taken)~~ (taken, item 5100, §5); ~~Mediterranean at Tiny's eight lines
  by record and field~~ (item 5107, §5: a seat's turns carry to the next
  seat's walk; run2219's start dump and setup trace);
  ~~Great Sahara at Big Huge on `world`, and ten more on `units`
  alone~~ (item 5101, §5: a dead herd's number and `down_who`'s width);
  ~~Mediterranean's `items` and New World's `items` and
  `goods`~~ (item 5099, §5: a dead box's and a dead good's slot); ~~New
  World's `units` at the Standard size~~ (item 5101, §5); whether a dead
  herd's number is re-taken by a herd good made later in map generation
  (`init_herd` takes the first dead herd; no dump on disk shows one, and
  the census holds every lobby's list as it stands); whether a
  dead box's slot is ever re-taken by a later `Item::init`; the team
  assignment and the handicaps; Warring
  States and British Isles past two nations or past 60×60, a Warring
  States team game, and either style's restart arms (§37 there);
  ~~East Meets West in a team game~~ (built, item 5378, §2.1: whole
  on two takes) and Colonial Powers' outsiders (read, refused); the
  default tileset
  draw's unavailable-name arm (a second
  draw, parked 3819b); ~~a team game's consecutive teammates~~ (built and
  diff-backed on one lobby, item 4336, §2 step 5); ~~team style 7's
  alternation in `build_game`'s empire loop~~ (built, item 5630, §2.2); the Large
  Town list for the Lakota (bonus 0x13) or past one lobby;
  ~~`build_units` on a Nomad or City-only start~~ (built, item 5388,
  §2.1: a Nomad start is whole on state 0 of two of the survey's takes,
  s021 and s239, its `pop_cap` named by s011's ranges window; the units
  of four more Nomad takes part under team styles that deal teams, with
  no record to name a field; ~~`Build::train` at the tries' end is a
  reading, and its one clean take, s078, parts units alone on state 0~~
  diff-backed, item 5611: row 2034 is whole and s078 agrees on all twelve
  lines on states 0 to 6, `builds` and `leaders` its first parting, on 7);
  `build_units` with `starting_resources` 8; the Spaniards' `reveal_map > 1` scout, the Greek scholars past 0 and
  the Americans' citizens past 3 farms (read only, item 4186); a
  `place_unit` cell refused by the object test alone (the crate threads
  no building, so a building's own cell stands in for its chain);
  a herd of horse, bear, bison or peacock, a whale (one
  animal, the unset angle), and a map whose goods list reuses a slot
  (the herds are numbered in slot order; the original numbers them in
  `init_good` order — they agree unless a slot was reused). ORDERS §9.2's
  placer prose puts the draw on the wrong arm (parked 4047a), and §9.3's
  "steps off the footprint" is not what the no-host arm does (parked
  4063a); the port is right in both.
- **Coverage**: every lobby compared, 161 of 161 (item 4034); 35 whole,
  114 and then 143 at item 4186, 158 at item 4196, 161 at item 4211.
  Two of the 35 have no setup trace on disk (run1515b's and run1541b's
  lobbies), so their sync word is not backed; four have neither a
  bracket nor a `PERSONALITY` block for the computer leader (run3's,
  run5's, run597's, run1541b's), so on three the trace's sync word holds
  the roll's twenty draws and on run1541b's nothing does.
  Past the block — every take the installer makes, and the lobby's game
  walked from the built start — is §7 (item 4057).
- ~~**Not walked, and silent**: step 2's head under `GAME_RULES 0`.~~
  Found on the survey's takes of 2026-12-18 and built by item 5386: §9.

## 7. Frame zero wider than the block, and the game run from it

Item 4057. §3's block reads 18,264 fields; `diff::setup::build_sim`
writes more than that, and a walk reads all of it. This section is every
take the installer makes, whether the built start (`from_lobby`, wrapped
as a walk's `Built` by `built_from_lobby`) carries it, and the lobby's
long capture walked from the built start with no dump installed.

**The instrument.** `diff::start_walk` (test-only) compares the two
`Sim`s whole: each `{:#?}` print flattened to `(path, value)` leaves,
buildings and units keyed by `(who, o)` rather than store position
(`RON_START_WHOLE=1` prints it take by take). The first comparison, on
item 4063's tip, parted on 25,984 leaf paths; most were the install's
art tables (`roster.art.*`) that only the installer copied, then the
fog, goods, goody boxes, mountains, territory limits and region flags.
Two things it parts on are not starts: the object stores are in a
different order (the installer makes them in the dump's order, the walk
in the original's creation order — seat 1's empire first), so every
index-valued field (`cities[*]`, `farm_order`, a citizen's `GATHER`
building, `territory_won`'s city index) differs while the objects agree;
and `trace.phase_marks`, the installer's setup bookkeeping.

## 7.1 The takes

Each row is one take of `build_sim`, in its order: what the installer
reads, what the built start does, and how the row is known. **Built**:
the built start computes it and a comparison holds it equal.
**Defaulted**: the built start leaves a default where the installer
takes a value. **Dump-only**: no build exists from the lobby's choices
without a mechanic nobody has written, or the installer's own value is
an assumption the dump cannot settle.

| take | installer | built start | status, evidence |
|---|---|---|---|
| extent | `WORLD xs ys` | `world_extent` | built; block |
| cells: land, region, region2, flags, val, goods, blocked, solid, bad, owners | `WORLD` cells | the map chain and the walk (§2 steps 4, 7, 8) | built; block (land, flags, val, region, owner), whole comparison (the rest) |
| `land_sub` | `WORLD` cells | the chain's, and `Terrain::object_placed` under each started building (`docs/MAPGEN.md` §35) | built; wide (every cell agrees since item 4136) |
| tile masks | `WORLD` tiles | the chain's and the walk's, with `Wall::mark_behind_tiles` (`docs/MAPGEN.md` §35) | built; wide (every tile agrees since item 4136) |
| corner heights | run3's `DUMP_ALL` heights | the chain's singles | built; 1,422 of 58,081 corners differ from the dump's six-decimal print by one unit in the single's last place; not projected, since the print cannot settle it |
| `seen2` | `WORLD` fog | `World::init`'s zeroed grid, every reveal of the walk, and `Object::update_seen_ally` (§7.2) | built; wide (14,400 agree) |
| `seen` | a copy of `seen2` | the walk's own | dump-only: the copy is the installer's assumption; `update_seen_ally` writes `seen2` alone, so 273 fog cells differ; not projected |
| `sea_map` | `WORLD` scalar | `sea_map_after_make` | built; whole comparison |
| territory limits | `WORLD` scalars | the rules' triple, `Map::load_map_data`'s copy | built, red first (ours `None`); wide |
| region flags | `REGIONS` | 0x4 on the land region only | defaulted: §7.3 |
| site values | `WORLD` cells, written back | the villages' own wear | built; block |
| lobby, `Setup` sync, `game_seed` | `GAMEINFO`, `WORLD seed` | the same | built; block |
| animation lengths (`art.lengths`) | `DUMP_ALL` guys | none | dump-only, and not read where the install speaks: `art.piece_lengths` wins (`docs/ANIM.md` §3.2); the walk agrees without it |
| the install's art, craft, release, track and pivot tables | the install | the same, `install_art` (shared) before the first unit | built; whole comparison |
| placed mountains | `MOUNTAINS` | the grid's `mountains`, laid from their templates | built; wide |
| cliffs | the Mesa generator | the composed chain's `Cliffs::init` lists on a Mesa map (item 4196) | not this lobby's |
| nations, human bits, `diplos` | `LEADER` | `PLAYER` rows, `init_diplos` | built; block |
| opening techs, scripts, personality | `start_techs`, the trace's brackets | the walk | built; block |
| goods | `GOOD` | the grid's goods list, each at `GoodTypeData::snap_center` of its cell (oil at the centre) | built, red first (36 absent, then 19 off by half a tile); wide |
| cities, buildings, units, orders | `CITY`, `BUILDDATA`, `UNIT` | the walk | built; block |
| guy clocks | `DUMP_ALL` guys | `Guy::init_real` | built; the walk (frame 40 parted while the pieces were missing, below) |
| a player unit's pieces | `GUY gpiece` | `Sim::unit_gpiece` off the install | built once `install_art` ran before the first unit; the walk |
| gaia's pieces | `GUY gpiece` | `Sim::gaia_piece`: `get_unit_gpiece`'s gaia arm, `(seed + o) % 3` walked down to a variant the install ships (item 4208) | built; ~~dump-only~~ the dump's 60075 on every whale, and every East Indies word's draws to its last packet (`docs/CHECKSUM.md` §23.7). Without it a whale keeps an idle variant its packet lacks and wraps on frame 2 |
| gaia's facing | a default, `0x55555555` | `Herd::create_units`' angle draw | built; the installer's is the default (40 differ) |
| a gaia animal's herd | the first herd of its type | the herd that founded it | built; the installer's is an approximation (33 differ) |
| the scout's `squad_size` | the dump's figure count, 2 | 1 | not established which the walk reads; the walk agrees |
| farms: type, heights, list order | `FARMS` | `Farms::add`, creation order | built; whole comparison, keyed |
| pasture animals | the trace | none here | not this lobby's (no pasture on it; §2 step 7) |
| herds | `HERDS` | `MapGrid::herds`, `herds_to_found` | built; held to every start dump's `HERDS` in the census (item 5101) |
| goody boxes | `ITEM` | the cells' `down` −3, by `down_who` | built, red first (22 absent); wide |
| building `ever_seen` | the dump's | `update_seen_ally`'s mask | built, red first (2 part); wide |
| `new_rares` | a replay off the dump's fog | the walk's own reveals and setup's goods scan (item 4093) | dump-only: ~~the installer's replay gives seat 1 rare 15 and the walk none~~ both give seat 1 `[15]` (item 4093); the original's frame-0 list is in no dump, and its `ever_seen` bit is: run9's `GOOD 15` 2, ours 2 |
| oil claims | a replay off the owners | the walk's territory | built; whole comparison |
| the sync word | the trace's last word | the walk | built; block |
| a building's `z` | the setup block | its own terraform, then `reinit_game_units` (item 4397) | built; the builds line, run1678 |
| a cell's `down`, `down_who` | the dump's chain heads | the map's (−1, −2, −3) | dump-only as cell bytes: the simulation threads its chains in `terrain.chain_heads`; 28 cells differ. ~~Not established that anything reads the cell's copy~~: the world line prints it (`object_head_words`), and a box's −3 goes −1 when the box is taken (item 4209, `docs/GOODY.md` §4) |
| corrections: frame words, clocks, re-seats | the siblings' `DUMP_ALL` | none | not taken by either walk of §7.4 |

**The counts**: 37 takes. **Built 25**, equal on every comparison since
item 4136 (the two that parted, `land_sub` and tile bit 0x4, are the
started buildings' writes, §7.3). **Defaulted 1** — region flags. **Dump-only 7** — `seen`, the
animation lengths, gaia's pieces, `new_rares`, the cells' chain heads,
building `z`, the corrections. Two not established (the heights' last
place, the scout's `squad_size`) and two not this lobby's (cliffs,
pasture).

## 7.2 What the walk needed that the block did not show

- **The start's fog.** The walk parted on frame 0, draw 26 of 40
  (`Unit::think_scout+0x64c` against `+0x436`): the built start had no
  `seen2` at all, which `seen2` reads as "always seen". With
  `World::init`'s zeroed grid every reveal the walk already makes landed,
  and 273 fog cells were still dark — every one inside radius 10 of a
  village. `Setup::build_cities` ends its village with
  `Object::update_seen_ally`: radius the building's line of sight, or,
  for a city's own building (`flags & 0x20`), `LeaderData::get_radius` of
  its type capped at 64 and halved into fog cells (20 → 10 here); every
  point of `circle_radius[r]` round the village's fog cell takes the
  reached leaders' bits in `seen2` alone, and the building's `ever_seen`
  takes them too. Reached: the owner, every leader allied with it both
  ways, and every human when the owner is human (the `semaphore[0] & 4`
  gate is no lobby field), ~~the `game_rules == 8` arm is read and not
  carried~~ and under `game_rules == 8` every leader when the owner's
  `get_team` is 0 (carried by item 5405, `docs/RECGAME.md` §196: run2791's
  state 1 reads who 0's city `ever_seen` 255 and its cells `0xff`). Ported as `Sim::update_seen_ally_build`
  (`crates/sim/src/vision/seen_ally.rs`); the per-cell `WData.was_seen`
  byte it also sets is not kept. After it every fog cell agrees.
- **A starting citizen's step lights its disc** (item 4210). The five
  Great Lakes Modern and Information words still parted on frame 0 at
  the same pair of sites (run1429's game: ours 142 draws, theirs 141, at
  draw 37). Four `seen2` cells differed, all seat 1's bit: fog (101, 49),
  (102, 50), (103, 51) and (104, 51), built 0 against the dump's 2. The
  radius was not it: `LeaderData::get_radius` reads no age, the city's
  disc round (110, 42) is lit on both sides to r² 110, and its ring at 11
  is dark on both. The four are a radius-4 disc round (105, 47), where
  citizen `1/7` (`TypeIndex` `0x32`, land) stands after `come_out` steps
  it off `1/2001`'s point at (105, 46). Its birth disc at (105, 46) is lit
  on both sides. `Unit::come_out@00617c10`'s no-host arm calls
  `set_new_location(·, ·, 1, 1)` (`:518`) without first storing the spot
  as the inside arms do. So `005f8d20`'s half-cell test sees the step
  cross a fog cell and calls vslot `+0x174` with `param_3 == 0`:
  `update_seen(0)`, the whole disc at the new spot.
  `Sim::come_out_own_point` moved the unit and lit nothing. It now ends
  in `moved_to(u, from, false)`. A lobby starting with eight more
  citizens (`STARTING_RESOURCES 7`) steps more of them across a fog
  cell. Only where a new disc pokes outside the city's are cells lit
  that nothing else lit. After the fix every `seen2` cell agrees, and
  all eight packets hold the draws.
- **The install's takes before the first unit.** The walk then parted on
  frame 40, draw 0: theirs `Guy::set_anim+0x97a < Guy::inc_time+0x271`,
  ours a farm's. Every guy of the built start had `gpiece −1`:
  `install_art` ran after `from_lobby`, so `Sim::piece_of` found no piece
  table when each figure was born. Run inside `from_lobby` before the
  map's objects, every player figure takes its piece and the walk runs
  to the trace's end.
- **The region map.** A walk's city comparison reads `reg` through
  `Built::region_map`; `built_from_lobby` first left it empty and every
  record of run12 and run13 parted on `CITY 0/2000 reg`, ours −1 theirs
  1. It rides `FromLobby::region_map` now.
- **The Chinese village is a Large City before it starts** (item 4436).
  `Setup::build_cities@005ab910` inits the village as a Small City
  (`0x19e`), and for a leader with tribe bonus `0xe` under
  `CHINESE_LARGE_CITY` or `CHINESE_LARGE_CITIES` (both 1 as shipped)
  calls `set_type(0x19f, 0)` before the start (vtable `+0x1a8`). So
  `Wall::start`'s last statement, `mark_behind_tiles`, reads the Large
  City's `BEHIND_HEIGHT` 3; `Build::activate`'s own Chinese arm then finds
  the type it already holds. The walk converted at `activate` alone, after
  the start, and marked two rings: run1720's state 0 parted on eleven
  tiles of the world line's masks. `Setup::chinese_start_city`, in the
  walk and the installer. Only the checksum reads `BEHIND`. *Diff-backed*
  (`held_out`, row 80).

## 7.3 The wide projection

`diff::start::start_wide` projects the takes §3's block does not read:
`FOG fx fy` (`seen2`), `GOOD i` (type, position, live bit), `ITEM i`
(position, live bit, `ever_seen`), `MOUNTAIN i` (origin, solid cells,
tiles), each building's `ever_seen`, `WORLD territory_limits`, `REGION n
flags` (by the original's number), `TILE tx ty mask` and `CELL x y
land_sub` — 75,835 fields on the harness lobby.
`start_walk::the_harness_lobby_s_start_is_the_installed_one_wide` holds
every one equal but one, pinned by its count (three until item 4136), and
§3's block and `START_BUILT` are untouched:

- **`REGION 0 flags`**: ours 0x4, theirs 0xa4. The land region's 0x20
  and 0x80 have no writer found (East Indies shows 0xa0 on every land
  region, `docs/TRANSPORT.md`); `Map::region_flags`, the style's word,
  is 0 on every corpus style (`docs/MAPGEN.md`). Building it needs that
  writer.
- ~~**`TILE mask`, 131 tiles**: bit 0x4 set in the dump and in neither
  side's own writes; its writer is not identified.~~ `Wall::start`'s
  `mark_behind_tiles`, `tile::BEHIND` (item 4136, `docs/MAPGEN.md` §35).
- ~~**`CELL land_sub`, 8 cells**, four beside each village (ours 3 or 1,
  theirs 2); not identified.~~ `Wall::start`'s `Terrain::object_placed`
  at the tileset's `weatherbase` (item 4136, `docs/MAPGEN.md` §35).

The walk reads the one left and still runs to its end (§7.4), so it moves
no draw on this game.

## 7.4 The lobby's own walk from the built start

`start_walk::the_lobby_walked_from_the_built_start` walks run53's game
(the harness lobby, 24,000 frames, no input) from `built_from_lobby`'s
`Built`: no start dump installed and no correction — no frame's word, no
clock, no re-seat. Every frame's draws are compared with run53's trace
(`rontrace-run53.log`, the word as `run53_s_24000_frames_…` counts it:
the first frame whose draw count parts), and every record of the game's
captures whole (`compare`, the harness's own): run53's two, run12's
`DUMP_ALL` head, the windows run13, run125, run130, run135, run136,
run163, run174, run226, run243, run294 and run80 — 2,770 records. The
control is the same walk from `build_sim`'s install with its corrections
off. (run3, the heights' sibling, is another game of this lobby: its
frame 1 parts from both starts, and it is left out.)

- **The word: 24,000 of 24,000 on the built start**, the installed
  start's own (`LONG_WORD_GREAT_LAKES`, pinned `START_WALKED`). Both
  sides' draws first part on frame 24,000, the trace's last and partial
  frame, at the same draw.
- **The records: 10 of 2,770 part, the same ten from both starts** —
  each window's opening block (its three cities unlinked, and on run136,
  run163 and run226 one citizen a few units off), the residue a window's
  first block carries. The test holds the two walks' per-capture counts
  and first parted record equal.
- The installed start without its corrections also runs to 24,000 — so
  on this game the corrections change nothing, as `audit.rs` holds for
  the word and the clocks.

**Red, and the perturbation.** The walk went red twice before it stood:
frame 0 (the fog) and frame 40 (the pieces), each with its value diff in
§7.2. With the village's `update_seen_ally` removed (one line, reverted)
the wide test parts on 273 `FOG` and 2 `BUILD ever_seen` fields, and the
walk's word is 0, first parting `Unit::think_scout+0x64c` against
`+0x436` at draw 26.

## 7.5 Confidence, and what is not established

- **Diff-backed**: every built row of §7.1 by the wide projection or the
  whole comparison; the fog, the goods' positions, the goody boxes, the
  mountains, the territory limits and the buildings' `ever_seen` by
  `start_wide`; the whole start by the walk — 24,000 frames of draws and
  2,770 records alike from both starts. A starting citizen's step disc
  (§7.2, item 4210) by run1428's `[Start Game]` fog, every `seen2` cell
  equal, and by the draws of all five late-age Great Lakes words to
  their last packets.
- **Read once, from the decompile**: `update_seen_ally`'s reach (the
  allied and human arms; no capture has an ally or two humans), its
  non-city radius (the building's line of sight unscaled; only villages
  call it in a start), and the `semaphore[0] & 4` arm (the
  `game_rules == 8` arm is diff-backed since item 5405, value 19); that a style XML's territory-limit override is read by
  `Map::init_map_data` (Great Lakes names none, and the built start does
  not read one).
- **Not established**: §7.3's three; which of `squad_size`'s two values
  the walk reads (it agrees either way); ~~whether anything reads a cell's
  own `down` copy~~ (the world line does; item 4209); the original's frame-0 `new_rares` (its count's
  first print is frame 91's `known_rares 1` for seat 1, which ours
  holds; item 4093); ~~the gaia pieces'
  source~~ (item 4208, §7.1: `get_unit_gpiece`'s gaia arm over the
  install's shipped variants); the heights below the dump's print; the
  creation variant of East Indies' pasture chicken (run1149's `9/4`, built
  `IDLE1` on piece 60058, the seated start 0 with no piece). It agrees by
  frame 1 and spends no draw. One lobby: any other needs
  its own composed map (`docs/START.md` §6) and its own captures.
- **The lobby page** (item 4184): the choices this walk reads are set by
  a person on the client's page, and the harness lobby's start built from
  the page is this one, whole (`docs/LOBBY.md` §5).

## 8. `init_rules_and_teams`' own draws: the random age and the starting resources

Item 5385, 2026-12-19. §2's step 2 takes draws of its own from
`game_random` as `info.seed` seeded it, before `Setup::build_game` re-seeds
(§1). Nothing after the re-seed sees the stream, but each draw on it moves
the next one, and two of them are written into the game.

**The order, `Game::init_rules_and_teams@00589bb0`.** (1) The random age
(`:108`–`:131`). (2) `Map::set_map@006a1340` (`:132`): it draws for
`MAP_STYLE` 0 to 5 alone, `r % 17 + 6` until its table admits the style.
(3) `Game::init_starting_resources@0058a500` (`:134`). (4) `Leaders::init`
and `LeaderOptions::init`, which hold no `Random::get`. (5)
`Game::init_teams@0058ae70` (`:361`), which holds three. (6)
`Game::init_tribes@0058a600` (`:365`). Every draw is `Random::get(0,
0xffff)`.

**The random age.** `starting_technology == 9`: the age is `r %
(ending_technology + 1)`, or 0 with **no draw** when `ending_technology`
is 0. It is written back to `info.starting_technology`, and
`starting_technology2` becomes `max(0, min(starting_technology2, age −
1))`.

**The starting resources.** `starting_resources == 12` ("Random"): one
draw, `r % 12`, **written back to `info.starting_resources`**, so every
later reader of the setting sees the rolled row and the table's own row 12
(`1`/`20`) is never read. Then each good 0 to 5 in order: `base` is
`STARTING_GOODS[g]` (`STARTING_GOODS[0]` for every good but knowledge
under row 7); `lo`, `hi` are the row's two `DATA`. `lo == 0` is `base / 2`
with no draw; else `span = (hi − lo) × base`, one draw `r % span` when
`span > 1`, and `Game::starting[g] = lo × base` plus it. Row 8 assigns
99,999 after its draw is spent. **`Game::starting` (`+0x600`) is one array
for the game**: at most seven draws whatever the seat count, and
`Leader::init` and `Leader::gain_tech` pay every leader from it (ORDERS
§9.4), a good that waits for its age included.

**Built**: `sim::cities::random_age::roll`,
`sim::cities::starting_resources::walk`, `Lobby::starting_spread` (the
draw's term per good, which `Sim::starting_good` adds), and
`from_lobby`'s arm, which walks the age, then the resources, on one
`Rng::new(info.seed)` and hands the stream to `init_tribes`. ~~**Refused**,
with a note: a row that draws on `MAP_STYLE` 0 to 5, because `set_map`'s
draws come first and are not walked.~~ Walked since item 5386: the style's
draws stand between the age's and the resources' on that stream
(`docs/MAPGEN.md` §38).

**How it was established.** Read at the addresses above, then scored on
the survey's takes (`tools/survey.py`, `~/ron-survey/1223/`; the night of
2026-12-18), every game seed 12345, whose first draws are 7235, 31442,
16917, 4732, 45495, 18870, 39849.

- **The value diff**: s009 (row 9, seven seats), state 0, the `leaders`
  line, every one of the seven records, the `encrypt` ranges' low byte,
  ours | original: `c8|eb`, `c8|f2`, `64|75`, `64|84`, `64|c3`. `200 + 7235
  % 200 = 235 = 0xeb`, `200 + 31442 % 200 = 242`, `100 + 16917 % 100 =
  117`, `100 + 4732 % 100 = 132`, `100 + 45495 % 100 = 195`.
- **The takes whose only complaint was the spread**: 27, all parted on
  state 0 before. After: 15 whole on state 0, of which 7 whole on all
  twelve lines to the end (s009 s022 s092 s099 s115 s151 s218) and 8 with
  a later first parting (s018 691, s070 8985, s085 209, s113 1, s122
  22181, s177 209, s221 1101, s246 19727). Twelve still part on state 0
  (s023 s041 s061 s074 s121 s139 s169 s196 s205 s213 s226 s235).
- **The takes with a random age and a quiet start**: 15, all parted on
  state 0 before. After: 10 whole on state 0, 3 of them to the end (s017
  s212 s349); s073 s110 s198 s255 s432 still part on state 0.

**Diff-backed**: one draw a good in good order (s009's five bytes); the
sixth good's draw (s115 and s218 start with oil and are whole); rows 9,
10 and 11; "Random" rolling `% 12` and then walking the rolled row (s115:
`7235 % 12 = 11`); one array for two to eight seats; the random age as
the stream's first draw and the resources behind it (s113 and s122 hold
both, and state 0 is whole); the age's `% (ending + 1)` (the ten above).

**A reading alone**: that the tribes' roll takes the stream behind these
draws (no survey page holds a rolled seat: moving the roll back to the
stream's head left s009, s099 and s151 whole); `starting_technology2`'s
clamp; the no-draw arm at `ending_technology == 0`; row 7's base under a
spread and the `span > 1` gate (no shipped row reaches either); row 8's
99,999 over a rolled row.

**Not established**: ~~`init_teams`' three draws~~ (§10: they deal a seat
its team); ~~`set_map`'s draws ahead of the resources~~
(item 5386, `docs/MAPGEN.md` §38); what parts the twelve and the five on state 0: none has a ranges
window, and each sits in a class that parts there without a spread too
(an all-technologies start, the wide rules, a start that parts on many
lines). A start built from a **dump's** `GAMEINFO` reads the settings
after the roll: an age or a row that was rolled prints as a fixed one, so
its draw is not walked and the tribes' roll would sit one draw early.

**Kill conditions.** A take whole on state 0 at one seat count and not
another (the array is not the game's); one whose `leaders` agree on state
0 and whose goods part when a later age pays a good (the sixth draw); a
rolled seat on a spread row whose nation parts (the tribes' place).

## 9. The standard rules' reset: `init_rules_and_teams`' head

Item 5386, 2026-12-19. Before its first draw
`Game::init_rules_and_teams@00589bb0` tests `game_rules == 0`, the lobby's
standard preset. Under it the function rewrites settings 9 to 29, all but
15 (`CANNON_TIMES`), to `GameInfo::default_setting@005d7200`'s answers,
and then sets `wonderwin` from the team style: 6 under styles 4, 7 and
10, 7 under 5, 8 under 6, else 5. So the game does not hold what the page
asked: the age, the resources, the technology cost, the reveal, the
population limit, the rush rules, the ending age and every victory
setting are the standard page's. A page that asks a random age, a
"Random" row or a spread under these rules draws nothing for them (§8),
and the style's draw moves up to the walk's first.

A game whose `semaphore[1] & 2` is set keeps settings 5 and 12 as well.
That bit is not a lobby field (§2 step 1's half-size arm reads it too),
and the builder takes the other arm.

**Built**: `rondata::lobby::standard` (`after_rules` over the thirty
settings, `reset_info` over a `GAMEINFO` block), which `from_lobby` runs
before any step reads a setting. A dump's `GAMEINFO` is printed after the
reset and is a fixed point of it.

**How it was established.** The survey's takes print `GAMEINFO` after the
start. Ten are of a `GAME_RULES 0` page (s023, s053, s089, s118, s139,
s167, s181, s220, s256, s403), each with its other settings spread over
the page's lists. The rule reproduces all thirty printed settings of all
ten, and the table is the module's test. It holds a page whose cannon
times are kept (s053: 2, s118: 4), the reveal put back to 1 from 0, 2 and
3, and each wonder arm (team styles 6, 5, 10 and 4 among them). **Seen
red** with setting 15 reset with the rest: s053's `CANNON_TIMES`, ours 0
against the print's 2. Before the reset was built all ten parted at state
0 with no note.

**Diff-backed**: the reset set, the kept `CANNON_TIMES`, the four wonder
arms, by the ten prints. **A reading alone**: the semaphore arm; that the
reset stands before the age's draw (the listing's order; s181 and s220
print age 0 from a page's 5, and no take holds a random age under these
rules).

**The ten takes' state 0, with the reset** (all ten parted there before
it): five are whole (s023, s053, s139, s181, s220). Four stop on a
refusal the builder names, none of them the reset's: East Meets West in
a team game (s089, s167), Nile Delta's `make_continents` (s256), a nomad
start (s118). s403 (Australian Outback, quiet) still parts on `units`,
`builds`, `guys`, `leaders`, `cities` and `goods`, unexplained. None
parts on more lines than before.

## 10. The team assignment: a seat on team 5 is dealt one

Item 5391, 2026-12-19. `Game::init_teams@0058ae70`, called by
`init_rules_and_teams` (`:361`) on §8's stream, after the resources'
draws and before the tribes'.

**What a team is.** `info.player[].team` under 4 is one of the four
teams; **5 is a seat that asks to be dealt one**; any other value (4, 6,
7, 8) is a seat on none. The function counts the seated teams, deals each
team-5 seat, **writes the dealt team back to `info.player[].team`**, and
sets `num_sides` and the game's team bit (`semaphore[0] & 0x80`, any
leader with a teammate). Every later question of who is whose ally reads
the row: the diplomacy, the map's sides, `build_game`'s order of empires.

**The deal** (the unranked path, `:362`–`:567`, without the multiplayer
handicap, whose keys take one draw a seat first):

0. **A leader's row** (`:123`–`:129`, item 5414) is the first active slot
   naming it whose `flags & 0x50` is clear, else the last slot naming it.
   **Under team style 3** (`:130`–`:135`, the single-player path) that
   row's team becomes `slot != console->play` ahead of the count: the
   human's 0, every other 1, so no seat is dealt. `console->play` is the
   setup window's local seat (`SetupWin::setup_game`), the `flags & 4` row.
1. `on_team[t]` counts each leader whose row's team is under 4; `max_on`
   is the largest count.
2. The team size: team styles 4, 5 and 6 name 2, 3 and 4, any other
   style `(nations + 1) / 2`; a named size comes down until twice it fits
   in `nations + 1`; and it is never under the largest team seated.
   `nations` is `Game::num_nations`, `info.players + 1` on this path
   (`init_rules_and_teams` `:172`–`:174`), not the rows counted.
3. The teams wanted: `nations` over the size, rounded up.
4. Each team-5 seat, in slot order (`sort@0092d680`, a stable bubble
   over keys that are all 0). While fewer teams are seated than wanted
   the candidate is `r % wanted` (0, undrawn, when one is wanted); once
   enough are seated it is `r & 3`, drawn again while it names an empty
   team. The candidate is refused and the pick repeated while its team
   is full, or while it is one of the largest and the count of largest
   teams is under the teams wanted. That count then steps up, or falls
   back to 1 once it reached the teams wanted. Every draw is
   `Random::get(0, 0xffff)`.

**Built**: `sim::cities::random_team::init_teams`, and `from_lobby`'s
block ahead of the map, which takes the first walk where the age's and
the style's draws left it (`set_map::first_walk`, `docs/MAPGEN.md` §38),
walks the resources' draws, rewrites and deals under every team style,
and hands every later reader of a `PLAYER` row the team the function
leaves; the tribes' roll takes the stream behind the deal's draws, and
`unrolled_rows` reads it where the trace's first `init_tribes` draw
stands (item 5414).

**How it was established.** The survey (`tools/survey.py`,
`~/ron-survey/1223/`) writes its free-for-alls as seat `s` on team `s`,
so every one of six or more seats holds a seat on team 5, and none of
five. Over the taken games whose start said nothing else and whose age
is fixed, a free-for-all of five or more seats parted on state 0 on many
lines in 16 of 17; every other shape in 7 of 89.

- **The value diff**: s019 (six seats, seed 12345), state 0, the cities
  line, `x, y`: record 3 ours (7008, 37728), original (18528, 13152);
  record 2 ours (22368, 60768), original (7008, 37728) — the same cells
  dealt to other seats, as a team game deals them. Four teams of one are
  seated and two wanted, so seat 5's team is one draw, `7235 & 3 = 3`.
- **The takes**: all twenty free-for-alls of six or more seats pass
  state 0 (every one parted there before): s047 s054 s214 s402 s491
  whole to the end; s019 4306, s041 1076, s074 3683, s110 19971, s121
  1676, s128 1076, s159 2913, s169 1476, s182 9676, s187 17137, s198
  551, s205 209, s255 161, s360 102, s432 2683. Of the seventeen, 16
  whole on state 0, from 1, by the deal alone; the five-seat ones are
  not its: s093 377, s286 1947, and s023, which §9's reset takes off
  state 0 (4305), so on the merged tree the seventeen read 17.

**Diff-backed**: team 5 as the dealt seat and 4, 6, 7 as none; the deal
once four teams are seated (`r & 3`, one draw); its place on the stream
behind the resources' draws (s041 s074 s121 s169 s205 play a spread row:
their draw is the stream's seventh, 39849, and `39849 & 3 = 1` where the first names 3) and behind the age's
(s110 s198 s255 s432: the second draw, `31442 & 3 = 2`); the dealt team reaching the diplomacy and the
order of empires (state 0 whole on every line).

**Team style 3, against the original's print** (item 5414): the survey's
ten style-3 lobbies, each draft's `PLAYER` teams (`drafts/<id>.rcx`)
against the `GAMEINFO` the original printed at its take's start
(`takes/<id>/map-*/gamelog_p.txt`), the human in slot 0: six asked
otherwise than the original kept. s037 asked 0 1 2 3 4 5 6 7, the
original 0 1 1 1 1 1 1 1, ours (rewrite) the same; s095 asked 0 1 0 1 2
3 2 3, s403 0 1 0 1 2 3 2, s243 0 1 0 1 0 1, s062 and s209 0 1 0; each
printed 0 then 1s. s024 s157 s173 s659 asked 0 1 and kept it. The ten
are `random_team::tests::team_style_three_is_the_console_against_the_rest`.
No game moved: no capture in the Logs archive prints team style 3 (its
649 start dumps are all style 1; the rest 0, 1 or 12), and every start
dump's rows are `PLAYERS + 1`, one a leader, flags 7 or 1, the human in
slot 0, so neither the row's choice nor `nations` moves one.

**A reading alone**: every arm the survey's one shape does not enter —
`r % wanted` while teams are missing, the redraw on an empty team, both
refusals, the count of largest teams and its fall back to 1, the team
size under styles 4, 5 and 6, two rows of one leader and the flags
that choose between them, `nations` as `PLAYERS + 1` where the rows
disagree, more than one dealt seat (and so the sort's order), and that
the tribes' roll follows the deal.

**Not established**: ~~team style 3's rewrite~~ (built and checked
against the original's print, item 5414, above); the multiplayer path's
skip of it (`semaphore[0] & 4`, no lobby field); a leader active with no
active slot naming it (the scan's index stays 0); the ranked path; the multiplayer handicap's keys; `num_sides` and the team
bit as fields (nothing here writes them: ours derives sides from the
teams).

**Kill conditions.** A free-for-all of six or more seats whose state 0
parts on cities' `x, y` again (the deal named another team); a lobby
with two team-5 seats that parts there (the order, or an arm above).
