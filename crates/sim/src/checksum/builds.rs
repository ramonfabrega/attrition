//! **The builds line** (`CheckSums::check_builds@00937290`,
//! `docs/CHECKSUM.md` §7 and §14): per active leader in slot order, per
//! live building in its object band in `o` order, `BuildData::walk_data
//! @0062f270`'s ranges — the founder and age bytes, the sub-object's, the
//! object's and the wall record's ranges with their locals, the build
//! record's 22 bytes, the queue, the mining list and the gather points'
//! count, then `orig_type`.
//!
//! Every field is named by its type record (`types.txt`: `SubObjectData`,
//! `ObjectData`, `WallData`, `BuildData`, `QueueItem`, `ArrayBaseMaster`);
//! the tables below are those names, offsets and widths, and
//! `rondata::diff::checksum_lines` decodes both sides by them.

use super::{Adler, COORD_MASK, ChecksumSink, Line};
use crate::Sim;

/// **`ObjectData`'s walked 34 bytes** (`+0x20..+0x42`, `myhits`..
/// `launch_frames`; `Object::walk_data@00647830`): `(name, offset, width)`.
pub const OBJECT_FIELDS: &[(&str, usize, usize)] = &[
    ("myhits", 0x20, 4),
    ("damage", 0x24, 4),
    ("inside_down", 0x28, 2),
    ("up", 0x2a, 2),
    ("down", 0x2c, 2),
    ("down_who", 0x2e, 2),
    ("uid", 0x30, 2),
    ("hold_frames", 0x32, 2),
    ("near_o", 0x34, 2),
    ("near_who", 0x36, 2),
    ("healing", 0x38, 2),
    ("infiltrated", 0x3a, 1),
    ("damage_frac", 0x3b, 1),
    ("mylos", 0x3c, 1),
    ("targeted", 0x3d, 1),
    ("inside_down_who", 0x3e, 1),
    ("up_who", 0x3f, 1),
    ("visible", 0x40, 1),
    ("launch_frames", 0x41, 1),
];

/// **`WallData`'s walked 30 bytes** (`+0x48..+0x66`, `job_counter`..
/// `demolition`; `WallData::walk_data@00642510`).
pub const WALL_FIELDS: &[(&str, usize, usize)] = &[
    ("job_counter", 0x48, 4),
    ("job_counter_2", 0x4c, 4),
    ("constr_time", 0x50, 4),
    ("construct_hits", 0x54, 4),
    ("gpiece", 0x58, 4),
    ("frame_started", 0x5c, 4),
    ("build_masks", 0x60, 2),
    ("ever_seen", 0x62, 1),
    ("ever_seen_completed", 0x63, 1),
    ("helpers", 0x64, 1),
    ("demolition", 0x65, 1),
];

/// **`BuildData`'s walked 22 bytes** (`+0x70..+0x86`, `gather_down`..
/// `infiltrate2`). `+0x78` is `BuildData_u_120`, the union the dump prints
/// as `fort`, `dock` and `oil_well` (and a farm's record slot).
pub const BUILD_FIELDS: &[(&str, usize, usize)] = &[
    ("gather_down", 0x70, 2),
    ("city", 0x72, 2),
    ("city_down", 0x74, 2),
    ("wonder", 0x76, 2),
    ("u78", 0x78, 2),
    ("recharging", 0x7a, 2),
    ("attack_ox", 0x7c, 2),
    ("stance", 0x7e, 1),
    ("founder", 0x7f, 1),
    ("gather_max", 0x80, 1),
    ("attack_whom", 0x81, 1),
    ("queued", 0x82, 1),
    ("max_age", 0x83, 1),
    ("infiltrate", 0x84, 1),
    ("infiltrate2", 0x85, 1),
];

/// **A `QueueItem`'s walked 18 bytes** of its 20 (`BuildQueue::walk_data
/// @006305f0` folds `[item, item + 0x12)`).
pub const QUEUE_ITEM_FIELDS: &[(&str, usize, usize)] = &[
    ("job_counter", 0x0, 4),
    ("type", 0x4, 2),
    ("good[0]", 0x6, 2),
    ("good[1]", 0x8, 2),
    ("good[2]", 0xa, 2),
    ("cost[0]", 0xc, 2),
    ("cost[1]", 0xe, 2),
    ("cost[2]", 0x10, 2),
];

