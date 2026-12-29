//! **The siblings of nine mended reads, listed and read at their addresses**
//! (item 5062; DECISIONS 162 §3, 163 §3, 175 §5, 176 §4).
//!
//! Nine rules each moved one read and left its siblings unread. A leaf whose
//! fix moves one read is booked with a lister of every such read, crate-wide:
//! this file is that lister, and its tests hold it to the source.
//!
//! - [`SITES`] names every site of each family, by file and enclosing
//!   function, beside the original's read at the same place and the verdict
//!   of reading the two side by side.
//! - [`every_site_of_a_listed_family_is_a_row`] scans the crate's production
//!   source for each greppable family's spelling and fails on a site no row
//!   names, or a row that names no site: a new caller of `Sim::active` lands
//!   with its reading or the build is red.
//! - [`the_lister_s_count_is_pinned`] holds the item's count: the sites read
//!   at their address, of the lister's total.
//! - [`every_row_cites_its_function_by_the_export`] checks each address
//!   against the decompile export's `INDEX.tsv` where the export is on the
//!   machine.
//!
//! The families (the item's three, as the readings found them):
//!
//! 1. **A live test.** `Sim::active` / `Sim::struck` / `Sim::slot_live`
//!    against the slot's `ObjectData +0x8 & 1` (items 5041, 5044; parked
//!    5044a), and a dead slot's fields read past `alive()` (5059, 5076;
//!    parked 5076a, 5070a).
//! 2. **A read off the wrong holder.** A unit's attack copy
//!    (`combat.target`, `combat.mandatory`) where the original reads an
//!    order (5029a); the units' chain without its buildings (5050b).
//! 3. **A slot where the original holds an object number** (5054a, 5069a,
//!    5073a, 5075a).
//! 4. **`World::tregion_alt`'s callers** against `get_tregion`'s unbounded
//!    flat read (5030a).
//! 5. **`Unit::alive`'s callers** (item 5454; DECISIONS 203 §2): every
//!    production `.alive()`, a row a site, read by five readers against the
//!    slot's bit, the map and hit points. Its rows are [`alive::ALIVE`].

use crate::no_float::source_files;

mod alive;

/// A family of sibling reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Family {
    /// A caller of `Sim::active(Obj)`.
    Active,
    /// A caller of `Sim::struck(Obj)`.
    Struck,
    /// A caller of `Sim::slot_live(Obj)`.
    SlotLive,
    /// A caller of `Sim::collider_of` (a collider's slot, alive or not).
    ColliderOf,
    /// A read of a unit's attack copy, `combat.target` / `combat.mandatory`.
    AttackCopy,
    /// A walker of the units-only chain, `Sim::cell_chain`.
    CellChain,
    /// A caller of `World::tregion_alt`.
    Tregion,
    /// A caller of `Unit::alive` (item 5454), a row a site
    /// ([`alive::ALIVE`]).
    Alive,
    /// A slot where the original holds an object number — named sites, not
    /// a spelling: held by their needle's presence, not exhaustively.
    ObjectNumber,
    /// A former [`Family::AttackCopy`] site that now reads the action
    /// order's own attack (`action_attack_pair`, `_target`, `_mandatory`,
    /// `action_target_standing`, or the order's pair through
    /// `object_holding`), as the original reads vslot `+0x3c`/`+0x50`/
    /// `+0xb4`/`+0xcc`'s record (item 5084). Named sites held by their
    /// needle, as [`Family::ObjectNumber`]'s are: the helpers have callers
    /// no reading of this lister covers.
    ActionOrder,
}

impl Family {
    /// The spellings that make a production line a site of the family, and
    /// the spellings that exempt it (a definition, a write). `None`: the
    /// family is not greppable and its rows are held by their needle alone.
    fn spelling(self) -> Option<(&'static [&'static str], &'static [&'static str])> {
        Some(match self {
            Family::Active => (
                &[
                    "self.active(",
                    "sim.active(",
                    "self.s.active(",
                    "Self::active(",
                ],
                &["fn active("],
            ),
            Family::Struck => (&[".struck(", "Self::struck("], &["fn struck("]),
            Family::SlotLive => (&[".slot_live(", "Self::slot_live("], &["fn slot_live("]),
            Family::ColliderOf => (&["collider_of("], &["fn collider_of("]),
            Family::AttackCopy => (
                &["combat.target", "combat.mandatory"],
                &["combat.target =", "combat.mandatory ="],
            ),
            Family::CellChain => (&["cell_chain("], &["fn cell_chain("]),
            Family::Tregion => (&["tregion_alt("], &["fn tregion_alt("]),
            // `Unit::alive)` is the call by path (item 5489): `unit_by_o`
            // hands the predicate over, so its own callers are the sites.
            Family::Alive => (
                &[".alive()", "Unit::alive)", "unit_by_o("],
                &["fn alive(", "fn unit_by_o("],
            ),
            Family::ObjectNumber | Family::ActionOrder => return None,
        })
    }
}

