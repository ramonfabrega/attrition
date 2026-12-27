//! The gather point, the player's rally point on a building
//! (`docs/PRODUCTION.md`, "The gather point"; `docs/GOLDEN.md` §39).
//!
//! `BuildData::gather` (`+0xb8`, a `PtrLinkListAbstract<GatherPoint>`, the
//! count at `+0xc8`) holds the points in order; `Build::add_gather_point@
//! 00622e70` and `Build::clear_gather@00623180` write the list, and
//! `Build::replace_gather@00622d10` rewrites a point in place when the unit
//! it names dies ([`Sim::replace_gather`](crate::Sim::replace_gather)).

use crate::world::Pos;

/// [`Sim::gather_waypoint`]'s verdict on a point before the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Waypoint {
    /// The walk ends here, as at the last point.
    End,
    /// The point is passed over.
    Pass,
    /// The captain moves through it.
    Move,
}

/// `GatherPoint`: `x`, `y` and `action`, the record the dump prints as
/// `GATHERPOINT`. `action` 0 is a point on the ground, 1 a friendly
/// object's point, 2 an enemy's, 3 an object named by `(o, who)` in
/// `(x, y)`; `(−1, −1)` with an action other than 3 is "inside"
/// (`GatherPoint::is_inside@00730400`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GatherPoint {
    pub pos: Pos,
    pub action: u8,
}

/// What `Build::add_gather_point@00622e70` asks of the world, in the order
/// it asks it (item 3272; the sweep's emulated windows are the other
/// implementor). `i` counts the owner's unit slots, as the original's loop.
pub trait GatherPointView {
    /// `Build::clear_gather`, the `QUEUE_NEW` arm.
    fn clear_gather(&mut self);
    /// `LinkListBase::add`: the point enters the list, at its head for
    /// `QUEUE_FIRST` and at its end otherwise.
    fn add(&mut self, p: GatherPoint, pos: QueuePos);
    /// `build_masks & 8` and `is(0x1bf)`: the hangar arm's gate.
    fn hangar(&mut self) -> bool;
    /// How many unit slots the owner has.
    fn planes(&mut self) -> usize;
    /// Slot `i` is a live air unit homed at this building.
    fn homed_plane(&mut self, i: usize) -> bool;
    /// The front air order's `cruising_alt` and `sharp_turn`.
    fn heights(&mut self, i: usize) -> Option<(i32, i32)>;
    /// The list, walked from its head (one lap).
    fn points(&mut self) -> Vec<GatherPoint>;
    /// `add_strafe_order(unit, point, this, 1, QUEUE_NEW, 0)`.
    fn strafe(&mut self, i: usize, q: GatherPoint);
    /// `add_air_patrol_order(unit, point, this, 1)`; whether the unit then
    /// has a patrol in front.
    fn air_patrol(&mut self, i: usize, q: GatherPoint) -> bool;
    /// The point appended to that patrol's arrays.
    fn patrol_push(&mut self, i: usize, q: GatherPoint);
    /// The patrol's `cruising_alt` and `sharp_turn` set.
    fn patrol_heights(&mut self, i: usize, alt: i32, sharp: i32);
}

/// `Build::add_gather_point@00622e70`: the list, then the hangar arm.
pub fn add_gather_point_steps<V: GatherPointView>(v: &mut V, p: GatherPoint, pos: QueuePos) {
    if pos == QueuePos::New {
        v.clear_gather();
    }
    v.add(p, pos);
    if !v.hangar() {
        return;
    }
    for i in 0..v.planes() {
        if !v.homed_plane(i) {
            continue;
        }
        let (alt, sharp) = v.heights(i).unwrap_or((0, 0));
        let mut patrol = false;
        for q in v.points() {
            if q.action == 3 {
                v.strafe(i, q);
            } else if !patrol {
                patrol = v.air_patrol(i, q);
            } else {
                v.patrol_push(i, q);
            }
        }
        if patrol && (alt != 0 || sharp != 0) {
            v.patrol_heights(i, alt, sharp);
        }
    }
}

/// [`GatherPointView`] over a [`Sim`](crate::Sim).
struct GatherSim<'a> {
    sim: &'a mut crate::Sim,
    b: usize,
    /// The owner's units in index order, drawn at `planes`.
    planes: Vec<usize>,
}

impl GatherPointView for GatherSim<'_> {
    fn clear_gather(&mut self) {
        self.sim.clear_gather(self.b);
    }
    fn add(&mut self, p: GatherPoint, pos: QueuePos) {
        let list = &mut self.sim.buildings[self.b].gather;
        if pos == QueuePos::First {
            list.insert(0, p);
        } else {
            list.push(p);
        }
    }
    fn hangar(&mut self) -> bool {
        self.sim.gather_hangar(self.b)
    }
    fn planes(&mut self) -> usize {
        let who = self.sim.buildings[self.b].owner;
        let mut v: Vec<usize> = (0..self.sim.units.len())
            .filter(|&u| self.sim.units[u].owner == who)
            .collect();
        v.sort_by_key(|&u| self.sim.units[u].index);
        self.planes = v;
        self.planes.len()
    }
    fn homed_plane(&mut self, i: usize) -> bool {
        let u = self.planes[i];
        self.sim.units[u].alive()
            && matches!(
                self.sim.profile(crate::combat::Obj::Unit(u)).domain,
                crate::territory::attrition::Domain::Air
            )
            && self.sim.home_base(u) == Some(crate::combat::Obj::Building(self.b))
    }
    fn heights(&mut self, i: usize) -> Option<(i32, i32)> {
        self.sim.air_order_heights(self.planes[i])
    }
    fn points(&mut self) -> Vec<GatherPoint> {
        self.sim.buildings[self.b].gather.clone()
    }
    fn strafe(&mut self, i: usize, q: GatherPoint) {
        let target = self.sim.gather_object(q.pos);
        let b = Some(crate::combat::Obj::Building(self.b));
        self.sim
            .add_strafe_order(self.planes[i], target, b, true, QueuePos::New, false);
    }
    fn air_patrol(&mut self, i: usize, q: GatherPoint) -> bool {
        let u = self.planes[i];
        self.sim
            .add_air_patrol_order(u, q.pos, Some(crate::combat::Obj::Building(self.b)), true);
        matches!(
            self.sim.units[u].orders.front().map(|o| &o.body),
            Some(crate::orders::Body::AirPatrol(_))
        )
    }
    fn patrol_push(&mut self, i: usize, q: GatherPoint) {
        if let Some(crate::orders::Body::AirPatrol(ap)) = self.sim.units[self.planes[i]]
            .orders
            .front_mut()
            .map(|o| &mut o.body)
        {
            ap.push(q.pos);
        }
    }
    fn patrol_heights(&mut self, i: usize, alt: i32, sharp: i32) {
        if let Some(crate::orders::Body::AirPatrol(ap)) = self.sim.units[self.planes[i]]
            .orders
            .front_mut()
            .map(|o| &mut o.body)
        {
            ap.cruising_alt = alt;
            ap.sharp_turn = sharp;
        }
    }
}

