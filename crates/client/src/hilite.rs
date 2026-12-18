//! **The selection's hilite index** (item 5369, `docs/CLIENT_INPUT.md`
//! §71, `docs/PLAY.md` P21): `SYSTEM_HILITE_UP` (entry 83, alt Up) and
//! `_DOWN` (84, alt Down), two arms of `Console::exec_keymap@007c2ce0`
//! that step `SelectGroup::hilited` (`+0x9e8`) of the console's own
//! selection, and the ring `UnitOut::draw_underlays@00614100` draws round
//! the member it names.
//!
//! The arms, read: up adds one and, at or past the selection's length
//! (`+0xc`), writes −1; down takes one and, below −1, writes the length
//! less one. So the index walks −1, 0, …, n − 1 and round again, −1 naming
//! no member. `SelectGroup::clear@00717270` writes −1; a member added
//! without a clear keeps the index. The underlay draws a second ring round
//! the member at `hilited` when `−1 < hilited < length`: the type's ring
//! radius (`unit_block_radius × +0x234`) plus `0x60`, or plus `0x30` while
//! `graphic_tick & 4`, in the owner's colour.

use sim::observe::ObjId;

/// The ring's growth while `graphic_tick & 4` is clear.
pub const GROW_WIDE: i32 = 0x60;
/// The ring's growth while `graphic_tick & 4` is set.
pub const GROW_NARROW: i32 = 0x30;

/// The index, and the selection it was stepped on: ours has no one
/// clear to hook (the selection is written at many sites), so a selection
/// that does not begin with the one stepped on is a cleared one, and the
/// index reads −1 on it. A member appended keeps it, as the original's
/// add without a clear does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hilite {
    pub index: i32,
    pub on: Vec<ObjId>,
    /// The `graphic_tick` the ring pulses on, the window's.
    pub tick: i32,
}

impl Default for Hilite {
    fn default() -> Self {
        Hilite {
            index: -1,
            on: Vec::new(),
            tick: 0,
        }
    }
}

impl Hilite {
    /// The index as the original holds it on `selection`: −1 once the
    /// selection is not the one stepped on (or one appended to).
    pub fn index_on(&self, selection: &[ObjId]) -> i32 {
        if selection.starts_with(&self.on) {
            self.index
        } else {
            -1
        }
    }

    /// One press: `up` is entry 83's arm, else 84's.
    pub fn step(&mut self, selection: &[ObjId], up: bool) {
        let n = selection.len() as i32;
        let mut h = self.index_on(selection);
        if up {
            h += 1;
            if n <= h {
                h = -1;
            }
        } else {
            h -= 1;
            if h < -1 {
                h = n - 1;
            }
        }
        self.index = h;
        self.on = selection.to_vec();
    }

    /// The member the ring is drawn round, `−1 < hilited < length`.
    pub fn member(&self, selection: &[ObjId]) -> Option<ObjId> {
        let h = self.index_on(selection);
        (h >= 0)
            .then(|| selection.get(h as usize).copied())
            .flatten()
    }

    /// The ring's radius for a type's ring radius `r`, by the tick.
    pub fn radius(&self, r: i32) -> i32 {
        r + if self.tick & 4 == 0 {
            GROW_WIDE
        } else {
            GROW_NARROW
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ids(n: i16) -> Vec<ObjId> {
        (0..n).map(|o| ObjId { who: 0, o }).collect()
    }

    /// The arms' walk: up −1, 0, 1, 2, −1; down −1, 2, 1, 0, −1; a new
    /// selection reads −1; an appended member keeps the index.
    #[test]
    fn the_hilite_keys_walk_as_exec_keymap_s_arms() {
        let sel = ids(3);
        let mut h = Hilite::default();
        let ups: Vec<i32> = (0..5)
            .map(|_| {
                h.step(&sel, true);
                h.index
            })
            .collect();
        assert_eq!(ups, [0, 1, 2, -1, 0]);
        let mut h = Hilite::default();
        let downs: Vec<i32> = (0..5)
            .map(|_| {
                h.step(&sel, false);
                h.index
            })
            .collect();
        assert_eq!(downs, [2, 1, 0, -1, 2]);
        assert_eq!(h.member(&sel), Some(sel[2]));
        let mut more = sel.clone();
        more.push(ObjId { who: 0, o: 9 });
        assert_eq!(h.member(&more), Some(sel[2]));
        assert_eq!(h.member(&ids(2)), None);
        assert_eq!(h.index_on(&sel[1..]), -1);
        let mut empty = Hilite::default();
        empty.step(&[], true);
        assert_eq!(empty.index, -1);
        empty.step(&[], false);
        assert_eq!(empty.index, -1);
        assert_eq!(h.radius(100), 0xc4);
        h.tick = 4;
        assert_eq!(h.radius(100), 0x94);
    }
}
