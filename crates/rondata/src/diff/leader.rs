//! The `LEADERDATA` record, whole, over a window — the leader's ledger and
//! its census against the original's own, frame for frame.
//!
//! **Why this module exists.** `bucket` — the AI's stockpile — is written
//! only at `LEADERS=9`, and until item 290 the only thing compared out of
//! that record over a *window* was six of its goods rows
//! (`great_lakes_goods_record_and_its_trade_routes_are_the_original_s`).
//! The rest of a ~250-field record went uncompared on every capture that
//! carries it, which is the shape item 285 names one record up. Great
//! Lakes' word at 7585 is inside it: every gate of `make_stuff` step 6
//! agrees and the AI is short of food (`docs/AI.md` §32), so what parts is
//! a *value* in this record and nothing else.
//!
//! [`rows`] is the whole of the mapping: the crate's leader state keyed by
//! the dump's own field names, so a widening is a line here rather than a
//! new test. What the crate does not model is listed in
//! [`UNMODELLED`] rather than left silent — the widening ledger's rule
//! (`docs/DATALAYER.md` §4).

use crate::diff::setup::Built;
/// `BASE_UNITTYPES` — the `TypeIndex` of the first unit record, which is
/// the offset between this crate's record index and the dump's own
/// `num_queued` index. `docs/DATALAYER.md`.
const BASE_UNITTYPES: usize = 0x32;
/// `BASE_GAIATYPES - BASE_UNITTYPES`: the width of the record's own
/// `num_units` array, which is **352** and stops before the twelve gaia
/// types. This crate's unit table is 364 records for exactly that reason,
/// so the muster rows are cut here rather than naming twelve keys the
/// record cannot carry.
const MUSTER_WIDTH: usize = 0x192 - 0x32;

use crate::gamelog::Block;
use sim::economy::RESOURCES;

/// One scalar of a leader's record: the dump's key, and this crate's value.
pub(crate) type Row = (String, i64);

/// The `LEADERDATA` keys this crate has no value for, and why — the
/// widening ledger's own list, so "not compared" is a statement rather
/// than an omission. Every other scalar the record prints is in [`rows`].
pub(crate) const UNMODELLED: &[(&str, &str)] = &[
    (
        "explored",
        "ported (VISION §13); leader 0 one or two under in twelve late-age pairs (parked 4153a)",
    ),
    (
        "misc_stamps",
        "capital_stamp is held and not compared; hire_stamp and the rest of the *_stamp counters have no writers here (item 4176 compares attack_stamp, raid_stamp, ally_stamp, the three attrition stamps, ctw_hero_stamp and repair_stamp; item 4159's VII-b2 tribute_stamp and gift_stamp)",
    ),
    ("DIPLOMACY", "the diplomacy block is not modelled"),
    ("num_bonus_cards", "bonus cards are Conquer-the-World's"),
];

/// The damage path's leaves `LeaderData::log_data@006e5110` prints (item
/// 4176): every [`sim::leaders::tallies::LEAVES`] but `units_bribed` and
/// `give_att_disabled`.
pub(crate) const DAMAGE_PRINTED: [&str; 14] = [
    "attack_stamp",
    "raid_stamp",
    "ally_stamp",
    "attrition_stamp",
    "attrition_stamp2",
    "attrition_stamp3",
    "ctw_hero_stamp",
    "repair_stamp",
    "missiles_used",
    "units_killed",
    "units_lost",
    "buildings_razed",
    "buildings_lost",
    "nukes_launched",
];

/// Of [`DAMAGE_PRINTED`], the three `int[8]` rows the record prints as
/// eight `name[scan]` lines, keyed `name[i]` by attacker.
const DAMAGE_ROWS: [&str; 3] = ["attack_stamp", "raid_stamp", "ally_stamp"];

/// The declaration's two `int[8]` rows (`docs/LEADERS.md` §7.1, item 4159's
/// step VII-b1) and the accepted peace's `made_peace` (step VII-c), eight
/// `name[scan]` lines each, keyed `name[i]` by target or other party;
/// `blacken`, the declaration's third leaf, is a scalar.
const DECLARE_ROWS: [&str; 3] = ["dow", "broke_alliance", "made_peace"];

/// The taunt's answer's four printed `int[8]` rows (`docs/LEADERS.md` §8.1,
/// §9.1, item 4159's step VII-b2): `tribute_stamp` by giver, `gift_stamp`,
/// `last_taunt` and `taunt_frame` by receiver or sender, eight `name[scan]`
/// lines each. The ring, `incoming` and the two totals are not printed; a
/// packet holds them.
const TAUNT_ROWS: [&str; 4] = ["tribute_stamp", "gift_stamp", "last_taunt", "taunt_frame"];

/// The counteroffer's printed `int[8]` row (`docs/LEADERS.md` §8.1, item
/// 4159's step VII-d), by proposer, eight `name[scan]` lines.
const DEAL_ROWS: [&str; 1] = ["counteroffer"];

/// The five printed rows the leaders line still holds out (`docs/LEADERS.md`
/// §7.1, §8.1; item 4159's eighteenth residue): `good_deeds`, `hire_stamp`
/// and `hire_who` by slot, `tribute_demanded` by target, eight `name[scan]`
/// lines each, and `tributes` by good, six. Compared so the held-leaf probe
/// (`diff::held_probe`) is sighted on them: a key nothing parses cannot part.
const HELD_ROWS: [&str; 5] = [
    "good_deeds",
    "hire_stamp",
    "hire_who",
    "tribute_demanded",
    "tributes",
];

/// Whether a good's index is one the record prints in its per-good block.
/// The six goods, **in the type record's own order** — `rise.pdb`'s
/// `TypeIndex` enum: `0 FOOD, 1 TIMBER, 2 WEALTH, 3 KNOWLEDGE, 4 METAL,
/// 5 OIL`, which is [`sim::economy::Resource`] exactly.
///
/// Until item 423 this named index 2 "metal", 3 "wealth" and 4
/// "knowledge", and index 2 is what pays a Scholar (run100's queue slot is
/// `good[0] 2, cost[0] 40`). **No compared value was ever affected**: both
/// sides of the comparison build their keys from this array — [`rows`] for
/// this crate and [`theirs`] for the dump, which prints six bare values
/// under one heading — so the index is positional on both sides and the
/// name never participates in matching.
///
/// That is also why it survived from run19: a label generated on both
/// sides has **nothing to disagree with**. The specifications had it right
/// (`docs/AI.md` §2 reads "`gather_slots[2]` (wealth)" and
/// `docs/ECONOMY.md`'s "The wealth slot, and the thirty it pays" is that
/// index) and the decompile export had it right, and **neither carries
/// this string**; the whole suite compared it only against itself.
const GOODS: [&str; RESOURCES] = ["food", "timber", "wealth", "knowledge", "metal", "oil"];

/// This crate's whole leader record, keyed by the dump's own names.
///
/// The per-good rows are flattened as `bucket[0]` … `bucket[5]`, which is
/// what makes a residue line name the good rather than a slot.
pub(crate) fn rows(loaded: &crate::load::Loaded, built: &Built, who: usize) -> Vec<Row> {
    let l = &built.sim.economy.ledgers[who];
    let h = &built.sim.economy.holdings[who];
    let a = &built.sim.ai.ai[who];
    let c = &a.census;
    let mut out: Vec<Row> = Vec::new();
    fn six(out: &mut Vec<Row>, key: &str, v: [i32; RESOURCES]) {
        for (g, name) in GOODS.iter().enumerate() {
            out.push((format!("{key}[{g}:{name}]"), i64::from(v[g])));
        }
    }
    // The encrypted goods block, per good, in the order the record prints
    // it: `bucket leftover resource_cap over_cap resources support income
    // rate bonus`. Six of the nine are modelled; `support` and `bonus` are
    // the support ledger's and are not, and `over_cap` is an enum here.
    six(&mut out, "bucket", l.bucket);
    six(&mut out, "leftover", l.leftover);
    six(&mut out, "resource_cap", l.cap);
    six(&mut out, "resources", l.rate);
    six(&mut out, "income", l.income);
    six(&mut out, "rate", a.rate);
    six(&mut out, "escrow", l.escrow);
    six(&mut out, "escrow_rate", c.escrow_rate);
    six(&mut out, "econ", a.econ);
    six(&mut out, "gather_slots", l.gather_slots);
    six(&mut out, "filled_gather_slots", c.filled_gather_slots);
    six(&mut out, "gather_slots_high", l.gather_slots_high);
    six(&mut out, "bonus_cap", h.bonus_cap);
    // `home_reg` and every `SITE.reg` are region ids, and the two sides
    // number regions differently: `Built::region_map` is the translation
    // and without it the whole family reads as a divergence.
    let region = |r: i32| -> i64 {
        built
            .region_map
            .iter()
            .find(|(_, s)| i64::from(*s) == i64::from(r))
            .map_or(i64::from(r), |(d, _)| *d)
    };
    six(
        &mut out,
        "over_cap",
        std::array::from_fn(|g| match l.over_cap[g] {
            sim::economy::OverCap::Under => 0,
            sim::economy::OverCap::At => 1,
            sim::economy::OverCap::Uncapped => 2,
        }),
    );
    // **The diplomacy pair, whole** — item 382. `diplos[i]` is 0 at war,
    // 1 at peace, 2 allied, and a leader's own slot reads 2; `treaties[i]`
    // carries the met bit in its low bit, set on *first contact* by
    // `Leader::meet@006e1250` and never cleared. This crate's `met` is a
    // seam that answers "yes" for every live leader from frame 1
    // (`ai_census.rs`, `seams`), so `treaties` is the seam's own value and
    // parts on every window until a visibility model exists. It is the
    // gate `weight_total`'s war term hangs on, so it is compared rather
    // than left out (`docs/AI.md` §45).
    for i in 0..built.sim.territory.players.len() {
        let d = if i == who {
            2
        } else if built.sim.leaders.at_war[who][i] {
            0
        } else if built.sim.leaders.allied[who][i] {
            2
        } else {
            1
        };
        out.push((format!("diplos[{i}]"), d));
        // **The word, not its met bit** (item 1620): `Object::do_damage`
        // ors bit 1 into both leaders' slots on a hit across players
        // (`Sim::do_damage`), so the dump's 3 is read as it stands. A
        // defeated leader keeps the bits it had; only the leader's own
        // slot, which the original prints 1, is the met bit's reading.
        let met = if i == who {
            1
        } else {
            i64::from(built.sim.leaders.treaties[who][i])
        };
        out.push((format!("treaties[{i}]"), met));
        // `agendas[i]` (`+0xb4`, item 1209): the one bit written here is
        // `Unit::resolve_block`'s `2`, a building of `i`'s across one of
        // `who`'s armed walks while the two are not at war.
        let agenda = built
            .sim
            .leaders
            .agendas
            .get(who)
            .and_then(|r| r.get(i))
            .copied()
            .unwrap_or(0);
        out.push((format!("agendas[{i}]"), i64::from(agenda)));
        // `aggression`, `strong`, `weak` (`+0x210`, `+0x230`, `+0x250`):
        // `Leader::diplomacy`'s view of `i` (item 2384, `docs/AI.md` §220).
        if let Some(l) = built.sim.ai.ai.get(who).filter(|_| i < 8) {
            out.push((format!("aggression[{i}]"), i64::from(l.aggression[i])));
            out.push((format!("strong[{i}]"), i64::from(l.strong[i])));
            out.push((format!("weak[{i}]"), i64::from(l.weak[i])));
        }
    }
    // `got_diplo_message` (`+0x2f0`), a scalar the dump prints once per
    // `[scan]` slot: the frame another leader's diplomacy last messaged
    // this one.
    out.push((
        "got_diplo_message".to_string(),
        built.sim.ai.ai.get(who).map_or(0, |l| l.got_diplo_message),
    ));
    // The AI's own step machine and its biases.
    out.push(("production_step".to_string(), i64::from(a.step.number())));
    out.push(("prod_script_run".to_string(), i64::from(a.script_live)));
    out.push(("script_step".to_string(), i64::from(a.script_step)));
    out.push(("worst_good".to_string(), a.worst_good as i64));
    out.push(("best_good".to_string(), a.best_good as i64));
    out.push(("shortages".to_string(), i64::from(a.shortages)));
    out.push(("wonder_mod".to_string(), i64::from(a.wonder_mod)));
    out.push(("ground_mod".to_string(), i64::from(a.ground_mod)));
    out.push(("air_mod".to_string(), i64::from(a.air_mod)));
    out.push(("sea_mod".to_string(), i64::from(a.sea_mod)));
    out.push(("infra_mod".to_string(), i64::from(a.infra_mod)));
    out.push(("defense_mod".to_string(), i64::from(a.defense_mod)));
    out.push(("effective_pop".to_string(), i64::from(a.effective_pop)));
    out.push(("gather_stamp".to_string(), l.gather_stamp));
    // `flock_stamp` (`+0x7b8`, item 1293): the frame of the player's last
    // flock of birds (`sim::gaia::flock`).
    out.push((
        "flock_stamp".to_string(),
        built.sim.gaia.flock_stamp.get(who).copied().unwrap_or(0),
    ));
    out.push(("tech_frame".to_string(), a.tech_frame));
    out.push(("frame_attacked".to_string(), a.frame_attacked));
    out.push(("attacked_by".to_string(), i64::from(a.attacked_by)));
    // The territory victory's clock and flag (`sim::territory::victory`, item 1487):
    // `find_target` scores an enemy's city ×100 while the flag stands.
    out.push(("popwin_stamp".to_string(), a.popwin_stamp));
    out.push(("popwin_timer".to_string(), i64::from(a.popwin_timer)));
    for (i, f) in a.tech_cat_frame.iter().enumerate() {
        out.push((format!("tech_cat_frame[{i}]"), *f));
    }
    // **`control` is `active`'s twin and it had never been compared** —
    // item 303. The original writes the two on adjacent lines at every
    // writer it has (`Unit::set_type@00612fa0:74,284`,
    // `Objects::init_unit@0065e0c0:92,174`), so a row that moves one and
    // not the other is exactly the bug the pair is here to catch. It
    // lives on [`sim::Muster`] rather than the census because the price
    // ramp reads it.
    out.push((
        "control".to_string(),
        i64::from(built.sim.roster.muster[who].control),
    ));
    // **`pop_cap`, the cap `control` is measured against** (item 1147):
    // `LeaderData +0x7e4`, which `Leader::calc_pop_cap` writes. It stood on
    // the uncompared pin while the third map's AI held Peacocks, 50 here
    // against 55 there, until the Mercenaries offer read it.
    out.push((
        "pop_cap".to_string(),
        i64::from(built.sim.roster.muster[who].cap),
    ));
    // The census — `docs/AI.md` §2.3, under the PDB's names.
    for (k, v) in [
        ("active", c.active),
        ("combat", c.combat),
        ("siege", c.siege),
        ("non_siege", c.non_siege),
        ("sea_combat", c.sea_combat),
        ("defense", c.defense),
        ("attack", c.attack),
        ("naval", c.naval),
        ("transports", c.transports),
        ("peasants", c.peasants),
        ("scholars", c.scholars),
        ("caras", c.caras),
        ("merchants", c.merchants),
        ("scouts", c.scouts),
        ("fighters", c.fighters),
        ("bombers", c.bombers),
        ("cruise", c.cruise),
        ("nuke", c.nuke),
        ("pop", c.pop),
        ("free_peasants", c.free_peasants),
        ("xport_peasants", c.xport_peasants),
        ("gatherers", c.gatherers),
        ("attacked", c.attacked),
        ("full_cities", c.full_cities),
        ("my_team_terr", c.my_team_terr),
        ("other_team_terr", c.other_team_terr),
        ("min_other_team_terr", c.min_other_team_terr),
        ("wars", c.wars),
        ("allies", c.allies),
        ("active_wars", c.active_wars),
        ("peasant_high", c.peasant_high),
        ("scholar_high", c.scholar_high),
        ("merchant_high", c.merchant_high),
        ("caravan_high", c.caravan_high),
        ("village_num", c.village_num),
        ("wonder_mark", c.wonder_mark),
        ("territory", h.territory),
    ] {
        out.push((k.to_string(), i64::from(v)));
    }
    out.push(("home_reg".to_string(), region(c.home_reg)));
    out.push((
        "active_wars_with".to_string(),
        i64::from(c.active_wars_with),
    ));
    out.push(("ally_mask".to_string(), i64::from(c.ally_mask)));
    // **The four garrison counts** (item 3964, `docs/AI.md` §408):
    // `LeaderData +0xa28..+0xa34`, which only `Object::insert_inside`
    // (+1) and `Object::remove_from_inside` (−1) move, for a captain that
    // is not a decoy going into or out of a building — a peasant, else a
    // Stable type, else a scout, else a Barracks type
    // (`Sim::track_garrison`). `calc_gather`'s Lakota and American
    // terms subtract them.
    for (k, v) in [
        ("peasants_garr", c.peasants_garr),
        ("stable_garr", c.stable_garr),
        ("scout_garr", c.scout_garr),
        ("barracks_garr", c.barracks_garr),
    ] {
        out.push((k.to_string(), i64::from(v)));
    }
    // `retargets` (`+0x9f4`, item 3964): the frame's count of invalid
    // targets `Unit::fight` and the cavalry archer searched past, zeroed at
    // `Leader::process`'s head ([`sim::Sim::retargets`]).
    out.push((
        "retargets".to_string(),
        i64::from(built.sim.combat.retargets.get(who).copied().unwrap_or(0)),
    ));
    // `known_rares` (item 327): `calc_gather`'s sum of the census's
    // `reg_known_rares`, and the gate of `create_units`' merchant arm.
    out.push(("known_rares".to_string(), i64::from(a.known_rares)));
    // `city_num`: the live cities this leader owns.
    out.push((
        "city_num".to_string(),
        built
            .sim
            .cities
            .cities
            .iter()
            .filter(|x| x.alive && usize::from(x.owner) == who)
            .count() as i64,
    ));
    // The personality — twenty-four rolls, and `Leader::init` is their one
    // writer, so a parting here is a setup fault rather than a drift.
    let p = &a.pers;
    for (k, v) in [
        ("rush", p.rush),
        ("cities", p.cities),
        ("upgrades", p.upgrades),
        ("arms", p.arms),
        ("army", p.army),
        ("army_size", p.army_size),
        ("raid", p.raid),
        ("invade", p.invade),
        ("target", p.target),
        ("strategy", p.strategy),
        ("raze", p.raze),
        ("spells", p.spells),
        ("forts", p.forts),
        ("nukes", p.nukes),
        ("air", p.air),
        ("naval", p.naval),
        ("market", p.market),
        ("scouts", p.scouts),
        ("civilians", p.civilians),
        ("early_army", p.early_army),
        ("friendly_human", p.friendly_human),
        ("alliance_human", p.alliance_human),
        ("friendly_ai", p.friendly_ai),
        ("alliance_ai", p.alliance_ai),
    ] {
        out.push((format!("PERSONALITY.{k}"), i64::from(v)));
    }
    // **The make list, slot for slot** — eleven `MAKEOBJECT` blocks, ten
    // fields each. It is part of this record and was compared nowhere over
    // a window: `make_stuff`'s whole decision is a function of it
    // (`docs/AI.md` §2.6), so a head that is the wrong type spends the
    // wrong draws with every arithmetic step correct.
    // **`t` is the original's `TypeIndex`, not this crate's tree id.** The
    // tree is laid out gaplessly (`crate::load`, "the type space"), so a
    // good, a unit and a building carry the same number either way and a
    // **tech does not**: the tech block starts at tree id 543 and at
    // `TypeIndex` `0x220` = 544. Comparing the raw id against the dump's
    // therefore reads every tech offer as off by one — which it did, on
    // every window, until item 323 put a scholar and three techs side by
    // side and the techs were the ones that "differed".
    let ti = |t: i32| -> i64 {
        if t < 0 {
            i64::from(t)
        } else {
            i64::from(loaded.type_index(t as sim::tech::TypeId))
        }
    };
    // **`city` is the leader's own index, not this crate's.** The original
    // reads a slot's city as `cities[who].list[city]` (`produce_unit@006cb9e0`,
    // the `cities.field_0x10 + who * 0x1c` base), the leader's own list;
    // this crate's is the index into every player's cities. So ours is
    // compared as its rank among the cities this leader holds, in index
    // order — which is founding order until a city changes hands. Item 1326:
    // East Indies' 12581 read the one Small City as ours 1 against 0, and
    // the booking carried it as a parting.
    let own_city = |c: i32| -> i64 {
        usize::try_from(c)
            .ok()
            .and_then(|c| {
                built
                    .sim
                    .cities
                    .cities
                    .iter()
                    .enumerate()
                    .filter(|(_, x)| x.alive && usize::from(x.owner) == who)
                    .position(|(i, _)| i == c)
            })
            .map_or(i64::from(c), |k| k as i64)
    };
    for (i, m) in a.make_list.list.iter().enumerate() {
        for (k, v) in [
            ("t", ti(m.t)),
            ("val", i64::from(m.val)),
            ("escrow", i64::from(m.escrow)),
            ("city", own_city(m.city)),
            ("up", i64::from(m.up)),
            ("o", i64::from(m.o)),
            ("num", i64::from(m.num)),
            ("cat", i64::from(m.cat)),
            ("wx", i64::from(m.wx)),
            ("wy", i64::from(m.wy)),
        ] {
            out.push((fmt_dot_idx("MAKE", i, k), v));
        }
    }
    // **The per-type muster, whole** — `num_units` and `num_queued`, the
    // two 352-wide arrays the record prints under those names. Item 302:
    // `MAKE[7].val` is a function of `upgrade_units`' `owned`, which sums
    // `num_units` over a type's predecessor chain, and nothing here
    // compared either array. The dump's index is the record's own — the
    // array is keyed by `TypeIndex - BASE_UNITTYPES` and this crate's
    // record index is the same number (`UnitType::type_index`).
    let m = &built.sim.roster.muster[who];
    for (r, n) in m.by_type.iter().enumerate().take(MUSTER_WIDTH) {
        out.push((fmt_idx("num_units", r as i64), i64::from(*n)));
    }
    for (r, n) in m.queued_by_type.iter().enumerate().take(MUSTER_WIDTH) {
        out.push((fmt_idx("num_queued", r as i64), i64::from(*n)));
    }
    // **And the technologies' half of `num_queued`** (item 3969, Loop
    // 3957): the array is 806 wide and keyed by `TypeIndex`, so a queued
    // technology counts at its own `TypeIndex` too (`Build::clean_queue
    // @00620b60:75`–`:77` takes it off there). This crate keeps that count
    // in `PlayerTech::queued`, indexed by tree id, and the dump's key is
    // re-based on `BASE_UNITTYPES` as the units' is.
    for (id, n) in built.sim.tech[who].queued.iter().enumerate() {
        let t = loaded.type_index(id as sim::tech::TypeId);
        if t < crate::load::BASE_TECHTYPES {
            continue;
        }
        let r = t as usize - BASE_UNITTYPES;
        out.push((fmt_idx("num_queued", r as i64), i64::from(*n)));
    }
    // The ten sites, slot for slot.
    for (i, s) in a.sites.iter().enumerate() {
        for (k, v) in [
            ("wx", i64::from(s.wx)),
            ("wy", i64::from(s.wy)),
            ("val", i64::from(s.val)),
            ("reg", region(s.reg)),
            ("dist", i64::from(s.dist)),
            ("rank", i64::from(s.rank)),
        ] {
            out.push((fmt_dot_idx("SITE", i, k), v));
        }
    }
    // **The four epochs** (item 520): `epoch_get(scan)` prints
    // `LeaderData::epoch_get` once per line in `tech::Line`'s order, and
    // nothing read it until the commerce level was one of 11185's four
    // readings — `use_market` sums the first `max(1, epoch[Commerce])`
    // make slots (`docs/ECONOMY.md` §14).
    for (i, e) in built.sim.tech[who].epoch.iter().enumerate().take(4) {
        out.push((fmt_idx("epoch", i as i64), i64::from(*e)));
    }
    // **The three counters `gain_tech`'s step 2 writes beside the bit**
    // (item 883, `docs/GOLDEN.md` §35): `ages_get()`, `epochs_get()` and
    // `discovered_get()`, the encrypted block's `ages`, `epochs` and
    // `discovered` (`docs/TECH.md`, "Per-player state"). The bit itself
    // prints only at `LEADERS=9`; these print at 2, and a research's
    // finish moves one of them.
    let t = &built.sim.tech[who];
    out.push(("ages".to_string(), i64::from(t.ages)));
    out.push(("epochs".to_string(), i64::from(t.epochs)));
    out.push(("discovered".to_string(), i64::from(t.discovered)));
    // **And the two queued counters beside them** (item 3982, `docs/AI.md`
    // §414): `ages_queued` (`+0x67f4`) and `epochs_queued` (`+0x67f5`),
    // the bytes `Build::queue_up` raises for an age or an epoch and
    // `Build::unqueue` and `Build::clean_queue` take down.
    out.push(("ages_queued".to_string(), i64::from(t.ages_queued)));
    out.push(("epochs_queued".to_string(), i64::from(t.epochs_queued)));
    // **The government** (item 706): `LeaderData::gov`, the last one
    // `gain_tech` step 9 wrote, as the dump's `TypeIndex`. It sat on
    // [`UNMODELLED`] as "governments are not modelled" while
    // `PlayerTech::gov` was written; Great Lakes' 14982 is the frame the
    // original gains one.
    let gov = built.sim.tech[who].gov;
    out.push((
        "gov".to_string(),
        gov.map_or(-1, |t| i64::from(loaded.type_index(t))),
    ));
    // And the frame its patriot was born on (`Unit::init`'s stamp), which
    // is what keeps a Senate from training a second one.
    out.push((
        "gov_hero_frame".to_string(),
        built.sim.tech[who].gov_hero_frame,
    ));
    // **The rare masks and their count** (item 3255, `docs/AI.md` §257):
    // `rare` (`+0x6d98`), `rare_owned` (`+0x6dac`) and `rare_conquest`
    // (`+0x6dc0`, Conquer-the-World's, empty here), the three
    // `BitMask<44>`s `LeaderData::log_data@006e5110` prints after the goods
    // block, and `rares_collected`, the `int[44]` the same walk fills.
    // **Item 4162, the leaders line's step I** (`docs/LEADERS.md`, the
    // census): `att`, `Leader::calc_attrition`'s one store (§5, item
    // 4154); the lobby's `multi_diff` and `handicap` (§16); `misery`'s
    // constant 0 (§12.3); and `city_name`, `City::generate_name`'s count
    // (§1). The same values the leaders line emits.
    let p = who as sim::Player;
    for (k, v) in [
        (
            "att",
            built
                .sim
                .territory
                .players
                .get(who)
                .map_or(0, |s| s.strength),
        ),
        ("multi_diff", built.sim.leader_multi_diff(p)),
        ("handicap", built.sim.leader_handicap(p)),
        ("misery", built.sim.leader_misery(p)),
        // Item 4159's second residue: the count this frame's capped visits
        // made (§12.2), compared since; it was parsed and never read.
        ("pop_issues", built.sim.leader_pop_issues(p)),
        ("city_name", built.sim.leader_city_name(p)),
    ] {
        out.push((k.to_string(), i64::from(v)));
    }
    // `anti_att`, the single `Leader::calc_anti_attrition` recomputes (§6),
    // as the millionths its `%f` print shows.
    out.push((
        "anti_att".to_string(),
        millionths(built.sim.leader_anti_att(p)),
    ));
    // **Item 4167, the leaders line's step II** (`docs/LEADERS.md` §13,
    // §14): the fort and oil-well records' marks and the supply list's,
    // `senates_built`, `scholar_militia` and `Leader::track_queued`'s six
    // bins. The same values the leaders line emits.
    let s = &built.sim;
    for (k, v) in [
        ("fort_mark", s.leader_fort_mark(p)),
        ("oil_well_mark", s.leader_oil_well_mark(p)),
        ("supply_mark", s.leader_supply_mark(p)),
        ("senates_built", s.leader_senates_built(p)),
        ("scholar_militia", s.leader_scholar_militia(p)),
    ] {
        out.push((k.to_string(), i64::from(v)));
    }
    for k in sim::leaders::marks::ARMED_QUEUED {
        let v = s.leader_armed_queued(p, k).unwrap_or(0);
        out.push((k.to_string(), i64::from(v)));
    }
    // **Item 4176, step III** (`docs/LEADERS.md` §2, §4, §5, §15): the
    // damage path's leaves `log_data` prints — the three victim stamp rows
    // by attacker, the four counters, the three attrition stamps,
    // `ctw_hero_stamp`, `repair_stamp`, `missiles_used` and
    // `nukes_launched`. The same values the leaders line emits.
    for k in DAMAGE_PRINTED {
        let v = s.leader_tally_leaf(p, k).unwrap_or_default();
        if DAMAGE_ROWS.contains(&k) {
            for (i, x) in v.iter().enumerate() {
                out.push((fmt_idx(k, i as i64), *x));
            }
        } else {
            out.push((k.to_string(), v.first().copied().unwrap_or(0)));
        }
    }
    // **Item 4177, step IV** (`docs/LEADERS.md` §3): the thirteen combat
    // rates, every one printed. The same values the leaders line emits.
    for k in sim::leaders::rates::RATE_LEAVES {
        out.push((k.to_string(), s.leader_rate_leaf(p, k).unwrap_or(0)));
    }
    // **Item 4185, step V** (`docs/LEADERS.md` §10, §11): the end of the
    // game and the lost capital, every one printed. The same values the
    // leaders line emits.
    for k in sim::leaders::endgame::ENDGAME_LEAVES {
        out.push((k.to_string(), s.leader_endgame_leaf(p, k).unwrap_or(0)));
    }
    // **Item 4159, step VII-b1** (`docs/LEADERS.md` §7): the declaration's
    // `blacken`, and `dow` and `broke_alliance` by target; step VII-c's
    // `made_peace` by the other party. The same values the leaders line
    // emits.
    // Item 4298's `hire_stamp` and `hire_who` are on the line, and their
    // record rows are [`HELD_ROWS`]' (4159r18a), so they are not added here.
    for k in sim::leaders::declare::DECLARE_LEAVES
        .into_iter()
        .filter(|k| !k.starts_with("hire_"))
    {
        let v = s.leader_declare_leaf(p, k).unwrap_or_default();
        if DECLARE_ROWS.contains(&k) {
            for (i, x) in v.iter().enumerate() {
                out.push((fmt_idx(k, i as i64), *x));
            }
        } else {
            out.push((k.to_string(), v.first().copied().unwrap_or(0)));
        }
    }
    // **Item 4159, step VII-c** (`docs/LEADERS.md` §8.2): the deal records'
    // `treaty`, one per partner (`Diplomacy +8`), which the record prints in
    // its eight `DIPLOMACY` blocks. Past `LeaderData::walk_data`'s range, so
    // on no checksum line: `Leader::action_treaty` writes it into both
    // records and `Diplomacy::clear_all` resets it to −1.
    // Step VII-d's `agree` (`Diplomacy +0`), the commitment the found-short
    // arm withdraws both ways (`Leader::clear_agree`).
    let deal = s.leaders.tribute.get(p as usize);
    for i in 0..8 {
        let w = deal.and_then(|t| t.dip.get(i)).map_or(-1, |d| d.treaty);
        out.push((fmt_idx("dip.treaty", i as i64), i64::from(w)));
        let a = deal.and_then(|t| t.dip.get(i)).map_or(0, |d| d.agree);
        out.push((fmt_idx("dip.agree", i as i64), i64::from(a)));
    }
    // **Item 4159, step VII-b2** (`docs/LEADERS.md` §8, §9): the taunt's
    // answer's printed rows, and step VII-d's `counteroffer`. The same
    // values the leaders line emits.
    for k in TAUNT_ROWS.iter().chain(&DEAL_ROWS) {
        let v = s
            .leader_tribute_leaf(p, k)
            .or_else(|| s.leader_taunt_leaf(p, k))
            .unwrap_or_default();
        for (i, x) in v.iter().enumerate() {
            out.push((fmt_idx(k, i as i64), *x));
        }
    }
    // **Item 4159's eighteenth residue** ([`HELD_ROWS`]): the five printed
    // rows the leaders line still emits unheld, as the crate holds them —
    // `Declared` (`hire_who` −1 a slot, `Leader::init`'s) and `Tribute`.
    let d = s.leaders.declare.get(p as usize);
    let tr = s.leaders.tribute.get(p as usize);
    for k in HELD_ROWS {
        let v: Vec<i64> = match k {
            "good_deeds" => d.map_or(vec![0; 8], |d| d.good_deeds.map(i64::from).to_vec()),
            "hire_stamp" => d.map_or(vec![0; 8], |d| d.hire_stamp.to_vec()),
            "hire_who" => d.map_or(vec![-1; 8], |d| d.hire_who.map(i64::from).to_vec()),
            "tribute_demanded" => {
                tr.map_or(vec![0; 8], |t| t.tribute_demanded.map(i64::from).to_vec())
            }
            _ => tr.map_or(vec![0; RESOURCES], |t| t.tributes.map(i64::from).to_vec()),
        };
        for (i, x) in v.iter().enumerate() {
            out.push((fmt_idx(k, i as i64), *x));
        }
    }
    // **Item 4187, step VI** (`docs/LEADERS.md` §17–§20): `score`, the
    // one of its twelve `log_data` prints; `territory_high`;
    // `high_buildings[r]` by building record, the lineage root's
    // high-water count; `reg_terr[d]` by the dump's own region `d`; and
    // `tech`'s 806-bit mask, spell bits included, compared as its print.
    // The same values the leaders line emits.
    out.push((
        "score".to_string(),
        s.leader_score_leaf(p, "score").unwrap_or(0),
    ));
    out.push((
        "territory_high".to_string(),
        i64::from(s.territory.territory_high.get(who).copied().unwrap_or(0)),
    ));
    // `num_buildings[r]`, `high_buildings`' named input (§20.2), the
    // finished buildings of each record: the same values the line emits.
    let mut counts = [0i64; HIGH_BUILDINGS];
    for (_, b) in s
        .buildings
        .iter()
        .enumerate()
        .filter(|&(i, b)| b.owner == p && s.leader_counts_building(i))
    {
        if let Some(r) = b.ty.filter(|&r| r < HIGH_BUILDINGS) {
            counts[r] += 1;
        }
    }
    for (r, v) in counts.iter().enumerate() {
        out.push((fmt_idx("num_buildings", r as i64), *v));
    }
    for r in 0..HIGH_BUILDINGS {
        let v = s
            .cities
            .building_high
            .get(who)
            .and_then(|v| v.get(r))
            .map_or(0, |&n| i64::from(n as u16));
        out.push((fmt_idx("high_buildings", r as i64), v));
    }
    for d in 0..64i64 {
        let v = built
            .region_map
            .iter()
            .find(|(dr, _)| *dr == d)
            .map_or(0, |&(_, sr)| s.reg_terr(p, sr));
        out.push((fmt_idx("reg_terr", d), i64::from(v)));
    }
    out.push(("tech".to_string(), tech_mask_key(&s.leader_tech_bits(p))));
    out.push(("rare".to_string(), mask_text(l.rare)));
    out.push(("rare_owned".to_string(), mask_text(h.rare_owned)));
    out.push(("rare_conquest".to_string(), mask_text(0)));
    for i in 0..sim::economy::RARES {
        let v = h.rares_collected.get(i).copied().unwrap_or(0);
        out.push((fmt_idx("rares_collected", i as i64), i64::from(v)));
    }
    out
}