use crate::Sim;
use crate::cities::build::{self, Ident};
use crate::movement::{Angle, find_angle};
use crate::orders::{MoveKind, QueuePos};
use crate::world::Player;

/// `find_nearby_spot`'s neutral bias, `0x55555555`, which the gather
/// block and the squad's target both pass.
const NEUTRAL: Angle = Angle(0x5555_5555);

/// The radius `Group::action_gather_point` asks for a City's Woodcutter
/// or Mine, and the one `come_out` searches around the head point: `0x600`.
pub(crate) const REACH: i32 = 0x600;

impl Sim {
    /// `Group::action_gather_point@006ff1b0(x, y, action, add_to_end)` on a
    /// group of `who`'s buildings (`docs/PRODUCTION.md`, "The gather
    /// point"; run312). The steps are
    /// [`crate::groups::gather_view::action_gather_point_steps`]'s (item 3358's
    /// sweep), over [`crate::groups::gather_view::SimGather`]; under the emulator and
    /// on the capture alike:
    ///
    /// - `x < 0 || y < 0` is the Clear: `clear_gather` on every member;
    /// - the point is clamped to the world;
    /// - a member whose head point is "inside" turns `add_to_end` off;
    /// - an action other than 3, a group of City centres alone clicking a
    ///   forest (`TData & 0x30 == 0x30`) or a mountain (`& 3 == 2`) takes its
    ///   nearest friendly Woodcutter's or Mine's point within `0x600`, the
    ///   action unchanged;
    /// - an action other than 3 clicking a building tile a member covers is
    ///   the "inside" point (−1, −1, 0) for every member — and on a Senate
    ///   the first member's list is cleared instead;
    /// - action 3: every Airbase takes the point and one plane launches at
    ///   it;
    /// - each member that trains (`build_flags & 0x80000000`), has a
    ///   garrison limit, or is a Senate takes the point, its list cleared
    ///   first unless `add_to_end`.
    ///
    /// SEAM: the Terracotta Army and the Kremlin beside the Senate (wonders
    /// with no ident here); the console's ping and messages; the group's
    /// `armed` byte and its first virtual call; `find_building`'s own metric
    /// (the nearest by `vector_dist` here). No capture reaches them.
    pub fn action_gather_point(
        &mut self,
        who: Player,
        members: &[usize],
        at: crate::Pos,
        action: i32,
        add_to_end: bool,
    ) {
        let mut v = crate::groups::gather_view::SimGather {
            sim: self,
            who,
            members,
            flight: Vec::new(),
            at,
        };
        crate::groups::gather_view::action_gather_point_steps(
            &mut v,
            at.x,
            at.y,
            action,
            i32::from(add_to_end),
        );
    }

    /// `Build::add_gather_point@00622e70(x, y, action, pos)`: `QUEUE_NEW`
    /// clears the list first, and the point goes on its end.
    ///
    /// **At an Airbase every homed plane is re-ordered from the whole
    /// list** (item 947, `docs/PRODUCTION.md` "The gather point"; under
    /// the emulator, `docs/GOLDEN.md` §41). With `build_masks & 8` and
    /// `is(0x1bf)` (`622f11`..`622f3f`), each of the owner's live units in
    /// index order whose domain is air (`type +0x218 == 2`) and whose
    /// [`Sim::home_base`] is this building (`622f80`..`622fc3`) has its
    /// front air order's `cruising_alt` and `sharp_turn` read
    /// (`622fde`..`623026`), and then the list is walked from its head
    /// (`623029`..`623133`): an action-3 point is `add_strafe_order(o,
    /// who, this, 1, QUEUE_NEW, 0)`; the first other point
    /// `add_air_patrol_order(point, this, 1)` — the action bit — and every
    /// later one is appended to that patrol's arrays. The two heights go
    /// into the patrol when either is non-zero (`62313d`..`62314e`).
    ///
    /// SEAM: a point after an action-3 one is appended to a patrol the
    /// strike has closed; nothing here lays that list.
    pub fn add_gather_point(&mut self, b: usize, p: GatherPoint, new: bool) {
        let pos = if new { QueuePos::New } else { QueuePos::Last };
        let mut v = GatherSim {
            sim: self,
            b,
            planes: Vec::new(),
        };
        add_gather_point_steps(&mut v, p, pos);
    }

    /// `Build::clear_gather@00623180`: the list emptied. **At an Airbase**
    /// (item 947; the same gate as [`Sim::add_gather_point`]'s, `6231f0`..
    /// `62325a`) each homed plane on the map is sent home,
    /// `add_strafe_order(−1, −1, this, 0, QUEUE_NEW, 0)` (`6232af`..
    /// `6232c3`), and each inside loses its orders and leaves the base's
    /// `launching` (`6232ca`..`6232d7`).
    pub fn clear_gather(&mut self, b: usize) {
        self.buildings[b].gather.clear();
        if !self.gather_hangar(b) {
            return;
        }
        for u in self.homed_planes(b) {
            if self.units[u].inside.is_none() {
                self.add_strafe_order(
                    u,
                    None,
                    Some(crate::combat::Obj::Building(b)),
                    false,
                    QueuePos::New,
                    false,
                );
            } else {
                self.clear_orders(u);
                self.buildings[b].launching.retain(|&x| x != u);
            }
        }
    }