/// `BASE_BUILDTYPES`: a building type's `TypeIndex` is this plus its index
/// in the build-type table (`docs/TECH.md`, "The type space").
const BASE_BUILDTYPES: i32 = 0x19e;

/// `BASE_TECHTYPES`: the first age's `TypeIndex`, where the techs begin.
const BASE_TECHTYPES: i32 = 0x220;

/// `DISBAND`'s `TypeIndex`, a queue entry's `type` for a disband job.
const DISBAND_TYPE: i16 = 0x29a;

/// Precomputed per-walk lookup tables for `walk_builds` (O(B + C) once per frame
/// instead of O(B) per building).
struct BuildsPrecomp {
    city_index: Vec<i64>,
    city_down: Vec<i64>,
    farm_slot: Vec<i64>,
    wonder_slot: Vec<i64>,
    first_age: i64,
}

/// A `Range`-building closure's bytes, little endian, by width.
fn put(b: &mut [u8], base: usize, at: usize, width: usize, v: i64) {
    let bytes = v.to_le_bytes();
    b[at - base..at - base + width].copy_from_slice(&bytes[..width]);
}

impl Sim {
    /// `(o, who)` of a combat object, as the original's `_o`/`_who` pairs
    /// hold it.
    /// A building's `TypeIndex` (`ptype +4`): `BASE_BUILDTYPES` plus its
    /// type's place, 0 for none.
    pub(super) fn building_type_index(&self, b: usize) -> i64 {
        self.buildings[b]
            .ty
            .map_or(0, |t| i64::from(BASE_BUILDTYPES) + t as i64)
    }

    pub(crate) fn obj_o_who(&self, o: crate::combat::Obj) -> (i64, i64) {
        match o {
            crate::combat::Obj::Unit(u) => self
                .units
                .get(u)
                .map_or((-1, -1), |x| (i64::from(x.index), i64::from(x.owner))),
            crate::combat::Obj::Building(b) => self
                .buildings
                .get(b)
                .map_or((-1, -1), |x| (i64::from(x.index), i64::from(x.owner))),
        }
    }

    /// `SubObjectData::flags` of a building: `0x1` in use, `0x2` started
    /// (`Wall::start`), `0x4` active, `0x20` a city's type
    /// (`SubObject::init` ORs it in when the type's vtable `+100`,
    /// `BuildTypeData::is_city`, answers), `0x40` the type's `DETECT`
    /// objmask (`Object::init@00647750:39`, vslot `+0x148` asked
    /// `0x2000000`, as a unit's; item 4412: run1697's Lookout `2008` on
    /// 525, ours 1, theirs 0x41), `0x80` attacking.
    fn build_flags_byte(&self, b: usize) -> u8 {
        let bd = &self.buildings[b];
        let city = bd
            .ty
            .is_some_and(|t| crate::cities::build::is_city(&self.tables.build_types, t));
        let detect = bd.ty.is_some_and(|t| {
            self.tables.build_types[t]
                .combat
                .as_ref()
                .is_some_and(|c| c.obj_masks & crate::combat::mask::DETECT != 0)
        });
        [
            (0x1, bd.alive),
            (0x2, bd.started),
            (0x4, bd.active),
            (0x10, bd.damage_marked),
            (0x20, city),
            (0x40, detect),
            (0x80, bd.attacking),
        ]
        .iter()
        .filter(|(_, on)| *on)
        .fold(0u8, |w, (bit, _)| w | bit)
    }

    /// `WallData::build_masks` of a building, from the bits this crate
    /// keeps (`docs/CHECKSUM.md` §14). `0x8` is the type's and `0x80` the
    /// button's: `Build::init@00629740:281` sets both under
    /// `can_carry(AIR)`, whose strict test is [`Sim::is_hangar`], and
    /// nothing clears `0x8` (item 5674, `docs/RECGAME.md` §272).
    pub fn build_masks_word(&self, b: usize) -> u16 {
        let bd = &self.buildings[b];
        let hangar = bd.ty.is_some_and(|t| self.is_hangar(t));
        [
            // The explicit attack order (`Group::action_attack@00712490`,
            // item 5661, `docs/GROUPS.md` §10.1).
            (0x4, bd.ordered),
            (0x8, hangar),
            (0x10, bd.under_attack & 0x1 != 0),
            (0x20, bd.under_attack & 0x2 != 0),
            (0x40, bd.queue.infinite),
            (0x80, bd.repeat_air),
            (0x100, bd.regen_roads),
            (0x400, bd.had_helpers),
            (0x800, bd.gather_bumped),
            (0x1000, bd.activated),
            (0x2000, bd.no_builder),
            (0x4000, bd.eject_pending),
            (0x8000, bd.jammed),
        ]
        .iter()
        .filter(|(_, on)| *on)
        .fold(0u16, |w, (bit, _)| w | bit)
    }