/// A `BitMask<44>` as `BitMask::log_data` prints it — each of its six
/// bytes in `%u`, no separator — read back as a number behind a leading
/// `1`, so a leading zero byte still counts. The text is not uniquely
/// decodable (`[0, 81, …]` and `[0, 8, 1, …]` print alike, `diff::build`'s
/// run80 note), so the two sides are compared in the printed form rather
/// than decoded.
fn mask_text(m: u64) -> i64 {
    let mut acc: i64 = 1;
    for &b in m.to_le_bytes().iter().take(6) {
        let mult = if b >= 100 {
            1000
        } else if b >= 10 {
            100
        } else {
            10
        };
        acc = match acc
            .checked_mul(mult)
            .and_then(|v| v.checked_add(i64::from(b)))
        {
            Some(v) => v,
            None => return i64::MIN,
        };
    }
    acc
}

/// `high_buildings`' width: the building records `0x19e..0x21f`.
const HIGH_BUILDINGS: usize = 129;

/// A printed mask's key: `BitMask::log_data`'s `bit_values` text — each
/// byte in `%u`, no separator — hashed (FNV-1a, 64 bits), since an 806-bit
/// print is three hundred digits and not uniquely decodable (`mask_text`'s
/// note). Both sides are compared in the printed form.
fn print_hash(text: &str) -> i64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in text.trim().bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h as i64
}

/// The crate's side of the `tech` mask's print: its 101 bytes from the set
/// `TypeIndex` bits, each in `%u`, then [`print_hash`].
pub(crate) fn tech_mask_key(bits: &[usize]) -> i64 {
    let mut bytes = [0u8; 101];
    for &i in bits.iter().filter(|&&i| i < 806) {
        bytes[i / 8] |= 1 << (i % 8);
    }
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut feed = |d: u8| {
        h ^= u64::from(b'0' + d);
        h = h.wrapping_mul(0x0100_0000_01b3);
    };
    for &b in &bytes {
        if b >= 100 {
            feed(b / 100);
            feed((b / 10) % 10);
            feed(b % 10);
        } else if b >= 10 {
            feed(b / 10);
            feed(b % 10);
        } else {
            feed(b);
        }
    }
    h as i64
}

/// A `%f` print — digits, a point, exactly six decimals — as its
/// millionths, the dump's side of [`millionths`]. Anything else is not a
/// print this reads.
fn print_millionths(text: &str) -> Option<i64> {
    let (neg, body) = match text.strip_prefix('-') {
        Some(b) => (true, b),
        None => (false, text),
    };
    let (whole, frac) = body.split_once('.')?;
    if frac.len() != 6 {
        return None;
    }
    let mut v: i64 = 0;
    for &b in whole.as_bytes().iter().chain(frac.as_bytes()) {
        let d = b.wrapping_sub(b'0');
        if d > 9 {
            return None;
        }
        v = v.checked_mul(10)?.checked_add(i64::from(d))?;
    }
    Some(if neg { -v } else { v })
}

/// A single's `%f` print as millionths: `m × 2^e × 10^6` rounded to the
/// nearest integer, a half away from zero (no single this record holds
/// lands on a half, `docs/LEADERS.md` §6.2's table). The crate's side of
/// [`print_millionths`], in integers.
pub(crate) fn millionths(bits: u32) -> i64 {
    let exp = ((bits >> 23) & 0xff) as i32;
    let frac = u128::from(bits & 0x7f_ffff);
    let (m, e) = if exp == 0 {
        (frac, -149)
    } else {
        (frac | 0x80_0000, exp - 150)
    };
    let scaled = m * 1_000_000;
    let mag = if e >= 0 {
        scaled << e.min(40)
    } else if -e >= 127 {
        0
    } else {
        let s = -e as u32;
        (scaled + (1u128 << (s - 1))) >> s
    };
    let v = i64::try_from(mag).unwrap_or(i64::MAX);
    if bits >> 31 == 1 { -v } else { v }
}

/// The dump's side of [`mask_text`]: the printed bytes behind the same `1`.
fn mask_theirs(text: &str) -> i64 {
    let s = text.trim();
    if s.is_empty() {
        return 1;
    }
    let mut acc: i64 = 1;
    for &b in s.as_bytes() {
        let d = b.wrapping_sub(b'0');
        if d > 9 {
            return i64::MIN;
        }
        acc = match acc
            .checked_mul(10)
            .and_then(|v| v.checked_add(i64::from(d)))
        {
            Some(v) => v,
            None => return i64::MIN,
        };
    }
    acc
}

/// The census's per-region arrays (`docs/AI.md` §2.3 step 8), by width:
/// the land arrays are `[64]`, indexed by the land region; `reg_active`,
/// `reg_combat` and `reg_attack` are `[127]`, indexed by any region; the
/// two sea arrays are `[63]`, indexed by the sea region less `0x3f` (run143
/// prints the navy's `reg_naval` at index 2 for the ocean, 65).
///
/// Item 592 read them: the peasant census parted on East Indies' 10576 by
/// its totals alone, `free_peasants` 2 against 1 and `xport_peasants` 1
/// against 2, and the totals cannot say which region or which citizen.
/// `reg_terr` is printed and not kept here (no writer); `reg_docks` is kept
/// and not printed.
pub(crate) const REGION_ARRAYS: &[(&str, usize, i64)] = &[
    ("reg_active", 127, 0),
    ("reg_combat", 127, 0),
    ("reg_attack", 127, 0),
    ("reg_naval", 63, 0x3f),
    ("reg_transports", 63, 0x3f),
    ("reg_defense", 64, 0),
    ("reg_attacked", 64, 0),
    ("reg_land", 64, 0),
    ("reg_peasants", 64, 0),
    ("reg_free_peasants", 64, 0),
    ("reg_xport_peasants", 64, 0),
    ("reg_gatherers", 64, 0),
    ("reg_gather_slots", 64, 0),
    ("reg_known_rares", 64, 0),
    ("reg_unpack_merch", 64, 0),
    ("reg_cities", 64, 0),
    ("reg_pop", 64, 0),
    ("strategy", 64, 0),
    ("reg_wars", 64, 0),
    ("reg_allies", 64, 0),
    ("reg_neutrals", 64, 0),
];

/// This crate's side of [`REGION_ARRAYS`], keyed `key[d]` by the **dump's**
/// region `d` (`Built::region_map` is the translation); a dump region this
/// crate has no region for reads 0, which is what a sweep leaves there.
pub(crate) fn region_rows(built: &Built, who: usize) -> Vec<Row> {
    let c = &built.sim.ai.ai[who].census;
    let mut out = Vec::new();
    for &(key, width, base) in REGION_ARRAYS {
        let ours: &[i32] = match key {
            "reg_active" => &c.reg_active,
            "reg_combat" => &c.reg_combat,
            "reg_attack" => &c.reg_attack,
            "reg_naval" => &c.reg_naval,
            "reg_transports" => &c.reg_transports,
            "reg_defense" => &c.reg_defense,
            "reg_attacked" => &c.reg_attacked,
            "reg_land" => &c.reg_land,
            "reg_peasants" => &c.reg_peasants,
            "reg_free_peasants" => &c.reg_free_peasants,
            "reg_xport_peasants" => &c.reg_xport_peasants,
            "reg_gatherers" => &c.reg_gatherers,
            "reg_gather_slots" => &c.reg_gather_slots,
            "reg_known_rares" => &c.reg_known_rares,
            "reg_unpack_merch" => &c.reg_unpack_merch,
            "reg_cities" => &c.reg_cities,
            "reg_pop" => &c.reg_pop,
            "strategy" => &c.strategy,
            "reg_wars" => &c.reg_wars,
            "reg_allies" => &c.reg_allies,
            "reg_neutrals" => &c.reg_neutrals,
            _ => unreachable!("{key} is in REGION_ARRAYS"),
        };
        for i in 0..width {
            let d = i as i64 + base;
            let v = built
                .region_map
                .iter()
                .find(|(dr, _)| *dr == d)
                .map_or(0, |(_, sr)| sim::ai::Census::reg(ours, *sr));
            out.push((fmt_idx(key, d), i64::from(v)));
        }
    }
    out
}

#[inline]
fn push_i64(out: &mut String, n: i64) {
    let mut mag = if n < 0 {
        out.push('-');
        n.unsigned_abs()
    } else {
        n as u64
    };
    let mut buf = [0u8; 20];
    let mut k = buf.len();
    loop {
        k -= 1;
        buf[k] = b'0' + (mag % 10) as u8;
        mag /= 10;
        if mag == 0 {
            break;
        }
    }
    for &b in &buf[k..] {
        out.push(b as char);
    }
}

#[inline]
fn fmt_idx(prefix: &str, idx: i64) -> String {
    let mut s = String::with_capacity(prefix.len() + 8);
    s.push_str(prefix);
    s.push('[');
    push_i64(&mut s, idx);
    s.push(']');
    s
}

#[inline]
fn fmt_good(prefix: &str, g: usize, name: &str) -> String {
    let mut s = String::with_capacity(prefix.len() + name.len() + 6);
    s.push_str(prefix);
    s.push('[');
    push_i64(&mut s, g as i64);
    s.push(':');
    s.push_str(name);
    s.push(']');
    s
}

#[inline]
fn fmt_dot_idx(prefix: &str, idx: usize, suffix: &str) -> String {
    let mut s = String::with_capacity(prefix.len() + suffix.len() + 6);
    s.push_str(prefix);
    s.push('[');
    push_i64(&mut s, idx as i64);
    s.push_str("].");
    s.push_str(suffix);
    s
}

#[inline]
fn scan_key<'a>(buf: &'a mut String, key: &str) -> &'a str {
    buf.clear();
    buf.push_str(key);
    buf.push_str("[scan]");
    buf.as_str()
}

#[inline]
fn parse_or_min(v: &str) -> i64 {
    crate::gamelog::parse_i64_fast(v).unwrap_or(i64::MIN)
}

/// The dump's side of [`region_rows`] for one `LEADERDATA` block.
pub(crate) fn region_theirs(block: &Block<'_>) -> std::collections::BTreeMap<String, i64> {
    let mut out = std::collections::BTreeMap::new();
    let fields = block.indexed_fields();
    let mut key_buf = String::with_capacity(32);
    for &(key, width, base) in REGION_ARRAYS {
        let v = fields.all(scan_key(&mut key_buf, key));
        for (i, x) in v.iter().enumerate().take(width) {
            let d = i as i64 + base;
            out.insert(fmt_idx(key, d), parse_or_min(x));
        }
    }
    out
}

