//! **The groups line** (`CheckSums::check_groups@00937530`,
//! `docs/CHECKSUM.md` §7 and §19): every slot of the groups array, 512 —
//! 64 a player, the slot `who·64 + s` — through `Group::walk_data@00708400`:
//! the record's `[+0x4, +0x4c)`, `id`..`march` ([`GROUP_RECORD_FIELDS`]), and for a
//! slot whose `num` is not 0, `num` entries each of `list`, `off_x`,
//! `off_y`, `curr_x`, `curr_y` and `angles`, one range an array. Then the
//! eight words of `GroupsData::last_group` (`const_last_group` points at
//! `+0x1c`), each folded as a 4-byte stack copy.
//!
//! This crate keeps a pool slot's record on the army that holds it or on a
//! [`crate::groups::group::Pushed`] entry (`docs/GROUPS.md` §3, §19, §29);
//! a slot neither holds is `Groups::clear@00713f20`'s image. A `GroupData`
//! `Coord` is stored **plain**.

use super::{Adler, ChecksumSink, Line};
use crate::Player;
use crate::Sim;
use crate::groups::group::GroupState;

/// **`GroupData`'s walked 72 bytes** (`+0x4..+0x4c`, `id`..`march`):
/// `(name, offset, width)`, 21 fields (`types.txt`, `GroupData`, size 0x9cc).
pub const GROUP_RECORD_FIELDS: &[(&str, usize, usize)] = &[
    ("id", 0x4, 4),
    ("army", 0x8, 4),
    ("num", 0xc, 4),
    ("form", 0x10, 4),
    ("stamp", 0x14, 4),
    ("ox", 0x18, 4),
    ("oy", 0x1c, 4),
    ("o_dist", 0x20, 4),
    ("o_angle", 0x24, 4),
    ("disband", 0x28, 4),
    ("order_num", 0x2c, 4),
    ("priority", 0x30, 4),
    ("role", 0x34, 4),
    ("think_frame", 0x38, 4),
    ("new_speed", 0x3c, 4),
    ("speed", 0x40, 4),
    ("form_num", 0x44, 4),
    ("facing", 0x48, 1),
    ("buildings", 0x49, 1),
    ("who", 0x4a, 1),
    ("march", 0x4b, 1),
];

/// The groups array's length, `Groups::clear`'s `0x200`: 64 slots for
/// each of the eight leaders.
const GROUP_SLOTS: usize = 512;

/// A player's slots in the array (`get_open_slot` walks `who·64 + 0..45`).
const SLOTS_PER_PLAYER: usize = 64;

/// Every pool slot's holders ([`Sim::slot_holders`]), by `[who][s]`: the
/// army [`Sim::pool_army`] names and the first pushed entry on the slot.
struct SlotHolders {
    army: [[Option<usize>; SLOTS_PER_PLAYER]; 8],
    pushed: [[Option<usize>; SLOTS_PER_PLAYER]; 8],
}

impl SlotHolders {
    fn at(&self, who: Player, s: u8) -> (Option<usize>, Option<usize>) {
        let (w, s) = (who as usize, s as usize);
        if w >= 8 || s >= SLOTS_PER_PLAYER {
            return (None, None);
        }
        (self.army[w][s], self.pushed[w][s])
    }
}

/// One slot as the walk reads it: the 21 fields' values in
/// [`GROUP_RECORD_FIELDS`] order, then per member `(list, off_x, off_y, curr_x,
/// curr_y, angles)`.
pub(crate) type SlotImage = ([i64; 21], Vec<(i16, i32, i32, i32, i32, i8)>);

impl Sim {
    /// **The groups line** (`docs/CHECKSUM.md` §19).
    pub fn checksum_groups(&self) -> Line {
        let mut ranges = Vec::new();
        self.walk_groups(&mut ranges);
        Line {
            name: "groups",
            ranges,
        }
    }

    pub fn checksum_groups_adler(&self) -> u32 {
        let mut h = Adler::new();
        self.walk_groups(&mut h);
        h.finish()
    }