/// What reading the site beside the original's found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Verdict {
    /// The same predicate on the same holder; the family's corner cannot
    /// part it here.
    Agrees,
    /// The original's read differs and this crate now reads it (the item
    /// that built it named).
    Built(&'static str),
    /// Read at its address: no original at this site (a view, a seam that
    /// answers in place of an arm this crate does not carry).
    NoCounterpart,
    /// The original's read differs and is not built; the input that parts
    /// them, and why it stands (a build that parts a whole game stops the
    /// item; a corner no run reaches is parked).
    Differs(&'static str),
    /// Not yet read at its address.
    Unread,
}

impl Verdict {
    /// A site read at its address: every verdict but [`Verdict::Unread`].
    fn read(self) -> bool {
        !matches!(self, Verdict::Unread)
    }
}

/// One site: `hits` lines of `family` in `file`'s function `func`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Site {
    pub family: Family,
    /// Relative to `crates/sim/src/`.
    pub file: &'static str,
    /// The enclosing `fn`'s name.
    pub func: &'static str,
    /// The family's lines in the function (an [`Family::ObjectNumber`]
    /// row: 1, its needle's presence).
    pub hits: usize,
    /// The original's read at the same place: `Name@address:line`, or the
    /// instruction address; empty for [`Verdict::NoCounterpart`].
    pub original: &'static str,
    pub verdict: Verdict,
    /// [`Family::ObjectNumber`] and [`Family::ActionOrder`] only: a spelling
    /// the function must hold.
    pub needle: &'static str,
}

const fn site(
    family: Family,
    file: &'static str,
    func: &'static str,
    hits: usize,
    original: &'static str,
    verdict: Verdict,
) -> Site {
    Site {
        family,
        file,
        func,
        hits,
        original,
        verdict,
        needle: "",
    }
}

/// A [`Family::ObjectNumber`] row, held by its function's presence.
const fn obj(
    file: &'static str,
    func: &'static str,
    original: &'static str,
    verdict: Verdict,
) -> Site {
    Site {
        family: Family::ObjectNumber,
        file,
        func,
        hits: 1,
        original,
        verdict,
        needle: func,
    }
}

/// A [`Family::ActionOrder`] row (item 5084), held by `needle` in its
/// function.
const fn act(
    file: &'static str,
    func: &'static str,
    needle: &'static str,
    original: &'static str,
    verdict: Verdict,
) -> Site {
    Site {
        family: Family::ActionOrder,
        file,
        func,
        hits: 1,
        original,
        verdict,
        needle,
    }
}

use Family::*;
use Verdict::*;

