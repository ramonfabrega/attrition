//! **The leaders line** (`CheckSums::check_leaders@009375a0`,
//! `docs/CHECKSUM.md` §7 and §20): every slot of the `leaders` array, 8,
//! through `LeaderData::walk_data@006d6750`. Each slot hands over its two
//! flag words; a slot with `leader_flags & 1` is walked whole —
//!
//! 1. `[+0x8, +0x692a)`, `who`..`ally_mask`, one range ([`LEADER_FIELDS`],
//!    276 leaves and two uncovered 2-byte runs);
//! 2. `dip[0..8]`, eight `Diplomacy` records ([`DIPLOMACY_FIELDS`]);
//! 3. `pers`, the `Personality`'s 24 ints ([`PERSONALITY_FIELDS`]);
//! 4. six `BitMask`s, each its `bits` and `size` then `size` bytes;
//! 5. `sites` and `make_list` (`Array<T>::walk_data`: the length, and when
//!    it is not 0 the size, `increment`, the flags `& 0xbf` and each
//!    element), then `mil_trainers`, `new_rares` and `oil_patches`
//!    (`SimpleArray<int>::walk_data`: the same header, the elements in one
//!    range);
//! 6. `prod_script` (`String::walk_data@00a1b2d0`): its length, then its
//!    characters, UTF-16;
//! 7. the three rare masks;
//! 8. `LeaderDataEncrypt::walk_data@006d9900`: 62 plain words — per good,
//!    `bucket`, `leftover`, `resource_cap`, `over_cap`, `resources`,
//!    `support`, `income`, `rate` and `bonus`; then `resource_cap[6]`, the
//!    four `epoch` words, `ages`, `epochs` and `discovered`.
//!
//! Each range is built from [`Leaf`]s, and a leaf this crate holds no
//! value for is `None` ([`Sim::leader_image`]): the census of item 4121,
//! and the list a held-out line names.

use super::{Line, Range};
use crate::Player;
use crate::Sim;
use crate::ai::simple_array_size;