    fn walk_groups(&self, sink: &mut impl ChecksumSink) {
        let mut scratch = Vec::new();
        let holders = self.slot_holders();
        for id in 0..GROUP_SLOTS {
            let (f, members) = self.group_slot_image_with(id, &holders);
            let record = id as i16;
            let mut b = [0u8; 0x48];
            let mut off = 0;
            for (&(_, _, w), &v) in GROUP_RECORD_FIELDS.iter().zip(&f) {
                b[off..off + w].copy_from_slice(&(v as i32).to_le_bytes()[..w]);
                off += w;
            }
            sink.range(record, "id..march", &b);
            if members.is_empty() {
                continue;
            }
            scratch.clear();
            for m in &members {
                scratch.extend_from_slice(&m.0.to_le_bytes());
            }
            sink.range(record, "list", &scratch);
            scratch.clear();
            for m in &members {
                scratch.extend_from_slice(&m.1.to_le_bytes());
            }
            sink.range(record, "off_x", &scratch);
            scratch.clear();
            for m in &members {
                scratch.extend_from_slice(&m.2.to_le_bytes());
            }
            sink.range(record, "off_y", &scratch);
            scratch.clear();
            for m in &members {
                scratch.extend_from_slice(&m.3.to_le_bytes());
            }
            sink.range(record, "curr_x", &scratch);
            scratch.clear();
            for m in &members {
                scratch.extend_from_slice(&m.4.to_le_bytes());
            }
            sink.range(record, "curr_y", &scratch);
            scratch.clear();
            for m in &members {
                scratch.push(m.5 as u8);
            }
            sink.range(record, "angles", &scratch);
        }
        for who in 0..8 {
            sink.i32_le(-1, "last_group", self.group_last_group(who));
        }
    }

    /// `GroupsData::last_group[who]` as the original holds it, the array
    /// index `who·64 + s` — `Groups::Groups`' and `Groups::clear`'s `who·64`,
    /// then each `push_group`'s slot (§19).
    pub fn group_last_group(&self, who: Player) -> i32 {
        i32::from(who) * SLOTS_PER_PLAYER as i32 + i32::from(self.orders.last_group[who as usize])
    }

    /// Slot `id`'s fields and members, from the record this crate holds on
    /// it (`docs/CHECKSUM.md` §19 has the rule for each field).
    #[cfg(test)]
    pub(crate) fn group_slot_image(&self, id: usize) -> SlotImage {
        self.group_slot_image_with(id, &self.slot_holders())
    }

    /// [`Sim::group_slot_image`] with every slot's holders found once
    /// ([`Sim::slot_holders`]).
    fn group_slot_image_with(&self, id: usize, holders: &SlotHolders) -> SlotImage {
        let who = (id / SLOTS_PER_PLAYER) as Player;
        let s = (id % SLOTS_PER_PLAYER) as u8;
        let (army, pushed) = holders.at(who, s);
        #[cfg(test)]
        assert_eq!(
            (army, pushed),
            (self.pool_army(who, s), self.pool_pushed(who, s)),
            "slot_holders: who {who} slot {s} against the scans"
        );
        let Some((st, units, builds)) = self.group_slot_record_of(who, army, pushed) else {
            // `Groups::clear@00713f20`: `Group::clear(id)` — `army`
            // and `form` −1, every other field 0 — and then `stamp`
            // and `priority` zeroed again.
            let mut f = [0i64; 21];
            f[0] = id as i64;
            f[1] = -1;
            f[3] = -1;
            return (f, Vec::new());
        };
        self.group_slot_fields(id, st, units, builds, army, pushed)
    }