/// Every site, family by family, at the tree of item 5062.
pub(crate) const SITES: &[Site] = &[
    // Active
    site(
        Active,
        "air/airbase.rs",
        "train_first_point",
        1,
        "Build::train@0062f9b0",
        Agrees,
    ),
    site(
        Active,
        "combat/fight/acquire.rs",
        "find_nearby_target_as",
        1,
        "Object::find_nearby_target@00648da0:283",
        Agrees,
    ),
    site(
        Active,
        "combat/fight/stats.rs",
        "struck",
        1,
        "Ammo::hit_target@00678f90:12",
        Agrees,
    ),
    site(
        Active,
        "combat/fight/target_valid.rs",
        "valid_target_const",
        1,
        "ObjectData::valid_target_const@006472c0:23",
        Agrees,
    ),
    site(
        Active,
        "combat/nuke.rs",
        "nuke_do_damage",
        1,
        "Nuke::do_damage@0092bc80:153",
        Agrees,
    ),
    site(
        Active,
        "orders/moving.rs",
        "do_move",
        1,
        "Unit::do_move@005f7b30",
        Agrees,
    ),
    // Struck
    site(
        Struck,
        "combat/fight/acquire.rs",
        "find_nearby_target_as",
        1,
        "Object::find_nearby_target@00648da0:283",
        Agrees,
    ),
    site(
        Struck,
        "combat/fight/projectiles.rs",
        "building_under",
        1,
        "ObjectsData::find_building_at@0065ab40:44",
        Agrees,
    ),
    site(
        Struck,
        "combat/fight/projectiles.rs",
        "hit_target",
        1,
        "Ammo::hit_target@00678f90:12",
        Agrees,
    ),
    site(
        Struck,
        "combat/fight/projectiles.rs",
        "land",
        1,
        "Ammo::do_damage@00678060:76",
        Agrees,
    ),
    site(
        Struck,
        "combat/fight/projectiles.rs",
        "process_building_combat",
        1,
        "Objects::process_all@0065dce0:60",
        Agrees,
    ),
    site(
        Struck,
        "combat/fight/projectiles.rs",
        "splash_enters",
        1,
        "Ammo::do_damage@00678060:393",
        Agrees,
    ),
    site(
        Struck,
        "combat/fight/target_valid.rs",
        "valid_target_const",
        1,
        "ObjectData::valid_target_const@006472c0:23",
        Agrees,
    ),
    site(
        Struck,
        "combat/nuke.rs",
        "nuke_ring_strike",
        1,
        "Nuke::do_damage@0092bc80:229",
        Agrees,
    ),
    site(
        Struck,
        "groups/group/actions.rs",
        "group_action_attack",
        1,
        "Group::action_attack@00712490:67",
        Differs("A-live#A18; built by item 5087, it parted run1994 and run1954 at 13203"),
    ),
    site(
        Struck,
        "groups/group/actions.rs",
        "group_action_attack_slot",
        1,
        "Group::action_attack@00712490:67",
        Built(
            "item 5200: finish_insert's case 10 alone takes a dead unit's slot (row 65's \
             ATTACK 1/46 on 6582); a building keeps struck",
        ),
    ),
    site(
        Struck,
        "units/anim.rs",
        "guy_release_events",
        1,
        "Guy::execute_events@005d99c0:184",
        Agrees,
    ),
    // SlotLive
    site(
        SlotLive,
        "air.rs",
        "home_flagged",
        1,
        "Unit::do_air_patrol@005ea620",
        Agrees,
    ),
    site(
        SlotLive,
        "groups/group/actions.rs",
        "group_action_attack_buildings",
        1,
        "CommandPackage::process_attack@00949c30:53",
        Agrees,
    ),
    site(
        SlotLive,
        "air/deck.rs",
        "patrol_last",
        1,
        "Unit::do_strafe@005eab00",
        Agrees,
    ),
    site(
        SlotLive,
        "air.rs",
        "is_flying_low",
        2,
        "UnitData::is_flying_low@0060a140",
        Agrees,
    ),
    site(
        SlotLive,
        "combat/cavarch.rs",
        "cavarch_fight",
        1,
        "Unit::cavarch_fight@005ff4b0",
        NoCounterpart,
    ),
    site(
        SlotLive,
        "combat/fight/attack_step.rs",
        "set_all_pivots",
        1,
        "Guy::set_all_pivots@005d8bc0",
        Agrees,
    ),
    site(
        SlotLive,
        "combat/fight/delivery.rs",
        "bump_dead_shooter",
        1,
        "Ammo::inc_time@0067d380",
        Agrees,
    ),
    site(
        SlotLive,
        "combat/fight/delivery.rs",
        "take_damage_typed",
        1,
        "Object::take_damage@00652020:546",
        Agrees,
    ),
    site(
        SlotLive,
        "combat/fight/projectiles.rs",
        "guided_closes",
        1,
        "Ammo::inc_time@0067d380",
        Agrees,
    ),
    site(
        SlotLive,
        "combat/fight/projectiles.rs",
        "land",
        1,
        "Ammo::do_damage@00678060:76",
        Agrees,
    ),
    site(
        SlotLive,
        "combat/fight/projectiles.rs",
        "turn_air_defense",
        1,
        "Build::process@0061edf0",
        Agrees,
    ),
    site(
        SlotLive,
        "orders/do_attack/live.rs",
        "track_target",
        1,
        "Ammo::inc_time@0067d380",
        Agrees,
    ),
    site(
        SlotLive,
        "units/anim.rs",
        "guy_release_events",
        2,
        "Guy::execute_events@005d99c0:184; Guy::execute_events@005d99c0:193",
        Agrees,
    ),
    // SlotLive, built by item 5087: `do_damage`'s head asked `struck` where
    // the original asks nothing, and `take_damage`'s own `& 1` answers.
    site(
        SlotLive,
        "combat/fight/delivery.rs",
        "take_damage_typed",
        1,
        "Object::take_damage@00652020:56; Object::do_damage@0064a480:133",
        Built("5087 A-live#A19"),
    ),
    // SlotLive, built by item 5432 (`docs/RECGAME.md` §197): the cast's
    // liveness kill after the pair, on the target's `flags & 1`, where it
    // read hit points ahead of the pair.
    site(
        SlotLive,
        "spells/cast.rs",
        "do_cast_targeted",
        1,
        "Unit::do_cast@005ebfe0:478",
        Built("5432"),
    ),
    // SlotLive, built by item 5082: the six `Sim::active` callers where the
    // original asks the slot's `+8 & 1` alone.
    site(
        SlotLive,
        "ai/army.rs",
        "do_defending",
        1,
        "Army::do_defending@006f4070:26",
        Built("5082 A-live#A11"),
    ),
    site(
        SlotLive,
        "ai/army.rs",
        "target_valid",
        1,
        "Army::do_marching@006f3df0:25",
        Built("5082 A-live#A12"),
    ),
    site(
        SlotLive,
        "air.rs",
        "air_round_misses",
        1,
        "Ammo::init@0067bbf0:179",
        Built("5082 A-live#A2"),
    ),
    site(
        SlotLive,
        "air.rs",
        "wall_anti_air",
        1,
        "Wall::inc_time@0063fb60:~290",
        Built("5082 A-live#A1"),
    ),
    site(
        SlotLive,
        "combat/fight/attack_step.rs",
        "building_side",
        1,
        "Unit::fight@005fd4d0",
        Built("5082 A-live#A3"),
    ),
    site(
        SlotLive,
        "orders/think.rs",
        "change_target",
        1,
        "Unit::change_target@005e36c0:39",
        Built("5082 A-live#A14"),
    ),
    // ColliderOf
    site(
        ColliderOf,
        "movement/collide.rs",
        "enemy_ladder_arm_c",
        1,
        "Unit::resolve_unit_collision@005f9d30:194; Unit::resolve_unit_collision@005f9d30:242",
        Built("5087 A-live#A34"),
    ),
    site(
        ColliderOf,
        "movement/collide.rs",
        "resolve_unit_collision",
        1,
        "Unit::resolve_unit_collision@005f9d30:82",
        Agrees,
    ),
    site(
        ColliderOf,
        "orders/group_move.rs",
        "action_attack",
        1,
        "Group::action_attack@00712490",
        Agrees,
    ),
    site(
        ColliderOf,
        "orders/group_move.rs",
        "valid_target",
        1,
        "Object::valid_target@00648ba0",
        Agrees,
    ),
    site(
        ColliderOf,
        "orders/moving.rs",
        "follower_attack_hand_off",
        1,
        "Object::valid_target@00648ba0",
        Agrees,
    ),
    // AttackCopy
    site(
        AttackCopy,
        "ai/army.rs",
        "think_attack_merchant",
        1,
        "Unit::think_attack@005f5a80:150",
        Agrees,
    ),
    site(
        AttackCopy,
        "checksum/units.rs",
        "unit_object_bytes",
        1,
        "",
        Unread,
    ),
    site(
        AttackCopy,
        "combat/fight/acquire.rs",
        "find_nearby_target_as",
        1,
        "",
        Unread,
    ),
    site(
        AttackCopy,
        "combat/fight/attack_step.rs",
        "bump_targeted",
        1,
        "",
        Unread,
    ),
    site(
        AttackCopy,
        "orders/think.rs",
        "think_past_gate",
        2,
        "Unit::think_attack@005f5a80; Unit::think_attack@005f5a80:170",
        Agrees,
    ),
    site(
        AttackCopy,
        "units/process.rs",
        "process_unit",
        1,
        "",
        Unread,
    ),
    // ActionOrder, built by item 5084: the attack copy's twelve differing
    // sites now read the action order's own record.
    act(
        "ai/army.rs",
        "army_engagement_seed",
        "action_attack_pair(",
        "Army::engagement@006f5160",
        Built("5084 B-holder#1.20"),
    ),
    act(
        "cities/site_recruit.rs",
        "action_targets_building",
        "action_attack_pair(",
        "Search::valid_filter@0067dbb0",
        Built("5084 B-holder#1.2"),
    ),
    act(
        "groups/attack_view.rs",
        "update_action_rec",
        "action_attack_target(",
        "Group::action_attack@00712490:374",
        Built("5084 B-holder#1.1"),
    ),
    act(
        "movement/collide.rs",
        "enemy_ladder_arm_c",
        "action_attack_mandatory(",
        "Unit::resolve_unit_collision@005f9d30:184; Unit::resolve_unit_collision@005f9d30:198",
        Built("5084 B-holder#1.4 B-holder#1.5"),
    ),
    act(
        "movement/collide.rs",
        "resolve_unit_collision",
        "action_attack_pair(",
        "Unit::resolve_unit_collision@005f9d30:156",
        Built("5084 B-holder#1.3"),
    ),
    act(
        "orders/group_move.rs",
        "action_target_dist",
        "object_holding(",
        "Unit::do_group_move@005e79a0:58",
        Built("5084 B-holder#1.17"),
    ),
    act(
        "orders/moving.rs",
        "do_move",
        "action_attack_mandatory(",
        "Unit::do_move@005f7b30:196; Unit::do_move@005f7b30:224; Unit::do_move@005f7b30:91",
        Built("5084 B-holder#1.12 B-holder#1.13 B-holder#1.14 B-holder#1.15"),
    ),
    act(
        "orders/moving.rs",
        "group_move_follower",
        "action_attack_target(",
        "Unit::do_group_move@005e79a0:189",
        Built("5084 B-holder#1.16"),
    ),
    act(
        "orders/order_list.rs",
        "add_move_facing_order_grouped",
        "object_holding(",
        "Unit::add_move_facing_order@005e55c0",
        Built("5084 B-holder#1.18"),
    ),
    act(
        "orders/think.rs",
        "check_target_path",
        "Body::Attack(_) => return false",
        "Unit::check_target_path@005e22d0:36",
        Built("5084 B-holder#1.11"),
    ),
    act(
        "orders/think.rs",
        "work",
        "let Some(t) = holder",
        "Unit::work@0060d180:296",
        Built("5084 B-holder#1.9"),
    ),
    act(
        "spells/cast.rs",
        "cast_entrench",
        "action_attack_pair(",
        "SpellType::cast_entrench@00672820:110",
        Built("5084 B-holder#1.19"),
    ),
    // CellChain
    site(
        CellChain,
        "air.rs",
        "find_units_round",
        1,
        "Objects::find_units@0065a620:55",
        Agrees,
    ),
    site(
        CellChain,
        "combat/fight/delivery.rs",
        "spill_onto_builders",
        1,
        "Object::do_damage@0064a480",
        Agrees,
    ),
    site(
        CellChain,
        "combat/nuke.rs",
        "nuke_find_units",
        1,
        "Objects::find_units@0065a620",
        Agrees,
    ),
    site(
        CellChain,
        "orders/jobs.rs",
        "find_unit_walk",
        1,
        "ObjectsData::find_unit@0065ca80:124",
        Agrees,
    ),
    // Tregion
    site(
        Tregion,
        "ai/ai_census.rs",
        "census_unit_region",
        4,
        "Leader::plan_strategy@006b9620:394; Leader::plan_strategy@006b9620:415; Leader::plan_strategy@006b9620:419; Leader::plan_strategy@006b9620:458",
        Agrees,
    ),
    site(
        Tregion,
        "ai/ai_units.rs",
        "dock_sea_tile",
        1,
        "Leader::create_units@006c40a0:660",
        Agrees,
    ),
    site(
        Tregion,
        "ai/army.rs",
        "find_army",
        1,
        "Armies::find_army@006f34f0:26",
        Agrees,
    ),
    site(
        Tregion,
        "ai/army.rs",
        "find_local_army",
        1,
        "Armies::find_local_army@006f32e0:29",
        Agrees,
    ),
    site(
        Tregion,
        "ai/army.rs",
        "find_useful_army",
        1,
        "Armies::find_useful_army@006f2fe0:21",
        Agrees,
    ),
    site(
        Tregion,
        "ai/army.rs",
        "think_attack_city",
        1,
        "Unit::think_attack@005f5a80:108",
        Agrees,
    ),
    site(
        Tregion,
        "cities/location.rs",
        "tregion",
        1,
        "BuildTypeData::blocked_location@006375b0:59",
        Agrees,
    ),
    site(
        Tregion,
        "cities/tcoord.rs",
        "tregion",
        1,
        "BuildTypeData::blocked_tcoord@00636db0:211",
        Agrees,
    ),
    site(
        Tregion,
        "combat/attack_pos.rs",
        "attack_pos_region",
        1,
        "Unit::find_attack_pos@00601280:141",
        Agrees,
    ),
    site(
        Tregion,
        "combat/fight/target_valid.rs",
        "check_target_reaches",
        1,
        "Object::check_target@00649e00:42",
        Agrees,
    ),
    site(
        Tregion,
        "economy/caravan.rs",
        "add_trade_order",
        2,
        "Unit::add_trade_order@005e4dc0:69; Unit::add_trade_order@005e4dc0:71",
        Agrees,
    ),
    site(
        Tregion,
        "groups/trade_view.rs",
        "member_tregion",
        1,
        "Group::action_trade@00701cc0:107",
        Agrees,
    ),
    site(
        Tregion,
        "groups/trade_view.rs",
        "target_tregion",
        1,
        "Group::action_trade@00701cc0:90",
        Agrees,
    ),
    site(
        Tregion,
        "economy/caravan.rs",
        "do_trade",
        3,
        "Unit::do_trade@005ed270:138; Unit::do_trade@005ed270:144; Unit::do_trade@005ed270:322",
        Agrees,
    ),
    site(
        Tregion,
        "economy/caravan.rs",
        "pick_trade_partner",
        2,
        "Unit::do_trade@005ed270:144; Unit::do_trade@005ed270:196",
        Agrees,
    ),
    site(
        Tregion,
        "economy/caravan.rs",
        "trade_walk",
        2,
        "Unit::do_trade@005ed270:546; Unit::do_trade@005ed270:547",
        Agrees,
    ),
    site(
        Tregion,
        "groups/alarm.rs",
        "group_gather",
        3,
        "Group::action_gather@00700b90:216; Group::action_gather@00700b90:271; Group::action_gather@00700b90:72",
        Agrees,
    ),
    site(
        Tregion,
        "groups/group/actions.rs",
        "group_action_move_near",
        1,
        "Group::action_move_near@00704990:545",
        Differs("C1-tregion#24"),
    ),
    site(
        Tregion,
        "groups/group/actions.rs",
        "group_action_siege_attack_to",
        1,
        "Group::action_siege_attack_to@0070d830:232",
        Differs("C1-tregion#25"),
    ),
    site(
        Tregion,
        "groups/grouppath.rs",
        "group_plan_keep_area",
        1,
        "Group::action_move_near@00704990",
        Agrees,
    ),
    site(
        Tregion,
        "movement/collide.rs",
        "birth_come_out",
        1,
        "CollCheck::move_unit@00682ad0:75",
        Agrees,
    ),
    site(
        Tregion,
        "movement/collide.rs",
        "coll_move",
        2,
        "CollCheck::move_unit@00682ad0:136; CollCheck::move_unit@00682ad0:75",
        Differs("C2-tregion#6"),
    ),
    site(
        Tregion,
        "movement/collide.rs",
        "coll_paint",
        1,
        "Object::add_to_world@0064d8c0:98",
        Agrees,
    ),
    site(
        Tregion,
        "movement/collide.rs",
        "find_push_candidates",
        3,
        "Objects::find_units@0065a620:109; Objects::find_units@0065a620:176; Objects::find_units@0065a620:46",
        Agrees,
    ),
    site(
        Tregion,
        "movement/collide.rs",
        "probe_slots",
        1,
        "CollCheck::fill_slots@006820e0:71",
        Agrees,
    ),
    site(
        Tregion,
        "movement/path.rs",
        "tregion",
        2,
        "PathFinder::astar_path@00683770:391; PathFinder::find_upath@00682f30:87",
        Agrees,
    ),
    site(
        Tregion,
        "movement/tpath.rs",
        "tregion",
        1,
        "PathFinder::find_tpath@006897d0:65",
        Agrees,
    ),
    site(
        Tregion,
        "movement/wpath.rs",
        "tregion",
        1,
        "PathFinder::find_wpath@00688fc0:64",
        Agrees,
    ),
    site(
        Tregion,
        "orders/do_attack/live.rs",
        "tregion",
        1,
        "Unit::do_attack@005f1b80:194",
        Differs("C2-tregion#13"),
    ),
    site(
        Tregion,
        "orders/jobs.rs",
        "find_units_friendly",
        4,
        "Objects::find_units@0065a620:109; Objects::find_units@0065a620:176; Objects::find_units@0065a620:46",
        Agrees,
    ),
    site(
        Tregion,
        "orders/jobs.rs",
        "region_differs",
        2,
        "Unit::do_gather@005ef2a0:505; Unit::do_gather@005ef2a0:507",
        Agrees,
    ),
    site(
        Tregion,
        "orders/jobs.rs",
        "region_of",
        1,
        "Unit::find_gather_spot@005f5170:103",
        Agrees,
    ),
    site(
        Tregion,
        "orders/jobs.rs",
        "region_of_unit",
        1,
        "Unit::find_gather_spot@005f5170:48",
        Agrees,
    ),
    site(
        Tregion,
        "orders/moving.rs",
        "do_move",
        2,
        "Unit::do_move@005f7b30:488; Unit::do_move@005f7b30:490",
        Agrees,
    ),
    site(
        Tregion,
        "orders/moving.rs",
        "tregion",
        1,
        "UnitType::find_nearby_spot@0061de70:120",
        Agrees,
    ),
    site(
        Tregion,
        "orders/think.rs",
        "think_peasant",
        1,
        "Unit::think_peasant@005f5760:121",
        Agrees,
    ),
    site(
        Tregion,
        "spells/cast_transport.rs",
        "tregion",
        1,
        "SpellType::cast_transport@00670db0:201",
        Agrees,
    ),
    site(
        Tregion,
        "units/think/carry_civ.rs",
        "new",
        1,
        "Unit::think_carry_civilian@005f37c0:79",
        Agrees,
    ),
    site(
        Tregion,
        "units/think/carry_idle.rs",
        "tregion",
        1,
        "Unit::think_carry_idle@005f2f30:24",
        Agrees,
    ),
    site(
        Tregion,
        "units/think/civ_transport.rs",
        "my_region",
        1,
        "Unit::think_civilian_transport@005f40d0:94",
        Agrees,
    ),
    site(
        Tregion,
        "units/think/fish.rs",
        "think_fish",
        1,
        "Unit::think_fish@005f4c60:62",
        Agrees,
    ),
    site(
        Tregion,
        "units/think/merchant.rs",
        "think_merchant",
        1,
        "Unit::think_merchant@005f4740:40",
        Agrees,
    ),
    site(
        Tregion,
        "units/think/scout.rs",
        "scout_cell",
        1,
        "Unit::think_scout@005f6010:420",
        Agrees,
    ),
    site(
        Tregion,
        "units/think/scout.rs",
        "think_scout_with",
        1,
        "Unit::think_scout@005f6010:111",
        Agrees,
    ),
    site(
        Tregion,
        "world.rs",
        "coast_here",
        1,
        "Region::coast_here@00681020:25",
        Agrees,
    ),
    // ObjectNumber, and `Unit::work`'s uid arms (B-holder part 3)
    obj(
        "orders/think.rs",
        "work",
        "Unit::work@0060d180:296",
        Built("5088 B-holder#3.1"),
    ), // 3.1
    obj("orders/think.rs", "work", "Unit::work@0060d180:318", Agrees), // 3.2
    obj("orders/think.rs", "work", "Unit::work@0060d180:318", Agrees), // 3.3
    obj(
        "orders/think.rs",
        "work",
        "Unit::work@0060d180:347",
        Built("5088 B-holder#3.4"),
    ), // 3.4
    obj(
        "combat/fight/projectiles.rs",
        "building_do_attack",
        "Build::do_attack@006228f0:88",
        Differs("B-holder#4.1"),
    ), // 4.1
    obj(
        "combat/fight/projectiles.rs",
        "building_do_attack",
        "Build::do_attack@006228f0:119",
        Agrees,
    ), // 4.2
    obj(
        "combat/fight/projectiles.rs",
        "process_building_combat",
        "Build::process@0061edf0",
        Differs("B-holder#4.3"),
    ), // 4.3
    obj(
        "combat/fight/acquire.rs",
        "forget",
        "Ammo::do_damage@00678060:76",
        Unread,
    ), // 4.4
    obj(
        "combat/fight/acquire.rs",
        "compare_target",
        "Object::compare_target@0064e5c0",
        Differs("B-holder#4.5"),
    ), // 4.5
    obj(
        "combat/fight/projectiles.rs",
        "splash_enters",
        "Ammo::do_damage@00678060",
        Agrees,
    ), // 4.6
    obj(
        "combat/fight/projectiles.rs",
        "splash_enters",
        "Ammo::do_damage@00678060",
        Agrees,
    ), // 4.7
    obj(
        "combat/fight/projectiles.rs",
        "check_hit",
        "Ammo::check_hit@00678d90:38",
        Differs("B-holder#4.8"),
    ), // 4.8
    obj(
        "combat/fight/target_valid.rs",
        "guard_leash",
        "Object::check_target@00649e00",
        Agrees,
    ), // 4.9
    obj(
        "combat/fight/target_valid.rs",
        "valid_target_const",
        "ObjectData::valid_target_const@006472c0",
        Agrees,
    ), // 4.10
    obj(
        "combat/fight/delivery.rs",
        "spill_onto_builders",
        "Object::do_damage@0064a480",
        Differs("B-holder#4.11"),
    ), // 4.11
    obj(
        "combat/fight/delivery.rs",
        "hold_dead_slot",
        "Object::die@00647080",
        Agrees,
    ), // 4.12
    obj(
        "orders/attack.rs",
        "do_attack_fight",
        "Unit::fight@005fd4d0:413",
        Agrees,
    ), // 4.13
    obj(
        "orders/attack.rs",
        "mandatory_substitute",
        "Unit::fight@005fd4d0",
        Agrees,
    ), // 4.14
    obj(
        "orders/order_list.rs",
        "update_guard_order",
        "Unit::update_guard_order@005e3220",
        Differs("B-holder#4.15"),
    ), // 4.15
    obj(
        "orders/jobs.rs",
        "is_gathering_at",
        "UnitData::is_gathering_at@00608880",
        Differs("B-holder#4.16"),
    ), // 4.16
    obj(
        "units/garrison.rs",
        "come_out",
        "Unit::come_out@00617c10",
        Differs("B-holder#4.17"),
    ), // 4.17
    obj(
        "orders/build_spot_view.rs",
        "build_spot_steps",
        "Unit::find_build_spot@00603e20",
        Differs("B-holder#4.18"),
    ), // 4.18
    obj(
        "orders/jobs.rs",
        "find_repair_spot",
        "ObjectsData::find_any_building@00659ca0:44",
        Built("5088 B-holder#4.19"),
    ), // 4.19
    obj(
        "orders/jobs.rs",
        "find_repair_spot",
        "ObjectsData::find_any_building@00659ca0:96",
        Agrees,
    ), // 4.20
    obj(
        "cities/farms.rs",
        "nearest_farm_type",
        "FarmsData::get_nearest_farm_type@008d73a0",
        Built("5088 B-holder#4.21"),
    ), // 4.21
    obj(
        "ai/army.rs",
        "find_probe_farm",
        "ObjectsData::find_building@0065d260",
        Built("5088 B-holder#4.22"),
    ), // 4.22
    obj(
        "ai/ai_units.rs",
        "find_dock_near",
        "ObjectsData::find_building@0065d260:130",
        Built("5088 B-holder#4.23"),
    ), // 4.23
    obj(
        "cities/place.rs",
        "find_building_placed_at",
        "ObjectsData::find_building_placed_at@00658c80",
        Built("5088 B-holder#4.24"),
    ), // 4.24
    obj(
        "ai/army/muster.rs",
        "find_enemy_combat_building",
        "ObjectsData::find_building@0065d260:130",
        Built("5088 B-holder#4.25"),
    ), // 4.25
    obj(
        "orders/moving.rs",
        "find_any_building_at",
        "ObjectsData::find_any_building_at@00659180",
        Built("5088 B-holder#4.26"),
    ), // 4.26
    obj(
        "cities/rally.rs",
        "building_at_tile",
        "ObjectsData::find_any_building_at@00659180",
        Built("5088 B-holder#4.27"),
    ), // 4.27
    obj(
        "orders/moving.rs",
        "do_move",
        "Unit::do_move@005f7b30:252",
        Built("5203 near by its number"),
    ), // 4.28
];