    /// **`Group::action_city_gather(kind, queue)@00701780`** (item 3915,
    /// `docs/GOLDEN.md` §162): the City panel's four gather buttons,
    /// `OPTION_VILLAGE_GATHER_FARM`/`_WOOD`/`_MINE`/`_ALL`, reached through
    /// `Options::do_city_gather@0071cdb0` → `GroupOut::issue_city_gather@
    /// 0070ac70` → `CommandPackage::process_city_gather@00948a10` (byte
    /// 0x12). `kind` is the button's type, 0x1a1, 0x1a2, 0x1a3, or −1.
    ///
    /// Each member that is in use (`+8 & 1`), a building (slot `+0x20`), a
    /// city centre (`+8 & 0x20`) and finished (`+8 & 4`, `WallData::
    /// is_active`) has its list cleared (`Build::clear_gather`), and then
    /// the chain from the centre itself down `city_down` (`+0x74`) is
    /// walked: every building in use whose type answers `is(kind, 0)` —
    /// with −1, `is(0x1a1) || is(0x1a2) || is(0x1a3)`, the listing's three
    /// pushes at `7019b6`..`701a3d` — gives the centre a point at its own
    /// position, action 1, `QUEUE_LAST` (`701a41`..`701a88`).
    ///
    /// SEAM: the console's half — when no point was laid and the group is
    /// the console's, the last member is cleared again, with the red
    /// feedback and a sound off the sound generator's own `Random`; this
    /// crate keeps no console, as [`crate::groups::gather_view::SimGather`].
    pub fn group_action_city_gather(&mut self, buildings: &[usize], kind: i32) {
        for &m in buildings {
            let b = &self.buildings[m];
            let Some(c) = b.city else {
                continue;
            };
            if !b.alive || !b.active || self.cities.cities[c].building != m {
                continue;
            }
            self.clear_gather(m);
            let chain: Vec<usize> = std::iter::once(m)
                .chain(self.cities.cities[c].members.iter().copied())
                .collect();
            for k in chain {
                if !self.buildings[k].alive {
                    continue;
                }
                let Some(t) = self.buildings[k].ty else {
                    continue;
                };
                let is = |ident| build::is(&self.tables.build_types, t, ident);
                let takes = match kind {
                    crate::groups::gather_view::FARM => is(Ident::Farm),
                    crate::groups::gather_view::WOODCUTTER => is(Ident::Woodcutter),
                    crate::groups::gather_view::MINE => is(Ident::Mine),
                    _ if kind < 0 => is(Ident::Farm) || is(Ident::Woodcutter) || is(Ident::Mine),
                    _ => false,
                };
                if takes {
                    let pos = self.buildings[k].pos;
                    self.add_gather_point(m, GatherPoint { pos, action: 1 }, false);
                }
            }
        }
    }

    /// `build_masks & 8` and `is(0x1bf)`: the hangar arm's gate in
    /// `add_gather_point` and `clear_gather` — an Airbase, and not a
    /// Missile Silo.
    fn gather_hangar(&self, b: usize) -> bool {
        self.buildings[b].ty.is_some_and(|t| self.is_hangar(t))
            && self.building_ident(b) == Ident::Airbase
    }

    /// The owner's live air units, in index order, homed at `b`.
    fn homed_planes(&self, b: usize) -> Vec<usize> {
        let who = self.buildings[b].owner;
        let mut v: Vec<usize> = (0..self.units.len())
            .filter(|&u| {
                let un = &self.units[u];
                un.owner == who
                    && un.alive()
                    && matches!(
                        self.profile(crate::combat::Obj::Unit(u)).domain,
                        crate::territory::attrition::Domain::Air
                    )
                    && self.home_base(u) == Some(crate::combat::Obj::Building(b))
            })
            .collect();
        v.sort_by_key(|&u| self.units[u].index);
        v
    }

    /// **`Build::replace_gather@00622d10`** on every building of the dying
    /// unit's owner that holds a gather list, from
    /// `HotKeyGroups::kill@00714e30` in `Unit::close@0060ee50:288` (item
    /// 3989, `docs/GOLDEN.md` §182). An action-3 point naming `(o, who)` of
    /// the dying unit's owner whose object's captain (vslot `0xe4`,
    /// `get_captain`: `o_up` to the top, a building its own number) is the
    /// dying unit's becomes **action 0 at the dying unit's position**
    /// (`+0x10`/`+0x14`, decoded) when `HotKeyGroups::kill` found no
    /// successor, and otherwise stays action 3 and names the successor's
    /// captain (vslot `0xe4`) with `y` the owner (item 4835,
    /// [`Sim::hotkeys_kill`]): run1844's who=3 Barracks `3/2047` held
    /// `(139, 3, 3)`, and when `3/139` (TI 230) closed on 17191 hot key 1's
    /// slot 55 named `107`, theirs' `(107, 3, 3)` on 17192.
    pub(crate) fn replace_gather(&mut self, dying: usize) {
        let successor = self.hotkeys_kill(dying);
        let who = self.units[dying].owner;
        let o = self.units[dying].index;
        let at = self.units[dying].pos;
        let captain = self.units[self.top_captain(dying)].index;
        let renamed = successor
            .and_then(|s| self.unit_by_o(who, s))
            .map(|s| self.units[self.top_captain(s)].index);
        for b in 0..self.buildings.len() {
            if self.buildings[b].owner != who || self.buildings[b].gather.is_empty() {
                continue;
            }
            for k in 0..self.buildings[b].gather.len() {
                let p = self.buildings[b].gather[k];
                if p.action != 3 || p.pos.y != i32::from(who) {
                    continue;
                }
                let Ok(x) = i16::try_from(p.pos.x) else {
                    continue;
                };
                let theirs = if x == o {
                    Some(dying)
                } else {
                    self.unit_by_o(who, x)
                };
                let Some(t) = theirs else { continue };
                if self.units[self.top_captain(t)].index != captain {
                    continue;
                }
                self.buildings[b].gather[k] = match renamed {
                    Some(c) => GatherPoint {
                        pos: crate::Pos::new(i32::from(c), i32::from(who)),
                        action: 3,
                    },
                    None => GatherPoint { pos: at, action: 0 },
                };
            }
        }
    }

