//! **A Carrier's launch: the deck animation** (item 5515,
//! `docs/CLIENT_INPUT.md` §110.6).
//!
//! `Object::do_launch@0064f3b0` on a unit host keeps the clock and the
//! `launching` list a hangar's does and **never calls `come_out`** (`64f7d6`,
//! `64f7db`: the host's own vslot `+0x18`). The plane leaves in an event of
//! the Carrier's figure:
//!
//! ```text
//! Guy::execute_events@005d99c0, the figure of a sea unit that is(0x15f):
//!   trench_angle & 0xc0000000 == 0 and launching holds n > 0:
//!     trench_angle = n == 1 ? 0x40000000 : 0xc0000000
//!   trench_angle & 0xc0000000 != 0:
//!     trench_angle += 1
//!     the package: anim = 11 (12 with bit 31), cur_time = the low 30 bits
//!     past get_game_frames(anim): trench_angle = 0, the package its own again
//!     else last_time = cur_time less the figure's own step
//! GraphicEvents::execute_game_events@008e48e0, kind 5 (<PLANERELEASE>):
//!   launching's first, gone: off the list
//!   else come_out(0), off the list, onto the figure's point plus the node,
//!     its z with it, turned to the event's angle plus the Carrier's own,
//!     last_pitch = pitch, pitch = 0
//! ```
//!
//! run1066 backs the one-plane launch frame for frame: the order on 832, the
//! clock 1 there and 30 on 861, `0/15` out at (1528, 7382) at `z` 135, the
//! clock 0 on 882.
//!
//! SEAMS: the two-plane launch (animation 12) is a reading, no game on disk
//! holds one; the computer's sortie ([`Sim::computer_sortie`]) is asked of
//! buildings alone, where `do_launch`'s arm asks the host only whether it is a
//! silo.

use crate::Sim;
use crate::combat::Obj;
use crate::data::launch::Bay;
use crate::movement::Angle;
use crate::num::single::Single;
use crate::world::Pos;

/// `UnitData +0x5c & 0xc0000000`: a deck animation is running.
const RUNNING: u32 = 0xc000_0000;
/// The bit one launching plane sets, and what more than one do.
const ONE_PLANE: u32 = 0x4000_0000;
/// The clock under the two bits.
const CLOCK: u32 = 0x3fff_ffff;
/// `CHAR_ATTACK1`, the one-plane launch; `CHAR_ATTACK2` is the slot after it.
const LAUNCH_ONE: i8 = 11;

/// One `<PLANERELEASE>`: the game frame it fires on, its node and its `angle`
/// in degrees.
pub type PlaneRelease = (u32, i8, i32);

/// What `do_launch`'s walk does with one plane inside.
pub(crate) enum Readied {
    /// No order, or still refuelling: passed over.
    Pass,
    /// Its order was killed for want of the action bit and of the host's
    /// repeat: out of `launching`.
    Killed,
    /// Its strike was killed, its target gone and no point left.
    Dropped,
    /// It goes up: into `launching` if it is not there.
    Goes,
}

impl Sim {
    /// `Object::do_launch@0064f3b0`'s walk on one plane of the chain
    /// (`64f43c`..`64f6d8`), the host's repeat bit and whether the plane is in
    /// its `launching` handed in: a building's and a Carrier's alike.
    pub(crate) fn ready_to_launch(&mut self, u: usize, repeats: bool, listed: bool) -> Readied {
        let Some(front) = self.units[u].orders.front().cloned() else {
            return Readied::Pass;
        };
        if self.units[u].mana_burn != 0 {
            return Readied::Pass;
        }
        // `0064f4b0`: the base's vslot `0xf0` ([`Building::repeat_air`]
        // (crate::Building)) or the action bit keeps the order;
        // neither kills it. run281's `0/6` on 1585: its unflagged
        // patrol, kept by `land_plane` under the bit, is killed once
        // the bit is gone (`docs/GOLDEN.md` §32).
        if !repeats && front.flags & crate::orders::flag::ACTION == 0 {
            self.kill_current_order(u);
            return Readied::Killed;
        }
        match front.body {
            crate::orders::Body::Strafe(sf) => {
                if let Some(t) = sf.target
                    && !listed
                    && !self.valid_target(Obj::Unit(u), t)
                    && sf.at.is_none_or(|p| !self.in_world(p))
                {
                    self.kill_current_order(u);
                    return Readied::Dropped;
                }
            }
            // `64f6a0`: the patrol's `waypoint` (`+0x3c`, the PDB's
            // `PatrolOrder` field list) is set 0 — not `returning`
            // (`+0x58`), which `land_plane` has cleared (item 947).
            crate::orders::Body::AirPatrol(_) => self.set_waypoint(u, 0),
            _ => {}
        }
        Readied::Goes
    }