/// **`LeaderData`'s walked `[+0x8, +0x692a)`** (`types.txt`, `LeaderData`,
/// size 0x6ee4): `(name, offset, element width, count)`, 276 leaves. The
/// bytes no leaf covers, `+0x606e..+0x6070` and `+0x6922..+0x6924`, are
/// padding.
pub const LEADER_FIELDS: &[(&str, usize, usize, usize)] = &[
    ("who", 0x8, 4, 1),
    ("tribe", 0xc, 4, 1),
    ("defeated_by", 0x10, 4, 1),
    ("gov", 0x14, 4, 1),
    ("score", 0x18, 4, 1),
    ("score_explored", 0x1c, 4, 1),
    ("score_territory", 0x20, 4, 1),
    ("score_units", 0x24, 4, 1),
    ("score_units_2", 0x28, 4, 1),
    ("score_buildings", 0x2c, 4, 1),
    ("score_economy", 0x30, 4, 1),
    ("score_pop", 0x34, 4, 1),
    ("score_unit_upgrades", 0x38, 4, 1),
    ("score_research", 0x3c, 4, 1),
    ("score_wonders", 0x40, 4, 1),
    ("score_combat", 0x44, 4, 1),
    ("cannon_time", 0x48, 4, 1),
    ("handicap", 0x4c, 4, 1),
    ("multi_diff", 0x50, 4, 1),
    ("chat_status", 0x54, 4, 8),
    ("diplos", 0x74, 4, 8),
    ("treaties", 0x94, 4, 8),
    ("agendas", 0xb4, 4, 8),
    ("good_deeds", 0xd4, 4, 8),
    ("attack_stamp", 0xf4, 4, 8),
    ("raid_stamp", 0x114, 4, 8),
    ("capital_stamp", 0x134, 4, 8),
    ("ally_stamp", 0x154, 4, 8),
    ("tribute_stamp", 0x174, 4, 8),
    ("gift_stamp", 0x194, 4, 8),
    ("hire_stamp", 0x1b4, 4, 8),
    ("hire_who", 0x1d4, 4, 8),
    ("attrition_stamp", 0x1f4, 4, 1),
    ("attrition_stamp2", 0x1f8, 4, 1),
    ("attrition_stamp3", 0x1fc, 4, 1),
    ("ctw_hero_stamp", 0x200, 4, 1),
    ("ctw_hero_retreat_stamp", 0x204, 4, 1),
    ("repair_stamp", 0x208, 4, 1),
    ("blacken", 0x20c, 4, 1),
    ("aggression", 0x210, 4, 8),
    ("strong", 0x230, 4, 8),
    ("weak", 0x250, 4, 8),
    ("dow", 0x270, 4, 8),
    ("invaders", 0x290, 4, 8),
    ("broke_alliance", 0x2b0, 4, 8),
    ("made_peace", 0x2d0, 4, 8),
    ("got_diplo_message", 0x2f0, 4, 1),
    ("last_spoke", 0x2f4, 4, 8),
    ("counteroffer", 0x314, 4, 8),
    ("tribute_demanded", 0x334, 4, 8),
    ("last_taunt", 0x354, 4, 8),
    ("taunt_frame", 0x374, 4, 8),
    ("incoming_taunt", 0x394, 4, 8),
    ("incoming_taunt_who", 0x3b4, 4, 8),
    ("incoming_taunt_frame", 0x3d4, 4, 8),
    ("incoming", 0x3f4, 4, 1),
    ("city_num", 0x3f8, 4, 1),
    ("village_num", 0x3fc, 4, 1),
    ("city_mine", 0x400, 4, 1),
    ("village_mine", 0x404, 4, 1),
    ("city_mark", 0x408, 4, 1),
    ("city_name", 0x40c, 4, 1),
    ("lost_city_stamp", 0x410, 4, 1),
    ("lost_capital_stamp", 0x414, 4, 1),
    ("lost_capital_timer", 0x418, 4, 1),
    ("lost_capital_modifier", 0x41c, 4, 1),
    ("hero_mark", 0x420, 4, 1),
    ("wonder_mark", 0x424, 4, 1),
    ("fort_mark", 0x428, 4, 1),
    ("dock_mark", 0x42c, 4, 1),
    ("oil_well_mark", 0x430, 4, 1),
    ("supply_mark", 0x434, 4, 1),
    ("caravan_mark", 0x438, 4, 1),
    ("special_mark", 0x43c, 4, 1),
    ("popwin_stamp", 0x440, 4, 1),
    ("popwin_timer", 0x444, 4, 1),
    ("wonderwin_stamp", 0x448, 4, 1),
    ("wonderwin_timer", 0x44c, 4, 1),
    ("econ", 0x450, 4, 6),
    ("escrow", 0x468, 4, 6),
    ("escrow_rate", 0x480, 4, 6),
    ("tributes", 0x498, 4, 6),
    ("base_rate", 0x4b0, 4, 6),
    ("worst_good", 0x4c8, 4, 1),
    ("best_good", 0x4cc, 4, 1),
    ("shortages", 0x4d0, 4, 1),
    ("reg_known_rares", 0x4d4, 4, 64),
    ("reg_unpack_merch", 0x5d4, 4, 64),
    ("known_rares", 0x6d4, 4, 1),
    ("rares_collected", 0x6d8, 4, 44),
    ("production_step", 0x788, 4, 1),
    ("prod_script_run", 0x78c, 4, 1),
    ("script_step", 0x790, 4, 1),
    ("wonder_mod", 0x794, 4, 1),
    ("ground_mod", 0x798, 4, 1),
    ("air_mod", 0x79c, 4, 1),
    ("sea_mod", 0x7a0, 4, 1),
    ("infra_mod", 0x7a4, 4, 1),
    ("defense_mod", 0x7a8, 4, 1),
    ("gather_stamp", 0x7ac, 4, 1),
    ("support_stamp", 0x7b0, 4, 1),
    ("nuke_stamp", 0x7b4, 4, 1),
    ("flock_stamp", 0x7b8, 4, 1),
    ("nukes_used", 0x7bc, 4, 1),
    ("missiles_used", 0x7c0, 4, 1),
    ("tech_frame", 0x7c4, 4, 1),
    ("tech_cat_frame", 0x7c8, 4, 4),
    ("victory_type", 0x7d8, 4, 1),
    ("defeat_type", 0x7dc, 4, 1),
    ("site_mark", 0x7e0, 4, 1),
    ("pop_cap", 0x7e4, 4, 1),
    ("pop_issues", 0x7e8, 4, 1),
    ("misery", 0x7ec, 4, 1),
    ("att", 0x7f0, 4, 1),
    ("anti_att", 0x7f4, 4, 1),
    ("give_att_disabled", 0x7f8, 4, 1),
    ("take_att_disabled", 0x7fc, 4, 1),
    ("neutral_attrition", 0x800, 4, 1),
    ("disable_building_attrition", 0x804, 4, 1),
    ("units_built", 0x808, 4, 1),
    ("units_killed", 0x80c, 4, 1),
    ("units_lost", 0x810, 4, 1),
    ("buildings_built", 0x814, 4, 1),
    ("buildings_razed", 0x818, 4, 1),
    ("buildings_lost", 0x81c, 4, 1),
    ("cities_built", 0x820, 4, 1),
    ("cities_captured", 0x824, 4, 1),
    ("cities_lost", 0x828, 4, 1),
    ("army_high", 0x82c, 4, 1),
    ("peasant_high", 0x830, 4, 1),
    ("scholar_high", 0x834, 4, 1),
    ("caravan_high", 0x838, 4, 1),
    ("merchant_high", 0x83c, 4, 1),
    ("city_high", 0x840, 4, 1),
    ("village_high", 0x844, 4, 1),
    ("population_high", 0x848, 4, 1),
    ("city_pop_high", 0x84c, 4, 1),
    ("resources_controlled", 0x850, 4, 1),
    ("wonders_built", 0x854, 4, 1),
    ("wonders_held", 0x858, 4, 1),
    ("senates_built", 0x85c, 4, 1),
    ("tribute_sent", 0x860, 4, 1),
    ("tribute_received", 0x864, 4, 1),
    ("goody_box_techs", 0x868, 4, 1),
    ("goody_box_resources", 0x86c, 4, 1),
    ("goody_box_units", 0x870, 4, 1),
    ("collected", 0x874, 4, 6),
    ("supported", 0x88c, 4, 6),
    ("gather_slots", 0x8a4, 4, 6),
    ("filled_gather_slots", 0x8bc, 4, 6),
    ("gather_slots_high", 0x8d4, 4, 6),
    ("trade_profit", 0x8ec, 4, 1),
    ("forts_built", 0x8f0, 4, 1),
    ("units_bribed", 0x8f4, 4, 1),
    ("age_stamp", 0x8f8, 4, 7),
    ("plunder_scale", 0x914, 4, 1),
    ("bonus_cap", 0x918, 4, 7),
    ("move_orders_issued", 0x934, 4, 1),
    ("column_orders_issued", 0x938, 4, 1),
    ("active", 0x93c, 4, 1),
    ("control", 0x940, 4, 1),
    ("combat", 0x944, 4, 1),
    ("non_siege", 0x948, 4, 1),
    ("sea_combat", 0x94c, 4, 1),
    ("siege", 0x950, 4, 1),
    ("defense", 0x954, 4, 1),
    ("attack", 0x958, 4, 1),
    ("pop", 0x95c, 4, 1),
    ("naval", 0x960, 4, 1),
    ("air", 0x964, 4, 1),
    ("missile", 0x968, 4, 1),
    ("transports", 0x96c, 4, 1),
    ("fishermen", 0x970, 4, 1),
    ("idle_fishermen", 0x974, 4, 1),
    ("peasants", 0x978, 4, 1),
    ("scholars", 0x97c, 4, 1),
    ("caras", 0x980, 4, 1),
    ("merchants", 0x984, 4, 1),
    ("scouts", 0x988, 4, 1),
    ("fighters", 0x98c, 4, 1),
    ("bombers", 0x990, 4, 1),
    ("cruise", 0x994, 4, 1),
    ("nuke", 0x998, 4, 1),
    ("best_pop", 0x99c, 4, 1),
    ("best_attack", 0x9a0, 4, 1),
    ("best_armor", 0x9a4, 4, 1),
    ("best_move", 0x9a8, 4, 1),
    ("wars", 0x9ac, 4, 1),
    ("allies", 0x9b0, 4, 1),
    ("active_wars", 0x9b4, 4, 1),
    ("active_wars_with", 0x9b8, 4, 1),
    ("free_peasants", 0x9bc, 4, 1),
    ("xport_peasants", 0x9c0, 4, 1),
    ("gatherers", 0x9c4, 4, 1),
    ("home_reg", 0x9c8, 4, 1),
    ("attacked", 0x9cc, 4, 1),
    ("full_cities", 0x9d0, 4, 1),
    ("explored", 0x9d4, 4, 1),
    ("territory", 0x9d8, 4, 1),
    ("territory_high", 0x9dc, 4, 1),
    ("effective_pop", 0x9e0, 4, 1),
    ("other_team_terr", 0x9e4, 4, 1),
    ("min_other_team_terr", 0x9e8, 4, 1),
    ("my_team_terr", 0x9ec, 4, 1),
    ("scholar_militia", 0x9f0, 4, 1),
    ("retargets", 0x9f4, 4, 1),
    ("barracks_units", 0x9f8, 4, 1),
    ("stable_units", 0x9fc, 4, 1),
    ("factory_units", 0xa00, 4, 1),
    ("combat_units", 0xa04, 4, 1),
    ("dock_units", 0xa08, 4, 1),
    ("air_units", 0xa0c, 4, 1),
    ("barracks_queued", 0xa10, 4, 1),
    ("stable_queued", 0xa14, 4, 1),
    ("factory_queued", 0xa18, 4, 1),
    ("combat_queued", 0xa1c, 4, 1),
    ("dock_queued", 0xa20, 4, 1),
    ("air_queued", 0xa24, 4, 1),
    ("peasants_garr", 0xa28, 4, 1),
    ("stable_garr", 0xa2c, 4, 1),
    ("scout_garr", 0xa30, 4, 1),
    ("barracks_garr", 0xa34, 4, 1),
    ("nukes_launched", 0xa38, 4, 1),
    ("nukes_in_flight", 0xa3c, 4, 1),
    ("frame_attacked", 0xa40, 4, 1),
    ("attacked_by", 0xa44, 4, 1),
    ("gov_hero_frame", 0xa48, 4, 1),
    ("frame_battle", 0xa4c, 4, 1),
    ("average_death_rate", 0xa50, 2, 1),
    ("average_kill_rate", 0xa52, 2, 1),
    ("average_damage_rate", 0xa54, 2, 1),
    ("average_hit_rate", 0xa56, 2, 1),
    ("deaths_current_frame", 0xa58, 2, 1),
    ("kills_current_frame", 0xa5a, 2, 1),
    ("hits_current_frame", 0xa5c, 2, 1),
    ("damage_current_frame", 0xa5e, 2, 1),
    ("deaths_fifteen_seconds", 0xa60, 2, 1),
    ("kills_fifteen_seconds", 0xa62, 2, 1),
    ("hits_fifteen_seconds", 0xa64, 2, 1),
    ("damage_fifteen_seconds", 0xa66, 2, 1),
    ("strategy", 0xa68, 2, 64),
    ("reg_active", 0xae8, 2, 127),
    ("reg_combat", 0xbe6, 2, 127),
    ("reg_defense", 0xce4, 2, 64),
    ("reg_attack", 0xd64, 2, 127),
    ("reg_pop", 0xe62, 2, 64),
    ("reg_naval", 0xee2, 2, 63),
    ("reg_transports", 0xf60, 2, 63),
    ("reg_peasants", 0xfde, 2, 64),
    ("reg_free_peasants", 0x105e, 2, 64),
    ("reg_xport_peasants", 0x10de, 2, 64),
    ("reg_gatherers", 0x115e, 2, 64),
    ("reg_gather_slots", 0x11de, 2, 64),
    ("reg_cities", 0x125e, 2, 64),
    ("reg_forts", 0x12de, 2, 64),
    ("reg_docks", 0x135e, 2, 64),
    ("reg_land", 0x13de, 2, 64),
    ("reg_terr", 0x145e, 2, 64),
    ("reg_buildings", 0x14de, 2, 8256),
    ("num_buildings", 0x555e, 2, 129),
    ("high_buildings", 0x5660, 2, 129),
    ("num_units", 0x5762, 2, 352),
    ("num_queued", 0x5a22, 2, 806),
    ("last_building_finished", 0x6070, 4, 129),
    ("last_unit_finished", 0x6274, 4, 352),
    ("ages_queued", 0x67f4, 1, 1),
    ("epochs_queued", 0x67f5, 1, 1),
    ("reg_attacked", 0x67f6, 1, 64),
    ("reg_wars", 0x6836, 1, 64),
    ("reg_neutrals", 0x6876, 1, 64),
    ("reg_allies", 0x68b6, 1, 64),
    ("num_bonus_cards", 0x68f6, 1, 38),
    ("num_ctw_rate_bonuses", 0x691c, 1, 6),
    ("defeat_stamp", 0x6924, 4, 1),
    ("team_color", 0x6928, 1, 1),
    ("ally_mask", 0x6929, 1, 1),
];

/// The two uncovered runs inside the long range: `(offset, width)`.
pub const LEADER_PADDING: [(usize, usize); 2] = [(0x606e, 2), (0x6922, 2)];

/// `Diplomacy` (size 0x5c): `(name, count)`, each int.
pub const DIPLOMACY_FIELDS: &[(&str, usize)] = &[
    ("agree", 1),
    ("any_offer", 1),
    ("treaty", 1),
    ("offers", 6),
    ("dows", 6),
    ("attacks", 8),
];

/// `Personality` (size 0x60), 24 ints.
pub const PERSONALITY_FIELDS: [&str; 24] = [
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
];

/// The `leaders` array's length (`check_leaders` walks to `0xe71af0`).
pub const LEADER_SLOTS: usize = 8;

/// `LeaderDataEncrypt`'s nine per-good arrays in the walk's order.
pub const ENCRYPT_SIX: [&str; 9] = [
    "bucket",
    "leftover",
    "resource_cap",
    "over_cap",
    "resources",
    "support",
    "income",
    "rate",
    "bonus",
];

/// One leaf of a walked range: its name, its element width, its element
/// count, and this crate's values — `None` where the crate holds none.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leaf {
    pub name: String,
    pub width: usize,
    pub count: usize,
    pub values: Option<Vec<i64>>,
}

impl Leaf {
    pub(crate) fn new(
        name: impl Into<String>,
        width: usize,
        count: usize,
        values: Option<Vec<i64>>,
    ) -> Leaf {
        let values = values.map(|mut v| {
            v.resize(count, 0);
            v
        });
        Leaf {
            name: name.into(),
            width,
            count,
            values,
        }
    }