/// Every row: [`SITES`], then [`Family::Alive`]'s ([`alive::ALIVE`]).
fn sites() -> impl Iterator<Item = &'static Site> {
    SITES.iter().chain(alive::ALIVE)
}

/// The item's count: the sites read at their address, of the lister's
/// total (rows; a row is one function's lines of one family). 131 of 136
/// at item 5062's tree; item 5454 adds the 237 rows of [`Family::Alive`],
/// every one read, and item 5489 its 15 of the call by path. Item 5559
/// takes one off each: `group_action_air_patrol`'s seam, built. Item 5602
/// adds one to each, the economy page's walk, item 5653 one, the
/// building group's `attack`, and item 5664 one, `validate_spell`'s count.
/// Item 5635 takes one off each, `unit_at_point`'s, whose search is
/// `Sim::nearest_unit_with_radius` and asks `Unit::open`.
/// Item 5688: (387, 392) -> (388, 393), `eject_from_ally`'s site.
const READ_AT_ADDRESS: (usize, usize) = (390, 395);

/// [`Family::Alive`]'s count (item 5454): the rows that agree with the
/// original, of the family's 237. 0 at the lister's first act, with
/// `Unit::alive` asking hit points where the readers found the original
/// asking the slot's bit at 169, nothing at 41, the map at 11 and another
/// field at 5 (11 have no counterpart). 169 with the flip: `Unit::alive`
/// answers the slot's bit, and every B row is built. 174 of 252 with the
/// 15 rows the spelling had missed (item 5489): `unit_by_o` and its callers,
/// 5 of them asking the bit, 8 nothing, 2 lookups. 174 of 250 with item
/// 5532, whose [`Sim::leader_in_play`](crate::Sim) reads the leader's flag
/// where two rows of the class X read its units. 174 of 249 with item
/// 5559, whose build took the air patrol's seam and its row; 175 of 250
/// with item 5602's economy page; 176 of 251 with item 5664's count of a
/// craft's casters; 175 of 250 with item 5635, `unit_at_point`'s row gone.
/// Item 5688: (175, 250) -> (176, 251), `eject_from_ally`'s site.
const ALIVE_AGREE: (usize, usize) = (178, 253);