    /// An action-3 point's `(o, who)` as the object it names.
    pub(crate) fn gather_object(&self, p: crate::Pos) -> Option<crate::combat::Obj> {
        let who = Player::try_from(p.y).ok()?;
        let o = i16::try_from(p.x).ok()?;
        if o >= 2000 {
            self.building_by_o(who, o).map(crate::combat::Obj::Building)
        } else {
            self.unit_by_o(who, o).map(crate::combat::Obj::Unit)
        }
    }

    /// `BuildData::gather_inside@0046f180`: the head point is (−1, −1)
    /// with any action but 3.
    pub fn gather_inside(&self, b: usize) -> bool {
        self.buildings[b]
            .gather
            .first()
            .is_some_and(|p| p.action != 3 && (p.pos.x < 0 || p.pos.y < 0))
    }

    /// **`ObjectsData::find_building@0065d260(x, y, SEARCH_FRIENDLY, who,
    /// radius, 0, FILTER_TYPE, ident, 0)`** as `action_gather_point` asks
    /// it (item 5014, `docs/PRODUCTION.md` "The gather point"). With
    /// `radius` 0x600 the ring is `(radius + 0x2ff) / 0x300` = 2, at most 9,
    /// so the call takes its **circle** arm (`65d3a0`..`65d4e1`):
    ///
    /// - the cells are `circle_x`/`circle_y[..circle_radius[ring]]` round
    ///   the point's cell (`div_3_table[v >> 8]`), each cell's whole chain
    ///   from its head (`WData +0x8`/`+0xa`, then the object's `+0x2c`/`+0x2e`);
    /// - an object passes when its owner is below 8 and `Search::
    ///   valid_search@0067daa0`'s case 1 (`SEARCH_FRIENDLY`): **the owner is
    ///   `who`**, no ally; it is in use (vslot `+0xc`, `SubObjectData::
    ///   is_active`) and finished (vslot `+0x4c`, `WallData::is_active`);
    ///   and its type is `ident` itself (`Search::valid_filter`'s
    ///   `FILTER_TYPE`, `is(ident, 1)`, which no unit and no other type of
    ///   the line answers for a building ident; item 5593);
    /// - **the distance is in tiles**: `vector_dist(|tx − tx0|, |ty − ty0|)`
    ///   over `div_3_table[v >> 6]` of the object's and the point's
    ///   coordinates (`65d46b`..`65d4b5`), kept at `<= find_dist`, so the
    ///   later of two at one distance wins, and `<= radius`, which in tiles
    ///   the ring always meets.
    ///
    /// The reach is therefore the ring's cells, not `radius` world units:
    /// run1974's capital rally on 15602 (§20.1 of `docs/RECGAME.md`) lands
    /// 1,416 and 936 units from `0/2011`, the Woodcutter the original
    /// snaps it to, 1,725 by a world-unit `vector_dist`.
    ///
    /// SEAM: a ring past 9 (a radius over 0x1b00, or a negative one) takes
    /// the original's list arm, every leader's objects in order, which no
    /// caller here asks for; it answers `None`.
    pub(crate) fn nearest_friendly_building(
        &self,
        who: Player,
        at: crate::Pos,
        ident: Ident,
        radius: i32,
    ) -> Option<usize> {
        let ring = (radius + 0x2ff) / 0x300;
        if radius < 0 || ring > 9 {
            return None;
        }
        let circle = crate::ai::ai_place::circle();
        let c0 = at.cell();
        let t0 = at.tile();
        let mut best: Option<(i32, usize)> = None;
        for i in 0..circle.radius[ring as usize] {
            let c = crate::world::Cell::new(c0.x + circle.x[i], c0.y + circle.y[i]);
            for o in self.object_chain(c) {
                let crate::combat::Obj::Building(b) = o else {
                    continue;
                };
                let bd = &self.buildings[b];
                if bd.owner != who || !bd.alive || !bd.active || self.building_ident(b) != ident {
                    continue;
                }
                let t = bd.pos.tile();
                let d = crate::world::vector_dist(t.x - t0.x, t.y - t0.y);
                if best.is_none_or(|(f, _)| d <= f) && d <= radius {
                    best = Some((d, b));
                }
            }
        }
        best.map(|(_, b)| b)
    }

    /// `ObjectsData::find_any_building_at(tx, ty, …, FILTER_SEEN, who)` as
    /// `come_out`'s routing asks it: a live building whose footprint
    /// covers the tile, the first in the nine cells' chains (item 5088,
    /// 5062's B 4.27; this answered the lowest slot). SEAM: the seen filter.
    pub(crate) fn building_at_tile(&self, tile: crate::Pos) -> Option<usize> {
        self.buildings_round_tile(tile)
            .into_iter()
            .find(|&b| self.buildings[b].alive && self.covers_tile(b, tile))
    }

    /// `BuildData::get_first_gather@0046f140`: the building's first gather point, or none when the list is
    /// empty — the original's head null or its count not positive (item 2090's sweep holds both, and the
    /// iterator reset it writes on the way).
    pub fn first_gather(&self, b: usize) -> Option<GatherPoint> {
        self.buildings[b].gather.first().copied()
    } // twin of BuildData::get_first_gather