    /// The leaf's bytes, little endian at its width; an unheld leaf's are
    /// zero.
    pub fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(self.width * self.count);
        for k in 0..self.count {
            let v = self.values.as_ref().map_or(0, |v| v[k]);
            out.extend_from_slice(&v.to_le_bytes()[..self.width]);
        }
        out
    }
}

/// One range of the line as leaves: the range's name and its leaves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LeaderRange {
    pub record: i16,
    pub field: &'static str,
    pub leaves: Vec<Leaf>,
}

/// A walked `BitMask<N>`'s two ranges: the header (`bits`, `size`) and the
/// inline array.
fn mask(
    out: &mut Vec<LeaderRange>,
    record: i16,
    field: [&'static str; 2],
    bits: usize,
    set: Option<Vec<usize>>,
) {
    let size = bits.div_ceil(8);
    out.push(LeaderRange {
        record,
        field: field[0],
        leaves: vec![
            Leaf::new("bits", 4, 1, Some(vec![bits as i64])),
            Leaf::new("size", 4, 1, Some(vec![size as i64])),
        ],
    });
    let bytes = set.map(|set| {
        let mut b = vec![0i64; size];
        for i in set.into_iter().filter(|&i| i < bits) {
            b[i / 8] |= 1 << (i % 8);
        }
        b
    });
    out.push(LeaderRange {
        record,
        field: field[1],
        leaves: vec![Leaf::new("ptr", 1, size, bytes)],
    });
}

/// An `Array<T>`'s or a `SimpleArray<int>`'s walk: the length, and with
/// elements the size, `increment` and flags local, then the elements.
fn array_head(
    out: &mut Vec<LeaderRange>,
    record: i16,
    name: &'static str,
    n: usize,
    size: usize,
    flags: u8,
) {
    out.push(LeaderRange {
        record,
        field: name,
        leaves: vec![Leaf::new("length", 4, 1, Some(vec![n as i64]))],
    });
    if n == 0 {
        return;
    }
    out.push(LeaderRange {
        record,
        field: name,
        leaves: vec![Leaf::new("size", 4, 1, Some(vec![size as i64]))],
    });
    out.push(LeaderRange {
        record,
        field: name,
        leaves: vec![Leaf::new("increment", 2, 1, Some(vec![-1]))],
    });
    out.push(LeaderRange {
        record,
        field: name,
        leaves: vec![Leaf::new("flags", 1, 1, Some(vec![i64::from(flags)]))],
    });
}

/// **Step VI's leaves held and not emitted** (item 4187, `docs/LEADERS.md`
/// §17–§20): the crate keeps each, and no release rule (`docs/DECISIONS.md`
/// entries 128 §3, 129 §5) has carried it onto the line yet.
/// `score_explored` and `score_pop` left as frozen (item 4159's scan,
/// entry 131 §1): every store the executable makes to either writes 0
/// (`rondata::stores`, `docs/LEADERS.md` §18.5). `score_units`,
/// `score_units_2` and `score_combat` on since item 4159's residue: each
/// agrees on all 226 walked packet leaders (§18.5). `score` on since item
/// 4159's sixteenth residue (4159r15a): a probe at every leader-record
/// comparison site over the whole `diff::` suite holds it on no row
/// (entry 131 §1's first way; §18.5). Empty, and kept: a later step VI
/// leaf that is held and not yet released goes here.
pub const STEP_VI_OFF_THE_LINE: &[&str] = &[];

/// `Leader::init`'s `plunder_scale`, −1.0 as its IEEE-754 single's bits.
const PLUNDER_SCALE_BITS: i32 = 0xbf80_0000_u32 as i32;

/// `LeaderData`'s `0x2000000`, the economy's dirty bit ([`crate::economy::Ledger::dirty`]).
const DIRTY: i64 = 0x200_0000;
/// `leader_flags & 0x10`: the seat's nation was rolled
/// ([`crate::cities::random_tribe`]).
const RANDOM_TRIBE: i64 = 0x10;
/// `leader_flags & 0x800000`, the score's units bit ([`crate::leaders::score::Score::dirty_units`]).
const SCORE_UNITS_DIRTY: i64 = 0x80_0000;
/// `leader_flags & 0x1000000`, the score's tech bit ([`crate::tech::PlayerTech::score_dirty`]).
const SCORE_TECH_DIRTY: i64 = 0x100_0000;
/// `leader_flags & 0x80000`: a citizen thought this frame
/// ([`crate::leaders::LeadersState::citizen_thought`]).
const CITIZEN_THOUGHT: i64 = 0x8_0000;
/// `leader_flags & 0x4000000`: the unit stats are stale
/// ([`crate::units::UnitsState::unit_stats_dirty`]).
const UNIT_STATS_DIRTY: i64 = 0x400_0000;
/// `leader_flags & 0x8000000`: the wall stats are stale
/// ([`crate::cities::CitiesState::wall_stats_dirty`]).
const WALL_STATS_DIRTY: i64 = 0x800_0000;
/// `leader_flags & 0x10000000`: the Kremlin's spy is due
/// ([`crate::tech::PlayerTech::kremlin_spy_due`]).
const KREMLIN_SPY_DUE: i64 = 0x1000_0000;
/// `leader_flags & 0x400000`: the first capital loss has been plundered
/// (`Cities::capture_city@00733380:833`, the only writer; nothing clears
/// it), as [`crate::cities::city::Tally::capital_plundered`] keeps it.
const CAPITAL_PLUNDERED: i64 = 0x40_0000;

// The `size` a `SimpleArray<int>` with elements reports: its capacity,
// which starts at ten and doubles (`docs/CHECKSUM.md` §20, §23.4; item
// 4533: 40 for the 2017 sample person's 21 oil patches). 10 on every
// non-empty one of frame 91; on the packets 20 for every array of 11 to 19
// elements (item 4188: `mil_trainers` on 43 slots, `oil_patches` on 28,
// `new_rares` on 1). A capacity never shrinks, so an array that has lost
// elements reports more: run1752's who=1 `oil_patches`, 12 to 10 on 3583,
// `size` 20 (item 4512). `crate::ai::simple_array_size` is the step and
// the leader keeps the capacity of each array that loses elements.

/// Boundaries in the loaded tree's compact id space. A leader image reads
/// the same table for every counter, queue entry and mask bit.
#[derive(Clone, Copy)]
struct TypeIndexBases {
    units: usize,
    buildings: usize,
    techs: usize,
}

impl TypeIndexBases {
    fn index(self, t: usize) -> i64 {
        let id = t as i64;
        if t < self.units {
            id
        } else if t < self.buildings {
            0x32 + id - self.units as i64
        } else if t < self.techs {
            0x19e + id - self.buildings as i64
        } else {
            0x220 + id - self.techs as i64
        }
    }
}

impl Sim {
    /// **The leaders line** (`docs/CHECKSUM.md` §20).
    pub fn checksum_leaders(&self) -> Line {
        let ranges = (0..LEADER_SLOTS)
            .flat_map(|slot| self.leader_image(slot as Player))
            .map(|r| Range {
                record: r.record,
                field: r.field,
                bytes: r.leaves.iter().flat_map(Leaf::bytes).collect(),
            })
            .collect();
        Line {
            name: "leaders",
            ranges,
        }
    }

    /// The number of leader slots this game seats (`leader_flags & 1`).
    fn leader_seats(&self) -> usize {
        self.economy.ledgers.len().min(LEADER_SLOTS)
    }

    /// A tree id's `TypeIndex`: goods from 0, units from `BASE_UNITTYPES`
    /// (0x32), buildings from `BASE_BUILDTYPES` (0x19e), techs from
    /// `BASE_TECHTYPES` (0x220), each in tree order (`docs/TECH.md`, "The
    /// type space").
    pub(crate) fn tree_type_index(&self, t: usize) -> i64 {
        self.type_index_bases().index(t)
    }

    fn type_index_bases(&self) -> TypeIndexBases {
        let types = &self.tables.tech_tree.types;
        let units = types
            .iter()
            .filter(|d| matches!(d.kind, crate::tech::Kind::Good))
            .count();
        let buildings = units + types.iter().filter(|d| d.kind.is_unit()).count();
        let techs = buildings + types.iter().filter(|d| d.kind.is_building()).count();
        TypeIndexBases {
            units,
            buildings,
            techs,
        }
    }

    /// `Leader::track_unit_type`'s six armed-unit counters as sums of
    /// `num_units` by the type's trainer `TypeIndex` (`docs/CHECKSUM.md` §20).
    fn leader_trained(&self, who: Player, name: &str, bases: TypeIndexBases) -> i64 {
        let types = &self.tables.unit_types;
        let tree = &self.tables.tech_tree.types;
        let m = &self.roster.muster[who as usize];
        (0..types.len().min(m.by_type.len()))
            .filter(|&t| types[t].combat.attack != 0)
            .filter(|&t| {
                let trainer = types[t]
                    .tree
                    .and_then(|x| tree.get(x))
                    .and_then(|d| d.where_)
                    .map(|wh| bases.index(wh));
                let air = types[t].combat.domain == crate::territory::attrition::Domain::Air;
                match (name, trainer) {
                    ("barracks_units", Some(0x1ab)) | ("stable_units", Some(0x1ac)) => true,
                    ("combat_units", Some(0x1ab | 0x1ac)) => true,
                    ("factory_units", Some(0x1ae)) | ("dock_units", Some(0x1b0)) => true,
                    ("air_units", Some(0x1ab | 0x1ac | 0x1ae | 0x1b0)) => false,
                    ("air_units", _) => air,
                    _ => false,
                }
            })
            .map(|t| i64::from(m.by_type[t]))
            .sum()
    }

    /// A per-region census array as the original indexes it: by its own
    /// region number less `base`, `width` wide.
    fn leader_region_array(&self, v: &[i32], width: usize, base: usize) -> Vec<i64> {
        let mut out = vec![0i64; width];
        for r in 0..self.world.region_count().min(v.len()) {
            let d = self.world.region_number(r as u16) as usize;
            if d >= base && d - base < width {
                out[d - base] = i64::from(crate::ai::Census::reg(v, r as u16));
            }
        }
        out
    }

    /// `(leader_flags, leader_flags2)` of slot `who`, from the bits this
    /// crate keeps (`docs/CHECKSUM.md` §20).
    pub fn leader_flag_words(&self, who: Player) -> (Option<i64>, Option<i64>) {
        let w = who as usize;
        if w >= self.leader_seats() {
            // An unseated slot: `Leaders::init` runs `Leader::init(i, -1, i)`
            // on all eight, whose `leader_flags |= 0x2000000` is the one bit
            // a slot no player takes holds; `leader_flags2` stays 0.
            return (Some(DIRTY), Some(0));
        }
        let mut f = 1i64;
        // `Leader::defeat@006ecb00`, past its guards: `leader_flags = (f &
        // ~2) | 0x40` (the defeated mark its own guard reads) and
        // `leader_flags2 |= 2` (item 4521, run1771: computer 1 defeated by
        // the person on 5256). Every caller passes `param_3` 0, so
        // `leader_flags2 & 0x200` stays clear.
        let defeated = self.leaders.defeated.get(w).copied().unwrap_or(false);
        if defeated {
            f |= 0x40;
        } else {
            f |= 2;
        }
        if self.cities.nation.get(w).is_some_and(|n| n.human) {
            f |= 4;
        }
        // `Game::init_tribes@0058a600:44`'s mark on a rolled seat (item
        // 4894); nothing in a running game clears it.
        if self.leaders.random_tribe.get(w).copied().unwrap_or(false) {
            f |= RANDOM_TRIBE;
        }
        if self.economy.ledgers[w].dirty {
            f |= DIRTY;
        }
        // The score's two dirty bits (`docs/LEADERS.md` §18.2): a unit's
        // birth or close (`0x800000`, `Unit::init`, `Unit::close`) and a
        // gain (`0x1000000`, `Leader::gain_tech`), each cleared by
        // `Leader::compute_score` on the leader's recompute frame.
        if self.leaders.score.get(w).is_some_and(|s| s.dirty_units) {
            f |= SCORE_UNITS_DIRTY;
        }
        if self.tech.get(w).is_some_and(|t| t.score_dirty) {
            f |= SCORE_TECH_DIRTY;
        }
        // `Unit::think`'s citizen bit (item 4332): raised by a citizen's
        // idle think, cleared at the live slot's step.
        if self
            .leaders
            .citizen_thought
            .get(w)
            .copied()
            .unwrap_or(false)
        {
            f |= CITIZEN_THOUGHT;
        }
        // The two stats bits (item 4333): raised by a building's
        // activation, a wall's, a city's upgrade, a research or a gain,
        // and cleared by the leader's own step as it answers them.
        if self
            .roster
            .unit_stats_dirty
            .get(w)
            .copied()
            .unwrap_or(false)
        {
            f |= UNIT_STATS_DIRTY;
        }
        if self
            .cities
            .wall_stats_dirty
            .get(w)
            .copied()
            .unwrap_or(false)
        {
            f |= WALL_STATS_DIRTY;
        }
        // The Kremlin's spy-due bit (item 4520; `docs/AI.md` §188): set by
        // the wonder's activation with no tagged spy alive and by a tagged
        // spy's close, cleared by `Build::process` as it trains the next.
        // run1754's who=1 holds it from the Kremlin's finish on 4573 to its
        // spy `1/169` on 4583 (`flags` byte 3 `0x1e` against our `0x0e`).
        if self.tech.get(w).is_some_and(|t| t.kremlin_spy_due) {
            f |= KREMLIN_SPY_DUE;
        }
        // The capital's plunder bit (item 4466): raised on the loser by the
        // first capital capture's plunder arm (`docs/CITIES.md` §8.3).
        // run1724's Inca capital, taken on 3887: player 4's `flags +0x2`
        // 08 here and 48 in the original's state 3888.
        if self
            .cities
            .city_tally
            .get(w)
            .is_some_and(|t| t.capital_plundered)
        {
            f |= CAPITAL_PLUNDERED;
        }
        // The three bonus bits (item 4400): `Leader::init`, `gain_tech` and
        // `fix_tech_flags` turn a held bonus into them, and a technology is
        // never lost here, so holding it is the bit — as
        // `Sim::sees_every_cell` and `sees_every_unit` read them.
        // `0x1000` explore the map (or the Spanish tribe bonus), `0x800`
        // reveal the enemy (or the Space Program), `0x2000` the territory
        // revealed.
        let roles = &self.tables.tech_tree.roles;
        if self.sees_every_cell_bit(who) {
            f |= 0x1000;
        }
        if self.holds_bonus(who, roles.reveal_enemy_preq)
            || self.wonders_held(who) & (1 << crate::tech::wonder::SPACE_PROGRAM) != 0
        {
            f |= 0x800;
        }
        if self.holds_bonus(who, roles.territory_reveal_preq) {
            f |= 0x2000;
        }
        // `0x8000`, a hero on a Forced March (`SpellType::cast_march` sets
        // it, `Leader::verify_spell_flags` clears it; item 4400).
        if self.leaders.forced_march.get(w).copied().unwrap_or(false) {
            f |= 0x8000;
        }
        // `0x4000`, a hero's Ambush (`cast_ambush`, `verify_spell_flags`).
        if self.leaders.ambush.get(w).copied().unwrap_or(false) {
            f |= 0x4000;
        }
        // The jammer bits (item 4400): a `SPECIALFORCES` unit held
        // (`0x20000`, `Leader::track_unit_type`) and an enemy holding one
        // (`0x40000`, `Leaders::process_all`'s head).
        if self.leaders.special_forces.get(w).copied().unwrap_or(false) {
            f |= 0x2_0000;
        }
        if self.leaders.jam_threat.get(w).copied().unwrap_or(false) {
            f |= 0x4_0000;
        }
        // The transport level's three bits (item 4400; `docs/TRANSPORT.md`
        // §2, §4): `Leader::check_transport` sets `0x100 | 0x200 | 0x400` as
        // a block when the leader holds `TRANSPORT_BONUS` and a dock, and
        // clears them together.
        let tr = self.ai.transport.get(w).copied().unwrap_or_default();
        if tr.civilian {
            f |= 0x100;
        }
        if tr.military {
            f |= 0x200;
        }
        if tr.scout {
            f |= 0x400;
        }
        // `leader_flags2`: the bits this crate keeps, no governments
        // (`0x800`), no patriots (`0x1000`), the scenario's transport lock
        // (`0x20`, `LeaderData::locked_transport`) and the defeat (`2`).
        let t = &self.tech[w];
        let f2 = if t.no_governments { 0x800 } else { 0 }
            | if t.no_patriots { 0x1000 } else { 0 }
            | if tr.locked { 0x20 } else { 0 }
            | if defeated { 2 } else { 0 };
        (Some(f), Some(f2))
    }

    /// One slot's ranges as leaves, in walk order.
    pub fn leader_image(&self, who: Player) -> Vec<LeaderRange> {
        let record = i16::from(who);
        let (f1, f2) = self.leader_flag_words(who);
        let mut out = vec![LeaderRange {
            record,
            field: "flags",
            leaves: vec![
                Leaf::new("leader_flags", 4, 1, f1.map(|v| vec![v])),
                Leaf::new("leader_flags2", 4, 1, f2.map(|v| vec![v])),
            ],
        }];
        let w = who as usize;
        if w >= self.leader_seats() {
            return out;
        }
        let bases = self.type_index_bases();
        // The long range.
        let mut leaves = Vec::new();
        let mut at = 0x8;
        for &(name, off, width, count) in LEADER_FIELDS {
            for &(p, pw) in &LEADER_PADDING {
                if at == p && off == p + pw {
                    leaves.push(Leaf::new(format!("pad@{p:#x}"), 1, pw, Some(vec![0; pw])));
                }
            }
            leaves.push(Leaf::new(
                name,
                width,
                count,
                self.leader_long(who, name, count, bases),
            ));
            at = off + width * count;
        }
        out.push(LeaderRange {
            record,
            field: "who..ally_mask",
            leaves,
        });
        for d in 0..8 {
            // The deal records (`crate::leaders::tribute`, item 4159's step
            // VII-b2); a slot outside the table reads `Diplomacy::clear_all`'s
            // image, `Leader::init`'s: `treaty` −1, every other word 0 (§20).
            let dip = self
                .leaders
                .tribute
                .get(w)
                .map(|t| t.dip[d])
                .unwrap_or_default();
            let wide = |a: &[i32]| a.iter().map(|&x| i64::from(x)).collect::<Vec<_>>();
            out.push(LeaderRange {
                record,
                field: "dip",
                leaves: DIPLOMACY_FIELDS
                    .iter()
                    .map(|&(n, c)| {
                        let v = match n {
                            "agree" => vec![i64::from(dip.agree)],
                            "any_offer" => vec![i64::from(dip.any_offer)],
                            "treaty" => vec![i64::from(dip.treaty)],
                            "offers" => wide(&dip.offers),
                            "dows" => wide(&dip.dows),
                            _ => wide(&dip.attacks),
                        };
                        Leaf::new(n, 4, c, Some(v))
                    })
                    .collect(),
            });
        }
        let a = &self.ai.ai[w];
        let p = &a.pers;
        let pers = [
            p.rush,
            p.cities,
            p.upgrades,
            p.arms,
            p.army,
            p.army_size,
            p.raid,
            p.invade,
            p.target,
            p.strategy,
            p.raze,
            p.spells,
            p.forts,
            p.nukes,
            p.air,
            p.naval,
            p.market,
            p.scouts,
            p.civilians,
            p.early_army,
            p.friendly_human,
            p.alliance_human,
            p.friendly_ai,
            p.alliance_ai,
        ];
        out.push(LeaderRange {
            record,
            field: "pers",
            leaves: PERSONALITY_FIELDS
                .iter()
                .zip(pers)
                .map(|(&n, v)| Leaf::new(n, 4, 1, Some(vec![i64::from(v)])))
                .collect(),
        });
        let t = &self.tech[w];
        let bits_of = |v: &[bool]| -> Vec<usize> {
            v.iter()
                .enumerate()
                .filter(|(_, on)| **on)
                .map(|(i, _)| bases.index(i) as usize)
                .collect()
        };
        mask(
            &mut out,
            record,
            ["tech.head", "tech.ptr"],
            806,
            Some(self.leader_tech_bits_with(who, bases)),
        );
        mask(
            &mut out,
            record,
            ["tech_at_start.head", "tech_at_start.ptr"],
            806,
            Some(bits_of(&t.tech_at_start)),
        );
        mask(
            &mut out,
            record,
            ["obs_flags.head", "obs_flags.ptr"],
            806,
            Some(bits_of(&t.obs)),
        );
        mask(
            &mut out,
            record,
            ["conquest_wonders.head", "conquest_wonders.ptr"],
            17,
            Some(Vec::new()),
        );
        mask(
            &mut out,
            record,
            [
                "conquest_wonders_in_game.head",
                "conquest_wonders_in_game.ptr",
            ],
            17,
            Some(Vec::new()),
        );
        mask(
            &mut out,
            record,
            ["conquest_racial_powers.head", "conquest_racial_powers.ptr"],
            24,
            Some(Vec::new()),
        );
        // `sites`: ten slots, an `Array<Site>`.
        array_head(
            &mut out,
            record,
            "sites",
            a.sites.len(),
            a.sites.len(),
            0x80,
        );
        for s in &a.sites {
            // A cleared site (`compute_sites`' `Site::default()`) holds the
            // clear's 0, not a region; a kept one holds ours, renumbered.
            let cleared = s.wx == 0 && s.wy == 0 && s.val == 0 && s.dist == 0 && s.reg == 0;
            let reg = if cleared {
                0
            } else if s.reg >= 0 && (s.reg as usize) < self.world.region_count() {
                i64::from(self.world.region_number(s.reg as u16))
            } else {
                i64::from(s.reg)
            };
            out.push(LeaderRange {
                record,
                field: "sites[k]",
                leaves: [
                    ("wx", i64::from(s.wx)),
                    ("wy", i64::from(s.wy)),
                    ("val", i64::from(s.val)),
                    ("reg", reg),
                    ("dist", i64::from(s.dist)),
                    ("rank", i64::from(s.rank)),
                ]
                .into_iter()
                .map(|(n, v)| Leaf::new(n, 4, 1, Some(vec![v])))
                .collect(),
            });
        }
        // `make_list`: an `Array<MakeObject>`.
        let ml = &a.make_list.list;
        array_head(&mut out, record, "make_list", ml.len(), ml.len(), 0x80);
        for m in ml {
            let ti = if m.t < 0 {
                i64::from(m.t)
            } else {
                bases.index(m.t as usize)
            };
            // The city's slot in its owner's list, closed slots counted, as
            // the builds and cities walks print it (item 4463): a closed
            // city keeps its slot (`City::close@00737550`). Item 4466:
            // run1724's state 3888, eight of player 4's entries 03|00 and
            // 00|01 on `+0xc` where the rank among live cities was written.
            let city = usize::try_from(m.city)
                .ok()
                .filter(|&c| c < self.cities.cities.len())
                .map_or(i64::from(m.city), |c| self.city_index_in_owner(c) as i64);
            out.push(LeaderRange {
                record,
                field: "make_list[k]",
                leaves: [
                    ("t", ti),
                    ("val", i64::from(m.val)),
                    ("escrow", i64::from(m.escrow)),
                    ("city", city),
                    ("up", i64::from(m.up)),
                    ("o", i64::from(m.o)),
                    ("num", i64::from(m.num)),
                    ("cat", i64::from(m.cat)),
                    ("wx", i64::from(m.wx)),
                    ("wy", i64::from(m.wy)),
                ]
                .into_iter()
                .map(|(n, v)| Leaf::new(n, 4, 1, Some(vec![v])))
                .collect(),
            });
        }
        // `mil_trainers` holds each trainer's object number, the building's
        // `o` (item 4188: run1359's who 1, 2018 where our handle read 25).
        let trainers: Vec<usize> = a
            .mil_trainers
            .iter()
            .map(|&b| self.buildings[b].index as usize)
            .collect();
        // `new_rares` loses no element (`Leader::new_rare@006d9e70` is its
        // only writer), so its length's step is its capacity.
        for (name, v, kept) in [
            ("mil_trainers", &trainers, a.mil_trainers_size),
            ("new_rares", &a.new_rares, 0),
            ("oil_patches", &a.oil_patches, a.oil_patches_size),
        ] {
            array_head(
                &mut out,
                record,
                name,
                v.len(),
                simple_array_size(v.len()).max(kept),
                0,
            );
            if !v.is_empty() {
                out.push(LeaderRange {
                    record,
                    field: name,
                    leaves: vec![Leaf::new(
                        "elements",
                        4,
                        v.len(),
                        Some(v.iter().map(|&x| x as i64).collect()),
                    )],
                });
            }
        }
        // `prod_script`: the length, then UTF-16 characters.
        let script: Vec<u16> = a.script.as_deref().unwrap_or("").encode_utf16().collect();
        out.push(LeaderRange {
            record,
            field: "prod_script",
            leaves: vec![Leaf::new("length", 4, 1, Some(vec![script.len() as i64]))],
        });
        if !script.is_empty() {
            out.push(LeaderRange {
                record,
                field: "prod_script",
                leaves: vec![Leaf::new(
                    "chars",
                    2,
                    script.len(),
                    Some(script.iter().map(|&c| i64::from(c)).collect()),
                )],
            });
        }
        let l = &self.economy.ledgers[w];
        let h = &self.economy.holdings[w];
        let set44 = |m: u64| (0..44).filter(|i| m >> i & 1 == 1).collect::<Vec<usize>>();
        mask(
            &mut out,
            record,
            ["rare.head", "rare.ptr"],
            44,
            Some(set44(l.rare)),
        );
        mask(
            &mut out,
            record,
            ["rare_owned.head", "rare_owned.ptr"],
            44,
            Some(set44(h.rare_owned)),
        );
        mask(
            &mut out,
            record,
            ["rare_conquest.head", "rare_conquest.ptr"],
            44,
            Some(Vec::new()),
        );
        // The 62 decrypted words.
        let mut word = |name: String, v: Option<i64>| {
            out.push(LeaderRange {
                record,
                field: "encrypt",
                leaves: vec![Leaf::new(name, 4, 1, v.map(|v| vec![v]))],
            })
        };
        for g in 0..6 {
            for f in ENCRYPT_SIX {
                let v = match f {
                    "bucket" => Some(l.bucket[g]),
                    "leftover" => Some(l.leftover[g]),
                    "resource_cap" => Some(l.cap[g]),
                    "over_cap" => Some(match l.over_cap[g] {
                        crate::economy::OverCap::Under => 0,
                        crate::economy::OverCap::At => 1,
                        crate::economy::OverCap::Uncapped => 2,
                    }),
                    "resources" => Some(l.rate[g]),
                    "income" => Some(l.income[g]),
                    "rate" => Some(a.rate[g]),
                    // `support` and `bonus`: every writer stores 0
                    // (`Leader::init`, `Leader::gather`'s `support`,
                    // `Leader::calc_gather`'s `bonus`).
                    "support" | "bonus" => Some(0),
                    _ => None,
                };
                word(format!("{f}[{g}]"), v.map(i64::from));
            }
        }
        word(
            "resource_cap[6]".into(),
            Some(i64::from(crate::economy::commerce_cap_seventh(
                &self.tables.tuning,
                h,
            ))),
        );
        for e in 0..4 {
            word(format!("epoch[{e}]"), Some(i64::from(t.epoch[e])));
        }
        word("ages".into(), Some(i64::from(t.ages)));
        word("epochs".into(), Some(i64::from(t.epochs)));
        word("discovered".into(), Some(i64::from(t.discovered)));
        out
    }

    /// **`tech`'s set bits by `TypeIndex`** (`BitMask<806>`): the tree's
    /// owned types, and the spell bits `0x275..=0x2ab` the tree has no entry
    /// for (`docs/LEADERS.md` §17); `tech_at_start` never holds a spell.
    pub fn leader_tech_bits(&self, who: Player) -> Vec<usize> {
        self.leader_tech_bits_with(who, self.type_index_bases())
    }

    fn leader_tech_bits_with(&self, who: Player, bases: TypeIndexBases) -> Vec<usize> {
        let t = &self.tech[who as usize];
        let mut bits: Vec<usize> = t
            .tech
            .iter()
            .enumerate()
            .filter(|(_, on)| **on)
            .map(|(i, _)| bases.index(i) as usize)
            .collect();
        bits.extend(
            (0..64)
                .filter(|i| t.spells >> i & 1 == 1)
                .map(|i| crate::tech::SPELL_BASE + i),
        );
        bits
    }

    /// One leaf of the long range as this crate holds it, or `None`.
    fn leader_long(
        &self,
        who: Player,
        name: &str,
        count: usize,
        bases: TypeIndexBases,
    ) -> Option<Vec<i64>> {
        let w = who as usize;
        let l = &self.economy.ledgers[w];
        let h = &self.economy.holdings[w];
        let a = &self.ai.ai[w];
        let c = &a.census;
        let t = &self.tech[w];
        let m = &self.roster.muster[w];
        let one = |v: i64| Some(vec![v]);
        let six = |v: &[i32]| Some(v.iter().map(|&x| i64::from(x)).collect::<Vec<_>>());
        let players = self.leader_seats();
        let per_player = |f: &dyn Fn(usize) -> i64| {
            Some(
                (0..count)
                    .map(|i| if i < players { f(i) } else { 0 })
                    .collect::<Vec<_>>(),
            )
        };
        let reg = |v: &[i32]| Some(self.leader_region_array(v, count, 0));
        match name {
            "who" => one(w as i64),
            "tribe" => one(t.tribe as i64),
            "gov" => one(t.gov.map_or(-1, |g| bases.index(g))),
            // A slot no player takes holds `Leader::init`'s row (item 4388).
            "diplos" => Some(
                (0..count)
                    .map(|i| {
                        if i >= players {
                            return i64::from(a.unseated_diplos.get(i).copied().unwrap_or(0));
                        }
                        if i == w {
                            2
                        } else if self.leaders.at_war[w][i] {
                            0
                        } else if self.leaders.allied[w][i] {
                            2
                        } else {
                            1
                        }
                    })
                    .collect(),
            ),
            "treaties" => Some(
                (0..count)
                    .map(|i| {
                        if i >= players {
                            i64::from(a.unseated_treaties.get(i).copied().unwrap_or(0))
                        } else if i == w {
                            1
                        } else {
                            i64::from(self.leaders.treaties[w][i])
                        }
                    })
                    .collect(),
            ),
            "agendas" => per_player(&|i| {
                self.leaders
                    .agendas
                    .get(w)
                    .and_then(|r| r.get(i))
                    .copied()
                    .map_or(0, i64::from)
            }),
            "capital_stamp" => Some(a.capital_stamp.to_vec()),
            "aggression" => six(&a.aggression),
            "strong" => six(&a.strong),
            "weak" => six(&a.weak),
            "invaders" => six(&c.invaders),
            "got_diplo_message" => one(a.got_diplo_message),
            // Frozen (item 4159's scan, entry 131 §1): `Leader::init`'s
            // per-slot clear is the one store the executable makes to it,
            // and it writes 0 (`rondata::stores`, `docs/LEADERS.md` §7.5).
            "last_spoke" => Some(vec![0; 8]),
            "city_num" => one(self
                .cities
                .cities
                .iter()
                .filter(|x| x.alive && usize::from(x.owner) == w)
                .count() as i64),
            "village_num" => one(i64::from(c.village_num)),
            // `city_mine` (`+0x400`) moves with `city_num` at every store:
            // `Build::activate`'s founding, `City::close`'s loss and
            // `Leader::init`'s count of a scenario's cities (§20).
            "city_mine" => one(self
                .cities
                .cities
                .iter()
                .filter(|x| x.alive && usize::from(x.owner) == w)
                .count() as i64),
            // `city_mark` (`+0x408`): `Cities::init_city` raises it to the
            // slot taken plus one, and `close_city` and `capture_city` trim
            // it past the dead slots at the top, so it is the last live slot
            // of the leader's list plus one. This crate's records of one
            // owner are that list in order (`Sim::init_city` reuses the
            // owner's first dead record, as `init_city` does).
            "city_mark" => one(self
                .cities
                .cities
                .iter()
                .filter(|x| usize::from(x.owner) == w)
                .enumerate()
                .filter(|(_, x)| x.alive)
                .last()
                .map_or(0, |(k, _)| k as i64 + 1)),
            // `cities_built` (`+0x820`): `Build::activate`'s counted
            // founding and `Setup::build_cities`' start city.
            "cities_built" => one(i64::from(self.cities.city_tally[w].built)),
            "units_built" => one(i64::from(m.units_built)),
            "buildings_built" => one(i64::from(self.cities.city_tally[w].buildings_built)),
            // `team_color` (`+0x6928`): `Setup::build_game` runs
            // `Leader::init(who, tribe, who)`, and
            // `Game::init_rules_and_teams` writes the slot's own number.
            "team_color" => one(w as i64),
            // `chat_status` (`+0x54`): `Game::init_teams@0058ae70`'s tail
            // writes 1 on every slot `j` of a seated leader, then 0 on a
            // seated `j` when `semaphore[0] & 0x80` is clear and the game
            // is not cooperative, or when `LeaderData::is_team(w, j)`. The
            // loop before it sets 0x80 when any seated leader counts more
            // than one seated slot it is on a team with, itself included.
            // `is_team` at frame 0 is the lobby's team in 0..4 (team style
            // 7's team-8 refusal is inside that test: 8 is no team), and
            // `Game::is_cooperative@00594810` is team style 8, 9 or 10
            // (item 4388: the 2017 sample's four computers on team 1, the
            // person alone on team 0, so only a teammate pair reads 0).
            // SEAM: `is_cooperative`'s styles 11 and 12 (two seats on one
            // `who`) and the interface's chat-set command are not carried;
            // no lobby on file plays either.
            "chat_status" => {
                let team = |p: usize| self.leaders.team.get(p).copied().unwrap_or(8);
                let is_team = |a: usize, b: usize| {
                    a == b || ((0..4).contains(&team(a)) && team(a) == team(b))
                };
                let teams =
                    (0..players).any(|i| (0..players).filter(|&j| is_team(i, j)).count() > 1);
                let coop = matches!(self.ai.lobby.team_style, 8..=10);
                Some(
                    (0..count)
                        .map(|j| i64::from(!(j < players && ((!teams && !coop) || is_team(w, j)))))
                        .collect(),
                )
            }
            // `lost_city_stamp` (`+0x410`): `City::close` stamps the frame a
            // city is lost; before any, `Leader::init`'s −90 (`0xffffffa6`).
            "lost_city_stamp" => one(self
                .cities
                .lost_city_stamp
                .get(w)
                .copied()
                .flatten()
                .unwrap_or(-90)),
            "wonder_mark" => one(i64::from(c.wonder_mark)),
            "popwin_stamp" => one(a.popwin_stamp),
            "popwin_timer" => one(i64::from(a.popwin_timer)),
            "econ" => six(&a.econ),
            "escrow" => six(&l.escrow),
            "escrow_rate" => six(&c.escrow_rate),
            "worst_good" => one(a.worst_good as i64),
            "best_good" => one(a.best_good as i64),
            "shortages" => one(i64::from(a.shortages)),
            "reg_known_rares" => reg(&c.reg_known_rares),
            "reg_unpack_merch" => reg(&c.reg_unpack_merch),
            "known_rares" => one(i64::from(a.known_rares)),
            "rares_collected" => six(&h.rares_collected),
            "production_step" => one(i64::from(a.step.number())),
            "prod_script_run" => one(i64::from(a.script_live)),
            "script_step" => one(i64::from(a.script_step)),
            "wonder_mod" => one(i64::from(a.wonder_mod)),
            "ground_mod" => one(i64::from(a.ground_mod)),
            "air_mod" => one(i64::from(a.air_mod)),
            "sea_mod" => one(i64::from(a.sea_mod)),
            "infra_mod" => one(i64::from(a.infra_mod)),
            "defense_mod" => one(i64::from(a.defense_mod)),
            "gather_stamp" => one(l.gather_stamp),
            "flock_stamp" => one(self.gaia.flock_stamp.get(w).copied().unwrap_or(0)),
            "tech_frame" => one(a.tech_frame),
            // `Leader::calc_attrition`'s one store (`docs/LEADERS.md` §5.2).
            "att" => one(i64::from(
                self.territory.players.get(w).map_or(0, |p| p.strength),
            )),
            // Item 4162 (`crate::leaders::words`): the lobby's three words
            // (`docs/LEADERS.md` §16), `misery`'s constant 0 (§12.3) and
            // the city-name count (§1).
            "multi_diff" => one(i64::from(self.leader_multi_diff(who))),
            "handicap" => one(i64::from(self.leader_handicap(who))),
            "cannon_time" => one(i64::from(self.leader_cannon_time(who))),
            "misery" => one(i64::from(self.leader_misery(who))),
            // Emitted since item 4159's second residue: it agrees on every
            // dump the record diff reads and moves on the packets
            // (`docs/LEADERS.md` §12.5).
            "pop_issues" => one(i64::from(self.leader_pop_issues(who))),
            "city_name" => one(i64::from(self.leader_city_name(who))),
            // The single's bits (`docs/LEADERS.md` §6.2; entry 120 §3, class
            // 1 at 256.0, class 2 under a source).
            "anti_att" => one(i64::from(self.leader_anti_att(who))),
            // Item 4167 (`crate::leaders::marks`): two of the three marks,
            // the four build counters (`docs/LEADERS.md` §13),
            // `scholar_militia` and the dock's queued bin (§14).
            "fort_mark" => one(i64::from(self.leader_fort_mark(who))),
            "oil_well_mark" => one(i64::from(self.leader_oil_well_mark(who))),
            "wonders_built" => one(i64::from(self.leader_wonders_built(who))),
            "wonders_held" => one(i64::from(self.leader_wonders_held(who))),
            "senates_built" => one(i64::from(self.leader_senates_built(who))),
            "forts_built" => one(i64::from(self.leader_forts_built(who))),
            "scholar_militia" => one(i64::from(self.leader_scholar_militia(who))),
            // `supply_mark`, `stable_queued`, `factory_queued` and
            // `air_queued` are emitted since item 4159's step T: each parts
            // in the record diff only beside its array's own parting (parked
            // 4167b), and transfers (`rondata::diff::transfer`). The barracks
            // and combat bins do not transfer (run462's 10367 moves them with
            // no `num_queued` move beside it, parked 4159Ta), but our walk of
            // run462 holds them there, and since item 4159's second residue
            // they agree on every dump the record diff reads and move on the
            // packets, so they are emitted too (`docs/LEADERS.md` §14.5).
            "supply_mark" => one(i64::from(self.leader_supply_mark(who))),
            "dock_queued" | "stable_queued" | "factory_queued" | "air_queued"
            | "barracks_queued" | "combat_queued" => self
                .leader_armed_queued(who, name)
                .map(|v| vec![i64::from(v)]),
            "tech_cat_frame" => Some(a.tech_cat_frame.to_vec()),
            "site_mark" => one(i64::from(a.site_mark)),
            "pop_cap" => one(i64::from(m.cap)),
            "army_high" => one(i64::from(c.army_high)),
            "peasant_high" => one(i64::from(c.peasant_high)),
            "scholar_high" => one(i64::from(c.scholar_high)),
            "caravan_high" => one(i64::from(c.caravan_high)),
            "merchant_high" => one(i64::from(c.merchant_high)),
            "city_high" => one(i64::from(c.city_high)),
            "village_high" => one(i64::from(c.village_high)),
            "population_high" => one(i64::from(c.population_high)),
            "city_pop_high" => one(i64::from(c.city_pop_high)),
            "resources_controlled" => one(i64::from(c.resources_controlled)),
            "goody_box_resources" => one(i64::from(l.goody_box_resources)),
            "collected" => six(&l.collected),
            "gather_slots" => six(&l.gather_slots),
            "filled_gather_slots" => six(&c.filled_gather_slots),
            "gather_slots_high" => six(&l.gather_slots_high),
            "age_stamp" => Some(t.age_stamp.iter().map(|s| s.unwrap_or(-1)).collect()),
            "bonus_cap" => six(&h.bonus_cap),
            "active" => one(i64::from(c.active)),
            "control" => one(i64::from(m.control)),
            "combat" => one(i64::from(c.combat)),
            "non_siege" => one(i64::from(c.non_siege)),
            "sea_combat" => one(i64::from(c.sea_combat)),
            "siege" => one(i64::from(c.siege)),
            "defense" => one(i64::from(c.defense)),
            "attack" => one(i64::from(c.attack)),
            "pop" => one(i64::from(c.pop)),
            "naval" => one(i64::from(c.naval)),
            "air" => one(i64::from(c.air)),
            "missile" => one(i64::from(c.missile)),
            "transports" => one(i64::from(c.transports)),
            "fishermen" => one(i64::from(c.fishermen)),
            "idle_fishermen" => one(i64::from(c.idle_fishermen)),
            "peasants" => one(i64::from(c.peasants)),
            "scholars" => one(i64::from(c.scholars)),
            "caras" => one(i64::from(c.caras)),
            "merchants" => one(i64::from(c.merchants)),
            "scouts" => one(i64::from(c.scouts)),
            "fighters" => one(i64::from(c.fighters)),
            "bombers" => one(i64::from(c.bombers)),
            "cruise" => one(i64::from(c.cruise)),
            "nuke" => one(i64::from(c.nuke)),
            "wars" => one(i64::from(c.wars)),
            "allies" => one(i64::from(c.allies)),
            "active_wars" => one(i64::from(c.active_wars)),
            "active_wars_with" => one(i64::from(c.active_wars_with)),
            "free_peasants" => one(i64::from(c.free_peasants)),
            "xport_peasants" => one(i64::from(c.xport_peasants)),
            "gatherers" => one(i64::from(c.gatherers)),
            "home_reg" => one(
                if c.home_reg >= 0 && (c.home_reg as usize) < self.world.region_count() {
                    i64::from(self.world.region_number(c.home_reg as u16))
                } else {
                    i64::from(c.home_reg)
                },
            ),
            "attacked" => one(i64::from(c.attacked)),
            "full_cities" => one(i64::from(c.full_cities)),
            "explored" => one(i64::from(c.explored)),
            "territory" => one(i64::from(h.territory)),
            "effective_pop" => one(i64::from(a.effective_pop)),
            "other_team_terr" => one(i64::from(c.other_team_terr)),
            "min_other_team_terr" => one(i64::from(c.min_other_team_terr)),
            "my_team_terr" => one(i64::from(c.my_team_terr)),
            "retargets" => one(i64::from(
                self.combat.retargets.get(w).copied().unwrap_or(0),
            )),
            "peasants_garr" => one(i64::from(c.peasants_garr)),
            "stable_garr" => one(i64::from(c.stable_garr)),
            "scout_garr" => one(i64::from(c.scout_garr)),
            "barracks_garr" => one(i64::from(c.barracks_garr)),
            "frame_attacked" => one(a.frame_attacked),
            "attacked_by" => one(i64::from(a.attacked_by)),
            "gov_hero_frame" => one(t.gov_hero_frame),
            "strategy" => reg(&c.strategy),
            "reg_active" => reg(&c.reg_active),
            "reg_combat" => reg(&c.reg_combat),
            "reg_defense" => reg(&c.reg_defense),
            "reg_attack" => reg(&c.reg_attack),
            "reg_pop" => reg(&c.reg_pop),
            "reg_naval" => Some(self.leader_region_array(&c.reg_naval, count, 0x3f)),
            "reg_transports" => Some(self.leader_region_array(&c.reg_transports, count, 0x3f)),
            "reg_peasants" => reg(&c.reg_peasants),
            "reg_free_peasants" => {
                reg(&c.reg_free_peasants).map(|v| v.into_iter().map(|x| x & 0xffff).collect())
            }
            "reg_xport_peasants" => reg(&c.reg_xport_peasants),
            "reg_gatherers" => reg(&c.reg_gatherers),
            "reg_gather_slots" => reg(&c.reg_gather_slots),
            "reg_cities" => reg(&c.reg_cities),
            "reg_docks" => reg(&c.reg_docks),
            "reg_land" => reg(&c.reg_land),
            "num_units" => six(&m.by_type),
            "num_queued" => {
                // Keyed by `TypeIndex`: a unit's queue count, a building's
                // placed sites, a technology's queue count.
                let mut v = vec![0i64; count];
                for (r, n) in m.queued_by_type.iter().enumerate() {
                    if 0x32 + r < count {
                        v[0x32 + r] = i64::from(*n);
                    }
                }
                // [`Sim::num_sites_of`] for every record, in one pass over
                // the buildings (item 5204).
                let mut sites = vec![0i64; self.tables.build_types.len()];
                for b in &self.buildings {
                    if let Some(rec) = b.ty.filter(|_| b.alive && !b.active && b.owner == who)
                        && let Some(n) = sites.get_mut(rec)
                    {
                        *n += 1;
                    }
                }
                for (rec, &n) in sites.iter().enumerate() {
                    if 0x19e + rec < count {
                        v[0x19e + rec] = n;
                    }
                }
                for (id, n) in t.queued.iter().enumerate() {
                    let ti = bases.index(id);
                    if ti >= 0x220 && (ti as usize) < count {
                        v[ti as usize] = i64::from(*n);
                    }
                }
                Some(v)
            }
            "num_buildings" => {
                // [`Sim::num_buildings_of`] for every record below `count`,
                // in one pass over the buildings (item 5204).
                let mut v = vec![0i64; count];
                let records = self.tables.build_types.len().min(count);
                for (b, bd) in self.buildings.iter().enumerate() {
                    if let Some(rec) = bd.ty.filter(|&r| r < records && bd.owner == who)
                        && self.leader_counts_building(b)
                    {
                        v[rec] += 1;
                    }
                }
                Some(v)
            }
            "reg_buildings" => {
                // `[64][129]`, the land region by its own number, then the
                // building record: finished buildings standing there.
                let mut v = vec![0i64; count];
                for (_, b) in self
                    .buildings
                    .iter()
                    .enumerate()
                    .filter(|&(i, b)| b.owner == who && self.leader_counts_building(i))
                {
                    let (Some(rec), Some(r)) = (b.ty, self.world.region_of(b.pos.cell())) else {
                        continue;
                    };
                    let d = self.world.region_number(r) as usize;
                    if d < 64 && rec < 129 {
                        v[d * 129 + rec] += 1;
                    }
                }
                Some(v)
            }
            "hero_mark" => one(self.roster.heroes.get(w).map_or(0, |x| x.mark as i64)),
            "special_mark" => one(self.roster.specials.get(w).map_or(0, |x| x.mark as i64)),
            "caravan_mark" => one(self.economy.caravans.get(w).map_or(0, |x| x.mark as i64)),
            // `plunder_scale` (`+0x914`), a float: `Leader::init` stores
            // `0xbf800000` (−1.0) and is its one writer (`Unit::plunder` and
            // `Build::plunder` read it), so it is emitted as those bits
            // (`docs/DECISIONS.md` entry 120 §3, class 1; §20).
            "plunder_scale" => one(i64::from(PLUNDER_SCALE_BITS)),
            "ages_queued" => one(i64::from(t.ages_queued)),
            "epochs_queued" => one(i64::from(t.epochs_queued)),
            "reg_attacked" => reg(&c.reg_attacked),
            "reg_wars" => reg(&c.reg_wars),
            "reg_neutrals" => reg(&c.reg_neutrals),
            "reg_allies" => reg(&c.reg_allies),
            "ally_mask" => one(i64::from(c.ally_mask)),
            // **Never reached without a cut track** (`docs/CHECKSUM.md` §20):
            // every store but the setup's sits in the trigger layer
            // (`ScenarioFuncSet`) or Conquer the World, or there is none.
            // `Leader::init` alone: the `best_*` words, `support_stamp`,
            // `nukes_in_flight`, `village_mine`; `Leader::reset_score`
            // alone: the order counters, the goody-box techs and units,
            // `trade_profit`; no store but the clear: `supported`;
            // `ScenarioFuncSet`: `neutral_attrition`, `take_att_disabled`,
            // `base_rate`; `ConquestGame::setup_scenario_bonuses`: the two
            // bonus-card arrays.
            "best_pop"
            | "best_attack"
            | "best_armor"
            | "best_move"
            | "support_stamp"
            | "nukes_in_flight"
            | "village_mine"
            | "column_orders_issued"
            | "move_orders_issued"
            | "goody_box_techs"
            | "goody_box_units"
            | "trade_profit"
            | "supported"
            | "neutral_attrition"
            | "take_att_disabled"
            | "base_rate"
            | "num_bonus_cards"
            | "num_ctw_rate_bonuses" => Some(vec![0; count]),
            // `Leader::init`'s `0xfffffc18`, its one store.
            "ctw_hero_retreat_stamp" => one(-1000),
            // `ScenarioFuncSet`'s two switches and `Leader::init`'s 0; the
            // crate keeps the flag `Wall::process` reads.
            "disable_building_attrition" => {
                one(i64::from(self.cities.nation[w].disable_building_attrition))
            }
            // **Reached and held.** `Cities::capture_city` is the one store
            // of each but `reset_score`'s 0.
            "cities_captured" => one(i64::from(self.cities.city_tally[w].captured)),
            "cities_lost" => one(i64::from(self.cities.city_tally[w].lost)),
            // `Ammo::do_damage`'s nuke arm, the one store but `Leader::init`'s.
            "nuke_stamp" => one(self.combat.nukes.stamp_of(who)),
            "nukes_used" => one(i64::from(self.combat.nukes.used_of(who))),
            // `Docks::init_dock` and `close_dock`: the docks registry's mark.
            "dock_mark" => one(self.ai.docks.get(w).map_or(0, |d| d.mark as i64)),
            // `Fort::init`, by region: every fort activated, a dead one
            // still counted (`Fort::close`'s step down never runs; item 4869).
            "reg_forts" => {
                let v: Vec<i32> = (0..self.world.region_count())
                    .map(|r| self.reg_forts(who, r as u16))
                    .collect();
                Some(self.leader_region_array(&v, count, 0))
            }
            // `Leader::track_unit_type`, the counters' one writer but
            // `Leader::init`, moves each with `num_units` for an armed type
            // (`+0x1e8`) by its trainer (`+0x40`): the Barracks `0x1ab` and
            // the Stable `0x1ac` (each also `combat_units`), `0x1ae`
            // (`factory_units`), the Dock `0x1b0`, else an air type
            // (`+0x218 == 2`). So each is a sum of `num_units`.
            "barracks_units" | "stable_units" | "combat_units" | "factory_units" | "dock_units"
            | "air_units" => one(self.leader_trained(who, name, bases)),
            // Item 4176 (`crate::leaders::tallies`): the kill, loss and raze
            // counters (`docs/LEADERS.md` §2), the victim stamps (§4), the
            // attrition stamps and `give_att_disabled` (§5), and the
            // missiles, repairs, bribes and nukes (§15).
            //
            // `attrition_stamp2` came onto the line with item 4159's third
            // residue, `units_killed` and `units_lost` with its ninth (§2.5),
            // and the three victim stamp rows with its seventeenth: a probe
            // at every leader-record comparison site holds none of their
            // cells on any row (`docs/LEADERS.md` §4.5).
            _ if crate::leaders::tallies::LEAVES.contains(&name)
                && !crate::leaders::tallies::OFF_THE_LINE.contains(&name) =>
            {
                self.leader_tally_leaf(who, name)
            }
            // Item 4185 (`crate::leaders::endgame`, `crate::leaders::capital`):
            // the end of the game and the lost capital (`docs/LEADERS.md`
            // §10, §11). Item 4189 put `victory_type` and `defeat_type` on
            // the line: the window harness replays the quit where the
            // original's run made it, and both agree on every dump.
            _ if crate::leaders::endgame::ENDGAME_LEAVES.contains(&name) => {
                self.leader_endgame_leaf(who, name).map(|v| vec![v])
            }
            // Item 4187 (`docs/LEADERS.md` §18–§20): the score and its
            // eleven parts, the last building and unit finished,
            // `high_buildings` (the lineage root's high-water count, by its
            // building record), `territory_high` and `reg_terr` (by the
            // original's own region number). Each leaf a release rule has not
            // carried stays off the line ([`STEP_VI_OFF_THE_LINE`]).
            // Item 4159, step VII-b1 (`crate::leaders::declare`,
            // `docs/LEADERS.md` §7): the declaration's `blacken`, `dow` and
            // `broke_alliance`, each moved on run1575's blocks 987 and 1002
            // (and `dow` on run1078's 912) by a human's Declare our walk
            // computes, and agreeing there; step VII-c's `made_peace`, moved
            // on run1575's 1028 by the French accept our walk computes.
            _ if crate::leaders::declare::DECLARE_LEAVES.contains(&name) => {
                self.leader_declare_leaf(who, name)
            }
            // Item 4159, step 4159r19 (`docs/LEADERS.md` §7.2, §7.5):
            // `good_deeds`, the offers arm's balance, moved on run1628's
            // block 1032 (the French `good_deeds[0]` 0 → 1328, a peace
            // bought with 2,000 metal) by the accept our walk computes, and
            // agreeing on every block from there to 1150.
            "good_deeds" => self
                .leaders
                .declare
                .get(who as usize)
                .map(|d| d.good_deeds.iter().map(|&x| i64::from(x)).collect()),
            // Item 4159, step VII-b2 (`crate::leaders::tribute`,
            // `crate::leaders::taunt`, `docs/LEADERS.md` §8, §9): the
            // taunt's answer. `tribute_stamp`, `gift_stamp`, `last_taunt`
            // and `taunt_frame` move on run1575's block 967, and
            // `tribute_sent`, `tribute_received`, `incoming`,
            // `incoming_taunt` and `incoming_taunt_frame` on its packet at
            // 1090, each computed by our walk and agreeing there; the accept
            // of 1027 between is computed since step VII-c. Step VII-d's
            // `counteroffer` moves on run1575's 1052, the French answer to
            // the alliance found short, computed and agreeing. Item 4298's
            // `tributes` (with `hire_stamp` and `hire_who` above) moves on
            // run1629's 1187, the attack deal our walk computes.
            _ if crate::leaders::tribute::TRIBUTE_LEAVES.contains(&name) => {
                self.leader_tribute_leaf(who, name)
            }
            _ if crate::leaders::taunt::TAUNT_LEAVES.contains(&name) => {
                self.leader_taunt_leaf(who, name)
            }
            _ if STEP_VI_OFF_THE_LINE.contains(&name) => None,
            _ if crate::leaders::score::SCORE_LEAVES.contains(&name) => {
                self.leader_score_leaf(who, name).map(|v| vec![v])
            }
            _ if crate::leaders::finished::FINISHED_LEAVES.contains(&name) => {
                self.leader_finished_leaf(who, name)
            }
            "high_buildings" => Some(
                (0..count)
                    .map(|r| {
                        self.cities
                            .building_high
                            .get(w)
                            .and_then(|v| v.get(r))
                            .map_or(0, |&n| i64::from(n as u16))
                    })
                    .collect(),
            ),
            "territory_high" => one(i64::from(
                self.territory.territory_high.get(w).copied().unwrap_or(0),
            )),
            "reg_terr" => {
                let v: Vec<i32> = (0..self.world.region_count())
                    .map(|r| self.reg_terr(who, r as u16))
                    .collect();
                Some(self.leader_region_array(&v, count, 0))
            }
            // Item 4177 (`crate::leaders::rates`): the combat rates
            // (`docs/LEADERS.md` §3), all thirteen on the line since item
            // 4159's ninth residue (§3.5).
            _ if crate::leaders::rates::RATE_LEAVES.contains(&name) => {
                self.leader_rate_leaf(who, name).map(|v| vec![v])
            }
            _ => None,
        }
    }
}