/// The build's count (item 5082): the sites that agree with the original —
/// [`Verdict::Agrees`] and [`Verdict::Built`] — of the lister's total.
/// 83 at item 5062's first act; 89 with the six `slot_live` swaps; 101
/// with the attack copy's twelve read off the action order (item 5084);
/// 111 with `Unit::work`'s uid test for `FOLLOW` and `CAST` and the eight
/// building walks by `o` and by chain (item 5088); 113 with item 5087's
/// two (A34, A19; A18's build parted two whole games); 114 with item
/// 5200's `group_action_attack_slot`, A18 built for `finish_insert`'s
/// case 10 alone; 115 with item 5203's `do_move` captain retarget, `near`
/// read by its number; 116 with item 5432's `do_cast_targeted`, the
/// liveness kill on the slot's bit after the pair; 285 of 373 with item
/// 5454's 237 rows of `Unit::alive`'s callers, 169 built by its flip; 290
/// of 388 with item 5489's 15, 5 built by the same flip; 293 of 391 with
/// item 5499's three `tregion_alt` rows, the trade order's; 295 of 390
/// with item 5559's one row gone; 296 of 391 with item 5602's economy page;
/// 297 of 392 with item 5653's building group; 298 of 393 with item 5664's
/// count of a craft's casters; 297 of 392 with item 5635's one row gone.
/// Item 5688: (297, 392) -> (298, 393), `eject_from_ally`'s site.
/// Item 5725: (298, 393) -> (299, 394), a disband's gatherers.
/// Item 5740: (299, 394) -> (300, 395), the group's craft: the pick and the
/// lay loop are a site each in the walk its sweep holds.
const AGREE: (usize, usize) = (300, 395);