    /// `come_out`'s two **re-seats**: the captain swept again round its
    /// trainer's **land** exit ring (`(x_size + y_size) × 0x30 +
    /// UNIT_TRAIN_DISTANCE` out to `… + UNIT_TRAIN_MAX_DISTANCE`, step 0,
    /// no boat arm and no dying-building zero) from `bearing`, under
    /// `FILTER_ALL` ([`Coll::All`](crate::orders::Coll::All)), and
    /// `set_new_location(·, spot, 1, 1)` puts it there if the sweep finds a
    /// spot. Its members stay where the exit put them, round its first
    /// point.
    ///
    /// - **At a building point** (`61923e`..`619381`), the first thing the
    ///   routing does when `find_any_building_at` finds a building at the
    ///   last point, whatever it goes on to order: the bearing is
    ///   **trainer → that building's own point** (`find_angle(tb − b)`,
    ///   the register pair at `6192e4`/`61930b`).
    /// - **In the lone move arm** (`619ea2`..`619f86`): the bearing is
    ///   **trainer → the gather block's spot** (`[esp+0x44]`/`[esp+0x40]`
    ///   at `619efa`/`619ee5`), which is the exit's own bearing.
    ///
    /// run312 has both on the unit they move (`docs/GOLDEN.md` §39):
    /// - the Bowmen `0/17`, whose point is on 2008. The exit's bearing is
    ///   the free spot south-west of 2008, `0x4a590000`, and puts the
    ///   captain at (3336, 14376), with its members seated round it. The
    ///   re-seat's bearing is 2008 − 2007, due east, and its first
    ///   candidate is (3384, 14232), where the original has it on 1060;
    /// - the Citizen `0/10`, whose point is on the Woodcutter. The first
    ///   re-seat puts it at (3576, 29928), and the lone arm's puts it back
    ///   on its exit point (3576, 29976), where it stands on 760.
    ///
    /// Returns the spot. The building arm's and the third re-seat's copy it
    /// into the leg's origin (`61936d`/`619371`, `619bf6`/`619bfa`), so a
    /// squad's move angle is measured from it; the lone arm's angle is its
    /// own. SEAM: a sweep that finds nothing leaves the original's output
    /// slots as the sweep last wrote them; here the origin is kept.
    fn gather_reseat(&mut self, captain: usize, b: usize, bearing: Angle) -> Option<crate::Pos> {
        let t = self.buildings[b].ty?;
        let (xs, ys) = (
            self.tables.build_types[t].x_size,
            self.tables.build_types[t].y_size,
        );
        let near = self.tables.tuning.unit_train_distance;
        let ring = (xs + ys) * 0x30 + near;
        let max = ring + (self.tables.tuning.unit_train_max_distance - near);
        let host = self.buildings[b].pos;
        if let Some(spot) = self.find_nearby_spot_coll(
            captain,
            host,
            ring,
            max,
            0,
            bearing,
            None,
            crate::orders::Coll::All,
        ) {
            // `set_new_location(·, ·, 1, 1)`'s own reveal: the half-cell
            // test against the exit spot `come_out` stored, then
            // `update_seen(param_3 == 0)`, the whole disc (`005f8d20`,
            // `docs/VISION.md` §6). The exit itself lit nothing (item 4424).
            let from = self.units[captain].pos;
            self.set_new_location(captain, spot, true);
            self.moved_to(captain, from, false);
            return Some(spot);
        }
        crate::seam!("gather_reseat_none");
        None
    }

    /// `come_out`'s **routing** (`618b22`..`619fe2`), for a captain with no
    /// order out of a building whose list is not "inside"; `spot` is the
    /// gather block's, `exit` where the captain now stands, `group` the
    /// squad's pushed group (882's push). The list is walked from its head
    /// (`618c10`..`61918f`, run338's two points, item 955): every point
    /// after the head is replaced by its own free spot, and a point with
    /// none is passed over; every point but the last is a waypoint, sent
    /// under `MOVE_TO`, `QUEUE_LAST`, from the leg's origin (the exit, then
    /// each waypoint's target). The last:
    ///
    /// - a building at the point: the captain re-seated from the bearing to
    ///   it; a citizen's build, repair or gather (`action` ≠ 0 for the
    ///   gather) on its own building; then a friendly building with room
    ///   the type can garrison, `action` ≠ 0: a `GARRISONORDER` down the
    ///   squad, `QUEUE_LAST`, and nothing more;
    /// - a unit at the point, whether or not a building is there, while the
    ///   routing is still open: the captain re-seated from the bearing to it
    ///   (run338's `0/13`; after the building arm, row 38's `0/19`, item
    ///   4921);
    /// - then a move: `ATTACK_TO` for an armed unit (`+0x1e8`) whose stance
    ///   is not 5 and which is made at a Barracks, Stable or Dock
    ///   (`TypeData::where`), `MOVE_TO` for anything else; a squad with a
    ///   group goes through `Group::action_move_to(QUEUE_LAST, set_angle,
    ///   find_angle(target − origin))` to the squad's own free spot nearest
    ///   `spot`, a lone unit, re-seated again from the bearing to `spot`,
    ///   through `add_move_facing_order` to `spot`.
    ///
    /// A waypoint with `action` ≠ 0 takes [`Sim::gather_waypoint`]'s verdict
    /// first (item 3915, run1509).
    ///
    /// An enemy's building at the last point takes
    /// [`Sim::gather_enemy_building`] (item 4557).
    ///
    /// An enemy's unit found at the last point, the trainee armed, takes
    /// attack orders on it down the squad and no move (item 5381).
    ///
    /// SEAM: a caravan's trade arm; no capture sets one.
    pub(crate) fn gather_route(
        &mut self,
        captain: usize,
        b: usize,
        spot: crate::Pos,
        exit: crate::Pos,
        group: Option<&crate::groups::group::Group>,
    ) {
        if self.gather_inside(b) || !self.units[captain].orders.is_empty() {
            return;
        }
        let points = self.buildings[b].gather.clone();
        let Some(ty) = self.units[captain].ty else {
            return;
        };
        let squad = self.tables.unit_types[ty].combat.uber_size > 1;
        // `[esp+0x44]/[esp+0x40]`: the gather block's spot for the head,
        // each later point's own free spot; `[esp+0x2c]/[esp+0x54]`: the
        // leg's origin, the exit point, then each waypoint's target.
        let mut target = spot;
        let mut prev = exit;
        let n = points.len();
        for (i, p) in points.iter().enumerate() {
            if i > 0 {
                // `618c3d`..`618c83`: `UnitType::find_nearby_spot(point, 0,
                // 0x600, 0, 0x55555555, FILTER_NOT_ME)`; a point with no free
                // spot is passed over, and a last one leaves no order.
                match self.find_nearby_spot(captain, p.pos, 0, REACH, 0, NEUTRAL, None) {
                    Some(s) => target = s,
                    None => continue,
                }
            }
            if i + 1 == n {
                self.gather_route_last(captain, b, *p, target, prev, group);
                return;
            }
            // A waypoint (`618ca6`..`61912e`): with `action` ≠ 0 its own
            // verdict first (item 3915, [`Sim::gather_waypoint`]) — the
            // walk ends at it, as at the last point (`LAB_00618ff1`), or
            // passes it over (`LAB_00619142`), or moves through it.
            if p.action != 0 {
                match self.gather_waypoint(captain, *p) {
                    Waypoint::End => {
                        self.gather_route_last(captain, b, *p, target, prev, group);
                        return;
                    }
                    Waypoint::Pass => continue,
                    Waypoint::Move => {}
                }
            }
            match group {
                Some(g) if squad => {
                    let t = self
                        .find_nearby_spot_squad(captain, target, 0, -1, 0, NEUTRAL)
                        .unwrap_or(target);
                    let angle = find_angle(t.x - prev.x, t.y - prev.y);
                    self.group_action_move_to(
                        g,
                        t,
                        QueuePos::Last,
                        true,
                        angle,
                        MoveKind::MoveTo,
                        true,
                    );
                    target = t;
                    prev = t;
                }
                _ => {
                    let angle = find_angle(target.x - prev.x, target.y - prev.y);
                    self.add_move_facing_order(
                        captain,
                        target,
                        MoveKind::MoveTo,
                        QueuePos::Last,
                        true,
                        angle,
                        None,
                        false,
                    );
                    prev = target;
                }
            }
        }
    }