    /// The building's 34 `ObjectData` bytes ([`OBJECT_FIELDS`]).
    pub(crate) fn object_bytes(&self, b: usize) -> [u8; 0x42 - 0x20] {
        let bd = &self.buildings[b];
        let mut v = [0u8; 0x42 - 0x20];
        let mut p = |at, w, x: i64| put(&mut v, 0x20, at, w, x);
        p(0x20, 4, i64::from(bd.hits));
        p(0x24, 4, i64::from(bd.damage));
        // `inside_down`: the chain's head, the first captain in
        // (`Object::insert_inside@00647e90` appends at the bottom; item
        // 4257: run1597's 8281 has the University 1/2018's 30 above 42).
        let inside = bd.garrison.first().map(|&u| {
            (
                i64::from(self.units[u].index),
                i64::from(self.units[u].owner),
            )
        });
        p(0x28, 2, inside.map_or(-1, |x| x.0));
        // The world cell's chain of objects, held as the original holds
        // its four words (`docs/COLLISION.md` §3.2, item 4098).
        let chain = bd.chain;
        p(0x2a, 2, i64::from(chain.up));
        p(0x2c, 2, i64::from(chain.down));
        p(0x2e, 2, i64::from(chain.down_who));
        p(0x30, 2, i64::from(bd.uid));
        p(0x32, 2, i64::from(bd.hold_frames));
        let near = bd.near.map_or((-1, -1), |o| self.obj_o_who(o));
        p(0x34, 2, near.0);
        p(0x36, 2, near.1);
        p(0x38, 2, i64::from(bd.healing));
        p(0x3a, 1, i64::from(bd.infiltrated));
        p(0x3b, 1, i64::from(bd.damage_frac));
        p(0x3c, 1, i64::from(bd.mylos));
        p(0x3d, 1, i64::from(bd.targeted));
        p(0x3e, 1, inside.map_or(i64::from(bd.owner), |x| x.1));
        p(0x3f, 1, i64::from(chain.up_who));
        p(0x40, 1, i64::from(bd.visible));
        p(0x41, 1, i64::from(bd.launch_frames));
        v
    }

    /// The building's 30 `WallData` bytes ([`WALL_FIELDS`]); `gpiece` is the
    /// renderer's piece, handed in.
    fn wall_bytes(&self, b: usize, gpiece: i32) -> [u8; 0x66 - 0x48] {
        let bd = &self.buildings[b];
        let mut v = [0u8; 0x66 - 0x48];
        let mut p = |at, w, x: i64| put(&mut v, 0x48, at, w, x);
        p(0x48, 4, i64::from(bd.job_counter));
        p(0x4c, 4, i64::from(bd.job_counter_2));
        p(0x50, 4, i64::from(bd.constr_time));
        p(0x54, 4, i64::from(bd.construct_hits));
        p(0x58, 4, i64::from(gpiece));
        p(0x5c, 4, i64::from(bd.frame_started));
        p(0x60, 2, i64::from(self.build_masks_word(b)));
        p(0x62, 1, i64::from(bd.ever_seen));
        p(0x63, 1, i64::from(bd.ever_seen_completed));
        p(0x64, 1, i64::from(bd.helpers));
        // `demolition` (+0x65): `Wall::init` zeroes it; no writer here.
        p(0x65, 1, 0);
        v
    }

    /// The building's 22 `BuildData` bytes ([`BUILD_FIELDS`]).
    #[cfg(test)]
    pub(crate) fn build_bytes(&self, b: usize) -> [u8; 0x86 - 0x70] {
        let pre = self.builds_precomp();
        self.build_bytes_with(b, &pre)
    }