/// The production lines of `text` up to an inline `#[cfg(test)] mod`, each
/// with its 1-based number and its enclosing function's name.
fn production_lines(text: &str) -> Vec<(usize, &str, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut func = String::new();
    for (i, line) in lines.iter().enumerate() {
        let t = line.trim_start();
        if t == "#[cfg(test)]"
            && lines.get(i + 1).is_some_and(|n| {
                let n = n.trim_start();
                (n.starts_with("mod ") || n.starts_with("pub mod ")) && n.contains('{')
            })
        {
            break;
        }
        if t.starts_with("//") {
            continue;
        }
        if let Some(at) = fn_name_at(t) {
            func = at;
        }
        out.push((i + 1, *line, func.clone()));
    }
    out
}

/// The name a line declares with `fn`, if it does.
fn fn_name_at(t: &str) -> Option<String> {
    let mut rest = t;
    loop {
        let at = rest.find("fn ")?;
        let before_ok = at == 0
            || !rest.as_bytes()[at - 1].is_ascii_alphanumeric() && rest.as_bytes()[at - 1] != b'_';
        let after = &rest[at + 3..];
        if before_ok {
            let name: String = after
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if !name.is_empty() && after[name.len()..].starts_with(['(', '<']) {
                return Some(name);
            }
        }
        rest = after;
    }
}