    /// **A waypoint's verdict** (`Unit::come_out@00617c10`, `618cae`..
    /// `618ff1`; item 3915, `docs/GOLDEN.md` §162), for a point before the
    /// last whose `action` is not 0. `ObjectsData::find_any_building_at`
    /// on the point's tile (`FILTER_SEEN`):
    ///
    /// - none: an armed (`+0x1e8`) non-worker under action 2 passes the
    ///   point over; anything else moves through it;
    /// - a Citizen (`is_peasant`) under action 1, on a building of its own:
    ///   unfinished (vslot `+0x4c`) or damaged (`+0x24`) ends the walk
    ///   there; finished and whole, a gathering type (`+0x90`) that is not
    ///   a University (`is(0x1a4)`) and alive (vslot `+0xc`) with
    ///   `num_gatherers(0, 0)` under `gather_max` (`+0x80`) ends it, and
    ///   any other passes it over;
    /// - then a finished building of an ally with a garrison limit the
    ///   type can garrison, under action 1: room for the unit's
    ///   `control_cost` beside `num_inside(0)` ends the walk, none passes
    ///   the point over;
    /// - an armed non-worker under action 2 on an enemy's building ends it.
    ///
    /// A pass wins over an end, as the listing tests `local_a08` first.
    /// run1509's head point is action 1 on the golden City's Woodcutter's
    /// Camp, two of its five slots taken: the Citizen gathers there.
    fn gather_waypoint(&self, captain: usize, p: GatherPoint) -> Waypoint {
        let who = self.units[captain].owner;
        let armed =
            self.profile(crate::combat::Obj::Unit(captain)).attack != 0 && !self.is_worker(captain);
        let Some(tb) = self.building_at_tile(p.pos.tile()) else {
            return if armed && p.action == 2 {
                Waypoint::Pass
            } else {
                Waypoint::Move
            };
        };
        crate::seam!(
            "building_unseen",
            who < 8
                && self.buildings[tb].owner != who
                && self.buildings[tb].ever_seen & (1 << who) == 0
        );
        let (mut end, mut pass) = (false, false);
        let owner = self.buildings[tb].owner;
        let building = &self.buildings[tb];
        if matches!(self.units[captain].type_index, 0x32 | 0x33) && p.action == 1 && owner == who {
            if !building.active || building.damage != 0 {
                end = true;
            } else {
                let gathers = building
                    .ty
                    .is_some_and(|t| self.tables.build_types[t].has(build::flags::GATHERER));
                if building.alive
                    && gathers
                    && self.building_ident(tb) != Ident::University
                    && building
                        .gather_max
                        .is_none_or(|m| self.num_gatherers(tb, false, false) < m)
                {
                    end = true;
                } else {
                    pass = true;
                }
            }
        }
        if building.alive
            && building.active
            && (owner == who || self.is_ally(who, owner))
            && self.garrison_limit(tb) != 0
            && building.ty.is_some_and(|bt| {
                self.units[captain]
                    .ty
                    .is_some_and(|t| self.can_garrison(t, bt))
            })
            && p.action == 1
        {
            if self.garrison_limit(tb) < self.num_inside(tb) + self.control_cost(captain) {
                pass = true;
            } else {
                end = true;
            }
        }
        if armed && p.action == 2 && self.is_enemy(who, owner) {
            end = true;
        }
        if pass {
            Waypoint::Pass
        } else if end {
            Waypoint::End
        } else {
            Waypoint::Move
        }
    }

