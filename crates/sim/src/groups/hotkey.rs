//! **A player's hot-key groups, as a hot key writes them** —
//! `CommandPackage::process_hotkey@009474d0` (item 4270,
//! `docs/CLIENT_INPUT.md` §22).
//!
//! `HotKeyGroups` is its own array of `0xa2` (162) groups, nine players of
//! eighteen (`HotKeyGroups::clear@00715230`), apart from the pool and
//! dumped apart from it, under `HOTKEYGROUPS` (`GameLog::dump_hotkey_groups
//! @0092f920`). A `hotkey` command names one by its index, `who × 0x12`
//! plus the key (`Console::on_key_down@007cc210`).
//!
//! - **`clear` 0, with a group**: `HotKeyGroups::copy_group@00715120`
//!   copies the package's group — the pool slot `process_group@0094a0c0`'s
//!   `Groups::push_group(…, 1)` handed back — into the slot: `who`, `num`,
//!   `ox`/`oy`, `o_dist`, `o_angle`, `buildings`, `speed` and the six
//!   per-member arrays, with `stamp` the frame; then `valid` (`+0x9d8`) is
//!   0. Nothing else of the slot is written.
//! - **`clear` 1**: `num` 0 and `valid` 0, and with `valid` the camera's
//!   point and zoom. The floats are carried as their bits.
//!
//! A building's object rally also adds its trainee to the target's hot
//! keys (`HotKeyGroups::copy`, item 4646), and a closing unit leaves every
//! one of its owner's slots (`HotKeyGroups::kill`, item 4835).
//! Each leader's F1 slot holds its capital from the first frame
//! ([`Sim::store_capitals`], item 5509).
//! SEAM: a slot's other writer (`find_group`) is not carried, nor
//! `Game::solo_init@005883e0`'s, which in a solo game also puts a person at
//! leader `w` in slot F(w + 1): F1 again for leader 0. A slot nothing wrote
//! reads `None`.

use crate::groups::group::{Group, GroupState};
use crate::{Player, Pos, Sim};

/// One hot-key group as a hot key last wrote it: `copy_group`'s fields,
/// and the camera fields `process_hotkey` writes itself.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HotKeySlot {
    pub who: u8,
    pub num: i32,
    pub ox: i32,
    pub oy: i32,
    pub o_dist: i32,
    pub o_angle: i32,
    pub buildings: bool,
    pub role: u32,
    pub new_speed: i32,
    pub speed: i32,
    pub stamp: i64,
    /// `+0x8cc`: the members' object numbers.
    pub list: Vec<i16>,
    pub off: Vec<(i32, i32)>,
    pub curr: Vec<(i32, i32)>,
    pub angles: Vec<i8>,
    /// `+0x9d8`.
    pub valid: i32,
    /// `+0x9d0`, `+0x9d4`: −1.0's bits until a screen group writes them.
    pub loc: (u32, u32),
    /// `+0x9dc`.
    pub zoom: i32,
}

/// A hot key's fields (`HotKeyCommand`): the slot, `clear`, `valid`, the
/// camera's point as bits, and its zoom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HotKey {
    pub group: i32,
    pub clear: i32,
    pub valid: i32,
    pub loc: (u32, u32),
    pub zoom: i32,
}

/// The array's length, `HotKeyGroups::clear`'s `0xa2`.
pub const HOTKEY_GROUPS: i32 = 0xa2;

impl Sim {
    /// A trainee inherits each of its live rally target's unit hot keys.
    /// A hot key keeps its own offsets and membership independently of the
    /// command group in the pool. Adding a unit leaves its pool link alone.
    pub(crate) fn copy_rally_hotkeys(&mut self, target: i32, player: i32, trainee: usize) {
        let who = self.units[trainee].owner;
        let Ok(o) = i16::try_from(target) else { return };
        if player != i32::from(who) || self.unit_by_o(who, o).is_none() {
            return;
        }
        let mut squad = Group::stack(who);
        self.group_add(&mut squad, trainee);
        let first = u16::from(who) * 18;
        for key in first..first + 18 {
            let Some(slot) = self.orders.hotkeys.get(&key) else {
                continue;
            };
            if slot.who != who || slot.buildings || slot.num == 0 || !slot.list.contains(&o) {
                continue;
            }
            // HotKeyGroup::get_num counts live members without moving stored slots.
            // Group::add checks the stored list for duplicates and its 128-slot limit.
            let added: Vec<_> = squad
                .list
                .iter()
                .copied()
                .take(128usize.saturating_sub(slot.list.len()))
                .take_while(|&unit| !slot.list.contains(&self.units[unit].index))
                .collect();
            if added.is_empty() {
                continue;
            }
            let mut group = Group::stack(who);
            group
                .list
                .extend(slot.list.iter().filter_map(|&id| self.unit_by_o(who, id)));
            group.list.extend_from_slice(&added);
            let speed = self.group_compute_speed(&group);
            let role = self.group_find_role(&added);
            let slot = self.orders.hotkeys.get_mut(&key).unwrap();
            slot.list.extend(added.iter().map(|&u| self.units[u].index));
            slot.num = slot.list.len() as i32;
            slot.off.resize(slot.list.len(), (0, 0));
            slot.curr.resize(slot.list.len(), (0, 0));
            slot.angles.resize(slot.list.len(), 0);
            slot.role |= role;
            slot.speed = speed;
            slot.new_speed = speed;
            slot.stamp = self.frame;
        }
    }

