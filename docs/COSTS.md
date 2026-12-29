# Costs: what a thing is worth, and what stops you paying

`docs/ECONOMY.md` is how a resource arrives. This is where it goes.

Three things decide what one unit costs: a base price written in the data and
multiplied by ten, a **ramp** that raises the price of everything you already
have a lot of, and a **redirect** that charges an entirely different resource
for anything the age has not made available yet. Then a long tail of national,
wonder, government and rare-resource discounts, all of the same shape, and
finally the two questions a caller actually asks — can I pay, and is there
room in the population.

Not in it: production queues and build times, the market, tribute, and the
tech tree's prerequisites. `JOB_TIME` and `Build::queue_up` are the mechanic
that spends this price over time, and they are `docs/PRODUCTION.md`.

**How this was established.** Symbol names, struct layouts and field offsets
come from `game/sbl/rise.pdb`. Behaviour comes from reading the original with
Ghidra, with those symbols applied. Nothing is transcribed; see
`docs/DECISIONS.md` entry 7.

**Confidence.** High for the spine — the cost factors, the ramp in all four of
its shapes, the four ramp ceilings, the unavailable-good redirect, the payment
and refund arithmetic, and the population cap are each read end to end at their
consumers, and two of them are confirmed against the designers' own column
comments in `unitrules.xml`. All of it has now been derived twice, blind, and
adjudicated back to the decompiled functions; see the last section for what that
changed. High for the *shape* of the discount tail, which is one expression
repeated forty times; the individual predicates behind each are enumerated
rather than each separately derived, and *where in the sequence* each one sits
was the second reading's most common correction. The research path — what an
*upgrade* costs, as opposed to a unit — is now read end to end too. What remains
open is listed at the end, and the building and wonder ramps are the largest
piece of it.

**Where the implementation is.** `crates/sim/src/economy/cost.rs`. Every constant below
is re-read from the user's own install by `cargo run -p rondata -- <install>`,
which fails if any has drifted.

---

## "Support" means cost

Before anything else, one word has to be taken away from the reader.

Every unit record in `unitrules.xml` carries a `SUPPORT` field written in the
same grammar as `COST` — `1f support`, `20m/20g support`, `40t/40f support`.
Every instinct an RTS player has says that is upkeep. `docs/ECONOMY.md` reached
the opposite conclusion from the income side, where `Leader::calc_support`
writes six zeros and returns, and stated the finding as an absence: there is no
unit upkeep in Rise of Nations.

The cost side says what the field is *for*, and the designers said it first, in
the column comment two lines above `COST`:

> `SUPPORT` = Ramping cost of unit

`TypeData::get_cost` reads it as the per-unit ramp. In this engine's data
vocabulary **"support" means price, not upkeep**, and the two subsystems
together settle it: the field the income path never touches is the one the cost
path builds its ramp out of.

The word is overloaded twice over, and the second one cost this document a
whole table. `resourcerules.xml` also carries four `*_SUPPORT_GOOD` /
`*_SUPPORT_RATE` columns per resource, sitting immediately after four
`*_COST_GOOD` / `*_COST_RATE` columns that look just like them. The redirect
below reads the **cost** pair. Nothing found reads the support pair — not the
cost path, not the income path in `docs/ECONOMY.md`. (An earlier draft of this
document transcribed the support columns into the redirect table and got every
rate wrong; see §The redirect.)

`docs/ECONOMY.md`'s conclusion is unchanged and gets stronger. Not only is
there no upkeep — the field a reader would take for upkeep is the thing that
makes your eleventh hoplite cost double your first.

## A price is ten times what the file says

`unitrules.xml` gives the Citizen `<COST>2f</COST>`. A citizen costs twenty
food. The designers annotated the column:

> `COST` = Base cost of unit (multiply by 10)

and `Type::sum_rules_cost` does exactly that, choosing the multiplier by what
kind of type it is:

| Type | Id range | Factor | Ships as |
| --- | --- | --- | --- |
| Unit | `0x32`–`0x19d` | `UNIT_COST_FACTOR` | 10 |
| Building | `0x19e`–`0x21e` | `BUILD_COST_FACTOR` | 10 |
| Spell | `0x275`–`0x2ab` | `SPELL_COST_FACTOR` | 10 |
| Anything else, techs included | | `TECH_COST_FACTOR` | 10 |

All four ship as ten, so the distinction is invisible in a stock game and is
recorded because the ranges themselves are useful: they are how the engine
tells a unit from a building from a tech, by numeric identity, in a dozen
places. `Type::load_cost` parses the `<amount><letter>` grammar into a plain
six-integer array with no scaling of its own — `f t g k m o` to slots 0 to 5,
which is `docs/ECONOMY.md`'s resource order and `rondata`'s `Cost` type.

So the four numbers a player sees on a build button are the file's numbers
times ten, and everything below operates in those units.

## The ramp

**The count.** `LeaderData::get_support_count(type)` decides how many of a
thing you are considered to have. It is not simply how many are alive:

```
count = num_queued[type] + num_units[type]
```

plus, for nukes and missiles, the number already *used* — a spent nuke goes on
making the next one more expensive forever. The Americans subtract their free
bombers: an American leader's type of the Bomber's lineage (`is(0x130, 0)`)
counts `AMERICANS_FREE_BOMBER` (1) less per Airbase down the Airbase's line,
floored at 0, on the by-type arm alone (`get_support_count:40`–`:55`; built
by item 4902 as `Sim::american_free_bombers`, which the read named and no
item had built: run1164's three Airbases queued their Bombers at 100, 105
and 110 in theirs and 115, 120 and 125 here). For the Nuclear Missile specifically, `nukes_used` is added **twice** —
once by `get_support_count` and once again by `get_cost` itself, which repeats
the test for that one type. Nothing in the data suggests that is deliberate.

If the type's `PROGRESSION` has bit 0 set **and its `attack` is not zero**, the
count is taken over the whole **production group** instead of the type —
barracks units, stable units, factory units, dock units, or air units, each as
`queued + built`. This is why switching from crossbowmen to musketeers does not
reset the price: they draw on the same barracks count. **The group's count
holds every attacking unit its building makes, whatever its own progression**
(item 3335): `Leader::track_unit_type@006e0dd0` and `Leader::track_queued@006e0f30`
move `stable_units`/`stable_queued` and their siblings on `attack != 0` alone, and
only the read, `get_support_count`, asks the priced type's group bit. So the
Indians' War Elephant (`PROGRESSION 2`, ramped by its own type) still ramps the
next Horse Archer (`3`): run970c's block 9983 prices one at 52/35 with theirs'
`stable_units` 1, where this crate, which kept a by-type unit out of the group,
charged 51/34.

**`queued + built`, and the queued half is load-bearing inside one order.**
`Leader::produce_unit` queues its `num` units **one at a time**, and each is
priced from the count as it stands, so the second unit of a batch pays the
first one's ramp step. run76's `BUILDQUEUE` at dump-frame 6783 is the receipt:
the AI's Barracks holds two Longbowmen at `type 177, cost[0] 31, cost[1] 51`
and `type 177, cost[0] 33, cost[1] 53`. This crate kept the group count as the
**built** half alone ([`sim::Muster::by_group`] had no queued sibling) and
charged 31/51 twice — two timber and two wealth a batch, banked and never
spent back. Two hundred frames later they were the difference between the AI
affording a University and not (`docs/AI.md` §30). Fixed 2026-09-06;
`sim::ai_units::tests::a_batch_s_second_unit_pays_the_first_one_s_group_ramp_step`
pins it, and the goods diff of `docs/CARAVAN.md` §8 is what measures it. (An earlier draft had
only the progression bit. The `attack != 0` half is inert in the shipped data —
no non-attacking type sets the bit — but it is the rule, and the same pair
gates the counters in `LeaderData::track_unit_type`.)

Two more terms belong to the count and not to the arithmetic, and both are
about citizens. A citizen's count adds every militia, minuteman and partisan
the player has made, minus the ones made from *scholars*; a scholar's count
adds those back. So converting citizens to militia does not reset the citizen
ramp — the militia go on making the next citizen more expensive, and a scholar
who picked up a rifle goes on making the next scholar more expensive. (Not in
an earlier draft at all.)

**The shape.** `PROGRESSION` is two bits, and the designers' comment enumerates
all four combinations:

| Value | Bit 1 | Bit 0 | Meaning | Ships on |
| --- | --- | --- | --- | --- |
| 0 | | | linear, by type | 128 units |
| 1 | | group | linear, by group | none |
| 2 | progressive | | triangular, by type | 4 units |
| 3 | progressive | group | triangular, by group | 232 units |

Bit 1 replaces the count with its triangular number:

```
count = (count + 1) * count / 2
```

**The term.** `SUPPORT` is stored as **two ordered `(resource, amount)`
slots**, not as a six-slot array like `COST`. `ObjectType::load_support` walks
the slash-separated pairs in written order, skips any whose amount is zero
without consuming a slot, stops after the second, and leaves the rest naming no
resource at all. Buildings reach the same two slots through their own named
`SUPPORT0`/`SUPPORTVALUE0` and `SUPPORT1`/`SUPPORTVALUE1` columns.

Two consequences follow that a six-slot array would not have. Anything written
past the second pair is silently dropped — no shipped record does. And a field
naming the same resource twice fills both slots with it, so the engine matches
both and that resource ramps twice: the militia line writes `2f/2f support` and
therefore ramps four food per militia and no metal at all, which reads as a typo
for `2f/2m` and behaves exactly as written.

The ramp for the resource being priced is then:

```
term = support_amount * support_factor * count
if ramp_max != 0 and term > ramp_max:  term = ramp_max
if maize:                              term = term * (100 - MAIZE_RAMPING_BONUS) / 100
cost += term
```

`SUPPORT` amounts are *not* multiplied by the cost factor — a citizen's
`1f support` is one food, against a base of twenty. Buildings scale theirs by
`BUILD_SUPPORT_FACTOR`, which ships as one, so nothing scales in practice; the
constant exists only for the building side and is recorded because its absence
on the unit side is the thing that has to be established rather than assumed.

**`ramp_max` is zero for a building, and that is not a detail.**
`TypeData::get_cost@00664090` has **two** ramps, not one, and they are
different code:

| | unit arm | building arm |
| --- | --- | --- |
| listing | `00665196`–`006656b8` | `00665787`–`00665b5a` |
| factor | `UNIT_COST_FACTOR` `+0x354` | `BUILD_COST_FACTOR` `+0x358` |
| support factor | none | `BUILD_SUPPORT_FACTOR` `+0x37c`, at `00665ad1` |
| shape | `PROGRESSION`, triangular or linear | linear, plus per-family steps |
| ceiling | one of the four below, `+0x394`–`+0x3a0` | **none — no `RAMP_MAX` is read** |