    /// The first unit whose body covers `at`, else the nearest within one
    /// unit of its `big_radius`: `ObjectsData::find_unit_with_radius(x, y,
    /// ·, who, 1, ·, FILTER_SEEN, who, 0)@00659890` as the routing asks it
    /// at a point with no building (`619ab2`..`619acd`). Its search index
    /// is never read (`Search::valid_search(·, 0, …)` answers 1), so every
    /// player's unit is a candidate if the trainee's owner can see it.
    /// The sample's Merchant 4/16 covers the point but is hidden from 3/23.
    ///
    /// **First is the walk's order** ([`Sim::walk_unit_radius`], item 5612,
    /// `docs/RECGAME.md` §249): the point's own cell, then the cells round
    /// it. This took the array's, and row 2036's Bomber `0/40`, over the
    /// point from the next cell, was found before the Citizen `0/63`
    /// standing on it.
    pub(crate) fn unit_at_point(&self, at: crate::Pos, who: Player) -> Option<usize> {
        self.nearest_unit_with_radius(1, at, |o| {
            self.target_seen_by(who, crate::combat::Obj::Unit(o))
        })
        .map(|(_, o)| o)
    }

    /// `ObjectsData::find_unit_with_radius@00659890`'s whole answer: the
    /// first unit whose body covers `at`, at distance 0, else the last of
    /// the nearest within `r_coll` of its `big_radius` (a negative `r_coll`
    /// is no bound). The pair is `find_dist` (`+0x1fc`) and the unit, whose
    /// owner is `find_who` (`+0x200`). `fits` is `valid_filter`, asked of
    /// each open unit on the map, in the walk's order (item 5635).
    pub fn nearest_unit_with_radius(
        &self,
        r_coll: i32,
        at: crate::Pos,
        mut fits: impl FnMut(usize) -> bool,
    ) -> Option<(i32, usize)> {
        let mut best: Option<(i32, usize)> = None;
        self.walk_unit_radius(r_coll, at, |o| {
            let u = &self.units[o];
            if u.owner >= 8 || !u.open() || !u.on_map || !fits(o) {
                return false;
            }
            let past = crate::world::vector_dist(at.x - u.pos.x, at.y - u.pos.y)
                - self.profile(crate::combat::Obj::Unit(o)).big_radius;
            if past <= 0 {
                best = Some((0, o));
                return true;
            }
            if (r_coll < 0 || past <= r_coll) && best.is_none_or(|(b, _)| past <= b) {
                best = Some((past, o));
            }
            false
        });
        best
    }

    /// **The routing's enemy arm** (`Unit::come_out@00617c10`,
    /// `61994e`..`619a9f`; item 4557): the last point is on `tb`, an
    /// enemy's building, and the trainee is armed. On the point's `action`
    /// (`local_9f0`, the record's `+0xc`):
    ///
    /// - **0, a ground point**: stance 5 sends the squad's group (`Group::
    ///   action_move_to@0070fba0`), or a lone trainee (`add_move_order`),
    ///   to the point under `MOVE_TO`; any other stance, a type that is
    ///   not `is_siege` (the type's vslot `+0x10c`) sends the group, or a
    ///   lone trainee whose `uber_size` is at most 1, under `ATTACK_TO`.
    ///   Each is `QUEUE_NEW`, `set_angle` 0 and no action bit, to the
    ///   point **itself** (`619a04`: the pushes are `(x, y, QUEUE_NEW, 0,
    ///   0, ATTACK_TO, 0, −1, −1, 0)`), never its free spot. A siege type,
    ///   or a lone trainee of a squad type, attacks the building:
    ///   `add_attack_order(tb, QUEUE_LAST, 1, 0)` (`619a18`), and down the
    ///   `o_down` chain.
    /// - **Any other**: `add_attack_order(tb, QUEUE_LAST, 1, 1)` and down
    ///   the chain.
    ///
    /// The 2017 sample's Bushi `3/15`, `3/16`, `3/28` (`TI` 158), out of
    /// the person's Barracks `3/2041` on 6927, whose gather point (4433,
    /// 30955) is on player 2's `2/2010`: the group's `ox`/`oy` is the
    /// point, the members' orders carry flags 1 (run1786 on 6928).
    /// SEAM: `find_any_building_at`'s seen filter.
    fn gather_enemy_building(
        &mut self,
        captain: usize,
        tb: usize,
        last: GatherPoint,
        group: Option<&crate::groups::group::Group>,
    ) {
        let point = last.pos;
        let action = if last.action == 0 {
            let kind = if self.units[captain].stance == 5 {
                Some(MoveKind::MoveTo)
            } else if !self.is_siege_unit(captain) {
                Some(MoveKind::AttackTo)
            } else {
                None
            };
            let squad = self.units[captain]
                .ty
                .is_some_and(|t| self.tables.unit_types[t].combat.uber_size > 1);
            match (kind, group) {
                (Some(kind), Some(g)) => {
                    self.group_action_move_to(
                        g,
                        point,
                        QueuePos::New,
                        false,
                        Angle(0),
                        kind,
                        false,
                    );
                    return;
                }
                (Some(MoveKind::MoveTo), None) => {
                    self.add_move_order(captain, point, MoveKind::MoveTo, QueuePos::New, false);
                    return;
                }
                (Some(kind), None) if !squad => {
                    self.add_move_order(captain, point, kind, QueuePos::New, false);
                    return;
                }
                _ => false,
            }
        } else {
            true
        };
        let target = crate::combat::Obj::Building(tb);
        for f in std::iter::once(captain)
            .chain(self.squad_of(captain).into_iter().filter(|&f| f != captain))
        {
            self.add_attack_order(f, target, QueuePos::Last, true, action);
        }
    }