    /// **`Game::run@00584590`:485-516, before the first frame of a start
    /// that is not a load**: each leader's capital
    /// (`LeaderData::find_capital`) goes into slot `who × 18 + 10`, F1's,
    /// as a group of one building, by `HotKeyGroups::copy_group`. Run1562's
    /// dump holds slots 10 and 28 so.
    pub fn store_capitals(&mut self) {
        for who in 0..self.tech.len().min(8) as Player {
            let capital = self
                .cities_of(who)
                .into_iter()
                .find(|&c| self.cities.cities[c].capital);
            let Some(b) = capital.map(|c| self.cities.cities[c].building) else {
                continue;
            };
            let list = vec![self.buildings[b].index];
            let slot = self
                .orders
                .hotkeys
                .entry(u16::from(who) * 18 + 10)
                .or_default();
            // `Group::clear(-1)`'s origin is 0; a pool slot's default is not.
            let group = GroupState {
                o: Pos::new(0, 0),
                ..Default::default()
            };
            copy_group(slot, who, &group, list, true, self.frame);
            slot.valid = 0;
        }
    }

    /// `process_hotkey` for `who`'s package: with `clear` 0, the package's
    /// pool slot (the one `who` pushed last, `Groups::last_group`) is copied
    /// into slot `k.group`; with `clear` 1, the slot is emptied and, with
    /// `valid`, given the camera. Returns whether a slot was written.
    pub fn process_hotkey(&mut self, who: Player, k: HotKey) -> bool {
        if !(0..HOTKEY_GROUPS).contains(&k.group) {
            return false;
        }
        let g = k.group as u16;
        if k.clear != 0 {
            let s = self.orders.hotkeys.entry(g).or_default();
            s.num = 0;
            s.valid = 0;
            if k.valid != 0 {
                s.valid = 1;
                s.loc = k.loc;
                s.zoom = k.zoom;
            }
            return true;
        }
        let pool = self.orders.last_group[who as usize];
        let (state, list, buildings) = match self.pool_building_group(who, pool) {
            Some((st, o)) => (st.clone(), o, true),
            None => match self.pool_state(who, pool) {
                Some(st) => (st.clone(), self.pool_list(who, pool), false),
                None => return false,
            },
        };
        let frame = self.frame;
        let s = self.orders.hotkeys.entry(g).or_default();
        copy_group(s, who, &state, list, buildings, frame);
        s.valid = 0;
        true
    }

    /// **`HotKeyGroups::kill(o, who)@00714e30`**, from `Unit::close@
    /// 0060ee50:288` for an owner below 8 (item 4835, `docs/CLIENT_INPUT.md`
    /// §22.5): each of `who`'s eighteen slots whose `who` is the owner and
    /// whose list holds the dying unit's number has it taken out by the
    /// slot's own `Group::kill(o, who, 0, 1)` (vslot `+0x10`,
    /// [`Self::hotkey_slot_kill`]). The first such slot that is left with
    /// members names the **successor**: its first entry for a group of
    /// buildings, else `GroupData::find_leader`'s object number. The
    /// successor is what `Build::replace_gather` renames a gather point
    /// to; `None` is the original's −1.
    pub(crate) fn hotkeys_kill(&mut self, dying: usize) -> Option<i16> {
        let who = self.units[dying].owner;
        let o = self.units[dying].index;
        let mut successor: Option<i16> = None;
        let first = u16::from(who) * 18;
        for k in first..first + 18 {
            let holds = self.orders.hotkeys.get(&k).is_some_and(|s| {
                s.who == who && s.list.iter().take(s.num.max(0) as usize).any(|&m| m == o)
            });
            if !holds {
                continue;
            }
            self.hotkey_slot_kill(k, dying, true);
            if successor.is_none() {
                successor = self.hotkey_slot_leader(k);
            }
        }
        successor
    }

    /// The successor `HotKeyGroups::kill` reads off a slot: −1 for an
    /// empty one, `list[0]` for a group of buildings, else
    /// `GroupData::find_leader`'s object number.
    fn hotkey_slot_leader(&self, k: u16) -> Option<i16> {
        let s = self.orders.hotkeys.get(&k)?;
        if s.num < 1 {
            return None;
        }
        if s.buildings {
            return s.list.first().copied();
        }
        let g = self.hotkey_slot_group(s);
        self.group_find_leader(&g).map(|u| self.units[u].index)
    }

