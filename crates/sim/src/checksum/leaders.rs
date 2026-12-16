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

use super::{Adler, Line, Range};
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

/// Output sink for [`Sim::walk_leader`]: collects named [`LeaderRange`]s for
/// [`Sim::leader_image`] or streams straight into [`Adler`] without allocating
/// per-leaf `String`s or `Vec`s.
trait LeaderSink {
    fn begin_range(&mut self, record: i16, field: &'static str);
    fn end_range(&mut self);
    fn leaf_scalar(&mut self, name: &'static str, width: usize, v: Option<i64>);
    fn leaf_slice_i32(&mut self, name: &'static str, width: usize, count: usize, vals: &[i32]);
    fn leaf_slice_i64(&mut self, name: &'static str, width: usize, count: usize, vals: &[i64]);
    fn leaf_u16s(&mut self, name: &'static str, count: usize, vals: &[u16]);
    fn leaf_zeros(&mut self, name: &'static str, width: usize, count: usize, held: bool);
    fn leaf_opt_vec(&mut self, name: &'static str, width: usize, count: usize, v: Option<Vec<i64>>);
    fn leaf_pad(&mut self, at: usize, pw: usize);
    fn leaf_mask(&mut self, record: i16, field: [&'static str; 2], bits: usize, bytes: &[u8]);
    fn leaf_array_head(
        &mut self,
        record: i16,
        name: &'static str,
        n: usize,
        size: usize,
        flags: u8,
    );
    fn leaf_encrypt_word(
        &mut self,
        record: i16,
        f: &'static str,
        idx: Option<usize>,
        v: Option<i64>,
    );
    fn leaf_sparse_u16(&mut self, name: &'static str, count: usize, entries: &[(usize, u16)]);
}

struct ImageSink {
    out: Vec<LeaderRange>,
    record: i16,
    field: &'static str,
    leaves: Vec<Leaf>,
}

impl ImageSink {
    fn new() -> Self {
        Self {
            out: Vec::new(),
            record: 0,
            field: "",
            leaves: Vec::new(),
        }
    }
}

impl LeaderSink for ImageSink {
    fn begin_range(&mut self, record: i16, field: &'static str) {
        self.record = record;
        self.field = field;
        self.leaves.clear();
    }

    fn end_range(&mut self) {
        let leaves = std::mem::take(&mut self.leaves);
        self.out.push(LeaderRange {
            record: self.record,
            field: self.field,
            leaves,
        });
    }

    fn leaf_scalar(&mut self, name: &'static str, width: usize, v: Option<i64>) {
        self.leaves
            .push(Leaf::new(name, width, 1, v.map(|x| vec![x])));
    }

    fn leaf_slice_i32(&mut self, name: &'static str, width: usize, count: usize, vals: &[i32]) {
        self.leaves.push(Leaf::new(
            name,
            width,
            count,
            Some(vals.iter().map(|&x| i64::from(x)).collect()),
        ));
    }

    fn leaf_slice_i64(&mut self, name: &'static str, width: usize, count: usize, vals: &[i64]) {
        self.leaves
            .push(Leaf::new(name, width, count, Some(vals.to_vec())));
    }

    fn leaf_u16s(&mut self, name: &'static str, count: usize, vals: &[u16]) {
        self.leaves.push(Leaf::new(
            name,
            2,
            count,
            Some(vals.iter().map(|&x| i64::from(x)).collect()),
        ));
    }

    fn leaf_zeros(&mut self, name: &'static str, width: usize, count: usize, held: bool) {
        self.leaves
            .push(Leaf::new(name, width, count, held.then(|| vec![0; count])));
    }

    fn leaf_opt_vec(
        &mut self,
        name: &'static str,
        width: usize,
        count: usize,
        v: Option<Vec<i64>>,
    ) {
        self.leaves.push(Leaf::new(name, width, count, v));
    }

    fn leaf_pad(&mut self, at: usize, pw: usize) {
        self.leaves
            .push(Leaf::new(format!("pad@{at:#x}"), 1, pw, Some(vec![0; pw])));
    }

    fn leaf_mask(&mut self, record: i16, field: [&'static str; 2], bits: usize, bytes: &[u8]) {
        let size = bits.div_ceil(8);
        self.out.push(LeaderRange {
            record,
            field: field[0],
            leaves: vec![
                Leaf::new("bits", 4, 1, Some(vec![bits as i64])),
                Leaf::new("size", 4, 1, Some(vec![size as i64])),
            ],
        });
        self.out.push(LeaderRange {
            record,
            field: field[1],
            leaves: vec![Leaf::new(
                "ptr",
                1,
                size,
                Some(bytes.iter().map(|&b| i64::from(b)).collect()),
            )],
        });
    }

    fn leaf_array_head(
        &mut self,
        record: i16,
        name: &'static str,
        n: usize,
        size: usize,
        flags: u8,
    ) {
        array_head(&mut self.out, record, name, n, size, flags);
    }

    fn leaf_encrypt_word(
        &mut self,
        record: i16,
        f: &'static str,
        idx: Option<usize>,
        v: Option<i64>,
    ) {
        let name = match idx {
            Some(i) => format!("{f}[{i}]"),
            None => f.to_owned(),
        };
        self.out.push(LeaderRange {
            record,
            field: "encrypt",
            leaves: vec![Leaf::new(name, 4, 1, v.map(|x| vec![x]))],
        });
    }

    fn leaf_sparse_u16(&mut self, name: &'static str, count: usize, entries: &[(usize, u16)]) {
        let mut v = vec![0i64; count];
        for &(idx, val) in entries {
            if idx < count {
                v[idx] = i64::from(val);
            }
        }
        self.leaves.push(Leaf::new(name, 2, count, Some(v)));
    }
}

impl LeaderSink for Adler {
    #[inline]
    fn begin_range(&mut self, _record: i16, _field: &'static str) {}

    #[inline]
    fn end_range(&mut self) {}

    #[inline]
    fn leaf_scalar(&mut self, _name: &'static str, width: usize, v: Option<i64>) {
        self.eat(&v.unwrap_or(0).to_le_bytes()[..width]);
    }

    #[inline]
    fn leaf_slice_i32(&mut self, _name: &'static str, width: usize, count: usize, vals: &[i32]) {
        let take = vals.len().min(count);
        match width {
            4 => self.eat_i32_slice_le(&vals[..take]),
            2 => {
                let mut buf = [0u8; 512];
                for chunk in vals[..take].chunks(256) {
                    for (i, &v) in chunk.iter().enumerate() {
                        let b = (v as i16).to_le_bytes();
                        buf[i * 2] = b[0];
                        buf[i * 2 + 1] = b[1];
                    }
                    self.eat(&buf[..chunk.len() * 2]);
                }
            }
            1 => {
                let mut buf = [0u8; 256];
                for chunk in vals[..take].chunks(256) {
                    for (i, &v) in chunk.iter().enumerate() {
                        buf[i] = v as u8;
                    }
                    self.eat(&buf[..chunk.len()]);
                }
            }
            _ => {
                for &v in &vals[..take] {
                    self.eat(&i64::from(v).to_le_bytes()[..width]);
                }
            }
        }
        if count > take {
            self.eat_zeros((count - take) * width);
        }
    }

    #[inline]
    fn leaf_slice_i64(&mut self, _name: &'static str, width: usize, count: usize, vals: &[i64]) {
        let take = vals.len().min(count);
        for &v in &vals[..take] {
            self.eat(&v.to_le_bytes()[..width]);
        }
        if count > take {
            self.eat_zeros((count - take) * width);
        }
    }

    #[inline]
    fn leaf_u16s(&mut self, _name: &'static str, count: usize, vals: &[u16]) {
        let take = vals.len().min(count);
        self.eat_u16_slice_le(&vals[..take]);
        if count > take {
            self.eat_zeros((count - take) * 2);
        }
    }

    #[inline]
    fn leaf_zeros(&mut self, _name: &'static str, width: usize, count: usize, _held: bool) {
        self.eat_zeros(width * count);
    }

    #[inline]
    fn leaf_opt_vec(
        &mut self,
        _name: &'static str,
        width: usize,
        count: usize,
        v: Option<Vec<i64>>,
    ) {
        match v {
            Some(vals) => {
                let take = vals.len().min(count);
                for &x in &vals[..take] {
                    self.eat(&x.to_le_bytes()[..width]);
                }
                if count > take {
                    self.eat_zeros((count - take) * width);
                }
            }
            None => self.eat_zeros(width * count),
        }
    }

    #[inline]
    fn leaf_pad(&mut self, _at: usize, pw: usize) {
        self.eat_zeros(pw);
    }

    #[inline]
    fn leaf_mask(&mut self, _record: i16, _field: [&'static str; 2], bits: usize, bytes: &[u8]) {
        let size = bits.div_ceil(8);
        let mut head = [0u8; 8];
        head[0..4].copy_from_slice(&(bits as i32).to_le_bytes());
        head[4..8].copy_from_slice(&(size as i32).to_le_bytes());
        self.eat(&head);
        self.eat(&bytes[..size]);
    }

    #[inline]
    fn leaf_array_head(
        &mut self,
        _record: i16,
        _name: &'static str,
        n: usize,
        size: usize,
        flags: u8,
    ) {
        self.eat(&(n as i32).to_le_bytes());
        if n > 0 {
            let mut rest = [0u8; 7];
            rest[0..4].copy_from_slice(&(size as i32).to_le_bytes());
            rest[4..6].copy_from_slice(&(-1i16).to_le_bytes());
            rest[6] = flags;
            self.eat(&rest);
        }
    }

    #[inline]
    fn leaf_encrypt_word(
        &mut self,
        _record: i16,
        _f: &'static str,
        _idx: Option<usize>,
        v: Option<i64>,
    ) {
        self.eat(&(v.unwrap_or(0) as i32).to_le_bytes());
    }

    #[inline]
    fn leaf_sparse_u16(&mut self, _name: &'static str, count: usize, entries: &[(usize, u16)]) {
        let mut pos = 0usize;
        for &(idx, val) in entries {
            if idx >= count {
                break;
            }
            if idx > pos {
                self.eat_zeros((idx - pos) * 2);
            }
            self.eat(&val.to_le_bytes());
            pos = idx + 1;
        }
        if count > pos {
            self.eat_zeros((count - pos) * 2);
        }
    }
}

/// Per-frame precomputed leader tables shared across all 8 leader slots so
/// `self.buildings`, `self.cities`, and `self.tables.unit_types` are scanned
/// once instead of up to 24 times per frame.
struct LeadersPrecomp {
    bases: TypeIndexBases,
    teams: bool,
    coop: bool,
    city_num: [i64; LEADER_SLOTS],
    city_mark: [i64; LEADER_SLOTS],
    /// Placed unactivated building sites per `(leader, build_type_rec)`.
    sites_by_rec: [Vec<u16>; LEADER_SLOTS],
    /// Counted buildings per `(leader, build_type_rec < 129)`.
    num_buildings: [[u16; 129]; LEADER_SLOTS],
    /// Sorted sparse `(d * 129 + rec, count)` entries for `reg_buildings`.
    reg_buildings: [Vec<(usize, u16)>; LEADER_SLOTS],
    /// `[barracks, stable, combat, factory, dock, air]` armed unit counts.
    trained: [[i64; 6]; LEADER_SLOTS],
    /// Live scholar-summoned militia captains per leader (`scholar_militia`).
    scholar_militia: [i32; LEADER_SLOTS],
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
        let pre = self.leaders_precomp();
        let ranges = (0..LEADER_SLOTS)
            .flat_map(|slot| {
                let mut sink = ImageSink::new();
                self.walk_leader(slot as Player, &pre, &mut sink);
                sink.out
            })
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

    /// **The leaders line's Adler-32**, streamed without allocating ranges or leaves.
    pub fn checksum_leaders_adler(&self) -> u32 {
        let pre = self.leaders_precomp();
        let mut h = Adler::new();
        for slot in 0..LEADER_SLOTS {
            self.walk_leader(slot as Player, &pre, &mut h);
        }
        h.finish()
    }

    fn leaders_precomp(&self) -> LeadersPrecomp {
        let bases = self.type_index_bases();
        let players = self.leader_seats();
        let team = |p: usize| self.leaders.team.get(p).copied().unwrap_or(8);
        let is_team =
            |a: usize, b: usize| a == b || ((0..4).contains(&team(a)) && team(a) == team(b));
        let teams = (0..players).any(|i| (0..players).filter(|&j| is_team(i, j)).count() > 1);
        let coop = matches!(self.ai.lobby.team_style, 8..=10);

        // Cities: `city_num` and `city_mark` for all leaders in one pass.
        let mut city_num = [0i64; LEADER_SLOTS];
        let mut city_mark = [0i64; LEADER_SLOTS];
        let mut city_seen = [0i64; LEADER_SLOTS];
        for c in &self.cities.cities {
            let w = usize::from(c.owner);
            if w < LEADER_SLOTS {
                let k = city_seen[w];
                city_seen[w] = k + 1;
                if c.alive {
                    city_num[w] += 1;
                    city_mark[w] = k + 1;
                }
            }
        }

        // Buildings: `sites_by_rec`, `num_buildings`, and `reg_buildings` for all
        // leaders in one pass over `self.buildings`.
        let n_btypes = self.tables.build_types.len();
        let mut sites_by_rec: [Vec<u16>; LEADER_SLOTS] = std::array::from_fn(|w| {
            if w < players {
                vec![0u16; n_btypes]
            } else {
                Vec::new()
            }
        });
        let mut num_buildings = [[0u16; 129]; LEADER_SLOTS];
        let mut reg_buildings: [Vec<(usize, u16)>; LEADER_SLOTS] =
            std::array::from_fn(|_| Vec::new());
        for (i, bd) in self.buildings.iter().enumerate() {
            let w = usize::from(bd.owner);
            if w >= players {
                continue;
            }
            let Some(rec) = bd.ty else {
                continue;
            };
            if bd.alive && !bd.active && rec < n_btypes {
                sites_by_rec[w][rec] = sites_by_rec[w][rec].saturating_add(1);
            }
            if self.leader_counts_building(i) && rec < 129 {
                num_buildings[w][rec] = num_buildings[w][rec].saturating_add(1);
                if let Some(r) = self.world.region_of(bd.pos.cell()) {
                    let d = self.world.region_number(r) as usize;
                    if d < 64 {
                        reg_buildings[w].push((d * 129 + rec, 1));
                    }
                }
            }
        }
        // Coalesce duplicate `(d * 129 + rec)` keys into sorted `(idx, count)`.
        for list in &mut reg_buildings[..players] {
            list.sort_unstable_by_key(|&(idx, _)| idx);
            let mut write = 0usize;
            for read in 0..list.len() {
                let (idx, c) = list[read];
                if write > 0 && list[write - 1].0 == idx {
                    list[write - 1].1 = list[write - 1].1.saturating_add(c);
                } else {
                    list[write] = (idx, c);
                    write += 1;
                }
            }
            list.truncate(write);
        }

        // Armed unit counts (`barracks`, `stable`, `combat`, `factory`, `dock`, `air`)
        // in one pass over `self.tables.unit_types` for all seated leaders.
        let mut trained = [[0i64; 6]; LEADER_SLOTS];
        let types = &self.tables.unit_types;
        let tree = &self.tables.tech_tree.types;
        for (t, ut) in types.iter().enumerate() {
            if ut.combat.attack == 0 {
                continue;
            }
            let trainer = ut
                .tree
                .and_then(|x| tree.get(x))
                .and_then(|d| d.where_)
                .map(|wh| bases.index(wh));
            let air = ut.combat.domain == crate::territory::attrition::Domain::Air;
            let mut mask = 0u8;
            match trainer {
                Some(0x1ab) => mask |= (1 << 0) | (1 << 2),
                Some(0x1ac) => mask |= (1 << 1) | (1 << 2),
                Some(0x1ae) => mask |= 1 << 3,
                Some(0x1b0) => mask |= 1 << 4,
                _ if air => mask |= 1 << 5,
                _ => {}
            }
            if mask == 0 {
                continue;
            }
            for (w, row) in trained.iter_mut().enumerate().take(players) {
                let n = self.roster.muster[w].by_type.get(t).copied().unwrap_or(0);
                if n != 0 {
                    let n = i64::from(n);
                    for (k, slot) in row.iter_mut().enumerate() {
                        if mask & (1 << k) != 0 {
                            *slot += n;
                        }
                    }
                }
            }
        }

        let mut scholar_militia = [0i32; LEADER_SLOTS];
        for u in &self.units {
            let w = usize::from(u.owner);
            if w < LEADER_SLOTS
                && u.alive()
                && u.captain
                && !u.decoy
                && (0x42..=0x44).contains(&u.type_index)
                && matches!(u.rare, 0x34 | 0x35)
            {
                scholar_militia[w] += 1;
            }
        }

        LeadersPrecomp {
            bases,
            teams,
            coop,
            city_num,
            city_mark,
            sites_by_rec,
            num_buildings,
            reg_buildings,
            trained,
            scholar_militia,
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
        let pre = self.leaders_precomp();
        let mut sink = ImageSink::new();
        self.walk_leader(who, &pre, &mut sink);
        sink.out
    }

    fn walk_leader(&self, who: Player, pre: &LeadersPrecomp, sink: &mut impl LeaderSink) {
        let record = i16::from(who);
        let (f1, f2) = self.leader_flag_words(who);
        sink.begin_range(record, "flags");
        sink.leaf_scalar("leader_flags", 4, f1);
        sink.leaf_scalar("leader_flags2", 4, f2);
        sink.end_range();
        let w = who as usize;
        if w >= self.leader_seats() {
            return;
        }
        let bases = pre.bases;
        // The long range.
        sink.begin_range(record, "who..ally_mask");
        let mut at = 0x8;
        for &(name, off, width, count) in LEADER_FIELDS {
            for &(p, pw) in &LEADER_PADDING {
                if at == p && off == p + pw {
                    sink.leaf_pad(p, pw);
                }
            }
            self.walk_leader_long(who, name, width, count, pre, sink);
            at = off + width * count;
        }
        sink.end_range();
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
            sink.begin_range(record, "dip");
            sink.leaf_scalar("agree", 4, Some(i64::from(dip.agree)));
            sink.leaf_scalar("any_offer", 4, Some(i64::from(dip.any_offer)));
            sink.leaf_scalar("treaty", 4, Some(i64::from(dip.treaty)));
            sink.leaf_slice_i32("offers", 4, 6, &dip.offers);
            sink.leaf_slice_i32("dows", 4, 6, &dip.dows);
            sink.leaf_slice_i32("attacks", 4, 8, &dip.attacks);
            sink.end_range();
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
        sink.begin_range(record, "pers");
        for (&n, v) in PERSONALITY_FIELDS.iter().zip(pers) {
            sink.leaf_scalar(n, 4, Some(i64::from(v)));
        }
        sink.end_range();
        let t = &self.tech[w];
        let pack_bool_mask = |v: &[bool], out: &mut [u8; 101]| {
            out.fill(0);
            for (i, &on) in v.iter().enumerate() {
                if on {
                    let b = bases.index(i) as usize;
                    if b < 806 {
                        out[b / 8] |= 1 << (b % 8);
                    }
                }
            }
        };
        let mut mask_buf = [0u8; 101];
        pack_bool_mask(&t.tech, &mut mask_buf);
        for i in 0..64 {
            if t.spells >> i & 1 == 1 {
                let b = crate::tech::SPELL_BASE + i;
                if b < 806 {
                    mask_buf[b / 8] |= 1 << (b % 8);
                }
            }
        }
        sink.leaf_mask(record, ["tech.head", "tech.ptr"], 806, &mask_buf);
        pack_bool_mask(&t.tech_at_start, &mut mask_buf);
        sink.leaf_mask(
            record,
            ["tech_at_start.head", "tech_at_start.ptr"],
            806,
            &mask_buf,
        );
        pack_bool_mask(&t.obs, &mut mask_buf);
        sink.leaf_mask(record, ["obs_flags.head", "obs_flags.ptr"], 806, &mask_buf);
        const EMPTY_MASK: [u8; 6] = [0u8; 6];
        sink.leaf_mask(
            record,
            ["conquest_wonders.head", "conquest_wonders.ptr"],
            17,
            &EMPTY_MASK[..3],
        );
        sink.leaf_mask(
            record,
            [
                "conquest_wonders_in_game.head",
                "conquest_wonders_in_game.ptr",
            ],
            17,
            &EMPTY_MASK[..3],
        );
        sink.leaf_mask(
            record,
            ["conquest_racial_powers.head", "conquest_racial_powers.ptr"],
            24,
            &EMPTY_MASK[..3],
        );
        // `sites`: ten slots, an `Array<Site>`.
        sink.leaf_array_head(record, "sites", a.sites.len(), a.sites.len(), 0x80);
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
            sink.begin_range(record, "sites[k]");
            sink.leaf_scalar("wx", 4, Some(i64::from(s.wx)));
            sink.leaf_scalar("wy", 4, Some(i64::from(s.wy)));
            sink.leaf_scalar("val", 4, Some(i64::from(s.val)));
            sink.leaf_scalar("reg", 4, Some(reg));
            sink.leaf_scalar("dist", 4, Some(i64::from(s.dist)));
            sink.leaf_scalar("rank", 4, Some(i64::from(s.rank)));
            sink.end_range();
        }
        // `make_list`: an `Array<MakeObject>`.
        let ml = &a.make_list.list;
        sink.leaf_array_head(record, "make_list", ml.len(), ml.len(), 0x80);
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
            sink.begin_range(record, "make_list[k]");
            sink.leaf_scalar("t", 4, Some(ti));
            sink.leaf_scalar("val", 4, Some(i64::from(m.val)));
            sink.leaf_scalar("escrow", 4, Some(i64::from(m.escrow)));
            sink.leaf_scalar("city", 4, Some(city));
            sink.leaf_scalar("up", 4, Some(i64::from(m.up)));
            sink.leaf_scalar("o", 4, Some(i64::from(m.o)));
            sink.leaf_scalar("num", 4, Some(i64::from(m.num)));
            sink.leaf_scalar("cat", 4, Some(i64::from(m.cat)));
            sink.leaf_scalar("wx", 4, Some(i64::from(m.wx)));
            sink.leaf_scalar("wy", 4, Some(i64::from(m.wy)));
            sink.end_range();
        }
        // `mil_trainers` holds each trainer's object number, the building's
        // `o` (item 4188: run1359's who 1, 2018 where our handle read 25).
        let mut i32_buf = [0i32; 64];
        {
            let n = a.mil_trainers.len();
            sink.leaf_array_head(
                record,
                "mil_trainers",
                n,
                simple_array_size(n).max(a.mil_trainers_size),
                0,
            );
            if n > 0 {
                sink.begin_range(record, "mil_trainers");
                if n <= i32_buf.len() {
                    for (i, &b) in a.mil_trainers.iter().enumerate() {
                        i32_buf[i] = i32::from(self.buildings[b].index);
                    }
                    sink.leaf_slice_i32("elements", 4, n, &i32_buf[..n]);
                } else {
                    let v: Vec<i32> = a
                        .mil_trainers
                        .iter()
                        .map(|&b| i32::from(self.buildings[b].index))
                        .collect();
                    sink.leaf_slice_i32("elements", 4, n, &v);
                }
                sink.end_range();
            }
        }
        // `new_rares` loses no element (`Leader::new_rare@006d9e70` is its
        // only writer), so its length's step is its capacity.
        for (name, v, kept) in [
            ("new_rares", &a.new_rares, 0usize),
            ("oil_patches", &a.oil_patches, a.oil_patches_size),
        ] {
            let n = v.len();
            sink.leaf_array_head(record, name, n, simple_array_size(n).max(kept), 0);
            if n > 0 {
                sink.begin_range(record, name);
                if n <= i32_buf.len() {
                    for (i, &x) in v.iter().enumerate() {
                        i32_buf[i] = x as i32;
                    }
                    sink.leaf_slice_i32("elements", 4, n, &i32_buf[..n]);
                } else {
                    let tmp: Vec<i32> = v.iter().map(|&x| x as i32).collect();
                    sink.leaf_slice_i32("elements", 4, n, &tmp);
                }
                sink.end_range();
            }
        }
        // `prod_script`: the length, then UTF-16 characters.
        let mut script_buf = [0u16; 64];
        let s_str = a.script.as_deref().unwrap_or("");
        let mut slen = 0usize;
        let mut overflow = false;
        for c in s_str.encode_utf16() {
            if slen < script_buf.len() {
                script_buf[slen] = c;
            } else {
                overflow = true;
            }
            slen += 1;
        }
        sink.begin_range(record, "prod_script");
        sink.leaf_scalar("length", 4, Some(slen as i64));
        sink.end_range();
        if slen > 0 {
            sink.begin_range(record, "prod_script");
            if !overflow {
                sink.leaf_u16s("chars", slen, &script_buf[..slen]);
            } else {
                let script: Vec<u16> = s_str.encode_utf16().collect();
                sink.leaf_u16s("chars", script.len(), &script);
            }
            sink.end_range();
        }
        let l = &self.economy.ledgers[w];
        let h = &self.economy.holdings[w];
        let pack44 = |m: u64| -> [u8; 6] {
            let masked = m & ((1u64 << 44) - 1);
            let b = masked.to_le_bytes();
            [b[0], b[1], b[2], b[3], b[4], b[5]]
        };
        sink.leaf_mask(record, ["rare.head", "rare.ptr"], 44, &pack44(l.rare));
        sink.leaf_mask(
            record,
            ["rare_owned.head", "rare_owned.ptr"],
            44,
            &pack44(h.rare_owned),
        );
        sink.leaf_mask(
            record,
            ["rare_conquest.head", "rare_conquest.ptr"],
            44,
            &EMPTY_MASK,
        );
        // The 62 decrypted words.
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
                sink.leaf_encrypt_word(record, f, Some(g), v.map(i64::from));
            }
        }
        sink.leaf_encrypt_word(
            record,
            "resource_cap[6]",
            None,
            Some(i64::from(crate::economy::commerce_cap_seventh(
                &self.tables.tuning,
                h,
            ))),
        );
        for e in 0..4 {
            sink.leaf_encrypt_word(record, "epoch", Some(e), Some(i64::from(t.epoch[e])));
        }
        sink.leaf_encrypt_word(record, "ages", None, Some(i64::from(t.ages)));
        sink.leaf_encrypt_word(record, "epochs", None, Some(i64::from(t.epochs)));
        sink.leaf_encrypt_word(record, "discovered", None, Some(i64::from(t.discovered)));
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

    /// One leaf of the long range emitted into `sink`.
    fn walk_leader_long(
        &self,
        who: Player,
        name: &'static str,
        width: usize,
        count: usize,
        pre: &LeadersPrecomp,
        sink: &mut impl LeaderSink,
    ) {
        let w = who as usize;
        let l = &self.economy.ledgers[w];
        let h = &self.economy.holdings[w];
        let a = &self.ai.ai[w];
        let c = &a.census;
        let t = &self.tech[w];
        let m = &self.roster.muster[w];
        let bases = pre.bases;
        let players = self.leader_seats();
        let emit_reg = |sink: &mut dyn FnMut(&[i32]), v: &[i32], base: usize, mask_u16: bool| {
            let mut buf = [0i32; 128];
            let cap = count.min(buf.len());
            for r in 0..self.world.region_count().min(v.len()) {
                let d = self.world.region_number(r as u16) as usize;
                if d >= base && d - base < cap {
                    let mut x = crate::ai::Census::reg(v, r as u16);
                    if mask_u16 {
                        x &= 0xffff;
                    }
                    buf[d - base] = x;
                }
            }
            sink(&buf[..cap]);
        };
        let mut push_reg = |v: &[i32], base: usize, mask_u16: bool| {
            if count <= 128 {
                emit_reg(
                    &mut |buf| sink.leaf_slice_i32(name, width, count, buf),
                    v,
                    base,
                    mask_u16,
                );
            } else {
                let mut vec = self.leader_region_array(v, count, base);
                if mask_u16 {
                    for x in &mut vec {
                        *x &= 0xffff;
                    }
                }
                sink.leaf_opt_vec(name, width, count, Some(vec));
            }
        };
        match name {
            "who" => sink.leaf_scalar(name, width, Some(w as i64)),
            "tribe" => sink.leaf_scalar(name, width, Some(t.tribe as i64)),
            "gov" => sink.leaf_scalar(name, width, Some(t.gov.map_or(-1, |g| bases.index(g)))),
            // A slot no player takes holds `Leader::init`'s row (item 4388).
            "diplos" => {
                let mut buf = [0i32; 8];
                for (i, slot) in buf[..count.min(8)].iter_mut().enumerate() {
                    *slot = if i >= players {
                        a.unseated_diplos.get(i).copied().unwrap_or(0)
                    } else if i == w {
                        2
                    } else if self.leaders.at_war[w][i] {
                        0
                    } else if self.leaders.allied[w][i] {
                        2
                    } else {
                        1
                    };
                }
                sink.leaf_slice_i32(name, width, count, &buf[..count.min(8)]);
            }
            "treaties" => {
                let mut buf = [0i32; 8];
                for (i, slot) in buf[..count.min(8)].iter_mut().enumerate() {
                    *slot = if i >= players {
                        a.unseated_treaties.get(i).copied().unwrap_or(0)
                    } else if i == w {
                        1
                    } else {
                        self.leaders.treaties[w][i]
                    };
                }
                sink.leaf_slice_i32(name, width, count, &buf[..count.min(8)]);
            }
            "agendas" => {
                let mut buf = [0i32; 8];
                let row = self.leaders.agendas.get(w);
                for (i, slot) in buf[..count.min(8)].iter_mut().enumerate() {
                    *slot = if i < players {
                        row.and_then(|r| r.get(i)).copied().unwrap_or(0)
                    } else {
                        0
                    };
                }
                sink.leaf_slice_i32(name, width, count, &buf[..count.min(8)]);
            }
            "capital_stamp" => sink.leaf_slice_i64(name, width, count, &a.capital_stamp),
            "aggression" => sink.leaf_slice_i32(name, width, count, &a.aggression),
            "strong" => sink.leaf_slice_i32(name, width, count, &a.strong),
            "weak" => sink.leaf_slice_i32(name, width, count, &a.weak),
            "invaders" => sink.leaf_slice_i32(name, width, count, &c.invaders),
            "got_diplo_message" => sink.leaf_scalar(name, width, Some(a.got_diplo_message)),
            // Frozen (item 4159's scan, entry 131 §1): `Leader::init`'s
            // per-slot clear is the one store the executable makes to it,
            // and it writes 0 (`rondata::stores`, `docs/LEADERS.md` §7.5).
            "last_spoke" => sink.leaf_zeros(name, width, count, true),
            "city_num" => sink.leaf_scalar(name, width, Some(pre.city_num[w])),
            "village_num" => sink.leaf_scalar(name, width, Some(i64::from(c.village_num))),
            // `city_mine` (`+0x400`) moves with `city_num` at every store:
            // `Build::activate`'s founding, `City::close`'s loss and
            // `Leader::init`'s count of a scenario's cities (§20).
            "city_mine" => sink.leaf_scalar(name, width, Some(pre.city_num[w])),
            // `city_mark` (`+0x408`): `Cities::init_city` raises it to the
            // slot taken plus one, and `close_city` and `capture_city` trim
            // it past the dead slots at the top, so it is the last live slot
            // of the leader's list plus one.
            "city_mark" => sink.leaf_scalar(name, width, Some(pre.city_mark[w])),
            // `cities_built` (`+0x820`): `Build::activate`'s counted
            // founding and `Setup::build_cities`' start city.
            "cities_built" => sink.leaf_scalar(
                name,
                width,
                Some(i64::from(self.cities.city_tally[w].built)),
            ),
            "units_built" => sink.leaf_scalar(name, width, Some(i64::from(m.units_built))),
            "buildings_built" => sink.leaf_scalar(
                name,
                width,
                Some(i64::from(self.cities.city_tally[w].buildings_built)),
            ),
            // `team_color` (`+0x6928`): `Setup::build_game` runs
            // `Leader::init(who, tribe, who)`, and
            // `Game::init_rules_and_teams` writes the slot's own number.
            "team_color" => sink.leaf_scalar(name, width, Some(w as i64)),
            "chat_status" => {
                let team = |p: usize| self.leaders.team.get(p).copied().unwrap_or(8);
                let is_team = |a: usize, b: usize| {
                    a == b || ((0..4).contains(&team(a)) && team(a) == team(b))
                };
                let mut buf = [0i32; 8];
                for (j, slot) in buf[..count.min(8)].iter_mut().enumerate() {
                    *slot =
                        i32::from(!(j < players && ((!pre.teams && !pre.coop) || is_team(w, j))));
                }
                sink.leaf_slice_i32(name, width, count, &buf[..count.min(8)]);
            }
            // `lost_city_stamp` (`+0x410`): `City::close` stamps the frame a
            // city is lost; before any, `Leader::init`'s −90 (`0xffffffa6`).
            "lost_city_stamp" => sink.leaf_scalar(
                name,
                width,
                Some(
                    self.cities
                        .lost_city_stamp
                        .get(w)
                        .copied()
                        .flatten()
                        .unwrap_or(-90),
                ),
            ),
            "wonder_mark" => sink.leaf_scalar(name, width, Some(i64::from(c.wonder_mark))),
            "popwin_stamp" => sink.leaf_scalar(name, width, Some(a.popwin_stamp)),
            "popwin_timer" => sink.leaf_scalar(name, width, Some(i64::from(a.popwin_timer))),
            "econ" => sink.leaf_slice_i32(name, width, count, &a.econ),
            "escrow" => sink.leaf_slice_i32(name, width, count, &l.escrow),
            "escrow_rate" => sink.leaf_slice_i32(name, width, count, &c.escrow_rate),
            "worst_good" => sink.leaf_scalar(name, width, Some(a.worst_good as i64)),
            "best_good" => sink.leaf_scalar(name, width, Some(a.best_good as i64)),
            "shortages" => sink.leaf_scalar(name, width, Some(i64::from(a.shortages))),
            "reg_known_rares" => push_reg(&c.reg_known_rares, 0, false),
            "reg_unpack_merch" => push_reg(&c.reg_unpack_merch, 0, false),
            "known_rares" => sink.leaf_scalar(name, width, Some(i64::from(a.known_rares))),
            "rares_collected" => sink.leaf_slice_i32(name, width, count, &h.rares_collected),
            "production_step" => sink.leaf_scalar(name, width, Some(i64::from(a.step.number()))),
            "prod_script_run" => sink.leaf_scalar(name, width, Some(i64::from(a.script_live))),
            "script_step" => sink.leaf_scalar(name, width, Some(i64::from(a.script_step))),
            "wonder_mod" => sink.leaf_scalar(name, width, Some(i64::from(a.wonder_mod))),
            "ground_mod" => sink.leaf_scalar(name, width, Some(i64::from(a.ground_mod))),
            "air_mod" => sink.leaf_scalar(name, width, Some(i64::from(a.air_mod))),
            "sea_mod" => sink.leaf_scalar(name, width, Some(i64::from(a.sea_mod))),
            "infra_mod" => sink.leaf_scalar(name, width, Some(i64::from(a.infra_mod))),
            "defense_mod" => sink.leaf_scalar(name, width, Some(i64::from(a.defense_mod))),
            "gather_stamp" => sink.leaf_scalar(name, width, Some(l.gather_stamp)),
            "flock_stamp" => sink.leaf_scalar(
                name,
                width,
                Some(self.gaia.flock_stamp.get(w).copied().unwrap_or(0)),
            ),
            "tech_frame" => sink.leaf_scalar(name, width, Some(a.tech_frame)),
            // `Leader::calc_attrition`'s one store (`docs/LEADERS.md` §5.2).
            "att" => sink.leaf_scalar(
                name,
                width,
                Some(i64::from(
                    self.territory.players.get(w).map_or(0, |p| p.strength),
                )),
            ),
            // Item 4162 (`crate::leaders::words`)
            "multi_diff" => {
                sink.leaf_scalar(name, width, Some(i64::from(self.leader_multi_diff(who))))
            }
            "handicap" => sink.leaf_scalar(name, width, Some(i64::from(self.leader_handicap(who)))),
            "cannon_time" => {
                sink.leaf_scalar(name, width, Some(i64::from(self.leader_cannon_time(who))))
            }
            "misery" => sink.leaf_scalar(name, width, Some(i64::from(self.leader_misery(who)))),
            "pop_issues" => {
                sink.leaf_scalar(name, width, Some(i64::from(self.leader_pop_issues(who))))
            }
            "city_name" => {
                sink.leaf_scalar(name, width, Some(i64::from(self.leader_city_name(who))))
            }
            "anti_att" => sink.leaf_scalar(name, width, Some(i64::from(self.leader_anti_att(who)))),
            // Item 4167 (`crate::leaders::marks`)
            "fort_mark" => {
                sink.leaf_scalar(name, width, Some(i64::from(self.leader_fort_mark(who))))
            }
            "oil_well_mark" => {
                sink.leaf_scalar(name, width, Some(i64::from(self.leader_oil_well_mark(who))))
            }
            "wonders_built" => {
                sink.leaf_scalar(name, width, Some(i64::from(self.leader_wonders_built(who))))
            }
            "wonders_held" => {
                sink.leaf_scalar(name, width, Some(i64::from(self.leader_wonders_held(who))))
            }
            "senates_built" => {
                sink.leaf_scalar(name, width, Some(i64::from(self.leader_senates_built(who))))
            }
            "forts_built" => {
                sink.leaf_scalar(name, width, Some(i64::from(self.leader_forts_built(who))))
            }
            "scholar_militia" => {
                sink.leaf_scalar(name, width, Some(i64::from(pre.scholar_militia[w])))
            }
            "supply_mark" => {
                sink.leaf_scalar(name, width, Some(i64::from(self.leader_supply_mark(who))))
            }
            "dock_queued" | "stable_queued" | "factory_queued" | "air_queued"
            | "barracks_queued" | "combat_queued" => sink.leaf_scalar(
                name,
                width,
                self.leader_armed_queued(who, name).map(i64::from),
            ),
            "tech_cat_frame" => sink.leaf_slice_i64(name, width, count, &a.tech_cat_frame),
            "site_mark" => sink.leaf_scalar(name, width, Some(i64::from(a.site_mark))),
            "pop_cap" => sink.leaf_scalar(name, width, Some(i64::from(m.cap))),
            "army_high" => sink.leaf_scalar(name, width, Some(i64::from(c.army_high))),
            "peasant_high" => sink.leaf_scalar(name, width, Some(i64::from(c.peasant_high))),
            "scholar_high" => sink.leaf_scalar(name, width, Some(i64::from(c.scholar_high))),
            "caravan_high" => sink.leaf_scalar(name, width, Some(i64::from(c.caravan_high))),
            "merchant_high" => sink.leaf_scalar(name, width, Some(i64::from(c.merchant_high))),
            "city_high" => sink.leaf_scalar(name, width, Some(i64::from(c.city_high))),
            "village_high" => sink.leaf_scalar(name, width, Some(i64::from(c.village_high))),
            "population_high" => sink.leaf_scalar(name, width, Some(i64::from(c.population_high))),
            "city_pop_high" => sink.leaf_scalar(name, width, Some(i64::from(c.city_pop_high))),
            "resources_controlled" => {
                sink.leaf_scalar(name, width, Some(i64::from(c.resources_controlled)))
            }
            "goody_box_resources" => {
                sink.leaf_scalar(name, width, Some(i64::from(l.goody_box_resources)))
            }
            "collected" => sink.leaf_slice_i32(name, width, count, &l.collected),
            "gather_slots" => sink.leaf_slice_i32(name, width, count, &l.gather_slots),
            "filled_gather_slots" => {
                sink.leaf_slice_i32(name, width, count, &c.filled_gather_slots)
            }
            "gather_slots_high" => sink.leaf_slice_i32(name, width, count, &l.gather_slots_high),
            "age_stamp" => {
                let mut buf = [-1i64; 7];
                for (i, s) in t.age_stamp.iter().enumerate().take(7) {
                    buf[i] = s.unwrap_or(-1);
                }
                sink.leaf_slice_i64(name, width, count, &buf[..count.min(7)]);
            }
            "bonus_cap" => sink.leaf_slice_i32(name, width, count, &h.bonus_cap),
            "active" => sink.leaf_scalar(name, width, Some(i64::from(c.active))),
            "control" => sink.leaf_scalar(name, width, Some(i64::from(m.control))),
            "combat" => sink.leaf_scalar(name, width, Some(i64::from(c.combat))),
            "non_siege" => sink.leaf_scalar(name, width, Some(i64::from(c.non_siege))),
            "sea_combat" => sink.leaf_scalar(name, width, Some(i64::from(c.sea_combat))),
            "siege" => sink.leaf_scalar(name, width, Some(i64::from(c.siege))),
            "defense" => sink.leaf_scalar(name, width, Some(i64::from(c.defense))),
            "attack" => sink.leaf_scalar(name, width, Some(i64::from(c.attack))),
            "pop" => sink.leaf_scalar(name, width, Some(i64::from(c.pop))),
            "naval" => sink.leaf_scalar(name, width, Some(i64::from(c.naval))),
            "air" => sink.leaf_scalar(name, width, Some(i64::from(c.air))),
            "missile" => sink.leaf_scalar(name, width, Some(i64::from(c.missile))),
            "transports" => sink.leaf_scalar(name, width, Some(i64::from(c.transports))),
            "fishermen" => sink.leaf_scalar(name, width, Some(i64::from(c.fishermen))),
            "idle_fishermen" => sink.leaf_scalar(name, width, Some(i64::from(c.idle_fishermen))),
            "peasants" => sink.leaf_scalar(name, width, Some(i64::from(c.peasants))),
            "scholars" => sink.leaf_scalar(name, width, Some(i64::from(c.scholars))),
            "caras" => sink.leaf_scalar(name, width, Some(i64::from(c.caras))),
            "merchants" => sink.leaf_scalar(name, width, Some(i64::from(c.merchants))),
            "scouts" => sink.leaf_scalar(name, width, Some(i64::from(c.scouts))),
            "fighters" => sink.leaf_scalar(name, width, Some(i64::from(c.fighters))),
            "bombers" => sink.leaf_scalar(name, width, Some(i64::from(c.bombers))),
            "cruise" => sink.leaf_scalar(name, width, Some(i64::from(c.cruise))),
            "nuke" => sink.leaf_scalar(name, width, Some(i64::from(c.nuke))),
            "wars" => sink.leaf_scalar(name, width, Some(i64::from(c.wars))),
            "allies" => sink.leaf_scalar(name, width, Some(i64::from(c.allies))),
            "active_wars" => sink.leaf_scalar(name, width, Some(i64::from(c.active_wars))),
            "active_wars_with" => {
                sink.leaf_scalar(name, width, Some(i64::from(c.active_wars_with)))
            }
            "free_peasants" => sink.leaf_scalar(name, width, Some(i64::from(c.free_peasants))),
            "xport_peasants" => sink.leaf_scalar(name, width, Some(i64::from(c.xport_peasants))),
            "gatherers" => sink.leaf_scalar(name, width, Some(i64::from(c.gatherers))),
            "home_reg" => sink.leaf_scalar(
                name,
                width,
                Some(
                    if c.home_reg >= 0 && (c.home_reg as usize) < self.world.region_count() {
                        i64::from(self.world.region_number(c.home_reg as u16))
                    } else {
                        i64::from(c.home_reg)
                    },
                ),
            ),
            "attacked" => sink.leaf_scalar(name, width, Some(i64::from(c.attacked))),
            "full_cities" => sink.leaf_scalar(name, width, Some(i64::from(c.full_cities))),
            "explored" => sink.leaf_scalar(name, width, Some(i64::from(c.explored))),
            "territory" => sink.leaf_scalar(name, width, Some(i64::from(h.territory))),
            "effective_pop" => sink.leaf_scalar(name, width, Some(i64::from(a.effective_pop))),
            "other_team_terr" => sink.leaf_scalar(name, width, Some(i64::from(c.other_team_terr))),
            "min_other_team_terr" => {
                sink.leaf_scalar(name, width, Some(i64::from(c.min_other_team_terr)))
            }
            "my_team_terr" => sink.leaf_scalar(name, width, Some(i64::from(c.my_team_terr))),
            "retargets" => sink.leaf_scalar(
                name,
                width,
                Some(i64::from(
                    self.combat.retargets.get(w).copied().unwrap_or(0),
                )),
            ),
            "peasants_garr" => sink.leaf_scalar(name, width, Some(i64::from(c.peasants_garr))),
            "stable_garr" => sink.leaf_scalar(name, width, Some(i64::from(c.stable_garr))),
            "scout_garr" => sink.leaf_scalar(name, width, Some(i64::from(c.scout_garr))),
            "barracks_garr" => sink.leaf_scalar(name, width, Some(i64::from(c.barracks_garr))),
            "frame_attacked" => sink.leaf_scalar(name, width, Some(a.frame_attacked)),
            "attacked_by" => sink.leaf_scalar(name, width, Some(i64::from(a.attacked_by))),
            "gov_hero_frame" => sink.leaf_scalar(name, width, Some(t.gov_hero_frame)),
            "strategy" => push_reg(&c.strategy, 0, false),
            "reg_active" => push_reg(&c.reg_active, 0, false),
            "reg_combat" => push_reg(&c.reg_combat, 0, false),
            "reg_defense" => push_reg(&c.reg_defense, 0, false),
            "reg_attack" => push_reg(&c.reg_attack, 0, false),
            "reg_pop" => push_reg(&c.reg_pop, 0, false),
            "reg_naval" => push_reg(&c.reg_naval, 0x3f, false),
            "reg_transports" => push_reg(&c.reg_transports, 0x3f, false),
            "reg_peasants" => push_reg(&c.reg_peasants, 0, false),
            "reg_free_peasants" => push_reg(&c.reg_free_peasants, 0, true),
            "reg_xport_peasants" => push_reg(&c.reg_xport_peasants, 0, false),
            "reg_gatherers" => push_reg(&c.reg_gatherers, 0, false),
            "reg_gather_slots" => push_reg(&c.reg_gather_slots, 0, false),
            "reg_cities" => push_reg(&c.reg_cities, 0, false),
            "reg_docks" => push_reg(&c.reg_docks, 0, false),
            "reg_land" => push_reg(&c.reg_land, 0, false),
            "num_units" => sink.leaf_slice_i32(name, width, count, &m.by_type),
            "num_queued" => {
                let mut v = [0i32; 806];
                let cap = count.min(v.len());
                for (r, &n) in m.queued_by_type.iter().enumerate() {
                    if 0x32 + r < cap {
                        v[0x32 + r] = n;
                    }
                }
                for (rec, &n) in pre.sites_by_rec[w].iter().enumerate() {
                    if 0x19e + rec < cap {
                        v[0x19e + rec] = i32::from(n);
                    }
                }
                for (id, &n) in t.queued.iter().enumerate() {
                    let ti = bases.index(id);
                    if ti >= 0x220 && (ti as usize) < cap {
                        v[ti as usize] = n;
                    }
                }
                sink.leaf_slice_i32(name, width, count, &v[..cap]);
            }
            "num_buildings" => sink.leaf_u16s(name, count, &pre.num_buildings[w]),
            "reg_buildings" => sink.leaf_sparse_u16(name, count, &pre.reg_buildings[w]),
            "hero_mark" => sink.leaf_scalar(
                name,
                width,
                Some(self.roster.heroes.get(w).map_or(0, |x| x.mark as i64)),
            ),
            "special_mark" => sink.leaf_scalar(
                name,
                width,
                Some(self.roster.specials.get(w).map_or(0, |x| x.mark as i64)),
            ),
            "caravan_mark" => sink.leaf_scalar(
                name,
                width,
                Some(self.economy.caravans.get(w).map_or(0, |x| x.mark as i64)),
            ),
            "plunder_scale" => sink.leaf_scalar(name, width, Some(i64::from(PLUNDER_SCALE_BITS))),
            "ages_queued" => sink.leaf_scalar(name, width, Some(i64::from(t.ages_queued))),
            "epochs_queued" => sink.leaf_scalar(name, width, Some(i64::from(t.epochs_queued))),
            "reg_attacked" => push_reg(&c.reg_attacked, 0, false),
            "reg_wars" => push_reg(&c.reg_wars, 0, false),
            "reg_neutrals" => push_reg(&c.reg_neutrals, 0, false),
            "reg_allies" => push_reg(&c.reg_allies, 0, false),
            "ally_mask" => sink.leaf_scalar(name, width, Some(i64::from(c.ally_mask))),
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
            | "num_ctw_rate_bonuses" => sink.leaf_zeros(name, width, count, true),
            "ctw_hero_retreat_stamp" => sink.leaf_scalar(name, width, Some(-1000)),
            "disable_building_attrition" => sink.leaf_scalar(
                name,
                width,
                Some(i64::from(self.cities.nation[w].disable_building_attrition)),
            ),
            "cities_captured" => sink.leaf_scalar(
                name,
                width,
                Some(i64::from(self.cities.city_tally[w].captured)),
            ),
            "cities_lost" => {
                sink.leaf_scalar(name, width, Some(i64::from(self.cities.city_tally[w].lost)))
            }
            "nuke_stamp" => sink.leaf_scalar(name, width, Some(self.combat.nukes.stamp_of(who))),
            "nukes_used" => {
                sink.leaf_scalar(name, width, Some(i64::from(self.combat.nukes.used_of(who))))
            }
            "dock_mark" => sink.leaf_scalar(
                name,
                width,
                Some(self.ai.docks.get(w).map_or(0, |d| d.mark as i64)),
            ),
            "reg_forts" => {
                let mut buf = [0i32; 128];
                let rc = self.world.region_count().min(buf.len());
                for (r, slot) in buf.iter_mut().enumerate().take(rc) {
                    *slot = self.reg_forts(who, r as u16);
                }
                push_reg(&buf[..rc], 0, false);
            }
            "barracks_units" => sink.leaf_scalar(name, width, Some(pre.trained[w][0])),
            "stable_units" => sink.leaf_scalar(name, width, Some(pre.trained[w][1])),
            "combat_units" => sink.leaf_scalar(name, width, Some(pre.trained[w][2])),
            "factory_units" => sink.leaf_scalar(name, width, Some(pre.trained[w][3])),
            "dock_units" => sink.leaf_scalar(name, width, Some(pre.trained[w][4])),
            "air_units" => sink.leaf_scalar(name, width, Some(pre.trained[w][5])),
            _ if crate::leaders::tallies::LEAVES.contains(&name)
                && !crate::leaders::tallies::OFF_THE_LINE.contains(&name) =>
            {
                sink.leaf_opt_vec(name, width, count, self.leader_tally_leaf(who, name));
            }
            _ if crate::leaders::endgame::ENDGAME_LEAVES.contains(&name) => {
                sink.leaf_scalar(name, width, self.leader_endgame_leaf(who, name));
            }
            _ if crate::leaders::declare::DECLARE_LEAVES.contains(&name) => {
                sink.leaf_opt_vec(name, width, count, self.leader_declare_leaf(who, name));
            }
            "good_deeds" => match self.leaders.declare.get(w) {
                Some(d) => sink.leaf_slice_i32(name, width, count, &d.good_deeds),
                None => sink.leaf_zeros(name, width, count, false),
            },
            _ if crate::leaders::tribute::TRIBUTE_LEAVES.contains(&name) => {
                sink.leaf_opt_vec(name, width, count, self.leader_tribute_leaf(who, name));
            }
            _ if crate::leaders::taunt::TAUNT_LEAVES.contains(&name) => {
                sink.leaf_opt_vec(name, width, count, self.leader_taunt_leaf(who, name));
            }
            _ if STEP_VI_OFF_THE_LINE.contains(&name) => {
                sink.leaf_zeros(name, width, count, false);
            }
            _ if crate::leaders::score::SCORE_LEAVES.contains(&name) => {
                sink.leaf_scalar(name, width, self.leader_score_leaf(who, name));
            }
            _ if crate::leaders::finished::FINISHED_LEAVES.contains(&name) => {
                sink.leaf_opt_vec(name, width, count, self.leader_finished_leaf(who, name));
            }
            "high_buildings" => {
                let mut buf = [0u16; 129];
                if let Some(v) = self.cities.building_high.get(w) {
                    for (r, &n) in v.iter().enumerate().take(count.min(129)) {
                        buf[r] = n as u16;
                    }
                }
                sink.leaf_u16s(name, count, &buf[..count.min(129)]);
            }
            "territory_high" => sink.leaf_scalar(
                name,
                width,
                Some(i64::from(
                    self.territory.territory_high.get(w).copied().unwrap_or(0),
                )),
            ),
            "reg_terr" => {
                let mut buf = [0i32; 128];
                let rc = self.world.region_count().min(buf.len());
                for (r, slot) in buf.iter_mut().enumerate().take(rc) {
                    *slot = self.reg_terr(who, r as u16);
                }
                push_reg(&buf[..rc], 0, false);
            }
            _ if crate::leaders::rates::RATE_LEAVES.contains(&name) => {
                sink.leaf_scalar(name, width, self.leader_rate_leaf(who, name));
            }
            _ => sink.leaf_zeros(name, width, count, false),
        }
    }
}
