# Leaders: the record's held-out leaves

This document specifies the leaves of the leader record (`LeaderData`) that
the leaders line of the sync checksum is held out on
(`docs/CHECKSUM.md` §20; `LEADERS_HELD_OUT` in
`crates/rondata/src/diff/checksum_lines.rs`). Each is a counter, a stamp, a
mark or a computed value that a plain game moves and that the crate does not
hold yet. It is written for the builder who ports them. Each section names
the leaves it covers, the rule, where in `crates/sim` the event already
lives, how the rule was established and how confident it is, and what is not
established.

**Section numbers are an API.** They are the family numbers of
`docs/audit/2026-11-11-item-4152/README.md`, fixed before any reading
began, so a section keeps its number whatever order the sections land in. A
family with no section yet is one whose adjudication has not landed. `explored`
belongs to the fog and is lane 4153's port; it has no section here.

**How it was established, for every section.** Item 4152 (`docs/DECISIONS.md`
entry 124) ran three independent readings per family, all from the decompile
export and the executable's listing:

1. a first reading, `<slug>-reading.md`;
2. a blind second reading, `<slug>-second.md`. Its reader had the leaf names
   and the export, and not the first reading or §20's writer list;
3. an adjudication, `<slug>-verdicts.md`, which settles every disagreement
   back to the decompiled function or the listing, with the deciding line.

The files are under `docs/audit/2026-11-11-item-4152/`, and each section is
written from its family's verdicts alone. ~~**No diff backs any rule here
yet.**~~ Since items 4154 and 4162 a diff backs the leaves the census below
names as compared; each section's coverage says which. Where a kept dump
was consulted otherwise, the section says so, and treats that value as a
witness, not a pinned diff.

**The census: which leaves a diff can back** (item 4162, step I of 4159).
Every leaf of `LEADERS_HELD_OUT` as it stood at 98 names, plus `att`, was
looked up in the level-9 `LEADERDATA` record of the 1,128 scored kept
dumps that print it (`~/ron-data/…/Logs`; the 20 held-out battery dumps
are not counted, DECISIONS 61 §6). The table is `diff::leader`'s
`CENSUS`, and `the_census_split_is_the_record_s_own` asserts the split on
run647's start record. Of the 98:

- **25 are not printed** by `LeaderData::log_data`, so only the checksum
  line can back them: `cannon_time`, `forts_built`, `give_att_disabled`,
  the four `incoming*`, `last_building_finished`, `last_unit_finished`,
  the eleven `score_*` parts, `tribute_received`, `tribute_sent`,
  `units_bribed`, `wonders_built`, `wonders_held`. No other printed key
  carries them.
- **73 are printed** (72 under their own name or `name[scan]`; `tech.ptr`
  as the `bits 806` mask). Before this item `diff::leader::theirs` parsed
  **none** of them: a key nothing parses cannot part. Of the 73, 56 move
  (nonzero or changing between blocks in at least one scored dump),
  `multi_diff` holds one nonzero value per dump and never changes, and 16
  are quiet everywhere — `blacken`, `broke_alliance`, `counteroffer`,
  `ctw_hero_stamp`, `good_deeds`, `handicap`, `hire_stamp`, `hire_who`,
  `last_spoke`, `made_peace`, `misery`, `nukes_launched`, `repair_stamp`,
  `scholar_militia`, `tribute_demanded`, `tributes`. A quiet leaf's
  agreement is a reading's claim the dump cannot falsify.

Item 4162 made `theirs` read `att`, `pop_issues`, `misery`, `city_name`,
`handicap`, `multi_diff` and `anti_att` (the record's one float, as `%f`
millionths), and `rows` compare them (all but `pop_issues`, which `rows`
read from item 4159's second residue on, §12.6). Item 4167 (step II) made `theirs`
read `fort_mark`, `oil_well_mark`, `supply_mark`, `senates_built`,
`scholar_militia` and the six `*_queued`, and `rows` compare them (§13.5,
§14.5). Item 4176 (step III) made `theirs` read the damage path's
fourteen printed leaves — the four counters, the three victim stamp rows
(eight cells each), `ctw_hero_stamp`, the three attrition stamps,
`repair_stamp`, `missiles_used` and `nukes_launched` — and `rows` compare
them (§2.5, §4.5, §5.5, §15.5). Item 4177 (step IV) made `theirs` read
the thirteen combat rates, and `rows` compare them (§3.5). Item 4185
(step V) made `theirs` read the end of the game's six and the lost
capital's three, and `rows` compare them (§10.5, §11): seven agree on every
dump and move there, and leave `LEADERS_HELD_OUT` (68 → 61). Item 4187
(step VI) made `theirs` read `score`, `territory_high`, `high_buildings`,
`num_buildings`, `reg_terr` and the `tech` mask, and `rows` compare them
(§17–§20): twelve leaves leave `LEADERS_HELD_OUT` (61 → 49), four printed
ones by entry 128 §3 (`tech.ptr`, `reg_terr`, `territory_high`, and
`high_buildings` on transfer) and eight unprinted ones by entry 129 §5.
Item 4189 replayed the human's quit on a window's closing block where the
capture's trace dates it and ported `Game::check_victory`, and
`defeat_type` and `victory_type` agree on every dump and leave (49 → 47;
§10.2, §10.5).

**The transfer harness** (item 4159's step T; `docs/DECISIONS.md` entry
128 §3; `rondata::diff::transfer`). A held leaf that parts only beside a
parent leaves `LEADERS_HELD_OUT` when the crate's own step, run on the
original's printed inputs on one record, gives the original's printed leaf
on the next, on every consecutive pair of one leader's records the kept
dumps hold. Over the 910 scored dumps that print the level-9 record (the
held-out battery's not opened), the harness runs the bins' routing and zero
test on `num_queued`'s moves (§14), the crate's `SupplyList` on the units'
own `supply` records (§13), and `Rates::fold` on the printed averages with
the window's count read off the total's step (§3). Released: `stable_queued`,
`factory_queued`, `air_queued`, `supply_mark`, `average_kill_rate`. The
pairs, moving pairs and partings are pinned per leaf (`PINNED`), and each
step bent parts on a named pair (`the_bent_steps_part_on_a_named_pair`).
A pair touching a repeated frame label (run27's and run29's 15101) is not
a step's pair and is not counted.

**The packets** (item 4188, step P; `docs/DECISIONS.md` entry 129 §5;
`docs/CHECKSUM.md` §23). The leaders line is compared leaf by leaf on 107
packets, 226 walked leaders. **No leaf leaves `LEADERS_HELD_OUT`** (61):
every held-out leaf but `tech.ptr` is unheld, so it has no value to agree,
and `tech.ptr` parts on all 226. Of the unprinted ones, theirs is nonzero
somewhere for `last_building_finished`, `last_unit_finished`, the score and
nine of its parts (every slot for `score`, `score_buildings`,
`score_economy`, `score_territory`); `incoming*`, `score_explored`,
`score_pop`, `tribute_received` and `tribute_sent` are zero on every
packet, so 129 §5 cannot release them even once held: no packet moves
them. The packets corrected two leaves the line already held,
`mil_trainers`' elements (object numbers) and the `SimpleArray<int>`
sizes (capacity in tens), and pinned the leaves still parting outside the
list (`cities_built`, `aggression`, `leader_flags`, `resources_controlled`,
`reg_unpack_merch` and ten more; `docs/CHECKSUM.md` §23.4). ~~No leaf
leaves `LEADERS_HELD_OUT` on the packets.~~ **Item 4187 released eight
there** (`PACKET_RELEASED`, each agreeing on all 226 leaders and off its
seated image on a named one): `last_building_finished`,
`last_unit_finished`, and six of the score's parts (§18.5, §19). Two fixes
made them agree: the harness's dump seat activated a start's buildings
counted where the original's frame-0 arm does not (§19), and the start's
building pass set the Senate's bit (§17.4a). `score_explored` and
`score_pop` agree and are zero on every packet; `score_units`,
`score_units_2` and `score_combat` part (parked 4187a). **Item 4159's
frozen scan released `score_explored`, `score_pop` and `last_spoke`**
(entry 131 §1's second way out; §7.5, §18.5): every store the executable
makes to each writes 0. **Item 4159's second residue released
`barracks_queued`, `combat_queued` and `pop_issues`** (entry 131 §1's first
way; §12.6, §14.5): a probe of every leader-record parting over the whole
`diff::` suite finds none for the three, and emitted, each agrees on all
226 packet leaders and moves there. **Its ninth residue released the
thirteen combat leaves** the same way (§2.5, §3.5): `units_killed`,
`units_lost` and the eleven rates the line emitted unheld, once run1075's
window, the only one that parted them, stopped parting (23 → 10).

**Conventions.** A function is cited as `Name (00xxxxxx)`. An offset is a
`LeaderData` offset. `Leader` holds `LeaderData` at offset 0 and adds 8 bytes
at the end (the vbtable pointer at +0x6ee4), so a `Leader*`'s `field_0xNN` is
the leaf at +NN. The leaders array's slot `i` sits at `0xe3a390 + i·0x6eec`.
Every value is an integer at the original's own scale, a frame is a sim
frame, and division truncates toward zero unless a section says otherwise.

**Three facts several sections share**, each established by more than one
family's adjudication:

- **Dead bodies, live inlined copies.** Nothing calls `Leader::process
  (006b88b0)`, the four `Leader::inc_*_event`, `Leader::calc_misery
  (006cdff0)` or `Leader::process_taunts (006b8ba0)`. Their stores run as
  inlined copies in `Leaders::process_all (006ed2a0)`, `Object::do_damage
  (0064a480)`, `Object::take_damage (00652020)` and the spells. A port hooks
  the live site, never the named function.
- **The bulk writers.** `Leaders::clear (006ed5d0)`, and `Leader::init
  (006e3930)` when its tribe argument is negative (the `Leaders::init` path),
  memset `[+0, +0x6929)`. `LeaderData::walk_data (006d6750)` restores
  `[+0x8, +0x692a)` raw when a save loads. The sections list these only
  where they matter.
- **The register-relative trap below +0x200.** A displacement there cannot
  be told from another record's. Each family's writers were attributed by
  the base register's type, and the false hits are named in the readings.

## 1. The city-name counter

### 1.1 Leaves

- `city_name`, +0x40c, `int`. A plain count with no scale. Slot `i` sits at
  `0xe3a79c + i·0x6eec`.

### 1.2 The rule

**Writers.** Two value stores, both in `City::generate_name (00735c90)`: the
step `+= 1` on the winner slot (listing 73614a) and the `= 1` on the owner's
own slot (7362d2). One explicit clear to 0 in `Leader::init (006e3930)`
(6e3b14). The three bulk writers of the header: `Leader::init`'s memset when
its tribe argument is negative (redundant with the explicit clear),
`Leaders::clear (006ed5d0)` (called from `Game::close (00594b80)` and
`Game::run_oos_recovery (005869e0)`, so never a reset inside play), and
`LeaderData::walk_data (006d6750)` when a save game loads. There is no
whole-record copy, and no other writer.

**The event.** `generate_name`'s only caller is `City::init`, and only when
its fourth argument is 0. That argument comes unchanged through
`Cities::init_city` from the first argument of `Build::activate`, in its city
branch (`Build+8 & 0x20`). So the counter steps on a city's activation with
first argument 0, and never with 1. The callers of `activate` that reach a
city:

- `Setup::build_cities (005ab910)` activates the start city with `(0,0,0)`
  when the game's `starting_town` option is set and `leader_flags2 & 0x80` is
  clear. Steps.
- A city completed by construction. Steps.
- `Cities::capture_city (00733380)` pushes `(0,1,1)`: capture and
  `switch_teams`. No step.
- `Wall::do_construct (006434d0)` pushes `(0,1,1)`. No step.
- `check_capture`, `defeat_by`, `find_buildings` and `cast_bribe` reach
  `activate` only on non-city buildings; `cast_bribe`'s city arm either calls
  `capture_city` or refunds and returns.
- `Leader::produce_building` reaches `activate` only at frame 0, and its
  Setup callers push no city type (none of VILLAGE 0x19e, TOWN 0x19f,
  METROPOLIS 0x1a0, FORBIDDENCITY 0x213).

**Exemptions (no step), in the order tested:**

1. The city's building `is(FORBIDDENCITY 0x213)`.
2. The game is Conquer the World (`semaphore[2] & 2`) **and** the owner's
   tribe is not barbarian (`Tribe +0x58`). Barbarians under CtW do step.
3. The tribe's cities element is missing, or its list is empty.

**The step.** Let `own` be the city's owner and `T = tribe[own]`.

- Over slots `k` in `0..8` (never 8 or 9, unrolled), with `tribe[k] == T`,
  find the largest `city_name[k]`; the comparison is strict `>`, starting
  from -1, so a tie keeps the lowest `k`. No liveness test: the scan reads
  `tribe` (+0xc) and `city_name` alone.
- `winner = k` if that largest value is `> 0`, else `winner = own`. An unused
  slot's `city_name` stays 0, so it can never be the winner.
- `prev = city_name[own]`, read before the step.
- `city_name[winner] += 1`; `n` = the winner's new value.

**The second store.** With `L` the length of the tribe's city list:

    if n < L and (n <= 1 or prev == 0) and city_name[own] == 0:
        city_name[own] = 1

The tests are signed. When the winner is `own`, `city_name[own]` is at least
1 after the step, so the store fires only when a tribe-mate took the step and
`own` had never named a city. When `n >= L`, the name is the tribe name with
a numbered suffix and no second store runs.

**The name** (item 4418; the rule item 4416 read at the listing,
736150–7362fe). After the step, with `n`, `prev`, `L` as above, `m` the
slots of `0..8` whose tribe is `T` and the separator
`loc_str_array_orig +0x15e0` (one space):

1. `n >= L`: `Tribe::name + " " + (n + 1)`.
2. `n <= 1` or `prev == 0`: `idx = 1 +` the slots `k < own` with tribe `T`.
3. otherwise: `M = L − m + 1`, `x = (T + world->seed) mod M + 1` (signed
   `idivl`), then `x ^= 0x170` when odd, `x >>= 1` (`sarl`), repeated,
   rejecting `x >= M` and stopping on the `(n − 1)`th value kept;
   `idx = x + m`.
4. `idx > L`: `Tribe::name + " " + (idx + 1)`; else the `idx`th `<CITY>`.

Exemption 1 names the city its type's name (`type +0x74`), exemption 2 by
`ConquestGame::get_city_name` from frame 1, exemption 3 by `Tribe::name`.
The LFSR is the maximal 8-bit polynomial; its loop ends whenever `M >= 2`
and never at `M = 1`.

**Reset.** `Leader::init` alone, at game setup. `Setup::build_game` runs it
for each live slot (`leader_flags & 1`) before it reaches `build_cities`
through `build_empire`, so the start city's step lands on a zeroed count.
Nothing decrements it, and nothing folds it per frame. `ScenarioRead::
load_leader_chunk` calls `Leader::init` on every branch and drops a saved
value; a save game restores it raw through `walk_data`.

**Readers.** `generate_name` (the step itself and the name choice);
`log_data` (key `city_name`); `save_leaders_chunk` (9a791e); and the
sync checksum and the save game through `walk_data`
(`CheckSums::check_one_leader` walks `leaders.list + slot`). No reader
outside naming changes a decision.

### 1.3 In the crate

- **No counter today.** The event is `Sim::activate`
  (`crates/sim/src/cities/city.rs:2420`) calling `Sim::init_city` (`:451`) at
  `:2509`, inside the `building_is_city` branch; `activate`'s `captured`
  argument is the original's first argument. `init_city`'s only caller is
  `:2509`. The start city enters through `crates/sim/src/setup.rs:94`. Every
  `activate(.., true, ..)` outside tests is
  `crates/sim/src/cities/capture_view.rs:236`, which must not step.
- **Trap: the FORBIDDENCITY exemption is load-bearing.** The crate's
  `building_is_city` is true for FORBIDDENCITY (`city.rs:333-336`, where
  `flags & 0x20` is `is(VILLAGE)`; `crates/sim/src/vision.rs:977-980`), so a
  completed Forbidden City runs the city branch. The port must exempt it by
  type, not trust the branch.
- ~~**No city-name list in the crate.**~~ Since item 4418 the data layer
  carries each tribe file's `<CITIES>` (`rondata::TribeDef::cities` into
  `sim::tech::Tribe::cities`), and `leaders::words::founding_name` is the
  step, the guard and the name together, writing `City +0x90` where a
  rename writes (`Sim::city_name`). A tribe whose list was never loaded (a
  hand-built tree) steps as before and names nothing. Neither exempt name
  (the type's, the campaign's) is carried: those cities stay unnamed.
- **Unrelated:** `crates/sim/src/ai/ai_host.rs:445 city_name` is a synthetic
  AI label.
- **Checksum.** The leaf is `crates/sim/src/checksum/leaders.rs:98`. The held
  arm goes beside `city_mark` (`leaders.rs:1020-1033`). The port drops
  `("city_name (unheld)", 2)` at
  `crates/rondata/src/diff/checksum_lines.rs:1772` from 2 to 0 on the run-1562
  record. The verdicts give no `LEADERS_HELD_OUT` figure.

### 1.4 Reached by a plain game

A skirmish against the computer reaches the start city (when `starting_town`
is on), every city completed by construction, and a completed Forbidden City
(the exempt path). Capture reaches `activate` but never steps. The tribe-shared
winner and the `= 1` store need two leaders of one nation. Exemption 2 sits
behind Conquer the World. Exemption 3 needs a tribe with a missing or empty
city list, and is taken as unreached under the assumption in 1.3. `Leaders::clear` runs at game close
and in multiplayer out-of-sync recovery.

### 1.5 How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/city-name-*.md`); ~~no diff backs it
yet.~~ Since item 4162 a diff backs `city_name`: the record diff
(`diff::leader::rows` against `theirs`) compares it on every scored dump
that prints the record, and the leaders checksum line holds it on run
1562's frame 91 (1 against 1 on both leaders). The tribe-shared winner is
backed only where a kept dump seats two slots of one tribe.

Verdicts: 41 confirmed, 3 corrected, 1 open, plus one new finding (the
crate's FORBIDDENCITY exemption is load-bearing). None of the corrections
changed a rule: the count of absolute `0xe3a79c` sites (8, the same two
stores), the count of `Leader::init` call sites in `ScenarioRead::
load_leader_chunk` (6), and "unused slots have tribe -1" (the dump shows
slots 8 and 9 at tribe 0; they sit outside the scan and cannot win).

Confidence is high on the writers (both nets swept, the bulk writers read)
and high on the step and its predicate (listing 735ff3-7362d2, both readings
agreeing). Gate (a)'s reach in a plain game is medium: it rests on the
crate's ratified `is(VILLAGE)` reading for FORBIDDENCITY.

**Witness, not a pinned diff.** Run 1562's frame-91 `@dumpall`
(`gamelog-run1562-greatlakes-playback-of-minted-packet-91.txt`) logs slot 0
(tribe 4) and slot 1 (tribe 11) at `city_name 1` (lines 817145, 829402), and
slots 8 and 9 at 0. Two distinct tribes, each with `starting_town` on, each
stepped once for its start city: the rule's distinct-tribe path, with no
frame-0 AI placement and no double step. The crate emits 0 for both. The
tribe-shared winner and the `= 1` store rest on the listing alone.

### 1.6 Not established

- **A computer player placing a city at frame 0** through `Leader::make_this
  (006c94f0)` (called only from `make_stuff` and `plan_strategy`) and
  `produce_building`. Open, bounded by run 1562, which shows none by frame
  91. A capture with a computer player whose `city_name` exceeds its city
  count at frame 1 would settle it.
- **The tribe-shared path** (winner a tribe-mate, the `= 1` store). A
  capture with two leaders of one nation, diffed on this leaf, would make it
  a diff.
- **Whether `starting_town` is on by default in the lobby.** A capture of a
  default lobby, or a reading of the option's default, settles it.
- **The type predicate that sets the city flag on FORBIDDENCITY**
  (`SubObject::init (00662300)`) was not re-derived; it is taken from the
  crate's ratified reading. A diff of a completed Forbidden City on this leaf
  would back the exemption directly.
- ~~**`L` per tribe** is not in the crate.~~ Carried since item 4418 (§1.3).
  **A diff backs the name** (`CITY_NAMES_SCORE` 521 of 521 on 107
  packets, `rondata::diff::checksum_lines::packets::city_names`): arm 2 on
  every capital, the Galois arm on the 94 packet slots holding two cities
  or more. Not reached by any packet: arms 1 and 4 (the numbered suffix),
  the three exemptions, and two slots of one tribe (the tribe-shared
  winner's name). The trim of a `<CITY>` text rests on MSXML's `text`
  and on the six `Huaraz` rows that part without it.

## 2. The kill, loss and raze counters

### 2.1 Leaves

- `units_killed`, +0x80c, int.
- `units_lost`, +0x810, int.
- `buildings_razed`, +0x818, int.
- `buildings_lost`, +0x81c, int.

### 2.2 The rule

All four step by +1, never decrement, and no sim decision reads them.
Their readers are `LeaderData::log_data (006e5110)`, the end-of-game chart
(`AchieveChartPane::set_chart_data`), the checksum walk, and for the two
unit leaves `num_units_killed` / `num_units_lost` and an end-of-game Steam
stat. **Reset**: 0 at `Leader::reset_score (006e37f0)` (every live slot at
`Setup::build_game`, and in `Leader::init`); the bulk memsets, plus
`Leader::close (006b7f80)`, which also memsets `[+0, +0x6929)`; restored by
a load.

**"A countable unit death"**, the test the unit leaves share, is
`Object::take_damage (00652020)` reaching its death branch on a struck
figure that is:

1. not a building (vslot `+0x1c` answers 0);
2. its squad's captain (vslot `+0xe8`);
3. alone: `curr_uber_size(0) == 1`, no live `o_down` follower;
4. not a decoy (`unit_masks (+0x68) & 1` clear).

A non-captain figure fails test 2 and counts nothing, so a squad counts
once, at its last figure. The unit test (vslot `+0x18`) also answers 1 on
`Animal`, and there is no animal exemption to add. No plain-game
`take_damage` strikes an animal: gaia owns them from a slot ≥ 8, and
`valid_target_const` refuses `who > 7`.

**`units_lost`.** One writer, `take_damage`: on a countable unit death,
`units_lost[victim's player] += 1`. The store comes before the attacker
test, and `param_3` and `param_5` do not enter, so a death with no killer
counts: attrition (`Unit::suffer_attrition (005e1a10)` strikes through
vslot `+0x16c`), wall decay, triggers. Spell kills, `Object::disband` and
a direct `die` do not count it.

**`units_killed`.** Three writers:

- `take_damage`, on a countable unit death, and only when the call
  carries an attacker object (`param_7 >= 0`):
  `units_killed[param_8] += 1`, where `param_8` is the attacker's player.
  There is no ally, self or ownership test before the store. The `is_ally`
  test after it picks only the sign of `score_combat` (+0x44). Beside the
  store it also steps victim `+0xa58` and `leaders[param_8] +0xa5a`.
- `SpellType::cast_sabotage (006720e0)`, unit arm (a Sniper or Commando
  kill). The target must be live (`flags(+8) & 1`; otherwise the mana is
  refunded and the cast returns), and the inner test is a unit (`+0x18`),
  not a building, captain, alone, not a decoy. If it passes:
  `units_killed[caster] += 1`, target `+0xa58` and caster `+0xa5a` step,
  and `score_combat[caster] += cost / 5`. Either way the target then dies
  through vslot `+0x158` directly (dtype 3 with objmask `0x200000`, else
  2), so the victim's `units_lost` does not step.
- `SpellType::cast_counterintel (00673740)`. A non-captain target is
  replaced by its captain (`+0xe4`). The gate: the target's player is not
  the caster, not `leaders[caster].who` (+0x8), and not mutually allied
  (`diplos (+0x74) == 2` both ways). Inside the gate, if the target is a
  countable unit (unit, captain, alone, not a decoy),
  `units_killed[caster] += 1` and `score_combat` steps. Nothing else of
  this family steps: no `+0xa58`, `+0xa5a` or `units_lost`. Then
  `die(2, -1, 0)` runs inside the gate, whatever the inner test said.
  Outside the gate there is no die.

The caster's player reaches counterintel through `SpellType::cast
(00676ce0)`'s third argument.

**`take_damage`'s return**, which the raze writers test: 0 when the
target is still alive or is a clamped city building; 1 from the
site-abandon disband; 1 after `die` (vslot `+0x158`) when the dead
object was not a decoy; 2 after the decoy-overflow arm.

**`buildings_razed`.** Two writers:

- `Object::do_damage (0064a480)`: when its `take_damage` call returns
  non-zero and the target is a building (`+0x1c`),
  `buildings_razed[this's player] += 1`. There is no owner or ally test,
  so razing an ally's or one's own building counts. The later `is_ally`
  picks the sign of `score_combat`, floored at 0 on the minus side. On a
  unit kill `do_damage` returns before this. `this` is the shooter:
  `Ammo::do_damage (00678060)` passes the ammo's recorded shooter, and
  `Nuke::do_damage (0092bc80)` passes the object the nuke effect records.
- `cast_sabotage`, building arm:
  `take_damage(dmg, 0, 3, -1, 1, 0x55555555, -1, -1, 0)` on the building
  itself (`Build`'s vslot `+0xac` returns `this`), with
  `dmg = max(+0x114 / 2, the type-indexed floor)`. A non-zero return gives
  `buildings_razed[caster] += 1`.

On a building, "non-zero" is either:

- **death**: accumulated damage ≥ hits, and not a city building. A city
  is clamped and returns 0, for every caller, because the clamp is not
  under the `param_5 == 0` block; or
- **the site-abandon disband**, which needs all four of:
  - unfinished: vslot `+0x4c` = `WallData::is_active (00472350)` =
    `flags & 4`, clear;
  - the owner is a computer player (`leader_flags & 4` clear);
  - `hits(0) ≤ 2·damage`;
  - `build_masks (+0x60) & 0x2000`, whose only writer is
    `Leader::check_orphaned_buildings (006c9f20)`.

  The disband returns 1. It credits a raze while the owner's
  `buildings_lost` does not step.

**`buildings_lost`.** One writer, `take_damage`: when a building or wall
segment (`+0x1c` non-zero) reaches the death branch,
`buildings_lost[owner] += 1`, then `ScenarioData::last_razed[who] = o`,
then straight to `die`. There is no attacker test and no `param_5` test,
so combat, sabotage, triggers and border decay all count. Border decay is
`Wall::process (00640450)` striking
`take_damage(8, 0, 1, -1, 1, 0x55555555, -1, -1, …)` on a started building
that stands on another, non-allied player's tile. It reaches every
building, not only walls: `Build::process` calls `Wall::process` directly.
Not counted:

- a finished city building (clamped);
- the site-abandon disband;
- `Wall::process`'s disband of an unstarted site;
- `Object::disband` and a direct `die`.

So, summed over players, `units_lost ≠ units_killed` (attackerless
deaths, spell kills) and `buildings_lost ≠ buildings_razed` (abandon
disbands, attackerless decay).

### 2.3 In the crate

**Since item 4176 all four are held** (`sim::leaders::tallies`), at the
sites below: `take_damage_typed`'s and `die_by_attrition`'s countable
death, the Sniper's, Commando's and counterintel's kill, `do_damage`'s
and sabotage's raze, and `damage_building`'s death. ~~The site-abandon
disband is still absent.~~ Item 4914 built the site-abandon disband
(`damage_building`, `docs/RECGAME.md` §17.2): it answers `Taken::Died`
without `die`, so the caller's raze credit runs and `buildings_lost` does
not step. What follows is the map as it stood before.

~~None of the four is held.~~ Each exists only as a checksum name
(`crates/sim/src/checksum/leaders.rs:157-161`), and each is `(unheld)`,
count 2, in `LEADERS_HELD_OUT`
(`crates/rondata/src/diff/checksum_lines.rs:1769, 1770, 1847, 1848`). A
port gives each a value arm and removes its four entries. The sites, all
in `crates/sim/src/combat/fight/delivery.rs` unless named:

- **`take_damage` unit deaths**: `Sim::take_damage_typed` (`:469`), its
  `Taken::Died` arm (`:537`), gated on `alone` (`:515`,
  `takes_remainder_share` in `units/store.rs:667`, the same captain ∧
  size-1 test) and `!decoy` (`:530`), before `close_count`.
  - `units_lost` goes to the struck unit's owner, with no attacker test.
  - `units_killed` goes to `owner_of(_by)` only when `_by` is an object.
    The crate has no `param_7 < 0` notion there, so the
    attacker-present test is the builder's to carry.
- **Attrition deaths**: `Sim::die_by_attrition` (`:844`, called from
  `territory/upkeep.rs:307`) bypasses `take_damage_typed`, so `units_lost`
  goes there too. **Trap**: read the captain/alone/decoy test *before*
  its `relink_squad`.
- **Sniper/Commando**: `Sim::cast_sniper_unit` (`:806`). It needs the
  caster's player, which its `(v, dtype)` signature lacks. It credits
  `units_killed` only, never `units_lost`.
- **Counterintel**: `Sim::cast_counterintel`
  (`crates/sim/src/spells/cast.rs:1031`, SEAM doc at `:1028`). It
  credits `units_killed` only.
- **`do_damage` razes**: `Sim::do_damage_round`'s
  `if let Obj::Building(b) = target { if killed {` block (`:212`). The
  count goes to `owner_of(attacker)`, *before and outside* the plunder's
  unit / non-splash / non-air / non-ally gate.
- **Sabotage razes**: `Sim::cast_sabotage_building` (`:884`). It needs
  the caster's player.
- **Building deaths**: `Sim::damage_building`'s `Taken::Died` arm
  (`:1041`), before `die_building(b)`, for the building's owner. Do not
  put it in `die_building`, which other paths reach. The city clamp
  (`:1025`) returns before the arm. This one function serves:
  - combat (`take_damage_typed`);
  - sabotage (`cast_sabotage_building`);
  - border decay (`cities/city.rs:3128`, from `building_attrition`,
    which rightly serves every building).
- ~~**Absent**: the site-abandon disband. `damage_building` has no `0x2000`
  arm, and the bit itself is a SEAM (`crates/sim/src/ai/ai_make.rs:936`).
  Until both land, the crate under-counts `buildings_razed` and fires
  nothing for those sites.~~ Both carried: the bit since item 4455
  (`docs/AI.md` §2.8), the arm since item 4914.
- `last_razed` is not carried on this path either; it is outside this
  family.

### 2.4 Reached by a plain game

All four, in a skirmish against the computer:

- combat kills and razes;
- attrition and border-decay losses;
- the abandon arm, when a computer's orphaned unfinished site is struck
  to half its hits (computer players run `check_orphaned_buildings`).

Sniper, Commando and counterintel are skirmish units' spells; whether the
computer casts them is unread. The decoy-overflow self-credit (§2.5) needs
a scenario.

### 2.5 How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/kills-*.md`). ~~no diff backs it yet.~~
**Since item 4176 the record diff backs all four** on every scored dump
that prints the record: `buildings_razed` and `buildings_lost` agree on
every one (run1147b's who 1 razes 6 = 6 by block 4376, and a port with
`do_damage`'s raze removed parts there, ours 0), and `units_killed` and
`units_lost` agree everywhere ~~but run1075's garrison window, where both
part only beside the units' own hits (block 2247, who 1 killed ours 15
theirs 16; 2386, who 0 ours 2 theirs 1)~~: **since item 4159's eighth
residue run1075 parts neither**, and its ninth probed every
leader-record parting over the whole `diff::` suite and found none, and
put both on the leaders line, each agreeing on all 226 packet leaders and
off zero there (`packets::PACKET_RELEASED`). The spell writers and the
abandon arm are not exercised by any kept dump, and rest on the readings.
High confidence: every store and every test was settled at a listing
instruction.

The listing net found exactly 11 absolute sites (7 `incl` stores, 4
loads), no slot-biased forms, and only `reset_score` among the 140
register-relative stores to these offsets. `take_damage`'s callers through
vslot `+0x16c` are eight, and no vtable overrides that slot.

| leaf | confirmed / corrected / open |
|---|---|
| `units_killed` | 22 / 1 / 0 |
| `units_lost` | 12 / 0 / 0 |
| `buildings_razed` | 15 / 1 / 0 |
| `buildings_lost` | 13 / 0 / 0 |

Corrections that changed a rule:

- **The decoy-overflow self-credit is unreachable in a plain game.**
  After `die`, a decoy figure with whole points past its share strikes
  its captain with `param_8` = its own player. But
  `SpellType::cast_create_decoy (00674370)` sets `unit_masks |= 1` on
  every figure of the new squad, so the captain fails test 4 and nothing
  counts. The only other writer of that bit is the scenario unit loader
  (`ScenarioRead::load_unit_chunk`), so a mixed squad needs a scenario.
- **The abandon arm's vslot `+0x4c` means "finished"** (`flags & 4`), not
  "a city". The arm strikes an *unfinished* building. The city test is a
  different slot pair (`+0x20` and `flags & 0x20`).

Settled where a reading left it open:

- `do_damage`'s `this` from ammo and nukes is the shooter;
- every `Build` reaches `Wall::process`;
- `Build`'s `+0xac` is `this`.

No kept-dump value is cited.

### 2.6 Not established

- **Spell castability upstream.** When a counterintel or sabotage cast
  happens at all: `SpellType::cast`'s pre-check (the call at `0x6763c0`)
  and `is_valid_target`. This decides how often the spell writers fire,
  not what they count. A reading of those two settles it, or a capture
  where a player casts them.
- **Whether the computer casts Sniper, Commando or counterintel** in a
  skirmish. This is unread, and its AI scripts or a capture settle it.
- ~~**No value diff.** The rules rest on readings alone until a port's
  checksum arms meet the leaders line of a kept run.~~ The record diff
  backs all four since item 4176 (§2.5); the leaders line emits the two
  building counters, and the unit pair stays unheld while run1075 parts
  (parked 4176a). run1075 is the only window either parts on (item 4159's
  second residue), and its parent is a staged Battleship's first rounds
  (parked 4159r2a: the original's trace launches 1, 1, 0 rounds on 2058–2060
  where ours launches 3, 2, 3). ~~That parent~~ is closed by item 4159's
  third residue: a turret is born at its rest (`docs/COMBAT.md` §55.3), and
  the launches agree on 2042..2066. The pair still parts on run1075, from
  2392 (who 0 `units_lost` ours 18 theirs 19), past the window's next
  parting on ~~2123 (parked 4159r3a)~~ 2346, the Persian `1/70`'s
  `dest_angle`: item 4159's fourth residue gave four pieces the window
  fired from the figure's square their launch rows (`docs/COMBAT.md`
  §22), and the first blow apart moved from 2124 to 2354. What parts the
  pair on 2392 is not established. ~~The pair still parts on run1075.~~
  The eighth residue's re-push of a failed plan's goal (§3.6) removed the
  window's parent, the ninth found the pair parting nowhere in the
  `diff::` suite, and both are on the leaders line (§2.5).

## 3. The combat rates

## 3.1 Leaves

- `frame_battle`, +0xa4c, `int`. A frame number; 0 means never.
- `average_death_rate` +0xa50, `average_kill_rate` +0xa52,
  `average_damage_rate` +0xa54, `average_hit_rate` +0xa56, `ushort`.
- `deaths_current_frame` +0xa58, `kills_current_frame` +0xa5a,
  `hits_current_frame` +0xa5c, `damage_current_frame` +0xa5e, `ushort`.
- `deaths_fifteen_seconds` +0xa60, `kills_fifteen_seconds` +0xa62,
  `hits_fifteen_seconds` +0xa64, `damage_fifteen_seconds` +0xa66, `ushort`.

Every add below is a 16-bit wrapping add. Slot `i`'s block sits at
`0xe3addc + i·0x6eec`.

## 3.2 The rule

**Writers, complete.** Four event writers feed the `_current_frame` words
and one fold writes everything else. The four `Leader::inc_*_event` have no
caller; their inlined copies are the live sites. Besides the header's bulk
writers, `Leader::init (006e3930)` zeroes all thirteen by explicit stores.
No other store exists (both offset nets and an absolute sweep).

**W1, the blow: `Object::do_damage (0064a480)`.** Exemptions: return if the
blow count argument is `< 1`, or if the attacker is a unit and a decoy
(`unit_masks & 1`). Nothing else returns before the store, and there is no
owner, ally or self test.

    s = 5 if is_siege(attacker type) and target is a building or wall else 1
    leaders[attacker.who].hits_current_frame   += s
    leaders[owner(target)].damage_current_frame += s

It counts blows, never hit points. A blow on one's own object adds to the
same leader's hits and damage.

**W2, the structure kill: `do_damage`, after the take.** Before the take,
record `active = target alive (flags & 1) and is_build (a Build, not a Wall)
and active (flags & 4)`. If the take (vslot `+0x16c`) returns non-zero and
the target is a building or wall:

    k = 5 if active else 2
    leaders[attacker.who].kills_current_frame  += k
    leaders[owner(target)].deaths_current_frame += k

No unit, splash, air or ally gate; razing one's own wall counts a kill and a
death to one leader. The take also returns 1 on a **not-dead** path, and W2
counts it: a building or wall that is not active, whose leader lacks
`leader_flags & 4`, with `hits <= 2·damage`, and whose type has flag
`0x2000` at `+0x60`, is disbanded, giving `k = 2`.

**W3, a unit's death: `Object::take_damage (00652020)`.** A dying building or
wall skips these leaves. A dying unit counts only if it is its squad's
captain, the squad's size is 1, and it is not a decoy. Then `+0x810 += 1`
unconditionally, and only if the attacker index argument `param_7 >= 0`:

    leaders[victim.who].deaths_current_frame += 1
    leaders[param_8].kills_current_frame     += 1

`do_damage` passes the attacker's own index and `who`. The other nine
object callers of the take (attrition, `Wall::process`, scenario functions)
pass `-1`, so attrition and scripts count nothing here. The take's tail
re-calls itself only when the dying unit is a **decoy** with positive
overflow `damage - hits` and a captain index `>= 0` other than itself; the
re-call passes the captain's index and the victim's own `who`. If the
overflow kills the captain, the owner gets one death and one kill of its
own.

**W4, the sniper: `SpellType::cast_sabotage (006720e0)`, unit arm.** A dead
target takes the refund and returns. For a target that is a unit, not a
building or wall, a captain, size 1 and not a decoy:

    leaders[param_4 (target owner)].deaths_current_frame += 1
    leaders[param_2 (caster)].kills_current_frame        += 1

(with `+0x80c` and `+0x44 += cost/5` on the caster). The arm then kills the
target by `Unit::die` (vslot `+0x158`), not by a take, so the credit rests
on the predicate alone, and the unit dies whether or not it qualified. The
**building arm writes no leaf of this family**: its stores are `+0x818` and
`+0x44`, and its take passes `-1`.

**W5, the fold: `Leader::process_event_frame (006ec180)`.** `Game::do_frame
(00591ef0)` calls it for slots 0..7 with `leader_flags & 1`, after
`Achieve::capture_data` and before `frame += 1`. It returns unless
`frame % 50 == 0`. Then, in order, for each of the four kinds X (deaths,
kills, hits, damage):

1. `X_fifteen_seconds += X_current_frame` (the raw count).
2. `c = (X_current_frame · 100) mod 2^16`, stored back.
3. `avg = c == 0 ? (avg · 7) >> 3 : (c + avg) >> 1`, unsigned 32-bit on
   zero-extended words, stored as `u16`; the zero test is on the 16-bit
   product. deaths→+0xa50, kills→+0xa52, hits→+0xa56, damage→+0xa54.
4. The console leader's music mood, from `average_hit_rate +
   average_damage_rate` (thresholds 300, 600, and 2000 only when
   `0xecba20 == 2`) and the rivals' non-zero rates. Writes no leaf.
5. The battle test, below.
6. All four `_current_frame` words to 0.

**The battle test.** With `age = leaders[this.who]`'s age (the encrypted
word `data_encrypted->+0xdc ^ 0x62766`, 0-based), `D =
average_death_rate`, `K = average_kill_rate`, zero-extended, all compares
signed `i32`:

    if D + K >= (age + 1)·125 and (frame_battle == 0 or frame - frame_battle >= 1800):
        if D >= K + 10·age + 20:   Achieve::add_event(1 defeat, who, "")
        elif K >= D + 10·age + 20: Achieve::add_event(0 victory, who, "")
        else: nothing (averages untouched)
        on either event: D = K = 64536 (0xfc18); frame_battle = frame

`frame_battle` is the pre-increment frame, a multiple of 50. The sentinel
reads unsigned (every read zero-extends). Over the 36 empty folds of the
lock-out it decays to 525 (`v·7 >> 3`, 36 times). A consequence of the
arithmetic only: past the lock-out, a window with deaths and no kills halves
`D` toward `c` while `K` keeps 7/8, which can record a **victory** (from 525,
three deaths give `D = 412`, `K = 459`, a lead of 47, enough through age 2).

**Resets.** `_current_frame`: every fold frame (step 6), `Leader::init`.
`_fifteen_seconds`: `Leader::init` only, so despite the name each is a
game-long total mod 2^16. Averages: the fold and the battle event.
`frame_battle`: `Leader::init`. A save-game load restores all thirteen raw.

**Readers that change a decision.** `average_death_rate` and
`average_kill_rate` (the battle test); `frame_battle` (the lock-out);
`average_hit_rate` and `average_damage_rate` (music only). `draw_timers`
displays the averages and `deaths`/`kills_current_frame` (×100), never
`hits_current_frame`. `log_data` and the checksum walk read all thirteen.
`Achieve::add_event (007af660)` writes no leaf.

## 3.3 In the crate

Item 4177 holds all thirteen in `crate::leaders::rates` (one `Rates` a slot
in `LeadersState`; `Sim::leader_rate_leaf` answers each by its own name,
since the averages' order is death, kill, **damage**, hit where the other
rows are death, kill, hit, damage). The words are `u16` and every add a
`wrapping_add`; `frame_battle` is the `int`.

- **W1**: `Sim::note_blow`, in `Sim::do_damage_round`
  (`crates/sim/src/combat/fight/delivery.rs`) after the decoy return and
  ahead of `treaty_on`. `s = 5` when the attacker is a unit whose type
  `is_siege_unit` (vslot `+0x10c`) and the target an `Obj::Building`.
  **The `struck` trap stands**: the crate's `!self.struck(target)` return
  still precedes it (3.6).
- **W2**: `note_rate_kill(who, hit_who, 5 | 2)` beside `note_raze` in the
  `killed` block, with `active` read before the take (`alive && active`).
  The crate has no wall object (every `Obj::Building` is a Build proper),
  and `damage_building` has no disband arm, so the `k = 2` disband is not
  carried (3.6).
- **W3**: beside `note_unit_death` in `take_damage_typed`'s countable death;
  the decoy tail credits the owner itself, as the original does.
- **W4**: in `cast_sniper_unit`, on the countable predicate, the caster's
  kill and the **target's owner's** death. `cast_sabotage_building` writes
  none of the family (its SEAM is corrected).
- **W5**: `Sim::fold_rates` in `Sim::tick`, after `refresh_site_hits` and
  before `self.frame += 1`, for slots `0..min(seated, 8)`, the age off
  `tech[who].ages`. `Achieve::add_event` is unported and writes no leaf.
- **Checksum**: all thirteen are emitted on the leaders line:
  `frame_battle` since item 4177, `average_kill_rate` since step T, the
  other eleven since item 4159's ninth residue (3.5). Until then those
  eleven were emitted unheld (`rates::RATES_OFF_THE_LINE`, removed).

## 3.4 Reached by a plain game

A skirmish against the computer reaches W1 on every blow, W2 on every
structure razed, W3 on every squad's last captain killed in combat, the fold
every 50 frames, and the battle event. W4 needs a spy's sniping, rare but
reachable. At age 0, three unit deaths in one window (`D = 150`) pass the
battle size test. The disband arm's reach is open (3.6). Scenario functions reach the take
with `-1` and count nothing (triggers, cut from v1). `Leaders::clear` runs
at game close and in multiplayer out-of-sync recovery. Gaia slots 8 and 9
never fold.

## 3.5 How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/combat-rates-*.md`). ~~no diff backs it
yet.~~ **Since item 4177 the record diff backs all thirteen** on every
scored dump that prints the record (`LEADERS=9`; the level-8 record does
not print them). `frame_battle` and the battle test agree everywhere,
including two dumps that print a battle: run1075's 1750 (both leaders,
the averages 33099 on 2034, five empty folds from the sentinel) and the
Lakota peace pair's 4700 (56469 on 4751, one fold). The fold's period,
the decay and the window's clearing agree on every dump that prints the
record. The other twelve part, each named:

- the **hits and damage** words, mostly ours one blow short, on the frame
  the struck capital's own `damage` parts (run1185b's 5276, who 1's
  `hits_current_frame` ours 15 theirs 16 beside `0/2000` damage 604
  against 610; run585, run588, run1189b, run1211, run1344b, run1360,
  run1364b, run1366b, run1422, run1431b, run1423c, run1170 alike), beside
  run1075's staged Battleships (2060, ours 1 theirs 0, 4176a's parent), and
  ~~run1185b's 5276~~ (item 4159's third residue: the British Fusiliers'
  piece 86 had no launch row, so `1/58`'s round left the figure's square and
  struck on 5276 against the original's 5275; its rows are piece 790's,
  off run1185's packet, and the window's capital row is gone), and
  on two **nuke landings** with nothing beside them (run855's 4777 and
  run1405b's 3494, ours 0 and 1 against theirs 1 and 2, the frame
  `nuke_stamp` moves; parked 4177a); the averages and totals follow;
- the **deaths and kills** words on run1075 alone, 2247 and 2386, by the
  same amount and on the same frames as `units_killed` and `units_lost`
  (4176a);
- ~~**every average on the four melees' closing record**, the human's
  (who 0 at 2601), one empty fold short: ours 294 against theirs 257 on
  airbase_melee's `average_damage_rate`, and `257 = 294·7 >> 3` (parked
  4177b).~~ **A harness read, closed by item 4159's second residue**: the
  melees' seat walk read the human's trailing record one frame early whole
  (`docs/GOLDEN.md` §151, measured on `leftover`), and the fold of the frame
  before sits at `Game::do_frame`'s tail, ahead of anything the dump's frame
  does. The thirteen are now read on the state the computers are read on
  (`gunpowder_melee::seat_walk`), and every average agrees on all four
  closing records (airbase 2601, who 0: `average_damage_rate`,
  `average_death_rate`, `average_hit_rate` 257, 28, 19 both sides; sea 287,
  23, 17; gunpowder's `average_damage_rate` 11; information's
  `average_damage_rate` and `average_hit_rate` 3 and 0).

A port with the decay perturbed (`·7 >> 3` to `·6 >> 3`) parts run855's
window on 4751, `average_death_rate` ours 48402 theirs 56469 (the
journal's).

**The fold transfers** (item 4159's step T, `rondata::diff::transfer`):
`Rates::fold`, run on one record's printed averages, `frame_battle` and
`ages_get()`, with each kind's count read off its `*_fifteen_seconds` step
across the pair (the fold adds that count to the total, step 1), gives the
next record's four averages on every one of 476,892 pairs the 910 dumps
hold that span at most one fold (1,527 moving for `average_kill_rate`,
1,419 death, 1,286 hit, 1,482 damage); a pair with no fold between its
records holds them still. It confirms from the original's side alone the
record frame's place: the record labelled `f` is the state before tick
`f`, so the fold of tick `50k` shows on the record `50k + 1`.
`average_kill_rate` parts in the record diff only on run1075, beside
`kills_current_frame`, so it is released and emitted. The other three
averages transfer too but part on frames of their own (4177a, 4177b) and
stay held: a parting of its own is a finding, not a transfer.

**All thirteen on the line** (item 4159's ninth residue). The fifth
residue's probe found the hits and damage family parting only on run1075,
the nuke landings among the rest gone; the eighth residue's re-push of a
failed plan's goal (3.6) removed run1075's partings. A probe of every
leader-record parting of the eleven held rates and the unit pair, at every
record-diff site (the harness's two leader loops, golden's two,
`cases_01_09`'s two, the harness test cases' seven, the melees'
`SeatWalk::compare_part` and `diplomacy_take`), over the whole `diff::`
suite (2,045 tests, 278 comparing a leader record), printed **no parting**,
and 1,091,793 non-zero values of theirs agreeing; with
`hits_fifteen_seconds` bent by one on our side it printed run1075's
records parting (the probe can fail). Emitted, each agrees on all 226
walked packet leaders and is off zero on a named one
(`packets::PACKET_RELEASED`, which bends each and sees it part). The four
`*_current_frame` words and the four totals cannot transfer: their input
is each tick's blows and deaths, which no record prints (a vanished unit
does not say how it went).

Verdicts, as the adjudication counts them: the shared writers 52 confirmed,
5 corrected, 1 open; per leaf, `hits_current_frame` 6/1/1,
`damage_current_frame` 5/0/0, `kills_current_frame` 9/1/1,
`deaths_current_frame` 5/1/0, each `_fifteen_seconds` 6/0/0, each average
6/1/0 (one shared correction), `frame_battle` 9/0/0, the gaia rows 2/0/1.
Three questions are open (3.6).

Corrections that changed a rule: the take's tail re-call is the decoy
overflow only; the sniper's unit arm kills by `Unit::die`, and the
building arm counts nothing; the crate's `take_damage` wrapper is test-only;
`draw_timers` does not read `hits_current_frame`; the decay is 525; the
take has nine object call sites. One addition: the disband arm counts in W2.

Confidence is high throughout: every step and predicate is confirmed on the
listing. The verdicts cite no kept-dump value for these leaves.

## 3.6 Not established

- **The crate's `struck` return ahead of W1.** Whether the original ever
  runs `do_damage` on a target `struck` refuses (non-active unit, dead or
  combat-less building). If it does, the original counts the blow and the
  crate as placed cannot. A per-frame `LeadersSync` diff of
  `hits_current_frame` over a fight settles it. Two of the "one blow
  short" windows were not this: they were rounds from pieces with no
  launch row (item 4159's third to fifth residues, whose journals hold the
  pieces); none of the thirteen parts the four words now, and run1075
  alone does, from 2588. Its first gameplay parting is 2554 (the sixth
  residue: the muster finds land units only): ~~the navy army's 2552
  tick~~ agrees (the seventh); on 2553 the Attack Submarine `1/84`'s
  re-entered chase move pays one grid draw (`Unit::do_move+0xe84`, 8116)
  in the original and none here, and every later draw of the frame
  shifts by one: `do_move` re-pushes a failed plan's goal unless it is
  on top, ours on an empty stack only (the eighth residue). ~~Whether the
  combat leaves part off run1075 is open (4159r8a)~~: they part nowhere in
  the `diff::` suite (the ninth residue, 3.5), so `struck` has no window
  left that tests it; the Royal Mameluke's and the Arab
  Armored Car's `CHAR_ATTACKWALK` launch keys are not either (4159r5a).
  Not established: whether the rates agree on a window none of the kept
  dumps holds, a long fight past the ages the captures reach (the line
  carries them now, so a later capture that parts them is a finding).
- **The disband arm's reach.** Which types carry flag `0x2000` and which
  leaders hold `leader_flags & 4`; and whether the crate's `damage_building`
  disbands at all. A reading of the flag's loader, then a diff of
  `kills_current_frame` on an inactive structure under attack.
- **Gaia slots 8 and 9.** The fold stops at slot 8, so any store there would
  never fold or clear; `ObjectData::valid_target_const (006472c0)` refuses
  `who > 7` and the crate's searches stop at 8 (`crates/sim/src/world.rs:40-55`),
  so no ordinary blow reaches them. A `LeadersSync` line for slot 8 or 9
  with non-zero `deaths_current_frame` would settle it.
- **The wall's home in the crate** for W2.
- ~~**No diff yet** of "`_fifteen_seconds` is never reset" or of the
  battle event.~~ The record diff backs both since item 4177 (3.5):
  run1075's window opens at 2034 with the totals of a six-fold-old fight
  agreeing, and the battle event agrees there and on the Lakota pair.
- **The nuke's invisible blow** (parked 4177a): on run855's 4777 and
  run1405b's 3494 theirs counts one blow more than ours on the frame the
  nuke lands, and no struck object's hit points move. A candidate is the
  ring's building test: the crate asks `Sim::active`, which refuses a
  building with no health left, so a capital at its ceiling is not struck
  here.

## 4. The victim stamps

### 4.1 Leaves

- `attack_stamp`: +0xf4, `int[8]`, indexed by attacker.
- `raid_stamp`: +0x114, `int[8]`, indexed by attacker.
- `ally_stamp`: +0x154, `int[8]`, indexed by attacker.
- `ctw_hero_stamp`: +0x200, `int`, a scalar.

All four live on the **victim's** record and hold a sim frame.

### 4.2 The rule

**Shared by all four.**

- **Writer**: `Object::do_damage (0064a480)` alone, in game. `Leader::init
  (006e3930)` zeroes all four unconditionally (the eight-pass loop for the
  arrays, then +0x200 after it). The bulk writers apply as in the header.
  `Leader::plan_strategy` and `Leader::end_process` are not writers.
- **Event**: one blow. `this` is the striker A, and `att` is A's raw owner
  byte (+0x9), not `leaders[att].who`. `vic` is the victim argument. On the
  `Ammo::do_damage` path `this` is the object that fired, not the
  projectile. The callers are `Unit::fight` (3 sites), `Ammo::do_damage` (3),
  `Nuke::do_damage (0092bc80)` (2) and `do_damage` itself (1, the spill onto
  builders after the take). Each spilled hit runs the stamp block for its
  own target's owner.
- **Head exits** (no stamp): `count < 1`, a decoy striker, `vic == att`.
- **Timing**: the block runs before the take, so a killing blow stamps. It
  reads T's `damage` (+0x24) as it stood before this blow.
- **Cell**: `leaders[vic].X[att] = frame`, with `frame = game->frame`. Every
  window is strict: `frame − stamp > N`.

**`heavy`.** It starts at 0 and is set only for a target T with
`obj_flags & 1`, `is_build` and `is_active`. It is computed before the
city test, so a city-less active building keeps its own value:

    heavy = siege(A)  or  damage + whole >= ceiling
    ceiling = hits(0) / 10   if T is a defence type or T.obj_flags & 0x20
            = hits(0) / 4    otherwise

Here `whole` is this blow's scaled whole hits after the `>> 4` split. Both
divisions are signed and truncating. `siege(A)` strictly means A's type is
siege and T answers `is_wallbuild`. Every Build and Wall answers 1 there, so
on this arm it reduces to "A's type is siege". An inactive or flag-less
building, a unit and a wall all have heavy = 0.

**The arms, in order**, on every blow past the head exits:

1. **Capital heavy.** T is an active building of `vic`'s in a city whose
   `city_flags & 0x10` is set, and heavy. If `frame − capital_stamp[att] >
   300`: `attack_stamp[att] = raid_stamp[att] = capital_stamp[att] = frame`.
   Then the ally test runs (below), whichever way the gate went.
2. **Plain city heavy.** The same, but not the capital. If `frame −
   city.attack_stamp > 300`: `raid_stamp[att] = attack_stamp[att] = frame`.
   Then, always, `city.attack_stamp = city.raid_stamp = frame`. Then the
   ally test runs.
3. **Light city, or a worker.** Either T is a city building of `vic`'s with
   heavy 0 (an active building with `obj_flags & 1`, capital or not), or T
   is a worker (type 0x32..0x35) whose gather
   order names an object owned by `vic`, at a non-negative index, that is an
   active building in a city. Then the city's light arm runs: if `frame −
   city.raid_stamp > 300`, `raid_stamp[att] = attack_stamp[att] = frame`.
   Then, always, `city.raid_stamp = frame`.
4. **Territory step**, after 1–3, for every blow (units, walls and
   city-less buildings included). `land` is the signed `who` of T's cell.
   - **Raid branch**: `land == vic`, and T is a building with heavy 0
     (inactive or flag-less included), a worker, a caravan, or a merchant
     (type 0x3d, 0x3e or 0x190). If `frame − raid_stamp[att] > 300`, set
     `raid_stamp[att] = frame`. The attack test is then skipped.
   - **Attack branch**: otherwise. If `frame − attack_stamp[att] > 300`,
     set `attack_stamp[att] = frame`. When an arm 1–3 has just written the
     stamp, `frame − frame = 0` and nothing changes.
   - A wall answers 0 to both `is_build` and the caravan slot, so it takes
     the attack branch even on its owner's land.

A non-worker unit goes from the head to the CtW hero test (below), then to
step 4. Any other non-city target goes straight to step 4. No arm has a
console or alliance gate on a store. A city arm never writes one of
`raid_stamp`/`attack_stamp` without the other.

**`ally_stamp`** runs only after arms 1 and 2 (heavy, city ≥ 0). If
`frame − ally_stamp[att] > 300`, set `ally_stamp[att] = frame`, for every
pair of players. A test of the console against `vic` (`vic` is the console,
or `Leader::is_ally (006edb50)` on `leaders[vic]` with the console's slot),
and throttles of 300 (capital) and 400 (plain), gate only the local-ally
notice. They never gate the store. A light hit, the worker arm, a unit, an
inactive or city-less building and the territory step never write it.

**`ctw_hero_stamp`** is written only under Conquer the World. Predicates,
in order:
1. T is a unit and not a worker;
2. the `semaphore` byte +0x822 has bit 1 set (bit 17, the CtW flag);
3. T's type is `conquest_game->hero_type`;
4. `frame − ctw_hero_stamp > 120`;
5. `vic == console->who`;
6. `(hits(0) − damage)·100 / hits(0) < 70`, signed, with damage before the
   blow.

If all hold, `leaders[vic].ctw_hero_stamp = frame`. The inner `> 75`
re-test always holds, and the sound plays whatever the notice gate says. The
store is per machine (predicate 5) and lands in a checksummed field, but CtW
is cut from v1. In a plain game the leaf is 0 for the whole game.

**Reset**: none mid-game. The only stores in `.text` are `do_damage`'s.

**Readers that change a decision.**
- `do_damage` reads its own gates.
- `ScenarioFuncSet::was_attacked (009fd290)` (`attack_stamp`) and
  `ScenarioFuncSet::was_raided (009fd140)` (`raid_stamp`) share one body.
  Slots are 1-based. A victim outside 0..7, or not live (word +0 has
  neither bit 1 nor bit 2), answers −1. If the attacker slot is in 0..7
  and live: stamp 0 → 0; `n > 0` → `(frame − stamp)/15 <= n`; `n <= 0`
  → 1. Otherwise the reader scans attackers 0..7 that are live, not the
  victim and have a non-zero stamp. It answers 1 on the first that passes
  (`n == 0`, or within `n`); a negative `n` matches none.
- `ally_stamp` and `ctw_hero_stamp` have no reader beyond `do_damage`,
  `LeaderData::log_data (006e5110)` and the checksum walk. No AI or economy
  code reads any of the four.

### 4.3 In the crate

- **Since item 4176** the three rows are `sim::leaders::tallies`, written
  by `Sim::city_alarm` (arms 1–3 and the ally step) and its territory
  step, with `heavy` computed before the city test; `ctw_hero_stamp` is
  the cut track's 0. The map as it stood before:
- **Arms 1–3**: `Sim::city_alarm` (`crates/sim/src/combat/fight/delivery.rs:280`),
  called from `Sim::do_damage_round` (`:70`) at `:190`, before the take at
  `:192`. It already writes the city's two stamps. The leader stores are
  missing, and so is the light arm's `frame − city.raid_stamp > 300` gate on
  them. The city's own stamp is still written either way, which is right.
- **Trap, the early returns.** The capital branch returns `true` inside its
  `> 300` test and `false` after it. The ally store must come before both.
  `city_alarm` also returns early at the worker branch, at `_ => return
  false` and on a building with no city, so the territory step cannot live
  there.
- **Step 4 is new**: in `do_damage_round`, between `:190` and `:192`. It
  covers the spill, since `spill_onto_builders` (`:380`) re-enters
  `do_damage_round` (`:435`). The predicates exist: `Sim::is_worker` (which
  `city_alarm` already calls), `is_merchant`
  (`crates/sim/src/economy/calc_gather.rs:555`, `MERCHANTS` at `:40`), and
  `is_caravan` (`crates/sim/src/units/set_type_adapter.rs:94`). The cell is
  `World::owner_at` (`crates/sim/src/world.rs:2013`), which reads the cell's
  `who`, not `who2`. Its `Owner::None` and `Ambiguous` never equal a player,
  which matches the original's signed compare.
- **Storage**: no row today. The three arrays go beside
  `AiLeader::capital_stamp` (`crates/sim/src/ai.rs:704`).
- **Checksum**: `crates/sim/src/checksum/leaders.rs` lists all four (`:61`,
  `:72`), and `leader_image` has no arm for them (`_ => None`, `:1305`).
  `ctw_hero_stamp` belongs in the cut-track zero arm (`:1246`..`:1273`,
  `Some(vec![0; count])`). ~~In `LEADERS_HELD_OUT`
  (`crates/rondata/src/diff/checksum_lines.rs:1755, 1758, 1775, 1819`) each
  leaf is `(unheld)`, count 2.~~ `ctw_hero_stamp` left `LEADERS_HELD_OUT` at
  item 4176; `attack_stamp`, `raid_stamp` and `ally_stamp` are in it still
  (2026-11-14). Each port removes its entry.
- `city_alarm`'s own comment notes that the dump prints the three arrays
  only at `LEADERS=9` (`delivery.rs:279`).

### 4.4 Reached by a plain game

`attack_stamp`, `raid_stamp` and `ally_stamp`: yes. None of the four arms has
a semaphore or mode test, and any cross-owner hit reaches step 4. The
trigger readers `was_attacked` and `was_raided` are off the plain path, so
in a skirmish the three leaves matter to the checksum and the save.
`ctw_hero_stamp`: no. It sits behind the CtW bit.

### 4.5 How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/victim-stamps-*.md`). ~~no diff backs it
yet.~~ **Since item 4176 the record diff backs the three rows**, all 24
cells of each leader, on every scored dump that prints the record (and
`LEADERS=8`'s golden chapters, which print them too). ~~they part only on
run1075's garrison window beside its units' own damage (block 2060,
who 1's `attack_stamp[0]` ours 2059 theirs 0, beside `1/59`'s damage 10
against 0) and on four closing frames whose rounds already part.~~ **They
part nowhere** (item 4159's seventeenth residue): a probe at all sixteen
leader-record comparison sites over the whole `diff::` suite (2,062
tests) held none of the 24 cells on any row, and saw 331,453 non-zero
cells of theirs agree, run1075's window among them (2060: who 0's
`attack_stamp[1]` and `raid_stamp[1]` 1745, `ally_stamp[1]` 1719). The
window's partings went with the residues that fixed its fight (the third,
fourth, sixth and eighth); the closing frames' with the launch rows of
the fifth and the nuke's ceiling of the first. So **the three rows are on
the leaders line** (CHECKSUM §20), released by `docs/DECISIONS.md` entry
131 §1's first way; each agrees on all 226 walked packet leaders, non-zero
on 95 (`attack_stamp`), 66 (`raid_stamp`) and 34 (`ally_stamp`), witness
run1359, frame 5619, leader 0 (5568, 5568, 5394 in column 1).
`ctw_hero_stamp` agrees at 0 everywhere, which a dump cannot falsify.

The verdicts, per claim row:

| part | confirmed | corrected | open |
|---|---|---|---|
| shared ground | 22 | 0 | 1 |
| `attack_stamp` | 21 | 1 | 0 |
| `raid_stamp` | 17 | 0 | 0 |
| `ally_stamp` | 13 | 0 | 0 |
| `ctw_hero_stamp` | 17 | 0 | 0 |

Every store, gate and exit was settled at a listing address. The writer set
rests on an absolute-address scan of `.text` for all four leaves in slots
0..8 (18 stores in `do_damage`, 4 loads in the two trigger readers). A
register-indexed net found no leader store either. Confidence is high.

The correction that changed a rule: `was_attacked` answers true for any
`n <= 0` when the stamp is non-zero, not only `n == 0`, and it has a second
form that scans every live attacker. The same holds for `was_raided`. Three
points one reading had left open were settled:
- a wall takes the attack branch;
- on the Ammo path `att` is the shooter's owner;
- the spill stamps per spilled target.

No kept-dump value is cited as a witness.

### 4.6 Not established

- **A gaia striker.** The column is the raw owner byte and the arrays are
  `int[8]`. Gaia is slot 8, and `Leaders::clear` walks 10 records. A
  gaia-owned striker would write column 8, which aliases the next leaf:
  `attack_stamp[8]` is `raid_stamp[0]`, `raid_stamp[8]` is
  `capital_stamp[0]`, and `ally_stamp[8]` is `tribute_stamp[0]`. Nothing
  shows a gaia object reaching `do_damage` in a plain game. A port takes
  `att` in 0..7 and asserts it. To settle it, grep a capture's `DeathsSync`
  or `UnitsSync` for damage dealt by `who 8`, or read whether any gaia type
  has an attack.
- **The writer net's limit.** A store through a base other than the record
  start (as `Leader::init` uses `this+0xd4`) is outside the
  register-relative net. The absolute scan has no such limit.
- ~~**No value diff.**~~ The record diff backs arms 1–4 and the ally
  test since item 4176 (§4.5). Which arm each cell came from is not
  separated by it; a cell agrees or parts.
- **Agreement past the kept dumps.** The rows agree on every dump and
  packet our walk holds (§4.5), which is not every fight: 4159r5a's two
  pieces (the Royal Mameluke and the Arab Armored Car) still launch from
  the figure's square, and their windows (run967g, run971, run1425) agree
  on every cell. A later capture that parts a cell is a finding.

## 5. The attrition stamps, `att` and `give_att_disabled`

### 5.1 Leaves

- `attrition_stamp`, +0x1f4, `int`, a sim frame.
- `attrition_stamp2`, +0x1f8, `int`, a sim frame.
- `attrition_stamp3`, +0x1fc, `int`, a sim frame.
- `att`, +0x7f0, `int`, the attrition strength, unscaled.
- `give_att_disabled`, +0x7f8, `int`, a 0/1 flag.

`Leader::init (006e3930)` zeroes all five (the stamps at 6e3dda, 6e3de6 and
6e3df1, the flag at 6e498a, `att` at 6e4984 before its recompute at 6e49bc).
The bulk writers apply as in the header. No constant-slot or absolute store
exists for any of them beyond those named below.

### 5.2 The rule

**`attrition_stamp`.** Writers: `Unit::process_attrition (005e11a0)`
(5e1880 peace arm, 5e1868 grace sub-arm, 5e1586 assassin arm), on the
**unit owner's** slot; zeroings in `Game::do_frame (00591ef0)` 59232b and
`Leader::gain_tech (006dcb60)` 6e038a.

- **Event**: a unit's 32-frame refresh in a rival's land, past every
  exemption before the arms (`docs/ATTRITION.md`'s chain).
- **Arms**: peace, when `!is_enemy(owner, tile)` (both `diplos` non-zero) or
  under CtW (`semaphore[2] & 2`) while `!war_allowed`; assassin, when
  `is_enemy`, `team_style == 2` and `LeaderData::get_target(owner)
  (006da000)` is not the tile owner. Both:

      if stamp[owner] == 0 || frame − stamp[owner] > 900: stamp[owner] = frame

  Strict: exactly 900 does not re-arm. The store is for every slot; only the
  message and sound are the console's.
- **The grace sub-arm is dead with shipped data.** It would store `max(1,
  ally_to_war_grace + frame − 900)` after an alliance broken within
  `ALLY_TO_WAR_DELAY`; both constants are absent from `rules.xml` and load
  as −1, so its test never holds. A mod could open it.
- **Zeroings**, `= 0` for every slot with `leader_flags & 1`:
  `Game::do_frame` on the frame where `rush_rules > 8`, `frame ==
  rush_rules[r].minutes·900` (row +0x3c, stride 0x58) and `team_style ∉ {0,
  8, 11}` (after `Leaders::process_all`, before `Objects::process_all`; it
  then declares war); `gain_tech` when a tech reaches the age-based rush end
  (rules 1..8) while war is barred and `Game::teams_locked`, and then
  declares war the same way (built by item 5466, `docs/RECGAME.md` §205).
- **Readers**: its own gate and `say_no_war`'s `stamp == 0` (5e14f9,
  5e1710), `log_data`. No decision.

**`attrition_stamp2`.** `Unit::suffer_attrition (005e1a10)` 5e1b8a stores
`frame` when the owner's stamp is 0 (5e1a25), for every slot; the console
gates only the message. Its two callers are in `Unit::process (00610bc0)`
(610d35, 6117fe): the period tick, and the detected decoy. It stores before
the damage, so a killing tick stamps. Nothing re-arms it (the rush zeroings
write +0x1f4 only): it is the slot's first attrition tick. Readers: its own
gate, `log_data`.

**`attrition_stamp3`.** `Wall::process (00640450)` 640bb7, on the building
owner's slot; `Build::process (0061edf0)` is its one direct caller.

- **Predicate**: `(frame + id) & 15 == 0`; owner's
  `disable_building_attrition` (+0x804) is 0; also `& 31 == 0` unless rush
  rules still bar war; the land owner `t` (the adjacent-ring owner when the
  type's vslot +0x108 answers non-zero) is `≥ 0`, not the owner, not allied.
- **Unstarted site** (`byte 8 & 2` clear): `disband(0)`, then the store with
  **no `stamp3 == 0` test**, so every ghost site removed re-stamps.
- **Started**: `take_damage(8, …)` via vslot +0x16c; non-zero (it died)
  returns with no stamp; else `if stamp3[owner] == 0: stamp3[owner] =
  frame`.

**`att`.** One store, `Leader::calc_attrition (006cdea0)` 6cdfdc:

    if give_att_disabled != 0: att = 0; return
    n = leading run of ATTRITION1..4 (0x2dd..0x2e0) has_preq holds
    x = n > 0 ? attrition_improved[n − 1] : 0      // C+0x1d8; 1, 2, 4, 8
    for each arm that applies, in order:
        x = (100 + pct)·x / 100                    // signed, truncating
        if x == 0: x = 1
    att = x

Arms: Colosseum `has_wonder(0x212)` (C+0x470, 50); Russians
`has_tribe_bonus(13)` (C+0x74c, 100); CtW, `semaphore[2] & 2` and leader
byte +0x6900 non-zero (C+0xa0c); Kremlin `has_wonder(0x21a)` (C+0x510, 100).

- **The floor fires on a base of 0**: `att` is 1 with no step and any
  applying arm, 0 only with neither or under the flag. Port `== 0 → 1`, not
  `.max(1)` (they differ only for `pct < −100`).
- The decompile's `attrition_upgrade[n + 3]` is the same address; the
  0x2ad test in the loop compares the index (733..736) and is dead.
- `has_tribe_bonus` answers 0 with no starting town and `city_num == 0`, so
  a nomad Russian is `att 0` until its first city.
- **When**: in `Leader::calc_unit_stats (006cf970)`, its first call, on the
  `0x4000000` fold of the next `Leaders::process_all`. The bit's setters:
  `gain_tech`'s tail (every tech but two non-tech exits) and 6dd993,
  `Build::activate`, `Build::close`, `Leader::gather`,
  `Leader::calc_gather`, `Leader::lose_tech`. Also at `Leader::init`, and
  eagerly in `gain_tech` (6dd3d6) **only** in the narrow arm (vslot +0x38
  true, techtype +0x14 == 1, civic level == `ctw_wonder_min_civics`).
  That arm is in every game, CtW or not: the fourth Civic epoch. Carried
  since item 4990 (`docs/RECGAME.md` §19.3), and diff-backed there: run1953's
  who=1 reads `att` 3 on 3971, the frame its Colosseum and fourth Civic
  epoch land, where the fold alone gave 2. The arm reads the tech state
  of `:427`, before the Russians' free attrition techs (`6df58b`) gain
  Patriotism from Divine Right: run1961's packet, `att` 4 on row 110's
  2786, not the cascade's 8.
- **Timing**: a tech a building completes on frame `f` leaves `att` old for
  the rest of `f`, the end-of-frame dump included; the new value appears in
  `Leaders::process_all` of `f + 1`, before any unit reads it.
- **Reader**: `UnitData::get_attrition (00608fd0)` 608fe6, the only indexed
  read, on the **territory owner's** slot: 0 means no attrition, else the
  divisor after the aged-up scaling (`docs/ATTRITION.md`). So Russian land
  bleeds a hostile unit from frame 0. `LeaderData::get_attrition
  (006e0b60)` has no caller.

**`give_att_disabled`.** `ScenarioFuncSet::enable_give_attrition (00a02900)`
(a02926, 0) and `disable_give_attrition (00a02940)` (a02966, 1), for a
1-based slot with `arg − 1 < 8`, `leader_flags & 1` and `& 2`, else −1 and
no store. Registered only in `ScenarioFuncSet::init_funcs (009c7570)`;
neither recomputes `att`. `Leader::plan_strategy (006b9620)` 6b9bff is a
16-bit store into `reg_land`, **not** a writer (the README's row 5 and
`docs/CHECKSUM.md:1760` are wrong). Readers: `process_attrition` 5e132c on
the tile owner's slot (non-zero exempts every unit on that land at once)
and `calc_attrition` 6cdea6 (`att = 0`). `log_data` does not print it.

### 5.3 In the crate

- **`att`** is `territory.players[w].strength`, written by
  `Sim::calc_attrition` (`crates/sim/src/territory/upkeep.rs`) through
  `attrition::strength` (`territory/attrition.rs:42`). Four faults:
  1. ~~**Trap**: `if tech_steps == 0 { return 0; }` (`attrition.rs:43–45`) is
     wrong, as is `docs/ATTRITION.md` §"1. Strength" step 1. Every Russian
     with a city reads 0 here and 1 in the original.~~ Fixed by item 4154:
     a base of 0 and `== 0 → 1` after each arm (`attrition::strength`), and
     `docs/ATTRITION.md` §1 is amended in place.
  2. `StrengthMods` sets `russian` only (`upkeep.rs:43–46`). Colosseum and
     Kremlin can use `tech.rs:600`/`:611` and `Holdings::wonders_held`
     (`economy/holdings.rs:572`); the doc comment at `:20–22` is stale.
  3. **Trap, one frame early**: `Sim::apply_gained` (`tech/gain.rs:601`)
     calls it eagerly at `:608`; `Sim::calc_unit_stats`
     (`economy/rares.rs:679`) does not, so a wonder never recomputes it.
     Drop `:608`; call it first in `calc_unit_stats`, on the fold the crate
     already raises for a wonder (`cities/city.rs:2491`, `:2887`); keep an
     init call.
  4. No `give_disabled` short-circuit.
- **`give_att_disabled`** is `PlayerState::give_disabled`
  (`attrition.rs:257`, default `:272`), read in the original's order at
  `:498`. Nothing writes it; the writer is the trigger track's.
- **Since item 4176** the three stamps are `sim::leaders::tallies`, and
  `calc_attrition` reads `give_disabled` first (fault 4). The age
  zeroing in `gain_tech` is still not carried (the crate has no age-rule
  war declaration either). The map as it stood before:
- **`attrition_stamp`**: no store. It goes beside the `Situation` in
  `Sim::process_attrition` (`upkeep.rs:239`), on the `peace_attrition` /
  `assassin_attrition` outcome; `Situation.assassin` was a literal `false`
  until item 5607. The timed zeroing is `Sim::end_the_peace`
  (`leaders/diplomacy.rs:74`). **Trap**: its comment at `:87–88` names the
  store `update_leader_list` (that is `ScenarioEditor +0x1f4`); the base is
  the leader slot, so it is this leaf. `docs/AI.md` repeats the mislabel.
  The age zeroing is new in the `gain_tech` port.
- **`attrition_stamp2`**: `Sim::suffer_attrition` (`upkeep.rs:286`) already
  runs `warned_at(who) == 0 → stamp_warned(who)` in place; the port fills
  the stubs (`territory/suffer_view.rs:152–155`) with a per-leader word.
- **`attrition_stamp3`**: both arms of the enemy-territory block in
  `Sim::process_building` (`cities/city.rs:2947`, ~2997–3010). The crate
  runs the 32-frame cadence only (`cities/build.rs:1083`).
- **Checksum** (from the code, not the verdicts): leaves in `LEADER_FIELDS`
  (`crates/sim/src/checksum/leaders.rs`), ~~no value arm; each
  `(unheld)`, count 2, in `LEADERS_HELD_OUT`
  (`crates/rondata/src/diff/checksum_lines.rs:1757, 1759–1761, 1791`); each
  port removes its entry.~~ `att` left `LEADERS_HELD_OUT` at item 4154 and
  `attrition_stamp`, `attrition_stamp3` and `give_att_disabled` at item
  4176; ~~of the five, `attrition_stamp2` alone is in it still (2026-11-14)~~
  and `attrition_stamp2` at item 4159's third residue: none of the five is.

### 5.4 Reached by a plain game

- `att`: yes, from frame 0 for a Russian with a city; Colosseum, Kremlin
  and the steps when reached. The CtW arm is not.
- `attrition_stamp2`: yes, any slot's first attrition tick.
- `attrition_stamp3`: yes, a started building on ground a rival's border
  took; a ghost site needs a border over an unstarted foundation.
- `attrition_stamp`: the peace arm and timed zeroing need two leaders at
  peace (the "peace pair", `RUSH_RULES 10`, `TEAM_STYLE 1`); the age
  zeroing `RUSH_RULES` 1..8; the assassin arm `TEAM_STYLE 2`; the pre-war
  arm CtW; the grace sub-arm a mod.
- `give_att_disabled`: no, triggers only; 0 for a plain game.

### 5.5 How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/attrition-stamps-*.md`). ~~no diff backs it
yet.~~ Since item 4154 a diff backs `att`'s zero-base floor under the Russian
arm and its zero with no arm. `diff::russian_word::
the_russian_start_holds_att_one_with_no_attrition_tech` checks run647's
start, `FRAME 1` and the closing dump on both leaders. The leaders checksum
line checks `att` on run 1562's frame 91, 0 against 0. The other four leaves
and `att`'s other arms still rest on the readings alone. Since item 4162
the record diff compares `att` on every scored dump that prints the record
(the census at this file's head), which backs its Colosseum and Kremlin
arms and its fold timing (§5.3 faults 2 and 3, closed on run1314b, run762
and run1370b); the four stamps and `give_att_disabled` are not printed or
not compared, and still rest on the readings. Both writer nets were re-run for all five leaves and found no writer
either reading missed. **Since item 4176 the record diff compares the
three stamps**: `attrition_stamp` (the peace arm, the Lakota peace pair
among them) and `attrition_stamp3` agree on every scored dump;
`attrition_stamp2` parts on the Lakota pair (who 1, ours 3774 theirs
3770, standing from run855's 4538), run844's 4940 (ours 4871 theirs 0),
run1147b's 4376 and run1145c's 4169 (parked 4176b). ~~Those partings~~
are gone since item 4159's third residue: the bleed divides the record's
`anti_att` and answers 0 for an idle unit of a Foraging holder
(`docs/ATTRITION.md` §3; ours 3774 → 3770 on the Lakota pair), and the
leaders line emits the leaf, 226 of 226 packet leaders agreeing (run1359,
frame 5619, leader 1, 3153 both). `give_att_disabled`
has the leaders line alone (0 = 0 on run 1562's frame 91).

| leaf | confirmed | corrected | open |
|---|---|---|---|
| `attrition_stamp` | 13 | 1 | 0 |
| `attrition_stamp2` | 6 | 1 | 0 |
| `attrition_stamp3` | 7 | 0 | 0 |
| `att` | 12 | 2 | 1 |
| `give_att_disabled` | 6 | 1 | 0 |

Corrections that changed a rule: the zero-base floor; `att` recomputed on
the next fold, not on the gain; the grace sub-arm dead with shipped data;
`attrition_stamp2`'s crate site is the stubs; `give_disabled` exists;
`plan_strategy` is not a writer. Confidence is high on every leaf (stores,
gates and arithmetic read in the listing).

**Witnesses, not pinned diffs.** run981's start dump
(`~/ron-golden/run981/map-7/gamelog.txt`, Ancient start) prints the Russian
(who 1, tribe 13, `city_num 1`, `tech_frame 0`) at `att 1` (line 822197)
and the Nubian (who 0) at `att 0` (809939), alike in all five dumps to
frame 37; only `n = 0` with the Russian arm and the floor fits. Later
Russian values (2 on run1257, run1148, run1400, run1467; 4/8/16/32 after)
fit the formula. run1072's `attrition_stamp` 1392 on block 1393
(`docs/RUNS.md`) witnesses the peace arm.

### 5.6 Not established

- **`ctw_attrition`'s shipped value** (C+0xa0c; the one open verdict,
  unreachable in v1): read it from `rules.xml`.
- **`gain_tech`'s `russian_attrition_upgrades` arm** (C+0x750), not read to
  the end; it explains run1257's Russian `att 2`. Read that arm.
- **The `0x4000000` setters 5e56cc, 66aee6, 66aef6**, unattributed; they
  only make the refresh more frequent.
- **The one-frame lag in a dump.** The verdicts cite an addendum the file
  does not contain. Read `att` on `f` and `f + 1` where a building
  completes an ATTRITION step.
- **Russian land bleeding from frame 0**: no capture with a foreign unit in
  Russian land before a step was looked up.
- **The assassin arm, the age zeroing, the timed zeroing's 0**: no witness
  (frame 4500 is outside run1072's window). A peace-pair capture across
  4500 and a `TEAM_STYLE 2` capture settle them.
- **`attrition_stamp3`'s 16-frame mask**: decompile only, and unmodelled.
- ~~**`attrition_stamp2`'s Lakota tick** (parked 4159r2c): ours stamps on the
  Citizen `1/6`'s bleed at period 6 on 3774; the original's 3770 is its
  refresh frame and fits a period of 8 (`PEACE_ATTRITION`), so the computed
  period there is 8 or more, or none, in the original.~~ Closed by item
  4159's third residue: the crate's `get_attrition` read `Resistance::BASE`
  and never asked the Foraging arm; an All Technologies Lakota holds
  Logistics, so the computed period is 8 or more, or none.
- ~~**No value diff for any leaf**: a `LEADERS` capture diffed on the five
  leaves (run981 for the floor) would make them one.~~ `att` has a value diff
  since item 4154: run647, not run981. run981 is the held-out battery's
  start, and DECISIONS 61 §6 says it is never debugged against. ~~The other
  four leaves still have none.~~ The three stamps have one since item 4176
  (§5.5); `give_att_disabled` has the checksum line alone.

## 6. Anti-attrition (`anti_att`)

### 6.1 Leaves

- `anti_att`: +0x7f4, `float` (IEEE single). Array form `0xe3ab84 + i·0x6eec`.

### 6.2 The rule

**A pure recompute, no step and no decay.** It is a float, and it is held as
a `u32` of single-precision bits per player, emitted raw at +0x7f4. Every
run starts again from 256.0, so nothing carries over between runs.

**Writers.**

- `Leader::calc_anti_attrition (006cdcc0)` is the only computing writer. It
  has eight stores, and it is the only store of `0x43800000` to +0x7f4 in
  `.text` (no inlined copy). It has three direct callers and no indirect
  one: `Leader::calc_unit_stats (006cf970)`, `Leader::gain_tech (006dcb60)`
  and `Leader::init (006e3930)`.
- `Leader::init (006e3930)` zeroes it twice: by its head memset, and by a
  store of 0 at 6e4955. It then zeroes `take_att_disabled` and calls the
  writer (6e49c3). So init's recompute never takes the disabled exit, and
  it runs after the tribe is known.
- The bulk writers zero it or restore it as the header says.
  `Leaders::clear (006ed5d0)` runs between games only (`Game::close`,
  `Game::run_oos_recovery`). `Leader::close (006b7f80)` holds the same
  memset but is dead: nothing calls it. A load restores the saved bits raw
  through `LeaderData::walk_data (006d6750)`, only when `leader_flags & 1`.

**The recompute**, for leader `w`. The predicates read `leaders.list[w]`
and the stores go to the same record.

1. `x = 0x43800000` (256.0). It is stored **before** the next test.
2. If `take_att_disabled` (+0x7fc) is non-zero: `x = 0`, stop.
3. The Foraging tier is the **highest** held of three, not cumulative:
   - 3 if the leader holds Logistics;
   - else 2 if it holds Supply;
   - else 1 if it holds Forage;
   - else none.

   These are `has_preq(FORAGING_3..1)` on bonus types `0x300..0x2fe`. For
   these three types `has_preq` reduces to `has_tech(preq0)`, and the
   shipped `TECHBONUSES` rows 84, 83, 82 give `preq0` = Logistics, Supply,
   Forage. With a tier, `p = attrition_upgrade[tier − 1]`.
4. The sources apply in this order, each one held applying its own `p`:
   1. the tier;
   2. the Statue of Liberty: `has_wonder(0x219)`, with `liberty_attrition`
      (`Constants` +0x524);
   3. the Mongol bonus: `has_tribe_bonus(17)`, with `mongol_attrition`
      (+0x7f0);
   4. titanium: `has_rare(36)` over `rare | rare_conquest` (bit 30 of
      +0x6da4 or of +0x6dcc), with `titanium_attrition` (+0x95c).

   For each held source:
   - if `p ≥ 100` (a **signed** compare), then `x = 0` and stop;
   - otherwise
     `x = Single(x).mulss(Single::from_bits(0x42c80000)).divss(Single::from_i32(100 − p))`.
     Here `0x42c80000` is 100.0, read from `.rdata` at `0xb696ac`. All of
     it is scalar SSE single, round to nearest even: the executable has no
     `ldmxcsr`, and its one `_controlfp_s` call sets only the x87
     precision control.

The order shows in the bits, not the rational: Mongol before Forage 1
gives `0x442aaaab`, the writer's order `0x442aaaac`.

**What the predicates read:**

- `has_wonder`: an entry of this leader's wonder list that is live (+0xc
  & 1), of the type, and (any type but `0x216`) whose object's city short
  +0x72 is ≥ 0; or a CtW `conquest_wonders` bit at Civic ≥
  `ctw_wonder_min_civics`.
- `has_tribe_bonus`, first match: 0 under `info.flags & 4`, or no starting
  town and `city_num == 0`, or `tribe < 0`; 1 on a CtW
  `conquest_racial_powers` bit; 0 if `leader_flags2 & 0x40`; else the
  tribe's bonus index (`tribe·0x5f0 + 0x54`) is 17.

**When it runs.**

- At `Leader::init`.
- At the head of `calc_unit_stats`, after `calc_attrition`. It is reached
  by the per-frame fold in `Leaders::process_all (006ed2a0)` when
  `leader_flags & 0x4000000`, and the fold clears that bit. Seven sites
  set it:
  - `gain_tech`, twice: its tail and its unit-type arm;
  - `lose_tech` (site 6d2afd);
  - `gather` (site 6ce3d0);
  - `calc_gather` (site 6cf5ea);
  - `Build::activate`, **for a wonder only** (types `0x20e..0x21e`; every
    other building jumps past the set);
  - `Build::close`.
- Eagerly from `gain_tech` (6dd3cf), **only** in one arm. The gained type
  must answer `TypeData::is_epoch_type`, its techtype `+0x14` must be 1,
  and the decrypted Civic level must equal `ctw_wonder_min_civics`, which
  ships as 4 (carried since item 4990, `Sim::gain_tech`). That arm also runs `calc_pop_cap`, `calc_attrition` and
  `Region::fix_borders`. Its value equals the next fold's, so it moves the
  leaf early only when a source arrived after that frame's fold.
- From `set_age (006d25a0)` / `set_epoch (006d26f0)`, and from the
  `ScenarioEditor::*` / `ScenarioFuncSet::*` functions, through direct
  `calc_unit_stats` calls.

**Timing.** Research finishes in `Objects::process_all`, after
`Leaders::process_all`, so a tech gained on frame F shows from F+1.

**Readers that change a decision.**

`UnitData::get_attrition (00608fd0)` reads the unit's **owner's** leaf. Its
non-militia arm is:

```
trunc(bits_as_f32 · k / 256)
k = 256, or 512 for siege   (25600 / (100 − siege_attrition))
```

The two multiplies are exact (k and 2^-8 are powers of two). Militia
bypass it.

The idle immunity that follows is `has_preq(0x2fe)`, which means "holds
Forage". It holds at tiers 2 and 3 as well, not at tier exactly 1.

`LeaderData::get_anti_attrition (006e0b70)` has no caller. `log_data`
prints the leaf.

**Float class (`docs/DECISIONS.md` entry 120 §3)** is class 1 or class 2,
never class 3:

- **Class 1** on a frame where no walked leader holds Forage (or above),
  the Statue, the Mongol bonus or titanium. The value is the constant
  `0x43800000`, from the store at 6cdcce.
- **Class 2** in general. Every input is an integer the simulation holds:
  four predicates and four `Tuning` percentages. The chain needs only
  `Single::from_bits`, `from_i32`, `mulss` and `divss`, all already in
  `num::single::Single` and correctly rounded. Nothing joins
  `no_float.rs`'s allowances.

The chain is the port (it serves a modded `rules.xml`); the table is its
test.

**The nine bit patterns over the shipped data** (`attrition_upgrade` 25,
50, 75; Liberty 100; Mongol 50; titanium 50). M and T are the Mongol bonus
and titanium, and "one" means either of the two. Read the cells across, in
the order "neither / one / both".

| tier | M, T: neither / one / both | reader's integer, k = 256 / 512 |
|---|---|---|
| none | `0x43800000` / `0x44000000` / `0x44800000` | 256/512, 512/1024, 1024/2048 |
| 1 (Forage) | `0x43aaaaab` / **`0x442aaaac`** / **`0x44aaaaac`** | 341/682, 682/1365, 1365/2730 |
| 2 (Supply) | `0x44000000` / `0x44800000` / `0x45000000` | exact |
| 3 (Logistics) | `0x44800000` / `0x45000000` / `0x45800000` | exact |
| Liberty held, or disabled | `0x00000000` | 0 |

On the two bold cells the bits are one ulp above the nearest single to the
exact rational, which is `0x442aaaab` and `0x44aaaaab`. In all 32 states
and for both values of k, the reader's integer equals the floor of the
exact rational. So the reader may stay on the rational.

### 6.3 In the crate

- **The rule exists unwired** as an exact rational:
  `territory::attrition::resistance` with `ResistanceMods`
  (`crates/sim/src/territory/attrition.rs:102, 132`), called only from its
  tests; `PlayerState.resistance` defaults to `Resistance::BASE` (`:268`).
- **The home is `Sim::calc_unit_stats`** (`crates/sim/src/economy/rares.rs:679`).
  It is run by the fold on `roster.unit_stats_dirty`
  (`core/frame.rs:186-189`). Its module doc (`rares.rs:47-48`) names
  `calc_attrition` / `calc_anti_attrition` as calls it does not make.
  Place the recompute after `calc_attrition`, and make sure a wonder's
  activate or close raises the dirty flag.
- **The trap: do not recompute in `Sim::apply_gained`** (`tech/gain.rs:601/608`),
  except the Civic-4 epoch arm above. An eager call there is one frame
  early on every frame a tech finishes. The same holds for the crate's
  existing eager `calc_attrition` at `gain.rs:608`, which is §7's to
  settle.
- **Init.** The `Leader::init` analogue recomputes after the tribe and the
  starting techs are set.
- **Stale docs:** `attrition.rs:76-79` ("the product … is never an
  integer": 256 is); `attrition.rs:100-101` (order unobservable holds for
  the rational, not the bits); `calc_attrition`'s "holds no wonder a player
  owns" (`PlayerTech::has_wonder`, `tech.rs:814`, and `Sim::wonders_held`,
  `economy/holdings.rs:572`, exist and `player_borders` reads them).
- **`TechTree::has_tribe_bonus`** (`crates/sim/src/tech.rs:1102`) holds the
  first arms and the index compare. It has no `leader_flags2 & 0x40` arm.
- **`PlayerState.foraging_1`** (`attrition.rs:261`) must come from "holds
  Forage", not from the tier. The tier itself is
  `Sim::bonus_level` (`economy/rares.rs:84`) over `bonus_at(82..84)`, the
  same shape as `ATTRITION1..4` (`crates/rondata/src/load.rs:1932`).
- **The checksum.** The leaf is `("anti_att", 0x7f4, 4, 1)` at
  `crates/sim/src/checksum/leaders.rs:151`, with no value arm. `Leaf::bytes`
  emits 0 for it (`:401-409`), which is wrong for every walked leader not
  under Liberty or the disabled flag. A port gives it a value arm and
  removes `("anti_att (unheld)", 2)` from `LEADERS_HELD_OUT`
  (`crates/rondata/src/diff/checksum_lines.rs:1756`).

### 6.4 Reached by a plain game

**Yes.** In a skirmish against the computer, every leader is computed at
init:

- 256.0;
- or 512.0 for the Mongols, unless "No Nation Powers" is set or the start
  is nomadic. A skirmish with starting towns passes the nomad arm while
  `city_num` is 0.

After init, the plain-game sources are Forage / Supply / Logistics, the
Statue, titanium, and the Civic-4 epoch arm.

Out of reach: `take_att_disabled` (triggers only:
`ScenarioFuncSet::enable_take_attrition (00a02880)` /
`disable_take_attrition (00a028c0)`, no recompute); `rare_conquest`,
`conquest_wonders`, `conquest_racial_powers` (CtW); the editor and
`ScenarioFuncSet` callers; `Leaders::clear` (between games); the load walk
(save track).

### 6.5 How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/anti-att-*.md`). **No diff backs the
class 2 rows yet.** The class 1 value `0x43800000` was read off run 1562
frame 91 and run1100 frame 5408 (entry 120 §3.4). ~~That reading is a
witness, not a pinned diff.~~ Since item 4162 the record diff compares
`anti_att` on every scored dump that prints the record, and the leaders
checksum line holds it on run 1562's frame 91 (`0x43800000` both sides);
a class 2 row is backed wherever a scored dump reaches one. Its reader
(`get_attrition`'s divisor) ~~is not wired, parked 4162b~~ is wired by item
4159's third residue: `calc_anti_attrition` hands the single to the
player's attrition state (`Resistance::Single`), `get_attrition` takes
`(int)((float)scale × anti_att × 2⁻⁸)` in scalar single precision, and its
Foraging arm (`has_preq(FORAGING_1)` with `UnitData::is_idle`, an empty
order list) answers 0. The Lakota pair's `attrition_stamp2` parting is its
witness (§5).

Verdicts: 33 confirmed, 6 corrected, 3 open (§6.6 lists four). The
corrections that changed a rule: the tier is "holds Logistics / Supply /
Forage", not a tech named FORAGING_n; `Build::activate` dirties for
wonders only; no eager recompute on gain but the Civic-4 arm; nine
patterns, not eleven; class 1 or 2, not 3; the crate does hold wonders.

Confidence:

- **High** on the writer set, exits, order and arithmetic (listing read
  whole, both constants from `.rdata`, bits replayed as f64 and as exact
  rationals rounded per op, agreeing on all 32 states); on the bonus-type
  reading (decompile plus shipped rows); on the timing (complete callers).
- **Medium** on the Mongol init value: the caller's store of `tribe` was
  not traced.

### 6.6 Not established

- **Whether a nomad Mongol's first city raises `0x4000000`.** If it does
  not, `has_tribe_bonus` flips with no recompute. To settle it, grep the
  city founder (`City::init`, `Build::activate` for a city centre) for a
  leader-flags write.
- **Whether `PlayerTech.wonders` carries `has_wonder`'s `+0x72 ≥ 0`
  (captured-city) predicate** for a captured Statue. To settle it, read
  the crate's wonder bookkeeping on a city capture.
- **Whether a lobby's later starting age reaches `set_age`** (and so
  `calc_unit_stats`): read the lobby's age setup.
- **What sets `leader_flags2 & 0x40`**: grep the stores to that flag.
- **The Mongol init value of 512.0** (medium). Check it against a capture
  whose walked leader plays the Mongols.

None changes a plain game's first frames. A capture whose walked leader
researches Forage then Supply or Logistics, or plays the Mongols, would
back every row of the pattern table at once.

## 7. Diplomacy: relations, declarations and hires

## 7.1 Leaves

- `good_deeds`, +0xd4, `int[8]`, by target; the valuation's own units.
- `hire_stamp`, +0x1b4, `int[8]`, by the hired-against slot; a frame.
- `hire_who`, +0x1d4, `int[8]`, by the hired-against slot; a slot, −1 none.
- `blacken`, +0x20c, `int`; a count of repeat declarations.
- `dow`, +0x270, `int[8]`, by target; a count.
- `broke_alliance`, +0x2b0, `int[8]`, by target; a frame.
- `made_peace`, +0x2d0, `int[8]`, by the other party; a frame.
- `last_spoke`, +0x2f4, `int[8]`; always 0.

`frame` is the sim frame. `Leader::init (006e3930)` resets every leaf for
every slot (`Leaders::init` calls it for all ten, with no exit before its
per-slot loop): all to 0, except `hire_who[j] = −1`. `Leaders::clear`'s
memset leaves 0 in all, `hire_who` included, until the next `Leader::init`.
`Leader::reset_score (006e37f0)` touches none. Nothing decays.

## 7.2 The rule

Three writers own the seven live leaves: `Leader::action_declare
(006dab50)` for `dow`, `blacken` and `broke_alliance`;
`Leader::action_respond (006d03c0)` for `made_peace`, `hire_stamp` and
`hire_who`; `Leader::diplomacy (006bc950)` for `good_deeds`.
`LeaderData::log_data (006e5110)` prints all eight, so all are in the
`LEADERDATA` dump.

**`action_declare(me, t, level, quiet, force)`**, in order:

1. return if `t` is already an enemy;
2. turn an allied pair's request into level 1;
3. refuse inside `ALLY_TO_WAR_DELAY` (signed); call `afford_dow` only when
   `quiet == 0`; refuse, or force level 1, on `war_allowed`;
4. **the counting block, only when `quiet == 0`:**
   - block A: if `level == 0` and (`allied(me, t)` or `invaders[me][t] <
     5`, signed): `if dow[me][t] != 0 { blacken[me] += 1 }`, then
     `dow[me][t] += 1`;
   - block B: if `allied(me, t)` still holds: the same pair again.

   `blacken` reads `dow` before that block's own increment. A forced level 0
   on an ally would count twice and pay twice (`pay_dow` at `6dacf6` and
   again at `6dad0f`); no caller reaches it, since the only
   `force = 1` caller, `DropControl::process_drop`, passes `quiet = 1`;
5. **for any `quiet`:** if the pair is still allied both ways,
   `broke_alliance[me][t] = frame`. The target's mirror slot is not written;
6. `set_diplo(me, t, level)`.

**The price** (`pay_dow`, `afford_dow`): the craft `0x29c + t`, Declare
War, at level 0, else `0x2a4 + t`, Cancel Alliance; each `COST2 8g`. Per
good, `get_cost`'s craft arm: `COST2 × SPELL_COST_FACTOR ×
cost_factor_dow`, that being `LeaderData::cost_factor_dow (006da590)`'s
`((t == me or allied both ways) + Declare War) × (ages + 1)`; a Declare
War on a non-ally less `10 × invaders[t]`, floored at 0; then the rares'
tail and the redirect. `afford_dow` is free at war, and at a level not 0
unless allied both ways; else each usable bucket must hold the price.
`pay_dow` takes it off bucket and escrow, each floored.

**Who passes `quiet = 0`**, from all 16 call sites: only the human's
Declare (`CommandPackage::process_declare`, 9473aa) and a human party's leg
of the hire loop below. `Object::take_damage` and `Nuke::do_damage` pass
`!(declarer & 4)`, but each skips a human declarer before the call, so they
never pass 0. `Leader::diplomacy`, `action_respond`'s reject arm
(6d04ed; dead, below), `DropControl` and `ScenarioFuncSet::declare_war` pass 1. So
`dow` and `blacken` move only for a human declarer. `broke_alliance` moves
on any break through `action_declare`: `diplomacy` 6bed1c, a level-0 call
on a mutual ally, ~~6d04ed,~~ the human's Declare, `DropControl`. The 6beceb
call is dead (it needs `t == me`, which the per-target loop skips), and so
is 6d04ed, the reject's ally-attack arm: it asks `is_enemy(leaders[P], P)`
(`6d04a9`), which is 0 for a leader asked about itself (the adjudication
of 2026-11-14, 4.5). The
original's `Game::do_frame` peace-ending and the console verb call
`set_diplo` directly and must not stamp.

**`action_respond(responder, proposer, response)`**, apply arm, after the
goods exchange (§8):

- **Treaty.** `w = responder.dip[proposer].treaty` (+0x6934). If `w != −1`:
  `set_diplo(responder, proposer, max(w, diplos[responder][proposer]))`,
  then the same for `(proposer, responder)`, both signed. If `w == 1`, both
  `responder.made_peace[proposer]` and `proposer.made_peace[responder] =
  frame`, even when the `max` keeps the pair allied.
- **Hires**, reached with or without a treaty, only if `war_allowed`. For
  each `X` in 0..8, `X ∉ {responder, proposer}`, with
  `responder.dip[proposer].attacks[X] != 0` (+0x6968):

      hire_stamp[responder][X] = hire_stamp[proposer][X] = frame
      hire_who[responder][X] = proposer
      hire_who[proposer][X]  = responder

  then responder, then proposer, if not already an enemy of `X`,
  `action_declare(party, X, 0, quiet = !human(party), 0)`. The stamps do
  not depend on the declarations. `attacks[]` is written into both records
  by `Leader::action_attack (006d14e0)`.

**`good_deeds`**, in `diplomacy`'s offers arm (`me` computer, `t` the
proposer, committed; read from the listing at VII-c, `6bf143`–`6c08b5`):

- The arm is skipped (`6bf0e0`) when this pass already cleared the record
  (I had committed, `6be47a`, or `t` had rejected, `6be48d`) and
  `aggression[t]` is 0.
- **An alliance asked** (`treaty` 2; VII-d, from the listing,
  `6bf15a`–`6bf4b2`) runs gates first. Refused (withdraw if I committed,
  else reject) at styles 0/8/11 (the type record's `team_style`,
  `Game+0x24`) when `num_allies (006d6250)` is not 0, at
  any style but 0/7/8/11, or while `Game::is_victory_timer (00594950)`
  (`VICTORY` 0, a live leader's `wonderwin_timer` or `popwin_timer`). Two
  computers with `aggression[t]` 0 ally at once, then `counteroffer[t] =
  0`. Else `S −= (epoch_me + 1) · 200` (at war `· 400`; either halved
  toward zero under `semaphore[0] & 4`, `6bf45a`, which the crate reads as
  clear), +100 for a
  rusher, else −100 for a boomer below epoch 4, −400 with the elimination
  arm's third-party capital holder (`-0x68`), −200 with `LAB_006be372`'s
  racing third party (`-0x54`; dead, since the clock gate refused).
  `action_respond`'s accept refuses an alliance (both withdrawn, both
  records cleared) unless each party's allies are all teammates, `1 −
  num_team_members (006ebf90)(·, 1) + num_allies == 0`.
- `S` is seeded with `good_deeds[me][t]`. Per good in `me.dip[t].offers`
  (positive: mine to give), a give over my decrypted stock sets the
  over-ask flag (`-0x50`). A give, and an ask after a give, is ×4 before
  frame 4500 and ×3/2 (truncating) before 9000 while `weak[t]` is 0
  (`-0x40` is `&weak[t]` and `-0x48` `&strong[t]`, `6bcd8a`). Then `S −=
  resource_value · v / 256`, truncating; a give to a mutual ally of at
  most a third of my stock is free at styles 0/8/11, and elsewhere free
  unless `gift_stamp[t]` is within 4500 frames. A good either leader
  cannot use ends the loop with a refusal (`6bf4de`, `6bf4f1`), and
  `any_proposals` is asked next (`6bf6a5`). ~~The attack requests add flat
  terms~~ The attack requests' terms are scaled by epoch and `blacken`, and
  three of them refuse (`6bf6b2`–`6bfa57`; the adjudication of 2026-11-14,
  A.3′); not carried: no request is set. **From the listing** (item 4298,
  one reading; its journal has the stack slots), per target `X ∉ {me, t}`
  with `me.dip[t].attacks[X] != 0`. Refused when `me` and `X` are mutual
  allies, when `t` and `X` are mutual allies, or when `is_enemy(me, t)` and
  `treaty < 1`. At peace with `X` both ways the term is
  `(25·X.blacken − 100·((t.blacken≠0)+1))·(X.mil+1) + (t.e1+1)·(weak[X] ? 20 : 0)`,
  with `mil` and `e1` the words at `data_encrypted + 0xe8` and `+0xec`. At war
  either way it is 0 if `t` and `X` are at war either way, else
  `(t.e1+1)·(weak[X] ? 120 : 20)`. Then `+X.e1·100` for the capital holder
  (`-0x68`), `+200` for `-0x54`, a negative term halved toward zero if
  `is_ally(me, t)`, and `S += term`. The mutual-ally branch (`6bf7b6`) is
  unreachable (parked 4298a). Each refusal answers (withdraw if I had
  committed, else reject) and falls to `LAB_006bfa57`'s `any_proposals`, so
  a withdraw still reaches the shortfall. ~~**Accepted on recon4298-4**
  (unfiled)~~ **Diff-backed on run1629** (item 4298, 7.5): the human's
  `process_propose_attack 1 2 1131` with 5,000 each of metal and oil,
  accepted on 1186; the French `good_deeds[0]` reads 6139, ours equal, the
  term −600 (`(25·0 − 100·2)·(2 + 1)`: the human's `blacken` 1, the
  Russians' Military 2, at peace both ways and not weak).
- **The request** (`Leader::action_attack (006d14e0)`, the window's Mutual
  Attack check through `CommandPackage::process_propose_attack (00946b30)`):
  `me.dip[p].any_offer = 1`; with a slot named (`whose >= 0`) `clear_agree`
  both ways, then `attacks[whose] = onoff` in both records. The window sends
  `onoff = console.dip[whom].attacks[whose] == 0`, a toggle of the
  issuer's own record (`IFaceDiploNeg::on_check_clicked@00803bd0`).
- **The shortfall's selector is `aggression[t]`**, not the treaty:
  `6bfa6f` tests `*-0x28`, `&aggression[t]`, whose one store is `6bcd78`.
  `epoch` is `data_encrypted + 0xe8`, the Military line; `x` is 100 at
  difficulty < 2, else 50, and only while `weak[t]`.
  - 0: unless `is_tribute_period(t, me)`, `S += epoch_t · x`; for a
    `treaty` of 1, `S −= (epoch_me + 1) · strong[t]` when `strong[t]`,
    not `weak[t]` and `t.wars == 1`; else +100 per difficulty gate (< 2,
    < 3) while `t.dow[me] < 2`, and `100 · epoch_t + 100` while
    `t.dow[me] < 3` and `weak[t]`. `need = −S`.
  - set: `S' = S + epoch_t · x − (epoch_me + 1) · strong[t]` (the last
    outside multiplayer), −50 for a rusher or +100/+50 (difficulty < 3)
    for a boomer below Military 4, +100 at difficulty < 2; `need =
    (epoch_me + t.blacken + 1) × (100, or 50 under semaphore[0] & 4) ×
    ((strong[t] != 0) + 1) − S'`.

  Then `need −= 99` if `counteroffer[me][t] != 0`. The decompile's `+0x19`
  on a `uint *` is `+100` in the listing (`6bfde9`).
- An over-ask refuses (withdraw if I committed, else reject) unless `need
  > 0` and I give; that arm (`6c035d`) is §8.2's refusal (item 5558).
- Accept, on `need <= 0` with the over-ask flag clear: `counteroffer[t] =
  0`; **only if `any_proposals(t)`**: `action_respond(t, 1)`, `need += 50`
  if `weak[t] != 0` and `!is_tribute_period(leaders[t], me)`, then
  `good_deeds[me][t] −= need`. Without a pending proposal it returns
  before the store.
- So the balance enters twice: an accepted deal leaves `2·good_deeds +
  surplus (+99 for a pending counteroffer) (−50 when weak)`. Port it
  doubled; it is what the listing does.

**`last_spoke`**'s one store is `Leader::init`'s clear to 0; no
sim reader.

**Readers that change a decision.**

- `dow`: own diagonal `dow[me][me]` floored at 1 divides `weak` (6bcf0a);
  the quotient is stored (6bcf27) before the walk over who is at war with the
  target reads it back as mine (6bcf64; `docs/RECGAME.md` §221);
  `leaders[t].dow[me] < 2` gates the peace arm for a human target (6bd871);
  `< 2`/`< 3` lift the alliance valuation by +100s (6bfdcd); `!= 0` picks a
  taunt (6c00cd). 6c0966 reads the diagonal too (always true for a
  non-self target).
- `blacken` (always `leaders[t].blacken`): gates `< 4` (peace arm 6bd87e,
  demand arm 6be667), `< 2` (race coin 6bdc3b), `>= 2` (alliance logic
  6c0b1a), `== 0` (text only, 6c017e); factors `(blacken + 1)` in the demand
  size `(25·epoch + 25)·(blacken + 1)` (6be7ec) and the alliance `need`
  (6bfcf4); `(blacken != 0) + 1` in two cost terms (6bf8d5, 6bf940);
  `consider_tribute`'s `100·blacken` floor for a computer receiver (§8).
- `hire_stamp`/`hire_who`: a stamp on `t` under 13500 frames forces
  `aggression[t] = 1` (6bdc8a); the mine coin, drawn first, clears it only
  with none or one over 4500 (6bdce2); `t` my ally, `me.hire_who[l] == t`
  within 9000, I at war with `l` and `t` not, forces it (6bdd87); a stamp
  within 13500 diverts the demand arm to war (6be680). 6bdd57 compares
  `leaders[l].hire_who[me]` with `l` itself and cannot pass.
- `broke_alliance`, `made_peace`: `frame − max(mine[t], theirs[me])` against
  `ALLY_TO_WAR_DELAY` in `action_declare`'s refusal and `Unit::process_attrition
  (005e11a0)`; also `Options::do_declare_war (007216b0)` and
  `IFaceMainBase::draw_timers (0080b060)`. `ALLY_TO_WAR_DELAY` and
  `_GRACE` load −1 (`Constants::init (00569a90)` defaults; no shipped XML
  names them), so no outcome depends on either leaf; both are dump and
  checksum words a port still writes.
- `good_deeds`: only the next valuation's seed.

## 7.3 In the crate

- **The declaration** (VII-b1): `Sim::action_declare`, `afford_dow`,
  `pay_dow`, `dow_price` in `crates/sim/src/leaders/declare.rs`, beside
  `Sim::set_diplo` and never in it; `command().action_declare` is the
  Declare's door; `SpellType::cost2` is `COST2`.
- **The accept** (VII-c): `Declared` keeps `good_deeds`, `made_peace`,
  `hire_stamp`, `hire_who` (−1); the treaty arm and hires are
  `Sim::treaty_and_hires` (`tribute.rs`); the offers arm, styles 0/8/11's
  arms, `action_treaty`, `any_proposals` are `leaders/diplomacy/offers.rs`
  (doors `command().action_treaty`, `action_respond`; tests
  `leaders::diplomacy::offers::tests`).
- **The readers** of `dow` and `blacken` in `Leader::diplomacy` (the
  `weak` divisor, the peace arm's clearing gate, the race coin) and the
  two hire readers (6bdc8a, 6bdce2) read the leaves since VII-c.
  ~~The third parties' hire arms~~ (6bdd57 cannot pass; 6bdd87 is
  `Sim::ally_left_the_hire`, item 5547). **SEAMs** left: style
  7's alliance gate, ~~the computer's own proposals past the top scorer's~~
  the computer's own alliance at peace (items 5537 and 5571
  carry the rest, §8.2, `Sim::own_proposals`; item 4496 the top scorer's,
  `Sim::top_scorer_alliance` in
  `leaders/diplomacy/alliance.rs`, its draw at 6c0980 and its emitter), the
  ~~`6c035d` arm, the demand arm~~ (`Sim::refuse_or_declare`, item 5558;
  `Sim::demand_or_declare`, item 4331), the neutral propagation.
- **The alliance** (VII-d): `leaders/diplomacy/alliance.rs` (the gates,
  `num_allies`, `num_team_members` off `LeadersState::team`,
  `is_victory_timer`, `alliance_open`; tests
  `leaders::diplomacy::alliance::tests`).
- **Trap.** `crates/sim/src/combat/take_damage_view.rs:34` names `0x4`
  `LEADER_OUT`; it is HUMAN.
- **Checksum.** `blacken`, `dow`, `broke_alliance`: `leader_declare_leaf`,
  off `LEADERS_HELD_OUT` since VII-b1 (47 → 44); `made_peace` since
  VII-c (37 → 31, with §8's and §9's five); `good_deeds` since 4159r19
  (6 → 5, 7.5); ~~`hire_stamp` and `hire_who` stay `(unheld)`, held with no
  mover a walk computes~~ `hire_stamp` and `hire_who` since item 4298
  (run1629, 5 → 2 with `tributes`, 7.5). Since 4159r19 `diff::leader`
  compares all three rows, with §8's `tribute_demanded` and `tributes`
  (4159r18a).
  The answer is a constant for all eight in an all-computer
  style-1 game: 0, and `hire_who` −1 per slot after `Leader::init`.

## 7.4 Reached by a plain game

**An all-computer skirmish at team style 1 reaches none of the event
writers.** No `action_respond` is ever called there (§8.4), so
`made_peace`, `hire_stamp`, `hire_who` and `good_deeds` (which needs
`any_proposals`) stay at their reset. No computer passes `quiet = 0`, so
`dow` and `blacken` stay 0. `broke_alliance` is open (7.6).

With a human: his Declare counts `dow`, a second on the slot `blacken`; a
proposal or answer reaches `made_peace` and `good_deeds`; an attack deal
with three leaders and war allowed reaches the hires. Styles 0/8/11 reach
the deal writers without a human. No Conquer the World or multiplayer path
is needed.

## 7.5 How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/diplomacy-relations-*.md`); ~~no diff backs
it yet~~ the declaration is diff-backed since VII-b1 (below). Verdicts: 87 confirmed, 12 corrected, 2 open.
**A blind second reading of the five decision arms** (the alliance gate,
the counteroffer, the peace accept, the computers' alliance, the
declaration's price) was adjudicated on 2026-11-14
(`docs/audit/2026-11-14-leaders-diplomacy-adjudication.md`): of 47
claims 38 agree, 5 are true where this section was silent, 3 are
corrected in 7.2 and 8.2; what still rests on one reading is listed there.

The corrections that changed a rule are in 7.2 (listed in
`docs/journal/2026-11-13-item-4159-VII-d.md`).

Confidence is **high** on every store, gate and reset, each read in the
listing, and on `S` since VII-c read it term by term there.

**Diff-backed (VII-b1).** `diff::leader` compares the three leaves on
every record; run1575's 987 (`dow[1]` 1, `broke_alliance[1]` 986) and
1002 (`dow[1]` 2, `blacken` 1) with the wealth, run1078's 912.

**Diff-backed (VII-c): the French accept of 1027, computed** off the
human's `process_treaty 1 1 1021` and `process_accept 1 1027` (inputs).
Need 0: `good_deeds` 0, the adjustments skipped while the human holds the
French gift of 966 as tribute. On 1028 `diplos` 1 and `made_peace` 1027
both ways and `treaty` −1; `treaty` 1 on 1022, 2 on 1042; ours equal
(`run1575_s_peace_is_the_french_answer`; it parts without the proposal,
`..._parts_without_the_human_s_proposal`). The rest of the arm rests on
the reading and the fixtures.

**Diff-backed (VII-d): the French answer of 1051, computed** off the
human's `process_treaty 1 2 1041` and `process_accept 1 1051`. No ally,
no clock, a human asking: price `(1 + 1) · 200` = 400 at peace, `S` −400,
need 400, the counteroffer. On 1052 `counteroffer[0]` 1 and both `agree`
0, ours equal (`run1575_s_alliance_is_found_short`; it parts without the
proposal). Forced to accept, the word parts on 1052. The other gates and
terms rest on the listing and `leaders::diplomacy::alliance::tests`.

**Diff-backed (4159r19): `good_deeds`, computed** on run1628
(recon4206-4 filed, `docs/RUNS.md`): run1575's game with the peace bought
for 2,000 metal, four `process_tribute 1 4` (1024 to 1027, 500 each, read
off the human's own `dip[1].offers[4]`) staged as `Sim::action_offer`,
then `process_accept 1 1031`. The human's commit forces the French pass on
1031; its offers arm values the 2,000 metal as a surplus, accepts, and
stores `good_deeds[0] −= need`. The record moves the French
`good_deeds[0]` 0 → 1328 on 1032, and ours is 1328 on all 119 blocks from
1032 to 1150. The walk holds 1150 of 1150 against run1628's own trace
(`run1628_s_good_deeds_are_the_french_answer`). With the tributes left
unstaged ours stays 0 and parts on 1032
(`..._part_without_the_tributes`). Backed: the accept's store, and the
valuation's sum on one metal give at peace. **Not established:** how the
1328 splits into terms. `need` is −1328 only if no other term enters (a
metal `resource_value` of 170, `⌊170 · 2000 / 256⌋`), and that is not read
off our walk. Also not established: the doubling with a non-zero seed (the
balance was 0), the ×4 and ×3/2 give scales, and the `weak` +50.

**The take (items 4206, 4207; the story is
`docs/journal/2026-11-13-item-4159-VII-c.md`).** run1575, run1482's
three-seat lobby at style 0, moves every §7 leaf the window reaches but
`hire_stamp`, `hire_who` and `good_deeds`. `Sim::set_diplo` runs
`Armies::diplo_change(this)` on every level (`Leader::set_diplo
(006ec6a0)`; an equal set returns first), which held the word past 1099;
it is **1150 of 1150 computed** (`run1575_s_word_is_pinned_as_found`).
Not ported from `set_diplo`: ~~the alliance-break eject~~ (built by item 5688,
`docs/RECGAME.md` §276), ~~the `ally_mask`
bits (4206c)~~ (ported by item 4388, below), the third-party message, ~~the alliance's victory test~~
(ported by item 5529, §10.2), `recalc_borders`.

**Diff-backed (item 4298): the attack deal, computed** off the human's
window commands on run1629 (inputs, read off the record): `process_treaty 1
-1 1116` (the alliance unticked), `process_propose_attack 1 2 1131`, twenty
`process_tribute` lines (metal on 1147..1156, oil on 1157..1166; each 500,
the shift the script holds, `IFaceDiploNeg::on_button_clicked@00804320`:
100 a click, 500 with shift, the giver's stock with alt) and `process_accept
1 1186`. The French offers arm values it with the attack term and accepts;
the hire loop and the commit's attack price follow. Our walk holds run1629
whole, 1300 of 1300 draws, and every diplomacy leaf ours carries agrees on
every block 1074..1300 (59,247 rows, none parting;
`run1629_s_word_is_pinned_as_found`). On 1187: the human's `hire_stamp[2]`
1186, `hire_who[2]` 1, `tributes[2]` 640, `dow[2]` 1; the French
`hire_stamp[2]` 1186, `hire_who[2]` 0, `good_deeds[0]` 6139; ours equal on
each. Four mutations each part it: the terms dropped (`good_deeds[0]` ours
6739), the `attacks` store undone (all three hire leaves, `dow[2]`), a
tribute of 100 a click (ours 827), the at-peace 100 read as 50 (ours 6439).
run1629's packet at 1190 holds `hire_stamp`, `hire_who` and `tributes` on
the leaders line, ours equal (`packets::run1629_take_packet`).

## 7.6 Not established

- **`cost2` letters outside `ftgkmo`.** `Type::load_cost` puts them in slot 0
  (food), and `load::cost_slots` reads such a field as free. Two crafts write
  them (`2w/2m/2c/2o/2f`, `50t/50s/50g/50w`; `docs/RECGAME.md` §16.3, parked
  4811a).
- **Declare on a locked teammate.** Whether the interface offers it under
  style 1 (then it becomes level 1, counts `dow` once and stamps
  `broke_alliance`). `IFaceDiplo*`'s Declare enabling, or a capture.
- **`broke_alliance` at all-computer style 1.** 6bed1c is in the demand arm,
  gated off at style 1. Whether the level-0 sites 6be1ef, 6be210 (a target
  not at war, rush rules) or 6c04df can name a mutual ally was not traced.
  Reading 6be067–6be1ad's entry, or a capture with a team and rush rules,
  settles it.
- **The declaration's other arms**: a reading and a fixture
  (`leaders::declare::tests`), no capture: five invaders, a `quiet`
  stamp, the refusals, a forced ask, the price's rares and redirect. Not
  carried: the team tail (`is_team` is false at style 0) and `has_spell`'s
  false arm (every craft ships `PREQ0 None`).
- ~~`good_deeds`'s `S` term by term~~ (VII-c, 7.2). Not carried: the
  scenario's fixed answers~~, the attack requests' terms~~ (item 4298).
- ~~**The computer's own alliance proposal draws before it asks who its
  target is** (`6c0980`, ahead of the human test `6c0993`, the style test
  and `aggression`'s at `6c0a2e`). With four or more leaders outscoring
  `me` and the top scorer its target, a style-1 game draws `game_random`
  there and the crate does not. No floor has five live leaders standing
  so; a capture that does is its falsifier (the adjudication of
  2026-11-14, X.1).~~ Carried by item 4496 (`Sim::top_scorer_alliance`),
  diff-backed by run1651's draws: the 2017 sample's computer 4 draws there
  on 4328 against the person, the top scorer, with four above it, and again
  on 4520 (computer 1) and 4840 (computer 4); each coin is refused by the
  drawer's allies. The emitter (an odd coin to a human with neither side
  allied, style 0, 8 or 11) rests on the listing alone: no capture has
  reached it.
- `walk_data` and `load_leaders_chunk` copy `last_spoke` and the rest on a
  load; neither originates a value.
- ~~**The hires, rehearsed and not filed**~~ (item 4298: a diff on run1629,
  7.5). The attack check is offered only for a leader the console has met
  (`IFaceDiploNeg::update_visibility`, `treaties[L] & 1`), an interface
  rule no walk reaches.
- **The attack terms' other arms** rest on the listing (item 4298's one
  reading) and the mutations: at war with `X`, `weak[X]`, the capital
  holder's and the racer's adds, the ally's halving, and the three
  refusals. run1629 walks only the at-peace term with `weak[X]` 0.

## 8. Diplomacy: tribute, gifts and counteroffers

## 8.1 Leaves

- `tribute_stamp`, +0x174, `int[8]`, receiver's record, by giver; a frame.
- `gift_stamp`, +0x194, `int[8]`, giver's record, by receiver; a frame.
- `counteroffer`, +0x314, `int[8]`, indexed by the proposer; 0/1.
- `tribute_demanded`, +0x334, `int[8]`, indexed by the target; 0/1.
- `tributes`, +0x498, `int[6]`, one per good; whole resource units.
- `tribute_sent`, +0x860, `int`; whole units, unscaled.
- `tribute_received`, +0x864, `int`; whole units, after the giver's scale.

`frame` is `Game::frame`; every comparison is signed.

## 8.2 The rule

**The deal record.** Each leader holds `dip[8]` (`Diplomacy`, at +0x692c):
`agree` +0, `any_offer` +4, `treaty` +8, `offers[6]` +0xc, `dows[6]` +0x24,
`attacks[8]` +0x3c. `Leader::action_offer (006d1780)` adds an amount to
`A.dip[B].offers[r]` and subtracts it from `B.dip[A].offers[r]`; it
refuses a positive amount the giver's bucket cannot cover on top of what
is offered, and runs `clear_agree` both ways. A positive
slot in `A.dip[B]` means "A gives B". `action_tribute` and
`action_demand_tribute` route through it; none writes a leaf here.
`Leader::init` sets every record to `Diplomacy::clear_all (0047e030)`
(`treaty = -1`).

**Setup writers.** `Leader::init (006e3930)` zeroes `tribute_stamp`,
`gift_stamp`, `counteroffer`, `tribute_demanded` and `tributes` in two loops
that run whatever its tribe argument, after the memset branch. It also calls
`Leader::reset_score (006e37f0)` (also called by `Setup::build_game
(005ac190)`), which zeroes `tribute_sent` and `tribute_received`. With the
header's bulk writers, these are the only resets; none runs in a match.

**`Leader::action_respond (006d03c0)`**, `T` answering `P` with 0
(withdraw), 1 (accept) or 2 (reject), the only `action_*` storing a leaf.

1. **Entry, every code:** `T.tribute_demanded[P] = 0` and
   `T.counteroffer[P] = 0`, before any branch.
2. **Commit** (code 1, `T.dip[P].agree != 1`). For each good both leaders
   can use, `T` must hold `bucket[r] >= max(offers[r], 0) + price[r]`, or the
   accept is refused. Then, for each such good with `o = T.dip[P].offers[r]
   > 0`:

       bucket[r] = max(bucket[r] − o, 0)
       escrow[r] = max(escrow[r] − o, 0)
       tributes[r] += o            (the unclamped o)

   A second pass does the same with `price[r]`, an attack request's price
   in `T.dip[P].attacks[]` (0 unless `T` is human, `leader_flags & 4`;
   assigned per named slot, not summed, so the last one named sets it,
   `6d06a4`), and
   stores `T.dip[P].dows[r] = price[r]`. Then `agree = 1`, and
   **`P.agendas[T] |= 4`** (`6d088c`, right after the `agree` store at
   `6d0873`): `P`'s next `Leader::diplomacy` pass at `T` runs off its
   cadence. Item 4152's readings missed this write; VII-b2's sizing found
   it as run1575's parting on the human's `agendas[1]` at block 967
   (theirs 4, ours 0), and it is why the French pass runs on 1027. The
   deal executes now if `P` had agreed, or if it asks no treaty, no
   attack and nothing of `P` (a pure gift); otherwise it waits.
3. **Exchange** (any treaty but 2). Each side's `dows[r]` is first credited
   back to its own bucket and zeroed. Then, per good both can use, with
   `gT = max(T.dip[P].offers[r], 0)` and `gP = max(P.dip[T].offers[r], 0)`:

       T.bucket += scale(P, gP);  P.tributes[r] −= gP
       P.tribute_sent += gP;      T.tribute_received += scale(P, gP)
       consider_tribute(T, P, gP, r)
       P.bucket += scale(T, gT);  T.tributes[r] −= gT
       T.tribute_sent += gT;      P.tribute_received += scale(T, gT)
       consider_tribute(P, T, gT, r)
       T.tributes[r] = max(.., 0); P.tributes[r] = max(.., 0)

   Then `Diplomacy::clear_all` runs on both records (no ledger touched).
   **The `dows` residue:** the refund never lowers `tributes`, so a human's
   paid attack price stays in `tributes[r]` until the next `Leader::init`.
   No decision reads it, but the dump and the checksum do, so a port keeps
   it. The second `dows` zeroing hits `P.dip[P].dows[r]` (0 over 0); a port
   may zero `P.dip[T].dows[r]` instead, or nothing.
4. **`scale(G, x)`** is `LeaderData::scale_tribute (006d5240)` on the giver:
   `pct = epoch[2]·commerce_tribute + base_tribute`, floored at 1, where
   `epoch[2]` is the Commerce line. `pct >= 100` returns `x`. Otherwise it
   returns `(x·pct + c)/100`, with `c` 0 for `x < 20`, 50 for `x < 100`,
   else 99.

**`Leader::clear_agree (006d1af0)`** (me, partner `p`), called on every
offer change and by `action_respond`. When `me.dip[p].agree == 1`, per good
`min(tributes[r], dows[r])`, then (if `offers[r] > 0`) `min(tributes[r],
offers[r])`, move from `tributes` to the bucket; `escrow` is not refunded. Then `clear_dows`, and `agree = any_offer =
0`.

**`consider_tribute (006d1360)`** (receiver `r`, giver `g`, `amount` the
gross give before `scale`, `good`), called only by the exchange, after the
receiver's credit:

- If `amount <= 0`, it does nothing.
- `gift_stamp[g][r] = frame`, unconditionally.
- `tribute_stamp[r][g] = frame` if `r` is human, or if all of these hold:
  `amount >= 100·blacken[g]` (+0x20c); `r`'s post-credit `bucket[good] <
  3000`; and `good == WEALTH` or `econ[r][good] & 4`.

**`Leader::process_taunt (006b8cc0)`** (§9 has its gate) writes `gift_stamp`
too. Taunts 1..5 ask for goods 0, 1, 2, 4, 5. Both leaders must have
`type_avail(g,1) == 4`. The ask is refused within 4500 frames of the last
gift, under the lock test next. If the computer's stock is `> 149`, and
`teams_locked == 0` or it is neutral, it sets `gift_stamp[me][from] = frame`.
It then runs `action_clear_all`, `action_offer(from, g, stock/3)` and
`action_respond(me, from, 1)`: a pure gift, executed at once, stamping
again through `consider_tribute`.

**`Leader::diplomacy (006bc950)`** (computer `me`, other `k`) stores only
these two.

- **`counteroffer`.** Only when `k.dip[me].agree == 1`, the evaluation
  builds a shortfall `s` (§7.2's, read at VII-c). When `counteroffer[k]` is
  already set, it takes 99 off `s`.
  - If `s > 0`, no good of mine in the deal is positive, and none exceeds my
    stock: `counteroffer[k] = 1`. It asks for the good with the best
    `resource_value` (at least 0x40; never KNOWLEDGE; default WEALTH),
    rounded up to 100, and calls `clear_agree` both ways.
  - `s <= 0`: accept if `any_proposals`, charge `good_deeds[k]` (+50 if
    `weak[k]` and no tribute period), `counteroffer[k] = 0`.
  - Reject, the `6c035d` arm's tail (a positive `s` with a give of mine):
    `k.got_diplo_message = frame`, `counteroffer[k] = 0`, then
    `action_respond(me, k, agree == 1 ? 0 : 2)`. The over-ask's refusal
    (`6bfe47`–`6bffea`) stores only through `action_respond`. The arm
    goes to this tail with no draw at `treaty` 2, `aggression[k]` 0, war
    either way, a mutual alliance or `war_allowed` 0; else it draws
    `game_random` (`6c03e1`) and on an odd draw answers what `k` committed
    to (0 or 2, as the tail) and declares (`action_declare(me, k, 0, 1,
    0)`) with no store of its own. **Built by item 5558**
    (`Sim::refuse_or_declare`); the tail at `aggression[k]` 0 is
    diff-backed (`docs/RECGAME.md` §219), the other four gates, the coin
    and the declaration are one reading and fixtures.
    **No ~~ordinary~~ game draws the coin** (§219.2; the pass of
    2026-12-23, A1): with `aggression[k]` set only war reaches this arm,
    a scenario's settings 1 to 3 leave before it, and only a saved
    scenario's byte of 4 or more would not.
  - At style 0/8/11 (or 7's case), `num_allies == 0`, no victory timer,
    both computers, `aggression[k] == 0`: `counteroffer[k] = 0` (an
    alliance accepted at once; otherwise its price enters `s`, §7.2, and a
    human's alliance asked for nothing is found short: run1575's 1052).
- **`tribute_demanded`.** The demand arm runs at team style 0/8/11, or
  style 7 with team 8; any other style skips it. It needs peace both ways,
  `aggression[k] != 0`, the rush rules passed, `!is_tribute_period(me, k)`,
  and `frame >= (3·d + ((seed + who) & 7))·300`. Here `d` is `4 + seed%3`
  for a rusher, `8 + seed%6` for a boomer, else `6 + seed%5`. It declares war
  instead if any of these holds: the cleared-agreement flag; `k.blacken >=
  4`; local `-0x30`; `hire_stamp[k] != 0` and `frame − hire_stamp[k] <=
  13500`; or `k.bucket[WEALTH] < D`, with `D = (epoch + 1)·(k.blacken +
  1)·100`, `epoch` read from `me`'s `data_encrypted + 0xe8` xor 0x63187.
  Otherwise it composes a demand (a random start; the non-WEALTH,
  non-KNOWLEDGE goods `me` is short of; `−min(k stock, D)`; a WEALTH ask),
  calls `action_respond(me, k, 1)`, and then sets `tribute_demanded[k] = 1`.
  It stays 1 after `k` pays, until `me`'s own next `action_respond(me, k,
  *)`. **Built by item 4331** (`Sim::demand_or_declare`,
  `leaders/diplomacy/offers.rs`), from the listing (`006be54c`–`006be98d`):
  the gate is `is_tribute_period(me, k)` and `frame < local_40` (`ebp-0x3c`,
  written once at `6bcbcc`: the planned war's frame, `((seed + who) & 7 +
  3·d)·300`), either sending the pass to `LAB_006bed3f`, whose head answers
  a proposal `k` committed to (withdraw if I had committed, else reject)
  before the rush-rules message; the hire test is `frame − hire_stamp[k] <=
  13500` (`6be68d`); on war, a proposal `k` committed to is answered, and
  with war allowed `k.got_diplo_message = frame`, `agendas[k] |= 8` and
  `action_declare(me, k, ally ? 1 : 0, 1, 0)`. The demand clears the deal,
  draws its start (`+0x1da0`, `% 6`), and over the six goods from there
  counts each not WEALTH or KNOWLEDGE that both can deal in, `me.econ[g] &
  0xc == 4` and `me.bucket[g] < 1000`; past the first it draws again
  (`+0x1e3f`) and keeps the good on `% count == 0`. A kept good `k` holds
  more than 49 of is asked `−min(k stock, D)`; every other counted good
  adds `(25·Military_me + 25)·(k.blacken + 1)` to the WEALTH ask, which is
  `−min(ask, k's WEALTH)`. Then the commit, `agendas[k] |= 8` and the
  store. **`seed` is `Game::info.seed`** (`Game+0x10`, the lobby's
  `(int)seed`, 12345 on run1646), which `Setup::build_game` gives
  `game_random` and does not change (`Sim::info_seed`, item 4387).

**The pass at a mutual ally** is no end of it: §8.7 (item 5547).

**The victory arm** turns on a holder or researcher of World Government: `docs/RECGAME.md` §241 (item 5600). **It turns on a person who leads the
score too**, whatever `VICTORY` is: §278 there (item 5690).

**What a computer says of its own** (item 5537; `6c0a2e`–`6c15e8`). With
nothing committed to `me`, no proposal standing and `aggression[k]` (+0x210)
0, past the top scorer's alliance, in order:

1. **An alliance**, at peace and not allied: war allowed; `frame >= ((7·me +
   seed) % 15 + 15)·900` (the 15 is `[ebp−0xb0]`, written once at
   `6bca37`; `seed` is `Game::info.seed`); not a human `k` under a seed
   divisible by 8; not `k.blacken >= 2` with neither rival noted; `me`'s
   score under `k`'s; neither with an ally; style 0, 8 or 11 (7's team-8
   seats refused); and a third party in play, allied with neither, that is
   a noted rival or scores at least both. The proposal (`6c0d8b`–
   `6c0f45`) is a SEAM; its gate is `Sim::own_alliance_wanted`.
2. **A peace**, at war (`6c0fa1`): `action_clear_all`, `action_treaty(me, k,
   1)`, **the gift** (`6c0fdb`–`6c10f5`), `k.got_diplo_message = frame`,
   `agendas[k] |= 8`, `action_respond(me, k, 1)`. The gift, from frame 9,000
   while `weak[k]` (+0x250), is `max(1, k's Commerce + 1 + 2·the ages me
   trails k by)·100` of goods from a drawn one on (`6c1009`; `docs/RECGAME.md` §225).
3. **The peace's one message** (`6c13ad`): not at war, not allied both ways,
   `agendas[k] & 0x48` 0, and `k.got_diplo_message` 0 or at least 0x2a3
   frames old: `agendas[k] |= 0x40`, `k.got_diplo_message = frame`. The text
   goes to the console's own leader alone and draws `0xeb697c`, the
   interface's stream; to anyone else nothing is drawn at all.

**Into `6c13ad`**: from `6c0f55` (`k` is `me`), `6c0f77` (at peace),
`6c0f9b` (a scenario's setting), and the peace's ends (`6c12a9`, `6c13a5`),
where it refuses. None at style 1: `6bdf25` sets `aggression` on non-allies.

**Readers that change a decision.**

- `is_tribute_period (006d5b90)` reads `tribute_stamp`: over slots `i`
  (not `me`, `leader_flags & 1`), the first that qualifies (`i == p`;
  `is_ally(L[i], p)` after frame 0, equal lobby team `0..3` at frame 0; not
  a team-8 `i` or `p` under style 7) decides: stamp 0 → 0 for the whole
  call (`6d5c8e`), `frame − stamp < 3000` → 1; an older stamp passes to
  the next slot (`6d5c9d`). Callers: `diplomacy` ×3, `Army::do_marching (006f3df0)`,
  `Army::find_target (006f69b0)`.
- `gift_stamp`: the taunt refusal, and `diplomacy`'s ally pricing: my
  give to an ally up to `stock/3` (×4 before frame 4500, ×3/2 before 9000,
  under a flag) is free at style 0/8/11, else free unless `gift_stamp[k] !=
  0` and `frame − gift_stamp[k] < 4500`, which charges
  `resource_value·ask/256`.
- The cadence of `diplomacy` reads `counteroffer` and `tribute_demanded`.
  The period `P` starts at 0x800. When `me.dip[k].agree != 1`, it becomes
  0x2000 if `tribute_demanded[k]`, then doubles if `counteroffer[k]`. If
  `agendas[k] & 8 == 0`, it shifts right by 2 (unsigned). The pass fires
  when `(P − 1) & ((k + 8·me)·(P >> 6) + frame) == 0`. A `tribute_demanded`
  also picks the war message.
- `tributes`: `clear_agree`'s caps and the exchange clamps.
  `LeaderData::log_data` dumps it (`6e7515`).
- `tribute_sent`, `tribute_received`: only `AchieveChartPane::set_chart_data
  (007f2c40)`, no sim reader.

**The demand's game** (item 4316; DECISIONS 138 §1): run1646 (recon4316-1,
run1575's lobby at `DIFFICULTY 4`, the human allied with the French on 902)
prints the French `tribute_demanded[0]` 1 from block 6081, the arm's demand
branch as item 4300's packet predicted it. Our walk of it stands at
**5496** (`RUN1646_WORD`), 585 frames short of the pass on 6080. None of
the partings closed on the way was this arm's: item 4316's two were the
caravans' (`docs/CARAVAN.md` §3, §4: the `BASE_BONUSTYPES` gate on an
allied partner city), and item 4322's, on 3037, was a finished wonder
taking the rival's site of its type (`docs/CITIES.md` §4, the wonder row:
the Russian `2/2030` disbanded the French `1/2027`, whose
`remove_from_city` replanned the French capital, `1/2019` first), and
item 4325's, on 3718, was the pathfinder's diplomacy wall
(`docs/PATHFINDER.md` §5: the Russian citizen `2/116`'s search on 3450
priced four steps into a peaceful owner's cells 5044 and 5052 there and 44
and 52 here, so theirs crossed the water and cast its transport on 3718).
So `tribute_demanded` stays held out. **5496 is not this arm's** (item
4331): both sides' Russians turn on the French there through the victory
arm (`turn_on`, no draw; theirs prints `set_diplo`'s third-party sound and
then `ally_diplo`'s, so `action_declare`'s allies' tail pulled the human
in: `006dadb5`, each ~~in-play~~ seated third party, a defeated one too
(item 5548, `docs/RECGAME.md` §217), allied to one side alone takes
`ally_diplo` to the declared level, `is_team(·, ·, 0)` being `is_ally`
past frame 0; built by item 4331 as `Sim::action_declare`'s step 7); the Russians' own `local_40` is
6300 in theirs, past the frame. The parting is the next draw: ours' 12
`find_target` city scores against theirs' 12 and one forts-pass draw
(`6f8026`, `find_target+0x167b`, after the fifth city score), the forts
pass of `docs/ARMY.md` §12 that this crate ~~keeps as a seam~~ **builds
since item 4341**: the walk's word moved 5496 → 5622, ours 187 → 171 draws
on 5496 against theirs' 171, index 5 `+0x167b` on both. **The seed
was mended by item 4387** (`Sim::info_seed`). ~~On 5622
the walk parts first elsewhere: ours 123 draws to theirs' 132, index 0
ours `Unit::do_move+0xe84`, theirs `PathFinder::astar_path+0x1697`.~~
**Moved by item 4354 to 5668**: 5622's parting was army `2/1`'s target,
chosen on 5496 (`docs/ARMY.md` §12's raid-1 level arm read a seam's
score; run1655b's packet). On 5668 ours 112 draws to theirs' 129, index
3 ours `Guy::set_anim+0x97a < Guy::move`, theirs `Unit::do_move+0xe84`.
**Items 4360 and 4374 read 5668 back to the Russian nuke of 5667**, word
unmoved (their entries in the journal): no score term parts, only which
building the blast strikes first.
**Item 4377 moved the word to 5677.** The ring is theirs now
(`Sim::nuke_ring_cells`: `MOVE_441` outward, each cell's chain head
first). Ours' blast centre was wrong, though: the silo strike skipped the
forts and wonders loops (`Object::do_launch` `650150..65052c`), so on 5517
`2/2035` aimed at `1/2000` (104,166) where theirs aimed at the wonder
`1/2033` (1000 ×10 ×100 / 6 = 166,666).

## 8.3 In the crate

`crates/sim/src/leaders/tribute.rs` (item 4159's step VII-b2):
`Diplomacy`, `dip[8]` and the seven leaves per leader
(`LeadersState::tribute`); `Sim::action_offer`, `action_clear_all`,
`action_clear_tributes` (item 5326, `docs/CLIENT_INPUT.md` §51), `clear_agree`, `action_respond` (withdraw, accept, reject; the commit, the
wait and the exchange), `consider_tribute`, `scale_tribute` (`Tuning`'s
`base_tribute` 51 and `commerce_tribute` 7, loaded and checked against
`rules.xml`) and `is_tribute_period`. Its fixture tests are
`leaders::tribute::tests`.

- **`is_tribute_period` is live** in both army readers
  (`crates/sim/src/ai/army.rs:3262`, `do_marching`;
  `crates/sim/src/ai/army/target_gate.rs:527`, `find_target`).
- **`Sim::diplomacy_with`'s cadence** reads `agree`, `tribute_demanded`
  and `counteroffer` (`crates/sim/src/leaders/diplomacy.rs:176`). The
  offers arm sets `counteroffer` on a deal found short (VII-c, VII-d,
  `leaders/diplomacy/offers.rs`); the demand arm is not carried.
- **The treaty arm and the hires** are carried (VII-c,
  `Sim::treaty_and_hires`); `Sim::action_treaty` writes `treaty`.
  The alliance's team gate is `Sim::alliance_open` (VII-d).
  **SEAMs**: the reject's human-ally attack arm (dead in the original;
  ~~`action_attack` is not carried~~ `Sim::action_attack` is carried since
  item 4298).
  `is_tribute_period` at frame 0 answers no (every stamp is 0 there) and
  skips no style-7 neutral.
- **Checksum**: `tribute_stamp` and `gift_stamp` are emitted
  (`Sim::leader_tribute_leaf`), and since VII-c `tribute_sent` and
  `tribute_received`, released on run1575's packet at 1090: the accept of
  1027 is computed, and its exchange gives no goods; since VII-d
  `counteroffer`, released on run1575's 1052 (31 → 30). `tribute_demanded`
  ~~and `tributes` are~~ is held, emitted unheld and stays on the list:
  nothing our walks compute moves it. `tributes` is on the line since item
  4298 (run1629's human, 640 of good 2 from 1187, the attack price's
  residue; released 6 → 3 with `hire_stamp` and `hire_who`).
  `coverage.rs` still lists `tributes`.

## 8.4 Reached by a plain game

**An all-computer skirmish at team style 1 reaches no event writer**, so
all seven leaves read 0 throughout and the crate's stubs are exact. Command
routes are interface code, the taunt route needs a human's chat,
`ScenarioFuncSet::*` is triggers, and `diplomacy` originates no deal at
style 1 (demand `6be556`; alliance offers `6c09c8`; peace arm `6bdf56`
with `6c0a39`, as every enemy has `aggression[k] = 1`).

The leaves move with a human (a diplomacy-window deal, or a resource taunt
to an allied computer at any style), or at team style 0/8/11, human or
not. The `dows` residue needs a human. No Conquer the World or multiplayer
path is needed.

## 8.5 How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/diplomacy-tribute-*.md`). Verdicts: 63
confirmed, 4 corrected, 4 open. Since VII-b2 a diff backs the taunt's gift
(below); the rest rests on the readings and the fixtures.

Corrections that changed a rule:

- `counteroffer = 1` needs no positive give of mine and none over my stock,
  not a "clear everything" flag.
- The demand's war test and `D` use `k.blacken`, not a counter.
- `log_data` dumps `tributes`.

Confidence is **high** on every store and predicate, each read in the
listing. It is **medium** on `scale_tribute`'s constants.

**Diff-backed on run1575 (VII-b2)**, the taunt's gift of 966, ours equal
on each (`diff::diplomacy_take::run1575_s_taunt_is_answered_as_the_original_s`,
`packets::run1575_take_packet`). The walk is the take's, held unstaged
through 1026:
- the French food 9,870 → 6,580, the gift `9,870 / 3` = 3,290;
- the human's 120,085 → 121,994, a credit of 1,909. That is
  `(3,290 · 58 + 99) / 100`: the French Commerce 1, so `pct` 51 + 7;
- the human's `tribute_stamp[1]` and the French `gift_stamp[0]` 966;
- the commit's `agendas` write, the human's `agendas[1]` 4;
- on the packet at 1090, the French `tribute_sent` 3,290, the human's
  `tribute_received` 1,909, and every `tributes` slot 0, ours equal;
  released at VII-c, the accept of 1027 computed (8.3).
- (VII-c) the accept itself, its treaty arm and both records' clear
  (§7.5), and `action_treaty`'s writes on 1022 and 1042.

So these are backed by the diff: the commit with its `agendas` bit, the
pure gift's execution, the exchange for a human receiver, the
`x >= 100` rounding, and the two constants at Commerce 1. These rest on
the reading and `leaders::tribute::tests` alone:
- the wait, `clear_agree`'s refund and the reject;
- a computer receiver's predicate (since 4159r19, its bucket clause's
  refusal is backed on run1628, below);
- the `x < 20` and `x < 100` roundings;
- the attack prices and the `dows` residue;
- `is_tribute_period`. Its one live stamp is the human's, and a human
  leads no army.

Witness, **not a pinned diff**: run1086's taunt gift (`docs/audit/parked-archive.md`
3470a). There the ally's `gift_stamp[0]` reads the frame, and every
`tributes` and `escrow` slot reads 0 at frame end.

**Diff-backed on run1575 (VII-d)**, `counteroffer`: the French
`counteroffer[0]` 0 → 1 on 1052 and both `agree` 0, on an alliance asked
for nothing (`process_treaty 1 2 1041`, `process_accept 1 1051`), need
400 (§7.5), ours equal (`run1575_s_alliance_is_found_short`); the take's
packet at 1090 no longer parts on `dip.agree`. So the counteroffer's two
stores (the flag, `clear_agree` both ways) are backed; its message's good
is the interface's.

**Witness, not a pinned diff (the pass of 2026-11-16, third): the demand,
on recon4316-1.** run1575's lobby at `DIFFICULTY 4` with the alliance
lines alone (`tools/gamelog/coverage/alliance4316.cmd`: `meet` 900,
`ally 1` 902), unfiled, the record printed from 5,900 to 6,600. The French
`tribute_demanded[0]` reads 1 on every block from 6081 to 6600 (520 rows;
none in recon4300-2, the same lobby without the alliance). Beside it on
6081: the French `aggression[0]` 0 → 1, `agendas[0]` 64 → 72, `dip[0]`
`agree` 1, `treaty` −1, `offers[WEALTH]` −700; the human's
`dip[1].offers[WEALTH]` +700 and `agendas[1]` 4; `diplos` 2 both ways,
`blacken` 0. Those are the values `step4.py` gave on run1640's packet with
the alliance poked (item 4300's second act): `D` = 700 = (6 + 1)·(0 +
1)·100, the gate 6,000 and the cadence's 6080. ~~Our walk holds that game to
2082 of 6,081 (item 4316), so nothing here is computed yet.~~ Our walk holds
it to its end, 6,600, the demand on 6,080 with it (item 5547).

`tribute_demanded` and `tributes` did not move. ~~One scale reading comes
off recon4206-4's buckets, a rehearsal that was not filed~~ **Diff-backed
on run1628 (4159r19)**, recon4206-4 filed: the human's 2,000 metal
committed on 1031 and exchanged at once, the French metal 10,037 → 11,057
and the human's 120,000 → 118,000 on 1032. That is `(2,000 · 51 + 99) /
100` = 1,020 at the human's Commerce 0 (`pct` 51), ours equal: no bucket
row parts over the walk's 1150 frames. So the commit of a human's positive
give, the exchange to a computer receiver, and `pct` 51 are backed too
(the `x >= 100` rounding again). So are `consider_tribute`'s two outcomes
there: the human's `gift_stamp[1]` 1031, and the French `tribute_stamp[0]`
left at 0, refused by its bucket clause (11,057 ≥ 3,000). The four tributes are
`Sim::action_offer`, staged off the human's record.

## 8.6 Not established

- **The pass at an ally** (item 5547): two arms are diff-backed. The offers
  arm's answer to an attack asked is `docs/RECGAME.md` §216; the last other
  leader at difficulty 4 is run1646, where the French turn on the human,
  their ally, on 6,080. The last other leader by score, the victory clock,
  the top scorer and the hire an ally left are one reading of the listing
  and fixtures: no walk is known to turn on them.
  ~~`6be004`'s own top-scorer test (a human from difficulty 3, past
  `(seed % 10 + 25)·900`, under three leaders over me) is read as false
  (parked 5547a)~~ built by item 5690: `docs/RECGAME.md` §278.
- **The nuke ring's order inside one cell** (item 4377): the chain head
  first, its next link read after the strike, as the listing walks it;
  no capture strikes two buildings in one cell. The silo strike's wonder
  ×100 reads `get_diff` as the game's difficulty.

- ~~**The shortfall formula** (decompile `:2676`–`:2777`) is unread~~ (read
  from the listing at VII-c, §7.2); ~~the `6c035d` arm (a positive shortfall
  with a positive give of mine) is not ported~~ (item 5558, §8.2).
- ~~**Unnamed:** the demand's local `-0x30`, the epoch word at
  `data_encrypted + 0xe8` (`epoch[0]`?)~~ (item 4331: `ebp-0x30` is the
  planned war, the decompile's `local_34`, set at `6bd937`; `+0xe8` is
  Military, `^ 0x63187`), and the pricing's scaling flag. Reading its
  writer settles it.
- **The demand arm on a walk** (item 4331): built from the listing and
  pinned by fixtures only; no walk reaches it, since run1646's French pass
  on the human waits on `local_40` 7800 here (the world seed) against 6000
  there (`Game::info.seed`). Its draws (`+0x1da0`, `+0x1e3f`) and the
  goods it picks are ~~unproven until 6080 is walked~~ walked (item 5547:
  run1646 agrees to its end, 6,600, its demand on 6,080 with it). Item 4382's sweep
  finds ours demanding on a Great Lakes lobby at style 0 (seed 12345,
  difficulty 2: 6081 with the lobby seed, 8129 with the world seed). ~~No
  such game has been played by the original.~~ **Item 4387** mended the
  seed (`Sim::info_seed`) and minted that game; the original played it as
  run1683 and stores the French `tribute_demanded[0]` 0 → 1 on block 6081,
  ours on 6081 too (`the_demand_s_lobby_demands_on_6081`), and every
  `LEADERDATA` key the reader parses agrees on 6070–6100 but `SITE[i].reg`
  (ours 1, theirs 0, every site of both leaders). The leaders line still
  parts on every state from 0 (state 0: ours 40276137, theirs 10260661) on
  a field the record does not print: ours' state-0 image moves with
  `TEAM_STYLE` (`diplos`, `aggression`) and `DIFFICULTY` (`multi_diff`)
  alone, and those three agree with the record mid-game. ~~A ranges take of
  the same file names it (parked 4387a).~~ **Item 4392**: the ranges take
  (run1686, to 40) names it, `diplos[2..7]` (`LeaderData +0x7c..+0x90`) on
  both leaders, ours 0, theirs 1. `Leader::init@006e3930`'s row writes
  `diplos` on all eight slots, so a slot no player takes reads 1 at team
  style 0 (`teams_locked` false) and 0 under locked teams, which is why
  every earlier lobby agreed. The crate kept the row only for seated
  leaders; it now keeps it whole (`ai::Leader::unseated_diplos`, item
  4388's, carried across `init_leader_ai`'s fresh record as `aggression`
  is). With
  `tribute_demanded` emitted, **all twelve lines agree on run1683's 6,401
  states** (`the_demand_s_game_is_whole_on_run1683`); held, leaders parts
  on 6081 (ours 2843059440, theirs 411149553). The demand arm's draws and
  goods are therefore diff-backed on this one walk to 6400.
  **The pass of 2026-11-18, second** (DECISIONS 143 §1) mutated the leaf's
  three touches against that test. The store written 0: red on 6081, the
  same two sums. `action_respond`'s clear removed, and the cadence's read
  removed: each fails nothing, since the take ends 320 states after the
  demand. So the store is diff-backed, and the clear and the stretch to
  `0x2000` rest on §8.5's two readings and the fixtures. Ours walked past
  the take, unpinned: the French declare on 7937 and the human is
  conquered on 10929 (`defeated_by` 1, type 0). ~~Item 4396 has the original
  play that game to its end.~~ **Item 4396**: the same lobby minted to 11,200
  and played by the original (run1691) ends the game itself on 10929, 10,929
  frames, the frame our walk conquers on. **Leaders agrees on all 10,929
  states** (`the_demand_s_game_to_its_end_on_run1691`), and the declaration is
  printed on block 7937 on theirs (`diplos[0][1]`, `[1][0]` 1 → 0), ours on
  7937 too. Units parted from 9981 (the captain mirror's stale copy,
  `docs/COMBAT.md` §44.2, mended by the same item: 10,929 of 10,929). ~~Ammo
  parts from 10075 (10,893 of 10,929), the next word.~~ **Item 4404**: ammo
  parted where a round's target had gone. The original keeps the target's
  `whom`/`ox` on the round until `do_damage` or `check_hit` writes it, and
  ours dropped it at the death (`docs/COMBAT.md` §46.9; run1696 on 10075,
  run1698 on 10177). Mended, **all twelve lines agree on all 10,929 states
  of the game the original played to its own end**
  (`the_demand_s_game_to_its_end_on_run1691`, `RUN1691_AGREED` whole), so the
  game joins parity's set as the seventh (DECISIONS 143 §2). **The cadence's read is diff-backed** there: removed, leaders parts on
  9985 (ours 2254783755, theirs 705512842). **`action_respond`'s clear still
  fails nothing**: the demand arm calls `action_respond(me, t, 1)` just before
  its own store of 1, and the idle human answers nothing, so no game on disk
  clears a live demand. The clear rests on §8.5's two readings and the
  fixtures. **The pass of 2026-11-19** (DECISIONS 144 §1) ran the cadence
  mutation again and got the same two sums on 9985, and bent one ammo sum
  of the take on state 10177: red there alone, 10,928 of 10,929. **The
  conquest itself is in no compared state**: the hook prints no set after
  the tick that ends the game, so the take holds states 0 to 10928. The
  one number both sides give is pinned
  (`the_demand_s_game_ends_on_the_tick_the_original_stops_on`,
  `RUN1691_END`): the original stops after frame 10928 and ours is over
  on state 10929, the human's `defeated_by` 1, the French `won`. What the
  conquest writes after that tick is not compared.
- **`scale_tribute`**: the load scale of `commerce_tribute` and
  `base_tribute` (`Constants::init`), and its rounding branches, which were
  not re-listed. A deal captured above Commerce 0 pins them.
- **run1086** (the zeros; a predicted human `tribute_stamp[1] = 661`): a
  packet check makes them a diff. No walk holds it.
- **The `this` of the exchange's second refund** is `P`: the decompile
  prints an unset local, and the listing loads `P`'s record into `ecx`
  (`6d0e60`). No capture pays an attack price, so no diff backs it.
- **`walk_data`** in load mode was not re-read.

## 8.7 The pass at a mutual ally

(Item 5547; `6bd47c`–`6bd6c8`,
`leaders/diplomacy/allied.rs`.) It is no end of the pass: an ally goes on
into every arm a stranger's pass runs. In order:

1. `aggression[k] = 0` (`6bd47f`). While any victory clock runs
   (`Game::is_victory_timer`) the pass ends (`6bd490`).
2. **The last other leader**, at style 0, 8 or 11 (7's team-8 seats: SEAM):
   exactly one leader in play besides `me` and `k`. `aggression[k] = 1` at
   difficulty 4 and up against a human (`6bd68c`–`6bd69c`), or when that
   leader's `get_team_score` is under mine and `k`'s `score` is under mine
   (`6bd6b3`–`6bd6c8`). At difficulty 2 and under it is 0 again for a human
   `k` (`6bdb8f`).
3. **The top scorer** (`6bd94a`–`6bdc0f`, strangers too), from difficulty 2:
   `k` is the top scorer, the frame at or past 45·900 (30·900 from
   difficulty 3), and fewer than 2 leaders score over me (4 for a human
   `k`; for an ally always 2): `aggression[k] = 1`. The peace arms and "I
   have one non-ally" (`6bd9b5`) are a stranger's alone.
4. The two city coins and `hire_stamp`, as a stranger. **The hire an ally
   left** (`6bdd87`–`6bddec`): a third `l` in play that I am at war with and
   `k` is not, `hire_who[l] == k`, `frame − hire_stamp[l] <= 9000`:
   `aggression[k] = 1`.
5. The style arms: the elimination arm asks nothing about the alliance, the
   victory arm skips an ally (`6be22f` on), and at a style with teams
   `aggression[k]` is 0 (`6bdf25`), where a stranger's is 1.
6. The quiet coin, the clear and the offers arm. So **an ally's committed
   proposal is answered**: a treaty of 2 is refused (`num_allies`), a peace,
   goods and an attack are priced, a negative attack term halved. Of what a
   computer says of its own, every entry refuses an ally.

The arm draws nothing itself; steps 4 and 6 draw where a stranger's would.

## 9. The taunts

A human's taunt-order chat line reaches an allied computer through an
eight-slot ring per receiving leader, fires on a due frame, and leaves a
stamp that one later ping reads. Every leaf is indexed or written in that one
chain.

### 9.1 Leaves

- `last_taunt`, +0x354, `TauntRequest[8]`, indexed by the sender's `who`.
- `taunt_frame`, +0x374, `int[8]`, indexed by the sender's `who`; an absolute
  sim frame.
- `incoming_taunt`, +0x394, `int[8]`, the ring's request word.
- `incoming_taunt_who`, +0x3b4, `int[8]`, the ring's sender word (a leader
  `who`, not a play index).
- `incoming_taunt_frame`, +0x3d4, `int[8]`, the ring's due frame.
- `incoming`, +0x3f4, `int`, the ring's write cursor, 0..7.

`TauntRequest` runs 0..17; `HELP` is 16. Every leaf is zero at game start
and no rule here resets one inside a match.

### 9.2 The rule

**Writers.** Two functions, and the header's bulk writers. `Leader::receive_taunt
(006b8bf0)` writes the ring and the cursor; `Leader::process_taunt (006b8cc0)`
writes `last_taunt` and `taunt_frame`. `Leader::init (006e3930)` on its
negative-tribe branch also clears the three ring arrays and `incoming` in an
explicit loop after its memset. There is no other writer: both the absolute
net over every slot's family range and the register-relative net over
displacements 0x354..0x3f7 were re-run, and every other hit belongs to
another record. In particular `Leader::end_process (006b8690)` and
`Leaders::end_process_all (006ed070)` store at 0x3bc off the 0x8c-stride
`GameInfo` player record, never a leader. `Leader::process (006b88b0)`,
`Leader::process_taunts (006b8ba0)` and `Leader::close (006b7f80)` are dead.

**The producer.** No computer issues a chat command; every producer is a
window of the local human. `CommandPackage::process_chat (009454f0)` handles
a `Chat` command from player `play` (sender `S = player[play].who`, the byte
at +0x77 of the 0x8c record). If `S`'s `net_player` is reported blocked by
crossplay, nothing is delivered. Otherwise, for each valid slot `k` in 0..7,
and only when the command's `taunt >= 0`, it calls `receive_taunt` on `k`
when the delivery gate passes (`sem` is the game semaphore word):

- **Broadcast** (`bits == -1`): (`leaders[S].chat_status[k] == 0` or
  `sem & 0x40`) and (`leaders[k].chat_status[S] != 2` or `sem & 0x40`).
- **Masked**: (`bits` has bit `k`, or `sem & 0x40`). Then, outside
  multiplayer (`sem & 4` clear), a line starting with the cheat string goes
  to the console and nothing is delivered. Else (`leaders[k].chat_status[S]
  != 2` or `sem & 0x40`). The masked arm has no sender-side test.

The taunt word comes from `Taunts::check_for_order (009809d0)`: −1 when no
taunt has the id or its order string is empty, 0 when the string matches no
request name, else 1..16 (two names map to `HELP`). The cheat path pushes 0.
Both 0 and −1 deliver nothing to the ring.

**`receive_taunt(R, req, play)`.** Exemptions, all must pass, else nothing:

1. `req > 0`, signed (0 and negatives refused; no upper bound).
2. `S` active (`leaders[S].flags & 2`).
3. `R` not human (flag bit 4 clear) and active (bit 2).
4. `is_ally(R, S)` (`LeaderData::is_ally (006edb50)`: `S == R`, or
   `diplos == 2` both ways).
5. `R != S`.

Then, at slot `i = incoming`:

    incoming_taunt[i]       = req
    incoming_taunt_who[i]   = S
    incoming_taunt_frame[i] = frame        if req == 16
                              frame + 60   otherwise
    incoming                = (incoming + 1) & 7

The cursor step is C's signed `% 8`, which is `& 7` for a cursor that only
ever holds 0..7. It advances on every accepted request, `HELP` included.
There is no occupancy test: a ninth request inside one delay overwrites an
unfired slot. `frame` is the frame on which the command is applied, which is
before that frame's leader pass.

**The drain.** In `Leaders::process_all (006ed2a0)`, at the tail of each
slot's step with `flags & 2`, and only when `frame != 0`: for `k` in 0..7 in
slot order, if `incoming_taunt_frame[k] == frame`, call
`process_taunt(incoming_taunt[k], incoming_taunt_who[k])`. Nothing is
cleared. Consequences: a `HELP` fires on its receiving frame; a `HELP`
received on frame 0 never fires; the zeroed ring never fires; several slots
due on one frame fire in slot order, which after a wrap is not arrival order.

**`process_taunt(R, req, S)`.** If `leaders[R.who]` is active and not human,
`S != R`, and `leaders[R].diplos[S] == 2` and `leaders[S].diplos[R] == 2`
(re-tested now, not at receipt):

    last_taunt[S]  = req
    taunt_frame[S] = frame

The store precedes the request's range test, so any accepted `req` is
stored; 1..16 then act, above 16 does nothing. The actions themselves
(goods offers for 1..5, the production-AI weights for 7..15, nothing for
`HELP`) write other families' leaves.

**The reader that changes a decision.** `Leader::action_ping (006d18a0)`,
when a human `P` pings for itself: for each other of the eight slots `k`
that is valid, not human and `is_ally(P, k)` (a failure continues the loop),
if `leaders[k].last_taunt[P] == 16` and `frame <= leaders[k].taunt_frame[P]
+ 225`, it sends `Armies::find_useful_army` for `k` to the spot with
`send_here(MOVE_TO)` and sets that army's +0x28 to 2,700. Nothing else reads
`last_taunt` or `taunt_frame`; `incoming` is read only by `receive_taunt`;
the ring words only by the drain. `LeaderData::walk_data (006d6750)` reads
all six whole for the checksum.

### 9.3 In the crate

`crates/sim/src/leaders/taunt.rs` (item 4159's step VII-b2): `Taunts` per
leader (`LeadersState::taunts`), `Sim::receive_taunt` (the order door
`Command::receive_taunt`), and the drain `Sim::drain_taunts`. The drain is
the last act of a live slot's step in `Sim::tick`'s per-player loop
(`crates/sim/src/core/frame.rs:214`). Then `Sim::process_taunt` and its
goods arm, whose gift is §8.2's commit and exchange. The fixture tests
are `leaders::taunt::tests`.

- **The carrier.** ~~`Command::Chat` is still dropped in `Stream::one`~~: a
  chat that asks something is delivered since item 5530 (§9.7). run1575's chat is minted from its script instead
  (`diff::diplomacy_take::script_taunts`). The script's `@key 125` (chat
  to allies) and typed text, closed by Return, make one `Chat` from the
  console's seat. The install's `sound.xml` names the text's order string,
  and it is applied one frame after the Return's line, as the take's
  Declares are. It is delivered to every slot, and `receive_taunt`
  refuses all but the sender's live computer allies.
  ~~`CommandPackage::process_chat`'s delivery gate is not carried~~: §9.7;
  crossplay's block is not.
- **SEAMs**: requests 6..15 (`TAUNT_NEED`, the production weights,
  `TAUNT_DEFEND`'s draw) store their head and do nothing else.
  ~~`LeaderData::is_neutral` is false: the crate keeps no lobby team.~~ Built since item 5641 (`Sim::is_neutral`;
  `docs/RECGAME.md` §261).
- ~~`Command::Ping` is not mapped, so there is no `action_ping`.~~ Built: §9.7.
- **Checksum**: `last_taunt` and `taunt_frame` are emitted
  (`Sim::leader_taunt_leaf`), and since VII-c the ring (`incoming_taunt`,
  `incoming_taunt_frame`, `incoming`), released on the packet at 1090:
  the accept of 1027 before it is computed (§8.3).
  **`incoming_taunt_who` is released at item 4313**, which leaves
  `LEADERS_HELD_OUT` at one name (`tribute_demanded`). Until then every
  walked sender had been who 0, the reset value. The profile's `LAST_WHO0`,
  swapped with `LAST_WHO1` (`unattended_capture.py --human-who 1`, item
  4299), seats the human at who 1, the French at 0 and the Russians at 2,
  as `setup_game@005b3860`'s solo counter says. **run1645** is run1575's
  lobby so seated, with `taunt4313.cmd`: `meet who=0`, `resource who=1`
  and `ally 0`, then the `NEED_FOOD` chat on 905. The console names a
  leader `who` (`ConsoleWin::run_cmd@007d6a70` indexes `leaders.list` by
  `parse_who`'s answer and acts from `console->who`), so the staged
  script plays from that seat (`golden::Script::seated_at`) and the chat
  is minted from it (`diplomacy_take::script_taunts_from`). Our walk, from
  the capture's own lobby built (`diplomacy_take::stand_up_reseated`), is
  **whole to 1100**. The record's taunt movers land on 967: the French
  `gift_stamp[1]` 966, `last_taunt[1]` 1 and `taunt_frame[1]` 966, and
  the human's `tribute_stamp[0]` 966, ours equal; every diplomacy leaf
  agrees on every block (53,505 rows). **The packet at 1000 holds the
  French `incoming_taunt_who[0]` 1, ours equal**
  (`packets::TAKE1645_RELEASED`). It is diff-backed, and two mutations
  turn it red: the sender stored as 0, and the script played from who 0.
- ~~**Not established (item 4313, parked 4313a): `ally_mask` between
  allies.**~~ **Answered by item 4388**: `Sim::set_diplo` sets and clears
  both bits, and `census_ally_mask` runs under `reveal_map` with no human
  test, as `plan_strategy` does. On run1645 the record rows show no
  `ally_mask` parting all game (`run1645_s_word_is_pinned_as_found`), and
  the take packet's leaders line goes 6 → 3. The entry as it stood: On run1645, from 903, the record prints `ally_mask` 3 for the
  French and the human. Ours is each one's own bit (1 and 2), and the
  packet's leaders line parts on it there. `Leader::set_diplo@006ec6a0`
  ORs the partner's bit into both on an alliance, under `ALLY_LOS` or
  `reveal_map` (the lane sets `StartReveal`). `Leader::plan_strategy
  @006b9620:205-217` rebuilds a computer's mask under the same gate from
  the leaders with flag bit 2. `Sim::census_ally_mask` skips humans and
  reads no gate. The take packets before did not see this: run1575's and
  run1629's alliances were broken before their packets.

### 9.4 Reached by a plain game

Only a game in which a human has a mutually allied computer (team play) and
sends a chat line whose taunt carries an order string reaches any writer. A
one-versus-one against the computer, or any game where no human sends such a
line, leaves all six leaves at zero for its whole length. No trigger, Conquer
the World or multiplayer path is needed; run1077 and run1086 are such
games.

### 9.5 How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/taunts-*.md`). Since VII-b2 run1575 backs
the goods arm's path (below).
Counts per claim row: `last_taunt` 11/0/0, `taunt_frame` 7/0/0,
`incoming_taunt` 12/1/0, `incoming_taunt_who` 8/0/1, `incoming_taunt_frame`
11/0/0, `incoming` 8/0/0, the shared pipeline 8/2/2 (confirmed / corrected /
open).

Corrections that changed a rule:

- The delivery gate (9.2, the producer). The masked arm has no sender-side
  `chat_status` test; a masked cheat line outside multiplayer delivers
  nothing; a crossplay-blocked sender delivers nothing.
- `check_for_order` returns 0, not −1, for an order string that names no
  request. This changes no leaf.

Confidence is **high** on every store, gate, constant, cursor step and the
drain: each was read in the listing by both readers and the adjudicator.
It is **medium** on the delivery gate's `sem & 0x40` and crossplay arms,
which rest on the decompile alone; neither bit's meaning is established.

Witnesses, dump readings in `docs/RUNS.md` and **not pinned diffs**:
run1077's `HELP`, after which leader 1 holds `last_taunt[0]` 16 and
`taunt_frame[0]` 5411 on its 5412 dump. That is the zero delay, and it shows
that commands are applied before the drain on the same frame. run1086's food
and timber requests read `last_taunt[0]` 1 with `taunt_frame[0]` 661, and 2
with 681. Receipt one block before 661 matches the 60-frame delay.
**Diff-backed on run1575 (VII-b2)**, ours equal on each. The NEED_FOOD
chat typed on 905 is applied on 906. The French `last_taunt[0]` 1 and
`taunt_frame[0]` 966 are on block 967. The packet at 1090 holds the ring:
`incoming` 1, `incoming_taunt[0]` 1 and `incoming_taunt_frame[0]` 966,
which is 906 + 60, ours equal; released at VII-c (9.3). So the 60-frame delay, the cursor's step, the drain's
frame test, the alliance retest and the head's stores are backed by the
diff. These rest on the reading and `leaders::taunt::tests` alone:
- the exemptions;
- `HELP`'s zero delay (run1077's witness);
- the wrap;
- the refusal window;
- requests above 5;
- the delivery gate. Item 4206's journal had said the chat was received
  on 905; the packet says 906.

### 9.6 Not established

- **The sender's range.** `S` is a byte; the ring and `last_taunt` have
  eight entries and `leaders.list` has ten. Every capture's live `who` is
  0..7, and nothing read bounds the byte. This does not matter to any plain
  game. A bound check at the producer, or a capture with a ninth or tenth
  seat sending a taunt, would settle it.
- **`Setup::build_leader` mid-match.** Seven of `Leader::init`'s ten callers
  pass a tribe word; any of them re-zeroes the family only if that word is
  negative. All are believed to run at setup, when the family is already
  zero. Reading `Setup::build_leader`'s callers would settle whether it can
  run inside a match.
- **`LeaderData::walk_data` in load mode** was not re-read; its range
  [+0x8, +0x692a) is confirmed only through `docs/CHECKSUM.md` §8.
- **The meaning of `sem & 0x40` and of crossplay's block**: a reading of
  their writers, or a capture with chat between allied seats under each.
- **The two witnesses become assertions**: a `rondata::diff` check on
  run1077 and run1086 that the leaves hold 16/5411 and 1/661, 2/681 on the
  cited frames. The chain is ported; neither game has a walk.

### 9.7 `chat_set`, the line's gate and the ping (item 5530)

*The three handlers were run whole by the original on run1575's packet
(`tools/recomp/ally_orders.py`, 16 rows, every one returned); ours answers the
same rows in `leaders::taunt::tests`. No scored game holds a `chat_set` or a
`ping`.*

- **`chat_set`** (`CommandPackage::process_chat_set@009458e0`): the package's
  leader takes the command's eight bytes as `chat_status[0..8]` (+0x54), each
  widened, none tested. The overview's button cycles one word 0, 1, 2, 0
  (`IFaceDiplo::on_button_clicked@00800160`), and the order carries all eight.
  Ours: `Taunts::chat_status`, `None` until the first, read by
  `Sim::chat_status`, which the `leaders` line and the client's chat ask.
- **The gate** a plain line and a ping share: `chat_status[S][k]` is 0 and
  `chat_status[k][S]` is not 2, or the game is decided. A masked line asks its
  bit and the receiver's word alone (`Sim::process_chat`, a reading).
- **The ping** (`process_ping@009453f0`, `Leader::action_ping@006d18a0`): only
  the call on the sender itself moves an army, so the gate there is the
  sender's word toward itself.

| row, one term bent | the army that goes |
|---|---|
| a `HELP` 11 frames old, or 225 | the nearer, `human_frame` 2,700, at the ping |
| 226 frames old; a food request; none | none |
| the alliance one way, either way | none |
| the sender's own word 1, or 2 | none |
| the sender a computer; the ally a human; no captain | none |
| the farther army with nine captains to one | the farther |

**Not established**: what an army that holds groups does at the ping in the
original (the rows' armies hold none; `Army::send_here` has its own sweep);
the requests 6 to 15, which now reach the ring from a file and whose acts are
§9.3's SEAM; `chat_status[6]` read past the array as a relation
(`docs/RECGAME.md` §17.4), which a `chat_set` could make 2.

## 10. The end of the game

Defeat, victory and the wonder clock. `Leader::defeat (006ecb00)` and
`Leader::victory (006ec9b0)` write four leaves; the victory pass writes the
wonder pair.

## 10.1 Leaves

- `defeated_by`, +0x10, `int`: the captor's slot, −1 when none.
- `wonderwin_stamp`, +0x448, `int`: frames; the start frame while running,
  minus the banked time while stopped.
- `wonderwin_timer`, +0x44c, `int`: a 0/1 running flag.
- `victory_type`, +0x7d8, `int`.
- `defeat_type`, +0x7dc, `int`.
- `defeat_stamp`, +0x6924, `int`: a frame.

`defeated_by` is −1 and the rest 0 from `Leader::init (006e3930)`; under
`tribe < 0` the wonder pair is zero by the memset alone (`init` returns
before its explicit stores; same value). Nothing else resets any of them.

## 10.2 The rule

**`defeat(who, type, by, instant)`**, in this order:

1. **Captor stamp, at entry** (`Leader::defeat_by (006d1c80)`, its only
   caller is `defeat`). If `defeated_by[who] >= 0` (signed), skip this
   step. Otherwise `defeat_stamp[who] = frame`; then, if `by >= 0`,
   `defeated_by[who] = by` and, unless `elimination == 3`, the captor arm
   (`capture_city`) runs. A type ≠ 5 blow-up arm precedes the stamp and
   does not touch it.
2. **Guards.** Return if `flags & 0x40` (already defeated) or
   `semaphore[1] & 2` (balance mode).
3. `flags2 & 0x200` ← `instant`; `flags = (flags & ~2) | 0x40` (bit 0
   stays); `Armies::leader_defeated`; `flags2 |= 2`; `musical_chairs =
   frame`; `defeat_type[who] = type`.

**`0x200` stands only on a loser with no other city** (item 5615). Step 1's arm hands the loser's cities to the captor, and the last
one's loss re-enters as `defeat(0, by, 0)`. That inner call is the one past the guard: it clears the bit and writes type 0, and
the outer call returns at step 2. So the bit is written once a leader, as the type is, and a later call changes neither.

So `defeated_by` and `defeat_type` are write-once; `defeat_stamp` is
re-stamped by every later call while `defeated_by` stays −1, even on a
defeated leader, which can also still receive `defeated_by` and run the
captor arm.

**Callers:**

| caller | type | by |
|---|---|---|
| `lost_a_city`, by `elimination` (`game+0x37`): 2 → 2 when `param_1 != 0`, unless tribe bonus `0x17` and the loser still holds its own capital; 3 → 3 when `param_2 != 0`; any other mode (0, 1, …) → 0 when `flags2 & 1` clear and cities (+0x3f8) 0 | 2 / 3 / 0 | the captor (may be −1) |
| `lost_a_city` GG arm: `param_1 != 0`, captor `>= 0`, `elimination == 1`, no wonder `0x213`, and some slot with `flags & 3 == 3` that is the captor or that the captor counts as ally holds preq `0x2b9` | 1, `instant` 1 | the captor |
| `Leader::process_elimination` (elimination 1; its by-self arm is dead) | 1 | `LeaderData::find_capital (006eb930)`'s holder; **self** when no live capital-flagged city is held by anyone (razed) |
| `Leader::gain_tech (006dcb60)`, when the gained tech is the `0xae4` bonus's preq: every slot `j ≠` gainer with `LeaderData::has_capital (006d54c0)` 0 whose holder is the gainer or the gainer's ally. `has_capital` is 1 unless `elimination == 1`; a foreign holder needs `j`'s `flags & 3 == 3` | 1, `instant` 1 | the gainer |
| `leave_game` with the capital timer (+0x418) running: under elimination 1 the `find_capital` holder (may be self), else self | 1 | holder / self |
| `leave_game` otherwise | 6 resign, 7 drop | −1 |
| `Unit::close (0060ee50)`: the **last** unit's close (count decremented first), owner `< 8`, units (+0x93c) 0, cities 0, `semaphore[1] & 8` and `leader_flags2 & 1` clear; no defeated test | 0 | −1 |
| the victory cascade | 5 | −1 |
| musical chairs (`GameDaemon::process_victory (00730ef0)`; item 5486, `docs/RECGAME.md` §211) | 4 | −1 |
| armageddon (`Game::defeat_all`) | 8 | −1 |
| the scenario | 9 | −1 |

No code writes `defeat_type` 10; it reaches the field only through
`LeaderData::walk_data (006d6750)`. In multiplayer `leave_game` defeats no
one when another seated human shares the leaver's `who`.

**`victory(who, type, instant)`.** Return if `flags & 0x60` (won or
defeated). Set `0x20`, `flags2 & 0x100` ← `instant`, `victory_type[who] =
type`. Then, for every other slot with `flags & 3 == 3`: set `0x80`; if
that slot counts `who` as ally (`is_ally(that, who)`), `victory(type,
instant)` for it, else `defeat(5, −1, 0)`. A prior winner not allied to a
new winner can be defeated, since `defeat` tests only `0x40`. The bit
follows World Government on the winner's side and not `VICTORY`: under 1, 6
or 7 a race is won at once either way, and marked only where the bonus is
held. **The two marks were run in the original** (item 5615's 37 cells on
run2883, run2906 and run2230); no dump holds either. Pair
`victory_type` with the won flag: 0 is also conquest.

Type by caller: 0 conquest (`Game::check_victory (005926b0)`,
`Leader::set_diplo (006ec6a0)`, `TurnControl::toggle_pause (00957ab0)`),
1 wonder, 2 territory, 3 `gain_tech` under VICTORY 9, 4–6 the other arms
of `process_victory`: 4 the score goal and 5 the income goal, both built by
item 5484 (`docs/RECGAME.md` §209).

**An alliance that leaves nobody outside it ends the game** (`Leader::set_diplo (006ec6a0)`:116-:137; item 5529). On a
level of 2, once both `diplos` and the allies' sight are written, the eight slots are walked and each with `flags & 3 ==
3` that is neither of the two and allied with neither is counted. At none, `victory(this, 0, 0)`, then `semaphore` bit
0x16, which is `semaphore[2] |= 0x40`, the end `check_victory` sets; the armies' `diplo_change` runs after it. The count
asks for an ally of *either* side and the cascade for an ally of each winner in turn, so where the allies are not each
other's a leader can win and then fall. **Diff-backed for two leaders**: run171's `900 ally 1` prints the won bit on both
in block 901 and closes there, and ours ends on that frame with the same bits (`chapter_eight_ends_on_its_alliance`). The
stranger, the defeated stranger and the cascade rest on one reading and unit tests.

**`check_victory`'s gate.** Return if `semaphore[0] & 0x40`. Count seated
humans and live humans (`flags & 0x43 == 3`). If a human lives, or there
are none, or balance mode: return unless every live leader is mutually
allied (`diplos == 2` both ways) with the first live one. Then latch
`semaphore[0] |= 0x40` and compute

    A = armageddon_per_team·num_sides + armageddon_per_nation·num_nations + armageddon

(×3 at starting resources 7, ×2 at 5, 6, 11, 12, floor 100 at 8). Only if
`game.armageddon < A`: walk slots with `flags & 3 == 3`, setting `0x80`;
the first undefeated is the candidate; if any later live, not-won slot is
not mutually allied with it, set `semaphore[2] |= 0x40` and declare no
winner; else `victory(candidate, 0, 0)`. All humans dead and the computers
unallied ends the game with no `victory_type`.

**Where `check_victory` is asked** (item 4189): the tail of every
`Leader::defeat` past its guard while `semaphore[0] & 0x40` is clear.
Past the latch it sets `semaphore[2] |= 0x40`, on which `Game::do_frame`
ends in `Game::process_end_game (00591ce0)`'s modal end window.

**The quit** (item 4189): `CommandManager::issue_quit (00941360)` →
`Player::quit (006edc00)` → `resign(1)` → `defeat(6, −1, 0)`, whose
`check_victory`, one computer left, gives it `victory(1, 0, 0)`: the won
flag (which the territory arm's `victory(2)` meets later that frame — no
semaphore) and its queues cleaned with no refund (`Leader::victory`'s walk
from object 2000, `Build::clean_queue(0)`). The trace dates the quit by the
resign's draw (`< Player::resign+0x18a < Player::quit+0x20`): **at the
head**, before any `game_random` draw, in a live game (run609's 5638,
run667's 17379, the melees' 2600, run80's 24000); or **past the body**, from
the end window of a game over (run1200's 5639, run1250's 8777, run1262's
6106, run958f's 22700, run600's 17379), the count advanced (run600's
re-stamp 17380). Past the body is the common close: 110 of 124 closing
walks (item 4204, `walk_to_close_traced`). The defeat then clears every
non-plane unit's orders (`Unit::clear_orders@005e3860`).

**The defeat's building walk** (item 4875): past the guard, after
`Armies::leader_defeated` and the type, and before the unit loop,
`Leader::defeat` walks `objects[who]` from 2000. Every live object whose
vslot `+0x20` answers (a `Build` 1, a `Wall` 0) has its queue cleaned through
`Build::clean_queue(this, 0)`, **with no refund** (`iVar6 = 0` at the call;
`unpay_cost` runs only on a nonzero argument). Under a captor the walk runs
inside the last capture's re-entered `defeat(0)`, so it empties the queues
before the outer `defeat_by` hands the trainers over. `Build::swap_team
(00628210)`'s own `clean_queue(1)` then finds nothing to repay. *Diff-backed*
on the 2017 sample's 18138 (run1844): leader 0's Stable `0/2017` (two
entries) and Barracks `0/2025` (one entry) held 58 food, 130 timber, 94 metal
and 40 knowledge that a refund put back in ours (`bucket[0]` 335|277,
`[1]` 290|160, `[2]` 248|154, `[4]` 45|5). `Sim::defeat_clean_queues` is the
walk, shared with the resign. Like `Sim::victory`'s, it ignores
`clean_queue`'s library arm (a non-first University forwards its entries
to the first library's vslot `0x1c8`), which no capture on file reaches.

**The wonder arm**, in `process_victory`, every frame under `VICTORY` ∈
{0, 1, 6}, with `W = Game::wonder_winning (005948a0)` read once. For slots
0..7 with `flags & 3 == 3`, in order:

- **Off side** (`W < 0`, or `i ≠ W`, `who_i ≠ W` and not mutually allied
  with `W`): if the flag is set, clear it and `stamp −= frame`.
- **On side.** `gg` = some slot of all ten with `flags & 1` (bit 0 only,
  so a defeated teammate counts) that is `i`, has `who == i`, or is
  mutually allied with `i`, holds preq `0x2b9`.
  - `VICTORY != 0`, or (not multiplayer and `num_nations <= 1`), or `gg`:
    if no earlier on-side slot was handled this frame, `victory(i, 1, gg)`.
  - Else flag clear: set it, `stamp += frame`, event 9.
  - Else, if no earlier on-side slot was handled: `remaining =
    wonder_timer() − (frame − stamp)`; `victory(i, 1, 0)` iff
    `remaining == 0` **exactly** (the territory arm wins on `<= 0`; do not
    copy it).
  - Mark handled. The walk never stops early.

`Game::wonder_timer (005944f0)` = 0 if `constants+0xd08` = `T` (`WONDER_TIMER`)
`< 1`, else `max(1, (M/2 + world[0]·T) / M)`, signed, `M/2` the signed
halve, `M` the current `map_sizes` row's +0x144. At 0 the clock never wins.

**The pay-back** (`Leaders::process_all (006ed2a0)`, inside its `flags & 2`
slot gate, after `process_elimination` and the +0x414 and +0x440
pay-backs): if `TIMER_REFRESH_RATIO` (`constants+0xd00`) ≠ 0, `frame %
ratio == 0`, `wonderwin_stamp < 0` and the flag is 0: `stamp += 1`.
`Leader::process (006b88b0)`'s copy is dead.

**Readers that change a decision.** Only `wonderwin_timer`:
`Army::find_target` (×10 and `about_to_win`), `Leader::diplomacy`,
`Game::is_victory_timer (00594950)`, `Wall::process (00640450)` (a rival
not allied to the owner with the flag adds one). The rest feed UI, stats
and the save.

**An ally's sight is lent under `has_preq(ALLY_LOS) || reveal_map != 0`** (item 5623), the one gate on an ally's bit in
`ally_mask` (`LeaderData +0x6929`). `ALLY_LOS` (`0x2b0`) asks for Mathematics in the shipped rules, and `REVEAL_MAP` 0 is
the lobby's "No Ally LOS". `Sim::ally_sight` is the gate, asked of the leader whose mask is written:

| site | what it writes under the gate | outside it |
|---|---|---|
| `Leader::init (006e3930)`:229-:235 | each other slot `is_ally` names, both ways | the leader's own bit, always |
| `Leader::set_diplo (006ec6a0)`:105-:109 | on a level of 2, each side's bit in the other's mask, each side by its own answer | leaving an alliance takes both bits, whatever is held |
| `Leader::plan_strategy (006b9620)`:204-:218, the census | each **live** mutual ally, and the meeting's walk of an unmet leader's buildings | the leader's own bit, rewritten at every census |

`Leader::gain_tech (006dcb60)`:437 is a fourth writer with a gate of its own: it asks only whether the technology gained is
`ALLY_LOS`'s, never the lobby, and ors in every *seated* ally, a fallen one too (item 4529). So the technology's own gain does write
the mask, and it was built; what was missing is that the next census keeps it.

**Two writers more** (the pass of 2026-12-25, reader A's A2; read, not run):

- `Leader::init (006e3930)`:596-:610, a second loop past the starting technologies, under the same gate, over the seated slots. The run
  below stops ahead of it. Ours needs none, for `start_techs` runs before `init_diplos`: the same mask by another order, held by no test.
- `Leader::fix_tech_flags (006d2480)`:16-:30, from every `Leader::lose_tech (006d2850)`: the own bit, then every seated ally under the
  technology **alone, the lobby not asked**. So under `REVEAL_MAP` 1 a leader without Mathematics that loses any technology loses its
  allies' sight until its next census. The cheats that lower an age or a level reach it (`Sim::set_leader_levels`), and ours writes no
  mask there: the ledger's A-23.

**Run in the original** (`tools/emu/sweep_leader_ally_mask.py`): the census's head, `init`'s loop and `set_diplo` whole, over the four
corners of the two terms, 12,936 rows, each equal to the port's (`sweep::leader_ally_mask`). `has_preq` is answered there, so that it is
`has_tech` of Mathematics rests on a reading of `LeaderData::has_preq (006db810)` and on the leaf. **Diff-backed at the census** by row
2040 (run2962): on 1,601 slot 0's `ally_mask` is 3, ours 1 before. **The other two sites rest on the run in the original**:
with the preq taken out of either, all eight games of the forty-first score as pinned.

## 10.3 In the crate

Item 4185 (step V of 4159) built it: `crates/sim/src/leaders/endgame.rs`
(tests in `endgame/tests.rs`), one `EndGame` a slot in `LeadersState`, which
also holds §11's three. ~~The plan this section held~~ is struck by what
landed:

- **Step 1, the captor stamp**, is `Sim::defeat_by_stamp`, called by
  `Sim::defeat(who, type, by)` (`cities/city.rs`) and `Sim::resign` ahead
  of their defeated guard; `defeat_type` is written past the guard
  (`note_defeat_type`). `lost_a_city` passes type 0, 2 or 3 by `elimination`,
  and `last_unit_closed` type 0 (item 5510, `docs/RECGAME.md` §213; its GG arm
  is still a SEAM). The captor arm (the
  cities and the building walk; an allied founder takes its city while the
  **captor** is in play, `docs/RECGAME.md` §217) runs only with a captor, as `defeat_by`'s
  does: with none the loser's buildings stand. ~~SEAM: the arm still waits
  behind the guard, where the original's runs before it~~ — **the arm runs
  ahead of the guard** (item 4867, the 2017 sample's 18138, leader 0's
  capital countdown `defeat(1, 3)`): the last city's capture re-enters
  through `lost_a_city`, whose `defeat(0, 3)` passes the guard and writes
  `defeat_type` 0 and the tail, and the outer call returns at the guard
  after its walk. Under elimination 3 there is no arm. SEAM: a captor that
  is the loser itself takes none.
- **The captor reaches the defeat.** `Sim::capture_city` closes the old
  city building through `close_building`, whose `close_city` carried no
  captor, so a conquest's `defeat_by` saw −1. `CitiesState::capturing`
  carries the taker through the capture's closes (red first: the 4185
  journal).
- **Step 3's two marks and the live gate** (item 4521, run1771's 5256 and
  5257; diff-backed): a defeated leader's hashed `leader_flags` carries
  `0x40` where it drops `2`, and `leader_flags2` carries `2`
  (`checksum::leaders::leader_flag_words`; ~~`instant` is 0 at every named
  caller, so `0x200` is never set~~ — `instant` is the last argument of
  `Sim::defeat` and `Sim::victory`, written past each guard, and the word
  carries `0x200` and `0x100`: item 5615). `Leaders::process_all`'s slot step
  sits behind `leader_flags & 2` whole, so `Sim::tick`'s income loop runs
  `gather`, `calc_wall_stats` and `calc_unit_stats` for a live slot only.
- **The walk spares a fort, a Tower and a Lookout** (item 4867, parked
  4521a; `defeat_by@006d1c80` at `6d1f95`): an active building whose type
  answers `ObjectTypeData::is_fort` (type vslot `0xfc`, `build::is_fort`),
  or `is(TOWER)` (the Keep's lineage) or `is(LOOKOUT)`, takes neither the
  trainer's hand-over nor the death. The sample's who=0 Keep `2016` stands.
- **The captor arm's building walk skips an active city centre**
  (`Object +0x8 & 0x20`, tested ahead of `is_military_trainer`; item
  4521, diff-backed by run1771's 5256): a last city's capture reaches the
  defeat through `close_city` while the old centre is still the loser's,
  and the capture's own `close(5)` closes it, keeping the cells under the
  new centre blocked.
- **`Sim::resign`** is `leave_game`'s choice: type 1 with the
  `find_capital` holder (itself under another elimination) while the
  capital clock runs, else type 6. SEAM: the captor arm under a running
  clock is not carried; the `Unit::close` last-unit `defeat(0, −1, 0)` is
  not carried.
- **`Sim::victory`** is `Leader::victory` and its cascade. The territory
  arm's expiry is ported (`territory/victory.rs`): `Game::popwin_timer() −
  (frame − stamp)` below one wins, `victory(2)`; under `VICTORY` 1 or 7 the
  holder wins at once. `Game::popwin_timer`, `wonder_timer` and
  `retake_capital` share `endgame::scaled_timer`, `max(1, (S/2 + xs·T)/S)`
  with `S` the Standard map size, 70 (`STANDARD_MAP_SIZE`, checked against
  the install by `rondata`), and `xs` `World+0x0`, the map's width.
- **The wonder arm** is `Sim::process_victory_wonder`, ahead of the
  territory arm in `Sim::tick`. `gg` is read as false (the crate keeps no
  preq `0x2b9`) and multiplayer as clear.
- **The pay-backs** sit in `Sim::tick`'s leader loop behind the live-slot
  gate, after `process_elimination`: the capital's, the territory's and
  the wonder's. The trap is closed: a defeated leader's banked stamps are
  no longer paid back.
- **A wonder finished by a command** is registered at once
  (`Sim::finish_arm` calls `note_wonders`): `Wonders::init_wonder` runs
  inside the command, before `process_victory` (chapter seventy-three's
  clock, 701).
- **Item 4189**: `Sim::check_victory` at the tail of `Sim::defeat` and
  `Sim::resign` (latches `victory_checked`, `game_over`); `Sim::victory`
  cleans the winner's queues. SEAM: ~~the armageddon gate passes~~
  (built by item 5249, `docs/RECGAME.md` §128: past the latch nobody wins
  after Armageddon, and `Game::defeat_all` ends the world); the
  winner's armies stay (4189b). `rondata`'s `widen_walk` resigns at the
  trace's quit (`quit_in_trace`), before or after the frame's tick.
- **Not built:** the `w44c` reader (4185b); `Wall::process`'s reader;
  ~~`Sim::resign`'s `clear_orders` (4189a)~~ (4204). All nine are on the
  line.

## 10.4 Reached by a plain game

The captures' lobby is elimination 1 and VICTORY 0 (run600's dump line
4727; the crate's default, `crates/sim/src/ai.rs:1132`). So a skirmish
against the computer reaches: `lost_a_city` type 0 and its GG arm,
`process_elimination`, the `gain_tech` GG arm, `Unit::close`, resign (6)
and its capital-timer arm (1), the victory cascade (5), victories 0, 1
and 2, the wonder clock's start, and `check_victory`. Behind lobby
options: `lost_a_city` types 2 and 3 (elimination 2, 3), armageddon (8),
VICTORY 9's type 3. Behind the scenario: type 9. Multiplayer: drop (7)
and the shared-`who` arm. Type 10: a load only.

## 10.5 How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/end-of-game-*.md`); ~~no diff backs it
yet~~ since item 4185 the record diff backs ~~four~~ of the six, and since item 4189 all six. Counts (confirmed / corrected / open): `defeated_by` 13/3/1,
`defeat_stamp` 10/0/1, `victory_type` 10/1/1, `defeat_type` 9/2/1,
`wonderwin_timer` 14/2/1, `wonderwin_stamp` 8/0/1. Every store, guard and
push was read in the listing; confidence is high throughout.

Corrections that changed a rule: `process_elimination`'s `by` falls back
to self; the `gain_tech` arm exists only under elimination 1, with the
gainer's view of alliance; elimination 1 is the plain game, so the type-1
arms are plain-game; `check_victory` can end with no winner; `defeat_type`
10 has no writer; `gg` tests bit 0, counting defeated teammates.

**Diff-backed** (item 4185; `diff::leader`'s `rows` against `theirs` on
every dump the suite reads): `defeated_by` and `defeat_stamp` agree
everywhere and move on the conquests' closing blocks (run1200's 5640:
1 and 5639; run609's 5639: 1 and 5638, the conquest's re-stamp after the
quit) and on the quits' (the melees' closing 2601: −1 and 2600, replayed
by `Sim::resign`; their start dumps' 37: 36, read off a copy that resigns,
`gunpowder_melee::seat_walk`). `wonderwin_stamp` and `wonderwin_timer`
agree everywhere and move on chapter seventy-three (701 and 1 from block
702 to 760).

**`defeat_type` and `victory_type`** agree everywhere since item 4189
(§10.2): run609's 5639 `defeat_type` 6 = 6 (was ours 0); run667's 17380 6 =
6 (was 5), who 1 `victory_type` 0 = 0 (was 2); run600's 17380 `victory_type`
2 = 2, `defeat_type` 5 = 5, `defeat_stamp` 17380 = 17380.

**The expiry's frame, a witness**: on all five captures that end on it,
the closing record's `defeat_stamp` is `popwin_stamp + 3087`, one past
`popwin_timer()`'s 3086 on a 60-wide map (run600 14293 → 17380, run972b
20541 → 23628, run981b 15797 → 18884, run1256 6172 → 9259, run1316 5894 →
8981). The port wins on `popwin_stamp + 3086`, and the one frame is the
quit's re-stamp past the body; diffed on run600 (item 4189), read on the
other four.

Witnesses from an archive sweep of 3,805 dumps, **not pinned diffs**:
run600's closing shape (diffed since item 4189) in run972b, run981b,
run1256, run1316. run1200: slot 0
`defeated_by` 1, `defeat_stamp` 5639, `defeat_type` 0. run24: slot 1
`defeated_by` 0, 3363 frames after its capital fell (the shape of
`process_elimination`). `defeat_type` 6 in the start captures, 9 in
run1113/1114. `wonderwin_timer` 1 in 30 captures (run652 … run1423c).

## 10.6 Not established

- **The stop, the banked stamp, the pay-back** (and the crate's missing
  alive gate): no capture holds a negative `wonderwin_stamp`.
- **A wonder win.** No `victory_type` 1 in the archive. Item 5035 found three in our walk, each on the tick the original closes the game (§10.7), and still no dump of one. ~~Nor
  `wonder_timer`'s `M` and `world[0]`~~ — read by item 4185 (§10.3's
  `scaled_timer`); a capture that runs the clock out would back it.
- **A re-stamp.** No file shows two `defeat_stamp` values.
- ~~**The captor walk's other two skips** (parked 4521a)~~: built by item
  4867 (§10.3), on the 2017 sample's 18138, where who=0's Keep `2016`
  stands in theirs.
- **Resign under a capital timer.** No `defeat_type` 1 in the archive; it
  would show `defeated_by` = the quitter's own slot.
- ~~**The territory expiry's frame**~~: ported by item 4185, diffed on
  run600's closing by item 4189 (§10.5).
- ~~**Why the original does not win after a quit** (run667's 17379)~~:
  the conquest victory's won flag (§10.2; item 4189), backed by run667's
  17380 by elimination; `Player::win` draws only for the console player,
  so the trace cannot show it.
- ~~**The quit's timing outside the window walk** (4189a)~~ (4204).
  Unread: run847's quit on its dump's own label (4204a); `clear_orders`'
  `unit_masks & ~0x4000000` (4204b).
- **`lost_a_city`'s `param_1`, `param_2` and captor** are derived by its
  callers (`Build::close`), owned by §11.
- **`Leader::defeat@006ecb00`'s unit loop** (parked 4500a): the loser's
  planes die (vslot `0x158` under `0xc0` `is_plane`), and every unit
  loses `unit_masks & 0x40000`. `Sim::defeat` only clears orders. The
  sample's 5255 defeat (computer 1, no plane) does not reach it.
- **The pins:** run1200's loss is held by `korean_ancient_pair`'s closing
  walk since item 4185, and run600's closing block by `third_pair` since
  item 4189.

## 10.7 The end of a game the original closes (item 5035)

**The score: 58 of 58** (51 of 51 until item 5093 made the sixteenth a battery and its seven closed rows joined; rows
67 and 107 ended early in ours until items 5091 and 5092). These are the held-out rows
the original closes before the file's closing package (`last: Some(l)` across all sixteen batteries). In each, our walk is first over (`Sim::game_over`) on state `l + 1`, the
state made by the tick the original stops on, and on no state before it. `rondata::diff::game_end`'s `GAME_END`
pins the count, and `ENDS` pins how ours ends each row. The test walks the row's own file with no set read, and it
takes 58 s for the 51 rows on four threads. Its mutation, `Sim::check_victory` leaving the game unended, turns it red: `GAME_END` reads (9, 51). DECISIONS 173 §7 counted forty of ninety-six. The count is now fifty-one of the 120 pinned rows, and every one
is whole on all twelve lines except row 133.

**How the original's close reads** (run1702, row 40, a `cover=1` take; `tools/trace/report.py … coverage 4973`):
- **The receipt:** `ended_early` true, `last_frame` 4973, `closing_frame` 4974. The gamelog's last lines are
  `BEGIN FRAME 4974`, `Creating Report` and `GameInfo closing`.
- **The take's last checksum set** is tagged 4972, which is state 4973.
- **Frame 4973** ran, and no set was printed for it. Its coverage enters these for the first time in the game:
  `Cities::capture_city`, `City::capture`, `Leader::lost_capital`, `Leader::lost_a_city`, `Leader::defeat_by`,
  `Leader::defeat`, `Game::check_victory`, `Leader::victory`, `Player::win`, `Player::lose` and
  `Game::process_end_game`. Then comes the teardown (`RecordGame::finalize`, the destructors).

So the game ends on a conquest, decided inside the one tick no set dumps. Every one of the 51 receipts reads
`ended_early` with `last_frame` equal to the pin's `last`, and the test holds that too. run1691's demand game
(`RUN1691_END`, DECISIONS 144 §1) was the first case of this measure, on a single game.

**Who won, by ours** (`ENDS`):

| how ours ends | rows |
|---|---|
| a computer's conquest of the human (`victory_type` 0, the human `defeat_type` 0), with its ally where seated | 40 |
| no winner: the human falls and the two live computers are not allied, so `check_victory` ends the game with no `victory` | 7 (rows 133, 56, 51, 91, 44, 84, 124) |
| no winner, four seats on two teams: the human falls (item 5093) | 7 (the sixteenth's rows 7, 27, 47, 67, 87, 107, 127) |
| a wonder win, the losers by the cascade (`victory_type` 1, `defeat_type` 5) | 3 (run1940, run2000; row 94's run2037, where the human and its ally win) |
| a territory win (`victory_type` 2, cascade 5) | 1 (run1951) |

**The original agrees where its coverage can say.**
- run1952 (row 56) is a no-winner end in ours. The original never enters `Leader::victory` or `Player::win` in that
  game, and its last frame, 6875, runs capture → `defeat` → `check_victory` → `process_end_game`.
- run2037 (row 94) is a wonder win in ours. The original enters `Leader::victory`, `Leader::defeat` and
  `Game::check_victory` first on 17052, and that frame has no capture: `Leader::lost_capital` is never entered
  that game, and `lost_a_city` is first entered on 9246.
- **Which seat won, the take cannot say.** `Player::win` and `Player::lose` call `Player::end_game`, which tests
  the console player for both, so their coverage carries no seat. The sets stop one state short of the decision.

**What is not established.**
- **Theirs' winner and types on 50 of the 51 rows.** They are ours' word, behind an end on the same tick. Of the
  coverage takes, only run1702, run1952 and run2037 were read. A read of `victory_type` on the closing tick would
  take a packet at `RON_STATE_FRAME = l`, stepped through `Game::do_frame`.
- **The three wonder wins.** They are the first `victory_type` 1 the port has reached. They agree with the
  original on the tick, and run2037's coverage fits a victory with no capture. No dump prints the type (§10.6).
- **Row 133 (run1794)** parts on units and leaders before its end and still ends on the tick. Its end is not
  checked beyond the tick.

## 11. The lost capital

### Leaves

- `lost_capital_stamp`, +0x414, int, frames.
- `lost_capital_timer`, +0x418, int, a 0/1 flag (only 0 and 1 are stored).
- `lost_capital_modifier`, +0x41c, int, 8.8 (`0x100` = ×1).

The three move together. A **loss** sets the timer, writes the modifier and
turns the stamp into a start time. A **stop** clears the timer and turns the
stamp back into a debt. A per-frame **refresh** pays the debt down while no
clock runs. The **countdown** defeats a loser whose clock runs out.

### The rule

**Loss: `Leader::lost_capital (006dc870)`**, called with `O` the loser and
`A` the other leader. It does anything only when `timer == 0`. If the timer
is already 1, the call stores nothing, so a second loss while the clock runs
is a no-op for all three leaves. Live callers:

- **E1**, `Cities::capture_city`, call site 735092, with `A` the captor.
  The captured city carries flag `0x10`, `has_wonder(O, 0x213)` (the
  Forbidden City) is 0 or 2, and `find_capital(O, skipping this city)`
  finds nothing or a holder other than `O`. Together these mean `O` holds no
  live Forbidden City and no other live `0x10` city of its own.
- **E2**, `Build::close (00628980)`, call site 62912e, with `A` the holder.
  The closing building is the Forbidden City (`0x213`) and is **active**,
  meaning Build byte `+8` bit `0x4`, the test `WallData::is_active
  (00472350)` makes. The `Game` semaphore byte 1 bit `0x8` is clear,
  `elimination != 3`, and `find_capital(O, -1, -1)` returns a holder other
  than `O`. Under tribe bonus `0x17`, a second `find_capital(O, skipping
  (idx, holder))` runs, and if its hit's flag word is negative, that hit's
  holder becomes `A`. `lost_a_city(O, 1, 1, A)` follows. When the closing
  Forbidden City is not active, the arm calls
  `UnbuiltWonders::remove_unbuilt_wonder` instead. Under `elimination` 3 the
  arm walks each holder's slots below its `city_num` instead (`:414`,
  `:425`; items 5510 and 5528, `docs/RECGAME.md` §213). The city it stood
  on is closed before the arm (`:175`), so every count here is without it
  (item 5549, `docs/RECGAME.md` §218).

Within the loss, in order:

1. `timer = 1`.
2. The modifier. `To = get_team_terr(O)` and `Ta = get_team_terr(A)`, where
   `get_team_terr` sums `territory` (+0x9d8) over a team. Then:
   ```
   w = num_nations == 0 ? 0 : land_size / num_nations    // World+0x78, Game+0x6a0
   m = (To + w == 0 || Ta + w == 0) ? 256
                                    : clamp((To + w)·256 / (Ta + w), 128, 512)
   if O.city_num != 0 && A.city_num != 0 && A.city_num < O.city_num:
       m = min(m·(O.city_num + 2) / (A.city_num + 2), 768)
   ```
   The city rescale follows either branch. Its result is at least `m`, so
   only the 768 ceiling binds. Both `city_num`s **count the city changing
   hands**: `Build::activate` has already added it to `A`, and `City::close
   (00737550)`, which takes it from `O`, runs after both capital calls. In
   terms of the cities each side held outside that one, the ratio is
   `(O_left + 3)/(A_before + 3)`. `To` and `Ta` are the sums from the last
   `GameDaemon::check_borders (00732060)` pass, the only in-play writer of
   +0x9d8, so they come from before the capture's border change. All
   divisions are signed and truncating.
3. `stamp = frame + (stamp·256) / m`, C truncating division, with
   `stamp ≤ 0` on entry. A first loss starts from 0 and stores `frame`
   exactly. A loss after a recapture folds the remaining debt in, rescaled
   by the new `m`.

The messages after the stores are gated on `elimination == 1`. The stores
themselves are not gated.

**Stop: two writers.** Each does anything only when `timer == 1`. Each sets
`timer = 0` and `stamp = (stamp − frame)·m / 256`, truncating toward zero:
the listing adds `0xff` to a negative product before the shift. The product
is `≤ 0`, so a floor would differ by one frame.

- **E3**, `Leader::recapture_capital (006d1ba0)`, on `A`, the taker. Its
  sole caller is `capture_city`, call site 7350e2, when the taker's new city
  has `0x10` and `find_capital(A, skipping (new city, A))` finds nothing or
  a holder other than `A`.
- **E4**, `Build::activate (00623e20)`, Forbidden City arm (625f64-625fc8),
  on the owner. It fires when the wonder type is in `0x20e..0x21e` (or
  passes the virtual test), `init_wonder` is `≥ 0` as a signed short, the
  building `is(0x213)`, and the owner's timer is set. It is **not** gated by
  `captured`, so a captured Forbidden City stops the taker's running clock.

**Refresh, inlined in `Leaders::process_all (006ed2a0)`** (store 6ed394).
`Leader::process (006b88b0)` is its dead twin. Every frame, for slots
**0..7** with `leader_flags & 2`, the refresh runs after that slot's
`process_elimination`:

```
if ratio != 0 && frame % ratio == 0 && stamp < 0 && timer == 0: stamp += 1
```

Here `ratio` is `TIMER_REFRESH_RATIO`, 5 shipped (`rules.xml` line 727,
`core/tuning.rs:1923`). The debt is paid at **one frame per five**.

**Countdown: `Leader::process_elimination (006b8a20)`.** It runs under the
outer `game` (0xc061ec) gate when `elimination == 1` and `timer != 0`. If
`limit − (frame − stamp) ≤ 0` (signed), the leader is `defeat(1, by)`. Here
`by` is the holder `find_capital(-1, -1)` returns when `gamec` (0xc061e8)
elimination is 1, and the leader itself otherwise. `limit` comes from
`Game::retake_capital (00594530)`:

```
base  = RETAKE_CAPITAL < 1 ? 0 : max(1, (xs·RETAKE_CAPITAL + S/2) / S)
limit = base·m / 256                         // truncating toward zero, who ≥ 0
```

`xs` is `World+0x0`, the map width. `S` is `+0x144` of the record at
`*(0xe7fca8)`, the Standard map size, 70 (`docs/MAPGEN.md` line 4273).
`RETAKE_CAPITAL` is 3600 (`rules.xml` line 728). `S/2` truncates toward
zero. With `Game` semaphore byte 2 bit `0x2` set, two further arms apply:
`has_wonder(who, FC) == 2` doubles the limit, and a slot-0/1 peace arm
halves it. Both are Conquer the World-shaped (`== 2` is the CtW bit alone).
A larger `m` gives the loser more time.

**Resets.** `Leader::init (006e3930)` stores 0 to the stamp and the timer at
top level on every call (6e3f89, 6e3f8f), not to the modifier. The bulk
writers (header) zero all three. `Leader::defeat` and `defeat_by` clear
nothing. **The modifier goes stale after a stop and must be kept, not
zeroed.** Every rule reader of it sits behind `timer != 0`, but the checksum
and a whole-record dump see the stale value.

**Readers that change a decision.** The countdown (timer, stamp,
modifier). The refresh (stamp, timer). The stop (modifier). `Player::leave_game
(006ee010)` (timer): on a resign or drop, a leader with `leader_flags & 3 ==
3` and the timer set is `defeat(1, holder)` under `elimination == 1`, and
`defeat(1, self)` otherwise. It chooses who is credited with the defeat and
writes none of the leaves. Its callers are `Player::resign (006edcb0)`
(from `Player::quit (006edc00)`, `CommandManager::issue_resign
(00941170)`, `CommandPackage::process_resign (009438c0)`) and `Player::drop (006ede80)`.
`IFaceMainBase::draw_timers (0080b060)` and `LeaderData::log_data (006e5110)` read the
leaves for display only.

### Where this corrects docs/CITIES.md §8.5

§8.5 says the debt "decays one frame per frame while the capital is held".
It decays **one frame per `TIMER_REFRESH_RATIO` frames, five shipped**, and
only while the timer is 0. Three further corrections to the same paragraph:

- Both `× m >> 8` steps, in the stop and in `retake_capital`, **truncate
  toward zero**. They are not arithmetic shifts.
- "How the base countdown is first seeded is not established" is
  **settled**. `Leader::init` zeroes the stamp, so a first loss stores
  `frame`. The countdown is `retake_capital` above, with `S` the Standard
  map size. This also settles `docs/CITIES.md`'s open item 6: the stamp's
  seeding, and the map-size field `retake_capital` divides by.
- The loss runs "once" only in effect. Its guard is the timer, so a loss
  after a recapture runs again.

### In the crate

Item 4185 built it: `crates/sim/src/leaders/capital.rs` (tests in
`capital/tests.rs`), the three words in `leaders::endgame::EndGame`.
~~The plan this section held~~ is struck by what landed:

- `Tally::lost_capital_frame`, the never-read partial copy, is gone. E1 and
  E3 are `Sim::capture_capital_calls`, called by `Sim::capture_city` after
  the plunder and **before** the old city's buildings close, so both
  `city_num`s count the city changing hands and the loss precedes the
  conquest's defeat. E1's gate is "the loser holds no active Forbidden
  City (`tree == 0x213`) and no other live capital"; E3's "the new city is
  flagged capital and the taker holds no other".
- E4 is `Sim::forbidden_city_activate` in `Sim::activate`, beside
  `kremlin_activate`; E2 is `Sim::forbidden_city_close` in
  `Sim::close_building`, then `lost_a_city(O, 1, 1, holder)`.
- `find_capital(−1, −1)`'s holder is `Sim::capital_holder`; the loss's team
  sums are `holdings[i].territory` over the live allies, as `ai_census`'s
  `team_terr`.
- The refresh is `Sim::refresh_capital_clock` and the countdown
  `Sim::process_elimination` with `Sim::retake_capital`, both in
  `Sim::tick`'s leader loop behind the live-slot gate, ahead of the other
  pay-backs. SEAM: `retake_capital`'s two `semaphore[2] & 2` arms.
- Checksum: `leader_long` answers the three through `ENDGAME_LEAVES`.

### Reached by a plain game

Yes, on any capital capture. E1 and E3 are skirmish events, and their stores
are ungated by `elimination`. E4 is reached by building a Forbidden City or
by capturing one. E2 needs an active Forbidden City to close while another
leader holds the owner's former capital. The refresh runs every frame. The
countdown needs `elimination == 1`. `leave_game` is reached by a resign
command, in single player too. Two paths are probably not plain-game:
`retake_capital`'s semaphore-gated arms (CtW-shaped), and E2's semaphore
byte 1 bit `0x8` (meaning unread).

### How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/lost-capital-*.md`); ~~no diff backs it
yet~~ since item 4185 the record diff backs all three.

**Diff-backed** (item 4185; `diff::leader` on every dump the suite reads):
the three agree everywhere, and move on the two conquests a window
replays: run1200's closing block 5640, who 0 `lost_capital_stamp` 5639,
`lost_capital_timer` 1, `lost_capital_modifier` 146 on both sides, and
run609's 5639, 5638, 1, 226. A first loss stores `frame`, and the
modifier's territory ratio and city rescale give the original's number
on both. A stop, the refresh and the countdown are not reached by any
compared record.

The verdicts: stamp 24 confirmed, 1 corrected, 1 open; timer 14 confirmed,
0 corrected, 0 open; modifier 14 confirmed, 0 corrected, 3 open. Every
store was read in the listing, and both readers agree on all arithmetic.
Confidence is high for the formulas. It is medium-high for E1's
`city_num` timing (taken from the decompile's order; `Build::swap_team` was
not read for a `city_num` store) and medium for the territory timing.

Corrections that changed a rule:

- E2's gate is `is_active` (bit `0x4`), not bit `0x1`.
- The §8.5 corrections above.
- Two inputs the readings left open are settled: both `city_num`s include
  the captured city, and `To`/`Ta` come from the last `check_borders`.
- `leave_game` is reached by a resign command, not only by a departure.

~~Witness, not a pinned diff: `crates/rondata/src/diff/korean_ancient_pair.rs:326`
records `lost_capital_stamp 5639` on the human's defeat on frame 5639,
consistent with a first loss storing `frame`.~~ Diffed since item 4185
(above).

### Not established

- **Whether E2 can run inside a capture.** A captured Forbidden City is
  `swap_team`ed and `activate`d, not closed (`docs/CITIES.md` §7.3). Read
  `Build::swap_team`'s body for a `close` call.
- **The `Game` semaphore bits**: byte 1 bit `0x8` (E2's gate) and byte 2
  bit `0x2` (`retake_capital`'s arms). Read their writers.
- **`num_nations`' writer** (`Game+0x6a0`): whether it counts gaia or the
  dead. Read its writers.
- ~~**`get_team_terr`'s team-style-7 arm and its ally rule** (not this
  family's leaf). Read `LeaderData::get_team_terr (006d62e0)` whole.~~
  Read whole by item 4879: `docs/AI.md` §2.3 step 4 (a defeated ally
  counts; the style-7 and frame-0 arms are reading-only).
- **A stop, the refresh and the countdown** against a dump: no compared
  record holds a recapture, a Forbidden City or a clock run out. run27's
  and run29's seven records hold a running clock (13125, 279) the suite
  does not walk.
- **E2 and E4** have no capture behind them.

## 12. `pop_issues` and `misery`

### 12.1 Leaves

- `pop_issues`, +0x7e8, `int`. A plain count with no scale: how many times
  this frame a unit's training met the population cap.
- `misery`, +0x7ec, `int`. A constant 0.

### 12.2 The rule: `pop_issues`

**Reset.** `Leaders::process_all (006ed2a0)` stores 0 at the head of each
leader's step (the inlined head of the dead `Leader::process (006b88b0)`),
for slots with `leader_flags & 2` only. That step runs before strategy,
armies and objects, so the count each frame is that frame's alone. Also 0
from `Leader::init (006e3930)` and the bulk writers of the header; the save
loader restores the saved value.

**Step, building** (`Build::do_queue (0061e410)`, called once per building
per frame, and from the debug-only `Console::hurry_action (007c3810)`):

1. Early returns, before any slot is looked at:
   - the building's queue is empty (`queued`, BuildData +0x82, is 0);
   - it is a library (`LIBRARY` 0x1b3) that is not the leader's first
     library (`Leader::get_first_library (006db6c0)`), and the entry is not
     `DISBAND` (0x29a);
   - it is a missile silo (`MISSILESILO` 0x208) holding a missile
     (`inside_down`, ObjectData +0x28, `>= 0`), the entry's tech bit is set
     and the entry is not `DISBAND`.
2. The visited slot's type `t` counts when it is not a build type
   (`0x19e ≤ t ≤ 0x21e`), not `DISBAND`, `is_unit_type` (vtable +0xc), and
   its tech bit is set in `LeaderData +0x6c18`. Then, if
   `check_population (006e1330)` is true, which is the strict test

       pop_cap < control_cost(t) + control

   the count takes +1. The test runs before the slot's progress is advanced,
   whatever the progress.
3. Progress still advances on that visit at `accel_train`, clamped to
   `train_time`. The full clock is then refused by `Build::finished`, which
   runs the same population test first and returns 0.

**At most +1 per building per frame.** Only the first library visits more
than one slot (the slot+1 recursion is gated on `LIBRARY`); its extra slots
carry techs, which fail `is_unit_type`. Any other building visits a second
slot only from slot 0, after `Build::finished` refused the head:

- `finished` returned 0 (the population test, or anything else returning
  0): the fallback is `get_next_non_unit (00630b10)`, which returns only a
  non-unit or unresearched slot, so it cannot count;
- `finished` returned negative (the caravan or aircraft limit, tested after
  the population test), the building is an airbase (`AIRBASE` 0x1bf, for
  `get_next_helicopter`) or not (`get_next_non_caravan`), and
  `queued >= 2`: that fallback slot can count.

So a counted head never leads to a second count. The order buildings are
visited in does not change the frame total, only the partial value seen by
the in-frame reader below.

**Step, carrier** (`Unit::process (00610bc0)`): a carrier with
`num_queued` (short +0xa0) ≠ 0, owner `leader_flags & 2`, and
`t = current_upgrade(FIGHTERBOMBER 0x134)`. Each frame
`queue_time += accel_train` (times `ai_speed` when that exceeds 1); if
`queue_time >= train_time(t)` and `pop_cap < control_cost(t) + control`
(strict: equal launches), the count takes +1 and `queue_time -= accel`. The
clock sits at its last value, at or past `train_time`, so the next frame's
add crosses again: **+1 every frame for as long as the cap holds**, per
capped carrier.

**Readers.**

- `Army::find_target (006f69b0)` multiplies a candidate's score ×4 when the
  army's own leader's `pop_issues` ≠ 0, the candidate is another leader,
  and either stance word between them is 0. Since the reset precedes
  `Armies::process_all`, every bit-2 leader reads 0 there. The ×4 can fire
  only from `find_target` runs inside `Objects::process_all`:
  `Armies::emergency` from `Object::do_damage (0064a480)`, and through it
  `Army::process` and `send_navy` (which `find_target` itself calls). There
  the count is partial and depends on object order.
- `Leaders::end_process_all (006ed070)`: UI only.
- The dump: `GameLog::end_frame` runs after `end_process_all`, so it prints
  the whole frame's count.

The capped visit's other effects (flag `0x800`, `pop_cap_frame`, feedback,
`S_POP_LIMIT`, the `(o + frame) % 220` bubble) are console only.

### 12.3 The rule: `misery`

Every store writes 0, and nothing that decides anything reads it.

- **Writers**, all `= 0`: `Leader::calc_pop_cap (006dc490)`'s first store,
  before every branch (17 call sites); `Leader::gain_tech (006dcb60)`'s
  epoch arm (`is_tech_type`, `0x220 ≤ t < 0x275`, and `is_epoch_type`,
  `0x227 ≤ t < 0x243`; not gated on a first gain, which is moot); `Leader::init
  (006e3930)`; `Leaders::clear (006ed5d0)`; the save loader, restoring the
  saved 0. `Leader::calc_misery (006cdff0)` is `misery = 0` and has no
  caller.
- **Readers**: `LeaderData::log_data (006e5110)`, the save and the checksum.

A port holds 0 for every leader on every frame.

### 12.4 In the crate

- **No `pop_issues` storage exists.** The reset belongs beside
  `self.combat.retargets[who] = 0` in `Sim::tick`
  (`crates/sim/src/core/frame.rs`). Trap: that loop runs every player,
  while the original resets only leaders with `leader_flags & 2`; gate the
  new store on the crate's image of that bit.
- **Carrier arm**: `carrier_queue_tick` (`crates/sim/src/air/carrier_queue.rs`).
  The capped arm at `:155` already takes back the accel and returns; the +1
  goes there.
- **Building arm: missing.** The crate tests the cap only at completion
  (`economy/cost.rs:1248` `exceeds_population`, reached through
  `Handover::Population => Advanced::Blocked` at `cities/queue.rs:1575`).
  The +1 belongs on the per-visit path, `advance_slot_with`
  (`cities/queue.rs:1488`), for a researched unit entry, and on the fallback
  slot the crate already selects at `:1370`ff, **not** on
  `Advanced::Blocked`. The silo hold is already in `slot_plan`
  (`cities/queue.rs:1441`).
- **Reader: a seam.** `ai/army/target_score.rs:45` declares `f7e8`, used at
  `:144`; the live implementation returns 0 at `:453` (and `ai/army.rs:38`
  lists `pop_issues` among the fields whose multipliers are ×1). Wire it to
  the live count.
- ~~**Mislabel**: `crates/rondata/src/diff/leader.rs:49` calls `pop_issues`
  "unread"; `find_target` reads it. `diff/leader.rs:44` calling `misery`
  unread is right.~~ Mended since: `UNMODELLED` in
  `crates/rondata/src/diff/leader.rs` calls `pop_issues` held (item 4162),
  and `misery` is a compared row.
- **Checksum**: both are in the layout (`checksum/leaders.rs:148`, `:149`)
  and ~~both are `(unheld)` in `LEADERS_HELD_OUT` with count 2
  (`crates/rondata/src/diff/checksum_lines.rs`)~~ `misery` left
  `LEADERS_HELD_OUT` at item 4162; ~~`pop_issues` is in it still
  (2026-11-14)~~ `pop_issues` left it with item 4159's second residue
  (12.6). Holding `misery` as 0
  removes its entry at no risk; `pop_issues` leaves the list once both
  arms are built.
- **`misery` needs no code** beyond emitting `Some(0)` and turning
  `diff/leader.rs:44` from an unmodelled key into a compared one.
  The comment in `crates/sim/src/economy.rs` that cites `calc_pop_cap`'s tail is a
  pointer, not a store site.

### 12.5 Reached by a plain game

`pop_issues`: yes. The reset every frame; the building arm whenever a
trained unit is queued at the cap; the carrier arm in a late naval game.
The ×4 reader is plain but narrow (a damage-driven emergency retarget while
the attacker's leader is capped). `hurry_action` is debug only.

`misery`: yes, trivially; its writers run, and write 0.

### 12.6 How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/misery-*.md`); ~~no diff backs it
yet.~~ Since item 4162 the record diff compares `misery` on every scored
dump that prints the record, and the checksum line holds it on run 1562's
frame 91 (0 against 0); it is quiet everywhere, so only the zero is backed.
~~`pop_issues` is held but not compared: it parts once, on run667's closing
frame 17380, who 1, ours 2 theirs 0 (parked 4162a), and stays unmodelled.~~
**Since item 4159's second residue `pop_issues` is compared** in the record
diff (`rows` read it from no side before: `theirs` parsed it and the
comparator skipped it) and agrees on every dump the suite reads, run667's
17380 included (that parting went with item 4189's quit replay). It is
emitted on the leaders line and agrees on all 226 walked packet leaders,
non-zero on 11 (run1217, frame 7728, leader 1: 4), so it left
`LEADERS_HELD_OUT` by entry 131 §1.

- `pop_issues`: 25 confirmed, 4 corrected, 1 open. High confidence on the
  writers, predicates, reset and the one-per-building bound; every one is
  listing-backed. The corrections that changed a rule: the second early
  return is the occupied silo, not an already-researched item; the slot+1
  recursion is library-only, not unconditional; a building adds at most +1
  per frame, not several; `diff/leader.rs:49`'s "unread" is wrong. The
  carrier arm repeats every frame while capped (the clock is pinned), not
  only at the frame the clock first fills.
- `misery`: 13 confirmed, 1 corrected (17 call sites of `calc_pop_cap`, by
  an exhaustive `call`/`jmp` count). High confidence.

**Witnesses, not pinned diffs.** Across the 948 kept `gamelog.txt` under
`~/ron-golden`, `pop_issues` never exceeds 9 and never shows a growing
series, which fits the per-frame reset and the one-per-building bound; and
no dump prints a nonzero `misery`.

### 12.7 Not established

- **Whether a leader without `leader_flags & 2` runs `do_queue`.**
  `do_queue` tests no leader flag. Such a leader's count is never reset, so
  it would only grow; the archive's maximum of 9 argues against it. A dump
  of a defeated slot settles it.
- **The ×4's reachability is structural.** No capture shows it changing a
  target; a capture with an emergency retarget by a capped leader would.
- **`Console::hurry_action`'s call to `do_queue(0)`** rests on one reading's
  listing citation, not re-traced. It is outside the order stream.
- ~~**No diff yet.** A `pop_issues` diff against the dump, once the building
  arm is built, turns this section into an assertion; the dump key exists
  (`diff/leader.rs:49`). A constant-0 `misery` diff is cheaper still.~~
  Both are diffed (12.6): `misery` since item 4162, `pop_issues` since item
  4159's second residue.
- That `misery` was a live mechanic emptied before ship is a guess from its
  shape; nothing in the sim depends on it.

## 13. The slot marks and build counters

### 13.1 Leaves

- `fort_mark` +0x428, `int`: high-water mark over the leader's fort records.
- `oil_well_mark` +0x430, `int`: the same, over oil-well and platform records.
- `supply_mark` +0x434, `int`: the same, over supply-unit records.
- `wonders_built` +0x854, `int`: wonder activations since the last reset.
- `wonders_held` +0x858, `int`: the most wonder records ever live at once.
- `senates_built` +0x85c, `int`: Senate constructions.
- `forts_built` +0x8f0, `int`: fort activations.

The leaders array is `Leader[10]` (`types.txt`, `struct Leaders`, size
`0x4554c`), so every per-slot rule below runs over ten slots, not eight.
`Leaders::clear (006ed5d0)` has two callers only, `Game::close` and
`Game::run_oos_recovery`; it zeroes all seven leaves. The
`ScenarioRead::load_leaders_chunk (009acde0)` stores at +0x428/+0x430/+0x434
are off the `Game`, not a leader.

### 13.2 The rule

#### The three marks (shared rule)

Each mark indexes a per-leader registry of small records with an in-use bit.
The registry's index for a building is stored at `Build +0x78`; for a unit at
`Unit +0x84`.

- **Take:** reuse the first free record below the mark; else the allocated
  record at the mark; else append a new one. Then
  `mark = max(mark, idx + 1)`. A take raises the mark by 0 or 1, never more.
- **Give back:** clear the record's in-use bit, then walk the mark down past
  every free record at the top. A give-back can lower the mark by several.
- **Reset:** `Leader::init (006e3930)` zeroes all three after its
  `tribe < 0` early return, so only for seated slots; `Leaders::clear`.

Per mark:

- **`fort_mark`.** Take in `Forts::init_fort (0073ed70)`, called from
  `Build::activate (00623e20)` on every activation of an `is(FORTX 0x1bb)`
  type (`BuildTypeData::is_fort`, type slot `+0xfc`), `captured` not tested.
  Give back in `Forts::close_fort (0073ec90)`, from `Build::close (00628980)`
  when `is_fort` and `+0x78 ≥ 0`. Readers that change a decision:
  `find_fort`, `compute_reg_territory`, `Army::find_target`,
  `Object::do_launch`, `Leader::produce_unit`, `blocked_location`; also
  `log_data`.
- **`oil_well_mark`.** Take in `init_oil_well (0073f6f0)`, from
  `Build::activate` on every activation of `is(OILWELL 0x1a5)` or
  `is(OILPLATFORM 0x1a6)`, `captured` not tested. Give back in
  `close_oil_well (0073f670)`, from `Build::close` only when
  `build_flags & 0x40` (`is_gather_type`, type slot `+0x90`) **and** the type
  is a well or platform **and** `+0x78 ≥ 0`. The give-back writes the record:
  `+6 &= ~1`, `+7 = 0xff`, `+2 = 0xffff`, `+4 = 0`. Reader:
  `Leader::calc_gather (006ceee0)` (loop bound; the sum is order-free) and
  `log_data`.
- **`supply_mark`.** Take in `init_supply (0073ad40)`, from `Unit::init` when
  the unit `is_supply` (`unit_flags2 & 0x40`), and from `Unit::set_type` into
  a supply type when `+0x84 < 0`. Give back in `close_supply (0073acc0)`, from
  `Unit::close` (supply, `+0x84 ≥ 0`) and from `Unit::set_type` out of a
  supply type (`+0x84 ≥ 0`). Extra reset: `Setup::build_game (005ac190)`
  zeroes it for all ten slots, unconditionally, before any unit exists.
  Reader: `find_supply (0073aba0)`, through `UnitData::in_supply`,
  decision-changing; `log_data`.

#### `wonders_built`

- **Writer:** `Build::activate`, `wonders_built[owner] += 1` on **every**
  activation of a building whose type index is in `0x20e..=0x21e` (Pyramids
  to Space Program, 17 types; the vtable fast path and
  `TypeData::is_wonder_type (00470780)` name the same range). No test of
  `captured`, `announce` or `counted`, and every path through `activate`,
  the city branch included, reaches it. Order: `remove_unbuilt_wonder`, the
  increment, then `Wonders::init_wonder (0073c860)`.
- **Capture credits the captor.** `Cities::capture_city (00733380)` converts
  a member of the fallen city only when its type lacks `build_flags &
  0x2000`, and activates an active member as `activate(1, 1, 0)`. Fifteen
  wonders carry `BUILD_FLAGS` `a` alone and are city members, so a finished
  one in a captured city steps the captor by 1. The Forbidden City (`0x213`)
  carries `0x2000` but is itself a city object: `capture_city`'s head
  activates it `(1, 1, 0)`, and the captor is credited too. The Red Fort
  (`0x216`) carries `0x2000` and `e` and is not counted on capture. An
  unfinished wonder site is closed or disbanded, not activated, so it does not
  count. `Leader::defeat_by (006d1c80)` hands over military trainers only, so
  it never moves a wonder.
- **Never decremented.** Reset to 0 by `Leader::reset_score (006e37f0)`,
  called from every `Leader::init` and from `Setup::build_game`'s loop over
  seated slots, after the per-slot `Leader::init` and before
  `build_empire`; and by `Leaders::clear`.
- **Reader that changes a decision:** `BuildData::construct_time
  (0062d5c0)`, tribe bonus `0x14`'s first-wonder arm: free only when
  `get_wonders() == 0 && wonders_built == 0` and the type is not `0x21d` or
  `0x21e`. No other reader.

#### `wonders_held`

At `init_wonder`, after the new wonder's record is taken, count the leader's
in-use wonder records in `[0, wonder_mark)` (the new one included) and store
`wonders_held = max(wonders_held, count)`. Never lowered; `close_wonder` does
not touch it. Same predicate as `wonders_built`, since `init_wonder`'s one
caller follows that increment, so capture raises it too. Reset:
`reset_score`, `Leaders::clear`. Readers: `AchieveChartPane::set_chart_data
(007f2c40)` (UI) and the checksum; `log_data` does not print it.

#### `senates_built`

`Build::activate`'s non-city arm, `senates_built[owner] += 1` when the type
is in the SENATE `0x1b6` lineage, the building's city index `+0x72 ≥ 0`, and
`captured == 0`. `announce` and `counted` are ignored. Reset:
`reset_score`, `Leaders::clear`. Reader: `log_data` and the checksum.

#### `forts_built`

`Fort::init (0073eac0)`, `forts_built[who] += 1`, unconditionally. Its one
caller is `init_fort`, whose one caller is `Build::activate`, so the rule is
+1 per activation of an `is(FORTX)` type, Fort line and Red Fort (which is
also a wonder and steps `wonders_built` too). An upgrade in place does not
count. Never decremented. `Fort::init` also steps `reg_forts`, the
per-region short at `+0x12de + region·2`, when the fort's tile's region is
below `0x40`. Reset: `reset_score`, `Leaders::clear`. Reader:
`set_chart_data` (UI), checksum.

**`reg_forts` is never stepped down either** (item 4869, diff-backed by
run1799 on 11712, `docs/RECGAME.md` §13.3). `Fort::close (0073ea50)`
decrements only while `objects[who][fort.obj] +0x8 & 1` is set (`73ea79`).
Its one caller, `close_fort`, is reached only from `Build::close`, which
calls `Wall::close` → `Object::close` at `628b5e`, ahead of `close_fort` at
`628ce7`. `Object::close` ends with `ObjectData +0x8 = 0` on every path, and
`Objects::remove` leaves the slot pointing at the closed building, so the
test always fails. The counter is every fort the leader has activated in the
region, dead ones included. Its readers (`was_seen`, `blocked_tcoord`,
`blocked_location`) see a dead fort's region as held. The crate's
`Marks::reg_forts` is stepped in `note_activation_marks` and read by
`Sim::reg_forts`.

### 13.3 In the crate

**Since item 4167 all seven are held** (`crates/sim/src/leaders/marks.rs`,
one `Marks` per slot in `LeadersState`). `Sim::note_activation_marks`
runs in `Sim::activate` ahead of the dock test and the city split, for
`captured` true and false: a wonder (`wonder_line`'s seventeen, the
range test) steps `wonders_built` and raises `wonders_held` to the count
of the leader's live active wonders; `is_fort` takes a fort record into
`Building::fort_slot` and steps `forts_built`; a well or platform takes a
record into `oil_slot`. `Sim::give_back_marks` in `close_building` gives
them back under §13.2's predicates. `senates_built_inc` is wired.
`supply_mark` is `SupplyList::len()`. `american_free_wonder` reads the
counter beside the mark. The bullets below are the plan as it stood.

- **Marks.** `fort_mark` and `oil_well_mark` have no registry.
  `units::slots::SlotList` (`crates/sim/src/units/slots.rs`) is the exact
  shape: one per leader per mark, taken in `Sim::activate` beside the
  `is_fort` test (`crates/sim/src/cities/city.rs`) and given back in
  `Sim::close_building`'s fort arm (`~2905`). Wells are found by kind in
  `economy/holdings.rs` today. `supply_mark` is already modelled:
  `SupplyList` (`territory/supply.rs:171`) pops free tails, so `len()`
  (`:207`) **is** the mark; opened `units/store.rs:145`, closed
  `territory/upkeep.rs:62`; the `set_type` pair is stubbed
  (`units/set_type_adapter.rs:207–211`).
- **`wonders_built`: no counter.** The site is `Sim::activate`
  (`city.rs:2420`) beside `self.is_wonder_building(ty)` at line 2490,
  **before** the `building_is_city` split (~2506), for `captured` true and
  false alike. Not the non-city tail: the Forbidden City runs the city
  branch. The capture member loop (`cities/capture_view.rs:156–170`) already
  gates on `not_civilian` (`0x2000`) and activates with `captured = true`, so
  a counter there reproduces the capture rule with no further work.
- **Trap: two bitmasks with counter names.** `Cities::wonders_built`
  (`cities.rs:63`) and `Sim::wonders_held` (`economy/holdings.rs:572`) are
  type bitmasks, not these counters. Do not merge them.
- **Trap: the American proxy.** `american_free_wonder` (`city.rs:1827`, tail
  ~1855) reads `census.wonder_mark == 0` and no standing wonder in place of
  `wonders_built == 0`. They part when a leader has ever activated a wonder
  (built, or captured then lost) and now holds none: the census mark trims
  to 0 (`Sim::note_wonders`, `ai/ai_census.rs:1276`), the counter does not,
  so the crate grants the free arm the original refuses. Feed it from the
  counter.
- **`wonders_held`: no counter.** `Sim::note_wonders` batches every close
  before every open, which can under-count against the original's event
  order; count at `Sim::activate`'s wonder test instead.
- **`senates_built`.** `senate_arm_steps` (`cities/activate.rs:251`, call
  `:261`) reaches `SimArms::senates_built_inc` (`:394`), an empty SEAM.
- **`forts_built`.** None; increment with the `fort_mark` take.
- **Checksum.** `checksum/leaders.rs` lists all seven leaves (`:105–108`,
  `:175–177`, `:189`); ~~`leader_long` (`:949`) has an arm for none. Each sits
  in `LEADERS_HELD_OUT` at count 2 (`crates/rondata/src/diff/
  checksum_lines.rs:1787, 1788, 1817, 1835, 1837, 1850, 1851`);~~ None of the
  seven is in `LEADERS_HELD_OUT`: six left it at item 4167 and
  `supply_mark` at item 4159's step T; `leader_long` has their arms. A port of a
  leaf adds its arm and drops its entry. The verdicts give no figure beyond
  that.

### 13.4 Reached by a plain game

A skirmish reaches every writer: fort and oil-well takes and give-backs by
construction and destruction (oil from the Industrial age); supply takes at
supply-unit births and deaths; `wonders_built` and `wonders_held` by
construction (`Wall::do_construct`, `(0, 1, 1)`) and by capturing a city that
holds a finished wonder or is a Forbidden City; `senates_built` and
`forts_built` by construction. `Leaders::clear` runs at game close and in
multiplayer out-of-sync recovery. `LeaderData::walk_data (006d6750)`
overwrites all seven on a save load, outside a plain game. The `set_type`
supply pair is reached (item 4818, a government patriot re-typed into a
supply patriot); whether a `(0, 1, 0)` Senate transfer is reached is open
(13.6).

### 13.5 How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/marks-built-*.md`). ~~no diff backs it
yet.~~ **Coverage since item 4167:** the record diff backs `fort_mark`,
`oil_well_mark` and `senates_built` on every dump that prints the record
(no parting), and `supply_mark` everywhere but one window, where it parts
beside its array: run1075's 2805, who 1, ours 4 theirs 3, beside
`num_units[13]` 4/3 (parked 4167b). **Since item 4159's step T
`supply_mark` is released on transfer**: the crate's `SupplyList`, rebuilt
from the supply records one frame's units print (`supply`, by `o` and
`uid`), given back each record a unit no longer holds and registered for
each new holder, has the next record's printed mark on all 480,076 pairs
the 910 dumps hold where both frames print their units (82 moving); it is
emitted on the leaders line. `wonders_built`, `wonders_held` and
`forts_built` are unprinted: the leaders line on run 1562's frame 91 is
their only oracle, and it reads 0 = 0 on both leaders — a weak one, no
wonder or fort stands yet. `the_marks_follow_activation_and_close`
drives the take, give-back and counter rules end to end.

Verdicts: 63 confirmed, 7 corrected, 5 open. The corrections that changed a
rule:

- the array is ten slots, and `build_game` zeroes `supply_mark` in all ten;
- `Leaders::clear` has two callers, not four;
- `oil_well_mark`'s give-back also needs `build_flags & 0x40`, and writes
  four fields of the record;
- the `wonders_built` crate site is beside line 2490, outside the city
  split, not the non-city tail;
- `defeat_by` hands over no wonder;
- a fort taken with a city is **not** recounted for the captor: forts carry
  `0x2000`, which the member loop exempts, and no capture route to a fort
  was found.

Confidence is high throughout. The `wonders_built` increment, its missing
gate and its single return are listing-read; the capture route is
listing-read at `capture_city`'s gate, its member activation and its head
activation, and the wonders' flags are the shipped `buildingrules.xml`'s,
held to the program's loaded words by an existing guard (`docs/DATALAYER.md`).
`senates_built`'s `captured` register was traced through the listing. Every
leaf's absolute-address writer net was swept, and the register-relative
hits outside a leader are named in the verdicts.

### 13.6 Not established

- **A capture route to a Red Fort**, or to any fort, for `wonders_built` and
  `forts_built`. None was found; a sweep of every caller of the `activate`
  slot (`0x1a8`), its predicate against `is_fort`, would settle it.
- ~~**`is_wonder_building`'s equivalence to `0x20e..=0x21e`.** The crate asks
  the tech tree's `wonder` kind; a test that the tree files exactly those 17
  types settles it.~~ Settled by item 4167: the tree files exactly the 17
  `wonder_line` holds (`the_marks_follow_activation_and_close`).
- ~~**Whether a plain game retypes a unit across `unit_flags2 & 0x40`**, which
  is what reaches `supply_mark`'s `set_type` pair. A capture with a supply
  unit retyped, or a reading of every `set_type` caller, settles it.~~
  Settled by item 4818 (`docs/RECGAME.md` §7.1): it does. The 2017 sample's
  Senate re-types The Senator `3/27` (`0x161`) to The Monarch (`0x162`, a
  supply type) on 16177, and run1844 prints leader 3's `supply_mark` 1 and the
  unit's `supply` 0 on 16178. The tail is carried
  (`a_set_type_into_a_supply_type_takes_a_supply_slot`).
- **Whether a Senate travels a `(0, 1, 0)` transfer** (a cityless foreign
  Senate adopted by `City::find_buildings`). The predicate is settled; the
  route is not.
- **A fort on a tile of no region** (item 4869). `Fort::init`'s test is a
  signed `region < 0x40`, so a region of `-1` would step the short before the
  array, `reg_cities[63]` (`+0x12dc`). The crate steps nothing. No capture has
  placed a fort off a region.

## 14. The six `*_queued` counters and `scholar_militia`

### 14.1 Leaves

- `scholar_militia`, +0x9f0, `int`.
- `barracks_queued` +0xa10, `stable_queued` +0xa14, `factory_queued`
  +0xa18, `combat_queued` +0xa1c, `dock_queued` +0xa20, `air_queued`
  +0xa24, all `int`.

All seven are zeroed by `Leader::init (006e3930)` for a tribe `>= 0` only
(`6e4c14` and `6e4c3e..6e4c5c`), never recounted, and restored raw by a load.

### 14.2 The rule

#### `scholar_militia`

**Writer.** One live store, at the end of `Leader::track_unit_type
(006e0dd0)` (`6e0ecd`). There is no inlined copy. It is reached from six
call sites: `Unit::set_type` twice, `Unit::close`, `Objects::init_unit`
twice and `SpellType::cast_create_decoy`. Each call site guards it the same
way: `unit_masks & 1` clear, the unit its own captain (`+0x8e < 0`), and
`control_cost != 0`, or `is(FIGHTERBOMBER)`, or a government hero.

**Step**, at every `track_unit_type(type, delta, uid)` that passes:

```
if uid >= 0 && type.is(MILITIA 0x42) {
    f = units[who][uid].former_type      // +0x54, signed
    if f >= 0 && types[f].is(SCHOLARS 0x34) { scholar_militia += delta }
}
```

There is no floor and no clamp. A militia that fails the Scholar test leaves
the function; only a non-militia or `uid < 0` goes on to the SPECIALFORCES
arm.

**Events.** +1 at a Scholar's To Arms; -1 at its Back to Work and at its
death.

**`former_type` (+0x54) lifecycle.** A port that keeps the counter needs
this:

- `cast_to_arms` sets it to the current type before the retype.
- `cast_civilian` sets it to Citizen only if it is 0, and otherwise keeps it.
- `cast_immortal_hinf (00670600)` and `cast_immortal_arch (00670740)` set
  it to the current immortal type.
- Death leaves it.
- `Unit::init (00612100)` zeroes it (`6121f6`) only **after** the birth +1.

**The stale-slot +1.** A unit born through `Objects::init_unit (0065e0c0)`
reaches `Unit::init`. That calls `Object::init`, then `SubObject::init`,
then `Unit::set_type` under `SET_TYPE_INIT` (`612182`). The birth +1 runs
there against the slot's **previous** occupant's `former_type`, because the
clear at `6121f6` comes later. `Unit::close` does not clear `+0x54`, and it
clears bit 0 of `unit_masks` (`60fa35`), so the stale +1 passes the mask
guard. `Objects::find_free (0065ad60)` hands
out the lowest free slot, so slots recycle constantly. A dead Scholar
militia leaves a Scholar id behind, and so does a Scholar that ever went to
arms and back. Two plain-game routes create a militia-typed unit this way:

- `SpellType::cast_create_decoy (00674370)` copies militia (its exclusions
  are `0x32..0x35`, caravans and `is(MERCHANT)`). Its own undo
  `track_unit_type(type, -1, new)` runs after `+0x54` is 0 and misses. It
  then sets `unit_masks |= 1`, so the decoy's death never takes the +1
  back. Net +1 for the life of the game.
- `Unit::swap_team (006118d0)` (from `cast_bribe`, `cast_assimilate`,
  `Leader::defeat_by`) re-creates the unit in the new owner's slot and does
  not copy `+0x54`. A bribed militia counts +1 for its new owner exactly
  when that slot is stale with a Scholar id, and its later -1 sees 0: a
  permanent +1. A genuine Scholar militia that is bribed loses its Scholar
  status. The old owner's -1 at close is correct, and the new owner never
  counts it.

Conversions in place (`cast_to_arms`, `Object::eject_contents (0064cd20)`'s
Citizen-to-militia turn) and the barge spells are not at risk. A port needs
the lowest-free-slot reuse modelled.

The immortal spells cannot strand the count. Their -1 is for the immortal
type, which does not answer `is(MILITIA)` (unless the shipped `is_list` says
otherwise).

**Readers.** `TypeData::get_cost (00664090)` subtracts it from the
Citizen's count and adds it to the Scholar's. `LeaderData::log_data
(006e5110)` logs it.

#### The six `*_queued` counters

**The rule**, `track_queued(who, t, d)`, out of line in
`Leader::track_queued (006e0f30)`:

1. If `t < 0`, stop.
2. Step `num_queued[t]` (u16) by `d`, unless it is 0 and `d < 0`.
3. Require `0x32 <= t < 0x19e` (`TypeData::is_unit_type (004707e0)`, the
   only implementation of vtable slot `+0xc`) and `attack (+0x1e8) != 0`.
4. Choose by `w = where (+0x40)`, by equality:
   - `0x1ab`: barracks and combat;
   - `0x1ac`: stable and combat (not Auto Plant `0x1ad`);
   - `0x1ae`: factory (Siege Factory, not `FACTORY 0x1af`);
   - `0x1b0`: dock (not `0x1b1` or `0x1b2`);
   - otherwise: air if `domain (+0x218) == 2`, else nothing.
5. For each chosen counter `c`: `if !(c == 0 && d < 0) { c += d }`, each
   tested on itself. A skipped barracks or stable step still runs combat's
   own test.

**Never a clamp.** The guard skips a negative step only at exactly 0. A
`-n` from `0 < m < n` gives `m - n < 0`. Every inlined `-1` copy tests only
`== 0` (then `decl`), so a negative counter keeps falling on each `-1`. The
`+1` copies are a bare `incl`.

**Writers.** These are inlined copies of the rule, devirtualized to
`0x32 <= t < 0x19e`, and the out-of-line callers:

| site | `d` |
|---|---|
| `Build::queue_up (00620f40)`, queue append | +1 |
| `Group::action_spell (006fe1a0)`, BUILDAIR | +1 |
| `Build::unqueue (006207c0)`, completion and cancel | -1 |
| `Build::clean_queue (00620b60)`, per entry, last first | -1 |
| `Unit::action_unqueue (005e1f20)`, carrier plane cancelled | -1 |
| `Unit::process (00610bc0)`, carrier plane finished (absolute stores) | -1 |
| `Unit::close (0060ee50)` `60efed`, carrier lost with `n` queued, then its `num_queued (+0xa0) = 0` | -n on `current_upgrade(FB)` |
| `Leader::gain_tech (006dcb60)` `6dda28`/`6dda47`, FB-line upgrade, per live carrier | -a0 on old FB, +a0 on new FB |
| `Leader::gain_tech` `6ddd04`/`6ddd4a`, unit-line upgrade, per queue entry | -1 on the entry's type, +1 on the new |

On the retarget's graft-chain arm the -1 is the **new** type's, so
`num_queued[old]` stays one high. Within one bin it nets to zero on the six.
`Build::unqueue` is called from `Build::do_queue` (completion),
`Build::action_unqueue` (cancel) and three `Build::activate (00623e20)`
sites. The four `Wall::*` copies are dead: a wall's type is a build type.

**`air_queued`** is the only leaf with `-n` writers. Each carrier +1 also
stepped it, so `air_queued >=` every carrier's `num_queued` in steady
state, and going below zero needs an earlier drift not found in a plain
game.

**Readers.** `LeaderData::get_support_count (006da110)` takes five bins
(`queued + units`, gated on `+0x2f4 & 1` and attack; no combat arm) and
feeds `TypeData::get_cost`. `log_data` logs all six; it is
`combat_queued`'s only reader.

### 14.3 In the crate

**Since item 4167** the six bins are kept counters (`Marks::queued`,
`crates/sim/src/leaders/marks.rs`), stepped by `Sim::step_armed_queued`
from `track_tree_queued` (+1) and `untrack_queued` (−1), each on its own
zero test, by the trainer's `TypeIndex` read as `leader_trained` reads it
for the `*_units` and the domain. The two `-n` SEAMs below are still
missing. `scholar_militia` is emitted as the derived count
(`Sim::scholar_militia`, factored out of `worker_support`); the stale +1
is not carried.

- **`scholar_militia` is derived, not kept.** `Sim::worker_support`
  (`crates/sim/src/economy/pricing.rs:895`) counts live units with
  `type_index` in `0x42..=0x44`, `rare` in `{0x34, 0x35}`, `captain`,
  `!decoy`. That cannot carry the stale +1. Those ranges are stand-ins for
  two kind tests whose `is_list` data was not opened. The kept counter goes
  in `Sim::track_unit_type` (`crates/sim/src/units/store.rs:755`), with the
  unit index added, and is exposed to `Sim::leader_long`
  (`crates/sim/src/checksum/leaders.rs:949`).
- **The queued bins.** `Muster::queued_by_group` is moved by
  `Sim::track_tree_queued` (`crates/sim/src/cities/queue.rs:2017`) and
  `Sim::untrack_queued` (`:2078`), and retargeted by
  `Sim::retarget_queued_to` (`:1964`). Carriers are in
  `crates/sim/src/air/carrier_queue.rs` (`carrier_action_spell :60`,
  `carrier_queue_tick :137`, `unit_action_unqueue :167`). `untrack_queued`
  tests `!= 0` on `queued_by_type`, `tech.queued` and `queued_by_group`
  separately: the original's skip at 0, not a clamp.
- **SEAM: no `-n`.** `Unit::close`'s `-num_queued` and `gain_tech`'s
  carrier pair are missing (named in `Sim::upgrade_units_to`,
  `cities/queue.rs:1890`). Both land in `air_queued`.
- **Trap: derive from the bins, not from `queued_by_type`.** After a
  graft-chain retarget, `num_queued[old]` stays one high and a sum over
  types carries it; the bins do not.
- **Trap: bin shape.** The crate keys bins per `where_` (`load.rs`:
  `group = if attack != 0 { where_ }`). The original has exactly four
  `where` bins and an air fallthrough on `domain`. Whether they coincide on
  the shipped data is open. A separate `air_queued` counter is the safer
  port, since several `where_`s may train armed air types.
- **`combat_queued`** has no crate home. Port it as a counter with its own
  `!= 0` test at the barracks/stable sites. Or port it as
  `queued_by_group[BARRACKS] + queued_by_group[STABLE]`, which is exact
  while all three move by paired ±1 from zero. That holds in a plain game,
  because `-n` is FB-only and FB is air.
- **Checksum.** ~~`Sim::leader_long` has no arm for the seven. Each is
  `("<leaf> (unheld)", 2)` in `LEADERS_HELD_OUT`
  (`crates/rondata/src/diff/checksum_lines.rs`: `scholar_militia :1822`,
  `barracks_queued :1766`, `stable_queued :1836`, `factory_queued :1786`,
  `combat_queued :1773`, `dock_queued :1783`, `air_queued :1754`).~~
  `scholar_militia` and `dock_queued` left `LEADERS_HELD_OUT` at item 4167,
  `stable_queued`, `factory_queued` and `air_queued` at item 4159's step T;
  ~~`barracks_queued` and `combat_queued` are in it still (2026-11-14).~~
  `barracks_queued` and `combat_queued` at item 4159's second residue
  (14.5). A port adds the arm to `leader_long` and removes the entry.

### 14.4 Reached by a plain game

Yes, for every live writer; carriers and the FB upgrade in the Modern
ages. The
stale `scholar_militia` +1 is reached through a General's decoy over a
militia, or a Spy's bribe of a militia, landing in a slot that last held a
Scholar id. Scenario and cheat creators (`ScenarioFuncSet::add_unit`,
`ScenarioEditor::add_unit`, `Game::action_cheat_init_unit`) are out of
plain play. `air_queued` below zero is legal code but, as far as read,
unreached in a plain game.

### 14.5 How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/queued-*.md`). ~~no diff backs it
yet.~~ **Coverage since item 4167:** the record diff backs `dock_queued`
and `scholar_militia` (0 on every scored dump, so a reading's claim the
dump cannot falsify) with no parting. The other five bins part only beside
`num_queued`'s own partings: `air_queued` and `factory_queued` on
run1075's 2583 (who 1, ours 10 / 1, theirs 13 / 8, beside `num_queued[261]`
0/3 and `[223]` 0/7), and `barracks_queued`, `combat_queued` and
`stable_queued` on five closing frames whose queues the original has
emptied (first: run1262's 6107, who 1, ours 8 / 8 theirs 0; run1250's
8778 adds `stable_queued` 5/0). The bins' rule is not what parts.
**Since item 4159's step T** the bins' step is run on the original's own
`num_queued` moves (`Sim::armed_queued_bins`, then `step_bin` one `±1` at
a time) over every pair the 910 dumps hold (477,126): `stable_queued`
(338 moving), `factory_queued` (188), `air_queued` (288) and `dock_queued`
(136) transfer on every pair, and the first three are released and
emitted. `barracks_queued` and `combat_queued` part on one: run462's
who 1, 10367 → 10368, ours 2 theirs 1, where building 2020's queue
retargets an entry from `TypeIndex` 134 to 84 and `num_queued` does not
move (134 has drifted to its floor, three entries queued against a count
of 0, the graft-chain arm's residue), so the step's input is not what the
array prints. ~~They stay held (parked 4159Ta).~~ **They left
`LEADERS_HELD_OUT` with item 4159's second residue**, by entry 131 §1 and
not by transfer: the closing-frame partings above went with item 4189 (the
human's quit replayed, whose conquest victory empties the computer's
queues), our walk of run462 holds both bins across 10367 → 10368 where the
transfer cannot, and a probe of every leader-record parting over the whole
`diff::` suite finds none for either. Emitted, they agree on all 226 walked
packet leaders, non-zero on 49 and 51 (run1359, frame 5619, leader 1: 12
each).

Verdicts: `scholar_militia` 13 confirmed, 1 corrected, 1 open; each queued
leaf 16 confirmed, 1 corrected, 1 open. The writer nets over the listing
found 75 stores in exactly 12 functions for the six, and 2 leader stores
for `scholar_militia`. No writer was missed. The corrections:

- **The floor.** "Never below zero" was corrected to "skip a negative step
  at exactly 0". A negative counter is not floored by the `-1` copies. This
  changes the rule.
- **The immortal spells** cannot strand `scholar_militia`. No change to the
  rule.

Confidence is high on writers, predicates and steps (from the listing:
`6e0ecd`, `6e0f97..6e0fa7`, `6209d7`), and high on the stale +1 mechanism
(each link read). It is medium on below-zero `air_queued` being unreached,
and medium on which buildings train `domain 2` types (data). No kept-dump
value is cited.

### 14.6 Not established

- **How often a plain game meets the stale `scholar_militia` +1.** A
  capture settles it: a Scholar sent to arms and killed, then a General's
  decoy over a militia, reading `scholar_militia` from the leaders line
  before and after (expect +1). The same probe settles whether the `+0x8e`
  captain guard passes on a recycled slot. `+0x8e` is not reset before
  `Object::init`, so the read predicts it passes when the previous
  occupant was its own captain.
- **`Build::activate`'s cross-queue cancel.** Does the cancelled item
  (`BuildData::find_in_queue` after `BuildData::count_queue`) ever have an
  attacking unit type? Only then does it step the six. Reading
  `Build::activate`'s item origin settles it.
- **Data not opened.** Each of these is settled by reading the shipped
  table:
  - the `is_list` of MILITIA and SCHOLARS (the crate's `0x42..=0x44` and
    `{0x34, 0x35}`);
  - whether an Immortal type's `is_list` names MILITIA;
  - whether any building trains a Militia-line type through `Build::train`;
  - the `where`/`domain` columns that say whether the crate's per-`where_`
    bins coincide with the original's four bins and air fallthrough.
- **A plain-game drift of `air_queued` below a carrier's count**, the only
  way to below zero. None was found. A capture that loses a carrier with
  planes queued, diffed on `air_queued`, would witness the `-n`.

## 15. Missiles, repairs, bribes and nukes

### 15.1 Leaves

- `repair_stamp` (+0x208), `int`: the frame a repair was last refused.
- `missiles_used` (+0x7c0), `int`: V2 and Cruise Missile rounds landed.
- `units_bribed` (+0x8f4), `int`: units taken by Bribe.
- `nukes_launched` (+0xa38), `int`: nukes out holding a strafe.

Each leaf has exactly one event writer; nets over the whole listing found
no other. All four lie inside the header's bulk writers (and `Leader::close
(006b7f80)`'s memset, which has no direct caller).

### 15.2 The rule

**`repair_stamp`.** Writer `Unit::do_repair (005ee420)`, index the
repairer's owner (`unit+0x9`, a byte). Event: a repair step that is
refused. Before charging, `do_repair` walks the six goods `g` in `0..=5`. A good
counts when it is `type_avail(g, 1)` and has a nonzero price. Each counted
good has a due of 0 or 1 this step (1 when the truncated quotient before the
step is below the one after it; the float `due` is the repair mechanic's,
item 3346). The first counted good whose stock `< due[g]` (signed) refuses
the step:

1. kill the repairer's current order;
2. if `frame − repair_stamp[owner] ≤ 150` (signed, wrapping), return;
3. else `repair_stamp[owner] = frame`;
4. then the refusal message, for the console player only.

The stamp is written for every player, AI or human, before the console
test. It is an assignment, not a step. A refused call charges nothing (the
charge loop is reached only past the goods test). Edge: because `due` may be
0, a priced good with a **negative** stock refuses even when this step owes
none of it. Keep the comparison signed and against `due`.

Reset: 0 at `Leader::init (006e3930)`, an explicit store on both arms
(the memset runs only when its second argument is negative). Nothing
mid-game resets it; `reset_score` does not. Readers: `do_repair`'s
throttle and `log_data` only.

**`missiles_used`.** Writer `Ammo::do_damage (00678060)`, index the round's
`who` (`AmmoData+0x3c`, the shooter's player at launch). The path, in order:

1. Guards: object `o ≥ 0`, `who ≥ 0`, graphic-piece type `≠ 9`.
2. Splash arm only: `splash_area ≠ 0`.
3. The shooter object (`objects[who][o]`, the missile itself) has a type
   with `obj_masks & 0x8000000`; else straight to `hit_target`, no count.
4. Note `is(0x13b, 0)` (the Nuclear Missile line, non-strict).
5. Shield: find the landing tile's owner `L` (a signed byte). On an ocean
   tile, `L` is the first owned (`≥ 0`), on-map, non-ocean cell of a
   120-entry offset ring; none found leaves −1. If `L ≥ 0`, `L` holds
   `MISSILE_DEFENSE_BONUS` (693) and `L ≠ who`, the round closes, no count.
   The test is `≠`, not "enemy": an ally's shield stops it too.
6. A Nuclear Missile line shooter takes the nuke arm and returns, no count.
7. Otherwise the `S_NUKE_HIT` sound, then `missiles_used[who] += 1`, then
   `hit_target` and the splash.

Reset: 0 at `Leader::init`; never decremented. Reader: `get_support_count
(006da110)`, feeding `TypeData::get_cost (00664090)`. On its by-type
fall-through, for exact type `0x139` (`V2ROCKET`) or `0x13a`
(`CRUISEMISSILE`), it adds `missiles_used[player]` to the count. So each
landed V2 or Cruise round makes that player's next one dearer. The term
sits after the group-count arm (types with `progression & 1` and
`+0x1e8 ≠ 0` return first). In the shipped `unitrules.xml` both missiles
have `PROGRESSION 0`, so the term is live. The Americans' bomber discount
below it does not touch them.

**`units_bribed`.** Writer `SpellType::cast_bribe (00672d00)`, index the
caster's player (`param_2`). Exemptions first, none of which counts:

- own target (`param_2 == param_4`): a separate arm;
- an ally's unit (the target is the caster's `who`, or relation 2 both
  ways), unless teams are locked (`team_style ∉ {0, 8, 11}`) **and** the
  target leader lacks `leader_flags & 2`: `unpay_cast_costs`;
- a unit with `has_general(target, 0, 0x165) ≥ 0` (CEO cover):
  `unpay_cast_costs`;
- a non-unit target: the building/city arm, which never counts.

A unit past these meets no further test. Every message branch joins at one
point: `units_bribed[caster] += 1`, then `Unit::swap_team` (vslot `0x94`).
The count precedes the swap.

Reset: `Leader::reset_score (006e37f0)` stores 0. `Leader::init` calls it
(and has no store of its own), and `Setup::build_game (005ac190)` calls it
again for every slot with `leader_flags & 1`, inside its `param_2 == 0`
block. Never decremented. Readers: `AchieveChartPane::set_chart_data
(007f2c40)` (UI) and the checksum; no sim decision, not in `log_data`.

**`nukes_launched`.** Writer `Unit::come_out (00617c10)`, index the unit's
owner (`unit+0x9`). After placement, it counts only when all of these hold:

1. the unit `is(0x13b, 0)` (Nuclear Missile line);
2. its order list head `+0xdc` and current order `+0xcc` are non-null;
3. the current order's `get_strafe_order` (`UnitOrder` vslot `0x100`) is
   non-null, which only a `StrafeOrder` answers (every other order's slot is
   the folded zero, from the PE vtable bytes and RTTI);
4. that order's `ox` (+0x8) and `whom` (+0xc) are both `≠ −1`.

Then `nukes_launched[owner] += 1`. Every caller of `come_out` is a site: the
silo launch, ejections, the contents of a killed holder.

Which nukes qualify: `Build::do_missile_launch (00622670)` calls `come_out`
for every popped missile; its order test gates only the announcement and
sound (and its `STRAFE` arm is dead, as `is_ally(leaders[p], p)` is 1). And
`add_strafe_order (005e48c0)`, the only maker of a `StrafeOrder` (plus
`copy_order (0072f900)`, which copies one that exists), turns a strafe by a
bit-27 unit at a target `Object::valid_target (00648ba0)` accepts into
`add_air_attack_ground_order`. A Nuclear Missile has bit 27. So **a nuke
counts only when it was ordered to strafe an object that
`ObjectData::valid_target_const (006472c0)` refused at order time**: a
non-enemy, a slot outside `0..7`, an inactive, off-map or wrong-domain
target. A nuke ordered at a valid enemy, or at the ground, holds
`AirAttackGroundOrder` and does not count. `do_garrison`'s strafe passes
`−1,−1` and fails step 4.

Reset: 0 at `Leader::init`; never decremented. Reader: `log_data`.

### 15.3 In the crate

**Since item 4176 all four are held**: `repair_stamp`, `missiles_used`
and `nukes_launched` in `sim::leaders::tallies` (behind
`SimDoRepair::feedback_stamp`, in `Sim::land` after the nuke arm, and in
`Sim::come_out` before the squad's push), `units_bribed` as
`PlayerTech::bribes`; `nuke_ramp_extra` adds `missiles_used` for
`0x139` and `0x13a`. The map as it stood before:

- **`repair_stamp`.** The event is `do_repair_steps`
  (`crates/sim/src/orders/jobs.rs:1802`), the throttle at `:1915`
  (`frame.wrapping_sub(feedback_stamp) < 0x97`, the same test), the signed
  `due` comparison at `:1912`, owner index at `:2102`. Storage is a stub:
  `SimDoRepair::feedback_stamp`/`set_feedback_stamp` at `:2105`–`2110`.
  **Trap:** the stub returns `i32::MIN`, which makes the throttle **always
  return** before the store, not "always due" as its SEAM says. Harmless
  while both arms are empty. Port: a per-player `i32`, 0 at init, behind
  those two methods.
- **`missiles_used`.** The event is `Sim::land`
  (`crates/sim/src/combat/fight/projectiles.rs:560`): shield at
  `:608`–`614`, nuke arm at `:617`–`620`. Put the `+1` keyed `p.owner`
  after the `is_nuke` return, under `mask::MISSILE`, before the splash
  walk. Storage beside `Nukes::used` (`combat/nuke.rs:76`). The reader is
  `nuke_ramp_extra` (`economy/pricing.rs:281`–`300`), whose doc says the
  term is unmodelled: add `if t == 0x139 || t == 0x13a { extra +=
  missiles_used[who] }`, on the by-type count only, where it already feeds
  (`of_type`, `:851`–`855`). **Trap:** `crates/sim/src/ids.rs` names
  `0x139` `CRUISE`, but `0x139` is `V2ROCKET` and `0x13a` `CRUISEMISSILE`
  (`air/airbase.rs:42`/`48` have them right). Key on the numbers.
- **`units_bribed`.** Already counted: `tech[a].bribes += 1` at
  `crates/sim/src/spells/bribe.rs:42`, field `PlayerTech::bribes`
  (`tech.rs:771`), test `spells/cast/tests.rs:544`. Not wired: the value
  match in `checksum/leaders.rs` falls to `_ => None` (`:1305`). Add
  `"units_bribed" => one(i64::from(self.tech[w].bribes))`. Gap:
  `Sim::cast_on` (`spells/cast.rs`) re-tests only same owner and CEO cover,
  not the ally refusal. The order-time `bribe_arm`
  (`spells/spell_valid_target_view.rs:183`–`186`) carries the same ally
  rule, so the gap shows only when an alliance forms between order and
  cast.
- **`nukes_launched`.** The event is `Sim::come_out`
  (`crates/sim/src/units/garrison.rs:376`). Port after placement, gated on
  `air_line_is(u, NUCLEARMISSILE)` and `Body::Strafe` with `target:
  Some(_)` (`StrafeOrder::target` is `ox/whom`, `orders/order.rs:498`–`501`).
  Already faithful: `do_missile_launch` (`air.rs:1799`) calls `come_out`
  unconditionally (`:1825`), and `add_strafe_steps`
  (`orders/order_list.rs:1854`, `:1873`) converts a missile's valid strafe.
- **Checksum.** Rows `checksum/leaders.rs:74`, `:141`, `:190`, `:259`. Each
  port removes its `("<leaf> (unheld)", 2)` entry from `LEADERS_HELD_OUT`
  ~~(`crates/rondata/src/diff/checksum_lines.rs:1814`, `:1816`, `:1821`,
  `:1846`)~~; all four left it at item 4176.

### 15.4 Reached by a plain game

- `repair_stamp`: yes, any repairer short of a charged good after frame 150.
- `missiles_used`: yes, from the Industrial age with V2 or Cruise Missiles
  landed.
- `units_bribed`: yes, Bribe on an enemy unit.
- `nukes_launched`: the writer runs on every `come_out`, but the predicate
  needs a nuke holding a strafe at a refused target, which an ordinary
  launch never carries. Expect 0 in plain play until a capture says
  otherwise. `ScenarioFuncSet::add_unit` (triggers) is among
  `add_strafe_order`'s callers, out of plain play.

### 15.5 How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/odd-counters-*.md`). ~~no diff backs it
yet.~~ **Since item 4176 the record diff compares `repair_stamp`,
`missiles_used` and `nukes_launched`** on every scored dump that prints the
record, and all three agree everywhere; `missiles_used` moves in kept
dumps (the census at this file's head), the other two are quiet, so their agreement is a reading's claim the
dump cannot falsify. `units_bribed` has the leaders line alone (0 = 0 on
run 1562's frame 91).

Verdicts by leaf (confirmed / corrected / open): `repair_stamp` 15 / 1 / 0,
`missiles_used` 16 / 0 / 0, `units_bribed` 15 / 1 / 0, `nukes_launched`
10 / 2 / 1. The corrections that changed a rule:

- `do_missile_launch`'s order test gates the announcement, not the
  release; `come_out` runs for every popped missile.
- A nuke strafing a valid object does not keep a `StrafeOrder`:
  `add_strafe_order` converts it to an air-attack-ground. This is what
  makes `nukes_launched` near-dead in plain play.

The other two corrections changed no rule: `Leader::init`'s memset is
conditional (the explicit store zeroes `repair_stamp` either way), and
Bribe's own-target arm draws down the caster's `+0x96`, not the target's
(not a count). Added by the adjudication: the negative-stock edge of the
repair refusal, and the shipped `PROGRESSION 0` of both missiles, which
keeps the `missiles_used` price term live.

Confidence is high for every writer and predicate, each read from the
listing over its branch (`5ee99f`..`5eeaa4`, `678186`..`67861b`, every
route into `67306a`, `61883d`..`6188fa`), and `get_strafe_order` from the
PE vtable bytes and RTTI. No kept dump was consulted.

### 15.6 Not established

- **Whether any plain-game path gives a nuke a strafe at a refused
  target** (the console's right-click on a non-enemy, `Group::action_flight`'s
  `NUCLEARMISSILE` arm, the AI's nuke choice); not read. A capture with
  nuke launches read under `log_data`'s `nukes_launched` settles it: a
  value above 0 after launches at enemy targets refutes the reading.
- **Which types carry `obj_masks` bit 27 outside the nuke line**, and
  **whether a missile ever lands more than one round per detonation** (both
  readings assume one). Data, held in the crate's `mask::MISSILE`. A
  capture with a V2 landing and a later V2 priced settles both.
- **Whether a stock can go negative**, which makes the repair edge
  reachable. The economy's question; the charge clamps only the second
  ledger.
- **`hit_target` order.** The crate calls it at `projectiles.rs:577`,
  before the shield and nuke tests; the original only after them. It
  matters only if it has side effects on a round that then dies; not
  adjudicated.
- **Bribe's own-target arm** skips `unpay_cast_costs` while the crate's
  refuses with `unpay_cast_mana`; not adjudicated, the bribe owner's.

## 16. `cannon_time`, `handicap` and `multi_diff`

Three words a game build writes from the lobby and that nothing moves in a
plain game. None of them is 0 by rule: `multi_diff` holds the lobby's
difficulty byte.

### 16.1 Leaves

- `cannon_time`, +0x48, `ulong`, a count of uses. Slot `i` at
  `0xe3a3d8 + i·0x6eec`.
- `handicap`, +0x4c, `int`, a row 0..20. Slot `i` at `0xe3a3dc + i·0x6eec`.
- `multi_diff`, +0x50, `int`, a difficulty level. Slot `i` at
  `0xe3a3e0 + i·0x6eec`.

### 16.2 The rule

**`multi_diff`.**

- **Writer in play: `Game::init_handicaps (0058abf0)`**, once per game
  build, after the leaders are cleared, for each seated slot 0..7
  (`leader_flags & 1`). Human and computer slots alike: no test of the
  human bit sits on the path. Slots 8, 9 and unseated slots keep the
  memset's 0. The predicate, in order:
  1. a scenario (`Game::is_scenario (0043ec70)`) with `semaphore` bit 26
     clear: no store;
  2. bit 2 (multiplayer) or bit 26: `aidiff[i]` if non-negative, else 2.
     `aidiff[i]` is the largest `Player.diff` over occupied computer
     `Player` records with `who == i`, starting from −1;
  3. otherwise: the lobby's `difficulty` byte (`Game+0x2b`, that is `info`
     +0xc, the lobby union +0x18, `difficulty` +0x7).
- **Bit 26** (`Game+0x823 & 4`) means "a scenario chosen from the skirmish
  setup window". Its one setter is `SetupWin::setup_game (005b3860)`, when
  the setup combo 0x36 picks entry 10. `Game::run_scenario (005860c0)` and
  `Game::run_playback (00586ea0)` clear it. A random-map skirmish never sets
  it.
- **Writers off the plain path:** `DropControl::process_drop (00959500)`
  stores 3 when a dropped network player's slot has no other occupied
  `Player` record (any kind, person or computer, keeps it). Multiplayer
  only. `ScenarioRead::load_leader_chunk (009ac080)` copies the chunk's
  +0xe8 after a `Leader::init`. `ScenarioFuncSet::set_leader_difficulty
  (009e5350)` stores its 1..6 argument raw, on an occupied slot with
  `leader_flags & 2`. The editor stores in `IFaceEditorNations::
  on_combobox_select (009897d0)` and `ScenarioEditor::change_difficulty
  (0099bc00)` are editor only.
- **Dead or overwritten:** `Leader::set_diff (006d2470)` has no reference
  at all. `Leader::Leader (006d2bf0)` stores 2, which the memset at
  `Leaders::init` erases.
- **Step and reset:** none per frame. Reset at the next game build. The
  bulk writers apply as in the header.
- **Reader:** `LeaderData::get_diff (006ec000)` and its inlined copies, and
  `get_gather_handicap (006d66a0)`. Under bit 2, `get_diff` returns the
  leaf raw. Otherwise it returns the leaf only under `0x821 & 0x10`,
  without `0x822 & 2`, with the leaf `>= 0`, and else the lobby byte. In a
  solo random map both arms give the same byte, so the leaf never decides
  anything there. It still holds that byte.

**Port:** each seated slot 0..7 gets `multi_diff = lobby.difficulty` (0..5,
as stored). A builder must not emit 0.

**`cannon_time`.**

- **Seed: `Leader::init (006e3930)`**, on every call and both tribe arms.
  The negative-tribe test skips only the memset. The value is
  `CANNON_TIMES_ROW[lobby.cannon_times]` (`Game+0x33`, rows of stride
  0x58, field +0x3c), with the shipped `rules.xml` `cannontimes` rows
  `[0, 1, 2, 4, 8]`. The seed is not gated on seating, so it covers slots
  0..9.
- **Step: `TurnControl::start_cannon_time (00956500)`**, on an applied
  command 0x4d. Exemptions, all must pass: the sender `who >= 0`; nobody is
  already in cannon time (`cannon_time_who < 0`); `cannon_time != 0`. Then
  `cannon_time -= 1`. It also stamps the cannon-time `who`, frame, saved
  speed and tick. A refusal posts feedback only when `who` is the console's.
  `start_cannon_time` and `process_cannon_time (009464f0)` test no
  semaphore.
- **The only issuer**, `CommandManager::issue_cannon_time (00941260)`,
  refuses without `semaphore[0] & 4` (multiplayer). It then sends 0x4d only
  if the console leader's `cannon_time` is non-zero (unsigned `> 0`).
- **Not writers:** `Leader::reset_score (006e37f0)`. The store at 006e3f6a
  in `Leader::init` goes through the +0x6eb8 `LeaderDataEncrypt*`, not this
  leaf.
- **Reset:** the next game build. The bulk writers apply as in the header.
- **Readers:** the two guards above, plus `IFaceMainBase::update_visibility
  (00811d40)`, which greys the button (UI only). `log_data` does not print
  it.

**`handicap`.** Offsets in this rule are `Player`'s: `flags` +0x30, `who`
+0x33, `team` +0x34 (signed), `handicap` +0x35, `diff` +0x38.

- **Writer in play: `Game::init_handicaps (0058abf0)`**, the same call and
  seating loop as `multi_diff`, over the eight lobby `Player` records.
  1. **Pass 0:** `own[i]` is the largest `handicap` over occupied records
     with `who == i`, of any kind, starting from 0.
  2. `sum[i] = own[i]` if `Game::is_cooperative (00594810)`, else 0.
  3. **Human pass**, over records with `(flags & 5) == 5`, sender `h` its
     handicap, slot `w` its `who`, for each seated `i`:
     - `w == i`: `own[i] = max(own[i], h)`, `sum[i] += h`;
     - `w != i` and `team != get_team(i)`: `enemy[i] = max(enemy[i], h)`;
     - `w != i`, same team: `mates[i] += 1` unless `team == 8`, and
       `sum[i] += h`.
  4. `top = max(0, max over seated i of sum[i])`. The maxima of `own` and
     `enemy` are also computed and discarded.
  5. The store, every division signed and truncating toward zero:

         if mates[i] == 0: h = clamp(top − sum[i], 0, 20)
         else:             h = clamp(((top − sum[i]) / (mates[i] + 1)
                                      + max(0, enemy[i] − own[i])) / 2, 0, 20)
         handicap[i] = h / max(1, num_teams − 1)      // num_teams: Game+0x6a4

  Slots 8, 9 and unseated slots: 0. A computer record's byte enters
  through `own` (and so `enemy − own`) and, under `is_cooperative`, the
  seed of `sum`. `Player::init` zeroes every byte, so this is moot in a
  plain game.
- **Off the plain path:** `ScenarioRead::load_leader_chunk (009ac080)`
  stores the chunk's +0xe0 at three sites, each behind `semaphore[3] & 4`
  clear (bit 26).
- **Step and reset:** none per frame. Reset at the next game build.
- **Readers:** `LeaderData::get_handicap (006da740)`, called from
  `ObjectData::train_time (006508c0)` (two sites), `World::
  compute_reg_territory (006b0bb0)` and `get_gather_handicap`'s tail, every
  caller behind `semaphore[0] & 4`. `get_handicap`'s difficulty shift
  (+5/+10/+16) runs only with that bit clear, so no caller reaches it.
  `get_handicap_level (006d6740)` has no caller.

### 16.3 In the crate

- ~~**No leaf is held.**~~ **Held since item 4162**, which released all
  three from `LEADERS_HELD_OUT`. All three are in `LEADER_FIELDS`
  (`crates/sim/src/checksum/leaders.rs`), and `Sim::leader_long`
  ~~(`:949`) has no arm for them. Each is a `(unheld)` entry of
  `LEADERS_HELD_OUT` with count 2: `cannon_time` at
  `crates/rondata/src/diff/checksum_lines.rs:1771`, `handicap` at `:1793`,
  `multi_diff` at `:1815`.~~ has an arm for each. Each arm below removed its
  entry; the bullets are the plan as it stood.
- **`multi_diff`:** add an arm returning `i64::from(self.ai.lobby.difficulty)`
  for each seated slot. The walk already skips unseated slots.
  `Sim::ai_difficulty` (`crates/sim/src/ai/ai_types.rs`) is `get_diff`'s
  solo arm, and `diff_of` (`crates/sim/src/ai/army/target_gate.rs`)
  uses it.
- **Trap: the live `lmulti` answers −1** (`target_gate.rs:397`). The
  original holds the lobby byte. Nothing reads it while `semaphore()`
  answers `[0; 3]`, but the port points `lmulti` at the same value as the
  checksum arm so the two cannot drift.
- **Trap: the default lobby is not the answer.** `impl Default for Lobby`
  (`crates/sim/src/ai.rs`) sets `difficulty: 0`, but the harness
  fills the lobby per capture. The pinned pairs carry 5
  (`crates/rondata/src/diff/persian_classical_pair.rs`'s `difficulty`), 4
  (`french_medieval_pair.rs:23`) and 2 (`aztec_word.rs:22`). A constant 0
  is wrong on all of them. `crates/rondata/src/diff/leader.rs` listed the
  leaf as unmodelled ("an input, not state").
- **`cannon_time`:** add `cannon_times` to `ai::Lobby`, parsed from the
  dump's `CANNON_TIMES`, and an arm returning the row's count.
  `Command::CannonTime` is decoded (`crates/rondata/src/commands.rs`)
  and consumed by nothing. The step needs a 0x4d arm only for a
  multiplayer stream.
- **`handicap`:** an arm returning 0 for every seated slot is right only
  while the lobby carries no per-player handicap. The full computation needs
  each `Player`'s `team`, `handicap` and `flags`, and `num_teams`, which
  `rondata::recgame::Slot` carries and `ai::Lobby` does not.
  `Holdings::handicap` (`crates/rondata/src/diff/leader.rs`) is a
  different quantity.

### 16.4 Reached by a plain game

- `multi_diff`: every random-map game reaches the store. It is frozen at
  the lobby byte and decides nothing.
- `cannon_time`: the seed is reached, and it is 0 under the default
  `CANNON_TIMES 0`. The step never fires solo: the issuer needs the
  multiplayer bit.
- `handicap`: reached. With one person at handicap 0, every `sum` and `top`
  is 0, so every slot is 0. No reader consumes it without the multiplayer
  bit.

Behind multiplayer: the `aidiff` arm, `process_drop`, the cannon-time step,
and every `handicap` reader. Behind triggers: `set_leader_difficulty`.
Behind scenarios and the editor: `load_leader_chunk`, bit 26, and the
editor stores. `Leaders::clear` runs at game end.

### 16.5 How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/lobby-words-*.md`); ~~no diff backs it
yet.~~ Since item 4162 the record diff compares `multi_diff` and `handicap`
on every scored dump that prints the record, and the leaders checksum line
holds all three on run 1562's frame 91. `cannon_time` is not printed in
the record, so the checksum line (0 against 0) is its only backing;
`handicap` is quiet everywhere, so only its zero is backed.

Verdicts (confirmed / corrected / open): `multi_diff` 12 / 2 / 0,
`cannon_time` 12 / 0 / 0, `handicap` 14 / 1 / 0. The corrections that
changed a rule:

- the plain-game `multi_diff` is `lobby.difficulty`, not 0;
- `process_drop` keeps a leader human while any other occupied record
  holds the slot, person or computer (it tests no human bit);
- a computer record's `handicap` byte also seeds `sum` under
  `is_cooperative`.

The bit-26 setter and clears are new, beyond both readings.

The writer sets rest on an absolute-address net and a walking-pointer
sweep of the listing for each leaf; both match the readings' union.
Confidence is high on all three: every store, predicate and branch of the
handicap formula was read in the listing, and the offsets come from
`types.txt`.

**Witness, not a pinned diff.** Of 1,194 kept `gamelog-*.txt`, 949 print
`multi_diff` within their first 20 MB. In each, the first eight
`multi_diff` lines carry only 0 and that dump's own first `DIFFICULTY`
value: 297 / 13 / 25 / 121 / 107 / 385 at `DIFFICULTY` 0..5. One dump has
no `DIFFICULTY` line and prints 0 and 5. No dump shows a seated slot at 0
under a non-zero lobby. `CANNON_TIMES 0` appears in 1,193 of the 1,194
dumps, and every leader `handicap` line reads 0.

### 16.6 Not established

None of these changes a plain game's value.

- **Whether the solo setup window offers a non-zero `CANNON_TIMES` or a
  per-player handicap.** Either would change the frozen value, not the
  rule. A capture of a skirmish set that way settles it.
- **`is_cooperative`'s full predicate and `get_team`'s team-8 branch.**
  Both matter only with more than one person. A reading of the two
  functions settles them.
- **`ScenarioEditor::change_difficulty`'s callers** and **the 13 inlined
  `get_diff` copies** were not re-read. Neither changes the plain-game
  value.
- **`LeaderData::walk_data` on a save load** was not re-read for these
  leaves. It belongs to the save track.
- **The dump observation becomes a diff** once the three arms land: the
  `rondata::diff` leaders line then compares them on every capture.

## 17. The spell bits of `tech`

### 17.1 Leaves

- `tech.ptr`, bits `0x275..=0x2ab` (55 spell types), of `tech` at +0x6c0c,
  `BitMask<806>` (head `(806, 101, ptr)`, 101 bytes of bits). The spell bits
  are bytes `0x4e..0x55` of the array. `tech_at_start` (+0x6c80) never holds
  a spell bit.

### 17.2 The rule

**Writer.** One, in a plain game: the spell pass of `Leader::init
(006e3930)`, listing `6e45d9..6e461d`. It runs after the age/tech, building
and unit passes and immediately before `reset_obs_flags` (`6e4621`). It
writes `tech` only.

**Event.** `Leader::init`, once per live slot at setup. Its one plain-game
caller is `Setup::build_game (005ac190)`. `Setup::build_leader (005abc70)`
calls it too, but has no caller and no data reference (dead). The other
callers are out of plain play: `WalkDataGame::walk_data`, `MapScenario::make`,
`Leaders::init`, `ConquestGame::build_conquest_game`,
`ScenarioEditor::new_leader` and six sites in `ScenarioRead::load_leader_chunk`.

**Predicate**, for each spell type `t` in `0x275..=0x2ab`, on the player's
`tech` as the earlier passes left it. Set the bit when `type_avail(t, 1)` is
non-zero **and** (`preq[0] != -1` or `spell_flags & 1 == 0`). For a spell,
`type_avail (006e33a0)` is non-zero exactly when both of these pass:

1. `has_preq (006db810)`: every preq slot `q` is `-1`, or `q >= 0` and held.
   A `-2` (`TYPE_ANY_BUILDING`) slot refuses, because `has_tech (006e0c80)`
   answers 1 for `-1` only.
2. `type_eligible (006dbd10)`:
   - the tribe test `tribe_can_type (006d9410)` (the `TypeIndex` overload):
     `(1 << (tribe & 31)) & tribe_mask` non-zero. A slot with tribe `-1`
     tests bit 31, which a 24-bit mask lacks, so it fails;
   - no preq slot `< -1`, so a `-2` is refused here a second time;
   - a preq that is a non-bonus, non-epoch tech whose age exceeds the game's
     `ending_technology` refuses.

   A spell then reaches the default tail and answers 4.

**With the shipped rows** (the 55 loaded `SPELLTYPE` records): every
`tribe_mask` is 24 ones (`16777215`), and no row has `spell_flags` bit 0
(letter `a`), so the second conjunct always holds. `preq` is `[-1,-1,-1]` on
46 rows, which are set. It is `[-2,-1,-1]` on eight, which are never set:
`0x276, 0x278, 0x279, 0x27e, 0x282, 0x284, 0x285, 0x287`. `RADARSPELL`
`0x299` has `[548,-1,-1]` (`INDUSTRIAL_AGE` 0x224), so it is set only when
Industrial Age is held at init and `ending_technology` admits it.

**Step.** Bit `t` of `tech` goes 0 → 1, once. `tech_at_start` is not
touched.

**Reset.** `Leader::init`'s own zeroing (its `BitMask<806>::init`, and the
memset of its `param_2 < 0` arm) precedes the pass. Beyond that, only
construction and teardown clear the bits: `LeaderData::LeaderData
(006d7540)`, `Leader::close (006b7f80)`, and the header's `Leaders::clear`
and `walk_data`. Nothing in a plain game clears the bits or re-runs the pass.
**Reaching Industrial Age by research does not set `RADARSPELL`'s bit.**
`Leader::lose_tech (006d2850)` has only unit and tech arms, so it cannot
clear a spell.

**The other setter, dead in a plain game.** `Leader::gain_tech (006dcb60)`
sets any bit unconditionally, and none of its loops reaches `0x275`. The
only plain-game route that gives it a spell is `Build::finished
(00628490)`'s fall-through when `has_spell` is 0 at the finish (`628687`,
`628548`). That needs a spell that was available when queued and
unavailable when it finished. `BuildData::can_make (0062db10)` refuses to
queue an unavailable type. Nothing in a plain game takes availability away:
the tribe and `ending_technology` are fixed, a `-1` preq is always held, and
an age is lost only through `Leader::set_age (006d25a0)`, whose callers are
the console, scenario functions and `UnitBalance::next`.

**Out of plain play:** the cheats `action_cheat_give_techs (00593180)` and
`action_cheat_zero_techs (00593120)`, `ConsoleWin::run_cmd`,
`disable_type_by_tribe (00a006a0)`, scenario, editor and CtW, and
`walk_data`. Both writer nets (the export, and every displacement or
absolute address into the eight slots' `tech` struct in the listing) found
no other writer.

**Readers.**

- `has_spell (006e0bc0)` reads the bit only for a letter-`a` row. Otherwise
  it returns `type_avail`, so with the shipped data it never reads the bit.
- `has_tech (006e0c80)` reads it raw.
- **`Build::do_queue (0061e410)` at `61e501`** reads it for any queued
  type. When the building `is(MISSILESILO 0x208)`, a missile is inside
  (`inside_down` +0x28 not negative), and the head-of-queue type's `tech`
  bit is set, `do_queue` returns without progressing the queue, unless that
  type is `DISBAND` (0x29a). `DISBAND`'s bit is one of the 46, so the named
  exemption is what lets a loaded silo disband. No other spell names the
  silo in its loaded `from`/`from2`/`where`, so today this changes nothing.
  A port of the bits must keep the exemption.
- The rest are interface (`BuildOut::make_options`, `IFace*`,
  `WallOut::draw`, `ConsoleWin::tell_tech`), `save_leaders_chunk`, CtW,
  `log_data` and the checksum. No other sim decision in a plain game reads a
  spell bit.

### 17.3 In the crate

**Held since item 4187.** `TechTree::spell_pass` runs inside
`TechTree::start` between the building/unit loop and `reset_obs_flags`, the
original's order, over `TechTree::spells` (`SpellRow`: `PREQ0`,
`TRIBE_MASK` and letter `a`, loaded from the craft rows in `TypeIndex`
order); the bits are `PlayerTech::spells` (bit `i` is `0x275 + i`), and
`Sim::leader_tech_bits` adds them to the `tech` mask the leaders line and the
record diff read, never to `tech_at_start`. The eligibility's ending-age
clause is the crate's own `type_eligible` clause (an age preq past
`ending`). The reading's map, which the port followed:

- ~~**No spell pass.**~~ `TechTree::start` (`crates/sim/src/tech.rs:2235`) ends
  its building/unit loop at `:2290–:2320` and calls `self.reset_obs_flags`
  at `:2321`. The pass goes between the two, the original's order.
- **No slot to hold the bits.** `Kind` (`tech.rs:100`) ends at `Gov`
  (`:117`), so `PlayerTech::tech` (`:720`, `Vec<bool>` over tree entries)
  has no spell entry. Either add the 55 to the tree, or keep a 55-bit side
  mask on `PlayerTech`.
- **No inputs.** `orders::SpellType` (`crates/sim/src/orders/order.rs:95`,
  filled at `crates/rondata/src/load.rs:725–740`) carries `flags` but no
  `preq[0..3]` and no `tribe_mask`. Load both from the craft rows.
- **Emission.** `bits_of` (`crates/sim/src/checksum/leaders.rs:704–710`)
  maps through `tree_type_index` (`:524`) and cannot name `0x275+`. With a
  side mask, append `0x275 + i`. Feed the `tech.ptr` mask only, never
  `tech_at_start`.
- **SEAM.** `queue_disband` (`crates/sim/src/cities/queue_disband.rs:172–174`)
  stands in for `queue_here`, `type_avail` and `has_spell` of `DISBAND`, and
  answers yes. That stays correct, because `DISBAND` is among the 46.
- **Trap: the `-2` refusal lives in two checks.** `has_preq` (which runs
  first) and `type_eligible` each refuse a `-2` slot alone. A port may skip
  one only knowing the other still refuses the eight rows.
- **Checksum.** The port removes `("tech.ptr", 2)` from `LEADERS_HELD_OUT`
  ~~(`crates/rondata/src/diff/checksum_lines.rs:1839`)~~ (done at item
  4187). It should also turn
  agreeing the two 101-byte `tech` array ranges (one per walked leader)
  that the pinned `LEADERS` tuple (`:1746`) counts among its four parted
  ranges.

### 17.4 Reached by a plain game

Yes. A skirmish against the computer runs the pass for every live leader in
`Setup::build_game`, before the first frame, and sets 46 bits at an Ancient
start. The `RADARSPELL`-set branch needs an Industrial-or-later start (or
`all_techs`), which a lobby option reaches. The `gain_tech` route is dead in
a plain game. The cheats, the console, `disable_type_by_tribe`, scenarios,
the editor and CtW are out of plain play.

### 17.4a A building bit the port found: the Senate (item 4187)

On the packets the `tech` array parted on 160 of 226 walked leaders after the
spell pass, every one on **bit `0x1b6`, the Senate, ours 1 theirs 0**
(run1496's frame 1539, leader 0, first), on every leader of a game started
at Classical or later and on none of an Ancient start. `Leader::init`'s
building pass asks `type_avail(t, 1)`, whose Senate arm (item 3597,
`Sim::senate_avail`) asks `find_capital` — and `Leader::init` runs before any
city stands, so it answers 0. The tree's own `type_avail` has no city to
ask and answered 4. `TechTree::start` now skips the Senate (`roles.senate`).
The bit has no sim reader (a Senate is not an upgrade building, so its bit
gates nothing), so no walk moved; after it, the array agrees on all 226.

### 17.5 How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/spells-*.md`). **Diff-backed since item
4187**: `tech.ptr` is the whole 101-byte array, and it agrees on run 1562's
frame 91 (the two `tech` ranges of the leaders line now agree: 265 of 267
ranges, 4,515 bytes), on all 226 walked leaders of the 107 packets, and on
every level-9 record the record diff reads (`diff::leader`'s `tech` row, the
first `bits 806` mask compared as its print), moving there; it leaves
`LEADERS_HELD_OUT` by entry 128 §3.

Verdicts: 16 confirmed, 3 corrected, 0 open of 19 claims, plus one added
reader (`Build::do_queue`'s silo test). The corrections:

- The tribe test is the `TypeIndex` overload `006d9410`; it computes the
  same thing for a spell, so the rule did not change.
- `Build::finished`'s fall-through is dead in a plain game. This removes
  `gain_tech` from the plain-game writers.
- `Setup::build_leader` has no caller, and `load_leader_chunk` calls
  `Leader::init` six times. This changes the caller list, not the rule.

Confidence is high. The predicate was read from the listing (deciding lines
`6e45fa`, `6e45ff`, `6e460b`), and its inputs are the loaded records of the
run.

**Witness, not a pinned test.** For run 1562's frame-91 state packet
(`~/ron-golden/run1562/map-14/frame-snapshot.bin`), the predicate, evaluated
on the run's own 55 `SPELLTYPE` records and the leaders' held ages,
predicts every spell bit in both live slots (slot 0 tribe 4, slot 1
tribe 11). 46 are set in each, and the nine clear are the eight `-2` rows
plus `RADARSPELL`. No age `0x220..0x226` is held. Bytes `0x4c..0x57` of
`tech.ptr` read `00 00 a0 bc 4b ff ff fd ff 0f 00 00` in both slots.
`tech_at_start` is all zero, and the uninited slots 2 and 3 carry no bit.
The packet was checked against the dump: its 101 bytes, printed as unpadded
decimals, reproduce the frame-91 `bit_values` strings exactly, for `tech`
and `tech_at_start`, in all four `LEADERDATA` blocks of `gamelog_p.txt`
(lines 816919, 829176, 841435, 853480). That is one run, two tribes, an
Ancient start. No test pins it. A port turns it into the leaders line's own
`tech.ptr` diff on every gate.

### 17.6 Not established

- ~~**The `RADARSPELL`-set branch** (Industrial Age held at init).~~ Every
  late-age pair of the packets starts at Industrial or later and agrees on
  the array (item 4187), so the branch is diff-backed there.
- **`ending_technology`'s refusal** of a too-late tech preq. No shipped
  spell row has a tech preq other than `RADARSPELL`'s age, and no capture
  limits the ending age. A capture with a restricted ending age settles it.
- **A live slot with tribe `-1`, and a letter-`a` row.** Neither occurs with
  the shipped data. They are read from the listing only.
- **`BuildTypeData::queue_here` for the silo** was not read. "No other spell
  can be queued at a silo" rests on the loaded `from`/`from2`/`where`
  columns. Reading `queue_here` settles it.
- **A malformed lockstep queue order** that bypasses `can_make` and reaches
  `Build::finished`'s fall-through was not traced. Tracing the queue order's
  validation from receipt to `queue_up` settles it.

## 18. The score and its eleven parts

## 18.1 Leaves

- `score` (+0x18), i32: the sum.
- `score_explored` (+0x1c), i32: always 0.
- `score_territory` (+0x20), i32.
- `score_units` (+0x24), i32.
- `score_units_2` (+0x28), i32: armed units; not summed, no reader.
- `score_buildings` (+0x2c), i32.
- `score_economy` (+0x30), i32.
- `score_pop` (+0x34), i32: always 0.
- `score_unit_upgrades` (+0x38), i32.
- `score_research` (+0x3c), i32.
- `score_wonders` (+0x40), i32.
- `score_combat` (+0x44), i32: an accumulator, never recounted.

## 18.2 The rule

**Reset**: `reset_score (006e37f0)` zeroes all twelve, called only from
`Leader::init (006e3930)` and `Setup::build_game (005ac190)` (default 0).

**When.** `Leaders::strategy_all` runs, for each of the 8 slots with
`leader_flags & 3 == 3`, **humans included**: `check_explore`,
`plan_strategy`, `compute_score(who, forced=0)`, `diplomacy`. `do_frame`
skips it when `Game+0x821 & 8`. `compute_score` recomputes when

    frame == 0 || forced || (Game+0x820 & 0x40) || (who + frame) % 10 == 0

(`frame` before `do_frame` increments it, signed remainder), else changes
nothing. Bit 6 of `Game+0x820` has four setters: `check_victory`'s game-over
latch, `RecordGame::read_package`, `TurnControl::toggle_pause`,
`MPDropWin::on_button_clicked`. `defeat_all`'s forced `compute_score(1)` runs
only after Armageddon (`process_victory` calls it only when
`get_armageddon() <= game->armageddon`), so it only zeroes.

**Dirty bits** of `leader_flags`, cleared only by `compute_score`: bit 23
(`0x800000`) set by `Unit::init (00612100)` (owner `< 8`, signed) and
`Unit::close (0060ee50)` (owner byte `< 8`); bit 24 (`0x1000000`) set by
`Leader::gain_tech (006dcb60)` at entry. The whole-word stores in
`Game::init_rules_and_teams (00589bb0)` and `Game::init_tribes (0058a600)`
are read-modify-write and keep both.

**A recompute, in order**: `score_explored = 0`; units if bit 23 or 24, then
clear 23; buildings and wonders; economy; `score_pop = 0`; upgrades then
research if bit 24, then clear 24; territory. Then, if
`game->armageddon (G+0x6e0) >= get_armageddon()`, zero every leaf **except
`score_units_2`** and return; else

    score = combat + wonders + research + upgrades + economy + buildings
          + units + territory + pop + explored        (i32 wrapping)

Each part also zeroes and returns early after Armageddon. `get_armageddon = ARMAGEDDON (C+0xd14) + ARMAGEDDON_PER_TEAM
(C+0xd1c)·num_sides (G+0x6a8) + ARMAGEDDON_PER_NATION (C+0xd18)·num_nations
(G+0x6a0)`; ×3 if `starting_resources (G+0x2d)` is 7, ×2 if 5, 6, 11 or 12,
floor 100 if 8.

**Values.** Divides truncate toward zero; multiplies wrap at i32.
`value(t, p)` is `get_score_value` (vslot `+0x7c`, one body `006673b0`),
`S = Σcosts[0..6]`:
- `p == 0`: `factor × S` (UCF for units, TCF for techs). The militia family
  is priced from type 0x32, still with UCF; range tests read the type's own
  index (`TypeData+0x4`).
- `p == 1`: `((RP × (UCF × S)) / 256 × research_premium_cost(t)) / 256`, in
  that order; no militia substitution.

`kill(t, o)` (`get_kill_value`: unit `0061d3d0`, building `00639790`, other
`00663a00`) is `value(t,0) + (sc0+sc1)·n`, times `BUILD_SUPPORT_FACTOR`
(constants `+0x37c`) on the support term for a building. `sc0`, `sc1` are the
type's `support_cost`s; `n` is owner `o`'s count of `t` **plus its
`num_queued[t]`** (the kill is priced as the owner's next one); `o < 0` gives
`value(t,0)`.

- **Territory**, every recompute:
  `territory (+0x9d8) × 1000 / land_size (WorldData+0x78)` (faults on 0).
- **Units** (`Leader::compute_unit_score (006bc500)`), when bit 23 or 24: both
  to 0; for `t` in `0x32..0x192` with `n = num_units[t−0x32] + num_queued[t] > 0`,

      u = (value(t,0)·n + ((n−1)·(sc0+sc1)·n) / 2) / 5

  to `score_units`, and to `score_units_2` too when `attack (+0x1e8) != 0`.
  No BSF.
- **Buildings, wonders** (`Leader::compute_build_score (006bc3f0)`), every
  recompute: both to 0; for `t` in `0x19e..0x21f` with
  `n = num_buildings[t−0x19e] + num_queued[t] > 0` (queued = inactive sites),

      b = value(t,0)·n + ((n−1)·((sc0+sc1)·BSF)·n) / 2

  `b / 3` to `score_wonders` when the own index is in `0x20e..0x21f`, else
  `b / 5` to `score_buildings`. **A finished building is in `num_buildings`
  only in a city or by a type that needs none** (item 4159's tenth
  residue): `Wall::activate (0063e4b0)` `:56` calls `increment_stats` when
  `build_flags & 0x10` (`e`) or the city `+0x72 >= 0`;
  `Build::add_to_city (00622380)` `:35` counts the rest on joining one,
  `Build::remove_from_city (00622030)` `:116` and `Build::close (00628980)`
  `:97` take back only what was counted. A console-added Senate (`jam`)
  joins no city: golden ch71, ch72 and ch76 scored it 20 over the original
  from block 611 (`Sim::leader_counts_building`).
- **Economy**, every recompute: to 0; for `g in 0..6` with
  `type_avail(g, 1) != 0`, add
  `clamp((bucket[g] − starting[g]) / 20, 0, 100) + min(income[g] / 80, 200)`
  (decrypted `^ 0x8221`, `^ 0x90236`; `starting` is `Game+0x600`; income has
  **no floor**). Then `+ 25 × popcount(rare)` (`+0x6d98`). Side effect:
  `BitMask<44>::count (0047cd40)` writes `rare.flags` (`+0x6da0`) to 1 when
  the count is 0, else 0, and returns 0 at once when it is already 1.
- **Unit upgrades**, when bit 24: to 0; for `t` in `0x32..0x192` add
  `value(t,1) / 5` when (`has_tech(t)` or `researching(t, −1, 0, 1)`, an exact
  match in a queue of my active building), `tech_at_start[t]` (`+0x6c8c`) is
  clear, and `unit_flags (+0x2b4) & 0x80` is clear.
- **Research**, when bit 24: to 0; for `t` in `0x220..0x275` (ages included)
  held or queued (`researching(t, −1, 0, 0)`, exact for techs) and not
  `tech_at_start[t]`, add `(TCF × S) / 5`.
- **Explored, pop**: 0. `compute_explore_score (006bc5e0)`,
  `compute_pop_score (006bc190)` and `compute_combat_score (006bc250)` are
  dead (no call, no pointer).

**`score_combat`**: each event moves it by `v = kill(t, o) / 5`, `o` the
victim's owner. Its only stores: `Object::do_damage (0064a480)`,
`Object::take_damage (00652020)`, `SpellType::cast_sabotage (006720e0)`,
`SpellType::cast_counterintel (00673740)`, the Armageddon zero.
- **Unit killed** (`take_damage`). A building victim takes `+0x81c += 1` and
  leaves. Else it must be a captain (vslot `+0xe8`) on its last figure
  (`curr_uber_size(0) == 1`), not a decoy (`unit_masks & 1`): victim owner
  `+0x810 += 1`. Then **only if the killer id `param_7 >= 0`**: `+0xa58`,
  `+0xa5a`, `+0x80c` move; a transport (`unit_flags & 0x10`) is priced as
  its first passenger, `(inside_down_who, inside_down)`; a negative id
  (empty) or a false vslot `+0x18` scores nothing;
  `sc[K] = is_ally(K, o) ? max(sc[K] − v, 0) : sc[K] + v`. No killer-kind or
  splash test. It runs before the victim's `die`: `n` counts the victim.
- **Building razed** (`do_damage`): type captured before `take_damage`; when
  that returns non-zero and the target is a building, `+0x818 += 1` and the
  same ally rule, credited to the attacker's owner. `die` has already run
  `Build::close (00628980)` → `Wall::decrement_stats (00642da0)`: `n`
  **excludes** the razed building (or site).
- **Sabotage**, unit arm (captain, last figure, not decoy) or building arm
  (`take_damage` non-zero, `param_7 = −1`, so no double count):
  `sc[caster] += v`, no ally test, no floor.
- **Counterintelligence**, on a target climbed to its captain whose owner is
  neither the caster nor allied both ways, single figure, not decoy:
  `sc[caster] += v`.

**Readers.** `Army::find_target (006f69b0)` takes an arm when
`((score[c] << 2) / 3) < score[army owner]` (shift wraps). `process_victory`
with `victory == 5` defeats the live leader with the strictly lowest score; a
tie at the minimum defeats nobody. `Leader::diplomacy` counts live leaders
scoring above me and finds the top scorer (`Sim::score_rank`, item
4496; read by the computer's own alliance proposal, §7.6).

## 18.3 In the crate

**Held since item 4187** (`crate::leaders::score`): `Score`, one a slot,
with the units part's dirty bit (`dirty_units`, raised by `add_unit` and
`close_count`, the crate's `Unit::init` and `Unit::close`); the tech bit is
`PlayerTech::score_dirty`, raised at the entry of every `TechTree::gain`
(the nation's starting epochs inside `Leader::init` included).
`Sim::compute_score` runs in `strategy_all` after `plan_strategy` and before
`diplomacy`, humans included. The parts read `Muster::by_type` and
`queued_by_type` (each taken as a `ushort`), one pass over the buildings for
`num_buildings` and the sites, `Ledger::bucket`, `Ledger::income`,
`Sim::starting_good`, `Holdings::available`, `Ledger::rare`, `tech_at_start`
and the unit's `research_premium_cost`; the factors are each type's own
(`UNIT_`, `BUILD_` and `TECH_COST_FACTOR`, item-4152's reading §0.5).
`score_combat`'s four sites: `take_damage_typed`'s countable death (beside
`note_unit_death`, before `close_count`), `do_damage`'s raze (the type read
before the take, the owner's count after it), `cast_sniper_unit`,
`cast_sabotage_building` and `cast_counterintel`; the unit arm prices
`Sim::score_victim`. SEAMs: ~~the Armageddon arm~~ (built by item 5249,
`docs/RECGAME.md` §128) and the `Game+0x820 & 0x40` latch (not carried), and a gaia owner's `is_ally` (not allied). The
readers (`diplomacy`, `find_target`) stay on their seams: wiring them is an
AI change, not this leaf's. The reading's map, which the port followed:

- **Step site**: `Sim::strategy_all` (`crates/sim/src/ai/ai_drive.rs`,
  comment `:87`). **Trap**: the human arm `continue`s at `:82`–`:85`, ahead
  of the site; the score must run before it.
- **Inputs**: `Muster::by_type`/`queued_by_type` (`units/unit.rs:838`,
  `:840`); `Holdings::territory`/`land_size` (`economy.rs:554`–`555`);
  `Ledger::bucket`/`income`, `Holdings::starting`/`rare`
  (`economy.rs:679`–`699`). Building `num_queued` as `num_sites_of` is the
  crate's own claim.
- **Dirty-bit hooks**: `add_unit` (`units/store.rs:48`), `close_count`
  and `hold_dead_slot` (every close), `tech/gain.rs:189`.
- **Kill value**: `economy::cost::kill_value_by` (`economy/cost.rs:1258`)
  ports the building form, swept in
  `crates/sim/tests/sweep/build_type_data_get_kill_value.rs`, uncalled;
  `factor = 1` with the unit arrays gives the unit form.
- **Combat**: unit arm in `take_damage_typed` (`delivery.rs:537`–`543`, by
  `unit_plunder`); building arm in `do_damage`'s `killed` arm
  (`delivery.rs:215`), which has the attacker, not `damage_building` (`:957`,
  only an optional `by`). The predicate is wider than plunder's: any
  attacker, splash included, an ally subtracts. Sabotage SEAMs
  `delivery.rs:804`, `:882`; counterintelligence `Sim::cast_counterintel`
  (`spells/cast.rs:1031`), SEAM `:1028`.
- **Readers seamed**: `leaders/diplomacy.rs:155`, `:385`;
  `ai/army/target_score.rs:457`.
- **Trap, `is_ally` past the table.** `LeaderData::is_ally (006edb50)`
  indexes `diplos int[8]`; gaia units are owner 8 (and 9; `gaia.rs:93`). A
  gaia victim with a killer object calls `is_ally(K, 8)`, reading
  `diplos[8]` = `treaties[0]` (`+0x94`) and `leaders[8].diplos[K]`. The
  crate's `Sim::is_ally` (`leaders/relations.rs:99`) assumes no such caller;
  do not answer "not allied" from its guard (18.6).
- **Checksum**: slots `checksum/leaders.rs:41`–`52`; of the twelve, only
  `score` is `(unheld)` in `LEADERS_HELD_OUT`, count 2 (2026-11-14; the
  rest left at items 4187 and 4159). Each port removes
  its entry; explored and pop need only the hold.

## 18.4 Reached by a plain game

A skirmish against the computer reaches `compute_score` for every live slot,
every part, both combat arms, and the `victory == 5`, `find_target` and
`diplomacy` readers. Bit 6 comes from the game-over latch and from pause;
`read_package` needs a recorded-game playback, `MPDropWin` multiplayer. The
Armageddon arm and `defeat_all` need the Armageddon count reached. The spells
need a spy or commando cast; whether the computer casts them is open.

## 18.5 How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/score-*.md`). Every integer formula, both
`get_kill_value`s and `get_score_value` were checked against the listing
instruction by instruction; none was wrong. Confidence high.

**Diff-backed since item 4187.** All twelve agree on run 1562's frame 91
(leader 0: 219 = territory 87 + units 38 + buildings 78 + economy 16;
leader 1: 197 = 85 + 38 + 62 + 12; `score_units_2` 22 on both). On the 107
packets, 226 walked leaders (`docs/CHECKSUM.md` §23):

| leaf | packets | rule | verdict |
|---|---|---|---|
| `score_territory` | agree 226, non-zero 226 | 129 §5 | **released** (run1161, frame 4, leader 0: 123) |
| `score_buildings` | agree 226, non-zero 226 | 129 §5 | **released** (run1161 leader 0: 68) |
| `score_economy` | agree 226, non-zero 226 | 129 §5 | **released** (run1161 leader 0: 6) |
| `score_unit_upgrades` | agree 226, non-zero 20 | 129 §5 | **released** (run938b, frame 630, leader 1: 208) |
| `score_research` | agree 226, non-zero 113 | 129 §5 | **released** (run1161 leader 1: 56) |
| `score_wonders` | agree 226, non-zero 65 | 129 §5 | **released** (run1487, frame 1980, leader 2: 666) |
| `score_explored` | agree 226, zero everywhere | 131 §1, frozen | **released** (item 4159's scan: four stores, each 0) |
| `score_pop` | agree 226, zero everywhere | 131 §1, frozen | **released** (item 4159's scan: four stores, each 0) |
| `score_units` | agree 226, non-zero 217 | 129 §5 | **released** (run912e, frame 12753, leader 1: 672) |
| `score_units_2` | agree 226, non-zero 217 | 129 §5 | **released** (run912e leader 1: 549) |
| `score_combat` | agree 226, non-zero 52 | 129 §5 | **released** (run1496, frame 1539, leader 1: 84) |
| `score` | agree 226, non-zero 226 | 131 §1 | **released** (4159r15a; run1161, frame 4, leader 0: 280) |

**Item 4159's residue (4187a)** fixed three faults: `init_unit` counted
a `POP` 0 Transport Freighter, an empty transport sunk was priced, and
`Unit::close`'s units bit was raised on kills alone (now in
`hold_dead_slot`). Value diffs: its journal.

`score` is printed; its sum takes `score_combat` and `score_units`, an
accumulator and a part gated on a dirty bit, neither printed, so the
crate's step cannot be run on the original's printed inputs and the leaf
cannot transfer. **It left by entry 131 §1's first way** (item 4159's
sixteenth residue, 4159r15a): a probe at all fifteen leader-record
comparison sites over the whole `diff::` suite (2,062 tests) held it on
no row (`SEEN` 591,754 non-zero agreeing), after residues 10 to 15 removed
the parents of its 7,604 rows (§18.6). On the line it agrees on frame 91
(219, 197), on all 226 walked packet leaders, and on the record's ten
frames and the fifteen minted packets, where the leaders line's first
parting moved from `+0x10` to `+0x1cc` with its ranges parted unmoved
(`docs/CHECKSUM.md` §24.4, §25.4).

Confirmed / corrected / open: shared 12/2/1; `score` 6/2/0; explored 3/0/0;
territory 4/0/1; units pair 9/0/1; buildings pair 6/0/0; economy 6/0/2; pop
2/0/0; upgrades 4/0/1; research 2/0/1; combat 10/1/1.

Corrections that changed a rule: `defeat_all` follows Armageddon only (no
end-of-game sweep); `find_target`'s clause is `4·score[c]/3 < score[mine]`,
not the reverse; the razed building is out of `n` when priced (settled). The
crate has `kill_value_by` and `cast_counterintel`. New: the gaia `is_ally`
read and the `rare.flags` write. No kept dump was consulted;
`LeaderData::log_data (006e5110)` prints `score` for a later value diff.

**The frozen scan** (item 4159, `rondata::stores`; entry 131 §1) settles
4187c: every store to either leaf writes 0. `score_explored`:
`compute_explore_score (006bc5e0)`, `reset_score`, `compute_score` twice;
`score_pop`: `compute_pop_score (006bc190)`, `reset_score`, `compute_score`
twice. The scan's census, and `last_spoke`'s (§7.2), is the item's journal.

## 18.6 Not established

- **Gaia ally read**: whether `treaties[0]` and `leaders[8].diplos[K]` are
  ever both 2. If not, every gaia kill with a killer object adds
  `kill(t, 8)/5` on slot 8's counts. A `LEADERDATA` dump across a hunt, or a
  frame-snapshot read of the two words, settles it.
- **`rare.flags`**: whether the leaders checksum walks `BitMask::flags`
  (`+0x6da0`); read `checksum/leaders.rs`'s ranges.
- **Economy**: whether the crate's `income` (documented as the interface's
  net rate; `rate` is sixteenths) is the original's word and moment;
  `type_avail` for goods (`has_preq`, `type_eligible` unread).
- **Territory**: whether the crate's `territory` is current at
  `strategy_all`.
- **Units**: whether every crate close raises the units bit (the kills
  through `hold_dead_slot`, a decoy's expiry through `close_decoy` since
  item 4159's fifteenth residue; the rest unaudited); the crate's
  `queued_by_type` for units.
- **Upgrades, research**: `has_tech` past its head; `researching`'s vslot
  `+0x4c` "active" test.
- **Combat**: the redirect's head on a boat of several squads (the crate
  takes the first `inside_unit`); whether the computer casts sabotage or
  counterintelligence.
- **Rest**: ~~`get_team_score` past its head~~ (`Sim::team_score`, item
  5484, `docs/RECGAME.md` §209); the three non-latch bit-6
  setters' contexts; `LeaderData::walk_data (006d6750)` on load (off the
  frame path).
- ~~**`score` in the record diff**~~ (closed: on the line since 4159r15a, §18.5) (item 4159's tenth residue): it still parts
  where no parent is printed beside it, so ~~the units bit (run1013, run1014:
  the original recounts at 13639, ours a bit later)~~ (a decoy's expiry,
  below) and ch77's 25 after
  the Porcelain Tower are open; the journal's parked rows name them.
- **The count gate's `is(0x134)` arm** (item 4159's eleventh residue):
  `Unit::set_type`'s two count blocks now answer it no, as the birth and
  `Unit::close` do, so a population-0 Barge's upgrade moves no count; no
  capture sets a population-0 type of the Fighter Bomber's line, so the
  arm's yes is unread. `score` still parts in nine tests.
- **The CEO's step** (item 4159's twelfth residue): `Unit::update_ceo_position`'s
  tile-crossing arm is built (`docs/ECONOMY.md`), and the two Russian
  windows' economies agree. Its `go_inside`, `come_out`, `init` and
  `set_type` arms are unbuilt. `score` still parts in seven tests: run1184 (the
  ~~Porcelain Tower's rare pass, unmodelled~~), the Mongol windows (parted
  before their first block), run1013, run1014 and ch77.
- **The Porcelain Tower** (item 4159's thirteenth residue, 4159r12a): the
  rare pass at the top of `calc_gather` and `calc_rare`'s `PORCELAIN_RARE`
  term are built (`docs/ECONOMY.md`, "The Porcelain Tower's pass").
  run1184's who=1 economy agrees from block 4201, `rare`, `rare_owned`,
  `income` and `score` alike, and so does ch77's `score` from 711. The
  record probe's `HELD` count falls from 1,715 rows in seven tests to
  **492 rows in five**: run1013 (100), run1014 (26), run1218 and run1224
  (60 each), and the coverage walk over them (246). `score` stays held.
- **The Mongol windows' economy** (item 4159's fourteenth residue,
  4159r12b): the parting before block 8438 was not an event but a price.
  `get_cost`'s Mongol Stable arm (`MONGOL_STABLE_COST`, 10 off the scaled
  base) was unbuilt, so every Mongol Light Horse cost 6 food and 4 timber
  more (`docs/COSTS.md`, "A Mongol Stable unit costs a tenth less"). With it
  who=1's `bucket` agrees on every block of run1198b, run1218, run1222 and
  run1224, and the Mongol windows' `score` rows are gone.
- **A decoy's expiry** (item 4159's fifteenth residue, 4159r12c): the
  units leaving run1013 and run1014 on 13631 (21 of group 65, 19 of group
  64) are decoys (`unit_masks & 1`) at `mana_burn` 2500. `Unit::process`
  closes an aged decoy through vslot `+0x150`, `Unit::close`, whose
  `:79` raises bit 23 ahead of every count gate, so no `num_units` row
  moves but the next recompute (13639) recounts the units part.
  `Sim::close_decoy` now raises it. `score` agrees on 13640 (run1013 4275,
  run1014 3825, ours 4218 and 3803 before), and the record probe at the
  harness's widening loops counts no `score` row in the three tests that
  held the last 252.

## 19. The last building and unit finished

### Leaves

- `last_building_finished`: +0x6070, `int[129]`, indexed by building
  `TypeIndex − 0x19e` (`BASE_BUILDTYPES`).
- `last_unit_finished`: +0x6274, `int[352]`, indexed by unit
  `TypeIndex − 0x32` (`BASE_UNITTYPES`).

The executable folds each index bias into the displacement, so its stores
address +0x59f8 and +0x61ac (absolute `0xe3fd88` and `0xe4053c`, slot
stride 0x1bbb dwords). A search for the leaf offsets alone misses every
writer.

### The rule

**Shared by both leaves.**

- **Init**: `Leader::init (006e3930)` fills both arrays with −1 (0x81 and
  0x160 cells) for a seated leader. An unseated slot takes the bulk memset,
  so both are 0 there, and `LeaderData::walk_data (006d6750)` never walks
  them.
- **Step**: an overwrite with an object number `o`, never an increment.
- **Reset**: `Leader::init`, and the trigger reader's read-and-clear (below).
  Nothing else clears a cell: no death, capture or delete path.
- **Writer nets are complete**: the two stores below, `Leader::init`, the
  trigger reader, and the save/load restore. Every other hit in the range is
  another class or `num_queued` (+0x5a22, which ends at +0x606e).
- **Reader**: `ScenarioFuncSet::get_last_type_built (009e9910)` alone, plus
  the checksum and save/load. No sim decision reads either leaf. The reader
  takes a 1-based player and rejects `p − 1 > 7` as an unsigned test (so it
  rejects player 0 too). It also rejects an unseated leader. It picks the
  leaf by type: buildings are 0x19e..0x21e, units are `TypeData::is_unit_type
  (004707e0)`, `0x31 < t < 0x19e`. It returns the cell and sets it to −1.
  The unit arm takes in the 12 gaia types 0x192..0x19d, which index cells
  352..363, past the array into +0x67f4..+0x6823 (`ages_queued` onward). No
  writer reaches those indices, so the overrun lives in the trigger layer
  only. `get_last_unit_built (009e9a70)` reads a `ScenarioData` scalar, not
  this leaf.

**`last_building_finished`.**

- **Writer**: `Build::activate (00623e20)` with arguments
  `(captured, _, counted)`. If `captured == 0 && counted != 0`, it sets
  `last_building_finished[who][ty − 0x19e] = o`. `o` is the building's
  `SubObjectData::o`, a sign-extended `short` at +0xa. The same `o` also goes
  to `ScenarioData::last_build_built_o[who]`, which is not this leaf.
- **The type is read after the Chinese Large City branch.** The branch needs
  `flags & 0x20`, tribe bonus 0xe, `captured == 0`, `chinese_large_cities`,
  and a type other than 0x213. The bonus is asked with `city_num` one up, so
  the city that is finishing opens `has_tribe_bonus`' own city gate and a
  Nomad start's first city takes the branch (item 5533). When it fires it calls `set_type(0x19f)`,
  and the store re-reads the type afterwards, so such a city records at
  index 1.
- **Dispatch**: vtable slot +0x1a8 is `Build::activate` only in
  `Build::vftable (00b42174)`. `Wall`, `BuildOut` and `BuildData` carry
  `Wall::activate (0063e4b0)`, so walls (a separate object kind) never write.
- **Callers that write** all pass `(0, 1, 1)`:
  - `Wall::do_construct (006434d0)`, on completion: accumulated work +0x48
    ≥ `BuildData::construct_time` (vtable slot +0x18c), as an **unsigned**
    compare;
  - `Console::hurry_action (007c3810)`;
  - `ScenarioFuncSet::create_building (009f4d30)`.
- **Callers that do not write**:
  - (0,0,0): `Setup::build_cities (005ab910)`, `ConquestGame::build_cities`,
    `ScenarioEditor::add_build` and `::activate_selected`,
    `ScenarioRead::load_city_chunk` and `::load_build_chunk`.
  - (0,1,0): `Build::check_capture (006276a0)`, `SpellType::cast_bribe
    (00672d00)`, `Leader::defeat_by`, `City::find_buildings`,
    `ConsoleWin::run_cmd`, `UnitBalance::next`.
  - (0, `param_2`, 0): `Leader::produce_building (006e1400)`.
  - (1,1,0): `Cities::capture_city (00733380)`,
    `ScenarioFuncSet::switch_teams`.

**`last_unit_finished`.**

- **Writer**: `Build::train (0062f9b0)`, given a trainer and a type `t`,
  calls `Objects::init_unit (0065e0c0)`. If the return is ≥ 0 (signed), it
  sets `last_unit_finished[trainer.who][t − 0x32] = o`, where `o` is that
  return. The same value also goes to `ScenarioData::last_unit_built_o[who]`
  (`0xcc1930`). The index is `train`'s argument `t`, not a type read back
  from the unit. Nothing inside `train` exempts a kind: every successful
  train writes.
- **A squad** records the **captain's `o`**: `init_unit` makes `UBER_SIZE`
  (+0x308) figures and returns the last figure's `get_captain()`. If
  `find_free` fails part-way, `init_unit` returns a negative code, and
  nothing is written although the earlier figures exist.
- **Callers**: 27 direct calls and no vtable entry. `Build::activate` makes
  15, `Build::process (0061edf0)` 5, `Build::finished (00628490)` 2, and
  one each come from `Leader::gain_tech (006dcb60)`, `City::assimilate
  (00738e90)`, `Setup::place_unit (005abca0)`, `ConsoleWin::run_cmd` and
  `UnitBalance::next`.
- **`Setup::place_unit` trains only as a fallback.** Each placement try that
  finds a free tile calls `init_unit` directly, which does not write.
  `Build::train` runs only after the try budget is spent (60 with a starting
  town, 500 for a nomad), and only when `param_2 ≥ 0`. In that case
  `param_2` also moves the search centre onto the building. When the budget
  is spent with `param_2 < 0`, it calls `init_unit` directly instead. So a
  normal start unit is never recorded. Neither are gaia units or units a
  trigger makes.

### In the crate

**Held since item 4187** (`crate::leaders::finished`): `Finished`, one a
slot, −1 at a seated leader's init; `Sim::note_last_building` from the
head's `record_last_built` and `Sim::note_last_unit` from `build_train`
right after `init_unit`. Both leaves are emitted on the leaders line and
released by entry 129 §5 (below). The rest of this subsection is the
reading's map, which the port followed.

- **Building hook**: `activate_head_steps`
  (`crates/sim/src/cities/activate.rs`) tests the predicate at `:74` and
  calls the empty `SimHead::record_last_built` (`:139`; `:349` is the test
  view). It is reached from `Sim::activate`
  (`crates/sim/src/cities/city.rs`, head at `:2454`). The head already
  orders the Chinese branch before the type read (`activate.rs:65–76`).
  - **Index**: `buildings[b].ty`, read after the head's `set_type`
    (`activate.rs:118–131`). The crate's building record is
    `TypeIndex − 0x19e` (`BASE_BUILDTYPES`, `crates/rondata/src/load.rs`).
  - **Value**: `buildings[b].index`, the crate's `SubObjectData::o` in
    `[2000, 3000)` (its `index` field, `crates/sim/src/cities/building.rs`), **not** the
    vector position `b`.
- ~~**Trap, the frame-0 `counted` flag.** `Leader::produce_building` passes
  counted 0. The crate's frame-0 arm calls `self.activate(o, false, true)`
  (`crates/sim/src/ai/ai_place.rs:1035`), which is counted = true.~~ Item
  4187 passes `(false, false)` there, as the original does, and so does the
  harness's dump seat (`rondata::diff::setup`, the buildings `2001..` of a
  start seated from a dump, whose own comment named `activate(0, 1, 0)`).
  Before the seat's flip, 106 of 107 packets parted the leaf: run1496's
  frame 1539, leader 0, cells 3, 4, 21 and 22 ours 2004, 2001, 2005, 2006
  against theirs −1. After both, no packet line but the leaders' moved and
  the frame-91 pair's lines held; two windows run with the seat's flag put
  back (run1275b, run1314b) parted exactly as with it.
- **Unit hook**: `Sim::build_train` (`crates/sim/src/cities/queue.rs`),
  right after `init_unit` (`crates/sim/src/units/store.rs`), with
  `table[who][ty] = units[unit].index as i32`.
  - **Index**: the crate's unit record `ty` already equals
    `TypeIndex − 0x32` (`load.rs:1468`, `:212–216`). `.tree` is a tech-tree
    id, so subtracting 50 from it would be wrong.
  - **Value**: `units[unit].index` is `SubObjectData::o`
    (its `index` field, `crates/sim/src/units/unit.rs`). `init_unit` returns the squad
    head, and its `index` is what the members take as their captain, which
    matches the original.
  - **Callers that inherit the write**: `queue.rs:1612`, `:1675`,
    `cities/activate.rs:391`, `cities/city_views.rs:591`, and
    `cities/nations.rs:432, 524, 583, 655, 686`.
- **SEAM**: `Sim::place_unit` stops at `Err(PlaceRefused::Train)`
  (`Sim::place_unit`, `crates/sim/src/units/starting.rs`). When the fallback is
  built, it must go through `build_train` so the write follows.
- **No failure path**: the crate's `init_unit` returns `usize` and cannot
  fail, so "negative return → no write" has no counterpart until
  object-table exhaustion is modelled.
- **Checksum**: ~~both leaves are `(unheld)` in `LEADERS_HELD_OUT`, count 2
  each (`crates/rondata/src/diff/checksum_lines.rs:1805, 1808`; pile
  `out:finish` in the 4124 journal).~~ both left `LEADERS_HELD_OUT` at item
  4187 (pile `out:finish` in the 4124 journal). Each port removes its entry.

### Reached by a plain game

- **`last_building_finished`**: every construction completed through
  `Wall::do_construct`. These do not record: the start city
  (`Setup::build_cities`, counted 0), frame-0 produced buildings, captures
  and bribes. Off the plain path:
  - `Console::hurry_action` needs `cheat_keys != 0` and semaphore bit 4
    clear (key case 0x45 of `Console::exec_keymap`), or comes from
    `ConsoleWin::run_cmd`;
  - `create_building` is a trigger;
  - `ConquestGame::build_cities` is Conquer the World (and does not write).
- **`last_unit_finished`**: every queued unit (`Build::finished`) and every
  free unit (`Build::activate`, `Build::process`). The Americans' bombers
  (`Leader::gain_tech`) and assimilation's hero (`City::assimilate`) are
  skirmish-reachable too. Start units record only on the placement
  fallback. The console, `UnitBalance` and triggers are off the plain path.
- **The only reader** is a trigger, so in a plain game the leaves matter to
  the checksum and the save alone.

### How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/last-finished-*.md`); no diff backs it
yet.

The verdicts were 30 confirmed, 6 corrected and 0 open (common ground 5/0/0,
buildings 14/3/0, units 11/3/0). A squad's value, which both readings had
left open, was settled as the captain's `o`. The store, predicate, index,
init, dispatch and caller sets are each settled at a listing address.
Confidence is high.

The corrections that changed a rule:
- `Setup::place_unit` records only on its fallback train, not for every
  start unit placed at a building;
- the crate's unit cell is `[ty]`, not `.tree − 50`;
- the stored values are `Building::index` and `Unit::index`, not vector
  positions;
- the crate's frame-0 activate passes counted = true where the original
  passes 0.

The building caller list was corrected to the union of both readings; no
caller in it writes.

~~**Witness, not a pinned diff**: the 4124 journal's checksum columns.~~
**Diff-backed since item 4187, on the checksum line alone** (neither leaf is
printed): both agree on run 1562's frame 91 (every cell −1 on both leaders,
the citizen's unit cell 0 included, as the fallback-only rule predicts) and
on **every one of the 107 packets our walks hold, 226 walked leaders**
(`docs/CHECKSUM.md` §23), and both leave `LEADERS_HELD_OUT` by entry 129 §5.
`last_building_finished` is off its −1 image on 110 leaders, its witness
run958b's frame 375, leader 1, cell 3 holding 2006; `last_unit_finished` on
92, its witness the same packet's leader 1, cell 0 (the Citizen) holding 7
(`PACKET_RELEASED`, `hold_released`: each bent on our side parts). The
object numbers agreeing on 110 leaders settles `Building::index` against
`Objects::find_free`'s allocation on those walks.

### Not established

- ~~**The frame-0 `counted` flag.**~~ Flipped to the original's 0 (item
  4187); nothing it paid moved.
- ~~**Whether the crate's `Building::index` matches the original's building
  `o` allocation.**~~ Settled on the 110 packet leaders that hold a cell
  (item 4187).
- **The no-write-on-failure branch of `Build::train`** cannot be exercised
  until the crate models object-table exhaustion.
- **How a port treats the trigger reader's gaia overrun** into
  +0x67f4..+0x6823 is a design choice for when triggers are built (they are
  cut from v1). Nothing in the original is open.
- ~~**Both leaves stay unpinned.**~~ Released by entry 129 §5 (item 4187).
- **The trigger reader's read-and-clear**, `get_last_type_built`, is not
  carried: triggers are cut from v1, and nothing in a plain game reads
  either leaf.

## 20. `high_buildings`, `territory_high` and `reg_terr`

### 20.1 Leaves

- `territory_high`: +0x9dc, `int`. Territory's high-water mark, in tiles.
- `reg_terr`: +0x145e, `ushort[64]`. Tiles held per land region, indexed by
  the original's region number 0..63 with no bias.
- `high_buildings`: +0x5660, `ushort[129]`. A building type's high-water
  count, indexed by `basic_type(T) − 0x19e` (the root of T's `from` chain).
  The executable folds the bias into the displacement, so every access is
  spelled at +0x5324 (absolute `0xe3f6b4`). The export's
  `high_buildings[x + 0x4f]` hits are `num_units` (+0x5762), not this leaf.

All three are zeroed by both bulk writers (`Leader::init (006e3930)`'s
tribe<0 memset and `Leaders::clear (006ed5d0)`). The tribe<0 arm runs for
every slot at game creation, because `Leaders::init (006ed850)` calls
`Leader::init(i, −1, i)`. `Game::run (00584590)` reaches it before
`Game::init`, which runs setup's territory recompute. `Leaders::clear`
covers all ten slots and runs from `Game::close (00594b80)` and
`Game::run_oos_recovery (005869e0)`.

### 20.2 The rule

**`reg_terr`.** Every writer is inside the border pass,
`World::compute_reg_territory (006b0bb0)`, called as `(r, reset)`:

1. If `reset`, set region r's cursor (`Region +0x2c`) to 0.
2. **Zero block.** If the cursor is 0, then for every slot 0..7 with
   `leader_flags & 1`, set `reg_terr[s][r] = 0`. The same block zeroes
   `reg_known_rares[s][r]` (+0x4d4) and the slot's live cities' `bordering`
   (+0x65). Slots without the live bit keep their last counts, and the
   checksum walks them.
3. **Early return** when the cursor ≥ the region's size, or when the
   frame's tile budget (`GameDaemon +0x24`) is above 0xff. The test is
   signed, so −1 means unlimited. It runs **after** the zero block, so a
   region the budget denies is re-zeroed every frame until its first tile.
4. **Count.** For each tile the pass assigns, if the winner is ≥ 0, then
   `reg_terr[winner][r] += 1`, wrapping as a u16. Two winners count for
   nobody: −1 (no claim) and −2. A tile is −2 when the winning city's
   `CityData +0x5f` (`race`, a `char`) is not the slot whose city list held
   that city.

**A captured city counts for nobody until it assimilates** (item 4469;
`:425`–`:483`). Step 4's −2 is `race` (`CityData +0x5f`), which a city
taken from a foe keeps as the loser's until `City::assimilate` sets it and
fixes the borders (`docs/CITIES.md` §7.3). Such a city's bonuses (civic,
flat, temple) are `race`'s, and its limit is the slot's
(`territory::city_source_by_race`; `docs/ATTRITION.md`, "Ambiguous
ownership"). *Diff-backed* on run1724's 3889: the Inca capital taken on
3887 holds 29 cells, `who` `fe`, and player 3's `reg_terr[1]` is 48, where
ours read 03 and 77 before this item. A `race` of −1 on a live city is read
as agreeing; no capture reaches one.

`World::compute_all_territory (006b5700)`, setup's wholesale recount,
zeroes all 64 entries for every live slot 0..7. It then sets the budget to
−1 and calls `compute_reg_territory(r, 1)` for every region r with
`Region.size (+0x14) != 0`.

`Leader::init`'s ordinary path also zeroes all 64 entries.

The reader that decides is `BuildTypeData::blocked_location (006375b0)`.
City spacing relaxes by `CITY_SPACING − RELAX_CITY_SPACING` when
`size·9/10 <= reg_terr[who][r]`. The two `territory` folds below also read
it.

**`territory_high`.** It has two writers, both the same fold:

- `World::compute_all_territory (006b5700)`, at setup. Its callers are
  `Setup::build_cities` and `Setup::build_game`, which calls it twice.
- `GameDaemon::check_borders (00732060)`, every frame through
  `GameDaemon::process_all`. It folds only when both hold: some
  `compute_reg_territory` call this frame returned bit 2, and no sized
  region 0..63 still has its cursor below its size.

The predicate is slots 0..7 with `leader_flags & 1`. The step, signed:

```
territory      = Σ reg_terr[r]   over r in 0..63 with Region.size != 0
territory_high = max(territory_high, territory)
```

It is never lowered between the resets. There is no sim reader. The
readers are `AchieveChartPane::set_chart_data (007f2c40)`, a UI float, and
`LeaderData::log_data`.

**`high_buildings`.** The only writer is `Build::activate (00623e20)`,
called as `(p1, p2, p3)`. It runs after the building is counted: the base
`Wall::activate` runs `Wall::increment_stats` first.

- `n = Σ num_buildings[U]`, over T and every record on T's `to` (+0x2e0)
  chain. This is `num_buildings[T] + LeaderData::get_buildings
  (006e0680)(to(T))`, recursive while `to >= 0`.
- **Predicate:** `p1 == 0` and `n > high_buildings[root]`, as a signed
  compare. Then `high_buildings[root] = n as u16`.
- Inside the raise branch:
  - `T == 0x21a` sets `leader_flags |= 0x10000000`;
  - `p3 != 0` pays the nation's free units, subject to the semaphore gates
    `0x821 & 0x10` and `0x822 & 2` and the scenario byte `0xcb195b`.
- The reset is all 0x81 entries, by `Leader::init`'s ordinary-path loop
  (which zeroes `num_buildings` alongside) and both bulk writers.
  `Wall::decrement_stats` leaves the mark alone, so it is never lowered.

The callers and their `(p1, p2, p3)`, from all 16 listing sites:

| caller | p1, p2, p3 |
|---|---|
| `Setup::build_cities` | 0,0,0 |
| `Build::check_capture` | 0,1,0 |
| `Wall::do_construct` | 0,1,1 |
| `SpellType::cast_bribe` | 0,1,0 |
| `Leader::defeat_by` | 0,1,0 |
| `Leader::produce_building (006e1400)` | 0,p2,0 |
| `Cities::capture_city` (two sites) | 1,1,0 |
| `City::find_buildings` | 0,1,0 |
| `Console::hurry_action` | 0,1,1 |
| `ScenarioEditor::add_build`, `activate_selected` | 0,0,0 |
| `ScenarioRead::load_build_chunk` (two sites) | 0,0,0 |
| `ScenarioFuncSet::switch_teams` | 1,1,0 |
| `ScenarioFuncSet::create_building` | 0,1,1 |

`ConquestGame::build_cities (00796140)`, `ScenarioRead::load_city_chunk`,
`UnitBalance::next` and `ConsoleWin::run_cmd` also call it. So p1 = 1 only
for `capture_city` and `switch_teams`, and every other caller can raise the
mark.

The readers are `TypeData::get_cost (00664090)` and
`BuildData::construct_time (0062d5c0)`. Both run the Iroquois quick-Senate
test, `high_buildings[T − 0x19e] == 0`, indexed by T itself.

### 20.3 In the crate

**Held since item 4187.** `TerritoryState::reg_terr` (per player, by this
crate's region index, a `u16` that wraps) is zeroed for every seated slot
while a region's cursor stands at 0 (`Sim::zero_reg_terr`, beside
`zero_region_rares`, which is not gated), counted per tile the pass writes
(`count_reg_terr`), and recounted wholesale at setup's pass and
`settle_borders` (`wholesale_reg_terr`); `Sim::reg_terr` reads it, so the
city-spacing rule now sees the pass's count mid-pass. `territory_high` is
`TerritoryState::territory_high`, folded by `fold_territory_high` in
`update_territory_holdings`, which runs at exactly the two original moments.
`high_buildings` is emitted from `Cities::building_high` by its building
record, and its step is the pure `raise_building_high` (`cities::nations`),
which `claim_building_high` and the transfer harness both call. The
record diff compares all three and `num_buildings`, `high_buildings`' named
input. The reading's map, which the port followed:

- ~~**`territory_high`: not held.**~~ The fold belongs in
  `Sim::update_territory_holdings` (`crates/sim/src/territory/upkeep.rs`).
  That function is called from `start_border_pass`
  (`territory/border_pass.rs:56`, pre-play), `settle_borders` (`:170`) and
  the pass-complete tail of `advance_border_pass` (`:248`), and those are
  the two original sites. One `Sim` is one game, so zeroing at creation is
  the reset. A crate that reuses a `Sim` across games must zero the field at
  game start. The crate's `holdings.territory` counts cells over every land
  region (per its doc comment). The original sums `reg_terr` over sized
  regions 0..63, so the checksum agrees only if the two counts agree.
- **`reg_terr`: not stored.** `Sim::reg_terr` (`cities/place.rs:344`)
  recounts on demand, so it parts from the original mid-pass. The crate
  already reads the spacing rule at `cities/location.rs:305`.
  `zero_region_rares` (`border_pass.rs:125`) notes that the +0x145e write
  "has no field in this crate". A store goes in three places:
  - the cursor-0 arm of `advance_border_pass` (`:184`, arm `:205`);
  - its per-cell loop (`:222`, `who.player()`);
  - the wholesale recount in `wholesale_bordering` (`:136`),
    `settle_borders` (`:166`) and `start_border_pass` (`:48`).

  `Sim::reg_terr` should then read the store. **Trap:** `zero_region_rares`
  zeroes for every `ai` leader without a liveness test. A `reg_terr` zero
  placed there must be gated on `leader_flags & 1`, or a dead slot's row
  parts.
- **`high_buildings`: held**, as `Cities::building_high`
  (`crates/sim/src/cities.rs`). It is written by
  `Sim::claim_building_high` (`cities/nations.rs:219`) from `Sim::activate`
  (`cities/city.rs:2420`, call `:2578`). The guard at `nations.rs:234`,
  `building_high[w][root] >= n || captured`, is the original's predicate,
  with `captured` as p1. Only the checksum emitter is missing. It maps
  `building_high[who][rec]` to the original's `type − 0x19e`, zero-padded
  to 129, and the `"num_buildings"` arm is the model. The crate callers
  checked against the table:
  - `capture_view.rs:236` passes `(true, false)`, `city_views.rs:276`
    passes `(false, false)` and `city.rs:680` passes `(false, false)`. All
    three match.
  - `Wall::do_construct` routes through `cities/construct.rs:49`/`:108` as
    `activate(0, 1, 1)`. Not traced further.
  - **Unported:** `Build::check_capture`'s non-city swap branch.
    `SimCapture` answers `swap_team` with −1, and its `activate_new` is
    empty (`cities/capture.rs:427` ff., `:661`). The (0,1,0) raise there
    never happens. Only the `capture_city` arm is live.
  - **Unported:** a building arm of `cast_bribe`. `spells/bribe.rs` ports
    the unit arm only.
  - **Trap:** `ai/ai_place.rs:1035` passes `activate(o, false, true)` where
    `Leader::produce_building` pushes p3 = 0. The mark is unaffected,
    because p1 = 0 on both sides. But `counted` gates `free_units_for`
    (`nations.rs:238`), so the crate can pay free units on a frame-0
    building where the original pays none. Book it against the units
    score, not this leaf (§19 names the same flag).
- **Checksum.** The rows are `territory_high`, `reg_terr` and
  `high_buildings` in `LEADER_FIELDS` (`crates/sim/src/checksum/leaders.rs`).
  ~~Each leaf is `(unheld)` in `LEADERS_HELD_OUT` with count 2
  (`crates/rondata/src/diff/checksum_lines.rs:1794, 1820, 1840`), and each
  port removes its entry.~~ All three left `LEADERS_HELD_OUT` at item 4187.

### 20.4 Reached by a plain game

All three leaves are reached.

- `reg_terr` and `territory_high` move at setup and on every border pass.
- `high_buildings` moves on starting buildings (`Setup::build_cities`),
  every finished construction (`Wall::do_construct`), frame-0 production,
  `City::find_buildings`, `Leader::defeat_by`, and buildings changing
  hands.
- Not yet checked: whether a plain game reaches `check_capture`'s non-city
  swap or a building bribe.
- Off the plain path: `Console::hurry_action` and `ConsoleWin::run_cmd`
  (console), the `ScenarioFuncSet` calls (triggers), the editor and
  scenario loaders, `UnitBalance::next`, and `ConquestGame::build_cities`
  (Conquer the World).

### 20.5 How established, and how confident

Two readings and an adjudication
(`docs/audit/2026-11-11-item-4152/high-buildings-*.md`).

**Diff-backed since item 4187**, all three released (entry 128 §3):

- `reg_terr` and `territory_high` agree on run 1562's frame 91 (leader 0:
  266 in region 1, 266; leader 1: 261, 261), on all 226 walked leaders of
  the 107 packets, and on every record the record diff reads, moving there
  (9,958 and 792 moves of a key across consecutive records in the first
  whole run's probe). The crate's cell count is the original's tile count.
- `high_buildings` agrees on frame 91 (leader 0 cells 0, 3, 4, 21, 22 =
  1, 3, 1, 1, 1) and on all 226 packet leaders, and parts in the record
  diff once: run1075's window (`coverage_pair`, and `coverage`'s read of
  the same capture), who 1's Library (cell 21) from 2765 to the window's
  end, ours 1 theirs 2 — theirs finishes a second Library on 2765
  (`num_buildings[21]` 1 → 2) and ours, already apart in that window,
  does not. `num_buildings[21]` parts on the same records, under the
  window's pin. **It transfers** (`diff::transfer`): the activations read
  off `num_buildings`' rises and the line counted on the second record
  give the original's printed array on every consecutive pair of the
  corpus: 476,924 pairs, 712 on which it moves, none parting, once the step
  reads a pair whose `cities_captured` rose as a capture (no raise) and
  refuses a pair over a gap that moves `num_buildings`.
- **`Sim::reg_terr` reads the store**, so the spacing rule sees the pass's
  count. Put back to the recount, run1275b's window parts `reg_terr` on
  1973 mid-pass (who 1, region 11, ours 269 theirs 0) and the site list on
  1976; with the store, 89 → 66 first partings there (item 4187's
  journal).

| leaf | confirmed | corrected | open |
|---|---|---|---|
| `territory_high` | 9 | 1 | 0 |
| `reg_terr` | 12 | 2 | 1 |
| `high_buildings` | 12 | 0 | 2 |

The writers, predicates, steps and resets are settled at listing
addresses. Confidence is high on all three leaves.

The corrections that changed a rule:

- **`territory_high` is reset per game.** The claim that nothing resets it
  across games in one process is wrong. The tribe<0 memset (`006e398c`, a
  `_memset` thunk per `rise_z.map`) and `Leaders::clear` (`006ed5e0`) both
  zero `[+0, +0x6929)`. Both readings' nets missed `Leaders::clear`,
  because its size is 0x6929, not the struct size.
- **The −2 arm tests `CityData::race` (+0x5f)**, not an owner byte. The
  crate's `Owner::Ambiguous` doc (`crates/sim/src/world.rs`) has the
  same naming gap.
- **`compute_all_territory` clears live slots only**, with eight 16-byte
  stores (64 ushorts).

No kept-dump value is cited as a witness.

### 20.6 Not established

- **A capture's buildings** arrive with `p1 = 1` and raise no mark; the
  transfer step reads every rise of `num_buildings` as an activation, so a
  capture pair would part it. The pinned partings say whether one does.
- **What `CityData::race` holds after a capture.** It decides when a tile
  counts for nobody (−2). A capture with `reg_terr` diffed, or a
  reading of `race`'s writers, settles it. Whether the crate's recount
  already parts in a capture is booked as `docs/audit/parked-archive.md` 568.
- **`Wall::increment_stats`' predicate**, which decides that
  `num_buildings[T]` already counts the building when `n` is taken. Both
  readings read it from a folded body (`006432e2`); confidence is medium.
- **Plain-game reach of `check_capture`'s non-city swap branch and of a
  building bribe.** Both are unported in the crate. A skirmish capture that
  swaps a non-city building, diffed on `high_buildings`, settles it.
- ~~**Cells versus tiles in `territory`.**~~ The same unit: `territory_high`
  agrees everywhere (item 4187).
- ~~All three leaves stay unpinned.~~ Released (item 4187).