    /// **Every pool slot's holders, found once**: per `(who, s)`, what
    /// [`Sim::pool_army`] and [`Sim::pool_pushed`] answer. The groups line
    /// asks both for each of its 512 slots, twice, and each asked walks
    /// the player's armies (collecting them) and every pushed entry: a
    /// fortieth of a replay. One pass over the armies and one over the
    /// pushed entries answer every slot, by `pool_army`'s own rule.
    fn slot_holders(&self) -> SlotHolders {
        let mut out = SlotHolders {
            army: [[None; SLOTS_PER_PLAYER]; 8],
            pushed: [[None; SLOTS_PER_PLAYER]; 8],
        };
        // The newest stamp a pushed entry holds on each slot, for
        // `pool_army`'s `newer` test.
        let mut newest: [[Option<i64>; SLOTS_PER_PLAYER]; 8] = [[None; SLOTS_PER_PLAYER]; 8];
        for (k, p) in self.orders.pushed.iter().enumerate() {
            let (w, Some(s)) = (p.who as usize, p.state.pool) else {
                continue;
            };
            if w >= 8 {
                continue;
            }
            let s = s as usize;
            if s >= SLOTS_PER_PLAYER {
                continue;
            }
            out.pushed[w][s].get_or_insert(k);
            let n = &mut newest[w][s];
            *n = Some(n.map_or(p.state.stamp, |v| v.max(p.state.stamp)));
        }
        for (w, armies) in self.ai.armies.iter().enumerate().take(8) {
            let list = &armies.list;
            // Per slot: the first valid army on it, the first linked one,
            // and the first that took another's record (`names`).
            let mut first = [None::<usize>; SLOTS_PER_PLAYER];
            let mut linked = [None::<usize>; SLOTS_PER_PLAYER];
            let mut named = [None::<usize>; SLOTS_PER_PLAYER];
            for (i, a) in list.iter().enumerate() {
                let Some(s) = a.group.pool.filter(|_| a.valid) else {
                    continue;
                };
                let s = s as usize;
                if s >= SLOTS_PER_PLAYER {
                    continue;
                }
                first[s].get_or_insert(i);
                if !a.group.unlinked {
                    linked[s].get_or_insert(i);
                }
                if a.group.names.is_some() {
                    named[s].get_or_insert(i);
                }
            }
            for s in 0..SLOTS_PER_PLAYER {
                let Some(f) = first[s] else { continue };
                out.army[w][s] = if let Some(l) = linked[s] {
                    Some(l)
                } else {
                    let f = named[s].unwrap_or(f);
                    let newer = newest[w][s].is_some_and(|n| n >= list[f].group.stamp);
                    (!newer).then_some(f)
                };
            }
        }
        out
    }

    /// The first [`crate::groups::group::Pushed`] entry on `who`'s pool
    /// slot `s`, in the stack's order: the scan [`Sim::group_slot_record`]
    /// and [`Sim::pool_record_army`] make.
    fn pool_pushed(&self, who: Player, s: u8) -> Option<usize> {
        self.orders
            .pushed
            .iter()
            .position(|p| p.who == who && p.state.pool == Some(s))
    }

    /// **The record on `who`'s pool slot `s`**: the one seat of the slot's
    /// army and pushed entries that the groups table holds there, with its
    /// units and its buildings, or `None` for a cleared slot. It is what
    /// the dump prints for the slot, and what every reader of the slot's
    /// record bytes reads — `Groups::get_open_slot@006fa460`'s `+0x49`
    /// among them ([`Sim::pool_is_building_group`], item 5321,
    /// `docs/RECGAME.md` §172).
    pub(crate) fn group_slot_record(
        &self,
        who: Player,
        s: u8,
    ) -> Option<(&GroupState, &[usize], &[usize])> {
        self.group_slot_record_of(who, self.pool_army(who, s), self.pool_pushed(who, s))
    }

    /// [`Sim::group_slot_record`] from the slot's holders: the army
    /// [`Sim::pool_army`] names and the entry [`Sim::pool_pushed`] does.
    fn group_slot_record_of(
        &self,
        who: Player,
        army: Option<usize>,
        pushed: Option<usize>,
    ) -> Option<(&GroupState, &[usize], &[usize])> {
        let w = who as usize;
        let army = army.map(|a| &self.ai.armies[w].list[a]);
        let pushed = pushed.map(|k| &self.orders.pushed[k]);
        // A linked army can lose its last member between group and army
        // processing. The empty record then still belongs to that army
        // if the other empty copy predates it (run1844, slot 130).
        let (st, units, builds): (&GroupState, &[usize], &[usize]) = match (army, pushed) {
            (Some(a), Some(p))
                if !a.group.unlinked
                    && p.list.is_empty()
                    && p.builds.is_empty()
                    && a.group.stamp > p.state.stamp =>
            {
                (&a.group, &a.units, &[])
            }
            (Some(a), _) if !a.units.is_empty() || pushed.is_none() => (&a.group, &a.units, &[]),
            (_, Some(p)) => (&p.state, &p.list, &p.builds),
            (Some(a), None) => (&a.group, &a.units, &[]),
            (None, None) => return None,
        };
        Some((st, units, builds))
    }