    /// The routing's last point: `last` itself for the building and unit
    /// tests, `spot` its free spot for the move, `prev` the leg's origin.
    fn gather_route_last(
        &mut self,
        captain: usize,
        b: usize,
        last: GatherPoint,
        spot: crate::Pos,
        mut prev: crate::Pos,
        group: Option<&crate::groups::group::Group>,
    ) {
        let who = self.units[captain].owner;
        let Some(ty) = self.units[captain].ty else {
            return;
        };
        let mut open = true;
        if let Some(tb) = self.building_at_tile(last.pos.tile()) {
            crate::seam!(
                "building_unseen",
                who < 8
                    && self.buildings[tb].owner != who
                    && self.buildings[tb].ever_seen & (1 << who) == 0
            );
            let (host, there) = (self.buildings[b].pos, self.buildings[tb].pos);
            if let Some(s) =
                self.gather_reseat(captain, b, find_angle(there.x - host.x, there.y - host.y))
            {
                prev = s;
            }
            let citizen = self.tables.unit_types[ty].type_index;
            let owner = self.buildings[tb].owner;
            if matches!(citizen, 0x32 | 0x33) {
                if !self.buildings[tb].active && owner == who {
                    self.add_build_order(captain, tb, QueuePos::Last, false);
                    open = false;
                } else if self.buildings[tb].damage == 0 {
                    let gathers = self.buildings[tb]
                        .ty
                        .is_some_and(|t| self.tables.build_types[t].has(build::flags::GATHERER));
                    if last.action != 0
                        && self.buildings[tb].alive
                        && gathers
                        && self.building_ident(tb) != Ident::University
                        && owner == who
                    {
                        self.add_gather_order(captain, tb, QueuePos::Last, true);
                        open = false;
                    }
                } else {
                    self.add_repair_order(captain, tb, QueuePos::Last, false);
                    open = false;
                }
            }
            if open
                && self.buildings[tb].alive
                && self.buildings[tb].active
                && (owner == who || self.is_ally(who, owner))
                && self.garrison_limit(tb) != 0
                && self.buildings[tb]
                    .ty
                    .is_some_and(|bt| self.can_garrison(ty, bt))
                && last.action != 0
            {
                for f in self.squad_of(captain) {
                    self.add_garrison_order(f, tb, false, QueuePos::Last, false);
                }
                return;
            }
            // **The enemy arm** (`61994e`..`619fe2`, item 4557): an armed
            // trainee (`+0x1e8`) whose last point is on an enemy's
            // building ends the routing here, whatever the arms above did.
            let armed = self.profile(crate::combat::Obj::Unit(captain)).attack != 0;
            if armed && self.is_enemy(who, owner) {
                self.gather_enemy_building(captain, tb, last, group);
                return;
            }
            if !open {
                return;
            }
        }
        // **The unit arm follows the building arm** (item 4921,
        // `docs/RECGAME.md` §17.1): `come_out:1441`'s two tests send an
        // unarmed trainee (`+0x1e8` zero), or an armed one whose building
        // is not an enemy's, to `LAB_00619aa7`, and the search below runs
        // there whenever the routing is still open (`[esp+0x20]`,
        // `619aa7`), a building at the point or none. run1920's packet:
        // row 38's Citizen `0/19` takes the building arm's re-seat (`619360`)
        // and then this one (`619be7`, `0/1` on the Farm's point), and the
        // lone arm's sweep counts it where it then stands.
        if let Some(found) = self.unit_at_point(last.pos, who) {
            // **The third re-seat** (`619ad3`..`619c08`): round the
            // trainer's land ring from `find_angle(found − trainer)`, the
            // register pair at `619b6b`/`619b92`.
            let (host, there) = (self.buildings[b].pos, self.units[found].pos);
            if let Some(s) =
                self.gather_reseat(captain, b, find_angle(there.x - host.x, there.y - host.y))
            {
                prev = s;
            }
            // **The enemy-unit arm** (`619c10`..`619d6f`, item 5381,
            // `docs/RECGAME.md` §193): an armed trainee (`+0x1e8`) whose
            // found unit's owner (`objects +0x200`) `is_enemy` takes
            // `add_attack_order(found, QUEUE_LAST, m, m)`, itself and then
            // down its `+0x90` chain, and the routing ends there
            // (`LAB_00619fe2`): no move order. `m` is the point's action
            // (`local_9f0`) nonzero. Row 129's Citizen `0/16` on 3,744
            // (run2590): order type 10, flags 0, on `3/14`.
            let armed = self.profile(crate::combat::Obj::Unit(captain)).attack != 0;
            if armed && self.is_enemy(who, self.units[found].owner) {
                let m = last.action != 0;
                let target = crate::combat::Obj::Unit(found);
                for f in std::iter::once(captain)
                    .chain(self.squad_of(captain).into_iter().filter(|&f| f != captain))
                {
                    self.add_attack_order(f, target, QueuePos::Last, m, m);
                }
                return;
            }
        }
        let armed = self.profile(crate::combat::Obj::Unit(captain)).attack != 0;
        let from_trainer = self.tables.unit_types[ty]
            .garrison
            .trained_at
            .is_some_and(|w| {
                [Ident::Barracks, Ident::Stable, Ident::Dock]
                    .iter()
                    .any(|&i| build::is(&self.tables.build_types, w, i))
            });
        let kind = if armed && self.units[captain].stance != 5 && from_trainer {
            MoveKind::AttackTo
        } else {
            MoveKind::MoveTo
        };
        let squad = self.tables.unit_types[ty].combat.uber_size > 1;
        match group {
            Some(g) if squad => {
                // `Unit::find_nearby_spot(spot, 0, −1, 0, 0x55555555,
                // FILTER_NOT_ME, 0, 1)` (`619e32`..`619e5c`): the `1` is
                // `uber_unit`, a squad placement (item 955, run338's
                // `0/13`, whose target beside the Chariot is the squad's).
                let to = self
                    .find_nearby_spot_squad(captain, spot, 0, -1, 0, NEUTRAL)
                    .unwrap_or(spot);
                let angle = find_angle(to.x - prev.x, to.y - prev.y);
                self.group_action_move_to(g, to, QueuePos::Last, true, angle, kind, true);
            }
            _ => {
                let host = self.buildings[b].pos;
                let _ =
                    self.gather_reseat(captain, b, find_angle(spot.x - host.x, spot.y - host.y));
                let here = self.units[captain].pos;
                let angle = find_angle(spot.x - here.x, spot.y - here.y);
                self.add_move_facing_order(
                    captain,
                    spot,
                    kind,
                    QueuePos::Last,
                    true,
                    angle,
                    None,
                    false,
                );
            }
        }
    }
}