/// The dump's side of [`rows`] for one `LEADERDATA` block: the same keys,
/// read off the record. A key the block does not carry is absent, which is
/// what keeps a thinner capture from reading as a page of divergences.
pub(crate) fn theirs(block: &Block<'_>) -> std::collections::BTreeMap<String, i64> {
    let mut out = std::collections::BTreeMap::new();
    let fields = block.indexed_fields();
    let mut key_buf = String::with_capacity(48);
    // The per-good rows: nine keys repeated once per good in the encrypted
    // block, and the `[scan]` arrays after it.
    for key in [
        "bucket",
        "leftover",
        "resource_cap",
        "over_cap",
        "resources",
        "income",
        "rate",
    ] {
        let v = fields.all(key);
        // `resource_cap` is printed a seventh time after the six goods
        // (the block's own trailer); only the first six are the goods.
        for (g, name) in GOODS.iter().enumerate() {
            if let Some(x) = v.get(g) {
                out.insert(fmt_good(key, g, name), parse_or_min(x));
            }
        }
    }
    for key in [
        "escrow",
        "escrow_rate",
        "econ",
        "gather_slots",
        "filled_gather_slots",
        "bonus_cap",
    ] {
        let v = fields.all(scan_key(&mut key_buf, key));
        for (g, name) in GOODS.iter().enumerate() {
            if let Some(x) = v.get(g) {
                out.insert(fmt_good(key, g, name), parse_or_min(x));
            }
        }
    }
    // **`gather_slots_high` is twelve entries and it is `[6][2]`**, not
    // six: run84's block 7000 prints `10 10 12 12 1 1 0 0 0 0 0 0`
    // against a `gather_slots` of `10 12 1 0 0 0`, so the good's own
    // high-water mark is at stride two and the six-in-a-row reading
    // reported five of the six goods as divergences on every frame.
    for key in [
        "diplos",
        "treaties",
        "agendas",
        "aggression",
        "strong",
        "weak",
    ] {
        for (i, x) in fields
            .all(scan_key(&mut key_buf, key))
            .iter()
            .enumerate()
            .take(8)
        {
            out.insert(fmt_idx(key, i as i64), parse_or_min(x));
        }
    }
    if let Some(x) = fields.get("got_diplo_message") {
        out.insert("got_diplo_message".to_string(), parse_or_min(x));
    }
    for (i, x) in fields.all("epoch_get(scan)").iter().enumerate().take(4) {
        out.insert(fmt_idx("epoch", i as i64), parse_or_min(x));
    }
    for (key, name) in [
        ("ages_get()", "ages"),
        ("epochs_get()", "epochs"),
        ("discovered_get()", "discovered"),
    ] {
        if let Some(x) = fields.get(key) {
            out.insert(name.to_string(), parse_or_min(x));
        }
    }
    let v = fields.all("gather_slots_high[scan]");
    for (g, name) in GOODS.iter().enumerate() {
        if let Some(x) = v.get(g * 2) {
            out.insert(fmt_good("gather_slots_high", g, name), parse_or_min(x));
        }
    }
    for key in [
        "production_step",
        "prod_script_run",
        "script_step",
        "worst_good",
        "best_good",
        "shortages",
        "wonder_mod",
        "ground_mod",
        "air_mod",
        "sea_mod",
        "infra_mod",
        "defense_mod",
        "effective_pop",
        "gather_stamp",
        "flock_stamp",
        "tech_frame",
        "gov",
        "gov_hero_frame",
        "frame_attacked",
        "attacked_by",
        "popwin_stamp",
        "popwin_timer",
        "active",
        "control",
        "pop_cap",
        "combat",
        "siege",
        "non_siege",
        "sea_combat",
        "defense",
        "attack",
        "naval",
        "transports",
        "peasants",
        "scholars",
        "caras",
        "merchants",
        "scouts",
        "fighters",
        "bombers",
        "cruise",
        "nuke",
        "pop",
        "free_peasants",
        "xport_peasants",
        "gatherers",
        "attacked",
        "full_cities",
        "home_reg",
        "my_team_terr",
        "other_team_terr",
        "min_other_team_terr",
        "wars",
        "allies",
        "active_wars",
        "active_wars_with",
        "ally_mask",
        "peasants_garr",
        "stable_garr",
        "scout_garr",
        "barracks_garr",
        "retargets",
        "peasant_high",
        "scholar_high",
        "merchant_high",
        "caravan_high",
        "village_num",
        "wonder_mark",
        "territory",
        "city_num",
        "known_rares",
        "ages_queued",
        "epochs_queued",
        // Item 4162, the leaders line's step I (`docs/LEADERS.md`'s census):
        // `att` (§5), `pop_issues` and `misery` (§12), `city_name` (§1),
        // and the lobby's `handicap` and `multi_diff` (§16).
        "att",
        "pop_issues",
        "misery",
        "city_name",
        "handicap",
        "multi_diff",
        // Item 4167, step II (`docs/LEADERS.md` §13, §14): the three marks
        // `log_data` prints, `senates_built`, `scholar_militia` and the six
        // queued bins.
        "fort_mark",
        "oil_well_mark",
        "supply_mark",
        "senates_built",
        "scholar_militia",
        "barracks_queued",
        "stable_queued",
        "factory_queued",
        "combat_queued",
        "dock_queued",
        "air_queued",
        // Item 4176, step III (`docs/LEADERS.md` §2, §4, §5, §15): the
        // damage path's scalars `log_data` prints.
        "attrition_stamp",
        "attrition_stamp2",
        "attrition_stamp3",
        "ctw_hero_stamp",
        "repair_stamp",
        "missiles_used",
        "units_killed",
        "units_lost",
        "buildings_razed",
        "buildings_lost",
        "nukes_launched",
        // Item 4187, step VI (`docs/LEADERS.md` §18, §20): `score` and
        // `territory_high`.
        "score",
        "territory_high",
    ]
    .into_iter()
    // Item 4177, step IV (`docs/LEADERS.md` §3): the thirteen combat rates.
    .chain(sim::leaders::rates::RATE_LEAVES)
    // Item 4185, step V (`docs/LEADERS.md` §10, §11): the end of the game
    // and the lost capital.
    .chain(sim::leaders::endgame::ENDGAME_LEAVES)
    // Item 4159, step VII-b1 (`docs/LEADERS.md` §7): `blacken`.
    .chain(["blacken"])
    {
        if let Some(x) = fields.get(key).and_then(crate::gamelog::parse_i64_fast) {
            out.insert(key.to_string(), x);
        }
    }
    // The three victim stamp rows (§4), eight `[scan]` lines each, by
    // attacker.
    for key in DAMAGE_ROWS {
        for (i, x) in fields
            .all(scan_key(&mut key_buf, key))
            .iter()
            .enumerate()
            .take(8)
        {
            out.insert(fmt_idx(key, i as i64), parse_or_min(x));
        }
    }
    // The declaration's two rows and `made_peace` (§7), eight `[scan]`
    // lines each, by target; the taunt's answer's four (§8, §9); and the
    // counteroffer (§8); and the five still held out (item 4159's
    // eighteenth residue).
    for key in DECLARE_ROWS
        .iter()
        .chain(&TAUNT_ROWS)
        .chain(&DEAL_ROWS)
        .chain(&HELD_ROWS)
    {
        for (i, x) in fields
            .all(scan_key(&mut key_buf, key))
            .iter()
            .enumerate()
            .take(8)
        {
            out.insert(fmt_idx(key, i as i64), parse_or_min(x));
        }
    }
    // The deal records' `treaty` (§8.2, item 4159's step VII-c) and
    // `agree` (step VII-d), one per `DIPLOMACY` block, by partner.
    for (i, d) in block.kids("DIPLOMACY").take(8).enumerate() {
        if let Some(x) = d.int("treaty") {
            out.insert(fmt_idx("dip.treaty", i as i64), x);
        }
        if let Some(x) = d.int("agree") {
            out.insert(fmt_idx("dip.agree", i as i64), x);
        }
    }
    // `anti_att` is the record's one float: `log_data` prints it `%f`, six
    // decimals, and it is read as those millionths ([`millionths`] is this
    // crate's side of the same print).
    if let Some(x) = fields
        .get("anti_att")
        .and_then(|v| print_millionths(v.trim()))
    {
        out.insert("anti_att".to_string(), x);
    }
    // **The per-type muster, whole — and the two arrays are keyed
    // differently.** `num_units` is 352 wide and its index 0 is
    // `BASE_UNITTYPES`; `num_queued` is **806** wide and its index 0 is
    // `TypeIndex` 0, so the same Hoplite sits at 82 in one and 132 in the
    // other. Reading both as record-keyed reported every queued type as a
    // divergence at two indices at once, which is how the offset was
    // found (item 302). Both are re-keyed to this crate's record here.
    for (r, x) in fields.all("num_units[scan]").iter().enumerate() {
        out.insert(fmt_idx("num_units", r as i64), parse_or_min(x));
    }
    for (i, x) in fields.all("num_queued[scan]").iter().enumerate() {
        if let Some(r) = i.checked_sub(BASE_UNITTYPES) {
            out.insert(fmt_idx("num_queued", r as i64), parse_or_min(x));
        }
    }
    let v = fields.all("tech_cat_frame[scan]");
    for (i, x) in v.iter().enumerate().take(4) {
        out.insert(fmt_idx("tech_cat_frame", i as i64), parse_or_min(x));
    }
    if let Some(p) = block.kid("PERSONALITY") {
        let pf = p.indexed_fields();
        for k in [
            "rush",
            "cities",
            "upgrades",
            "arms",
            "army",
            "army_size",
            "raid",
            "invade",
            "target",
            "strategy",
            "raze",
            "spells",
            "forts",
            "nukes",
            "air",
            "naval",
            "market",
            "scouts",
            "civilians",
            "early_army",
            "friendly_human",
            "alliance_human",
            "friendly_ai",
            "alliance_ai",
        ] {
            if let Some(x) = pf.get(k).and_then(crate::gamelog::parse_i64_fast) {
                let mut s = String::with_capacity(12 + k.len());
                s.push_str("PERSONALITY.");
                s.push_str(k);
                out.insert(s, x);
            }
        }
    }
    for (i, m) in block.make_list().iter().enumerate().take(11) {
        for (k, v) in [
            ("t", m.t),
            ("val", m.val),
            ("escrow", m.escrow),
            ("city", m.city),
            ("up", m.up),
            ("o", m.o),
            ("num", m.num),
            ("cat", m.cat),
            ("wx", m.wx),
            ("wy", m.wy),
        ] {
            out.insert(fmt_dot_idx("MAKE", i, k), v);
        }
    }
    for (i, s) in block.kids("SITE").enumerate().take(10) {
        for k in ["wx", "wy", "val", "reg", "dist", "rank"] {
            if let Some(x) = s.int(k) {
                out.insert(fmt_dot_idx("SITE", i, k), x);
            }
        }
    }
    // The three 44-bit masks are the first three `bits 44` triples the
    // record prints (`rare`, `rare_owned`, `rare_conquest`, in
    // `log_data`'s order); the 806-, 17- and 24-bit masks after them are
    // the tech and conquest masks, read here and not compared. `bits` and
    // `bit_values` pair one to one; `size` is not paired, since the record
    // prints other `size` lines, and stays unread.
    // Item 4187, step VI (`docs/LEADERS.md` §20): `num_buildings[scan]`
    // and `high_buildings[scan]` by building record, `reg_terr[scan]` by the
    // dump's region.
    for (r, x) in fields
        .all("num_buildings[scan]")
        .iter()
        .enumerate()
        .take(HIGH_BUILDINGS)
    {
        out.insert(fmt_idx("num_buildings", r as i64), parse_or_min(x));
    }
    for (r, x) in fields
        .all("high_buildings[scan]")
        .iter()
        .enumerate()
        .take(HIGH_BUILDINGS)
    {
        out.insert(fmt_idx("high_buildings", r as i64), parse_or_min(x));
    }
    for (d, x) in fields.all("reg_terr[scan]").iter().enumerate().take(64) {
        out.insert(fmt_idx("reg_terr", d as i64), parse_or_min(x));
    }
    let (bits, values) = (fields.all("bits"), fields.all("bit_values"));
    // `tech`, the first 806-bit mask `log_data` prints (§17), as its print.
    if let Some((_, v)) = bits
        .iter()
        .zip(values.iter())
        .find(|(b, _)| b.trim() == "806")
    {
        out.insert("tech".to_string(), print_hash(v));
    }
    let rare44: Vec<_> = bits
        .iter()
        .zip(values.iter())
        .filter(|(b, _)| b.trim() == "44")
        .map(|(_, v)| mask_theirs(v))
        .collect();
    for (k, v) in ["rare", "rare_owned", "rare_conquest"].iter().zip(rare44) {
        out.insert((*k).to_string(), v);
    }
    for (i, x) in fields
        .all("rares_collected[scan]")
        .iter()
        .enumerate()
        .take(sim::economy::RARES)
    {
        out.insert(fmt_idx("rares_collected", i as i64), parse_or_min(x));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{rows, theirs};
    use crate::diff::setup::{Built, borrow_from_siblings, build_sim};
    use crate::diff::testkit::{replay_initial, with_sibling_initials};
    use crate::gamelog::Log;
    use crate::testenv::{dump, install};
    use sim::Tuning;

    /// Great Lakes' game, stood up from run53's start dump and ticked to
    /// `last`, keeping this crate's whole leader record for both players
    /// on every frame from `first`.
    type Kept = std::collections::BTreeMap<(i64, usize), Vec<(String, i64)>>;

    fn great_lakes(first: i64, last: i64) -> Option<(Kept, Built)> {
        let inst = install()?;
        let state = dump("gamelog-run53-greatlakes-24k-trace.txt").or_else(|| {
            eprintln!("skipping: no run53 capture (set RON_GAMELOG_DIR)");
            None
        })?;
        let loaded = crate::load::load(&inst).unwrap();
        // Only construction borrows capture data. Keep sibling observations,
        // not their whole text, and release all inputs before ticking.
        let mut built = with_sibling_initials(|refs| {
            let text = crate::capture::read(&state);
            let log = Log::parse(&text);
            let mut init = replay_initial(&log).unwrap();
            borrow_from_siblings(&mut init, refs);
            build_sim(&loaded, &init, Tuning::RON)
        });
        let mut kept = std::collections::BTreeMap::new();
        for n in 1..=last {
            built.tick();
            if n < first {
                continue;
            }
            for who in 0..2usize {
                kept.insert((n, who), rows(&loaded, &built, who));
            }
        }
        Some((kept, built))
    }

    /// **Every Merchant slot the original's make list holds, beside this
    /// crate's** (item 327, `docs/AI.md` §55). `create_units`' merchant arm
    /// was dead here until `plan_strategy`'s step 9 gave `reg_known_rares`
    /// a writer; the original has offered a Merchant since before 7514.
    /// For every `LEADERDATA who 1` block in every Great Lakes capture that
    /// prints the make list, the multiset of the original's Merchant slots
    /// (`t 61`: `val`, `escrow`, `cat`, `num`) is compared with this
    /// crate's on the same block — **by content, never by slot index**,
    /// since a slot's index moves with everything ranked above it. The
    /// emptied re-offer slot (`t −1`) is `make_me`'s and is compared by
    /// the windows' own residues.
    #[test]
    fn the_merchant_slots_are_the_original_s_own() {
        const MERCHANT: i64 = 61;
        const FILES: [&str; 9] = [
            "gamelog-run84-greatlakes-makelist.txt",
            "gamelog-run91-greatlakes-wordledger.txt",
            "gamelog-run107-greatlakes-wordledger2.txt",
            "gamelog-run115-greatlakes-firstcontact.txt",
            "gamelog-run19-window-8174-8192.txt",
            "gamelog-run111-greatlakes-makeword.txt",
            "gamelog-run100-greatlakes-valuewindow2.txt",
            "gamelog-run117-greatlakes-makeword2.txt",
            "gamelog-run123-greatlakes-marketword.txt",
        ];
        type Slot = (i64, i64, i64, i64);
        fn merchants(m: &std::collections::BTreeMap<String, i64>) -> Vec<Slot> {
            let mut v: Vec<Slot> = (0..11)
                .filter(|i| m.get(&format!("MAKE[{i}].t")) == Some(&MERCHANT))
                .map(|i| {
                    let g = |k: &str| {
                        m.get(&format!("MAKE[{i}].{k}"))
                            .copied()
                            .unwrap_or(i64::MIN)
                    };
                    (g("val"), g("escrow"), g("cat"), g("num"))
                })
                .collect();
            v.sort_unstable();
            v
        }
        // The original's side, file by file, keeping only the blocks
        // that print a make list: frame -> Merchant slots.
        let mut want: std::collections::BTreeMap<i64, Vec<Slot>> = Default::default();
        let mut files = 0;
        for f in FILES {
            let Some(path) = dump(f) else { continue };
            files += 1;
            let mut source = crate::capture::indexed::IndexedCapture::open(&path).unwrap();
            let frame_count = source.frames().len();
            for i in 0..frame_count {
                let text = source.read_frame_and_siblings(i).unwrap();
                let log = Log::parse(&text);
                for (n, b) in log.frames() {
                    let b = b.kid("FULL DUMP").unwrap_or(b);
                    let Some(l) = b.kids("LEADERDATA").find(|l| l.int("who") == Some(1)) else {
                        continue;
                    };
                    let t = theirs(&l);
                    if !t.contains_key("MAKE[0].t") {
                        continue;
                    }
                    want.entry(n).or_insert_with(|| merchants(&t));
                }
            }
            source.validate().unwrap();
        }
        if files == 0 {
            eprintln!("skipping: no Great Lakes leader capture (set RON_GAMELOG_DIR)");
            return;
        }
        let Some(inst) = install() else { return };
        let loaded = crate::load::load(&inst).unwrap();
        let state = dump("gamelog-run53-greatlakes-24k-trace.txt").expect("run53");
        let mut built = with_sibling_initials(|refs| {
            let mut source = crate::capture::indexed::IndexedCapture::open(&state).unwrap();
            let text = source.read_replay_setup().unwrap();
            let log = Log::parse(&text);
            let mut init = log.replay_initial().unwrap();
            borrow_from_siblings(&mut init, refs);
            build_sim(&loaded, &init, Tuning::RON)
        });
        let last = *want.keys().last().unwrap();
        let (mut blocks, mut rows_theirs, mut agree) = (0usize, 0usize, 0usize);
        let mut first_theirs: Option<(i64, Slot)> = None;
        let mut parts: Vec<(i64, Vec<Slot>, Vec<Slot>)> = Vec::new();
        for n in 1..=last {
            built.tick();
            let Some(w) = want.get(&n) else { continue };
            let mine = merchants(&rows(&loaded, &built, 1).into_iter().collect());
            blocks += 1;
            rows_theirs += w.len();
            if first_theirs.is_none() && !w.is_empty() {
                first_theirs = Some((n, w[0]));
            }
            if mine == *w {
                agree += 1;
            } else {
                parts.push((n, mine, w.clone()));
            }
        }
        eprintln!(
            "merchant slots: {files} files, {blocks} blocks, {rows_theirs} of the original's \
             Merchant rows, {agree} blocks agree; first Merchant {first_theirs:?}"
        );
        for (n, m, w) in parts.iter().take(40) {
            eprintln!("  {n}: ours {m:?} theirs {w:?}");
        }
        assert_eq!(
            parts.len(),
            MERCHANT_PARTS,
            "blocks whose Merchant slots part"
        );
        assert_eq!(
            files,
            FILES.len(),
            "all named merchant captures are present"
        );
        assert_eq!(blocks, 1_305, "every make-list block was retained");
        assert_eq!(
            rows_theirs, 1_173,
            "every original Merchant slot was retained"
        );
        assert_eq!(agree, blocks, "all merchant-slot multisets agree");
    }

    /// The blocks [`the_merchant_slots_are_the_original_s_own`] still
    /// finds parting — none, on 1,305 blocks and 1,173 of the original's
    /// Merchant rows. Made to fail on purpose by zeroing the sum
    /// `calc_gather` writes, which kills the arm: **835** blocks part.
    const MERCHANT_PARTS: usize = 0;

    /// **The AI's own dump, read forwards** (DECISIONS 41 §6, parked 367,
    /// built by the seventh pass; `docs/AI.md` §52). run114 is run111's
    /// window with `RON_LEADER_PROBE`: `Leader::create_units` brackets a
    /// frame's unit offers and `MakeList::make_me` is each offer with its
    /// value, city and category — the record the original never prints.
    /// Item 432 recovered the four offers of Great Lakes 9380 by replaying
    /// block 9380's list into block 9381's; here they are read off the
    /// proxy, so the reconstruction is the **prediction**. This crate's
    /// offers on the same frame are the residue, pinned in no direction —
    /// `OURS_ON_9380` is what item 438 measured: the Scholar at 45,568 in
    /// both cities and no Merchant at all.
    #[test]
    fn run114_s_offers_are_the_original_s_own() {
        use crate::trace::call_site::{LEADER_CREATE_UNITS, LEADER_MAKE_ME, LEADER_MAKE_THIS};
        let Some(tr) = crate::diff::testkit::trace("rontrace-run114.log") else {
            eprintln!("skipping: no rontrace-run114.log (set RON_GAMELOG_DIR)");
            return;
        };
        assert_eq!(
            tr.site_va(LEADER_MAKE_ME),
            Some(0x006c_9be0),
            "site 9 is MakeList::make_me in a RON_LEADER_PROBE log; the log says {:?}",
            tr.proxied
        );
        assert_eq!(tr.site_va(LEADER_CREATE_UNITS), Some(0x006c_40a0));
        assert_eq!(tr.site_va(LEADER_MAKE_THIS), Some(0x006c_94f0));
        // `(t, val, city, cat)` of every offer nested in a `create_units`
        // bracket, by frame. `args` is a0..a3 then a4..a6: t, val, escrow,
        // cat, city, up, p7 — `num` is the eighth and the record drops it.
        let mut theirs: std::collections::BTreeMap<i64, Vec<(i32, i32, i32, i32)>> =
            Default::default();
        for c in tr
            .calls
            .iter()
            .filter(|c| c.site == LEADER_MAKE_ME && c.depth >= 1)
        {
            theirs
                .entry(c.frame)
                .or_default()
                .push((c.args[0], c.args[1], c.args[4], c.args[3]));
        }
        assert_eq!(
            theirs.keys().copied().collect::<Vec<_>>(),
            vec![9380],
            "the window's unit offers are on the re-offer frame alone: {theirs:?}"
        );
        // Item 432's reconstruction, in the order the proxy printed on its
        // first run: the four values held exactly, and the city-0 pair came
        // **Scholar then Merchant**, the reverse of what 432 wrote — and
        // both orders replay to block 9381 (`run111_s_block_9381_list_is_
        // make_me_s_from_four_offers`), so the order clause was the one
        // thing the reconstruction had no evidence for.
        const MEASURED: [(i32, i32, i32, i32); 4] = [
            (52, 4_891_136, 0, 4),
            (61, 869_565, 0, 4),
            (50, 234_782, 1, 5),
            (52, 5_755_741, 1, 4),
        ];
        assert_eq!(
            theirs[&9380],
            MEASURED.to_vec(),
            "the original's unit offers on 9380, off the proxy: (t, val, city, cat)"
        );
        // The purchase: `make_this` once in the window, on the make frame.
        let bought: Vec<(i64, i32, i32)> = tr
            .calls
            .iter()
            .filter(|c| c.site == LEADER_MAKE_THIS)
            .map(|c| (c.frame, c.args[0], c.ret))
            .collect();
        assert_eq!(
            bought.len(),
            1,
            "one purchase in the window, on 9382 (frame, slot, answer): {bought:?}"
        );
        assert_eq!(bought[0].0, 9382, "the purchase frame: {bought:?}");
        // Ours, the same frame, off the recorder `create_units` fills.
        // Block n is the state after n − 1 ticks, so 9380's offers stand
        // after the 9381st tick; the recorder's own stamp says so.
        let Some((_, built)) = great_lakes(9381, 9381) else {
            return;
        };
        assert_eq!(
            built.sim.ai.ai[1].unit_offers_frame, 9380,
            "the recorder's frame"
        );
        let ours: Vec<(i32, i32, i32, i32)> = built.sim.ai.ai[1]
            .unit_offers
            .iter()
            .map(|m| (m.t, m.val, m.city, m.cat))
            .collect();
        // `city` here is this crate's index into `cities`, where the
        // original's is the leader's own numbering — one apart on this
        // game, and run111's comparison keys on the slot's type for the
        // same reason. **Item 442 confirmed the offset by value rather
        // than by assumption**: our city 1 now carries 4,891,136, which
        // is the number the original attributes to *its* city 0, and our
        // city 2 carries its city 1's 5,755,741. Two independent values
        // agreeing across the shift is what an index comparison alone
        // could never have said.
        //
        // **Both Scholars are the original's own, to the unit** (§53):
        // `k` is 6 and 3 through the corrected `count_gather_slots`, and
        // the arm's third `if` is independent, so `filled < total * 2 / 3`
        // takes ×60 ×10 ×5. **And the Merchant is offered** (item 327,
        // `docs/AI.md` §55): `plan_strategy`'s step 9 gives
        // `reg_known_rares` its writer and `calc_gather` sums it, so the
        // arm that was dead since §50.1 offers the original's 869,565 in
        // the original's position — which closes parked (450).
        const OURS_ON_9380: [(i32, i32, i32, i32); 4] = [
            (52, 4_891_136, 1, 4),
            (61, 869_565, 1, 4),
            (50, 234_782, 2, 5),
            (52, 5_755_741, 2, 4),
        ];
        assert_eq!(
            ours,
            OURS_ON_9380.to_vec(),
            "this crate's unit offers on 9380 — the Scholars and the Merchant are MEASURED's own"
        );
        // The Merchant against the original's own row, not a literal: the
        // same type, value and category, and the city one apart as §53.2
        // confirmed by value.
        let merchant = |v: &[(i32, i32, i32, i32)]| v.iter().find(|(t, ..)| *t == 61).copied();
        let theirs_m = merchant(&MEASURED).map(|(t, v, c, k)| (t, v, c + 1, k));
        assert_eq!(
            merchant(&ours),
            theirs_m,
            "the Merchant offer on 9380 is the original's, across the city shift"
        );
        // The values, not merely the count: every Scholar this crate
        // offers on the frame is one the original offered, and the pairing
        // is the city shift above. Made to fail on purpose by reading the
        // third multiply as an `else if`, which returns 36,000,000 and
        // 18,000,000 into the tail and clamps both to 9,999,999.
        let their_scholars: Vec<i32> = MEASURED
            .iter()
            .filter(|(t, ..)| *t == 52)
            .map(|(_, v, ..)| *v)
            .collect();
        let our_scholars: Vec<i32> = ours
            .iter()
            .filter(|(t, ..)| *t == 52)
            .map(|(_, v, ..)| *v)
            .collect();
        assert_eq!(
            our_scholars, their_scholars,
            "the two Scholar values agree with the original's, in the original's own order"
        );
    }

    /// **`active` is the muster's cardinality, and that is what item 303
    /// established.** It reads like a census counter — it is
    /// `LeaderData+0x93c`, the sweep zeroes it and counts into it
    /// (`Leader::plan_strategy@006b9620:127,508`), and the record prints it
    /// among the unit classes — and it is not one. Its live writers are
    /// `Unit::set_type@00612fa0:74,284`, which moves `num_units`, `control`
    /// and `active` in one guarded block in each direction, and
    /// `Objects::init_unit@0065e0c0:92,174`, which undoes all three when
    /// the new unit turns out to be a squad follower. So the original's
    /// `active` equals the sum of its own `num_units` on **every** block,
    /// not only on the frames its sweep runs — which is why modelling the
    /// recount alone left this crate a stale snapshot, 31 against 32 for
    /// 62 of run91's 86 blocks. `docs/AI.md` §37.
    ///
    /// Called from both windows' loops: 332 blocks. Made to fail on
    /// purpose by summing `num_queued` instead.
    fn active_is_the_muster_summed(
        t: &std::collections::BTreeMap<String, i64>,
        n: i64,
        who: usize,
    ) {
        let sum: i64 = t
            .iter()
            .filter(|(k, _)| k.starts_with("num_units["))
            .map(|(_, v)| *v)
            .sum();
        assert_eq!(
            t["active"], sum,
            "block {n}, leader {who}: the original's `active` is not its own \
             per-type muster summed"
        );
    }

    /// **The leader record, whole, over run84's window** — item 290.
    ///
    /// Until this, six of the record's ~250 fields were compared over a
    /// window and the rest of it on no capture at all past frame 1
    /// (`run9_s_frame_1_leader_record_is_the_census_after_the_sweep`).
    /// The record carries the AI's stockpile, its census, its personality
    /// and its ten sites, and Great Lakes' word at 7585 is a *value* in it
    /// (`docs/AI.md` §32) — so what a window of it says is the whole of
    /// what that word is waiting on.
    #[test]
    fn run84_s_window_is_the_original_s_whole_leader_record() {
        const FIRST: i64 = 6950;
        const LAST: i64 = 7029;
        let Some(path) = dump("gamelog-run84-greatlakes-makelist.txt") else {
            eprintln!("skipping: no run84 capture (set RON_GAMELOG_DIR)");
            return;
        };
        let Some((ours, _)) = great_lakes(FIRST, LAST) else {
            return;
        };
        let wtext = crate::capture::read(&path);
        let wlog = Log::parse(&wtext);
        let mut compared = 0usize;
        let mut blocks = 0usize;
        let mut missing: std::collections::BTreeSet<String> = Default::default();
        let mut residue: std::collections::BTreeMap<(usize, String), (usize, i64, i64, i64)> =
            Default::default();
        for n in FIRST..=LAST {
            for who in 0..2usize {
                let Some(block) = wlog.leader_block(n, who as i64) else {
                    continue;
                };
                blocks += 1;
                let t = theirs(&block);
                active_is_the_muster_summed(&t, n, who);
                for (k, mine) in &ours[&(n, who)] {
                    let Some(&yours) = t.get(k) else {
                        missing.insert(k.clone());
                        continue;
                    };
                    compared += 1;
                    if *mine != yours {
                        let e = residue
                            .entry((who, k.clone()))
                            .or_insert((0, *mine, yours, n));
                        e.0 += 1;
                    }
                }
            }
        }
        eprintln!("run84 [{FIRST}, {LAST}]: {blocks} blocks, {compared} field-frames");
        if !missing.is_empty() {
            eprintln!("  the record does not carry: {missing:?}");
        }
        for ((who, k), (n, o, t, first)) in &residue {
            eprintln!("  {who}/{k}: {n} frames, ours {o} theirs {t} on {first}");
        }
        assert_eq!(blocks, 160, "eighty frames, two leaders");
        // [`UNMODELLED`] and [`rows`] are two halves of one statement and
        // may not overlap: a key in both would claim the field is compared
        // and not compared at once. `wonder_mark` was in both for an hour.
        let keys: std::collections::BTreeSet<&str> = ours[&(FIRST, 1)]
            .iter()
            .map(|(k, _)| k.split(['[', '.']).next().unwrap())
            .collect();
        let clash: Vec<&str> = super::UNMODELLED
            .iter()
            .map(|(k, _)| *k)
            .filter(|k| keys.contains(k))
            .collect();
        assert!(clash.is_empty(), "UNMODELLED and rows both carry {clash:?}");
        assert_eq!(
            compared,
            // item 3255: +47 keys a leader (the rare masks and `rares_collected`).
            // item 3964: +5 keys a leader (`retargets` and the four garrison counts).
            // item 3969: +85 keys a leader block (the technologies' `num_queued`).
            // item 3982: +2 keys a leader block (`ages_queued`, `epochs_queued`).
            // item 4162: 193_760 -> 194_720, +6 keys a leader block (`att`, `anti_att`, `multi_diff`, `handicap`, `misery`, `city_name`).
            // item 4167: 194_720 -> 196_480, +11 keys a leader block (the three marks, `senates_built`, `scholar_militia`, the six `*_queued`).
            // item 4176: 196_480 -> 202_080, +35 keys a leader block (the damage path's fourteen printed leaves, the three stamp rows as eight cells each).
            // item 4177: 202_080 -> 204_160, +13 keys a leader block (the thirteen combat rates).
            // item 4185: 204_160 -> 205_600, +9 keys a leader block (the end of the game's six and the lost capital's three).
            // item 4187: 205_600 -> 257_600, +325 keys a leader block (`score`, `territory_high`, `tech`, `num_buildings[·]`, `high_buildings[·]`, `reg_terr[·]`).
            // item 4159 VII-b1: 257_600 -> 260_320, +17 keys a leader block (`blacken`, `dow[·]`, `broke_alliance[·]`).
            // item 4159 VII-b2: 260_320 -> 265_440, +32 keys a leader block (`tribute_stamp[·]`, `gift_stamp[·]`, `last_taunt[·]`, `taunt_frame[·]`).
            // item 4159 VII-c: 265_440 -> 268_000, +16 keys a leader block (`made_peace[·]`, `dip.treaty[·]`).
            // item 4159 VII-d: 268_000 -> 270_560, +16 keys a leader block (`counteroffer[·]`, `dip.agree[·]`).
            // item 4159's second residue: 270_560 -> 270_720, +1 key a leader block (`pop_issues`).
            // item 4159, step 4159r19: 270_720 -> 276_800, +6080: the five held rows (+38 keys a leader block; 4159r18a).
            276_800, // item 2384: +7 a leader block, `aggression[1..8]` compared
            "160 blocks of the record, every field the mapping carries"
        );
        assert!(
            missing.is_empty(),
            "the record does not carry {missing:?} — the mapping names a key \
             the original does not print"
        );
        // **The residue is pinned by name, not by count.** Every field
        // below parts on run84's window today and the reason is recorded
        // in `docs/AI.md` §33; a field that leaves this list is a fix and
        // a field that joins it is a regression, and either way the test
        // says which. Made to fail on purpose both ways before it landed.
        let parting: Vec<(usize, &str)> = residue.keys().map(|(w, k)| (*w, k.as_str())).collect();
        assert_eq!(
            parting,
            PARTS_ON_RUN84,
            "run84's leader residue moved: {} fields",
            parting.len()
        );
    }

    /// **The leader record over run91's window, and the word is in it** —
    /// item 290. Great Lakes' 7585 is `make_stuff` step 6's good loop
    /// over food (`docs/AI.md` §32), and this is the first capture on
    /// this map ever to carry `bucket` anywhere near it.
    #[test]
    fn run91_s_window_is_the_leader_s_ledger_at_the_word() {
        const FIRST: i64 = 7514;
        const LAST: i64 = 7599;
        let Some(path) = dump("gamelog-run91-greatlakes-wordledger.txt") else {
            eprintln!("skipping: no run91 capture (set RON_GAMELOG_DIR)");
            return;
        };
        let Some((ours, _)) = great_lakes(FIRST, LAST) else {
            return;
        };
        let wtext = crate::capture::read(&path);
        let wlog = Log::parse(&wtext);
        let mut compared = 0usize;
        let mut blocks = 0usize;
        let mut residue: std::collections::BTreeMap<(usize, String), (usize, i64, i64, i64)> =
            Default::default();
        let mut food: Vec<(i64, i64, i64)> = Vec::new();
        for n in FIRST..=LAST {
            for who in 0..2usize {
                let Some(block) = wlog.leader_block(n, who as i64) else {
                    continue;
                };
                blocks += 1;
                let t = theirs(&block);
                active_is_the_muster_summed(&t, n, who);
                for (k, mine) in &ours[&(n, who)] {
                    let Some(&yours) = t.get(k) else { continue };
                    compared += 1;
                    if *mine != yours {
                        let e = residue
                            .entry((who, k.clone()))
                            .or_insert((0, *mine, yours, n));
                        e.0 += 1;
                    }
                    if who == 1 && k == "bucket[0:food]" {
                        food.push((n, *mine, yours));
                    }
                }
            }
        }
        eprintln!("run91 [{FIRST}, {LAST}]: {blocks} blocks, {compared} field-frames");
        for ((who, k), (n, o, t, first)) in &residue {
            eprintln!("  {who}/{k}: {n} frames, ours {o} theirs {t} on {first}");
        }
        let ladder: Vec<String> = food
            .iter()
            .map(|(n, o, t)| format!("{n}:{o}/{t}"))
            .collect();
        eprintln!("  food ours/theirs: {}", ladder.join(" "));
        // **The two make lists at the word, slot for slot.** This is what
        // `make_stuff` reads on sim-frame 7585, and `docs/AI.md` §34 is
        // written off it.
        for n in [7585i64, 7586] {
            let block = wlog.leader_block(n, 1).expect("run91 carries the block");
            let t = theirs(&block);
            let o: std::collections::BTreeMap<String, i64> =
                ours[&(n, 1)].iter().cloned().collect();
            eprintln!("  block {n}, leader 1's make list:");
            for i in 0..11 {
                let f = |k: &str| -> (i64, i64) {
                    let key = format!("MAKE[{i}].{k}");
                    (o[&key], t[&key])
                };
                let (ot, tt) = f("t");
                let (ov, tv) = f("val");
                let (oc, tc) = f("cat");
                let (on, tn) = f("num");
                let (oy, ty) = f("city");
                eprintln!(
                    "    {i:>2}  ours t {ot:>5} val {ov:>8} cat {oc:>2} num {on} city {oy:>2}   \
                     theirs t {tt:>5} val {tv:>8} cat {tc:>2} num {tn} city {ty:>2}"
                );
            }
        }
        assert_eq!(blocks, 172, "86 frames, two leaders");
        assert_eq!(
            compared,
            // item 3255: +47 keys a leader (the rare masks and `rares_collected`).
            // item 3964: +5 keys a leader (`retargets` and the four garrison counts).
            // item 3969: +85 keys a leader block (the technologies' `num_queued`).
            // item 3982: +2 keys a leader block (`ages_queued`, `epochs_queued`).
            // item 4162: 208_292 -> 209_324, +6 keys a leader block (`att`, `anti_att`, `multi_diff`, `handicap`, `misery`, `city_name`).
            // item 4167: 209_324 -> 211_216, +11 keys a leader block (the three marks, `senates_built`, `scholar_militia`, the six `*_queued`).
            // item 4176: 211_216 -> 217_236, +35 keys a leader block (the damage path's fourteen printed leaves, the three stamp rows as eight cells each).
            // item 4177: 217_236 -> 219_472, +13 keys a leader block (the thirteen combat rates).
            // item 4185: 219_472 -> 221_020, +9 keys a leader block (the end of the game's six and the lost capital's three).
            // item 4187: 221_020 -> 276_920, +325 keys a leader block (`score`, `territory_high`, `tech`, `num_buildings[·]`, `high_buildings[·]`, `reg_terr[·]`).
            // item 4159 VII-b1: 276_920 -> 279_844, +17 keys a leader block (`blacken`, `dow[·]`, `broke_alliance[·]`).
            // item 4159 VII-b2: 279_844 -> 285_348, +32 keys a leader block (`tribute_stamp[·]`, `gift_stamp[·]`, `last_taunt[·]`, `taunt_frame[·]`).
            // item 4159 VII-c: 285_348 -> 288_100, +16 keys a leader block (`made_peace[·]`, `dip.treaty[·]`).
            // item 4159 VII-d: 288_100 -> 290_852, +16 keys a leader block (`counteroffer[·]`, `dip.agree[·]`).
            // item 4159's second residue: 290_852 -> 291_024, +1 key a leader block (`pop_issues`).
            // item 4159, step 4159r19: 291_024 -> 297_560, +6536: the five held rows (+38 keys a leader block; 4159r18a).
            297_560, // item 2384: +7 a leader block, `aggression[1..8]` compared
            "172 blocks of the record, every field the mapping carries"
        );

        // **The per-type muster, whole — and it is what settled item
        // 302.** `num_units` is the original's own per-type count, 352
        // wide, and `num_queued` its 806-wide sibling; neither had ever
        // been compared. They agree on every type, every block and both
        // players, and *that* is the answer to "is the original's count
        // over units or over captains": leader 1's one Hoplite squad of
        // three figures counts **one** on both sides and its three
        // Longbowman squads count **three**, which is this crate's own
        // convention. The item was booked as `Muster::by_type` counting
        // squad heads where the original counts units; the original
        // counts heads. `docs/AI.md` §36.
        let muster: Vec<&str> = residue
            .keys()
            .map(|(_, k)| k.as_str())
            .filter(|k| k.starts_with("num_units[") || k.starts_with("num_queued["))
            .collect();
        assert!(
            muster.is_empty(),
            "the per-type muster parts from the original's: {muster:?}"
        );

        // **The refusal, and it was the whole of item 290.** Item 287
        // read Great Lakes' word as the AI's *stockpile* — `88 < 55 + 43
        // + 4` in `make_stuff` step 6, with the original's food inferred
        // at `98 ≤ food < 160` from its own refusals — and this capture
        // was written to test that. The original has **88**, and the
        // ladder is identical tick for tick over every one of the 72
        // blocks up to and including the word's own. The stockpile was
        // never wrong.
        let under: Vec<&(i64, i64, i64)> = food.iter().filter(|(n, _, _)| *n <= 7585).collect();
        assert_eq!(under.len(), 72, "7514..=7585");
        assert!(
            under.iter().all(|(_, o, t)| o == t),
            "the food ladder parts at or below the word: {:?}",
            under.iter().find(|(_, o, t)| o != t)
        );

        // **And both sides spend 43 of it on the word's own frame** —
        // item 295. Block 7586 is the state at the end of sim-frame 7585:
        // the Citizen out of make-list slot 5, at the price this crate's
        // own tables give the next one. ~~`(7586, 88, 45)` — the original
        // pays 43 and we pay nothing~~; the whole ladder agrees now, all
        // 86 blocks of it, and that is the assertion below.
        let at = |n: i64| food.iter().find(|(f, _, _)| *f == n).copied().unwrap();
        assert_eq!(at(7585), (7585, 88, 88), "the word's frame, both sides");
        assert_eq!(at(7586), (7586, 45, 45), "both sides pay the Citizen's 43");
        assert!(
            food.iter().all(|(_, o, t)| o == t),
            "the food ladder parts somewhere in the window: {:?}",
            food.iter().find(|(_, o, t)| o != t)
        );

        // **What the gate reads, and it is the head.** The good loop tests
        // only goods the head's cost is non-zero in
        // (`make_stuff@006c8af0:172`), so a Temple head — which costs no
        // food — never puts food on trial and slot 5 is bought. This
        // crate's head was three Slingers at the `val < 0` overflow guard
        // until the census learned to read `UnitTypeData::role` over
        // captains; it is the original's Temple now, `val`, `cat` and
        // `num` alike, and slot 6's Slingers carry the original's own
        // **360000** at **num 1** — §34's first two oracles, closed by the
        // one change. `docs/AI.md` §34, §35.
        let head = |i: usize, k: &str| -> (i64, i64) {
            let key = format!("MAKE[{i}].{k}");
            let block = wlog.leader_block(7585, 1).unwrap();
            let t = theirs(&block);
            let o: std::collections::BTreeMap<String, i64> =
                ours[&(7585, 1)].iter().cloned().collect();
            (o[&key], t[&key])
        };
        assert_eq!(head(0, "t"), (437, 437), "the head is not the Temple");
        assert_eq!(head(0, "cat"), (8, 8), "a civic building on both sides");
        assert_eq!(head(0, "num"), (1, 1));
        assert_eq!(head(0, "val"), (2_499_999, 2_499_999));
        assert_eq!(head(6, "t"), (82, 82), "slot 6 is not the Slingers");
        assert_eq!(
            head(6, "val"),
            (360_000, 360_000),
            "slot 6's value is not the original's — the wrap is back, or \
             the census is"
        );
        assert_eq!(head(6, "num"), (1, 1), "slot 6's batch is not one");
        // **Slot 7's factor of two, closed — item 302.** `t 133` Phalanx
        // is `upgrade_units`' one military offer in this list, and its
        // value was exactly half the original's on every block of both
        // windows. The cause is neither `Muster::by_type` nor the
        // predecessor chain, both of which the muster assertion above
        // shows correct: it is the **denominator**. The original divides
        // `pop * 1000` by `city_num + village_num` — two fields it adds
        // — and this crate recounted "cities that are still villages"
        // instead, answering 2 where the original's `village_num` is 0,
        // so `base` was 500 against 1000 and every value in the list
        // halved. `docs/AI.md` §36.
        assert_eq!(head(7, "t"), (133, 133), "slot 7 is not the Phalanx");
        assert_eq!(
            head(7, "val"),
            (62_976, 62_976),
            "slot 7's value is not the original's — `village_num` is \
             being recounted again, or `owned` moved"
        );

        // The residue, pinned by name the way run84's is.
        let parting: Vec<(usize, &str)> = residue.keys().map(|(w, k)| (*w, k.as_str())).collect();
        assert_eq!(
            parting,
            PARTS_ON_RUN91,
            "run91's leader residue moved: {} fields",
            parting.len()
        );
    }

    /// **The leader record over run19's window, and the scholar in it** —
    /// item 323, `docs/AI.md` §38.
    ///
    /// run19 sat on disk from 2026-08-25 carrying dump-blocks **8174–8191**
    /// of this map's own game — `rngcmp` against run53 is 0 differing and
    /// 8,201 identical, and the exhaustive scan of every `gamelog*.txt`
    /// says it is the **only** capture anywhere that holds blocks 8182 and
    /// 8186. It was read once for `make_stuff`'s head clause (§15.6) and
    /// never compared field for field, which is what this does.
    ///
    /// **What it pins.** Great Lakes' draw sequence parted at 8182 on a
    /// `Leader::make_stuff+0x63d` this crate never spent: the original's
    /// `create_units` offers a **Scholar** at sim-frame 8180 and buys it
    /// out of slot 1 at 8182, so step 6's expiry walk runs and draws. This
    /// crate refused the offer — `civilian_value`'s scholar gate compares
    /// `bucket[knowledge]` against `(resource_cap[food] / 16) * 3 / 2` and
    /// was halving the cap through `get_mod_resource_cap`, which on
    /// Easiest turns 2,000 into 1,000 and 187 into 93 against a stockpile
    /// of 159. Block 8181's slot 1 is the assertion, and block 8183's
    /// `bucket` is the value beside it: the scholar's thirty wealth, 40 →
    /// 10, which this crate did not spend.
    #[test]
    fn run19_s_window_is_the_leader_record_at_the_scholar() {
        const FIRST: i64 = 8174;
        const LAST: i64 = 8191;
        let Some(path) = dump("gamelog-run19-window-8174-8192.txt") else {
            eprintln!("skipping: no run19 capture (set RON_GAMELOG_DIR)");
            return;
        };
        let Some((ours, _)) = great_lakes(FIRST, LAST) else {
            return;
        };
        let wtext = crate::capture::read(&path);
        let wlog = Log::parse(&wtext);
        let mut compared = 0usize;
        let mut blocks = 0usize;
        let mut missing: std::collections::BTreeSet<String> = Default::default();
        let mut residue: std::collections::BTreeMap<(usize, String), (usize, i64, i64, i64)> =
            Default::default();
        // The two rows the item is about, read off the comparison rather
        // than off the simulation, so the dump is on both sides of them.
        let mut scholar: Option<(i64, i64)> = None;
        let mut wealth: Option<(i64, i64)> = None;
        for n in FIRST..=LAST {
            for who in 0..2usize {
                let Some(block) = wlog.leader_block(n, who as i64) else {
                    continue;
                };
                blocks += 1;
                let t = theirs(&block);
                active_is_the_muster_summed(&t, n, who);
                for (k, mine) in &ours[&(n, who)] {
                    let Some(&yours) = t.get(k) else {
                        missing.insert(k.clone());
                        continue;
                    };
                    compared += 1;
                    if who == 1 && n == 8181 && k == "MAKE[1].t" {
                        scholar = Some((*mine, yours));
                    }
                    if who == 1 && n == 8183 && k == "bucket[2:wealth]" {
                        wealth = Some((*mine, yours));
                    }
                    if *mine != yours {
                        let e = residue
                            .entry((who, k.clone()))
                            .or_insert((0, *mine, yours, n));
                        e.0 += 1;
                    }
                }
            }
        }
        eprintln!("run19 [{FIRST}, {LAST}]: {blocks} blocks, {compared} field-frames");
        for ((who, k), (n, o, t, first)) in &residue {
            eprintln!("  {who}/{k}: {n} frames, ours {o} theirs {t} on {first}");
        }
        assert_eq!(blocks, 36, "eighteen blocks, two leaders");
        assert!(missing.is_empty(), "the record does not carry {missing:?}");
        assert_eq!(
            compared,
            // item 3255: +47 keys a leader (the rare masks and `rares_collected`).
            // item 3964: +5 keys a leader (`retargets` and the four garrison counts).
            // item 3969: +85 keys a leader block (the technologies' `num_queued`).
            // item 3982: +2 keys a leader block (`ages_queued`, `epochs_queued`).
            // item 4162: 43_596 -> 43_812, +6 keys a leader block (`att`, `anti_att`, `multi_diff`, `handicap`, `misery`, `city_name`).
            // item 4167: 43_812 -> 44_208, +11 keys a leader block (the three marks, `senates_built`, `scholar_militia`, the six `*_queued`).
            // item 4176: 44_208 -> 45_468, +35 keys a leader block (the damage path's fourteen printed leaves, the three stamp rows as eight cells each).
            // item 4177: 45_468 -> 45_936, +13 keys a leader block (the thirteen combat rates).
            // item 4185: 45_936 -> 46_260, +9 keys a leader block (the end of the game's six and the lost capital's three).
            // item 4187: 46_260 -> 57_960, +325 keys a leader block (`score`, `territory_high`, `tech`, `num_buildings[·]`, `high_buildings[·]`, `reg_terr[·]`).
            // item 4159 VII-b1: 57_960 -> 58_572, +17 keys a leader block (`blacken`, `dow[·]`, `broke_alliance[·]`).
            // item 4159 VII-b2: 58_572 -> 59_724, +32 keys a leader block (`tribute_stamp[·]`, `gift_stamp[·]`, `last_taunt[·]`, `taunt_frame[·]`).
            // item 4159 VII-c: 59_724 -> 60_300, +16 keys a leader block (`made_peace[·]`, `dip.treaty[·]`).
            // item 4159 VII-d: 60_300 -> 60_876, +16 keys a leader block (`counteroffer[·]`, `dip.agree[·]`).
            // item 4159's second residue: 60_876 -> 60_912, +1 key a leader block (`pop_issues`).
            // item 4159, step 4159r19: 60_912 -> 62_280, +1368: the five held rows (+38 keys a leader block; 4159r18a).
            62_280, // item 2384: +7 a leader block, `aggression[1..8]` compared
            "36 blocks of the record, every field the mapping carries"
        );
        // **The scholar, on the frame `create_units` offers it.** 52 is
        // `SCHOLARS` (`0x34`), and the slot is the head's runner-up.
        assert_eq!(
            scholar,
            Some((52, 52)),
            "block 8181's make-list slot 1 is not the scholar on both              sides — this is `civilian_value`'s knowledge gate reading the              difficulty-modified food cap again, and Great Lakes' sequence              parts at 8182 when it does"
        );
        // **And what it costs.** The good the record names `metal` is
        // index 2, which `resourcerules.xml` calls **Wealth** — the dump's
        // own name for slot 2 and the one §15.6 read as metal.
        assert_eq!(
            wealth,
            Some((10, 10)),
            "block 8183's second good is the scholar's price, and 40 here              is the purchase not made"
        );
        let parting: Vec<(usize, &str)> = residue.keys().map(|(w, k)| (*w, k.as_str())).collect();
        assert_eq!(
            parting,
            PARTS_ON_RUN19,
            "run19's leader residue moved: {} fields",
            parting.len()
        );
    }

    /// **The leader record at the word's own frame** — item 369,
    /// `docs/AI.md` §44. run107 is a `LEADERS=9` window over blocks
    /// 9170–9199 of this map's own game, taken because nothing on the
    /// disk carried the AI's goods or its make list between block 8191
    /// (run19) and block 23959 (run80), and Great Lakes' draw sequence
    /// parts at **9182**. The capture's own checks: 30 blocks with no
    /// gap, `rngcmp` against run53 0 differing over 9,216 frames, and
    /// `samegame.py --exclude LEADERDATA` against run97 — the same
    /// frames at `LEADERS=1` — 30 in common, 0 differing.
    ///
    /// **What it decided.** `docs/AI.md` §43 named two branches the
    /// vector at 9182 could be on, and the capture refuses **both**:
    /// the original's `bucket` is `73 84 35 111 71 0` on blocks
    /// 9181–9184, which is this crate's own value entering the frame,
    /// and it does **not move across 9183** where this crate spends 46
    /// food on a Citizen. The goods are not the difference. The make
    /// list is: the original's head is `t 573 cat 10` and the Scholar
    /// sits under it at slot 1, where this crate has promoted the
    /// Scholar over it.
    /// **The met bit's own frame, at last** (item 390, `docs/VISION.md`
    /// §6.3). Item 385 gave `treaties[i] & 1` a writer — the fog — and
    /// Great Lakes' word moved 9182 -> 9415 on it, but the *frame* was
    /// never checked: this crate's first contact is 7944 and the
    /// original's was bracketed only to (7616, 8174] by four windows of
    /// the same game, none of them inside the gap. run115 is 130 blocks
    /// of `LEADERS=9` across [7880, 8010) — run94's window narrowed, at
    /// run94's detail but for that one category — and it turns the
    /// bracket into a block.
    ///
    /// The record is compared whole, both leaders, every field the
    /// mapping carries; the flip is read off the comparison so the dump
    /// is on both sides of it.
    #[test]
    fn run115_s_window_is_the_met_bit_s_own_frame() {
        const FIRST: i64 = 7880;
        const LAST: i64 = 8009;
        let Some(path) = dump("gamelog-run115-greatlakes-firstcontact.txt") else {
            eprintln!("skipping: no run115 capture (set RON_GAMELOG_DIR)");
            return;
        };
        let Some((ours, _)) = great_lakes(FIRST, LAST) else {
            return;
        };
        let wtext = crate::capture::read(&path);
        let wlog = Log::parse(&wtext);
        let mut compared = 0usize;
        let mut blocks = 0usize;
        let mut missing: std::collections::BTreeSet<String> = Default::default();
        let mut residue: std::collections::BTreeMap<(usize, String), (usize, i64, i64, i64)> =
            Default::default();
        // The two flips, read off the comparison: the first block on
        // which each side carries the bit. `Leader::treaty_on` ors into
        // both leaders' slots, so the mirror is checked too — a flip on
        // one side alone would refuse `docs/VISION.md` §6.2's reading of
        // that function rather than its frame.
        let mut ours_flip: Option<i64> = None;
        let mut theirs_flip: Option<i64> = None;
        let mut theirs_mirror: Option<i64> = None;
        // P2: the diplomacy never moves. Every cross slot of the
        // original's, on every block.
        let mut diplos_moved: Vec<(i64, usize, String, i64)> = Vec::new();
        for n in FIRST..=LAST {
            for who in 0..2usize {
                let Some(block) = wlog.leader_block(n, who as i64) else {
                    continue;
                };
                blocks += 1;
                let t = theirs(&block);
                active_is_the_muster_summed(&t, n, who);
                for (k, mine) in &ours[&(n, who)] {
                    let Some(&yours) = t.get(k) else {
                        missing.insert(k.clone());
                        continue;
                    };
                    compared += 1;
                    if who == 1 && k == "treaties[0]" {
                        if *mine != 0 && ours_flip.is_none() {
                            ours_flip = Some(n);
                        }
                        if yours != 0 && theirs_flip.is_none() {
                            theirs_flip = Some(n);
                        }
                    }
                    if who == 0 && k == "treaties[1]" && yours != 0 && theirs_mirror.is_none() {
                        theirs_mirror = Some(n);
                    }
                    if k.starts_with("diplos[") {
                        let own = *k == format!("diplos[{who}]");
                        let want = if own { 2 } else { 0 };
                        if yours != want {
                            diplos_moved.push((n, who, k.clone(), yours));
                        }
                    }
                    if *mine != yours {
                        let e = residue
                            .entry((who, k.clone()))
                            .or_insert((0, *mine, yours, n));
                        e.0 += 1;
                    }
                }
            }
        }
        eprintln!("run115 [{FIRST}, {LAST}]: {blocks} blocks, {compared} field-frames");
        eprintln!("  flip: ours {ours_flip:?} theirs {theirs_flip:?} mirror {theirs_mirror:?}");
        for ((who, k), (n, o, t, first)) in &residue {
            eprintln!("  {who}/{k}: {n} frames, ours {o} theirs {t} on {first}");
        }
        eprintln!("  diplos moved: {} rows", diplos_moved.len());
        assert_eq!(blocks, 260, "130 blocks, two leaders");
        assert!(missing.is_empty(), "the record does not carry {missing:?}");
        assert_eq!(
            compared,
            // item 3255: +47 keys a leader (the rare masks and `rares_collected`).
            // item 3964: +5 keys a leader (`retargets` and the four garrison counts).
            // item 3969: +85 keys a leader block (the technologies' `num_queued`).
            // item 3982: +2 keys a leader block (`ages_queued`, `epochs_queued`).
            // item 4162: 314_860 -> 316_420, +6 keys a leader block (`att`, `anti_att`, `multi_diff`, `handicap`, `misery`, `city_name`).
            // item 4167: 316_420 -> 319_280, +11 keys a leader block (the three marks, `senates_built`, `scholar_militia`, the six `*_queued`).
            // item 4176: 319_280 -> 328_380, +35 keys a leader block (the damage path's fourteen printed leaves, the three stamp rows as eight cells each).
            // item 4177: 328_380 -> 331_760, +13 keys a leader block (the thirteen combat rates).
            // item 4185: 331_760 -> 334_100, +9 keys a leader block (the end of the game's six and the lost capital's three).
            // item 4187: 334_100 -> 418_600, +325 keys a leader block (`score`, `territory_high`, `tech`, `num_buildings[·]`, `high_buildings[·]`, `reg_terr[·]`).
            // item 4159 VII-b1: 418_600 -> 423_020, +17 keys a leader block (`blacken`, `dow[·]`, `broke_alliance[·]`).
            // item 4159 VII-b2: 423_020 -> 431_340, +32 keys a leader block (`tribute_stamp[·]`, `gift_stamp[·]`, `last_taunt[·]`, `taunt_frame[·]`).
            // item 4159 VII-c: 431_340 -> 435_500, +16 keys a leader block (`made_peace[·]`, `dip.treaty[·]`).
            // item 4159 VII-d: 435_500 -> 439_660, +16 keys a leader block (`counteroffer[·]`, `dip.agree[·]`).
            // item 4159's second residue: 439_660 -> 439_920, +1 key a leader block (`pop_issues`).
            // item 4159, step 4159r19: 439_920 -> 449_800, +9880: the five held rows (+38 keys a leader block; 4159r18a).
            449_800, // item 2384: +7 a leader block, `aggression[1..8]` compared
            "130 blocks of the record, every field the mapping carries"
        );
        // **The item, in one line.** The original's met bit arrives on
        // block 7945 and so does this crate's — the same block, on both
        // leaders at once. Until this capture 7944 was checked against a
        // bracket 558 frames wide, which cannot tell "right" from "right
        // in kind, wrong in time"; it is a block now. Made to fail on
        // purpose: commenting out the `Sim::meet` call in
        // `Sim::check_ever_seen`'s tail — item 385's whole change — reads
        // `(None, Some(7945), Some(7945))`, so the left-hand side of this
        // pair is measuring this crate and not the capture.
        assert_eq!(
            (ours_flip, theirs_flip, theirs_mirror),
            (Some(7945), Some(7945), Some(7945)),
            "the met bit's frame moved — the fog model (docs/VISION.md \
             §6.2) put first contact on the original's own block, and \
             this is the only thing that checks it"
        );
        // **P2 as an assertion.** `diplos` does not move on any of the
        // 130 blocks: 2 on each leader's own slot, 0 on the cross slot —
        // at war from before the window and never renegotiated. If this
        // fires, `docs/AI.md` §45's whole reading of `weight_total`'s war
        // term is watching the wrong field.
        assert!(diplos_moved.is_empty(), "diplos moved: {diplos_moved:?}");
        let parting: Vec<(usize, &str)> = residue.keys().map(|(w, k)| (*w, k.as_str())).collect();
        assert_eq!(
            parting,
            PARTS_ON_RUN115,
            "run115's leader residue moved: {} fields",
            parting.len()
        );
    }

    /// The `(player, field)` pairs that part over run115's window — the
    /// met bit's own frame. Filled from the first run and then pinned;
    /// `docs/VISION.md` §6.3.
    ///
    /// **`0/wars`, `0/active_wars` and `0/active_wars_with` are the new
    /// ones**, and they are the window's own find rather than the item's:
    /// they agree at nought for 121 blocks and then part on **8001**,
    /// where the original writes the *human* leader a war census — `wars
    /// 1`, `active_wars 1`, `active_wars_with 2` — beside a single
    /// `production_step` tick, 56 blocks after first contact. This crate
    /// leaves the human's census at zero forever (`docs/AI.md` §43's
    /// `human` skip). A successor's, not this item's.
    /// **Item 327 deleted five**: `1/MAKE[2]`'s `t`, `cat` and `val` and
    /// `1/MAKE[3]`'s `t` and `cat` — the Merchant, offered on both sides now
    /// that `reg_known_rares` has a writer (`docs/AI.md` §55). 89 → 84.
    // Item 629 took `MAKE[1].val`, `MAKE[3].val` and `MAKE[4].val`: the Merchants' seat (`docs/MERCHANT.md`
    // §3.2) brings the make list's values to the original's.
    ///
    /// **81 → 69 on item 688** (`docs/AI.md` §67), all `SITE` rows of leader
    /// 1: fourteen gone and `SITE[1].dist`/`.val` arriving, a site the
    /// slot order moved.
    const PARTS_ON_RUN115: &[(usize, &str)] = &[
        // Item 1605: the human's census rows and `production_step` agree; the human leader
        // takes the sweep (`docs/AI.md` §169). None added.
        // Item 1444: 32 site fields now agree; none added.
        (0, "SITE[0].reg"),
        (0, "SITE[1].reg"),
        (0, "SITE[2].reg"),
        (0, "SITE[3].reg"),
        (0, "SITE[4].reg"),
        (0, "SITE[5].reg"),
        (0, "SITE[6].reg"),
        (0, "SITE[7].reg"),
        (0, "SITE[8].reg"),
        (0, "SITE[9].reg"),
        // Item 2384: `aggression`, compared since; parked 2385.
        (0, "aggression[1]"),
        // Item 2351: `scouts` agrees on both leaders, kept live by
        // `track_unit_type` (`docs/AI.md` §219).
        (1, "SITE[0].reg"),
        (1, "SITE[1].reg"),
        // Item 2384: `aggression`, compared since; parked 2385.
        (1, "aggression[0]"),
    ];

    #[test]
    fn run107_s_window_is_the_leader_record_at_the_word() {
        const FIRST: i64 = 9170;
        const LAST: i64 = 9199;
        let Some(path) = dump("gamelog-run107-greatlakes-wordledger2.txt") else {
            eprintln!("skipping: no run107 capture (set RON_GAMELOG_DIR)");
            return;
        };
        let Some((ours, _)) = great_lakes(FIRST, LAST) else {
            return;
        };
        let wtext = crate::capture::read(&path);
        let wlog = Log::parse(&wtext);
        let mut compared = 0usize;
        let mut blocks = 0usize;
        let mut missing: std::collections::BTreeSet<String> = Default::default();
        let mut residue: std::collections::BTreeMap<(usize, String), (usize, i64, i64, i64)> =
            Default::default();
        // The two rows the item is about, read off the comparison so the
        // dump is on both sides of them: the head's type on the frame the
        // sequence parts, and the food it did not spend.
        let mut head: Option<(i64, i64)> = None;
        let mut food: Option<(i64, i64)> = None;
        for n in FIRST..=LAST {
            for who in 0..2usize {
                let Some(block) = wlog.leader_block(n, who as i64) else {
                    continue;
                };
                blocks += 1;
                let t = theirs(&block);
                active_is_the_muster_summed(&t, n, who);
                for (k, mine) in &ours[&(n, who)] {
                    let Some(&yours) = t.get(k) else {
                        missing.insert(k.clone());
                        continue;
                    };
                    compared += 1;
                    if who == 1 && n == 9182 && k == "MAKE[0].t" {
                        head = Some((*mine, yours));
                    }
                    if who == 1 && n == 9183 && k == "bucket[0:food]" {
                        food = Some((*mine, yours));
                    }
                    if *mine != yours {
                        let e = residue
                            .entry((who, k.clone()))
                            .or_insert((0, *mine, yours, n));
                        e.0 += 1;
                    }
                }
            }
        }
        eprintln!("run107 [{FIRST}, {LAST}]: {blocks} blocks, {compared} field-frames");
        for ((who, k), (n, o, t, first)) in &residue {
            eprintln!("  {who}/{k}: {n} frames, ours {o} theirs {t} on {first}");
        }
        assert_eq!(blocks, 60, "thirty blocks, two leaders");
        assert!(missing.is_empty(), "the record does not carry {missing:?}");
        assert_eq!(
            compared,
            // item 3255: +47 keys a leader (the rare masks and `rares_collected`).
            // item 3964: +5 keys a leader (`retargets` and the four garrison counts).
            // item 3969: +85 keys a leader block (the technologies' `num_queued`).
            // item 3982: +2 keys a leader block (`ages_queued`, `epochs_queued`).
            // item 4162: 72_660 -> 73_020, +6 keys a leader block (`att`, `anti_att`, `multi_diff`, `handicap`, `misery`, `city_name`).
            // item 4167: 73_020 -> 73_680, +11 keys a leader block (the three marks, `senates_built`, `scholar_militia`, the six `*_queued`).
            // item 4176: 73_680 -> 75_780, +35 keys a leader block (the damage path's fourteen printed leaves, the three stamp rows as eight cells each).
            // item 4177: 75_780 -> 76_560, +13 keys a leader block (the thirteen combat rates).
            // item 4185: 76_560 -> 77_100, +9 keys a leader block (the end of the game's six and the lost capital's three).
            // item 4187: 77_100 -> 96_600, +325 keys a leader block (`score`, `territory_high`, `tech`, `num_buildings[·]`, `high_buildings[·]`, `reg_terr[·]`).
            // item 4159 VII-b1: 96_600 -> 97_620, +17 keys a leader block (`blacken`, `dow[·]`, `broke_alliance[·]`).
            // item 4159 VII-b2: 97_620 -> 99_540, +32 keys a leader block (`tribute_stamp[·]`, `gift_stamp[·]`, `last_taunt[·]`, `taunt_frame[·]`).
            // item 4159 VII-c: 99_540 -> 100_500, +16 keys a leader block (`made_peace[·]`, `dip.treaty[·]`).
            // item 4159 VII-d: 100_500 -> 101_460, +16 keys a leader block (`counteroffer[·]`, `dip.agree[·]`).
            // item 4159's second residue: 101_460 -> 101_520, +1 key a leader block (`pop_issues`).
            // item 4159, step 4159r19: 101_520 -> 103_800, +2280: the five held rows (+38 keys a leader block; 4159r18a).
            103_800, // item 2384: +7 a leader block, `aggression[1..8]` compared
            "60 blocks of the record, every field the mapping carries"
        );
        // **The head on the frame the sequence parts.** 573 is the
        // original's; 52 is `SCHOLARS`. The two carry the same `val`
        // 9,999,999, so this is a tie broken the other way — and every
        // draw `make_stuff` spends is a function of the head.
        // **The head on the frame the sequence parts, and it is this
        // item's finding.** 573 is `MERCENARIES`, a tech; 52 is
        // `SCHOLARS`. The original keeps Mercenaries at the head through
        // the whole window and ranks the Scholar under it at slot 1;
        // this crate promotes the Scholar over it on block 9181 and
        // drops Mercenaries out of the ranked four. Every draw
        // `make_stuff` spends is a function of the head, so this is the
        // parting — **not** the goods, which agree. A fix must change
        // this line, and the two values are why (`docs/AI.md` §44).
        assert_eq!(
            head,
            Some((573, 573)),
            "block 9182's head moved — if this crate now offers 573 the \
             item landed; if the original's is no longer 573 the capture \
             is being read wrong"
        );
        // **And the food beside it.** The original's stockpile does not
        // move across this frame; 27 here is the Citizen this crate buys
        // and it does not.
        // **And the food beside it — the value diff for the frame that
        // moved.** The original's stockpile does not move across 9182:
        // `73 84 35 111 71 0` on 9181, 9182, 9183 and 9184 alike. This
        // crate spends 46 food on a Citizen there. Both branches
        // `docs/AI.md` §43 named are refused by this one row, because
        // both were about the *bucket* and the bucket agrees entering
        // the frame.
        assert_eq!(
            food,
            Some((73, 73)),
            "block 9183's food moved — 73 on both sides is the purchase \
             gone, which is what this item's successor is for"
        );
        let parting: Vec<(usize, &str)> = residue.keys().map(|(w, k)| (*w, k.as_str())).collect();
        assert_eq!(
            parting,
            PARTS_ON_RUN107,
            "run107's leader residue moved: {} fields",
            parting.len()
        );
    }

    /// **The make list on the frame the AI headline is bought** — item
    /// 414, run111, `docs/AI.md` §48.
    ///
    /// Item 408 put Great Lakes 9510 — the sixth scholar's birth — on a
    /// purchase made 128 frames earlier, on 9382, and could not say which
    /// slot either side bought: a purchase draws nothing and `LEADERS=1`
    /// prints no list. run111 is `LEADERS=9` over blocks `[9375, 9390]`,
    /// run100's detail with that one category raised, and it straddles
    /// both the re-offer on sim-frame 9380 and the purchase on 9382.
    ///
    /// **The prediction written into the stanza was wrong, and the
    /// measurement is better than it.** It said the original's Scholar
    /// would *stay* at `9999999`/`num 5` where this crate's collapses.
    /// Both collapse, on the same block:
    ///
    /// | block | theirs | ours |
    /// | --- | --- | --- |
    /// | 9375, 9376 | `t52 v9999999 c1 n5` ×2 | the same (`c2` = their `c1`) |
    /// | 9377–9380 | no `t52` slot | no `t52` slot |
    /// | 9381, 9382 | `t52` **`v5755741`** `c1 n1` **×2** | `t52` **`v45568`** `c0` `n1` **×1** |
    ///
    /// So the re-offer is the frame, and the **value** is the parting:
    /// 5,755,741 clears the Citizen's 234,782 and 45,568 does not. The
    /// Citizen is not the defect — its `val` is **234,782 on both sides,
    /// same city, same `num 2`**, which is what refuses the dichotomy
    /// §47.4 first wrote (§47.6).
    ///
    /// **And the purchase is visible in the record.** On block 9383 the
    /// original's slot 1 alone drops to **57,557** — 5,755,741/100, the
    /// bought-slot devaluation — while slot 4 holds. That is the original
    /// naming which of its two Scholar offers it spent.
    ///
    /// **The goods agree entering the frame and part through it**, which
    /// is §44's shape again: `bucket` is `107 127 53 129 80 0` on both
    /// sides at 9381, and both sell 100 timber on 9382 (timber 127 → 27
    /// on both). The original spends the proceeds on the 40-wealth
    /// Scholar and keeps **82**; this crate buys food for two Citizens
    /// and keeps **14**.
    /// **A University's seated scholars are gatherers, and the number is
    /// already right in this crate** — item 438, `docs/AI.md` §51.
    ///
    /// `City::count_gather_slots@00737dc0` writes `free[g] += gather_max −
    /// BuildData::num_gatherers(0, 0)`, and `num_gatherers@00630450` is
    /// **two counts**: the `gather_down` chain filtered by
    /// `is_gathering_at`, plus `ObjectData::count_inside(COUNT_TYPE, t)`
    /// for the two kinds whose workers sit inside rather than on the chain
    /// — `is(0x1a4)` University with `0x34` Scholar and `is(0x1a6)` **Oil
    /// Platform** with `0x32` Citizen. (`0x1a5`, the Oil Well, is not one
    /// of them, and `TypeData::is@004771c0` is plain type equality, so
    /// both are exact kinds.)
    ///
    /// The original's own record is the oracle for the count, and it is
    /// the `inside_down` chain: at block 9381 University `1/2019` stands
    /// in **city 1** holding **one** unit, and `1/2020` in **city 0**
    /// holding **four** — the five scholars `docs/AI.md` §47.1 counted
    /// seated below the word, from the other end.
    ///
    /// [`sim::Sim::num_gatherers`] has implemented both arms since
    /// `docs/ORDERS.md` §6.1, and this pins it against those chains. **It
    /// is a falsifier standing ready rather than a fix**: `create_units`'
    /// scholar arm reaches the count through `count_gather_slots`, which
    /// reads `gather_down`'s raw length instead of asking this function,
    /// so both of the AI's cities answer `k = 7`. Routing that one call
    /// site here makes `k` **6** and **3** — and costs **925 frames** of
    /// the word on its own, because it uncovers a second defect in the
    /// same arm that it had been cancelling (§51.3). The pair has to land
    /// together, and this is the half that can be asserted today.
    #[test]
    fn run111_s_universities_hold_the_scholars_this_crate_counts() {
        /// The AI's two Universities and the city each stands in, read
        /// off the capture's own `BUILDDATA`.
        const UNIS: [(i64, i64); 2] = [(2019, 1), (2020, 0)];
        const BLOCK: i64 = 9381;
        /// The University's `TypeIndex` — `create_units`' own `is(0x1a4)`.
        const UNIVERSITY: i64 = 0x1a4;
        let Some(path) = dump("gamelog-run111-greatlakes-makeword.txt") else {
            eprintln!("skipping: no run111 capture (set RON_GAMELOG_DIR)");
            return;
        };
        let Some((_, built)) = great_lakes(BLOCK, BLOCK) else {
            return;
        };
        let wtext = crate::capture::read(&path);
        let wlog = Log::parse(&wtext);
        let (_, frame) = wlog
            .frames()
            .into_iter()
            .find(|(f, _)| *f == BLOCK)
            .expect("the capture's block");
        // **The link rides the record's `OBJECT`, and the identity its
        // `SUBOBJECT`.** `inside_down` is written at the `OBJECT` level
        // and `o`/`who` one block further in, for units and buildings
        // alike, so the chain is recovered by pairing the two — and the
        // walk is over the whole frame because both kinds carry it.
        let mut inside: std::collections::BTreeMap<i64, i64> = Default::default();
        let mut builds: Vec<crate::gamelog::Block<'_>> = Vec::new();
        fn walk<'a>(
            b: crate::gamelog::Block<'a>,
            inside: &mut std::collections::BTreeMap<i64, i64>,
            builds: &mut Vec<crate::gamelog::Block<'a>>,
        ) {
            if b.name() == "OBJECT"
                && let Some(d) = b.int("inside_down")
                && let Some(sub) = b.kid("SUBOBJECT")
                && let Some(o) = sub.int("o")
                && sub.int("who") == Some(1)
            {
                inside.insert(o, d);
            }
            if b.name() == "BUILDDATA" {
                builds.push(b);
            }
            for c in b.children() {
                walk(c, inside, builds);
            }
        }
        walk(frame, &mut inside, &mut builds);
        assert!(!inside.is_empty(), "no inside_down links were parsed");
        let chain = |head: i64| -> i64 {
            let mut n = 0;
            let mut at = inside.get(&head).copied().unwrap_or(-1);
            while at >= 0 {
                n += 1;
                at = inside.get(&at).copied().unwrap_or(-1);
            }
            n
        };
        let mut seen = 0;
        for (o, city) in UNIS {
            let rec = builds
                .iter()
                .find(|b| {
                    b.kid("WALLDATA")
                        .and_then(|w| w.kid("OBJECT"))
                        .and_then(|ob| ob.kid("SUBOBJECT"))
                        .is_some_and(|sub| sub.int("o") == Some(o) && sub.int("who") == Some(1))
                })
                .unwrap_or_else(|| panic!("no BUILDDATA for 1/{o} on block {BLOCK}"));
            // The capture's own record says it is a University and whose
            // city it stands in — neither is assumed here.
            assert_eq!(
                rec.int("orig_type"),
                Some(UNIVERSITY),
                "1/{o} is a University"
            );
            assert_eq!(rec.int("city"), Some(city), "1/{o}'s city");
            let theirs = chain(o);
            let at = built
                .sim
                .buildings
                .iter()
                .position(|b| b.alive && i64::from(b.owner) == 1 && i64::from(b.index) == o)
                .unwrap_or_else(|| panic!("this crate has no live 1/{o}"));
            let ours = i64::from(built.sim.num_gatherers(at, false, false));
            assert_eq!(ours, theirs, "1/{o}'s seated scholars on block {BLOCK}");
            seen += 1;
            eprintln!("  1/{o} (city {city}): {ours} seated, both sides");
        }
        assert_eq!(seen, 2, "both Universities were compared");
        // The point of the pair: the two counts **differ**, which is what
        // makes the Scholar's value per-city at all.
        assert_ne!(
            chain(UNIS[0].0),
            chain(UNIS[1].0),
            "the two Universities hold the same number — then nothing here \
             says the free-slot count varies by city"
        );
    }

    /// **The original's whole make list on the re-offer block, rebuilt
    /// from four offers through this crate's `make_me`** — item 432, and
    /// the evidence for `docs/AI.md` §50.
    ///
    /// §48 measured the Scholar's two numbers on block 9381 and §49 showed
    /// this crate's own to be a positive wrap. Neither could say what the
    /// original's *list* was made of, because a `LEADERS=9` record prints
    /// the slots and never the offers. This test recovers the offers: it
    /// takes the original's block **9380** record as the starting list,
    /// replays four `make_me` calls, and asserts the result is the
    /// original's block **9381** record, slot for slot and field for
    /// field. **Both ends are the dump's**; nothing is simulated.
    ///
    /// | offer | `t` | `val` | `city` | `cat` |
    /// | --- | --- | --- | --- | --- |
    /// | Merchant | 61 | 869,565 | 0 | 4 |
    /// | **Scholar** | 52 | **4,891,136** | **0** | 4 |
    /// | Citizen | 50 | 234,782 | 1 | 5 |
    /// | **Scholar** | 52 | **5,755,741** | **1** | 4 |
    ///
    /// Three things fall out of its passing, and none of them is on the
    /// record's face:
    ///
    /// - **The original values the Scholar per city, and the two numbers
    ///   differ on one frame.** Block 9381's slot 2 stands at `t −1,
    ///   val 4,891,136, city 0, cat 4`: a cleared *ranked* slot. No
    ///   expiry ran on 9380 (the frame spends no `make_stuff` draw at
    ///   all), and the only other thing that sets a ranked slot's `t` to
    ///   −1 is `make_me` clearing a **same-type** entry as it inserts —
    ///   so slot 2 held a `t52` for city 0, and its `val` is that offer's.
    /// - **The city-0 offer precedes the city-1 offer.** Swapped, the
    ///   second `make_me` breaks out on `t == list[k].t` instead of
    ///   inserting, slot 2 keeps the Merchant, and the record is not
    ///   reproduced — asserted below rather than argued. **The order
    ///   inside city 0 is not settled by the record**: this test first
    ///   replayed Merchant then Scholar, run114's proxy printed Scholar
    ///   then Merchant, and both replay to block 9381
    ///   (`run114_s_offers_are_the_original_s_own`); the replay below is
    ///   in the measured order.
    /// - **This crate offers no Merchant at all on this frame.** Its own
    ///   list carries `t133`/`t66` in the two ranks the original gives
    ///   `t52`/`t61`, which is why `MAKE[1..3]` have been standing
    ///   residue since run107 (§47.6).
    ///
    /// What it is **not**: a claim about *why* the two numbers differ.
    /// That is `create_units`' scholar arm and it is the successor item;
    /// this test only pins the two targets it has to hit.
    ///
    /// Made to fail on purpose three ways before landing — the two
    /// Scholar offers swapped (the assertion below), the city-0 value
    /// moved by one, and the Merchant dropped. Each restores a different
    /// slot as a difference.
    #[test]
    fn run111_s_block_9381_list_is_make_me_s_from_four_offers() {
        use sim::ai::{MakeList, MakeObject};
        const BEFORE: i64 = 9380;
        const AFTER: i64 = 9381;
        let Some(path) = dump("gamelog-run111-greatlakes-makeword.txt") else {
            eprintln!("skipping: no run111 capture (set RON_GAMELOG_DIR)");
            return;
        };
        let wtext = crate::capture::read(&path);
        let wlog = Log::parse(&wtext);
        let theirs_list = |n: i64| -> Vec<MakeObject> {
            let block = wlog.leader_block(n, 1).expect("the AI's leader block");
            let slots = block.make_list();
            assert_eq!(slots.len(), 11, "block {n} is not a LEADERS=9 record");
            slots
                .iter()
                .map(|m| {
                    let i = |v: i64| i32::try_from(v).expect("a make-list field fits");
                    MakeObject {
                        t: i(m.t),
                        val: i(m.val),
                        escrow: i(m.escrow),
                        city: i(m.city),
                        up: i(m.up),
                        o: i(m.o),
                        num: i(m.num),
                        cat: i(m.cat),
                        wx: i(m.wx),
                        wy: i(m.wy),
                    }
                })
                .collect()
        };
        let before = theirs_list(BEFORE);
        let after = theirs_list(AFTER);
        // The frame is only interesting because the list changes over it.
        assert_ne!(before, after, "{BEFORE} and {AFTER} hold the same list");

        /// `(t, val, city, cat, num)` — the five an offer varies here;
        /// `escrow` is 1 on every live slot of this record and `up`, `wx`
        /// and `wy` are 0.
        type Offer = (i32, i32, i32, i32, i32);
        const MERCHANT: Offer = (61, 869_565, 0, 4, 1);
        const SCHOLAR_CITY0: Offer = (52, 4_891_136, 0, 4, 1);
        const CITIZEN: Offer = (50, 234_782, 1, 5, 2);
        const SCHOLAR_CITY1: Offer = (52, 5_755_741, 1, 4, 1);
        let replay = |offers: &[Offer]| -> Vec<MakeObject> {
            let mut l = MakeList::new();
            l.list.copy_from_slice(&before);
            for &(t, val, city, cat, num) in offers {
                l.make_me(t, val, 1, cat, city, 0, num, 0, 0);
            }
            l.list.to_vec()
        };

        let built = replay(&[SCHOLAR_CITY0, MERCHANT, CITIZEN, SCHOLAR_CITY1]);
        for (k, (ours, theirs)) in built.iter().zip(&after).enumerate() {
            assert_eq!(ours, theirs, "slot {k} of block {AFTER}");
        }
        // The derivation, stated as an assertion: slot 2 is the city-0
        // Scholar's `val` standing behind a `make_me` clear.
        assert_eq!(
            (after[2].t, after[2].val, after[2].city),
            (-1, SCHOLAR_CITY0.1, SCHOLAR_CITY0.2)
        );
        // And the two live Scholar slots are the *city-1* offer, twice —
        // which is why the original's step 6 dedupes and buys once.
        for k in [1, 4] {
            assert_eq!(
                (after[k].t, after[k].val, after[k].city),
                (52, 5_755_741, 1)
            );
        }

        // The order claim. Offered city-1 first, `make_me` breaks out on
        // the same type instead of inserting: the city-0 Scholar is never
        // filed at all, and slot 2 is left holding the Merchant the
        // city-1 insert shifted down.
        let swapped = replay(&[MERCHANT, SCHOLAR_CITY1, CITIZEN, SCHOLAR_CITY0]);
        assert_ne!(
            swapped, after,
            "the two Scholar offers are order-free — then nothing here \
             says the city-0 offer comes first"
        );
        assert_eq!(swapped[2].t, MERCHANT.0, "the swap leaves the Merchant");
        eprintln!(
            "run111 {BEFORE} → {AFTER}: 11 slots rebuilt from 4 offers; \
             the Scholar is {} for city 0 and {} for city 1",
            SCHOLAR_CITY0.1, SCHOLAR_CITY1.1
        );
    }

    #[test]
    fn run111_s_window_is_the_make_list_at_the_purchase() {
        const FIRST: i64 = 9375;
        const LAST: i64 = 9390;
        /// The block `create_units` re-offers the Scholar on — sim-frame
        /// 9380's work, and the first block either list carries `t52`
        /// again after the refill.
        const REOFFER: i64 = 9381;
        /// The block after `make_stuff` buys it, sim-frame 9382's.
        const BOUGHT: i64 = 9383;
        /// `SCHOLARS`' type index, and `PEASANTS`'.
        const SCHOLAR: i64 = 52;
        const CITIZEN: i64 = 50;
        let Some(path) = dump("gamelog-run111-greatlakes-makeword.txt") else {
            eprintln!("skipping: no run111 capture (set RON_GAMELOG_DIR)");
            return;
        };
        let Some((ours, _)) = great_lakes(FIRST, LAST) else {
            return;
        };
        let wtext = crate::capture::read(&path);
        let wlog = Log::parse(&wtext);
        let mut compared = 0usize;
        let mut blocks = 0usize;
        let mut missing: std::collections::BTreeSet<String> = Default::default();
        let mut residue: std::collections::BTreeMap<(usize, String), (usize, i64, i64, i64)> =
            Default::default();
        // The rows the item is about. **Keyed on the slot's type, not on
        // its index**: the two lists do not hold the same types in the
        // same slots — this crate's slot 1 at the re-offer is a Phalanx —
        // so a per-index comparison of `MAKE[1].val` compares a Phalanx
        // to a Scholar and reads as a finding. The first draft did
        // exactly that.
        /// One side's `(val, num)` for every slot holding a type.
        type Offers = Vec<(i64, i64)>;
        let offers = |n: i64, ty: i64| -> (Offers, Offers) {
            let block = wlog.leader_block(n, 1).unwrap();
            let t = theirs(&block);
            let pick = |get: &dyn Fn(&str) -> Option<i64>| -> Vec<(i64, i64)> {
                (0..11)
                    .filter(|i| get(&format!("MAKE[{i}].t")) == Some(ty))
                    .filter_map(|i| {
                        Some((
                            get(&format!("MAKE[{i}].val"))?,
                            get(&format!("MAKE[{i}].num"))?,
                        ))
                    })
                    .collect()
            };
            let mine = &ours[&(n, 1usize)];
            let get_mine = |k: &str| mine.iter().find(|(a, _)| a == k).map(|(_, v)| *v);
            (pick(&get_mine), pick(&|k: &str| t.get(k).copied()))
        };
        let mut wealth: Vec<(i64, i64, i64)> = Vec::new();
        let mut queued: Vec<(&str, i64, i64)> = Vec::new();
        for n in FIRST..=LAST {
            for who in 0..2usize {
                let Some(block) = wlog.leader_block(n, who as i64) else {
                    continue;
                };
                blocks += 1;
                let t = theirs(&block);
                for (k, mine) in &ours[&(n, who)] {
                    let Some(&yours) = t.get(k) else {
                        missing.insert(k.clone());
                        continue;
                    };
                    compared += 1;
                    // **Keyed on the index, not the label.** [`GOODS`]
                    // names slot 2 "metal", and slot 2 is what pays this
                    // Scholar's 40: run100's queue slot is `good[0] 2,
                    // cost[0] 40` and this bucket moves 53 → 82 across
                    // the purchase. `sim::economy::Resource` has Wealth
                    // at 2 and Metal at 4, so the label is wrong and the
                    // comparison — index against index — is not.
                    if who == 1 && (n == REOFFER || n == BOUGHT) && k.starts_with("bucket[2:") {
                        wealth.push((n, *mine, yours));
                    }
                    if who == 1 && n == BOUGHT && (k == "num_queued[0]" || k == "num_queued[2]") {
                        queued.push((
                            if k == "num_queued[0]" {
                                "citizen"
                            } else {
                                "scholar"
                            },
                            *mine,
                            yours,
                        ));
                    }
                    if *mine != yours {
                        let e = residue
                            .entry((who, k.clone()))
                            .or_insert((0, *mine, yours, n));
                        e.0 += 1;
                    }
                }
            }
        }
        eprintln!("run111 [{FIRST}, {LAST}]: {blocks} blocks, {compared} field-frames");
        for ((who, k), (n, o, t, first)) in &residue {
            eprintln!("  {who}/{k}: {n} frames, ours {o} theirs {t} on {first}");
        }
        for n in [FIRST, REOFFER, BOUGHT] {
            eprintln!(
                "  block {n}: scholars {:?} citizens {:?}",
                offers(n, SCHOLAR),
                offers(n, CITIZEN)
            );
        }
        assert_eq!(blocks, 32, "sixteen blocks, two leaders");
        assert!(missing.is_empty(), "the record does not carry {missing:?}");
        // **The agreement the window opens on.** Both sides offer the
        // Scholar twice at 9,999,999 with `num 5` on the first block, so
        // what follows is a re-offer parting and not a standing gap.
        assert_eq!(
            offers(FIRST, SCHOLAR),
            (
                vec![(9_999_999, 5), (9_999_999, 5)],
                vec![(9_999_999, 5), (9_999_999, 5)]
            ),
            "block {FIRST}'s Scholar offers are not two 9,999,999 batches of              five on both sides"
        );
        // ~~**THE ROW.** `create_units` re-offers on sim-frame 9380 and
        // the value is the parting: 5,755,741 clears the Citizen's
        // 234,782 and 45,568 does not. Two slots against one is the same
        // finding said a second way — the count and the value fall out of
        // the same arm.~~ **Closed by item 442** (`docs/AI.md` §53): the
        // arm now computes per city, `k` is 6 and 3 rather than 7 and 7,
        // and its third multiply is the independent `if` the listing has.
        // **The row agrees, both slots**, and it is the value diff the
        // item is booked on rather than a draw agreement — the stream had
        // agreed on 9375 for months while both sides clamped different
        // inputs to the same ceiling (§51.3).
        assert_eq!(
            offers(REOFFER, SCHOLAR),
            (
                vec![(5_755_741, 1), (5_755_741, 1)],
                vec![(5_755_741, 1), (5_755_741, 1)]
            ),
            "block {REOFFER}'s Scholar re-offer is not two 5,755,741 on              both sides"
        );
        // **And the Citizen is not the defect**, which refuses the
        // dichotomy `docs/AI.md` §47.4 first wrote: the same value and
        // the same batch on both sides, on the frame it outranks the
        // Scholar here and loses to it there.
        let (mine_c, their_c) = offers(REOFFER, CITIZEN);
        assert_eq!(
            (mine_c.first().copied(), their_c.first().copied()),
            (Some((234_782, 2)), Some((234_782, 2))),
            "block {REOFFER}'s Citizen offer parts — then this item's              finding is not the Scholar's value"
        );
        // **The purchase, named by the record itself.** One of the
        // original's two Scholar offers is devalued by 100 on the block
        // after `make_stuff` runs and the other is not — the original
        // saying which slot it spent. Read off the capture alone.
        assert_eq!(
            offers(BOUGHT, SCHOLAR).1,
            vec![(57_557, 1), (5_755_741, 1)],
            "block {BOUGHT}: the original's bought Scholar is not              5,755,741/100 beside its untouched twin"
        );
        // **And the muster agrees with the queue record**, which is the
        // second witness: `num_queued` is per type, and on the block
        // after the purchase ~~this crate holds two Citizens queued and
        // the original one Scholar (`docs/AI.md` §47.2's two rows, seen
        // from the leader instead of the building)~~ **both sides hold
        // one Scholar and no Citizen** — item 442, `docs/AI.md` §53. The
        // purchase §47.2 named is this crate's now, and the two Citizens
        // it bought instead are gone.
        assert_eq!(
            queued,
            vec![("citizen", 0, 0), ("scholar", 1, 1)],
            "block {BOUGHT}'s `num_queued` is not one Scholar on both sides              and no Citizen"
        );
        // ~~**The goods agree entering the frame and part through it** —
        // §44's shape. Both sides sell 100 timber on 9382; the original
        // spends the proceeds on the 40-wealth Scholar and keeps 82, this
        // crate buys food for two Citizens and keeps 14.~~ **Closed by
        // item 442**: this crate buys the Scholar too, so the wealth
        // agrees through the frame as well as into it — 53/53 then 82/82.
        // The row stays because a purchase that spends the *right* amount
        // is what says the right thing was bought, and it is cheap to
        // keep checking. `docs/AI.md` §53.
        assert_eq!(
            wealth,
            vec![(REOFFER, 53, 53), (BOUGHT, 82, 82)],
            "the wealth either side of the purchase is not 53/53 then 82/82"
        );
        let parting: Vec<(usize, &str)> = residue.keys().map(|(w, k)| (*w, k.as_str())).collect();
        assert_eq!(
            parting,
            PARTS_ON_RUN111,
            "run111's leader residue moved: {} fields",
            parting.len()
        );
    }

    /// The `(player, field)` pairs that part over run111's window — the
    /// frame the AI headline's scholar is bought on. Filled from the
    /// first run and then pinned; `docs/AI.md` §48.
    ///
    /// **104 → 93 on item 442** (`docs/AI.md` §53), and every one of the
    /// eleven went **down** with nothing arriving: the make list's
    /// `MAKE[1]` and `MAKE[2]` heads (`cat`, `t`, `val`, `num`),
    /// `MAKE[4].val`, and the purchase downstream of them —
    /// `num_queued[0]`, `num_queued[2]` and `bucket[0:food]`, the two
    /// Citizens this crate used to buy instead of the Scholar. The
    /// `MAKE[*].city` rows that remain are the index shift §52.2 names,
    /// not a valuation — and leave on item 1326, which compares the
    /// leader's own index.
    ///
    /// **93 → 89 on item 545** (`docs/AI.md` §56), four down and nothing
    /// arriving: `MAKE[3]`'s `cat`, `t` and `val`, and `MAKE[7].val` — the
    /// military offers, whose value takes `0x100` or `0x40` by
    /// affordability and now reads the original's prices. Which of the
    /// two arms each row needed is not separated.
    /// **Item 644 took `1/leftover[1:timber]` (89 → 88)**: the Commerce level is read live into the
    /// caps (`Leader::gather@006ce280:58` runs `calc_resource_caps` every
    /// frame), and `gain_tech` raises the economy flag. The AI's timber
    /// accumulator stood off by a lag; it agrees now, and nothing arrives.
    /// **Item 661 took the wealth five (88 → 83)**: `bucket`, `income`,
    /// `leftover`, `rate` and `resources` of `1/…[2:wealth]`. The income
    /// was 32 short, the two trade routes' worth with the Barracks and
    /// Stable outside Norwich, and nothing arrives (`docs/AI.md` §63).
    ///
    /// **83 → 53 on item 688** (`docs/AI.md` §67): thirty `SITE` rows of
    /// leader 1 gone — `SITE[1]`–`[4]`, `[8]` and `[9]` whole — and nothing
    /// arriving.
    const PARTS_ON_RUN111: &[(usize, &str)] = &[
        // Item 1605: the human's census rows agree; the human leader
        // takes the sweep (`docs/AI.md` §169). None added.
        // Item 1444: 15 site fields now agree; none added.
        (0, "SITE[0].reg"),
        (0, "SITE[1].reg"),
        (0, "SITE[2].reg"),
        (0, "SITE[3].reg"),
        (0, "SITE[4].reg"),
        (0, "SITE[5].reg"),
        (0, "SITE[6].reg"),
        (0, "SITE[7].reg"),
        (0, "SITE[8].reg"),
        (0, "SITE[9].reg"),
        // Item 2351: `scouts` agrees on both leaders, kept live by
        // `track_unit_type` (`docs/AI.md` §219).
        // Item 2384: `aggression`, compared since; parked 2385.
        (0, "aggression[1]"),
        (1, "SITE[0].reg"),
        (1, "SITE[2].reg"),
    ];

    /// The `(player, field)` pairs that part over run107's window — the
    /// word's own frame. Filled from the first run and then pinned;
    /// `docs/AI.md` §44.
    ///
    /// **95 → 90 on item 442** (`docs/AI.md` §53), all five down and
    /// nothing arriving: `MAKE[1].num` and the whole `MAKE[2]` head —
    /// `cat`, `t`, `val`, `num`. This window is 200 frames *before* the
    /// re-offer, so the scholar arm's correction reaches the list here
    /// too; the `MAKE[*].city` rows that remain are §52.2's index shift
    /// (gone on item 1326).
    ///
    /// **90 → 85 on item 545** (`docs/AI.md` §56), five down and nothing
    /// arriving: `MAKE[1].val`, `MAKE[3]`'s `cat`, `t` and `val`, and
    /// `MAKE[7].val` — the same military offers as run111's four.
    /// **Item 644 took `1/bucket[1:timber]` and `1/leftover[1:timber]` (85 → 83)**: the Commerce level is read live into the
    /// caps (`Leader::gather@006ce280:58` runs `calc_resource_caps` every
    /// frame), and `gain_tech` raises the economy flag. The AI's timber
    /// accumulator stood off by a lag; it agrees now, and nothing arrives.
    ///
    /// **83 → 53 on item 688** (`docs/AI.md` §67): thirty `SITE` rows of
    /// leader 1 gone — `SITE[1]`–`[4]`, `[8]` and `[9]` whole — and nothing
    /// arriving. `City::fix_world_vals` was the doubled site values.
    const PARTS_ON_RUN107: &[(usize, &str)] = &[
        // Item 1605: the human's census rows agree; the human leader
        // takes the sweep (`docs/AI.md` §169). None added.
        // Item 1444: 15 site fields now agree; none added.
        (0, "SITE[0].reg"),
        (0, "SITE[1].reg"),
        (0, "SITE[2].reg"),
        (0, "SITE[3].reg"),
        (0, "SITE[4].reg"),
        (0, "SITE[5].reg"),
        (0, "SITE[6].reg"),
        (0, "SITE[7].reg"),
        (0, "SITE[8].reg"),
        (0, "SITE[9].reg"),
        // `(0, "gather_stamp")` closed by item 1106: the border pass's
        // economy flag (`docs/AI.md` §84).
        // Item 2351: `scouts` agrees on both leaders, kept live by
        // `track_unit_type` (`docs/AI.md` §219).
        // Item 2384: `aggression`, compared since; parked 2385.
        (0, "aggression[1]"),
    ];

    /// The `(player, field)` pairs that part over run19's window. Filled
    /// from the first run and then pinned; `docs/AI.md` §38.
    ///
    /// **Item 368 deleted `1/other_team_terr` and
    /// `1/min_other_team_terr`**, and they are the two that matter to the
    /// make list's *values*: `ai_research::weight_total` adds `ai[5]`
    /// (twice over, under `min_other`) when the leader is behind on
    /// territory, and with both facts at nought that term could never
    /// fire. `plan_strategy@006b9620:159-166`'s loop gates on
    /// `leader_flags & 2`, `i != who` and `i >= 0` — and nothing else:
    /// bit 1 is set for **every** leader every capture prints, the
    /// human's `leader_flags 7` among them, so this crate's "every other
    /// *computer* leader" read `other_team_terr` as nought on a
    /// one-human-one-AI game, which is every capture it is diffed
    /// against. 92 fields to 90; **nothing else in the record moved**,
    /// and the Great Lakes word did not either — the six
    /// `1/MAKE[*].val` rows are unchanged, so for these four techs the
    /// territory term is not what pays. `docs/AI.md` §43.
    ///
    /// The **other two loops of the same defect stay**: `census_wars`
    /// (`1/wars`) and `census_strategy` (`1/active_wars`,
    /// `1/active_wars_with`) skip the human on the same wrong gate, and
    /// `weight_total`'s war term reads `active_wars`. Putting the human
    /// back in either takes this residue from 90 fields to **147** —
    /// the facts land and the make list then parts everywhere, because
    /// `active_wars != 0` reaches the danger and region-strategy words
    /// as well. Measured, not guessed; `docs/AI.md` §43 names it.
    ///
    /// **Item 362 deleted `1/MAKE[0].num`**, and this window is what
    /// confirms the fix against a capture rather than against a draw
    /// count: run19 is a `LEADERS=9` dump of `[8174, 8192]`, eight
    /// hundred frames before the frame the item was taken on, and the
    /// make list's `num` for the head slot has disagreed with the
    /// original's on it since the record was first compared. Carrying
    /// `create_units`' per-arm batch size through `civilian_value`
    /// (`docs/AI.md` §42) makes it agree, and the residue falls from 93
    /// fields to 92. Nothing else in the record moved.
    ///
    /// **Item 328 deleted two of them**: `0/frame_attacked` and
    /// `0/attacked_by`. `Army::find_target`'s probe writes both on the
    /// human leader it pokes (`docs/ARMY.md` §12, "The probe"), and this
    /// crate returned before reaching them until `docs/COMBAT.md` §17 was
    /// implemented — so the residue shrank from 95 fields to 93 on the
    /// same window, which is the shape a landed mechanic leaves here.
    /// **Item 327 deleted two**: `1/MAKE[3].t` and `1/MAKE[3].cat`, the
    /// 8181 Merchant §38.5 named, which this crate now offers
    /// (`docs/AI.md` §55). Its `val` still parts on 8174, three blocks
    /// before the offer, at 77/75 of the original's — §14.4's `get_cost`
    /// row. 80 → 78.
    // Item 629 took `MAKE[3].val`: the Merchants' seat (`docs/MERCHANT.md`
    // §3.2) brings the make list's values to the original's.
    ///
    /// **77 → 62 on item 688** (`docs/AI.md` §67): fifteen `SITE` rows of
    /// leader 1 gone, `SITE[2]`, `[8]` and `[9]` whole, and nothing arriving.
    /// The site values were twice and four times the original's for want of
    /// `City::fix_world_vals`.
    const PARTS_ON_RUN19: &[(usize, &str)] = &[
        // Item 1605: the human's census rows agree; the human leader
        // takes the sweep (`docs/AI.md` §169). None added.
        // Item 1444: 25 site fields now agree; none added.
        (0, "SITE[0].reg"),
        (0, "SITE[1].reg"),
        (0, "SITE[2].reg"),
        (0, "SITE[3].reg"),
        (0, "SITE[4].reg"),
        (0, "SITE[5].reg"),
        (0, "SITE[6].reg"),
        (0, "SITE[7].reg"),
        (0, "SITE[8].reg"),
        (0, "SITE[9].reg"),
        // Item 2351: `scouts` agrees on both leaders, kept live by
        // `track_unit_type` (`docs/AI.md` §219).
        // Item 2384: `aggression`, compared since; parked 2385.
        (0, "aggression[1]"),
        (1, "SITE[0].reg"),
        (1, "SITE[1].reg"),
    ];

    /// The `(player, field)` pairs that part over run91's window — the
    /// word's own. `docs/AI.md` §34, §35.
    ///
    /// Everything run84's list holds is here too (the same three families
    /// — a human whose census does not run, the sites, and named
    /// unmodelled state), and on top of it the make-list rows below the
    /// head: the offers still rank differently from the third slot down.
    ///
    /// It was **114 rows** before item 295, thirty-five of them make-list
    /// rows. The census fix took fifteen of those, and with them the
    /// whole of `bucket`, `attack`, `combat` and `non_siege` — the head
    /// is the original's Temple now and the stockpile agrees on every
    /// block of the window.
    /// Three `MAKE[i].t` rows left this list in item 323 — the tree
    /// id/`TypeIndex` correction described on [`PARTS_ON_RUN84`].
    /// **Item 368 deleted `1/other_team_terr` and
    /// `1/min_other_team_terr` here too** — 93 fields to 91. The
    /// territory census counted only computer leaders where
    /// `plan_strategy@006b9620:159` gates on `leader_flags & 2`, which
    /// every capture sets for the human. `docs/AI.md` §43.
    /// **Item 327 traded two for one**: `1/MAKE[0].t` and `1/MAKE[0].val`
    /// close with the Merchant offer (`docs/AI.md` §55), and `1/known_rares`
    /// arrives, compared for the first time — the original's sum lags its
    /// array over 7514–7583 (§55.3). 91 → 90.
    ///
    /// **90 → 85 on item 688** (`docs/AI.md` §67), all `SITE` rows of leader
    /// 1: `SITE[8]` and `SITE[9]` gone, `SITE[1]` arriving — the same sites
    /// at the original's values, in other slots.
    ///
    /// **85 → 73 on item 890** (`docs/AI.md` §77.5), all leader 1's make
    /// list: the gather offer's escrow on every exit of the head test
    /// closes `MAKE[0]`, `[1]` and `[4]`'s `escrow` and the `t`, `val` and
    /// `cat` they drove in slots 1..4. None arrived.
    const PARTS_ON_RUN91: &[(usize, &str)] = &[
        // Item 1605: the human's census rows agree; the human leader
        // takes the sweep (`docs/AI.md` §169). None added.
        // Item 1444: 35 site fields now agree; none added.
        (0, "SITE[0].reg"),
        (0, "SITE[1].reg"),
        (0, "SITE[2].reg"),
        (0, "SITE[3].reg"),
        (0, "SITE[4].reg"),
        (0, "SITE[5].reg"),
        (0, "SITE[6].reg"),
        (0, "SITE[7].reg"),
        (0, "SITE[8].reg"),
        (0, "SITE[9].reg"),
        // `(0, "gather_stamp")` closed by item 1106: the border pass's
        // economy flag (`docs/AI.md` §84).
        // Item 2351: `scouts` agrees on both leaders, kept live by
        // `track_unit_type` (`docs/AI.md` §219).
        // Item 2384: `aggression`, compared since; parked 2385.
        (0, "aggression[1]"),
        (1, "SITE[0].reg"),
        // Item 2384: `aggression`, compared since; parked 2385.
        (1, "aggression[0]"),
    ];

    /// The `(player, field)` pairs of the leader record that part over
    /// run84's window, and nothing else does — `docs/AI.md` §33.
    ///
    /// Three families, and each is one fact:
    ///
    /// - **Player 0's census is empty here**, because the sweep
    ///   (`plan_strategy`, §2.3) runs only for a computer leader in this
    ///   crate and the original runs it for the human too. Ten fields.
    /// - **The ten sites are a different list** — a known seam (§2.7);
    ///   `reg` is a whole-list row because the original writes `0` in a
    ///   site's region where this crate writes the site's own.
    /// - **The rest is unmodelled state named as such**: `tech_frame` and
    ///   its four categories (written only by `Leader::init` here),
    ///   `other_team_terr`/`min_other_team_terr` (census step 4's
    ///   other-team pass), `attack`/`defense`/`scouts`/`active` (unit
    ///   classes the sweep counts), and `gather_stamp` — the frame of the
    ///   last rate reassembly, which is a cadence rather than a value and
    ///   whose *outputs* (`resources`, `income`, `rate`) all agree.
    ///
    /// **Six `MAKE[i].t` rows left this list in item 323 and none of them
    /// was a fix**: `rows` was emitting this crate's tree id where the
    /// dump prints the original's `TypeIndex`, which agree on a good, a
    /// unit and a building and differ by one on a **tech**. Every tech
    /// offer therefore read as a divergence. run91 lost three the same
    /// way. `MAKE[3].t` here is a real one and stays.
    /// **Item 368 deleted `1/other_team_terr` and
    /// `1/min_other_team_terr` here too** — 83 fields to 81. The
    /// territory census counted only computer leaders where
    /// `plan_strategy@006b9620:159` gates on `leader_flags & 2`, which
    /// every capture sets for the human. `docs/AI.md` §43.
    ///
    /// **81 → 87 on item 688** (`docs/AI.md` §67), all `SITE` rows of leader
    /// 1: `SITE[9]`'s five gone, and `SITE[1]`, `SITE[3]` and `SITE[4].wx`
    /// arriving. With `City::fix_world_vals` the sites' values are the
    /// original's and the ten sit in different slots — a slot index is
    /// not an identity, and a site that was double scored no longer holds
    /// the slot it held.
    ///
    /// **87 → 80 on item 890** (`docs/AI.md` §77.5), all leader 1's make
    /// list: a gather offer is escrowed on every exit of
    /// `create_buildings`' head test, so `MAKE[1]`, `[3]` and `[4]`'s
    /// `escrow` close and the `t`/`val` they drove with them (`MAKE[2].val`,
    /// `MAKE[3].t`, `[3].val`, `[4].val`). None arrived.
    ///
    /// **72 → 71 on item 1377**, `1/defense`: the building lifecycle's
    /// own writers (`Build::init`, `Build::activate`, `Build::close`) move
    /// it between sweeps, and the sweep counts an unfinished site too
    /// (`docs/AI.md` §2, step 11). None arrived.
    const PARTS_ON_RUN84: &[(usize, &str)] = &[
        // Item 1605: the human's census rows and `production_step` agree; the human leader
        // takes the sweep (`docs/AI.md` §169). None added.
        // Item 1444: 40 site fields now agree; none added.
        (0, "SITE[0].reg"),
        (0, "SITE[1].reg"),
        (0, "SITE[2].reg"),
        (0, "SITE[3].reg"),
        (0, "SITE[4].reg"),
        (0, "SITE[5].reg"),
        (0, "SITE[6].reg"),
        (0, "SITE[7].reg"),
        (0, "SITE[8].reg"),
        (0, "SITE[9].reg"),
        // Item 2351: `scouts` agrees on both leaders, kept live by
        // `track_unit_type` (`docs/AI.md` §219).
        // Item 2384: `aggression`, compared since; parked 2385.
        (0, "aggression[1]"),
        (1, "SITE[0].reg"),
        (1, "SITE[1].reg"),
        (1, "SITE[3].reg"),
        // Item 2384: `aggression`, compared since; parked 2385.
        (1, "aggression[0]"),
    ];

    /// Item 303's probe: this crate's `active` against this crate's own
    /// per-type muster, frame by frame, and the original's beside them.
    #[test]
    #[ignore]
    fn probe_active_against_the_muster() {
        let Some(path) = dump("gamelog-run91-greatlakes-wordledger.txt") else {
            return;
        };
        let Some((ours, _)) = great_lakes(7514, 7599) else {
            return;
        };
        let wtext = crate::capture::read(&path);
        let wlog = Log::parse(&wtext);
        for n in 7514..=7599i64 {
            for who in 0..2usize {
                let r: std::collections::BTreeMap<String, i64> =
                    ours[&(n, who)].iter().cloned().collect();
                let sum: i64 = r
                    .iter()
                    .filter(|(k, _)| k.starts_with("num_units["))
                    .map(|(_, v)| *v)
                    .sum();
                let block = wlog.leader_block(n, who as i64).unwrap();
                let t = theirs(&block);
                eprintln!(
                    "n {n} who {who}: ours active {} sum {sum} control {}  theirs active {}                      control {}",
                    r["active"],
                    r.get("control").copied().unwrap_or(-1),
                    t["active"],
                    t.get("control").copied().unwrap_or(-1),
                );
            }
        }
    }

    /// The predictions run91's stanza is written from: what this crate
    /// holds for both leaders across run91's own window.
    #[test]
    #[ignore]
    fn probe_the_word_s_leader_record() {
        let Some((ours, _)) = great_lakes(7514, 7599) else {
            return;
        };
        for n in [7514i64, 7585, 7586, 7599] {
            for who in 0..2usize {
                let Some(r) = ours.get(&(n, who)) else {
                    continue;
                };
                let line: Vec<String> = r
                    .iter()
                    .filter(|(k, _)| {
                        k.starts_with("bucket")
                            || k.starts_with("leftover")
                            || k.starts_with("income")
                            || k.starts_with("resources")
                            || k.starts_with("escrow[")
                            || k.starts_with("econ")
                            || k.starts_with("gather_slots[")
                            || k.starts_with("filled_gather")
                    })
                    .map(|(k, v)| format!("{k}={v}"))
                    .collect();
                eprintln!("block {n} who {who}: {}", line.join(" "));
                if who == 1 {
                    let rest: Vec<String> = r
                        .iter()
                        .filter(|(k, _)| {
                            !k.contains('[')
                                || k.starts_with("resource_cap")
                                || k.starts_with("rate[")
                                || k.starts_with("over_cap")
                        })
                        .map(|(k, v)| format!("{k}={v}"))
                        .collect();
                    eprintln!("   scalars: {}", rest.join(" "));
                }
            }
        }
        // The food ladder over the window: every frame the pile moves.
        let mut prev = -1i64;
        let mut ticks = Vec::new();
        for n in 7514..=7599i64 {
            let f = ours[&(n, 1)]
                .iter()
                .find(|(k, _)| k == "bucket[0:food]")
                .map(|(_, v)| *v)
                .unwrap();
            if f != prev {
                ticks.push(format!("{n}:{f}"));
                prev = f;
            }
        }
        eprintln!("food ladder who 1: {}", ticks.join(" "));
    }

    /// The `(player, field)` pairs that part over run117's window — the
    /// 245 blocks across the market rotations at 10382 and 10582
    /// (`docs/ECONOMY.md` §13).
    ///
    /// ~~**`1/income[2:wealth]` is the one to read**~~ — read, and closed
    /// by item 661 (below). It was the successor: 960 here against the original's 992 on every block,
    /// with `resources[2:wealth]` and `rate[2:wealth]` saying the same
    /// thing twice. run107's thirty blocks at 9170–9199 carry **no**
    /// income row at all, so the 32 opens inside `(9199, 10375]` and
    /// nothing on this disk covers it. Four wealth of that gap is what
    /// this item's frame turns on.
    ///
    /// **`1/bucket[0:food]` is what is left of the word**, six blocks
    /// wide: with a purse of 124 against the original's 128 the buy
    /// pass cannot reach the food at 128 and takes the timber at 94
    /// instead, so 10577–10582 hold `94` here against `194`. The pass
    /// itself fires on the original's own frame — that is the item.
    ///
    /// The rest was standing before the window opened: `SITE[*]`'s
    /// ranking (run107's own), the human census this crate leaves at
    /// nought, `MAKE[*].city`'s ours-plus-one (gone on item 1326), and the Merchant at
    /// `MAKE[3]`/`MAKE[4]` that `civilian_value` does not offer
    /// (`docs/AI.md` §38.5).
    /// **Item 327 deleted four**: `1/MAKE[3]`'s `t` and `cat` and
    /// `1/MAKE[4]`'s `t` and `escrow` — the Merchant slots above, offered
    /// here now (`docs/AI.md` §55). 105 → 101.
    // Item 629 took `MAKE[3].val` and `MAKE[4].val`: the Merchants' seat (`docs/MERCHANT.md`
    // §3.2) brings the make list's values to the original's.
    /// **Item 644 took `1/leftover[1:timber]` (99 → 98)**: the Commerce level is read live into the
    /// caps (`Leader::gather@006ce280:58` runs `calc_resource_caps` every
    /// frame), and `gain_tech` raises the economy flag. The AI's timber
    /// accumulator stood off by a lag; it agrees now, and nothing arrives.
    /// **Item 661 took ten (98 → 88), and the successor with them**:
    /// the 32 was the two trade routes' worth, 160 against 176 with the
    /// Barracks and Stable outside Norwich (`docs/AI.md` §63). The five
    /// wealth rows and `worst_good` agree, and so does what the four wealth
    /// decided: `bucket[0:food]` and `bucket[1:timber]` across the buy, and
    /// the `MAKE[2].val` and `MAKE[9].val` it re-ranked. Nothing arrives.
    ///
    /// **88 → 61 on item 688** (`docs/AI.md` §67): twenty-seven `SITE` rows
    /// of leader 1 gone and nothing arriving.
    /// **61 → 60 on item 729** (`docs/AI.md` §71): `0/frame_attacked`, the
    /// human struck on 10233, which `Object::take_damage` stamps.
    /// **60 → 59 on item 904** (`docs/AI.md` §78): leader 1's `SITE[4].rank`,
    /// once the rock arm refuses a city site the original never listed.
    const PARTS_ON_RUN117: &[(usize, &str)] = &[
        // Item 1605: the human's census rows and `production_step` agree; the human leader
        // takes the sweep (`docs/AI.md` §169). None added.
        // Item 1444: 15 site fields now agree; none added.
        (0, "SITE[0].reg"),
        (0, "SITE[1].reg"),
        (0, "SITE[2].reg"),
        (0, "SITE[3].reg"),
        (0, "SITE[4].reg"),
        (0, "SITE[5].reg"),
        (0, "SITE[6].reg"),
        (0, "SITE[7].reg"),
        (0, "SITE[8].reg"),
        (0, "SITE[9].reg"),
        // Item 2351: `scouts` agrees on both leaders, kept live by
        // `track_unit_type` (`docs/AI.md` §219).
        // Item 2384: `aggression`, compared since; parked 2385.
        (0, "aggression[1]"),
        (1, "SITE[0].reg"),
        (1, "SITE[1].reg"),
    ];

    /// **run117's window — the leader record across two market
    /// rotations** (item 506).
    #[test]
    fn run117_s_window_is_the_leader_record_across_two_rotations() {
        const FIRST: i64 = 10_375;
        const LAST: i64 = 10_619;
        let Some(path) = dump("gamelog-run117-greatlakes-makeword2.txt") else {
            eprintln!("skipping: no run117 capture (set RON_GAMELOG_DIR)");
            return;
        };
        let Some((ours, _)) = great_lakes(FIRST, LAST) else {
            return;
        };
        let wtext = crate::capture::read(&path);
        let wlog = Log::parse(&wtext);
        let mut compared = 0usize;
        let mut blocks = 0usize;
        let mut missing: std::collections::BTreeSet<String> = Default::default();
        let mut residue: std::collections::BTreeMap<(usize, String), (usize, i64, i64, i64)> =
            Default::default();
        for n in FIRST..=LAST {
            for who in 0..2usize {
                let Some(block) = wlog.leader_block(n, who as i64) else {
                    continue;
                };
                blocks += 1;
                let t = theirs(&block);
                for (k, mine) in &ours[&(n, who)] {
                    let Some(&yours) = t.get(k) else {
                        missing.insert(k.clone());
                        continue;
                    };
                    compared += 1;
                    if *mine != yours {
                        let e = residue
                            .entry((who, k.clone()))
                            .or_insert((0, *mine, yours, n));
                        e.0 += 1;
                    }
                }
            }
        }
        eprintln!("run117 [{FIRST}, {LAST}]: {blocks} blocks, {compared} field-frames");
        for ((who, k), (n, o, t, first)) in &residue {
            eprintln!("  {who}/{k}: {n} frames, ours {o} theirs {t} on {first}");
        }
        if let Ok(w) = std::env::var("RON_LEADER_WALK") {
            for k in w.split(',') {
                let mut prev = (i64::MIN, i64::MIN);
                let mut ticks = Vec::new();
                for n in FIRST..=LAST {
                    let Some(block) = wlog.leader_block(n, 1) else {
                        continue;
                    };
                    let t = theirs(&block);
                    let Some(&yours) = t.get(k) else { continue };
                    let mine = ours[&(n, 1)]
                        .iter()
                        .find(|(a, _)| a == k)
                        .map_or(i64::MIN, |(_, v)| *v);
                    if (mine, yours) != prev {
                        ticks.push(format!("{n}:{mine}/{yours}"));
                        prev = (mine, yours);
                    }
                }
                eprintln!("  walk {k}: {}", ticks.join(" "));
            }
        }
        assert!(missing.is_empty(), "the record does not carry {missing:?}");
        assert_eq!(blocks, 490, "245 blocks, two leaders");
        assert_eq!(
            compared,
            // item 3255: +47 keys a leader (the rare masks and `rares_collected`).
            // item 3964: +5 keys a leader (`retargets` and the four garrison counts).
            // item 3969: +85 keys a leader block (the technologies' `num_queued`).
            // item 3982: +2 keys a leader block (`ages_queued`, `epochs_queued`).
            // item 4162: 593_390 -> 596_330, +6 keys a leader block (`att`, `anti_att`, `multi_diff`, `handicap`, `misery`, `city_name`).
            // item 4167: 596_330 -> 601_720, +11 keys a leader block (the three marks, `senates_built`, `scholar_militia`, the six `*_queued`).
            // item 4176: 601_720 -> 618_870, +35 keys a leader block (the damage path's fourteen printed leaves, the three stamp rows as eight cells each).
            // item 4177: 618_870 -> 625_240, +13 keys a leader block (the thirteen combat rates).
            // item 4185: 625_240 -> 629_650, +9 keys a leader block (the end of the game's six and the lost capital's three).
            // item 4187: 629_650 -> 788_900, +325 keys a leader block (`score`, `territory_high`, `tech`, `num_buildings[·]`, `high_buildings[·]`, `reg_terr[·]`).
            // item 4159 VII-b1: 788_900 -> 797_230, +17 keys a leader block (`blacken`, `dow[·]`, `broke_alliance[·]`).
            // item 4159 VII-b2: 797_230 -> 812_910, +32 keys a leader block (`tribute_stamp[·]`, `gift_stamp[·]`, `last_taunt[·]`, `taunt_frame[·]`).
            // item 4159 VII-c: 812_910 -> 820_750, +16 keys a leader block (`made_peace[·]`, `dip.treaty[·]`).
            // item 4159 VII-d: 820_750 -> 828_590, +16 keys a leader block (`counteroffer[·]`, `dip.agree[·]`).
            // item 4159's second residue: 828_590 -> 829_080, +1 key a leader block (`pop_issues`).
            // item 4159, step 4159r19: 829_080 -> 847_700, +18620: the five held rows (+38 keys a leader block; 4159r18a).
            847_700, // item 2384: +7 a leader block, `aggression[1..8]` compared
            "490 blocks of the record, every field the mapping carries"
        );
        // **The frame the item is**, read off the comparison so the dump
        // is on both sides of it: the original's food across the buy, and
        // the wealth income that decides which good the buy reaches.
        let row = |who: usize, n: i64, k: &str| -> (i64, i64) {
            let block = wlog.leader_block(n, who as i64).expect("the block");
            let t = theirs(&block);
            let mine = ours[&(n, who)]
                .iter()
                .find(|(a, _)| a == k)
                .map_or(i64::MIN, |(_, v)| *v);
            (mine, *t.get(k).expect("the key"))
        };
        // Block 10577 is the state after sim-frame 10576, the rotation's
        // `Setup`: the original has bought a hundred food and emptied its
        // purse, and both halves are in this one pair. **Since item 661
        // this crate does the same**: its purse is 128 on 10576, the four
        // wealth it was short were the trade route's 32 a frame, and the
        // route is worth the original's since the Barracks and Stable
        // joined Norwich on 8734 (`docs/AI.md` §63). Until then this crate
        // bought timber at 94 with 124: `(94, 194)` and `(30, 0)`.
        assert_eq!(
            (
                row(1, 10_576, "bucket[0:food]"),
                row(1, 10_577, "bucket[0:food]"),
                row(1, 10_576, "bucket[2:wealth]"),
                row(1, 10_577, "bucket[2:wealth]"),
            ),
            ((93, 93), (194, 194), (128, 128), (0, 0)),
            "run117's buy frame moved — both sides buy a hundred food for 128 \
             on sim-frame 10576 and empty the purse"
        );
        assert_eq!(
            row(1, 10_582, "income[2:wealth]"),
            (992, 992),
            "the wealth income moved — 960 against 992 until item 661 \
             (`docs/ECONOMY.md` §13.4, `docs/AI.md` §63)"
        );
        let parting: Vec<(usize, &str)> = residue.keys().map(|(w, k)| (*w, k.as_str())).collect();
        assert_eq!(
            parting,
            PARTS_ON_RUN117,
            "run117's leader residue moved: {} fields",
            parting.len()
        );
    }

    /// How a held-out leaf shows in the kept dumps (item 4162's census,
    /// `docs/LEADERS.md`'s head): moving (nonzero or changing in at least
    /// one scored dump), constant (one nonzero value, never changing),
    /// quiet (the clear's value everywhere), or not printed at all.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Seen {
        Moves,
        Constant,
        Quiet,
        Unprinted,
    }
    use Seen::*;

    /// **The census of the leaders line's held-out leaves against the
    /// level-9 `LEADERDATA` record** (item 4162): each leaf of
    /// `LEADERS_HELD_OUT` as it stood at 98 names, plus `att` (4154's, moved
    /// to [`rows`] here), with the key `LeaderData::log_data@006e5110`
    /// prints it under — `None` for a leaf the record does not print, so
    /// only the checksum line can back it — and how it shows across the
    /// 1,128 scored kept dumps that print the record (the 20 held-out
    /// battery dumps are not counted, DECISIONS 61 §6). `tech.ptr` is the
    /// 806-bit mask the record prints as `bits 806`; [`theirs`] reads the
    /// three 44-bit masks and not this one.
    const CENSUS: &[(&str, Option<&str>, Seen)] = &[
        ("air_queued", Some("air_queued"), Moves),
        ("ally_stamp", Some("ally_stamp[scan]"), Moves),
        ("anti_att", Some("anti_att"), Moves),
        ("att", Some("att"), Moves),
        ("attack_stamp", Some("attack_stamp[scan]"), Moves),
        ("attrition_stamp", Some("attrition_stamp"), Moves),
        ("attrition_stamp2", Some("attrition_stamp2"), Moves),
        ("attrition_stamp3", Some("attrition_stamp3"), Moves),
        ("average_damage_rate", Some("average_damage_rate"), Moves),
        ("average_death_rate", Some("average_death_rate"), Moves),
        ("average_hit_rate", Some("average_hit_rate"), Moves),
        ("average_kill_rate", Some("average_kill_rate"), Moves),
        ("barracks_queued", Some("barracks_queued"), Moves),
        ("blacken", Some("blacken"), Quiet),
        ("broke_alliance", Some("broke_alliance[scan]"), Quiet),
        ("buildings_lost", Some("buildings_lost"), Moves),
        ("buildings_razed", Some("buildings_razed"), Moves),
        ("cannon_time", None, Unprinted),
        ("city_name", Some("city_name"), Moves),
        ("combat_queued", Some("combat_queued"), Moves),
        ("counteroffer", Some("counteroffer[scan]"), Quiet),
        ("ctw_hero_stamp", Some("ctw_hero_stamp"), Quiet),
        ("damage_current_frame", Some("damage_current_frame"), Moves),
        (
            "damage_fifteen_seconds",
            Some("damage_fifteen_seconds"),
            Moves,
        ),
        ("deaths_current_frame", Some("deaths_current_frame"), Moves),
        (
            "deaths_fifteen_seconds",
            Some("deaths_fifteen_seconds"),
            Moves,
        ),
        ("defeat_stamp", Some("defeat_stamp"), Moves),
        ("defeat_type", Some("defeat_type"), Moves),
        ("defeated_by", Some("defeated_by"), Moves),
        ("dock_queued", Some("dock_queued"), Moves),
        ("dow", Some("dow[scan]"), Moves),
        ("factory_queued", Some("factory_queued"), Moves),
        ("fort_mark", Some("fort_mark"), Moves),
        ("forts_built", None, Unprinted),
        ("frame_battle", Some("frame_battle"), Moves),
        ("gift_stamp", Some("gift_stamp[scan]"), Moves),
        ("give_att_disabled", None, Unprinted),
        ("good_deeds", Some("good_deeds[scan]"), Quiet),
        ("handicap", Some("handicap"), Quiet),
        ("high_buildings", Some("high_buildings[scan]"), Moves),
        ("hire_stamp", Some("hire_stamp[scan]"), Quiet),
        ("hire_who", Some("hire_who[scan]"), Quiet),
        ("hits_current_frame", Some("hits_current_frame"), Moves),
        ("hits_fifteen_seconds", Some("hits_fifteen_seconds"), Moves),
        ("incoming", None, Unprinted),
        ("incoming_taunt", None, Unprinted),
        ("incoming_taunt_frame", None, Unprinted),
        ("incoming_taunt_who", None, Unprinted),
        ("kills_current_frame", Some("kills_current_frame"), Moves),
        (
            "kills_fifteen_seconds",
            Some("kills_fifteen_seconds"),
            Moves,
        ),
        ("last_building_finished", None, Unprinted),
        ("last_spoke", Some("last_spoke[scan]"), Quiet),
        ("last_taunt", Some("last_taunt[scan]"), Moves),
        ("last_unit_finished", None, Unprinted),
        (
            "lost_capital_modifier",
            Some("lost_capital_modifier"),
            Moves,
        ),
        ("lost_capital_stamp", Some("lost_capital_stamp"), Moves),
        ("lost_capital_timer", Some("lost_capital_timer"), Moves),
        ("made_peace", Some("made_peace[scan]"), Quiet),
        ("misery", Some("misery"), Quiet),
        ("missiles_used", Some("missiles_used"), Moves),
        ("multi_diff", Some("multi_diff"), Constant),
        ("nukes_launched", Some("nukes_launched"), Quiet),
        ("oil_well_mark", Some("oil_well_mark"), Moves),
        ("pop_issues", Some("pop_issues"), Moves),
        ("raid_stamp", Some("raid_stamp[scan]"), Moves),
        ("reg_terr", Some("reg_terr[scan]"), Moves),
        ("repair_stamp", Some("repair_stamp"), Quiet),
        ("scholar_militia", Some("scholar_militia"), Quiet),
        ("score", Some("score"), Moves),
        ("score_buildings", None, Unprinted),
        ("score_combat", None, Unprinted),
        ("score_economy", None, Unprinted),
        ("score_explored", None, Unprinted),
        ("score_pop", None, Unprinted),
        ("score_research", None, Unprinted),
        ("score_territory", None, Unprinted),
        ("score_unit_upgrades", None, Unprinted),
        ("score_units", None, Unprinted),
        ("score_units_2", None, Unprinted),
        ("score_wonders", None, Unprinted),
        ("senates_built", Some("senates_built"), Moves),
        ("stable_queued", Some("stable_queued"), Moves),
        ("supply_mark", Some("supply_mark"), Moves),
        ("taunt_frame", Some("taunt_frame[scan]"), Moves),
        ("tech.ptr", Some("bits 806"), Moves),
        ("territory_high", Some("territory_high"), Moves),
        ("tribute_demanded", Some("tribute_demanded[scan]"), Quiet),
        ("tribute_received", None, Unprinted),
        ("tribute_sent", None, Unprinted),
        ("tribute_stamp", Some("tribute_stamp[scan]"), Moves),
        ("tributes", Some("tributes[scan]"), Quiet),
        ("units_bribed", None, Unprinted),
        ("units_killed", Some("units_killed"), Moves),
        ("units_lost", Some("units_lost"), Moves),
        ("victory_type", Some("victory_type"), Moves),
        ("wonders_built", None, Unprinted),
        ("wonders_held", None, Unprinted),
        ("wonderwin_stamp", Some("wonderwin_stamp"), Moves),
        ("wonderwin_timer", Some("wonderwin_timer"), Moves),
    ];

    /// The census holds every leaf the leaders line is still held out on.
    #[test]
    fn the_census_covers_every_held_out_leaf() {
        let held: Vec<&str> = crate::diff::checksum_lines::LEADERS_HELD_OUT
            .iter()
            .map(|(n, _)| n.trim_end_matches(" (unheld)"))
            .collect();
        let missing: Vec<&&str> = held
            .iter()
            .filter(|n| !CENSUS.iter().any(|(c, _, _)| c == *n))
            .collect();
        assert!(
            missing.is_empty(),
            "held out and not in the census: {missing:?}"
        );
        let counts = |s: Seen| CENSUS.iter().filter(|(_, _, x)| *x == s).count();
        assert_eq!(
            (
                counts(Moves),
                counts(Constant),
                counts(Quiet),
                counts(Unprinted)
            ),
            (57, 1, 16, 25),
            "the census's piles"
        );
        // A printed leaf names its key, an unprinted one none.
        for (leaf, key, seen) in CENSUS {
            assert_eq!(key.is_none(), *seen == Unprinted, "{leaf}");
        }
    }

    /// **The census is the dump's, and the reader sees what it says**
    /// (item 4162): on run647's start `FULL DUMP` (a scored lobby,
    /// `diff::russian_word`), every leaf the census calls printed is printed
    /// under its key on both leaders' records, and every leaf it calls
    /// unprinted is printed under neither its name nor `name[scan]`. And a
    /// census leaf that [`rows`] compares is one [`theirs`] parses off the
    /// record: a key nothing parses cannot part.
    #[test]
    fn the_census_split_is_the_record_s_own() {
        use crate::diff::russian_word::RUSSIAN;
        let Some(inst) = install() else { return };
        let Some(path) = dump(RUSSIAN.start) else {
            eprintln!("skipping: no {} (set RON_GAMELOG_DIR)", RUSSIAN.start);
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let text = crate::capture::read(&path);
        let log = Log::parse(&text);
        let built = build_sim(&loaded, &log.initial().unwrap(), Tuning::RON);
        let game = log.game().expect("a GAME block");
        let start = game
            .children()
            .take_while(|b| !b.name().starts_with("FRAME"))
            .find(|b| b.name() == "FULL DUMP")
            .expect("the start's FULL DUMP");
        let mut compared = Vec::new();
        for who in 0..2usize {
            let block = start
                .kids("LEADERDATA")
                .find(|l| l.int("who") == Some(who as i64))
                .expect("the start's leader record");
            let t = theirs(&block);
            let ours: std::collections::BTreeMap<String, i64> =
                rows(&loaded, &built, who).into_iter().collect();
            for (leaf, key, _) in CENSUS {
                match key {
                    Some("bits 806") => assert!(
                        block.all("bits").iter().any(|b| b.trim() == "806"),
                        "who {who}: the 806-bit tech mask"
                    ),
                    Some(k) => assert!(!block.all(k).is_empty(), "who {who}: {leaf} under {k}"),
                    None => assert!(
                        block.all(leaf).is_empty()
                            && block.all(&format!("{leaf}[scan]")).is_empty(),
                        "who {who}: {leaf} is printed after all"
                    ),
                }
                // A row the record prints `[scan]` is compared under
                // `name[i]` (item 4176's three victim stamp rows).
                let row = format!("{leaf}[0]");
                let key = if ours.contains_key(*leaf) {
                    Some(leaf.to_string())
                } else {
                    ours.contains_key(&row).then_some(row)
                };
                if let Some(k) = key {
                    let y = t
                        .get(&k)
                        .unwrap_or_else(|| panic!("{leaf} is compared and not parsed"));
                    compared.push((who, *leaf, ours[&k], *y));
                }
            }
        }
        eprintln!("census leaves compared at run647's start: {compared:?}");
        let names: std::collections::BTreeSet<&str> = compared.iter().map(|c| c.1).collect();
        assert_eq!(
            names.into_iter().collect::<Vec<_>>(),
            [
                "air_queued",
                "ally_stamp",
                "anti_att",
                "att",
                "attack_stamp",
                "attrition_stamp",
                "attrition_stamp2",
                "attrition_stamp3",
                "average_damage_rate",
                "average_death_rate",
                "average_hit_rate",
                "average_kill_rate",
                "barracks_queued",
                // Item 4159's step VII-b1: the declaration's three.
                "blacken",
                "broke_alliance",
                "buildings_lost",
                "buildings_razed",
                "city_name",
                "combat_queued",
                // Item 4159's step VII-d: the alliance found short.
                "counteroffer",
                "ctw_hero_stamp",
                "damage_current_frame",
                "damage_fifteen_seconds",
                "deaths_current_frame",
                "deaths_fifteen_seconds",
                "defeat_stamp",
                "defeat_type",
                "defeated_by",
                "dock_queued",
                "dow",
                "factory_queued",
                "fort_mark",
                "frame_battle",
                // Item 4159's step VII-b2: the taunt's answer's four rows.
                "gift_stamp",
                // Item 4159's eighteenth residue: the five printed rows
                // still held out, compared so the probe is sighted.
                "good_deeds",
                "handicap",
                "high_buildings",
                "hire_stamp",
                "hire_who",
                "hits_current_frame",
                "hits_fifteen_seconds",
                "kills_current_frame",
                "kills_fifteen_seconds",
                "last_taunt",
                "lost_capital_modifier",
                "lost_capital_stamp",
                "lost_capital_timer",
                // Item 4159's step VII-c: the accepted peace's stamp.
                "made_peace",
                "misery",
                "missiles_used",
                "multi_diff",
                "nukes_launched",
                "oil_well_mark",
                // Item 4159's second residue: `pop_issues`, compared since.
                "pop_issues",
                "raid_stamp",
                "reg_terr",
                "repair_stamp",
                "scholar_militia",
                "score",
                "senates_built",
                "stable_queued",
                "supply_mark",
                "taunt_frame",
                "territory_high",
                "tribute_demanded",
                "tribute_stamp",
                "tributes",
                "units_killed",
                "units_lost",
                "victory_type",
                "wonderwin_stamp",
                "wonderwin_timer"
            ],
            "the census leaves rows compares"
        );
    }

    /// Item 4185's divisor: the Standard map size every `Game::*_timer` and
    /// `Game::retake_capital` scales by
    /// (`sim::leaders::endgame::STANDARD_MAP_SIZE`, `docs/LEADERS.md` §10.3)
    /// is the install's `mapsizes` record 3.
    #[test]
    fn the_timers_divide_by_the_install_s_standard_map_size() {
        let Some(inst) = install() else { return };
        assert_eq!(
            crate::mapgen::standard_map_size(inst.root()),
            Some(sim::leaders::endgame::STANDARD_MAP_SIZE)
        );
    }

    /// The two sides of `anti_att`'s print: a single's bits and the dump's
    /// `%f` text land on the same millionths for the table's patterns
    /// (`docs/LEADERS.md` §6.2), and a near miss parts.
    #[test]
    fn a_single_and_its_print_are_the_same_millionths() {
        use super::{millionths, print_millionths};
        for (bits, text) in [
            (0x4380_0000, "256.000000"),
            (0x43aa_aaab, "341.333344"),
            (0x442a_aaac, "682.666748"),
            (0x4500_0000, "2048.000000"),
            (0, "0.000000"),
        ] {
            assert_eq!(Some(millionths(bits)), print_millionths(text), "{bits:#x}");
        }
        assert_ne!(
            Some(millionths(0x442a_aaab)),
            print_millionths("682.666748")
        );
        assert_eq!(print_millionths("256"), None);
        assert_eq!(print_millionths("256.00"), None);
    }

    /// **Item 4167's records and counters, end to end** on run647's start
    /// (`docs/LEADERS.md` §13.2): two forts activated take records 0 and 1
    /// and step `forts_built` twice; closing the top one walks the mark down
    /// and leaves the count; an oil well takes and gives back its record (a
    /// gatherer type); and two wonders step `wonders_built` and
    /// `wonders_held`, a close lowering neither. Also §13.6's open
    /// question: the tree files exactly seventeen wonders, the ones
    /// `wonder_line` holds.
    #[test]
    fn the_marks_follow_activation_and_close() {
        use crate::diff::russian_word::RUSSIAN;
        let Some(inst) = install() else { return };
        let Some(path) = dump(RUSSIAN.start) else {
            eprintln!("skipping: no {} (set RON_GAMELOG_DIR)", RUSSIAN.start);
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let text = crate::capture::read(&path);
        let log = Log::parse(&text);
        let mut built = build_sim(&loaded, &log.initial().unwrap(), Tuning::RON);
        let s = &mut built.sim;
        let n = s.tables.build_types.len();
        let wonders: Vec<usize> = (0..n).filter(|&t| s.is_counted_wonder(t)).collect();
        assert_eq!(wonders.len(), 17, "0x20e..=0x21e");
        for t in 0..n {
            assert_eq!(s.is_counted_wonder(t), s.is_wonder_building(t), "{t}");
        }
        let spot = |k: i32| sim::Pos::new(4000 + k * 400, 4000);
        let fort = loaded.build_named("Fort").expect("a Fort type");
        let a = s.setup().init_build(1, fort, spot(0), false);
        s.setup().activate(a, false, true);
        let b = s.setup().init_build(1, fort, spot(4), false);
        s.setup().activate(b, false, true);
        let forts = |s: &sim::Sim| (s.leader_fort_mark(1), s.leader_forts_built(1));
        assert_eq!(forts(s), (2, 2));
        s.setup().close_building(b, false);
        assert_eq!(forts(s), (1, 2), "the mark walks down, the count stays");
        s.setup().close_building(a, false);
        assert_eq!(forts(s), (0, 2));
        assert_eq!(s.leader_fort_mark(0), 0, "the other leader's list");
        let well = loaded.build_named("Oil Well").expect("an Oil Well type");
        assert_ne!(
            s.tables.build_types[well].flags & sim::cities::build::flags::GATHERER,
            0,
            "a gatherer, so its close gives the record back"
        );
        let w = s.setup().init_build(1, well, spot(8), false);
        s.setup().activate(w, false, true);
        assert_eq!(s.leader_oil_well_mark(1), 1);
        s.setup().close_building(w, false);
        assert_eq!(s.leader_oil_well_mark(1), 0);
        let held = |s: &sim::Sim| (s.leader_wonders_built(1), s.leader_wonders_held(1));
        assert_eq!(held(s), (0, 0));
        let p = s.setup().init_build(1, wonders[0], spot(12), false);
        s.setup().activate(p, false, true);
        let q = s.setup().init_build(1, wonders[1], spot(20), false);
        s.setup().activate(q, false, true);
        assert_eq!(held(s), (2, 2));
        s.setup().close_building(p, false);
        assert_eq!(held(s), (2, 2), "never lowered");
    }
}