/// Every site the source holds for a greppable family:
/// `(family, file, func) → lines`.
fn scan() -> std::collections::BTreeMap<(Family, String, String), Vec<usize>> {
    let families = [
        Active, Struck, SlotLive, ColliderOf, AttackCopy, CellChain, Tregion, Alive,
    ];
    let mut out = std::collections::BTreeMap::new();
    for (file, test, text) in source_files() {
        if test || file == "core/sibling_reads.rs" {
            continue;
        }
        for (n, line, func) in production_lines(&text) {
            let code = line.split("//").next().unwrap_or("");
            for f in families {
                let (spell, exempt) = f.spelling().expect("greppable");
                let hit = spell.iter().any(|s| code.contains(s))
                    && !exempt
                        .iter()
                        .any(|e| code.contains(e) && !code.contains(&format!("{e}=")));
                if hit {
                    out.entry((f, file.clone(), func.clone()))
                        .or_insert_with(Vec::new)
                        .push(n);
                }
            }
        }
    }
    out
}

#[test]
fn every_site_of_a_listed_family_is_a_row() {
    let found = scan();
    let mut failures = Vec::new();
    for ((f, file, func), lines) in &found {
        let rows: Vec<&Site> = sites()
            .filter(|s| s.family == *f && s.file == file && s.func == func)
            .collect();
        let listed: usize = rows.iter().map(|s| s.hits).sum();
        if listed != lines.len() {
            failures.push(format!(
                "{f:?} {file} `{func}`: {} line(s) {lines:?}, the lister names {listed}",
                lines.len()
            ));
        }
    }
    for s in sites().filter(|s| s.family.spelling().is_some()) {
        if !found.contains_key(&(s.family, s.file.to_string(), s.func.to_string())) {
            failures.push(format!(
                "{:?} {} `{}`: a row with no site (moved or gone: re-read it)",
                s.family, s.file, s.func
            ));
        }
    }
    let sources: std::collections::BTreeMap<String, String> =
        source_files().into_iter().map(|(f, _, t)| (f, t)).collect();
    // Every row held by its needle: `ObjectNumber` and `ActionOrder`.
    for s in sites().filter(|s| !s.needle.is_empty()) {
        let held = sources.get(s.file).is_some_and(|t| {
            production_lines(t)
                .iter()
                .any(|(_, l, func)| func == s.func && l.contains(s.needle))
        });
        if !held {
            failures.push(format!(
                "{:?} {} `{}`: needle `{}` not in the function",
                s.family, s.file, s.func, s.needle
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "item 5062's lister and the source disagree ({}); a new site lands with its reading \
         at the original's address (`crates/sim/src/core/sibling_reads.rs`):\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn the_sites_that_agree_are_pinned() {
    let agree = sites()
        .filter(|s| matches!(s.verdict, Agrees | Built(_)))
        .count();
    assert_eq!(
        (agree, sites().count()),
        AGREE,
        "the sites that agree with the original, of the lister's total"
    );
    let alive = alive::ALIVE
        .iter()
        .filter(|s| matches!(s.verdict, Agrees | Built(_)))
        .count();
    assert_eq!(
        (alive, alive::ALIVE.len()),
        ALIVE_AGREE,
        "`Unit::alive`'s callers that agree with the original, of the family's rows"
    );
}

#[test]
fn the_lister_s_count_is_pinned() {
    let read = sites().filter(|s| s.verdict.read()).count();
    assert_eq!(
        (read, sites().count()),
        READ_AT_ADDRESS,
        "the sites read at their address, of the lister's total"
    );
    for s in sites() {
        let cited = !s.original.is_empty();
        match s.verdict {
            NoCounterpart | Unread => {}
            _ => assert!(
                cited,
                "{:?} {} `{}`: a verdict with no address",
                s.family, s.file, s.func
            ),
        }
    }
}

#[test]
fn every_row_cites_its_function_by_the_export() {
    let home = std::env::var("HOME").unwrap_or_default();
    let index_path = format!("{home}/ghidra-projects/decomp/INDEX.tsv");
    let Ok(index) = std::fs::read_to_string(&index_path) else {
        eprintln!("skipping: no {index_path} (the Ghidra export is not on this machine)");
        return;
    };
    let mut funcs = std::collections::BTreeMap::new();
    for line in index.lines() {
        let mut it = line.split('\t');
        if let (Some(a), Some(n)) = (it.next(), it.next())
            && let Ok(a) = u32::from_str_radix(a, 16)
        {
            funcs.insert(a, n.to_string());
        }
    }
    let mut failures = Vec::new();
    for s in sites() {
        for cite in s.original.split([';', ',']) {
            let cite = cite.trim();
            let Some((name, rest)) = cite.split_once('@') else {
                continue;
            };
            let hex: String = rest.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
            let Ok(addr) = u32::from_str_radix(&hex, 16) else {
                failures.push(format!("{cite}: no address"));
                continue;
            };
            match funcs.get(&addr) {
                Some(n) if n.ends_with(name.trim()) || name.trim().ends_with(n.as_str()) => {}
                Some(n) => failures.push(format!("{cite}: the export names {addr:08x} `{n}`")),
                None => failures.push(format!("{cite}: {addr:08x} is no function of the export")),
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