    fn builds_precomp(&self) -> BuildsPrecomp {
        let nb = self.buildings.len();
        let nc = self.cities.cities.len();
        let mut city_index = vec![-1i64; nc];
        let mut city_down = vec![-1i64; nb];
        let mut per_owner = [0i64; 16];
        for (c, city) in self.cities.cities.iter().enumerate() {
            let w = city.owner as usize;
            let idx = if w < per_owner.len() {
                let cur = per_owner[w];
                per_owner[w] = cur + 1;
                cur
            } else {
                self.city_index_in_owner(c) as i64
            };
            city_index[c] = idx;
            let mut prev = city.building;
            for &m in &city.members {
                if prev < nb && self.buildings[prev].city == Some(c) && city_down[prev] < 0 {
                    city_down[prev] = i64::from(self.buildings[m].index);
                }
                prev = m;
            }
        }
        let mut farm_slot = vec![-1i64; nb];
        for (i, &b) in self.cities.farm_order.iter().enumerate() {
            if b < nb && farm_slot[b] < 0 {
                farm_slot[b] = i as i64;
            }
        }
        let mut wonder_slot = vec![-1i64; nb];
        for (owner, ai) in self.ai.ai.iter().enumerate() {
            for (i, &entry) in ai.census.wonder_slots.iter().enumerate() {
                if let Some(b) = entry
                    && b < nb
                    && self.buildings[b].owner as usize == owner
                    && wonder_slot[b] < 0
                {
                    wonder_slot[b] = i as i64;
                }
            }
        }
        let first_age = self
            .tables
            .tech_tree
            .types
            .iter()
            .position(|d| matches!(d.kind, crate::tech::Kind::Age(_)))
            .unwrap_or(0) as i64;
        BuildsPrecomp {
            city_index,
            city_down,
            farm_slot,
            wonder_slot,
            first_age,
        }
    }

    fn build_bytes_with(&self, b: usize, pre: &BuildsPrecomp) -> [u8; 0x86 - 0x70] {
        let bd = &self.buildings[b];
        let mut v = [0u8; 0x86 - 0x70];
        let mut p = |at, w, x: i64| put(&mut v, 0x70, at, w, x);
        let gather_down = bd
            .gather_head
            .map_or(-1, |u| i64::from(self.units[u].index));
        p(0x70, 2, gather_down);
        let (city, city_down) = match bd.city {
            Some(c) => (pre.city_index[c], pre.city_down[b]),
            None => (-1, -1),
        };
        p(0x72, 2, city);
        p(0x74, 2, city_down);
        p(0x76, 2, pre.wonder_slot[b]);
        let slot = if pre.farm_slot[b] >= 0 {
            Some(pre.farm_slot[b])
        } else {
            bd.dock_slot
                .or(bd.fort_slot)
                .or(bd.oil_slot)
                .map(|i| i as i64)
        };
        p(0x78, 2, slot.unwrap_or(-1));
        p(0x7a, 2, i64::from(bd.recharging));
        let target = bd.target.map_or((-1, -1), |o| self.obj_o_who(o));
        p(0x7c, 2, target.0);
        p(0x7e, 1, i64::from(self.build_stance(b)));
        p(0x7f, 1, i64::from(bd.founder));
        p(0x80, 1, i64::from(bd.gather_max.unwrap_or(0)));
        p(0x81, 1, target.1);
        p(0x82, 1, bd.queue.items.len() as i64);
        p(0x83, 1, self.build_max_age(b));
        p(0x84, 1, 0);
        p(0x85, 1, 0);
        v
    }

    /// `BuildData::max_age` (+0x83): `Build::init` writes the owner's age
    /// (`LeaderDataEncrypt +0xdc`) and `Leader::gain_tech` raises it to the
    /// owner's on every building of the player, so it is the owner's ages
    /// owned, or the age a captured building kept from its old owner
    /// ([`crate::cities::building::Building::max_age_floor`], item 4463),
    /// whichever is larger.
    pub(crate) fn build_max_age(&self, b: usize) -> i64 {
        let owner = self.buildings[b].owner as usize;
        let ages = self.tech.get(owner).map_or(0, |p| i64::from(p.ages));
        ages.max(i64::from(self.buildings[b].max_age_floor))
    }