    /// **`Object::do_launch@0064f3b0` on a unit** — `Unit::work@0060d180`'s
    /// call for a unit that holds something, rides nothing and
    /// `can_carry(AIR)`, ahead of its job. Nothing leaves here: the plane
    /// joins `launching` and the clock is zeroed; [`Self::deck_events`] puts
    /// it out. A later call past the wait does the same to a plane already
    /// listed (run1066's 848).
    pub(crate) fn do_launch_deck(&mut self, c: usize) {
        if !self.is_carrier(c) || self.units[c].inside_unit.is_some() {
            return;
        }
        let chain = self.cargo_chain(c);
        if chain.is_empty() {
            return;
        }
        let was = self.units[c].launch_frames;
        self.units[c].launch_frames = was + 1;
        if was < super::FRAMES_BETWEEN_LAUNCHES {
            return;
        }
        self.units[c].launch_frames = super::FRAMES_BETWEEN_LAUNCHES;
        let repeats = self.unit_repeats_air(c);
        for u in chain {
            let listed = self.units[c].launching.contains(&u);
            match self.ready_to_launch(u, repeats, listed) {
                Readied::Pass | Readied::Dropped => {}
                Readied::Killed => self.units[c].launching.retain(|&x| x != u),
                Readied::Goes => {
                    if !listed {
                        self.units[c].launching.push(u);
                    }
                    self.units[c].launch_frames = 0;
                }
            }
        }
    }

    /// **`Guy::execute_events@005d99c0`'s Carrier arm** (`:132`-`:176`) and
    /// the `<PLANERELEASE>` events its package then crosses, for figure 0.
    pub(crate) fn deck_events(&mut self, c: usize) {
        if !self.is_carrier(c) {
            return;
        }
        let word = self.units[c].combat.trench_angle.0 as u32;
        let word = match (word & RUNNING, self.units[c].launching.len()) {
            (0, 0) => return,
            (0, 1) => ONE_PLANE,
            (0, _) => RUNNING,
            _ => word,
        } + 1;
        let Some(guy) = self.units[c].guys.first().copied() else {
            return;
        };
        let anim = LAUNCH_ONE + i8::from(word >> 31 != 0);
        let clock = (word & CLOCK) as i32;
        // SEAM: a piece the install's art does not name has no length, and its
        // animation ends at once; the original would have no figure either.
        let frames = self.slot_length(c, guy.gpiece, anim).unwrap_or(0) as i32;
        if frames < clock {
            self.units[c].combat.trench_angle = Angle(0);
            return;
        }
        self.units[c].combat.trench_angle = Angle(word as i32);
        // The figure's own step, off its own clocks: a wrap leaves
        // `last_time` ahead of the clock and nothing fires that frame.
        let last = i64::from(guy.last_time) - i64::from(guy.cur_time) + i64::from(clock);
        let events = self
            .roster
            .art
            .plane_releases
            .get(&guy.gpiece)
            .and_then(|m| m.get(&anim))
            .cloned()
            .unwrap_or_default();
        for (start, node, degrees) in events {
            if last < i64::from(start) && start as i32 <= clock {
                self.release_plane(c, (guy.gpiece, anim, start, node), degrees);
            }
        }
    }

    /// The last point of a plane's patrol as its searches read it
    /// (`do_air_patrol@005ea620`, `do_strafe@005eab00:302`-`:319` and
    /// `:494`-`:515`): a Fighter-Bomber's is relative to its home, whose point
    /// is given back while the home is open, clamped into the world.
    pub(crate) fn patrol_last(&self, u: usize, p: &crate::orders::AirPatrolOrder) -> Pos {
        let last = p.last();
        match p.home.map(|h| self.home_holder(h)) {
            Some(h) if self.is_carrier_plane(u) && self.slot_live(h) => {
                let at = self.pos_of(h);
                self.restrict_pos(Pos::new(last.x + at.x, last.y + at.y))
            }
            _ => last,
        }
    }