    /// A slot's members as a [`Group`] of unit indices, in list order: the
    /// objects `find_leader` asks by number. A number with no live unit
    /// behind it answers vslot `8` with 0 and drops out.
    fn hotkey_slot_group(&self, s: &HotKeySlot) -> Group {
        let mut g = Group::stack(s.who);
        g.list.extend(
            s.list
                .iter()
                .take(s.num.max(0) as usize)
                .filter_map(|&id| self.unit_by_o(s.who, id)),
        );
        g
    }

    /// **`Group::kill(o, who, captain_known == false, 1)@00714110` on a
    /// hot-key slot**: a figure that is not a captain hands the call to its
    /// captain (`o_up`), and a captain's `o_down` goes first, unconditionally
    /// under `param_4 = 1`. Then the number leaves the list: the four
    /// offset arrays and `angles` shift down with it, `num` drops, and the
    /// slot is `Group::clear(-1)` when it empties or stamped with the frame
    /// when it does not; a slot of units left with a leader takes that
    /// leader's `UnitData::speed` as `speed` and `new_speed`, else 0. A unit
    /// whose `+0x80` is the slot's `id` — `HotKeyGroups::clear` gives slot
    /// `k` the id `k`, against the unit's `who·64 + s` — is cleared.
    /// `disband` (`+0x28`) is zeroed in the original and not carried here.
    fn hotkey_slot_kill(&mut self, k: u16, u: usize, redirect: bool) {
        if redirect
            && !self.units[u].captain
            && let Some(up) = self.units[u].o_up
        {
            self.hotkey_slot_kill(k, up, true);
            return;
        }
        if let Some(d) = self.units[u].o_down {
            self.hotkey_slot_kill(k, d, false);
        }
        let who = self.units[u].owner;
        let o = self.units[u].index;
        let Some(s) = self.orders.hotkeys.get(&k) else {
            return;
        };
        if s.who != who {
            return;
        }
        let num = s.num.max(0) as usize;
        let Some(i) = s.list.iter().take(num).position(|&m| m == o) else {
            return;
        };
        if self.units[u]
            .group_ptr
            .is_some_and(|p| u16::from(who) * 64 + u16::from(p) == k)
        {
            self.units[u].group_ptr = None;
        }
        let frame = self.frame;
        let s = self.orders.hotkeys.get_mut(&k).unwrap();
        s.list.truncate(num);
        s.list.remove(i);
        for v in [&mut s.off, &mut s.curr] {
            if i < v.len() {
                v.remove(i);
            }
        }
        if i < s.angles.len() {
            s.angles.remove(i);
        }
        s.num -= 1;
        if s.num == 0 {
            // `Group::clear(-1)`: the id stands; the arrays are not touched.
            s.who = 0;
            s.ox = 0;
            s.oy = 0;
            s.o_dist = 0;
            s.o_angle = 0;
            s.buildings = false;
            s.role = 0;
            s.new_speed = 0;
            s.speed = 0;
            s.stamp = frame;
            return;
        }
        s.stamp = frame;
        let speed = if s.buildings {
            0
        } else {
            let s = &self.orders.hotkeys[&k];
            let g = self.hotkey_slot_group(s);
            self.group_find_leader(&g).map_or(0, |l| self.unit_speed(l))
        };
        let s = self.orders.hotkeys.get_mut(&k).unwrap();
        s.speed = speed;
        s.new_speed = speed;
    }

    /// Hot-key group `g` as a hot key last wrote it; `None` for a slot no
    /// hot key wrote (the SEAM above) and no capital filled.
    pub fn hotkey_slot(&self, g: u16) -> Option<&HotKeySlot> {
        self.orders.hotkeys.get(&g)
    }
}

/// `HotKeyGroups::copy_group@00715120`: the source's `who`, `num`, origin,
/// distance, angle, `buildings`, `speed` and arrays; `stamp` the frame.
fn copy_group(
    s: &mut HotKeySlot,
    who: Player,
    g: &GroupState,
    list: Vec<i16>,
    buildings: bool,
    frame: i64,
) {
    let n = list.len();
    s.who = who;
    s.num = n as i32;
    s.ox = g.o.x;
    s.oy = g.o.y;
    s.o_dist = g.o_dist;
    s.o_angle = g.o_angle.0;
    s.buildings = buildings;
    s.speed = g.speed;
    s.stamp = frame;
    s.off = (0..n)
        .map(|k| g.off.get(k).copied().unwrap_or((0, 0)))
        .collect();
    s.curr = (0..n)
        .map(|k| g.curr.get(k).map_or((0, 0), |p| (p.x, p.y)))
        .collect();
    s.angles = (0..n)
        .map(|k| g.angles.get(k).copied().unwrap_or(0))
        .collect();
    s.list = list;
}