    /// One `QueueItem`'s 18 walked bytes ([`QUEUE_ITEM_FIELDS`]).
    fn queue_item_bytes(&self, it: &crate::cities::production::Item, first_age: i64) -> [u8; 0x12] {
        let ty: i64 = if it.disband {
            i64::from(DISBAND_TYPE)
        } else if let Some(t) = it.tech {
            i64::from(BASE_TECHTYPES) + t as i64 - first_age
        } else {
            self.tables
                .unit_types
                .get(it.ty)
                .map_or(-1, |t| i64::from(t.type_index))
        };
        let mut v = [0u8; 0x12];
        let mut p = |at, w, x: i64| put(&mut v, 0, at, w, x);
        p(0x0, 4, i64::from(it.job_counter));
        p(0x4, 2, ty);
        for k in 0..3 {
            p(
                0x6 + 2 * k,
                2,
                i64::from(it.good.get(k).copied().unwrap_or(0)),
            );
            p(
                0xc + 2 * k,
                2,
                i64::from(it.cost.get(k).copied().unwrap_or(0)),
            );
        }
        v
    }

    /// **The builds line** (`docs/CHECKSUM.md` §14): per leader in slot
    /// order, per live building in `o` order, `BuildData::walk_data`'s
    /// ranges. `gpiece(b)` is building `b`'s `WallData::gpiece`, the piece
    /// `GraphicPieces::get_build_gpiece@0090bce0` chose — art this crate
    /// does not load, so the data layer supplies it.
    pub fn checksum_builds(&self, gpiece: &dyn Fn(usize) -> i32) -> Line {
        let mut ranges = Vec::new();
        self.walk_builds(&mut ranges, gpiece);
        Line {
            name: "builds",
            ranges,
        }
    }

    pub fn checksum_builds_adler(&self, gpiece: &dyn Fn(usize) -> i32) -> u32 {
        let mut h = Adler::new();
        self.walk_builds(&mut h, gpiece);
        h.finish()
    }

    fn walk_builds(&self, sink: &mut impl ChecksumSink, gpiece: &dyn Fn(usize) -> i32) {
        let mut buckets: Vec<Vec<(i16, usize)>> = Vec::new();
        for (b, bd) in self.buildings.iter().enumerate() {
            if !bd.alive {
                continue;
            }
            let w = bd.owner as usize;
            if buckets.len() <= w {
                buckets.resize_with(w + 1, Vec::new);
            }
            buckets[w].push((bd.index, b));
        }
        if buckets.is_empty() {
            return;
        }
        let pre = self.builds_precomp();
        let mut launch_buf = Vec::new();
        for mine in &mut buckets {
            if mine.is_empty() {
                continue;
            }
            mine.sort_unstable();
            for &(_, b) in mine.iter() {
                self.checksum_build_record(sink, b, gpiece(b), &pre, &mut launch_buf);
            }
        }
    }

    /// `ObjectData::launching` (`+0x44`): the pointer, then `SimpleArray<int>::
    /// walk_data@00473120` — the length; with elements the size, `increment`
    /// −1 and the flags (`& 0xbf`, 0), then the elements, each the unit's `o`,
    /// in one range (item 4465, [`crate::cities::building::Launching`]). A
    /// hangar's or a Carrier's.
    pub(super) fn walk_launching(
        &self,
        sink: &mut impl ChecksumSink,
        record: i16,
        launching: &crate::cities::building::Launching,
        buf: &mut Vec<u8>,
    ) {
        sink.byte(record, "launching", u8::from(launching.allocated()));
        if !launching.allocated() {
            return;
        }
        let n = launching.len();
        sink.i32_le(record, "launching.length", n as i32);
        if n > 0 {
            sink.range(record, "launching.size", &launching.size().to_le_bytes());
            sink.i16_le(record, "launching.increment", -1);
            sink.byte(record, "launching.flags", 0);
            buf.clear();
            for &u in launching.iter() {
                buf.extend_from_slice(&i32::from(self.units[u].index).to_le_bytes());
            }
            sink.range(record, "launching[k]", buf);
        }
    }