    /// **`who`'s pool slot `s`'s `army` (`GroupData +0x8`)**, as the record
    /// holds it: `Army::add_group@006f8c00` writes the army's number,
    /// `Group::clear` −1, and `copy_group@006fa690` leaves it — so a push
    /// onto a slot reads the number its last occupant left (item 5339,
    /// `docs/RECGAME.md` §181). An unlinked holder's record names the army
    /// it was taken from until a claim writes the holder's (item 5157). A
    /// pushed seat no army holds reads the number its record kept
    /// (`Army::init` took the army over, item 5229).
    pub(crate) fn pool_record_army(&self, who: Player, s: u8) -> i64 {
        self.pool_record_army_of(who, self.pool_army(who, s), self.pool_pushed(who, s))
    }

    /// [`Sim::pool_record_army`] from the slot's holders.
    fn pool_record_army_of(&self, who: Player, army: Option<usize>, pushed: Option<usize>) -> i64 {
        let w = who as usize;
        let army = army.map(|a| &self.ai.armies[w].list[a]);
        let pushed = pushed.map(|k| &self.orders.pushed[k]);
        army.map_or_else(
            || pushed.and_then(|p| p.state.names).map_or(-1, i64::from),
            |a| {
                if a.group.unlinked {
                    a.group.names.map_or(-1, i64::from)
                } else {
                    i64::from(a.army)
                }
            },
        )
    }

    /// The image of slot `id` from its record ([`Sim::group_slot_record`]).
    fn group_slot_fields(
        &self,
        id: usize,
        st: &GroupState,
        units: &[usize],
        builds: &[usize],
        army: Option<usize>,
        pushed: Option<usize>,
    ) -> SlotImage {
        let who = (id / SLOTS_PER_PLAYER) as Player;
        let w = who as usize;
        let num = units.len() + builds.len();
        let army_no = self.pool_record_army_of(who, army, pushed);
        // `who` (`+0x4a`): `Group::clear` writes 0, `copy_group` and any
        // `Group::add` onto an empty record the owner — so a cleared record
        // reads 0 until a member joins it, and a prune that empties it after
        // reads the owner still (item 4988).
        let who_byte = if num == 0 && st.who_zero { 0 } else { w as i64 };
        let f = [
            id as i64,
            army_no,
            num as i64,
            i64::from(st.form),
            st.stamp,
            i64::from(st.o.x),
            i64::from(st.o.y),
            i64::from(st.o_dist),
            i64::from(st.o_angle.0),
            // `disband` (`+0x28`): every writer in the export stores 0.
            0,
            i64::from(st.order_num),
            // `priority` (`+0x30`): only the two clears write it, with 0.
            0,
            i64::from(st.role as i32),
            st.opportunity,
            i64::from(st.new_speed),
            i64::from(st.speed),
            i64::from(st.form_num),
            i64::from(st.facing),
            // `buildings` (`+0x49`): the record's byte, which a prune that
            // empties a building group leaves set (item 4419).
            i64::from(st.buildings),
            who_byte,
            i64::from(st.march),
        ];
        let names = units
            .iter()
            .map(|&u| self.units[u].index)
            .chain(builds.iter().map(|&b| self.buildings[b].index));
        let members = names
            .enumerate()
            .map(|(k, o)| {
                let (ox, oy) = st.off.get(k).copied().unwrap_or((0, 0));
                let c = st.curr.get(k).copied().unwrap_or_default();
                let a = st.angles.get(k).copied().unwrap_or(0);
                (o, ox, oy, c.x, c.y, a)
            })
            .collect();
        (f, members)
    }
}