So a building's support term climbs for ever. A **Small City** is
`COST 1t/1f` with `SUPPORT food 50 / timber 50`: the first costs 10 and 10,
the second **60 and 60**, the fifth 210 and 210. Applying the military 125%
to it — which is what this crate did until 2026-08-30 — prices the second at
22 and lets an AI found it two hundred frames early
(`rondata::diff`, `run40_s_census_prices_the_ai_s_second_city_at_sixty`;
the AI's own buckets fall by exactly sixty of each when it buys).

The count is the building arm's own, too: `num_buildings[t] + num_queued[t]`
(`+0x5222` and `+0x5a22`; not `num_units`, A1 row 40) read as two `u16` arrays off the leader, with no `PROGRESSION` shaping —
see "What is not established" for the per-family steps above it, which no
capture has yet exercised.

**The ceiling.** `ramp_max` is a percentage of the base price *before any
discount* — `ramp_max_percent * base * cost_factor / 100` — chosen by what
kind of unit it is (and **every one of the four is a unit's**):

| Constant | Ships | Applies to |
| --- | --- | --- |
| `UNIT_SCHOLAR_RAMP_MAX` | 2000% | scholars |
| `UNIT_WORKER_RAMP_MAX` | 500% | citizens, merchants, caravans, merchant fleets |
| `UNIT_OTHER_CIVILIAN_RAMP_MAX` | 200% | generals, spies, supply wagons |
| `UNIT_MILITARY_RAMP_MAX` | 125% | everything that fights |

The test is a nest rather than a table, and the order decides two records.
Scholars go by name; then citizens, `is_merchant`, and anything with
`unit_flags2 & 8` are workers; and only if all of those fail does `obj_masks &
4` — the designers' letter `C`, for Civilian — separate the other civilians
from the fighting units. `UnitType::init_final_flags` sets bit 8 for exactly
two types, the Caravan and the Merchant Fleet, and both also carry the `C` in
their `OBJ_MASK`. The flags test runs first, so both ramp to 500%, not 200%.
(An earlier draft had caravans in the 200% class and merchant fleets nowhere.)
The nest is reached only from the unit arm; nothing in it applies to a
building, and both readings of 2026-08-20 called the four ceilings "doubly
confirmed" without noticing that they had only ever read one of the two arms.

**A military unit's price at most doubles, and it gets there fast.** A hoplite
is `5f/3m` — fifty food and thirty metal — with `1f/1m support` and
`PROGRESSION 3`. The ramp is triangular over the barracks count, so the term
reaches the 125% ceiling of 62 food at eleven barracks units and stops. Your
first hoplite costs 50/30 and your twelfth costs 112/67, and so does your
hundredth. That plateau is the whole design: it taxes the opening, not the
army.

**A citizen's price climbs for a hundred citizens.** `2f` base, `1f support`,
`PROGRESSION 0`: twenty food, plus one per citizen you have, to a ceiling of
500% — a hundred extra food. The twentieth citizen costs thirty-nine food, the
fiftieth sixty-nine, and only a player at a two-hundred population cap ever
sees the ceiling.

**A scholar's price is the one that runs away.** `3g` base, `2g support`, a
2000% ceiling — six hundred wealth of headroom — and a second term nothing
else has:

```
extra = 0
k = 7
while k < count:
    extra += count - k
    k += 7
```

Seven is a university's capacity. So the first university's worth of scholars
ramps linearly at two wealth each, and every university after that adds a
convex term on top of it. The ninth scholar costs 47 wealth against a base of
30; the twenty-second costs 93. Knowledge is the one resource with no commerce
cap (`docs/ECONOMY.md`), and this is the counterweight the designers put on the
other side of it: the rate is unbounded and the price is not.

## The redirect: why an Ancient-age tech costs food

The last thing `get_cost` does, for every caller, is this loop over the six
goods:

```
for g in goods:
    if g is available:            continue
    if player has g's prerequisite:  redirect, rate = OBS_COST_GOOD,    OBS_COST_RATE
    else:                            redirect, rate = UNDISC_COST_GOOD, UNDISC_COST_RATE
    if redirect == the good being priced:
        cost += get_cost(g, include_redirect=1) * rate >> 8
```

and `Type::pay_cost` charges only the goods that *are* available. Together
those two facts say: **a cost written in a resource you cannot yet gather is
charged in a different resource instead**, at a rate the data gives per
resource. The `>> 8` fixes the rate as 8.8 fixed point, the same scale as
`OBS_PROD_RATE` in `docs/ECONOMY.md`; `GoodType::init` loads all four columns
through `String::fraction(text, 0x100)`, which is where the scale comes from.
The fields are `GoodTypeData +0x2b4`/`+0x2c8` and `+0x2b8`/`+0x2cc`.

Shipped, the undiscovered table is:

| Unavailable | Charged as | Rate |
| --- | --- | --- |
| Food | Wealth | 3/2 |
| Timber | Wealth | 3/2 |
| Wealth | Wealth | 3/2 |
| Knowledge | **Food** | 3/2 |
| Metal | **Timber** | 5/4 |
| Oil | **Metal** | 3/2 |

and the obsolete table is Wealth at 1/1 for all six except Timber, which goes
to Oil at 1/2. Every resource's `<OBS>` ships as `disable`, so the obsolete
table never fires in a stock game; the undiscovered one fires constantly.

(An earlier draft of this document had all six undiscovered entries at 1/1,
Oil going to Wealth, and a uniform obsolete table. It had read the
`*_SUPPORT_GOOD`/`*_SUPPORT_RATE` columns, which sit four fields further along
each record and which nothing found reads. Every worked number below moved as a
result, and so did `Redirects::RON` and the `rondata` check that was supposed to
be guarding it — the check was reading the same wrong columns, so it agreed
with the wrong table and proved nothing.)

**Three of the six resources are not available from the start.**
`resourcerules.xml` gives Knowledge and Metal the Classical Age as their
prerequisite and Oil the Industrial Age, so in the Ancient Age three entries of
that table are live. Two of them bite on shipped prices; the third, Oil, has
nothing priced in it that early and matters only because of what it points at.

Knowledge is the visible one. `Mathematics` costs `8k/12g` and its own
prerequisite, Written Word, is Ancient — so a player who researches it before
reaching Classical is charged `(80 × 384) >> 8` = **a hundred and twenty food**
and a hundred and twenty wealth, and the same tech costs eighty knowledge from
the Classical Age on. The rate is not a formality: **researching early costs
half again as much as the file's number**, which is the designers' thumb on the
scale against skipping the age. The `25f` on `Classical Age` itself is not a
special case in the code; it is a tech priced in food like any other.

Metal is the same rule against timber at five quarters, and it is why the shape
of an early army's bill is different from a later one's: a Militia is `8m/8f`,
which is `(80 × 320) >> 8` = a hundred timber and eighty food in the Ancient
Age, and eighty metal and eighty food afterwards.

Oil is the one that chains. It redirects into **metal**, not wealth, and metal
is itself unavailable until the Classical Age — so in the Ancient Age an oil
price is charged in metal at three halves, and that metal price is charged in
timber at five quarters. Thirty oil is forty-five metal is fifty-six timber.
The original gets this by recursion: the redirect calls `get_cost` on the
missing good with `include_redirect` set, so the inner call runs the whole loop
again. (An earlier draft said one pass was exact, on the strength of a table
where nothing pointed at an unavailable good. In the real table Oil points at
Metal, and it does chain. Nothing shipped is priced in oil that early, so it is
a correctness note rather than a stock-game effect — but the implementation
recurses now, and `charges()` is tested on the chain.)

**Who answers "is it available", and when this crate started asking**
(2026-09-02). The test is `LeaderData::type_avail(good, 1)` — the first thing
`TypeData::can_pay_cost@00667570`'s loop over the six goods does, before it
asks `get_cost` anything — and `docs/TECH.md` settles what it comes to for a
good: `has_preq` and a `type_eligible` of 4, so `available` and `discovered`
are one test and the obsolete table is unreachable in a stock game.
`economy::Holdings::available` was **all-true from frame 0** until
2026-09-02, so everything above this line was true of the original and of
nothing this crate ran: the loop found no unavailable good and never
redirected. `Sim::sync_goods_available` writes both arrays now
(`docs/ECONOMY.md`, "Availability, and where a price lands instead"), and
the first thing it bought was the AI's **Coinage** — `14k/6t`, two hundred
and ten food and sixty timber, taken in its library on East Indies frame
**5177** exactly as the original does.

**The unavailable good keeps its own price in `get_cost`'s answer** (item
5534): the function tests nothing of the good it is asked for, and the payers
each ask `type_avail` first. That Coinage is 210 food, 60 timber *and* 140
knowledge. `cost::costs` is the answer whole and `cost::charges` the one with
unavailable goods at zero. Three callers read the first: `make_stuff`'s
knowledge override (`docs/AI.md` §2.6, diff-backed), `research_techs`:320 and
`Unit::do_repair`:233, which asks the *repairer's* goods for the *owner's*
price (both readings). Every other caller in the simulation asks its own leader.

Two notes on the arithmetic. The redirected amount is the source good's own
full price — base, ramp and all its discounts — and it is added *after* the
target good's discounts, so it is not discounted twice. And Wealth's redirect
names Wealth, which would recur forever; it cannot fire, because wealth is
never unavailable. The original has no cycle guard at all, so a modded table
that closed a loop would run the stack out; `crates/sim` refuses to re-enter a
good already on the recursion stack, which is exact for the shipped table and
terminates for any other.

### The starting grant arrives with the good

The same three goods that are unavailable in the Ancient Age are also
**unpaid** there. The opening stockpile is not `STARTING_GOODS` handed out six
times at setup: each good is paid the moment it becomes available, which for
knowledge and metal is the Classical Age and for oil the Industrial one. A
leader in the Ancient Age holds **0 knowledge, 0 metal and 0 oil**.

Two functions share the rule.

**`Leader::init@006e3930`, its last loop.** Over the six goods: zero the
bucket, then `if type_avail(g, 1) != 0: bucket_add(g, game->starting[g])`.
`type_avail` for a good is `has_preq` alone (`docs/TECH.md`), so what gets paid
at setup is exactly what the starting age has already unlocked — food, timber
and wealth from a standard Ancient start, and also any good a nation power
waives the prerequisite for, since those waivers are inside `has_preq`: the
Germans' metal (`GERMAN_METAL_EARLY`) and the Greeks' knowledge
(`GREEK_KNOWLEDGE_EARLY`) are paid here rather than at their age.

Two nation terms ride in the same loop. The **Persians** scale the food grant
by `(PERSIANS_BONUS_FOOD + 100) / 100`; the file writes `50%` and the engine
reads the face value, so it is one and a half. The **Greeks**, under
`GREEK_DELAY_KNOWLEDGE`, have the knowledge grant they were just paid written
straight back to zero — **only when the leader's `ages` (`+0xdc`, key `0x62766`)
is 0**. A Greek leader started at Classical or later keeps it (item 3566,
`docs/AI.md` §310, run1196b's block 2).

**`Leader::gain_tech@006dcb60`, its goods loop.** On every gain, over the six
goods, pay `bucket_add(g, game->starting[g])` for one that passes a **two-part
gate**:

- the leader did **not** hold `has_preq(g)` before this call. The six flags are
  read into a stack array at line 297, *ahead* of `BitMask::set` putting the
  bit in — so a re-gain of a tech already owned pays nothing, and so does the
  age of a good a nation power already waived the prerequisite for; and
- `goodtypes[g] + 0x30` **is the tech just gained**. `+0x30` is
  `TypeData::preq[0]`, the good's **first** prerequisite, read raw off the type
  record rather than through `TypeData::get_preq`'s lobby and nation
  substitutions.

At the foot of the loop sits the Greeks' compensation: on `BASE_AGETYPES` —
`0x220`, the Classical Age — a Greek leader with `GREEK_DELAY_KNOWLEDGE` is
paid the knowledge grant that `Leader::init` took off them.

**The predicate is `has_preq`, not the bucket.** An earlier draft of this
document, and `docs/audit/2026-09-05-economy-vs-code.md` R19 quoting it, said
the gate was "whose bucket is zero". The stack array the loop tests is
`local_4c[g] = has_preq(g) != 0`, filled at line 297 and addressed as
`auStackY_64c + 0x600 + 4g` — the same slot, 0x64c − 0x4c = 0x600. Nothing
reads the bucket. The two readings agree on every case a stock game reaches,
because a good's bucket is zero exactly while its prerequisite is missing; they
part on a modded good whose `<OBS>` fires, and on any path that would credit an
unavailable good.

**The amount, `game->starting[g]`.** Both callers scale it the same three
ways: `(starting_resources2 + 1) x base` for team 0 under `GAME_RULES == 8`,
`base x ctw_nomad_starting_res_x` for a Conquer-the-World nomad, and `base`
otherwise; and both then *assign* 99,999 — the masked `0x104be` — when the
lobby is `STARTING_RESOURCES == 8`. The array itself is
`Game::init_starting_resources@0058a500`, written out in `docs/ORDERS.md`
§9.4: the lobby's `starting_resources` row gives a `lo`/`hi` pair, `lo == 0`
halves `STARTING_GOODS`, and a row with a spread draws `rand % (span x base)`
per good from the sync stream.

**Row 1 pays the constant unscaled**, and row 1 is what every capture on disk
plays — `STARTING_RESOURCES 1` in every one of the 350 `GAMEINFO` blocks
across the kept dumps (`$RON_GAMELOG_DIR`). That is not read out of the `lo`/`hi` table, which nobody has
found; it is measured, by forty frames of run40's food, timber and wealth
agreeing exactly with a crate that opens at `[200, 200, 100]`. Half of that, or
a draw, would put every later frame out by a hundred.

**The loop that follows it, and is not implemented.** Straight after the
grant, `Leader::gain_tech` walks the six goods again for one whose
`goodtypes[g] + 0x4c` — `TypeData::obs`, the tech that *obsoletes* it — is the
tech just gained, and, **skipping wealth and knowledge by index**, sells it
down: `while bucket[g] > 100: action_sell(g, 0)`. It is the liquidation half
of §The redirect's obsolete table and it is dead for the same reason — every
resource's `<OBS>` ships as `disable` — so it is recorded rather than built.
The hard-coded `g != 2 && g != 3` is the interesting part: wealth cannot be
sold for wealth, and knowledge is not tradeable at all.

**What this crate does.** `Sim::lay_starting_goods` is the `Leader::init` half
and runs from `Sim::start_techs`, which is where the nation and the lobby are
known; it *assigns*, so the harness re-laying the opening tech set re-lays the
opening bucket with it. `Sim::pay_arriving_goods` is the `gain_tech` half and
runs on every `Sim::gain_tech`, over the events the cascade returned, against
a `has_preq` snapshot taken before the tree moved. Both take the amount from
`Sim::starting_good`, which models the `GAME_RULES == 8` and unlimited arms and
takes row 1's unscaled constant for everything else. The Conquer-the-World arm
is cut from v1.

## The discounts

Around the ramp sits a tail of about forty adjustments, and with three
exceptions every one of them is the same expression:

```
cost = cost * (100 - X) / 100
```

Most of them land between the scaled base and the ramp. Six land **after** it,
in this order: `MILITARY_UNIT_DISCOUNT`, Monarchy on stable units, Socialism on
siege, air and dock units, Salmon on ships, then the common tail of Coal /
Sugar / Gold / Iron by resource and Gypsum on everything, and after the
captured-building doubling the Supercollider surcharge and the Indian elephant
discount. (An earlier draft said the whole tail sat before the ramp. Where a
discount sits decides whether the ramp's ceiling — a percentage of the
*undiscounted* base — is measured against a number that discount has already
touched, so it is not bookkeeping. `Modifiers` in `crates/sim` has carried two
slots for this all along; the late one now names them.)

They are worth enumerating by *what* rather than one at a time, because the
shape carries no information and the predicates do:

- **Nations.** The Mongols on stables, the French on siege and specials, the
  Japanese on barracks and ships (and on Farms, built, item 3331; see "The Japanese pay half for a Farm"), the Germans on submarines and mines, the
  Americans on aircraft and upgrades, the British on anti-air, the Nubians on
  merchants, the Russians on spies, the Romans on legions and forts, the Turks
  on citizens, the Koreans on towers, the Iroquois on senates, the Indians on
  elephants (and on their buildings' ramp, built, item 3335; see "An Indian building does not ramp"), the Greeks on ages, epochs and the Library line (built, item 3326; see "The Greeks pay less for learning"), the Dutch on ship **upgrades** (military-role upgrade prices only; the file's "10% cheaper ships" is not a production discount, A1 row 51), the Bantu on cities, the Egyptians on wonders
  and on scholars — where the Egyptian bonus does not discount at all but
  *swaps the resource index*, charging food where the file wrote wealth
  (**inert as shipped**: `EGYPTIAN_SCHOLARS_FOOD` is 0, A1 row 72).
  (The French siege arm is built as of item 1460; see "A French siege unit
  costs less". The German submarine arm is built as of item 2974: it tests
  `is(0x14e, 0)`, the Fire Raft **by lineage**, so the whole Fire Raft line
  to the Submarine takes `GERMAN_SUBMARINE_COST`, 25%; `docs/AI.md` §242.)
- **Rare resources.** Horses, Rubber, Sulphur, Aluminium, Uranium, Wool,
  Marble, Bison and Incense each cheapen one category (Horses and Rubber
  are built as of item 613, `docs/AI.md` §62: **both** take their 15% off
  a Stable **or** an Auto Plant unit, whatever the constants' names say);
  **Silver takes `SILVER_AGE_COST`, 15%, off every age** — its own
  truncation after Versailles and before the library-line tail
  (`get_cost`, `00666b13`, `rare`/`rare_conquest` bit 12), built and
  diff-backed by item 1346 (`docs/AI.md` §99.16); Sugar, Coal, Gold and
  Iron each cheapen one *resource* across every category; Gypsum cheapens
  everything (built and diff-backed by item 3343; see "The rares' tail");
  **Versailles** (`get_cost` `0x666a2b`..`0x666aee`, after the British
  taxation term and before Silver): a `has_wonder(0x218)` leader's age,
  epoch or final takes `VERSAILLES_KNOWLEDGE_COSTS`, 50 %, off every good
  but knowledge, its own truncation; a University upgrade (`0x267..0x26b`)
  or any other tech takes it only when `VERSAILLES_AFFECTS_UNIVERSITY_UPGRADES`
  or `VERSAILLES_AFFECTS_MISC_UPGRADES` is set, and both ship 0. Built and
  diff-backed by item 4854 (run1799's who=2 Nation State, 450 → 225 food
  with 500 knowledge whole, `docs/RECGAME.md` §13.3); the flags' arms are
  a reading of the listing, no capture having set one.
  Marble takes `MARBLE_WONDER_COST`, 10 %, off every wonder (built and
  diff-backed by item 4849; see "The Pyramids take a third off a city").
- **Wonders.** The Terra Cotta Army on barracks and stables, Angkor Wat on
  ships, the Pyramids on cities, the Colosseum on forts, the Space Program on
  aircraft, the Statue of Liberty on missiles and bombers. The Supercollider is
  the only one that runs the other way: an *enemy* holding it makes your
  missiles cost more. Two of these are not what they look like. Terra Cotta's
  clause has no `has_wonder` test on it at all — it applies
  `TERRA_COTTA_COST` to every barracks, stable and auto-plant unit whether or
  not anyone built the wonder, which is invisible only because the constant
  ships as `0% reduction`. And nested inside that same clause is a second
  application of `ANGKOR_SHIPS`, gated on holding Angkor Wat but applied to
  those **land** units, on top of the correct one that the sea domain gets a
  few lines later. `ANGKOR_SHIPS` ships as 25%, so this one is live: an Angkor
  Wat owner buys barracks, stable and auto-plant units a quarter off, which no
  description of the wonder mentions. **The domain arm is built, item 3514**
  (`docs/AI.md` §301; `Sim::domain_cost_discounts`, `Modifiers::domain`):
  on `UnitTypeData +0x218`, a sea unit takes `ANGKOR_SHIPS` with
  `has_wonder(0x217)`; an air unit takes `ALUMINUM_AIR_COST` (15%) with
  Aluminium (`rare` byte 3 bit 0), then `SPACE_AIR_COST` (50%) with
  `has_wonder(0x21e)`. Each is its own truncating step after the Citizen
  arms and before Despotism, in the tail the train and research arms share.
  Only the Space Program is diff-backed: the Aztecs' Silo queues an ICBM on
  run1147b's 4383 at 872 knowledge and 942 oil, `(750 × 50 % × 95 % + 525)
  × 99 %`. The sea and Aluminium steps rest on the reading and a unit test.
  **The nested land-unit `ANGKOR_SHIPS` inside Terra Cotta's clause is built
  and diff-backed, item 4857** (`Sim::trainer_wonder_discounts`,
  `Modifiers::trainer_wonders`; `docs/RECGAME.md` §13.5): listing
  `0x664a00`..`0x664a77`, a trainer (`+0x40`) equal to `0x1ab`, `0x1ac` or
  `0x1ad` takes `TERRA_COTTA_COST` (`constants +0x460`, no wonder test) and
  then `ANGKOR_SHIPS` (`+0x4d8`) on `has_wonder(0x217)`, each its own
  truncating step after the nation arms and before Horses and Rubber, ahead
  of the research fork. run1859's packet at 5757 carries Iroquois `2/2003`'s
  Flamethrower food base into the ramp as 60 under a cap of 100, so run1797's
  5758 prices it 158/118, `(60 + 100, 45 + 75) × 99/100`, where this crate
  charged 178/133. Ours' Terra Cotta step is held as 0 and is not diff-backed
  at any other value.
- **Rare resources that are not.** Salt on barracks units does not read
  `SALT_BARRACKS_COST`, which ships as 15%. The code multiplies by a literal
  nine tenths, so Salt is worth 10% and the constant is decoration. **Built
  and diff-backed by item 3318** (`docs/AI.md` §264): the first term of the
  unit path, on the scaled base and ahead of the research fork, for a trainer
  equal to the Barracks (`0x1ab`) and Salt in `rare` (`+0x6da4 & 0x80`) or
  `rare_conquest`; run958d's Spanish Hoplites are 48/31 and 52/35 where the
  list price with the ramp and `MILITARY_UNIT_DISCOUNT` is 53/34 and 57/38.
- **Governments.** Despotism has three tiers on barracks units (built as of item 3242, `docs/AI.md` §255: the shared
  pre-ramp tail, so it prices a Barracks unit's research as well as its training; run937's Javelineers upgrade is
  68/68 where the list price is 80/80), Monarchy two on
  stable units (**one** `MONARCHY_UNIT_PROD` on either tier; `..._PROD2` is never read, A1 row 56), Socialism one on the Siege Factory's, the Airbase's and the Dock's units (each trainer by equality; the higher docks are not on it), Democracy two on
  research. Each uses the highest held tier, not compounded tiers.
  Monarchy's is built and diff-backed (item 2331, `docs/GOLDEN.md` §84: run845's
  Light Horse at 45/30 where the whole price is 61/41), its own truncation after
  `MILITARY_UNIT_DISCOUNT`, and that order is diff-backed since item 2357 (run852's Light Horse at 47 food where
  Monarchy first gives 46). ~~Socialism's is not (parked 2333).~~ Socialism's is built and diff-backed since item 2357
  (`docs/GOLDEN.md` §85: run852's Catapult at 60/60 where the discounted price is 81), its own truncation after
  Monarchy's. ~~Salmon's naval arm and Maize's ramp term are not built (parked 2358).~~ Both are built from the listing (item 2389, `docs/GOLDEN.md` §86) and no capture backs either: no dump on disk holds the rare.
  Democracy's non-library term is built; see `docs/AI.md` §109 for the
  rule, run574's paid-price diff, and the remaining review debt.
- **Being behind.** `MILITARY_UNIT_DISCOUNT` is 5% per **Military tech level**
  the player holds above the unit's own `MILITARY_LEVEL`, and
  `MILITARY_UPGRADE_DISCOUNT` is 10% per level when researching the upgrade
  rather than building the unit. Obsolete units get cheap; that is the
  mechanism. (An earlier draft called it "per military level the player's age
  is ahead of the unit's". It is the Military library line — `epoch[0]`, the
  same count that sets the population cap — and the age has nothing to do with
  it.) Both are scaled down when the scenario spans fewer than eight ages, and
  the scaling rounds **up**: `(ages × pct + 7) >> 3`, not `pct × ages / 8`. The
  unit discount additionally floors the result at 1 and reads the unit's
  military level as `max(level, 1)`, so a level-zero unit is treated as
  level 1. The upgrade discount has neither floor. **Both are built as of
  item 545** (`docs/AI.md` §56), and until then the unit discount was loaded
  and applied nowhere. The unit's level is `get_military_level_slow`:
  `preq[0]` if it is a Military library tech, else `preq[1]`, as that
  tech's `TypeIndex − 0x23b`, so the line's first tech is level 1.

Three that are not the standard shape, and are the interesting ones:

- **Producing at a captured building doubles the price.** If the building the
  unit comes out of is unassimilated, `cost *= 2`.
- **Being behind in ages discounts techs.** Against the most advanced
  non-allied player: one age behind is `100 - TECH_AGE_BEHIND_DISCOUNT`
  percent, and two or more ages behind is `100 - 2 * TECH_AGE_BEHIND_DISCOUNT`.
  The knowledge component uses its own constant, twice the size. Shipped, that
  is 10% and 20% behind by one age, 20% and 40% behind by two.
  `TECH_COLOR_BEHIND_DISCOUNT` is **never read**: `Constants::init` is its only
  reference in the export (A1 row 62). **Built and diff-backed since item
  4513** (`Sim::ages_behind`, `cost::age_behind_discount`): the arm is
  `TypeData::get_cost@00664090`'s `006664c3`..`00666683`, right after
  `calc_science_discount`, and only an **age** reaches it (vslot `+0x34`,
  `is_age_type`, the seven ages, checked in the PE). The predicate is the
  leader slots in use other than the buyer, not allied with it
  (`LeaderData::is_ally` on the other leader), compared on
  `LeaderDataEncrypt::ages`; a first pass takes two or more behind as
  `(0x32 − d) × cost × 2 / 100`, a second one behind as `(100 − d) × cost /
  100`, and a `d` that would take the whole price leaves zero. `d` is the
  knowledge constant on resource index 3, knowledge. run1726 backs the
  one-behind arm on food: the 2017 sample's person queues the Classical Age
  at Library `3/2005` on 4320 and its queue's `cost[0]` is 180 where 200 is
  the price, the 20 left in its food `bucket`. The two-behind arm and the
  knowledge constant rest on the listing alone.
- **Science cheapens every technology, and can make one dearer.**
  `LeaderData::calc_science_discount` subtracts
  `(science_level - age) × TECH_SCIENCE_DISCOUNT × cost / 100`, where
  `science_level` is `epoch[3]`, the Science library line, and `age` is the
  tech's own `AGE` column plus one unless the tech is itself an age or a
  library tech. A player whose Science level is behind the tech's age gets a
  negative discount — a surcharge, from the same expression. It is
  part of every technology's price and was missing from an earlier draft of
  this list. `Build::refund_cost` inverts exactly this expression, which is why
  a queued item's price is re-derived rather than remembered — see §Paying,
  where it is written out and landed. ~~The purchase side is still not
  applied.~~ Applied 2026-08-30: `crates/sim/src/economy/cost.rs`'s
  `science_discount`, carried into `cost_of` as `Modifiers::science_ahead`
  and set by `Sim::tech_price`. It sits where the original calls it — after
  `TECH_COST_FACTOR` and the nation tail, before the age-behind discount and
  the final-tech ramp, and **inside** the per-resource computation, so the
  redirect at the end of `get_cost` carries the discounted number rather than
  discounting a redirected one. It is a subtraction of a truncated term, not
  a `(100 - pct)` scale, and the two differ by one wherever `pct × cost` is
  not a round hundred. **Still unmeasured**, and it is a reading: `ahead` is
  zero on every purchase any traced game has reached, because the only two
  types any capture queues are the epochs `0x227` and `0x235`, whose level is
  their `AGE` of zero with no plus-one. Where the surcharge arm would bite in
  a shipped game is a *plain* tech, whose level is `AGE + 1` — an Ancient one
  costs 110% until the player has a Science level. Its **time**-side twin
  fires on the same two epochs and is diff-backed; `docs/PRODUCTION.md`
  §"The record, diffed" has it.
- **Final techs ramp against each other.** `cost *= (100 + RAMP_FINAL * n) / 100`
  where `n` is how many of the four final techs you already hold or are
  researching, and `RAMP_FINAL` ships as 50%. Four final techs, each half again
  as expensive as the last.
- **The Hanging Gardens cheapen industry.** After the game option, the
  Greek/Democracy terms, and before the British taxation term
  (`get_cost@00664090:1270`–`1276`): a food, timber or metal gathering-line
  tech (`0x261..=0x266`, `0x26c..=0x26e` — Carpentry to Food Industry, Metal
  Alloys to Steel; the knowledge line between is not) costs `(100 −
  HANGING_GARDENS_INDUSTRY_DISCOUNT) × p / 100` for a leader holding the
  Gardens — 66% off as shipped — and `(100 − GERMAN_INDUSTRY_DISCOUNT)` again
  for the Germans. **The Gardens' term is built and diff-backed** (item 3332,
  `docs/AI.md` §269: run967e's `get_cost` returned 68 for Metal Alloys where
  this crate charged 200); the German term is not carried (parked 3332c).

And the game option:

```
tech_cost <= 1:  cost = cost * 2/3
tech_cost 5..6:  cost = cost * 3/2   for ages and knowledge, * 5/4 otherwise
tech_cost >= 7:  cost = cost * 2     for ages and knowledge, * 3/2 otherwise
```

which is the other half of the knowledge adjustment `docs/ECONOMY.md` found in
`do_gather`. One lobby setting, pulling income down and prices up at the same
time.

**Built by item 4865** (`cost::tech_cost_band`), with Incense at the Temple
(`Modifiers::incense`, before the science discount) and the Nubians'
`NUBIAN_MERCHANTS` on the merchant line (before the ramp, after the British
AA) and on the Market (after the ramp, before the Greek Library), each red
first against `get_cost` on run1859's packet with its predicate poked on:
a Temple tech 40 food → 26 / 50 / 60 under the byte at 1 / 5 / 7, an age 300
→ 200 / 450 / 600; Incense 40 → 30; a Merchant 60 → 57; a Market 110 → 99
(the table: `docs/journal/2026-11-29-item-4865.md`).
`tools/get_cost_steps.py` lists every tuning row the function reads, in the
listing's order: 113 steps, 104 carried, six shipping zero, three cut
(Conquer the World's two, and `CHARLES_UNIT_COST`, a scenario hero's).

## Researching an upgrade is not building a unit

`get_cost` takes the same fork everywhere: is this type already available to
this player? A bit per type id in the leader's availability set — `leader +
0x6c18` — answers it, and the two arms are entirely different prices.

**Available** — you are building one, and the ramp above is what happens. With
one addition that an earlier draft could not place. Before the cost factor is
applied, the engine walks every unit type with something *queued*, and for each
one whose `FROM` resolves to this type, or which lies on this type's `JUMP`
chain (each link through the nation's graft), adds `max(0, that type's base −
this type's base)` per resource. So
**ordering the upgrade makes the old unit cost the new one's price while the
research is in the queue**: start researching Musketeers and the Arquebusiers
you keep training in the meantime are charged at the Musketeer's base. It is
added to the unscaled base, so the cost factor multiplies it too, and so is
the ramp's ceiling, which is a percentage of the factored base.

**Built, 2026-09-30 (item 1341)**: `Sim::upgrade_bump`, read into
`Sim::price_with`'s base. The listing is `0066446d`..`006646cb`: the test is
`num_queued[p] != 0` (`+0x5a22`), which a queued *research* of `p` raises as
much as a queued unit, and each hit adds `max(0, p.cost − this.cost)` to the
unscaled base before `× UNIT_COST_FACTOR` at `006645ae`. Diff-backed on one
purchase: East Indies' Trebuchet at `1/2028` on run523's block 13383, while
the Bombard's research stood at `1/2024`. It cost 76 timber and 76 metal on
both sides (80 × 95/100), and the second Trebuchet of the order, 95, was past
the 89 timber left. Before the loop, this crate charged 66 and then 85, and
queued both (`docs/AI.md` §56.5). Only the `FROM` arm is diff-backed: the
Bombard is the Trebuchet's `FROM` successor and its `JUMP` alike, so a
mutation that drops the `JUMP` walk holds every walk, and that arm rests on
the reading and on `a_unit_trained_while_its_upgrade_is_queued_pays_the_upgrade_s_base`.

**Not available** — you are paying to *research* it, and instead of the ramp:

```
if wine:  cost = cost * (100 - WINE_UNIT_UPGRADES) / 100
cost = cost * RESEARCH_PREMIUM >> 8
cost = cost * RESEARCH_PREMIUM_COST >> 8
if type.SPECIAL_UPGRADE == the resource being priced:
    cost += type.SPECIAL_UPGRADE_COST
```

`RESEARCH_PREMIUM` is a global, written `1/1` and loaded through
`get_fraction(name, 0x100)` — so it is 8.8 fixed point, it is 256, and it is
the identity. Its own comment in `rules.xml` says as much: *"Please don't use
except on your own machine for testing; for main line game adjust times
individually"*. `RESEARCH_PREMIUM_COST` is the per-unit one that was adjusted
individually, and it is **2** for 355 of the 364 unit records. **Researching an
upgrade costs twice what one of the new units costs**, and the same holds for
time through `RESEARCH_PREMIUM_TIME`.

On top of that, a surcharge for the army you already have:

```
for each unit type p that is this type's own FROM,
        or whose JUMP chain reaches this type (each link through get_graft):
    d = this.base[res] - p.base[res]
    if p.base[res] == 0:  d = d / 2
    if d > 0:
        d = min(d, UNIT_REFIT_MAX_COST)
        n = num_queued[p] + num_units[p]
        cost += UNIT_COST_FACTOR * n * d
```

~~An earlier draft had this as "every `p` whose `FROM` resolves to this
type".~~ That is the *available* arm's walk, the successors. The research
arm reads `unittypes[this].from` and compares it with `p`
(`get_cost:441`), then walks `p`'s `JUMP` chain looking for this type:
the **predecessors**, the army the research upgrades. Item 545 read it at
`get_cost:441` and built it (`docs/AI.md` §56).

**Built, 2026-09-22 (item 545)**: `cost::Research` and
`Sim::research_modifiers`, with `MILITARY_UPGRADE_DISCOUNT` after the refit
(§The discounts). ~~Wine,~~ `SPECIAL_UPGRADE` and the American and Dutch
discounts are not carried. Diff-backed on one purchase: Great Lakes' Phalanx
research at `1/2016` on 11582, 90 food and 54 metal on both sides.

**Wine is built, 2026-09-29 (item 1163)**: `cost::Research::wine`, set by
`Sim::research_modifiers` from `economy::WINE`. The listing at `00664edd`
tests `rare` byte 0 bit 2 (`8 − BASE_RARE`), or the same bit of
`rare_conquest`, only on the research arm and only for a type without the
`h` flag. It then computes `(100 − WINE_UNIT_UPGRADES) × cost / 100`,
toward zero, before `RESEARCH_PREMIUM`. `WINE_UNIT_UPGRADES` ships as 20%.
No other function but the description text reads the constant. Diff-backed
on one purchase: Great Sahara's Militia research at `1/2014` on run416's
12784, 64 food and 64 metal on both sides, where this crate charged 80
(`docs/AI.md` §94).

`UNIT_REFIT_MAX_COST` is 40 per resource per unit. So upgrading is not free of
your existing army's size: refitting thirty knights into cuirassiers is charged
for. The halving is the interesting clause — if the old unit was free in this
resource, the difference is the new unit's whole price and the engine charges
half of it. Types 0x42–0x44 — Militia, Minuteman, Partisan, not citizens — skip the loop entirely.

**Which loop runs when is now settled**, and it is the fork itself: the
bump-while-queued loop is the *available* arm and the refit loop is the *not
available* arm. They never both run. (An earlier draft of this document could
not tell them apart and said so; this closes it.)

## Paying

`Type::pay_cost` and `Type::unpay_cost`, per available good:

```
pay:    bucket[t] = max(0, bucket[t] - cost[t])
unpay:  bucket[t] = bucket[t] + cost[t]
```

`unpay` is skipped entirely when the game's "costs are free" flag is set, which
is the only asymmetry between them.

`Build::refund_cost@00620490` is a third path and a stranger one, and it is
**not a cancel** — an earlier draft of this section said it was, and the open
item below already had it right. `Leader::gain_tech@006dcb60` line 189 is its
only caller in the executable, and what it does is **re-price every technology
still queued in the player's first library the moment their Science level
rises**, handing the difference back where the item sits:

```
ahead = epoch[3] - TechType::age        # epoch[3] *before* gain_tech raises it
base  = paid * 100 / (100 - TECH_SCIENCE_DISCOUNT * ahead)
now   = base - (ahead + 1) * TECH_SCIENCE_DISCOUNT * base / 100
bucket[good] += paid - now
queue.cost[pair] = now
```

per `(resource, amount)` pair of the slot, for every slot of the library whose
type is a technology and is not the one just gained. The gate is three-fold:
the gained tech must be an epoch type (`is_epoch_type`), its line must be **3**
— Science — and the player must have a library
(`LeaderData::get_first_library@006db6c0`, the lowest-numbered live,
city-linked, assimilated one).

Two things are worth keeping. The price is **reconstructed, not remembered**:
the amount paid is divided by the discount that was in force when it was paid,
and the base that comes out is re-struck one level further along, so a chain of
levels does not compound its truncations. And the reconstruction reads
`TechType +0x1c8` **raw**, where the purchase-side
`LeaderData::calc_science_discount@006da630` adds one to it for a tech that is
neither an age nor a library tech — so the inversion is exact for an age or an
epoch and one level out for a plain tech.

**Diff-backed, 2026-08-30.** The AI of run33/run40 researches Written Word and
City State on frame 2 and pays 120 food for the latter; Written Word lands on
201 with the City State still behind it, `ahead` is 0, and the twelve food
`120 - (120 - 12)` gives back is twelve of the thirty-two the AI's census was
short (`docs/ECONOMY.md` has the other twenty). `sim::cost::reprice` is the
expression; `Sim::reprice_library` is the pass.

### Escrow, and what it is for

`docs/ECONOMY.md` recorded `LeaderData::escrow` as a second pile fed at
`escrow_rate` percent of income and never saw it read back. It is read here.

```
affordable = bucket[t] - escrow[t]        # ordinary spending
affordable = bucket[t]                    # spending marked as against escrow
```

and in `pay_cost`, if an ordinary payment would need more than the
non-escrowed part:

```
if bucket[t] - escrow[t] < cost[t]:  escrow[t] = 0
```

So **escrow is a soft reservation**: resources set aside are invisible to
ordinary spending, and the moment ordinary spending actually needs them the
whole reservation is abandoned rather than partially consumed. A payment marked
as against the escrow draws the escrow down instead. What sets `escrow_rate` is
still unread, and the mechanic's purpose — saving toward a wonder, most likely
— is inference. Its arithmetic is not.

### The affordability count takes the maximum

`TypeData::can_pay_cost` answers "how many of these can I afford", and
`Leader::can_pay` compares its answer against the count in a queue order:

```
best = -1
for t in available goods:
    c = cost[t]
    if c == 0: continue
    n = affordable[t] / c
    if n == 0: return 0
    if n > best: best = n
return best if best != -1 else 10
```

The last comparison is a maximum. The number of items you can afford is the
minimum over resources, not the maximum, and the difference is real: with a
tank costing metal and oil, a player holding ten tanks' worth of metal and two
of oil is told they can afford ten.

Note the early return: it is `n == 0`, not `n <= 0`. A purse smaller than its
own escrow divides to a *negative*, which neither returns zero nor raises the
running maximum — so a price met by that one resource alone falls out of the
loop having raised nothing and answers the "plenty" sentinel. (An earlier draft
of `crates/sim` wrote `n <= 0` and returned zero there. The original's quirk is
reproduced now, and tested.)

It is stated here as arithmetic rather than as a verdict, because the early
return blunts it. Any resource you cannot afford even one of returns zero
immediately, so for a single item — which is what `can_pay` is asked about
almost every time it is asked — the maximum and the minimum agree. Whether a
multi-item queue order visibly overcommits in play is a question for phase 2,
and it is on the list.

The implementation takes the maximum, because that is what the original takes.
See `docs/DECISIONS.md` entry 15, for which this is the motivating case.

Two flags short-circuit the whole function. A game-wide "no costs" semaphore
returns 10, and the scenario editor's separate `units_free`, `buildings_free`
and `techs_free` return 10 for their own category. Ten is not a count of
anything; it is the sentinel this function uses for "plenty".

## Population

`Leader::calc_pop_cap`, whose result lives in `LeaderData::pop_cap`:

```
if a scenario set this player's cap explicitly:  use it, and skip to the end
if the leader's 0x100000 flag is set:            cap = limit, skip to the end

mil   = epoch[0], the player's Military library level
cap   = POP_CAP[mil]
limit = the lobby's population setting

if limit > POP_CAP[7]:
    if mil == 7:                      cap = limit
    elif limit - POP_CAP[7] >= 100:   if mil > 3:  cap = POP_CAP[mil] + (mil - 3) * 25
    elif limit - POP_CAP[7] >  49:    if mil > 5:  cap = POP_CAP[mil] + (mil - 5) * 25

for each city:  cap += CityData::pop_cap(city)

if Bantu:
    cap   = cap   * (100 + BANTU_POP_CAP) / 100
    limit = limit * (100 + BANTU_FINAL_POP_CAP) / 100

cap = min(cap, limit)
if Virtual Reality:  cap = limit

if peacocks:  cap = cap * (100 + PEACOCKS_POP) / 100
if Colossus:  cap = cap + COLOSSUS_POP_CAP
```

**The cap is stored, and only a cause of the leader's own computes it again** (item 5724, `docs/RECGAME.md` §287.1, with every caller). A Military level *lost* is
none of them: the cap stands at the old level until the next.

**Ours computes every cap against a limit of 200** (the pass of 2026-12-28, evening, reader B's B2; the ledger's A-27): `Muster::limit` has no writer but its default, so a lobby of 50 to 150 parts once a
level's row passes it. The original's own sums say so on state 0 of five late starts of the survey, seats × (200 − limit) each.

`peacocks` is the Peacocks bit of `rare` or `rare_conquest` (`LeaderData
+0x6da6 & 8` or `+0x6dce & 8`, bit 19 = `PEACOCKS − BASE_RARE`; the listing
at `006dc656`), and it applies on the scenario and ignore-cap paths too,
which jump to it. It is read live on every call, and the rare mask's change
arm in `Leader::calc_gather` is one of the callers (`docs/ECONOMY.md`, "What
an owned rare does"; item 1147, which wired it: nothing had ever set it).

`Colossus` is `has_wonder(0x20f)`, live (`LeaderData::has_wonder@006ebc10`
walks the leader's wonder list); item 3326 wired it (`docs/AI.md` §266), and
item 3329 built the same arm in parallel and confirms it on a second lobby:
run963d's Dutch AI holds the Colossus and its cap is 200 on block 23776 where
the tree without it stood at 150 (the Dutch word 23782 → 23985, §267).

**The index is not the age.** `Leader::calc_pop_cap` reads `epoch[0]`, and
`LeaderData::compute_epoch` builds that by counting how many consecutive
`BASE_MILITARYTYPES` techs the player holds — the Military library line, The
Art of War through Selective Service, seven of them. So the eight entries of
`POP_CAP` are "no Military tech" through "all seven", and **the way a player
raises their population limit is by researching Military techs**, not by aging
up. (An earlier draft of this document read the index as the age, and said "the
age table is the whole of it". It is the Military table. The arithmetic below is
unchanged and the numbers in the tests still hold; what changes is what makes
them move.)

`POP_CAP` ships as `25 50 75 100 125 150 175 200`, and the lobby offers
`50 75 100 125 150 200`. **The largest lobby setting is exactly `POP_CAP[7]`**,
so the three bracketed clauses cannot fire in a stock game — they exist for
scenarios, which reach a custom limit through `ScenarioFuncSet::set_population_cap`
or through `MAX_POP_LIMIT`'s 300. `CityData::pop_cap` is `VILLAGE_POP` for a
city, twice that for a town, three times for a metropolis or a Forbidden City,
and `VILLAGE_POP` ships as **zero**.

So, shipped and stripped of everything that does not fire: **your population
cap is `min(POP_CAP[Military level], the lobby setting)`, plus fifty for the
Colossus, plus a tenth for peacocks, doubled for the Bantu.** Cities do not
raise it. Twenty-five with no Military tech, fifty with The Art of War, two
hundred with all seven, and the Military line is the whole of it.

The Colossus' fifty is **built and diff-backed by item 3326** (`docs/AI.md`
§266): `calc_pop_cap`'s last statement asks `has_wonder(0x20f)` on every
call, and `Build::activate:1795` and `Build::close:328` call it for a
Colossus. Until then the crate carried the term and never set it; run961d's
Greeks stand at 160 where Military 3 and peacocks give 110.

`MILITARY_POP` and `GRANARY_POP` are read into `Constants` and ship as zero,
and nothing that has been read consumes them. By `docs/DECISIONS.md` entry 12
they do not enter `Tuning`.

**What a unit occupies.** `UnitData::control_cost` returns the type's `POP`
field, except that a garrisoned or otherwise inactive unit returns zero. `POP`
ships as 1 for 317 unit records, 2 for 38 — the larger warships and fireships —
and 0 for nine, the transports and meta-units that exist to hold other things.

**The check.** `LeaderData::check_population(type)` is a single line:

```
would_exceed = pop_cap < control + type.POP
```

where `control` is the population currently occupied. Note the strictness: a
unit that lands you exactly on the cap is allowed. Note also what it does *not*
do — there is no queue-aware variant here.

**And it turns out it does not need one.** `docs/PRODUCTION.md` answers the
question this paragraph used to leave open: nothing stops the queue. A player
at the cap may order freely and the counter runs to completion at the ordinary
training pace; the same comparison, written out again inside `Build::finished`,
refuses the *handover*. The item then sits at a hundred percent, already paid
for, and retries every frame until room appears. Which is exactly what the
original's interface shows a player, and not at all what "the cap stops
production" would predict.

## A wonder is ramped by every wonder

*Item 890, 2026-09-26. Read from the listing of
`TypeData::get_cost@00664090` (`00665848`..`0066594c`, the count, and
`00665af9`, the halving); built in `cost::wonder_count`,
`cost::Modifiers::wonder` and `Sim::building_price`.*

A building's ramp counts the buildings of its own type (the section above).
A wonder's does not, and nor does a city's (the section below). `get_cost`'s wonder arm (a type in `0x20e..=0x21e`)
counts **every** wonder the leader holds or has started:

```
held  = get_wonders + get_unbuilt_wonders    # standing entries under wonder_mark,
                                             # plus the leader's unbuilt wonder sites
count = 0                                    # the team term, teams unlocked;
                                             # locked: allies' standing + unbuilt,
                                             # a defeated ally's too (RECGAME §217)
if held > 3: count += held - 3
if held > 6: count += held - 6
if type is SUPERCOLLIDER or SPACEPROGRAM:     # has_unbuilt_wonder: has_wonder(t) || a site of t
    my own, held or a site  -> held += 1
    else a teammate's       -> count += 1
count += 2 * held
term  = amount * BUILD_SUPPORT_FACTOR * count / 2    # per SUPPORT slot, truncating
```

The whole count is skipped when `get_cost`'s fifth argument is non-zero
(`00665873`). `TypeData::can_pay_cost@00667570` passes 0, so the
affordability path, and every AI decision behind it, pays the ramp.

**Up to three wonders held, it is one support step a wonder**, because
`2n / 2 = n`. That is why the Pyramids priced right here all along: their own
site was the only wonder, and the same-type count is also 1. The
difference is for any **other** wonder. On East Indies' frame 20781 who=1's
Pyramids site `1/2029` put the Mausoleum (527) at `[0, 260, 260]` and the
Colossus (528) at `[260, 0, 260]`. This crate priced them at 200 because it
counted only each wonder's own type. The purse held 208 wealth on both
sides. `check_income` (`docs/AI.md` §2.19) answers 0 for an unaffordable
type with no escrow, so the original offered both at `val 0`, where this
crate offered them at 486 and 398 and went to the market for them
(`docs/AI.md` §77).

**Past three the halving truncates**, and the count is no longer a whole
number of steps: four wonders held make a count of 9, so an odd support
amount loses half a unit. That arm is pinned from the listing by
`cost::tests::a_wonder_is_ramped_by_every_wonder_held_and_halved`. No
capture reaches it, since an easy AI stops at one wonder (`docs/AI.md` §75).

**How confident**: the count and the halving are read from the listing.
The one-wonder case is diff-backed by run289's `MAKE` rows on block 20782
(`run289_s_word_frame_is_widened_whole`) and by the draw stream to 23182.

**The team term** (item 4542). With teams locked (`Game::teams_locked@00594880`:
a `team_style` other than 0, 8 and 11) the count starts at `get_team_wonders −
held + get_team_unbuilt_wonders` (`00665886`..`0066589f`); both team counts walk
the active leaders that are this one or a mutual ally, so the term is the allies'
standing wonders and unbuilt sites, and the tails still read `held`. Built in
`Sim::wonder_ramp_count`. **Diff-backed** by run1782 (row 63, `TEAM_STYLE 1`, the
two computers allied): on 1582 who=2's one unbuilt wonder puts who=1's Colosseum
(TI 530) at 345 Timber and 345 of good 4 where the unlocked count gave 300, so
`check_income`'s Timber quotient is 17 (income 320), its factor 20 where it was 25,
and the make-list entry reads 53,400, the original's, where it read 66,750
(`row_63_s_colosseum_is_priced_by_its_ally_s_wonder_site_on_run1782_s_ranges`).

**What is not established**:
- ~~**The team term.**~~ Built and diff-backed above (item 4542). The allies'
  *standing* half is from the listing alone: run1782's ally holds a site, no
  standing wonder.
- **`get_unbuilt_wonders` is counted off the buildings**: every alive,
  inactive wonder of the leader's. The original reads its own list
  (`unbuilt_wonders`, written by the site's placement and by
  `remove_unbuilt_wonder` on activation). The two can differ only on the
  frame a site dies, which no capture has isolated.
- **Past three**: listing only, as above.
- ~~**The space-race arm**: listing only.~~ **Its own half is diff-backed**
  (item 5168, `docs/RECGAME.md` §55). `LeaderData::has_unbuilt_wonder@006da470`
  answers `has_wonder(t)` first and an unbuilt site of `t` after it, so a
  *standing* Supercollider or Space Program enters the arm as well as a site.
  On run2342's packet (East Indies, frame 6404) who=5 holds the Supercollider
  it repairs, and `step4.py` on `get_cost(0x21d)` answers 2720 for food: held
  2, team 2, own race, a count of 8. The site-only test read 6 and priced
  2240, and `Unit::do_repair` charged on other ticks (row 132 of the
  eighteenth). The teammate's half (`team_has_unbuilt_wonder@006da4f0`, the
  same test on every seated mutual ally, asked whatever the team style) rests
  on the listing alone.
- **The rest of the building branch** is still not built: the military and
  fort escalations and the Indian arm (the open question below).

## A city is ramped by every city

*Item 1286, 2026-09-30. Read from the listing of
`TypeData::get_cost@00664090` (`006657ee`..`00665843`); built in
`Sim::building_price`.*

After the wonder test, `get_cost`'s building arm asks the type's vslot
`+0x64` (`is_city`). On a city the count is not the type's own pair
(`num_queued[t] + num_buildings[t]`, `00665966`) but the six counts of the
line: `num_buildings` and `num_queued` of `VILLAGE`, `TOWN` and
`METROPOLIS`, at `+0x555e`..`+0x5562` and `+0x5d5e`..`+0x5d62`
(each array's base plus `2·0x19e`). So a Small City is priced as
the leader's next city of any size. On Great Sahara at Toughest's frame 8377
who=1 held one Small City and two Large ones: the original priced its
fourth at 160 food and timber, and this crate, counting Small Cities alone,
at 60 (`docs/AI.md` §99.11).

**How confident**: read from the listing, and diff-backed by run491's block
8378 and the draw stream to 8786. The Major City's two counts are the
listing's alone: no capture's leader holds one when it prices a city.

## The Pyramids take a third off a city

*Item 1454, 2026-10-04. Read from the decompile of
`TypeData::get_cost@00664090`'s building arm (`00665c46`..`00665c9b`);
built as `cost::Modifiers::city` in `Sim::building_price`.*

After the building ramp, on a type whose `is_city` holds and that is not a
wonder, `get_cost` takes two percentages off each resource. Each is its own
`(100 − x) × cost / 100`, in this order:

1. `BANTU_CITY_COST` (`75% cheaper`, constants `+0x5b8`), for a leader with
   `has_tribe_bonus(3)`;
2. `PYRAMIDS_CITY_DISCOUNT` (`33% cheaper`, `+0x434`), for a leader with
   `has_wonder(0x20e)`.

French East Indies' AI holds the Pyramids from 9658 and four cities, and
pays **140** food and 140 timber for the fifth on 9777, where the bare ramp
asks 210 (run623's buckets).

**How confident**: the Pyramids' term is diff-backed by run623 and the
draw stream to 10131
(`rondata::diff`, `french_east_indies_buys_its_fifth_city_at_a_third_off`).
The Bantu term is read alone; no capture holds a Bantu leader. The rest of
the building tail after it (marble, the Egyptian wonders, Korean towers,
the Colosseum and Roman forts, Tikal's temples, ~~Nubian markets~~ (built,
item 4865; see "The discounts"), Greek
libraries, Maya timber) is not carried. ~~Maya timber~~: carried since item
3338 (`cost::Modifiers::maya_timber`, `docs/AI.md` §273) — a quarter off the
timber of every building but a wonder and the military, naval, tower, fort
and lookout types, `get_cost:973`–`987`. ~~Marble~~: carried since item
4849 (`cost::Modifiers::marble`) — `MARBLE_WONDER_COST`, 10 %, off every
wonder (`0x20d < type < 0x21f`) for a leader whose `rare` or
`rare_conquest` holds Marble (`ptr[1] & 0x40`, bit 14), its own `(100 −
x) × cost / 100` at `00665ced`, before the Egyptian term. **Diff-backed**
by run1797 on 5603: who=1's rival wonder site `1/2060`, refunded in full
when who=2 finishes the same wonder, comes back 1989 timber and 1989
wealth, not 2210 (`row_133_s_rival_wonder_refund_takes_marble_s_tenth_on_run1797_s_ranges`).

## A Citizen is ramped by the Militia too

*Item 1455, 2026-10-04. Read from the decompile of
`TypeData::get_cost@00664090`'s unit ramp (lines 543–557 of the export);
built as `Sim::worker_support`, added to the count in `Sim::price_with`.*

The ramp's count is `LeaderData::get_support_count@006da110(t)`, which is
`num_units[t] + num_queued[t]` for a type outside the trainer classes. For
two lines `get_cost` adds more before the ramp:

- a **Citizen** (`BASE_UNITTYPES` `0x32`, or `PEASANTSKOREAN` `0x33`):
  `+ support(0x42) + support(0x43) − scholar_militia + support(0x44)`,
  the Militia line;
- a **Scholar** (`0x34`, `0x35`): `+ scholar_militia`.

`scholar_militia` (`LeaderData +0x9f0`) is moved by
`Leader::track_unit_type@006e0dd0` for a Militia-line unit whose former type
(`UnitData +0x54`, `former_type`) is a scholar. That is a scholar called to
arms, whose count stays with the Scholars. The crate derives it from the
live militia rather than keeping it.

French East Indies' AI has a Militia queued (`num_queued[66]` 1) on 7782.
It pays **52, 53 and 54** food for three Citizens at a count of 31, and
the crate asked 51, 52 and 53 (run627's block 7783, the queue's
`cost[0]`). That 3 food stood in the buckets from 7783 and bought a
second Hoplite on 9985.

**How confident**: the Citizen's Militia term is diff-backed by run627 and
the widenings of runs 163–243 (Great Lakes) and 610–627 (French East
Indies), whose food and queued-cost rows close. The Scholar's term and
`scholar_militia` are a reading: no capture holds a scholar called to arms.
The `is(0x13b)` arm (`+ LeaderData +0x7bc` for the nuclear line) is not
carried.

## An Oil Platform is ramped by the Oil Wells

*Item 3333, 2026-10-19. Read from the decompile of
`TypeData::get_cost@00664090`'s building arm (lines 719–735,
`0066598f`..`006659be`); built in `Sim::building_price`. `docs/AI.md` §270.*

The building arm's count is the type's own `num_queued[t] + num_buildings[t]`
— and for the two oil types it adds the other's: an `OILPLATFORM` (`0x1a6`)
adds `+0x556c`/`+0x5d6c`, the `OILWELL` (`0x1a5`) pair, and an `OILWELL` adds
`+0x556e`/`+0x5d6e`, the Platform's. So the leader's first Platform beside
one Well is priced as its second oil building. `Leader::produce_building`
turns a make list's Oil Well into a Platform on water (`:217`–`:315`) and pays
the Platform's price (`:1024`, vslot `+0xd4`).

**How confident**: read, and diff-backed: run963d's block 23983, who=1's
`bucket` timber 199 ours against 179 and metal 136 against 116 when the
Dutch placed the Platform `1/2079` beside the Well `1/2078` — 100 timber and
50 metal for a count of none, 120 and 70 for a count of one — and the word
moved 23985 → 24000 (`rondata::diff::dutch_word`). The Well's half (a Well
priced by the Platforms) is the listing's alone: no capture prices a Well
beside a Platform before the long's end. This crate counts live buildings of
the two types, as it does for every other type, not the two `u16` arrays.

## A French siege unit costs less

*Item 1460, 2026-10-04. Read from the decompile of
`TypeData::get_cost@00664090`'s pre-ramp nation tail (lines 224–235 of
the export); built as `Sim::nation_unit_discount`, carried in
`cost::Modifiers::discount`.*

Right after `UNIT_COST_FACTOR` scales the base, `get_cost` runs a tail of
nation arms, each its own `(100 − x) × cost / 100`. It runs before the
stable rares, before the research fork and before the ramp, so it applies
to a research's price as well as a train job's. The French arm
(`has_tribe_bonus(10)`) takes:

- **`FRENCH_SIEGE_COST`** (15, rules.xml) off a unit whose trainer
  (`UnitTypeData +0x40`) is `0x1ae` or `0x1af`, the Siege Factory line;
- else `FRENCH_SPECIAL_COST` off a type of class `0x36`. It ships as 0,
  and the crate does not carry it.

The French AI of French East Indies queues the Trebuchet's research
(`TypeIndex` 266, its bit still clear) at the Siege Factory `1/2034` on
frame 11182. Base 7 × `UNIT_COST_FACTOR` 10 = 70; the arm makes it
70 × 85 / 100 = 59; the research premium (384/256) 88; and
`MILITARY_UPGRADE_DISCOUNT`'s 10, **79** timber and metal there. Without
the arm the crate asked 70 → 105 → **94**. The 15 of each stood in the
buckets until 11578, where the crate could not afford Conscription and
the original offered it.

**How confident**: diff-backed by run631's standing `queue[0].cost` and
bucket rows, and by the word (11582 → 12794). The tail's other nations'
arms (~~Mongol stable~~ (built, item 4159r14; see "A Mongol Stable unit costs a tenth less"), Japanese barracks and ships, ~~German submarines~~
(built, item 2974, `docs/AI.md` §242),
American aircraft, British anti-air, ~~Nubian merchants~~ (built, item 4865; see "The discounts"), Russian spies,
Roman legions, ~~Terra Cotta, Angkor ships~~ (built, item 4857; see "Wonders")) are read but not carried.

## A Mongol Stable unit costs a tenth less

*Item 4159r14, 2026-11-15. Read from `TypeData::get_cost@00664090:216`–`222`;
built as `cost::Modifiers::mongol_stable` (set by `pricing.rs`'s
`mongol_stable_discount`).*

Right after the Salt arm, in the shared pre-ramp tail and ahead of the
research fork: when the leader `has_tribe_bonus(0x11)` (the Mongols) and the
unit type's trainer (`UnitTypeData +0x40`) answers `is(0x1ac, 0)` — the
Stable line, so the Auto Plant too — the scaled base becomes
`(100 − MONGOL_STABLE_COST) × base / 100`, `MONGOL_STABLE_COST` 10 (rules.xml
"10% cost reduction"). There is no attack test: `train_time`'s Mongol arm has
one, this one does not. Because it lands before the ramp, the ramp's ceiling
is still measured on the undiscounted base, and the ramp term itself is not
discounted.

**How established, and what backs it**: diff-backed. run1198b's Light Horse
(type 209, base 60/40, group 14 at 37) at the Stable `1/2017` on block 8586
are 110/82 in the original and were 116/86 here: 6 and 4 apart, exactly a
tenth of the base, the ramp equal on both sides. run1218's and run1224's
queues on 9783 (112/135 against 107/129) are the same tenth of a 50/60 base.
Every Light Horse bought short of the tenth was the who=1 bucket gap the
Mongol windows opened with (parked 3558a; `docs/journal/2026-11-15-item-4159-residue-14.md`).

**Not established**: the arm on the research fork (a Stable unit's upgrade)
and on the Auto Plant are read, not diffed.

## The Japanese pay half for a Farm

*Item 3331, 2026-10-19. Read from `TypeData::get_cost@00664090:1003`–`1008`;
built as `cost::Modifiers::japanese_farms` (set by `city.rs`'s
`japanese_farm_discount`). `docs/AI.md` §268.*

A leader with `has_tribe_bonus(0xf)` pays **`JAPANESE_FARMS_CHEAPER`** (50)
off a Farm (`0x1a1`, by equality), `(100 − x) × cost / 100` in every good,
in the building arm's `else if` beside the German mine and after the Greek
Library arm. run965's block 570: who=1's timber 78 where full-price farms
left 52. The farm's food arm that rides with it (`calc_gather:983`, a
quarter more per farmer) is income, not price: `economy::Site::nation_pct`.

## The Greeks pay less for learning

*Item 3326, 2026-10-19. Read from the decompile of
`TypeData::get_cost@00664090` (lines 966–972 and 1250–1255 of the
export); built as `cost::Modifiers::greek_research` (set by
`Sim::greek_research_discount`, `cities/queue.rs`) and
`cost::Modifiers::greek_library` (set by `city.rs`'s
`greek_library_discount`). `docs/AI.md` §266.*

A leader with `has_tribe_bonus(5)` takes two discounts in `get_cost`,
each its own `(100 − x) × cost / 100`:

- **Research** (`LAB_006667c4`, `:1250`–`1255`): an age or a library
  epoch takes **`GREEK_RESEARCH_COST`** (10) off **every good but
  knowledge** (`local_c != 3`), after the lobby's `tech_cost` term and
  ahead of Silver and the library-line tail. run961c's City State at the
  Library `1/2005` is food **108** where the list price is 120, and
  knowledge unchanged.
- **The Library line** (`:966`–`972`, through `LAB_00665f31`): a Library
  (`0x1b3`) or a University (`0x1a4`), **by equality** — not by lineage —
  takes **`GREEK_LIBRARY_COST`** (66) off, after the fort arm and Tikal's
  temple term. run961b's University `1/2013` is timber **27** and wealth
  **17** where the list price is 80 and 50.

The research-time arm that rides with them (`ObjectData::train_time
@006508c0:453`, `t × 100 / (GREEK_RESEARCH_SPEED + 100)`, an age or an
epoch only) is in `docs/NATIONS.md` §3.

**How confident**: diff-backed by run961c's and run961b's standing
`queue[0].cost`, bucket and placement rows, and by the word (1976 →
19182). `GREEK_AGE_KNOWLEDGE` and `GREEK_CLASSICAL`, the other two Greek
constants `get_cost` reads, ship as 0 and are not carried.

---

## An Indian building does not ramp

*Item 3335, 2026-10-19. Read from `TypeData::get_cost@00664090:843`–`876`
(listing `00665b0a`..`00665c1f`); built as `cost::Modifiers::indian_ramp`
(set by `city.rs`'s `Sim::indian_ramp`). `docs/AI.md` §271.*

In the building arm's per-good loop, after `BUILD_SUPPORT_FACTOR`, a leader
with `has_tribe_bonus(0x15)` (the Indians) and a type that is not a city
(vslot `+100`) has each good's support term — the count times `SUPPORT` —
**zeroed**, or **halved rounding up**, `(term + 1) / 2`, for a wonder
(`is_wonder_type` and `0x20e ≤ t ≤ 0x21e`) or a defence (`0x1b7`..`0x1be`,
`0x209`..`0x20d`, by equality). The base stands. So an Indian Farm costs its
base however many Farms stand, and an Indian Tower half the ramp.

**How confident**: read, and diff-backed: run970's block 37, who=1's
`bucket` timber 29 ours against 41, standing the whole window — the Farm
`1/2006` placed on frame 0 charged 52 (40 plus three Farms' 4 each) where
theirs paid 40. With the arm the row closes and the word moved 1176 → 1177
(`rondata::diff::indian_word`). The halved arm — a wonder's, a defence's —
is the listing's alone: no window prices an Indian wonder or tower.

## An Indian elephant costs less, last

*Item 3335, 2026-10-19. Read from `TypeData::get_cost@00664090:1556`–`1576`;
built as `cost::Modifiers::indian_elephant` (set by `Sim::indian_elephant_discount`).
`docs/AI.md` §271.*

The listing's last arm before the redirect, after the captured-building
doubling and the Supercollider surcharge, on the one return the train and the
research arms share: a leader with `has_tribe_bonus(0x15)` and a unit type that
`is(t, 0)` for one of `0x105..=0x108` — the War Elephant and the three Mahouts —
pays `(100 − INDIANS_ELEPHANT_COST) × cost / 100` (15). **Diff-backed**: run970d's
block 9589, the War Elephant queued at the Stable `1/2019` at 81 food and 47
wealth against this crate's 96 and 56, and who=1's buckets short by the
difference; with the arm both close. The research arm's half is the listing's
alone.

## The Statue of Liberty takes a third off an air defence

*Item 4783, 2026-11-28. Read from `TypeData::get_cost@00664090:1017`–`1024`
(listing `006661d6`..`0066622b`) and measured on run1852's packet; built as
`cost::Modifiers::liberty_air_defense` (set by
`Sim::liberty_air_defense_discount`), tuning `LIBERTY_AIR_DEFENSE`.*

The building arm's last step, after the Japanese Farm and Colosseum Barracks
arms and before the shared tail: a type that `is(0x209, 0)` (vslot `+0x60`;
`LOOKOUT`'s lineage, which takes the Observation Post, Air Defense, Radar and
the SAM Installation) whose leader holds the Statue of Liberty
(`LeaderData::has_wonder(0x219)`) pays `(100 − LIBERTY_AIR_DEFENSE) × cost /
100` (33) on the **whole** price, the support ramp included. The unit arm's
`LIBERTY_BOMBERS` is a different step: it comes before the ramp (`docs/AI.md`
§204).

**Measured on the original's state.** run1852's packet (logger frame 4582,
row 133). who=1 holds five SAMs and queues one: `num_buildings[0x6f]` is 5 and
`num_queued[0x20d]` is 1, the same count of six this crate uses. `step4.py
--entry 664090` on the SAM's `TypeData` (timber, who=1) does the following:
- it reaches 120 at `00665790`;
- it reaches 150 (25 × 6) at `00665add`;
- it reaches 270 at `00665b58`;
- it returns 180 after `00666221`.

Inside who=1's `use_market` (hooked at `6c9259`/`6c925c`), make slot 2's
`get_cost` returns 180 timber and 180 metal, where this crate priced 270. That
is the 90 of `need` item 4777 found. It was not the support count, which
agrees.

**Not established.** ~~The same tail's British building arm (`BRITISH_AA_COST`
on `is(0x20b, 0)`, `:991`–`995`)~~ (built by item 4941, `docs/RECGAME.md` §17.4:
`cost::Modifiers::british_aa_building`, after the Maya arm, on the lineage; row
98's British Radar `2/2004` on 6558), the German Mine and the Colosseum Barracks
arms are read and not built here (parked 4783a).

## The rares' tail

*Item 3343, 2026-10-19. Read from `TypeData::get_cost@00664090:1471`–`1505`
(listing `00666e46`..`00666f7f`); built as `cost::Modifiers::rare_goods` and
`cost::Modifiers::gypsum` (set by `Sim::rare_goods_discounts`). `docs/AI.md`
§276.*

The shared tail every arm reaches (`switchD_00666b91_default`: the unit, the
building and the tech arms alike), after the library-line tail and before the
captured-building doubling. One arm by the good being priced (`local_c`, the
`TypeIndex` good — knowledge is 3): **Coal** takes `COAL_TIMBER_COST` (25) off
timber, **Sugar** `SUGAR_FOOD_COST` (10) off food, **Gold** `GOLD_WEALTH_COST`
(10) off wealth, **Iron** `IRON_METAL_COST` (10) off metal — each `(100 − x) ×
cost / 100`, tested on `rare` or `rare_conquest` (`+0x6da7 & 0x10`, `+0x6da6 &
0x20`, `+0x6da8 & 0x10`, `+0x6da9 & 2`, and the twins at `+0x28`). Then
**Gypsum** takes `GYPSUM_COST` (10) off every good, with no condition on the
good or the type (`+0x6da8 & 4`; the listing's `00666f47` falls through from
every arm). **Diff-backed**: run978f's block 15583, who=1's Enlightenment Age
queued at 382 food (425 after Science, then Sugar's tenth) and 850 knowledge;
this crate priced 425, short of a 388 purse, and `check_income` quartered the
offer. Item 1194's `1/2024` queue price, 70 against 63 on Great Sahara's 16783,
was the same tenth. Coal, Gold, Iron and Gypsum are the listing's alone: no
widening on file holds one of them changing a price.

## What is diff-backed

Everything below is a reading. What a run has actually checked, frame for
frame, is smaller and is named here so a second reader knows where its
budget is wasted:

- **The building ramp, both ends.** run40 (`[560, 600)`) and run41
  (`[770, 800)`) are run10's game with `LEADERS=9` over a frame window —
  `tools/gamelog/censuswindow.sh` — and they carry the AI's own
  `resources`. Its second Small City is unbought on frame 576 with 69 food
  and 59 timber, and bought on 776 with 83 and 73, its buckets falling to
  23 and 14. Sixty of each, twice: the base ten plus the ramp's fifty,
  **uncapped**. Pinned in `run40_s_census_prices_the_ai_s_second_city_at_sixty`.
- **Every good either player holds, and its accumulator**, over the whole of
  run40's window: `bucket`, `leftover`, `resources`, `income`,
  `resource_cap` and `gather_slots` on all six goods, forty frames, both
  players — 2,880 good-frames, of which 120 disagree and every one of them
  is a *standing* state named below rather than anything the window does.
  run59 is the same six fields over the East Indies window `[5150, 5400)` —
  18,000 good-frames — and since 2026-09-06 **every one of them is the
  original's**.
  ~~The AI's food is thirty-two short on every one of them.~~ Closed
  2026-08-30 by `Build::refund_cost` (§Paying) and `Build::do_bonus`
  (`docs/ECONOMY.md`): twelve and twenty.
- **`Build::refund_cost`'s twelve.** The AI pays 120 food for City State on
  frame 2 at Science 0 and Written Word lands on 201 with it still queued;
  the re-price hands back `120 - 108`. Measured as the difference between
  the AI's `bucket` and the original's over the window, and as the frame the
  trace first enters `Build::refund_cost@00620490` — 201, one before the
  dump's own.
- ~~**Knowledge, oil and wealth**: the original holds **0** and this crate
  **100**, both players, every frame.~~ Closed 2026-09-06 by §The starting
  grant arrives with the good. The **`Leader::init` half is diff-backed
  twice**: run40's forty frames (240 rows) and run59's two hundred and fifty
  (1,500), both players, on knowledge, metal and oil — and the same forty
  and two hundred and fifty frames of food, timber and wealth are what say
  the grant that *is* paid is paid at the unscaled constant.

  **The `gain_tech` half is not diff-backed, and no capture on disk can back
  it**: neither player leaves the Ancient age in any of them, so knowledge,
  metal and oil are 0 on every frame of every dump — run60's 5,400 frames,
  read good by good, have a maximum of zero in all three. *The capture that
  would settle it:* a game carried to the Classical Age with `LEADERS=9`
  over the frames either side of it, where the two buckets step 0 → 100 on
  the age's own frame; the census tests would compare it unchanged.
- **The AI's `resource_cap`** is 1392 against this crate's 1120 on every
  frame and every capped good, which is `BRITISH_COMMERCE` on a nation this
  harness never sets (`docs/ECONOMY.md`, "The commerce cap"). Inert, and
  booked.
- **`gather_slots`** agrees on every farm and on nothing else: the two
  woodcutters' camps read zero here, and the human files one slot under a
  good `get_good` cannot produce. Both are `docs/ECONOMY.md`'s, "What a
  finished gather building pays", and both are booked.

Everything else in this document — the rest of the discounts, the redirect,
escrow, the population chain — rests on the reading and the audit of
2026-08-20. In particular **the science discount's purchase side is
implemented and still never exercised**: every technology any traced game
buys is one of two epochs, struck at `epoch[3] - age == 0`. Its plus-one for
a plain tech, and the surcharge that plus-one produces at Science 0, are the
reading's alone. *The capture that would settle it:* an AI or a human
researching any building tech (`0x247..0x26e`) with `LEADERS=9` and
`BUILDS=1` over the frames either side of the purchase — the entry's
`cost[0..2]` in `BUILDQUEUE` is the answer, and
`run39_s_build_queues_are_the_original_s_clock` would compare it the moment
a capture has one.

- **Item 4865's four steps, against the function rather than a dump**: the
  lobby's Tech Cost bands, Incense at the Temple and the two Nubian arms each
  price on run1859's packet as `cost::tests` asserts (the table in "The
  discounts"), with the step's predicate poked on in the original's own
  state. No dump prints a price, and no capture on file holds a Nubian
  leader's merchant or Market, Incense with a Temple tech queued, or a header
  whose `TECH_COST` is not 3; the packet is the only check.

## What is not established

- ~~**The upgrade path's cost.** Which of the two loops runs when is not
  read.~~ **Closed** by the second reading: the availability fork decides it.
  The loop that adds the positive base difference is the *available* arm — the
  old unit costs the new one's base while the upgrade sits in the queue — and
  the refit surcharge is the *not available* arm. See §Researching an upgrade,
  which now writes both out.

  **The two count arrays are settled**, by `docs/PRODUCTION.md`. `+0x5a22` is
  `num_queued`, `ushort[806]`, indexed by type id and moved by `Build::queue_up`
  and `Build::unqueue`. `+0x56fe` is not an array at all: it is `num_units`,
  `ushort[352]` at `+0x5762`, addressed with the unit type id directly because
  unit ids start at `0x32` and the compiler folded the `- 0x32` into the base
  pointer. So the pair is "ordered" and "standing", which is what makes the
  `built + queued` above literal.
- **A third `(resource, amount)` pair on the type**, at `+0x260`/`+0x264`,
  which the research branch adds as a flat surcharge when it names the resource
  being priced. ~~What it is~~ is settled: the symbols call it
  `special_upgrade` and `special_upgrade_cost`. **Which column writes it is
  still unread** — neither reader found a `SPECIAL_UPGRADE` in `unitrules.xml`
  or `buildingrules.xml`, and it is filled by neither `ObjectType::load_support`
  nor `Type::load_cost`.
- ~~**`Build::queue_up` and when the price is actually charged.**~~ **Closed**
  by `docs/PRODUCTION.md`: on queue. `Type::pay_cost` both debits and reports,
  and the report is written into the queue entry as up to three
  `(resource, amount)` pairs, which is exactly what `Build::unpay_cost` gives
  back on a cancel. So cancelling *cannot* profit from a discount that arrived
  in between — the refund is the number that was paid. `Build::refund_cost` is
  a different thing entirely: `Leader::gain_tech` is its only caller, and it
  re-prices every queued item in place when your science rises, handing the
  difference back where the item sits. **Both are landed**, and §Paying now
  writes the second one out.
- ~~**`JOB_TIME`, `JOB_EXTRA_TIME` and `RESEARCH_PREMIUM_TIME`.**~~ **Closed**
  by `docs/PRODUCTION.md`. Time does ramp the way price does, with one ceiling
  instead of four and against a different count: the price ramp reads
  `num_units + num_queued` and the time ramp reads `num_units` alone.
- **Whether a *cascaded* Science epoch refunds.** `Sim::reprice_library` runs
  on the tech `Sim::gain_tech` is called with, once. The original's
  `Leader::gain_tech` grants prerequisites and auto-types on its own account,
  and whether those re-enter it — and so re-price the library a second time
  in a frame — is unread. No traced game reaches a Science epoch by cascade.
- ~~**The starting grant of an unavailable good.**~~ **Closed**, and
  implemented: see §The starting grant arrives with the good. The three that
  need no age are paid by `Leader::init`'s own loop, which zeroes each bucket
  and then pays the good back if `type_avail(g, 1)` already holds — the half
  the first reading missed. The gate on the `gain_tech` half is `has_preq`
  before the gain, **not** a zero bucket. run40's 240 `bucket` rows on goods
  3, 4 and 5 are 0.

  ~~What is still unread is the `lo`/`hi` table
  `Game::init_starting_resources@0058a500` indexes with the lobby's
  `starting_resources`. Only row 1 is modelled, and only because every
  capture on disk plays it and run40 measures it as the unscaled constant; a
  capture on any other row would be the first to test the rest.~~ **Read**
  (item 1496, `docs/AI.md` §129): the table is rules.xml's `startingresources`
  (`lo` and `hi` per row), and run651 is the first capture on another row —
  Deathmatch, `100`/`100`, 20000/20000/20000/10000/20000/20000. The spread
  rows (9..11) are still unmodelled.
- ~~**What writes `escrow_rate`.**~~ `Leader::plan_strategy`'s census,
  40 once the leader holds more than two cities (`docs/AI.md` §2.3 step 1);
  the escrow's feed and the producers' flag are §98.
- **Whether the maximum in `can_pay_cost` is visible in play**, which needs
  phase 2.
- ~~**The tech tree.**~~ **Closed** by `docs/TECH.md`: `has_preq`,
  `type_eligible` and `type_avail` are derived there. For a good, `type_avail`
  is its first prerequisite — the age that unlocks it — and nothing else, so
  Knowledge and Metal arrive with Classical and Oil with Industrial, which is
  what the redirect above and `docs/ECONOMY.md` assumed.
- **Building and wonder ramps.** *The wonder half is built (item 890): "A
  wonder is ramped by every wonder" above, read from the listing. Its count is
  not "twice your own" alone: it adds `held − 3` past three and `held − 6`
  past six, and a space-race term.* The building branch of `get_cost` has its own
  count escalation and wonders ramp against how many wonders you and your team
  already hold. The second reading read the escalation out — military
  production buildings step `n → 2n−2` past two, `+2n−10` past five, `+3n−24`
  past eight, `+4n−48` past twelve; forts `n → 2n−1` past one, then `+n−3`,
  `+n−5`, `+n−7`; the city count is all three city types, queued and built; the
  wonder count is twice your own with team adjustments and its ramp is halved;
  and the Indians halve the ramp (`(v+1)/2`) on non-city wonders and thirteen defence types — forts, towers, lookouts, air defences — and zero it on every other non-city building (A1 row 43). It is recorded here
  rather than in the body because neither reader has derived it line by line,
  and nothing in `crates/sim` builds buildings yet.
- **`MIN_POP_LIMIT` and `MAX_POP_LIMIT`.** Loaded into `Constants` and not
  consumed by anything read so far; the lobby is the likely reader and the
  lobby is cut from v1.
- ~~**The final-tech ramp is not modelled** (item 4773)~~ — built by item 4777: `cost::Modifiers::final_ramp`
  and `Sim::finals_held`, after the age-behind arm. `TypeData::get_cost@00664090:1162`–`:1181` counts eight per final
  held or researching (the priced one itself when queued) and scales by `((RAMP_FINAL × 8n) / 8 + 100) / 100`. run1797's
  who=1 holds the Missile Shield on 4582 and now prices Artificial Intelligence at 4950 timber, as theirs; row 133's
  leaders still part on 4583 (51 sell passes against 45). Not diff-backed alone: no dumped field prints a price.
- ~~**A Barracks line priced below its capped ramp** (item 4855): run1797's who=2 (Iroquois) queues the Flamethrower
  (131) and the Anti-Tank Missile (141) at 158f/118m on 5758 and 5958, where its earlier queues (5161) and this
  crate's price are 178/133, `(80 + 100) × 99/100` and `(60 + 75) × 99/100` under the 125 % military cap. The
  Assault Infantry (104) agrees at the capped 178/155 on the same state. Theirs fits `(160, 120) × 99/100`. The
  term is unread: run1856's packet (5188) prices 131 at 178/133.~~ **Closed by item 4857**: Angkor Wat's trainer
  arm (see "Wonders"). who=2's Angkor `2/2014` completes on 5603; the 104 entries were queued before it.

---

## Second reading (2026-08-20) — landed

A blind second derivation and its adjudication are in
`docs/audit/2026-08-20-costs.md`. The spine is **doubly confirmed**: the cost
factors and the `f t g k m o` slots, `SUPPORT` as two ordered slots, the ramp in
all four of its shapes, the four ceilings measured against the undiscounted
base, the scholar's second term, the maize bonus, the research premium pair, the
payment and escrow arithmetic, the `can_pay_cost` maximum, and the whole
population chain from the scenario override to the Colossus.

Nine disagreements, eight resolved against the earlier draft of this document
and one an implementation slip neither reading had stated; all landed above and
in `crates/sim/src/economy/cost.rs` (with `lib.rs`, `harness_tests.rs` and the `rondata`
check) on the same day, and each place that changed says so inline. Three
changed observable behaviour:

- **The redirect table was the wrong table.** It reads
  `UNDISC_COST_GOOD`/`RATE`, not `UNDISC_SUPPORT_*`: Knowledge → Food ×3/2,
  Metal → Timber ×5/4, Oil → **Metal** ×3/2, obsolete Timber → Oil ×1/2. An
  Ancient-age Mathematics costs 120 food, not 80; a Militia's `8m` is 100
  timber, not 80. And the redirect recurses, so Oil chains through Metal into
  Timber. The `rondata` check that should have caught this was reading the same
  wrong columns; it now reads both cost tables and passes on the corrected one.
- **The population cap is indexed by the Military library level**, `epoch[0]`,
  not the age. `Muster::age` is now `Muster::military_level`.
- **`affordable()` returned zero on a negative quotient**, where the original
  returns only on an exact zero and lets the negative fall through to the
  sentinel.

The rest were a wrong ramp class for caravans and merchant fleets, three terms
missing from the ramp count, the `attack != 0` gate on group counting, and six
discounts placed before the ramp that belong after it. The second reading also
settled the two upgrade loops, `+0x260` as `special_upgrade`, the ignore-pop-cap
flag `0x100000`, Salt's hard-coded nine tenths, Terra Cotta's missing wonder
check with Angkor Wat's live 25% on land units, the tech science discount, and
the exact `refund_cost` inversion.

## Bison and research at the Granary

The shipped Bison discount is 33 percent. A player who holds the rare
resource pays 67 percent of each resource in a Granary technology's
price, with integer truncation before the Democracy discount. On the
2017 sample this brings Agriculture's two charges from 150 to 100.
With 148 timber and 160 metal the Inca can afford one. The original's
AI offer on 12354 confirms full affordability and all ten peer slots.
The exact 100 is derived from the rules and the price calculation.
[Research and price comparison](journal/2026-11-25-item-4699.md)