    /// One building's ranges, in `BuildData::walk_data@0062f270`'s order.
    fn checksum_build_record(
        &self,
        sink: &mut impl ChecksumSink,
        b: usize,
        gpiece: i32,
        pre: &BuildsPrecomp,
        launch_buf: &mut Vec<u8>,
    ) {
        let bd = &self.buildings[b];
        let record = bd.index;
        sink.byte(record, "founder", bd.founder);
        sink.byte(record, "max_age", self.build_max_age(b) as u8);
        // `SubObject::walk_data@006621d0`.
        sink.byte(record, "flags", self.build_flags_byte(b));
        sink.byte(record, "must_walk", 1);
        let mut sub = [0u8; 15];
        sub[0] = bd.owner;
        sub[1..3].copy_from_slice(&bd.index.to_le_bytes());
        sub[3..7].copy_from_slice(&(bd.z ^ COORD_MASK).to_le_bytes());
        sub[7..11].copy_from_slice(&(bd.pos.x ^ COORD_MASK).to_le_bytes());
        sub[11..15].copy_from_slice(&(bd.pos.y ^ COORD_MASK).to_le_bytes());
        sink.range(record, "who..y_internal", &sub);
        let ty = bd.ty.map_or(0, |t| BASE_BUILDTYPES + t as i32);
        sink.i32_le(record, "type", ty);
        // `Object::walk_data@00647830`.
        sink.byte(record, "must_walk", 1);
        let obj = self.object_bytes(b);
        sink.range(record, "myhits..launch_frames", &obj);
        self.walk_launching(sink, record, &bd.launching, launch_buf);
        // `WallData::walk_data@00642510`.
        sink.byte(record, "must_walk", 1);
        let wall = self.wall_bytes(b, gpiece);
        sink.range(record, "job_counter..demolition", &wall);
        // `BuildData::walk_data@0062f270`'s own.
        sink.byte(record, "must_walk", 1);
        let build = self.build_bytes_with(b, pre);
        sink.range(record, "gather_down..infiltrate2", &build);
        // `BuildQueue::walk_data@006305f0`: `queue_size`, then 18 bytes of
        // each of its slots. `BuildQueue::init@006307d0` zeroes the array
        // and writes slot 0's `type` −1; `set_queue` writes a slot.
        let size = bd.queue.capacity;
        sink.i32_le(record, "queue_size", size as i32);
        for k in 0..size {
            let n = bd.queue.items.len();
            let raw = bd
                .queue
                .items
                .get(k)
                .or_else(|| k.checked_sub(n).and_then(|j| bd.queue.vacated.get(j)));
            let bytes = match raw {
                Some(it) => self.queue_item_bytes(it, pre.first_age),
                None => {
                    let mut v = [0u8; 0x12];
                    if k == 0 {
                        v[4..6].copy_from_slice(&(-1i16).to_le_bytes());
                    }
                    v
                }
            };
            sink.range(record, "queue[k]", &bytes);
        }
        // `MiningList::mtn`, `cliff` (+0xb4, +0xb5): −1 until a mine's list
        // is filled from a range or a cliff ([`Sim::note_mine_source`]).
        sink.range(record, "mtn..cliff", &[bd.mtn as u8, bd.cliff as u8]);
        // `Array<TCoordData>::walk_data@00471c30`.
        let n = bd.gather_from.len() as i32;
        sink.i32_le(record, "gather_from.length", n);
        if n > 0 {
            sink.i32_le(record, "gather_from.size", bd.gather_from_capacity);
            sink.i16_le(record, "gather_from.increment", -1);
            sink.byte(record, "gather_from.flags", 0);
            for t in &bd.gather_from {
                let mut v = [0u8; 8];
                v[..4].copy_from_slice(&t.x.to_le_bytes());
                v[4..8].copy_from_slice(&t.y.to_le_bytes());
                sink.range(record, "gather_from[k]", &v);
            }
        }
        // `PtrLinkListAbstract<GatherPoint>::walk_data@004708a0`: the walk
        // starts at `head_node->prev` and steps by `prev` (`LLNode +4`), so
        // the points go out last to first (item 4405: the person's five Farm
        // points on `3/2000`, frame 76 of the 2017 sample).
        sink.i32_le(record, "gather.length", bd.gather.len() as i32);
        for g in bd.gather.iter().rev() {
            sink.i32_le(record, "gather[k].type", 0);
            sink.byte(record, "gather[k].metric", 0);
            let mut v = [0u8; 9];
            v[0..4].copy_from_slice(&g.pos.x.to_le_bytes());
            v[4..8].copy_from_slice(&g.pos.y.to_le_bytes());
            v[8] = g.action;
            sink.range(record, "gather[k]", &v);
        }
        let orig = bd
            .orig_ty
            .or(bd.ty)
            .map_or(0, |t| BASE_BUILDTYPES + t as i32);
        sink.i32_le(record, "orig_type", orig);
    }
}