    /// **`Unit::close@0060ee50`'s Carrier arm** (`:402`-`:450`): every open
    /// plane of its owner's whose front order is a patrol homed on it has the
    /// patrol's points made absolute, the Carrier's own point added to each.
    pub(crate) fn close_carrier(&mut self, c: usize) {
        if !self.is_carrier(c) {
            return;
        }
        let (who, at) = (self.units[c].owner, self.units[c].pos);
        for u in 0..self.units.len() {
            if self.units[u].owner != who || !self.units[u].open() || !self.is_plane(u) {
                continue;
            }
            // The arm compares the pair (`+0x44`, `+0x48`), so a Carrier on a
            // dead one's number answers for its planes (item 5743).
            if self.current_air(u).and_then(|a| a.home) != Some(Obj::Unit(c)) {
                continue;
            }
            if let Some(crate::orders::Body::AirPatrol(p)) =
                self.units[u].orders.front_mut().map(|o| &mut o.body)
            {
                for q in &mut p.points {
                    *q = Pos::new(q.x + at.x, q.y + at.y);
                }
            }
        }
    }

    /// `execute_game_events@008e48e0`'s kind 5 on one event.
    ///
    /// SEAM: the pivot gate (`node_flags & 1 << node + 4`), which a Carrier's
    /// piece has no restriction to ask.
    fn release_plane(&mut self, c: usize, event: DeckEvent, degrees: i32) {
        let Some(&u) = self.units[c].launching.first() else {
            return;
        };
        if !self.units[u].open() {
            self.units[c].launching.retain(|&x| x != u);
            return;
        }
        let heading = self.units[c].movement.heading;
        self.rider_come_out(u, c, heading);
        self.units[c].launching.retain(|&x| x != u);
        let guy = &self.units[c].guys[0];
        let figure = guy
            .follow
            .map_or(self.units[c].movement.body.pos, |f| f.body.pos);
        let facing = guy
            .follow
            .map_or(self.units[c].movement.facing, |f| f.facing);
        let (gpiece, anim, start, node) = event;
        let (at, dz) = deck_point(figure, facing, gpiece, anim, start, node);
        let z = self.units[c].airframe.z + dz;
        let from = self.units[u].pos;
        self.set_new_location(u, at, true);
        self.moved_to(u, from, false);
        let af = &mut self.units[u].airframe;
        af.last_z = af.z;
        af.z = z;
        let turn = crate::movement::degrees_to_angle(degrees).0;
        self.unit_set_angle(u, Angle(turn.wrapping_add(heading.0)));
        let af = &mut self.units[u].airframe;
        af.last_pitch = af.pitch;
        af.pitch = Single::ZERO;
    }
}

/// `(piece, animation, start, node)`, the event a plane leaves in.
type DeckEvent = (i32, i8, u32, i8);

/// Each event's node in the figure's own frame.
const DECK: &[(DeckEvent, Bay)] = &[(
    (301, LAUNCH_ONE, 30, 1),
    Bay {
        right: 9_000,
        fwd: 301_400,
        dz: 135,
    },
)];

/// Where a deck node stands, `GraphicPieces::get_position`'s vector on the
/// figure's point, and its height over it.
///
/// **One point of one node is backed**: piece 301 (the Aircraft Carrier's),
/// `CHAR_ATTACK1`, node 1, at 120° is (+256, +158, 135), run1066's block 861.
/// The row is that point turned back into the figure's own frame, so another
/// facing is a rigid turn of it, a reading; and the second node of the
/// two-plane launch has no row and stands on the figure. A packet of a game
/// with a Carrier settles both (`docs/CLIENT_INPUT.md` §110.6).
fn deck_point(
    figure: Pos,
    facing: Angle,
    gpiece: i32,
    anim: i8,
    start: u32,
    node: i8,
) -> (Pos, i32) {
    let Some((_, bay)) = DECK
        .iter()
        .find(|(key, _)| *key == (gpiece, anim, start, node))
    else {
        // SEAM: no row measures this node.
        crate::seam!("deck_node");
        return (figure, 0);
    };
    let rotation = crate::data::pivot::release_rotation(facing);
    let (x, y) = bay.offset(i64::from((rotation + 180) % 360));
    (Pos::new(figure.x + x as i32, figure.y + y as i32), bay.dz)
}

#[cfg(test)]
mod tests;
