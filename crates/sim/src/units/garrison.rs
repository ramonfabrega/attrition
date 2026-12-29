//! Garrisons — units inside buildings, and coming out. `docs/CITIES.md` §6.
//!
//! The original keeps one doubly-linked chain per container (`inside_down` on
//! the building, `inside_up`/`inside_down` on each unit) and appends at the
//! bottom; here the chain is a `Vec` of squad captains on the building, in
//! the order they entered, which is the same FIFO. A unit inside is off the
//! map: it does not move, fight, gather, bleed or get shot, and the only thing
//! it does is heal.

use crate::cities::build::{self, Ident, flags};
use crate::combat::Obj;
use crate::orders::Body;
use crate::territory::attrition::Domain;
use crate::world::UNITS_PER_TILE;
use crate::{Player, Sim};

/// What a unit type needs in order to garrison — the columns of
/// `unitrules.xml` `UnitTypeData::can_garrison` reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UnitTraits {
    /// `unit_flags & 0x1800` — `FLAGS` letters `l` or `m`: may enter a city,
    /// a tower or a fort. The code does not tell the two apart.
    pub fortify: bool,
    /// `TypeData::where` — the building type that trains it, as an index into
    /// [`Sim::build_types`]; the unit may garrison in that lineage and its
    /// sibling military buildings.
    pub trained_at: Option<usize>,
    /// `UnitData::is_gov_hero`: takes one slot whatever its control cost.
    pub gov_hero: bool,
    /// `unit_flags & 0x10` on a sea unit — transports and merchant fleets
    /// never garrison.
    pub transport: bool,
}

/// Why a garrison order was refused — the gates of `Unit::do_garrison`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GarrisonRefused {
    /// The target is dead or not a typed building.
    NoBuilding,
    /// Construction is not finished.
    Inactive,
    /// Not the unit's owner's building, nor an ally's.
    NotOwner,
    /// `get_garrison_limit == 0`.
    NoCapacity,
    /// `can_garrison` says no for this pair of types.
    CantGarrison,
    /// The unit is not next to the building yet.
    NotAdjacent,
    /// A city that is not assimilated admits nobody.
    Unassimilated,
    /// A city under a tenth of its hit points admits nobody.
    CityTooHurt,
    /// No room.
    Full,
    /// The building stands on a tile an enemy owns.
    EnemyTerritory,
    /// The unit is already inside something, or dead.
    Unavailable,
}

impl Sim {
    /// `BuildTypeData::get_garrison_limit(who)@00633f50`: the column, plus
    /// the tower and fort garrison techs.
    ///
    /// **The level is the owner's `FORTGARRISON2..4`** (item 4756,
    /// `docs/RECGAME.md` §14.4): `1` plus the highest held, asked from the
    /// top down. The nation field this read before was never written, so
    /// every tower held its bare five; run1846's who=2 seats a sixth
    /// Citizen in its tower `2/2014` on 4567.
    pub fn garrison_limit(&self, b: usize) -> i32 {
        let Some(ty) = self.buildings[b].ty else {
            return 0;
        };
        let owner = self.buildings[b].owner;
        let level =
            1 + self.bonus_level(owner, &self.tables.tech_tree.roles.fort_garrison_preq) as i32;
        let mut limit = self.tables.build_types[ty].garrison_max;
        if build::is_tower(&self.tables.build_types, ty) {
            limit += (level - 1) * self.tables.tuning.tower_garrison_upgrade;
        }
        if build::is_fort(&self.tables.build_types, ty) {
            limit += (level - 1) * self.tables.tuning.fort_garrison_upgrade;
        }
        limit
    } // twin of WallData::get_garrison_limit; twin of BuildTypeData::get_garrison_limit

    /// `UnitTypeData::can_garrison(unit type, building type)`.
    pub fn can_garrison(&self, unit_ty: usize, build_ty: usize) -> bool {
        let ut = &self.tables.unit_types[unit_ty];
        let g = ut.garrison;
        let types = &self.tables.build_types;
        let sea = matches!(ut.kind.domain, Domain::Sea);
        if sea && g.transport {
            return false;
        }
        if g.fortify
            && (build::is_fort(types, build_ty)
                || build::is_tower(types, build_ty)
                || build::is_city(types, build_ty))
        {
            return true;
        }
        if sea {
            return build::is_dock(types, build_ty);
        }
        let Some(w) = g.trained_at else {
            return false;
        };
        let where_ident = types[w].ident;
        if build::is(types, build_ty, where_ident) && where_ident != Ident::University {
            return true;
        }
        let bt = types[build_ty].ident;
        match where_ident {
            // Above patch version 3 — this build's — `UnitTypeData::can_garrison@0061d7d0`
            // admits the whole five (`61d8ff`, then `61d968`'s `0x1ae` and
            // `0x1af`): a Barracks-trained unit garrisons in a Siege Factory
            // or a Factory too (twenty-fourth pass, group 3).
            Ident::Barracks => matches!(
                bt,
                Ident::Barracks
                    | Ident::Stable
                    | Ident::AutoPlant
                    | Ident::SiegeFactory
                    | Ident::Factory
            ),
            Ident::Stable | Ident::AutoPlant => matches!(
                bt,
                Ident::Barracks
                    | Ident::Stable
                    | Ident::AutoPlant
                    | Ident::SiegeFactory
                    | Ident::Factory
            ),
            Ident::SiegeFactory | Ident::Factory => {
                matches!(
                    bt,
                    Ident::Barracks
                        | Ident::Stable
                        | Ident::AutoPlant
                        | Ident::SiegeFactory
                        | Ident::Factory
                ) || build::is_fort(types, build_ty)
                    || build::is_city(types, build_ty)
            }
            _ => false,
        }
    }

    /// `ObjectData::num_inside(0)`: the slots occupied.
    ///
    /// The port's garrison list holds captains only, every one a unit, and
    /// a building with a garrison is on the map, so the three questions
    /// `inside_count` asks first answer yes here.
    pub fn num_inside(&self, b: usize) -> i32 {
        inside_count(
            || true,
            false,
            self.buildings[b].garrison.iter().copied(),
            |_| true,
            |_| true,
            // A squad with no type counts 1.
            |&u| {
                self.units[u]
                    .ty
                    .is_none_or(|t| self.tables.unit_types[t].garrison.gov_hero)
            },
            |&u| self.units[u].decoy,
            |&u| {
                self.units[u]
                    .ty
                    .map_or(1, |t| self.tables.unit_types[t].price.pop)
            },
        )
    }

    /// **Whether a building lays Back to Work** (item 5577,
    /// `docs/CLIENT_INPUT.md` §131.1), `BuildOut::make_options@00629ed0`'s
    /// `OPTION_BACK_TO_WORK`: `count_inside(COUNT_TYPE, ·)` of the Citizen
    /// (`0x32`) or the Militia (`0x42`), and a type with an attack
    /// (`+0x1e8`).
    pub fn lays_back_to_work(&self, b: usize) -> bool {
        use crate::spells::cast::{MILITIA, PEASANTS};
        let armed = self.buildings[b]
            .ty
            .is_some_and(|t| self.tables.build_types[t].attack != 0);
        let holds = |ti| {
            let inside = &self.buildings[b].garrison;
            inside.iter().any(|&u| self.unit_is_index(u, ti))
        };
        armed && (holds(PEASANTS) || holds(MILITIA))
    }

    /// `ObjectData::num_inside(1)`: squads inside.
    pub fn squads_inside(&self, b: usize) -> i32 {
        inside_count(
            || true,
            true,
            self.buildings[b].garrison.iter().copied(),
            |_| true,
            |_| true,
            |_| false,
            |_| false,
            |_| 0,
        )
    }

    /// The figures of a squad — every unit of the same owner sharing a
    /// captain.
    ///
    /// `combat.captain` is an **object number**, not a simulation index
    /// (`UnitData::captain` is `o`, which is what `damage_o` is compared
    /// against), so the owner is half the key. Without it a lone unit
    /// drags every other player's `o`-th unit into its squad — Gaia's
    /// animals included, which is how the first trained citizen to go
    /// through here put a herd inside London.
    pub(crate) fn squad_of(&self, captain: usize) -> Vec<usize> {
        let (c, who) = (
            self.units[captain].combat.captain,
            self.units[captain].owner,
        );
        self.units
            .iter()
            .enumerate()
            .filter(|(_, u)| u.owner == who && u.combat.captain == c && u.alive())
            .map(|(i, _)| i)
            .collect()
    }

    pub(crate) fn captain_of(&self, unit: usize) -> usize {
        let u = &self.units[unit];
        let (c, who) = (u.combat.captain, u.owner);
        if u.alive() && u.index == c as i16 {
            return unit;
        }
        let mut cur = u.o_up;
        let mut steps = 0;
        while let Some(up) = cur {
            let x = &self.units[up];
            if x.owner == who && x.index == c as i16 && x.alive() {
                return up;
            }
            cur = x.o_up;
            steps += 1;
            if steps > 16 {
                break;
            }
        }
        self.units
            .iter()
            .position(|u| u.owner == who && u.index == c as i16 && u.alive())
            .unwrap_or(unit)
    }

    /// `Unit::do_garrison`'s gates, then `go_inside`. The unit must already
    /// be adjacent; [`Sim::order_garrison`] walks it there first.
    pub fn garrison(&mut self, unit: usize, b: usize) -> Result<(), GarrisonRefused> {
        let u = &self.units[unit];
        if !u.alive() || u.inside.is_some() {
            return Err(GarrisonRefused::Unavailable);
        }
        let bd = &self.buildings[b];
        let Some(bty) = bd.ty else {
            return Err(GarrisonRefused::NoBuilding);
        };
        if !bd.alive {
            return Err(GarrisonRefused::NoBuilding);
        }
        if !bd.active {
            return Err(GarrisonRefused::Inactive);
        }
        if !(bd.owner == u.owner || self.is_ally(u.owner, bd.owner)) {
            return Err(GarrisonRefused::NotOwner);
        }
        let limit = self.garrison_limit(b);
        if limit == 0 {
            return Err(GarrisonRefused::NoCapacity);
        }
        let Some(uty) = u.ty else {
            return Err(GarrisonRefused::CantGarrison);
        };
        if !self.can_garrison(uty, bty) {
            return Err(GarrisonRefused::CantGarrison);
        }
        // The door is `Object::adjacent_to` (`do_garrison@005e6b80`, vslot
        // `+0x170`): `attack_dist < 0x60`, edge to edge — not the ring of
        // tiles round the footprint this crate first read it as.
        if !self.adjacent_to(unit, b) {
            return Err(GarrisonRefused::NotAdjacent);
        }
        if self.building_is_city(b) {
            if let Some(c) = bd.city
                && self.cities.cities[c].alive
                && self.cities.cities[c].race != Some(bd.owner)
            {
                return Err(GarrisonRefused::Unassimilated);
            }
            if bd.hits_now() / 10 > bd.hits_now() - bd.damage {
                return Err(GarrisonRefused::CityTooHurt);
            }
        }
        // Admission uses the incoming type's control cost. Once seated,
        // a government patriot counts as one in `num_inside(0)`.
        let cost = if u.decoy {
            0
        } else {
            self.tables.unit_types[uty].price.pop
        };
        if self.num_inside(b) + cost > limit {
            return Err(GarrisonRefused::Full);
        }
        if let crate::world::Owner::Player(p) = self.world.owner_at(bd.pos)
            && p != bd.owner
            && !self.is_ally(bd.owner, p)
        {
            return Err(GarrisonRefused::EnemyTerritory);
        }
        self.go_inside(unit, b);
        Ok(())
    }

    /// **A unit that dies in a building leaves its chain** (item 4806,
    /// `docs/RECGAME.md` §14.3). `Object::close@00647160`, at the foot of
    /// `Unit::close`, tests the slot's `+8 & 1` and vslot `+0xbc`
    /// (`UnitData::is_on_map`), which answers 0 for a unit inside
    /// something; that arm calls `Object::remove_from_inside@006480f0`
    /// (the splice, and the garrison counters' tail) before
    /// `remove_from_world`. Every death path's tail reaches it here,
    /// through [`Sim::close_supply_in`], after `relink_squad`.
    ///
    /// The crate holds captains, not figures: a dead captain whose squad
    /// lives on hands its seat to the heir `relink_squad` made (the top
    /// of its `o_up` chain), and the counters stand, since the original's
    /// dead figure is no longer `is_captain`. The last of a squad leaves
    /// the list and takes the counter down. A dead member was never in
    /// the list. run1848's 10301: who=2's Catapults `2/306` and `2/307`
    /// (TI 265, land) die inside the Capital `2/2068` (TI 414); on 10399
    /// every live rider comes out, and theirs' `inside_down` reads −1
    /// where this crate's head was the dead `2/306`.
    pub(crate) fn close_garrison_seat(&mut self, u: usize) {
        let Some(b) = self.units[u].inside else {
            return;
        };
        let Some(k) = self.buildings[b].garrison.iter().position(|&c| c == u) else {
            return;
        };
        let mut heir = u;
        for _ in 0..self.units.len() {
            let Some(a) = self.units[heir].o_up else {
                break;
            };
            heir = a;
        }
        if heir != u
            && self.units[heir].alive()
            && self.units[heir].inside == Some(b)
            && !self.buildings[b].garrison.contains(&heir)
        {
            self.buildings[b].garrison[k] = heir;
        } else {
            self.buildings[b].garrison.remove(k);
            self.track_garrison(u, -1);
        }
    }

    /// Gives a unit a garrison order, as the player issues it: it walks to
    /// the building and tries to enter each frame; the order dies on any
    /// refusal but adjacency (`docs/ORDERS.md` §5.7).
    pub fn order_garrison(&mut self, unit: usize, b: usize) {
        self.add_garrison_order(unit, b, false, crate::orders::QueuePos::New, true);
    }

    /// `Unit::go_inside`: the whole squad goes in, appended at the bottom.
    pub fn go_inside(&mut self, unit: usize, b: usize) {
        let captain = self.captain_of(unit);
        // **The chain is joined first.** `Object::insert_inside@00647e90`
        // is `Unit::go_inside@0061a2e0`'s first statement, ahead of the
        // scholar seating at its tail — and the seating's `set_anim`
        // reads the chain it has just joined: a scholar that heads it
        // teaches and one that does not studies
        // ([`Sim::scholar_slot`](crate::Sim::scholar_slot)). Pushing
        // afterwards made the game's first scholar a student of nobody.
        if !self.buildings[b].garrison.contains(&captain) {
            self.buildings[b].garrison.push(captain);
        }
        self.track_garrison(captain, 1);
        for f in self.squad_of(captain) {
            // **A CEO going in leaves its city** (item 4519): `0061a2e0`'s
            // CEO arm, `update_ceo_position(its tile, -1)`, as `board`'s.
            let here = self.units[f].pos.tile();
            self.update_ceo_position(f, Some(here), None);
            // Guy 0's point, where its disc stood: the scholar seating's
            // `move_unit` below starts from it.
            let figure = self.units[f]
                .coll_at
                .unwrap_or(self.units[f].movement.body.pos);
            // `Object::remove_from_world`: off the map is out of both
            // collision indices (`docs/COLLISION.md` §2, §3).
            self.coll_remove(f);
            self.chain_remove(f);
            self.insert_inside(f, Obj::Building(b));
            {
                let u = &mut self.units[f];
                u.movement.dest = None;
                u.combat.target = None;
                u.combat.mandatory = false;
            }
            // **A scholar is seated on its host** — `0061a2e0`'s tail, gated
            // on `ObjectData::is_scholar@0046d330` (`UnitTypeData +0x4` is
            // `0x34` or `0x35`), which is this crate's
            // [`Worker::Scholar`](crate::orders::Worker::Scholar). Three
            // statements: snap onto the container's own point with
            // `param_3 = 1`, **set** to angle 0 (`Unit::set_angle(0, _, 1)`,
            // `61a547`..`61a54e` push 1, `ecx`, 0: `Guy::set_angle`'s snap,
            // so the figure's `angle` and `last_angle` are 0 on the seating's
            // frame, run1597's 7273; item 4253), and `set_anim(CHAR_DEFAULT,
            // 1, 1)` — the **forced** idle, whose roll is
            // [`SITE_GO_INSIDE`](crate::units::anim::SITE_GO_INSIDE). The draw is
            // the point: without it the new guy keeps `Guy::init_real`'s
            // zero `end_time` and wraps in `Objects::inc_time` instead,
            // which is one draw in the wrong phase and was Great Lakes
            // 8272 (`docs/CITIES.md` §6.5.2).
            if self.worker_of(f) == crate::orders::Worker::Scholar {
                let host = self.buildings[b].pos;
                self.mark(crate::units::anim::SITE_GO_INSIDE);
                self.set_new_location(f, host, true);
                // **The seating paints the scholar's disc at its host**
                // (item 4829, `docs/COLLISION.md` §25.1): the snap reaches
                // `Guy::set_new_location@005d86f0`, whose `move_unit(old,
                // host)` is gated on the domain, `guy_num < squad_size` and
                // a unit-cell change, never on the unit being on the map.
                // `remove_from_world` has just cleared the old disc, so the
                // clear pass finds nothing and the set pass leaves the host
                // disc in the grid, owned by no one, until `come_out`'s
                // `add_to_world` paints it again and moves it off. Row 93's
                // Scholar `1/109` (TI 52, land) goes into University
                // `1/2050` on run1799's 8180, and theirs' world record 1416
                // holds the 3×3 at unit cells (585..587, 377..379).
                self.coll_move(f, figure, host);
                self.unit_set_angle_as(f, crate::movement::Angle(0), true);
                self.set_anim(f, crate::units::anim::DEFAULT, true, true);
            }
        }
    } // absorbs ObjectData::inside_bottom

    /// `Unit::come_out@00617c10`: the squad leaves onto the exit ring.
    ///
    /// The ring is `(x_size + y_size) × 0x30 + UNIT_TRAIN_DISTANCE` out to
    /// `… + UNIT_TRAIN_MAX_DISTANCE` on land and the `BOAT_TRAIN_*` pair
    /// plus the type's own `big_radius` at sea (`6183b6`..`618411`), and
    /// the inner radius the search is *given* is that ring only while the
    /// building is alive — a dying one lets its garrison out from zero
    /// (`618437`, `flags & 1`). Then `find_nearby_spot` sweeps it from due
    /// **south**, and its first free quarter-tile centre is the spot.
    /// What the fallbacks are depends on the type's `block_radius`: zero
    /// takes a second pass at twice both radii and then the building's own
    /// position, so it never fails; non-zero — which is every unit any
    /// capture has trained — re-sweeps the *same* ring ignoring collision
    /// and refuses if that finds nothing, keeping the unit inside
    /// (`docs/CITIES.md` §11).
    ///
    /// **The bearing is read, and the dump agrees.** The decompile aliases
    /// the angle's stack slot, and the first reading concluded the listing
    /// never writes it; it does, at `617c33` — `movl $0x80000000,
    /// 0x30(%esp)` before `Group::clear`'s own argument push, which is the
    /// `[esp+0x2c]` that `6184cc` hands to `find_nearby_spot` as
    /// `bias_angle`. Only the gather-point block and the unit-host arm
    /// overwrite it. The dump had already fixed the same value: all five
    /// citizens run10's AI trains — frames 100, 206, 320, 1297 and 1505 —
    /// come out at `(42360, 17208)`, due south of London at exactly the
    /// inner radius and at no other bearing the sweep tries first.
    pub fn come_out(&mut self, unit: usize) -> bool {
        let captain = self.captain_of(unit);
        let Some(b) = self.units[captain].inside else {
            // SEAM: a rider asked by this name stays aboard; its walk is
            // [`Sim::rider_come_out`], the boat its host.
            return self.units[captain].on_map && self.come_out_ashore(captain);
        };
        // **A gather point turns the exit toward it** (`6181a3`..`618377`,
        // `docs/PRODUCTION.md` "The gather point"): the captain's `angle`
        // and the sweep's bias become the bearing to the free spot nearest
        // the head point. None leaves the sweep from due south.
        //
        // **A missile comes out on its silo's own point** (item 1050): the
        // whole block that reads the gather point and sweeps the ring is
        // gated on the type's missile flag being clear (`617f0e`, `type
        // +0x1e4 & 0x8000000`); a missile takes the host's `x`/`y` and its
        // figure's `+0x40` 90.0. run371's V2 `0/10` is fired on 2701 from
        // (10083, 12346), one 115-step at its 120° heading from the silo
        // `0/2009`'s (9984, 12288).
        // **One walk, [`crate::units::come_out_view::come_out_steps`]**: the listing's
        // first half, from the entry to `set_new_location` (item 3362's
        // sweep holds it call for call against the original under the
        // emulator). It is the missile arm, the gather-point block and the
        // ring in the order the listing runs them; the captain first, then
        // the chain, each member searching for itself (`00617c10:535`,
        // [`Sim::come_out_unit_host_spot`]).
        let (spot, gather, barge) = {
            let mut view = crate::units::come_out_view::SimComeOut::building(self, captain, b);
            let spot = view.run();
            (spot, view.gather, view.barge)
        };
        if let Some(boat) = barge {
            return self.come_out_by_barge(captain, b, boat);
        }
        let Some(spot) = spot else {
            return false;
        };
        self.buildings[b].garrison.retain(|&c| c != captain);
        // A plane's figure keeps its running average through a launch
        // (run265's 778: 25, the value it stood inside with).
        let avg = self.units[captain].movement.body.avg_speed;
        self.come_out_place(captain, spot, gather.map(|g| g.1), false);
        self.track_garrison(captain, -1);
        // The captain's `orders_x/y` and `dest_angle` are its new place
        // on the block it leaves (run208's `0/6` on 902, `0/7` on 903);
        // a member's are rewritten by its own next `work`.
        //
        // **A computer's captain runs the same wipe a member does** — `this`
        // at `6187be` is the unit `come_out` was called on, the captain
        // included (twenty-fourth pass, group 15; A9 row 24): path emptied,
        // orders closed, partial path cleared, then `update_action`.
        //
        // **Every other captain's writer is the tail's EXIT** (item 5611,
        // `docs/START.md` §2.1): `add_spec_anim_order@005e4160` ends in
        // `update_action`, and `619ff2` asks it only on a frame past 0. So a
        // Citizen `Build::train` lets out during the setup keeps the
        // `orders_x/y` of its birth: run2948's `1/15`, out at (56952, 24888),
        // holds the capital's (56952, 23928) on state 0. The call stands here,
        // ahead of the routing: each order that adds rewrites the place itself.
        let wiped = !self.cities.nation[self.units[captain].owner as usize].human
            && !self.is_plane(captain)
            && !(0x32..=0x35).contains(&self.units[captain].type_index);
        if wiped {
            self.units[captain].path.clear();
            self.close_orders(captain);
            self.clear_partial_path(captain);
        }
        if wiped || self.frame != 0 {
            self.update_action(captain);
        }
        let host_angle = self.units[captain].movement.heading;
        let mut out = Vec::new();
        for f in self.squad_of(captain) {
            if f == captain || self.units[f].inside != Some(b) {
                continue;
            }
            // **A member's host is its captain, not the building** — see
            // [`Sim::come_out_unit_host_spot`] and `docs/CITIES.md` §6.5.1.
            // A member that finds nothing stays inside: the recursion's own
            // refusal is per unit, and the captain is out either way.
            // **And it is turned to its captain's angle** (`006191a5`'s
            // not-a-captain arm, `set_angle(host->angle)`): run208's
            // `0/8` and `0/9` come out on 903 with `0/7`'s heading and
            // facing, not their own.
            if let Some(s) = self.come_out_unit_host_spot(f, captain) {
                self.come_out_place(f, s, Some(host_angle), true);
                out.push(f);
                // **The member's own `come_out` runs the same tail**
                // (`Unit::come_out@00617c10:545`, the `o_down` recursion,
                // then `:552`..`:563`): a computer's unit that is not a
                // plane and not a Citizen or Scholar (`0x32`..`0x35`) has
                // its path emptied, `close_orders(0)`, `clear_partial_path`
                // and `update_action`, so its `orders_x/y` are its new
                // place on the block it comes out. French East Indies'
                // Hoplite members `1/81` and `1/82` on run630's 10766 read
                // their own points there, and the spawn point here before
                // item 1457 (`docs/CITIES.md` §6.5.3).
                let human = self.cities.nation[self.units[f].owner as usize].human;
                if !human && !self.is_plane(f) && !(0x32..=0x35).contains(&self.units[f].type_index)
                {
                    self.units[f].path.clear();
                    self.close_orders(f);
                    self.clear_partial_path(f);
                    self.update_action(f);
                }
            }
        }
        // **A scholar rises** (item 4500): `Unit::come_out@00617c10:548`,
        // after the `o_down` recursion, gives a `SCHOLARS` or
        // `SCHOLARSKOREAN` unit `set_anim(CHAR_DEFAULT, 1, 1)` — the forced
        // idle roll, [`SITE_COME_OUT_SCHOLAR`](crate::units::anim::SITE_COME_OUT_SCHOLAR).
        // The recursion places each member and runs its own tail before its
        // caller's, so the deepest member rolls first and the captain last.
        if self.worker_of(captain) == crate::orders::Worker::Scholar {
            for &f in out.iter().rev().chain(std::iter::once(&captain)) {
                self.mark(crate::units::anim::SITE_COME_OUT_SCHOLAR);
                self.set_anim(f, crate::units::anim::DEFAULT, true, true);
            }
        }
        self.come_out_counts_nuke(captain);
        // **The squad's push** (`618900`..`6189aa`, `docs/GOLDEN.md` §33):
        // a captain whose host is a building (vslot `0x20`) and whose type's
        // `uber_size` (`+0x308`) is over 1 is `Group::add`ed — the captain
        // and its `o_down` chain — and `push_group(who, g, 1)`ed, after the
        // members' own exits. There is no owner test: a human's trained
        // squad and a computer's alike take a slot of their own, which the
        // computer's army takes a block later (East Indies 17363, 17575).
        let mut pushed = None;
        if self.units[captain]
            .ty
            .is_some_and(|t| self.tables.unit_types[t].combat.uber_size > 1)
        {
            let mut g = crate::groups::group::Group::stack(self.units[captain].owner);
            self.group_add(&mut g, captain);
            self.push_group(&mut g, true);
            pushed = Some(g);
        }
        // **Then the gather point's routing** (`618b22`..`619fe2`), with the
        // group just pushed: [`Sim::gather_route`].
        if let Some((gspot, _)) = gather {
            self.gather_route(captain, b, gspot, spot, pushed.as_ref());
        }
        // The city's alarm clears when the city empties — **for a human's
        // city only, and not while a unit of its owner is still on its way to
        // garrison it** (`6189ae..618b1d`: the `+4 & 0x40` clear sits behind
        // `leader_flags & 4` and a walk over the owner's workers for a
        // `GARRISON` action naming this container; twenty-fourth pass, group
        // 15; A9 row 29). The map of `alarm` to `+4 & 0x40` is assumed.
        if self.building_is_city(b)
            && self.buildings[b].garrison.is_empty()
            && let Some(c) = self.buildings[b].city
        {
            let who = self.buildings[b].owner;
            // `:673`-`:680`: each of the owner's units is asked the slot's
            // bit and `ObjectData::is_worker` before its action (item 5479,
            // the ledger's A-14): a soldier inbound holds nothing.
            let inbound = (0..self.units.len()).any(|u| {
                self.units[u].owner == who
                    && self.units[u].alive()
                    && self.is_worker(u)
                    && self
                        .action_of(u)
                        .and_then(|i| self.units[u].orders.get(i))
                        .is_some_and(
                            |o| matches!(o.body, Body::Garrison { building, .. } if building == b),
                        )
            });
            if self.cities.nation[who as usize].human && !inbound {
                self.cities.cities[c].alarm = false;
            }
        }
        // **The tail's `SpecialAnimOrder`** (`619fe2`, `docs/GOLDEN.md`
        // §30): an EXIT on a frame past 0, which away from an Airbase
        // leaves nothing this crate carries, and at one is the launch —
        // [`Sim::exit_at_airbase`], the base's point less `0xc0` and the
        // plane's first step (run265's 778, item 836).
        if self.frame != 0
            && self.buildings[b].ty.is_some_and(|t| {
                crate::cities::build::is(
                    &self.tables.build_types,
                    t,
                    crate::cities::build::Ident::Airbase,
                )
            })
        {
            self.exit_at_airbase(captain, b, avg);
        }
        // The function's own tail: the army coin, thrown once the unit is
        // out and by the scout lines alone ([`Sim::come_out_join_army`],
        // `docs/ARMY.md` §4). A trained unit reaches it through
        // `Build::train`, which is what run54's two `+0x25b0` draws are.
        self.come_out_join_army(captain);
        true
    }

    /// **`nukes_launched[owner] += 1`** (`61883d`..`6188fa`,
    /// `docs/LEADERS.md` §15.2): after placement, a Nuclear Missile line
    /// unit whose current order is a `StrafeOrder` holding a target
    /// (`ox`/`whom` both set). `add_strafe_order` turns a strafe at a
    /// valid target into an air attack on the ground, so only a strafe
    /// at a refused one keeps the order and counts.
    fn come_out_counts_nuke(&mut self, u: usize) {
        if self.air_line_is(u, crate::air::airbase::NUCLEARMISSILE)
            && self.units[u]
                .orders
                .front()
                .is_some_and(|o| matches!(o.body, Body::Strafe(s) if s.target.is_some()))
        {
            self.note_nuke_launched(self.units[u].owner);
        }
    }

    /// **`Unit::come_out@00617c10` on a captain that stands on the map**
    /// (item 5744, `docs/RECGAME.md` §115): `get_inside` answers under 0, so
    /// `617d27` rings the unit's own point from its `block_radius`
    /// ([`Sim::come_out_own_point`]) and never refuses.
    ///
    /// Then `come_out(o_down, 1)` (`61873a`..`61879c`) on the next of the
    /// chain while its slot is open, the first closed one ending the walk: a
    /// member on the map rings **its own** point the same way; one still
    /// inside is seated round its captain, and a refusal of it is `return 1`,
    /// ahead of its own recursion. Each unit's tail follows its recursion, so
    /// the chain's last runs first:
    ///
    /// - a Scholar's forced idle (`6187a1`);
    /// - a computer's unit that is no plane and no `0x32..=0x35` drops its
    ///   path and its orders (`6187f9`); a person's keeps them;
    /// - the nuke's count, and past frame 0 the EXIT (`619fe2`), an order
    ///   added at the front and killed in the call: of it stay the suspended
    ///   search freed, a cast's "started" bit cleared and `update_action`;
    /// - the army coin.
    ///
    /// No push and no gather routing: both ask a host.
    fn come_out_ashore(&mut self, captain: usize) -> bool {
        let mut out = vec![captain];
        self.come_out_step(captain);
        let mut next = self.units[captain].o_down;
        while let Some(f) = next {
            if !self.units[f].open() || out.contains(&f) {
                break;
            }
            if let Some(b) = self.units[f].inside {
                let Some(spot) = self.come_out_unit_host_spot(f, captain) else {
                    break;
                };
                let heading = self.units[captain].movement.heading;
                self.buildings[b].garrison.retain(|&c| c != f);
                self.come_out_place(f, spot, Some(heading), true);
            } else if self.units[f].on_map {
                self.come_out_step(f);
            } else {
                // SEAM: a member still aboard a boat its captain has left.
                crate::seam!("captain_ashore");
                break;
            }
            out.push(f);
            next = self.units[f].o_down;
        }
        for &u in out.iter().rev() {
            if self.worker_of(u) == crate::orders::Worker::Scholar {
                self.mark(crate::units::anim::SITE_COME_OUT_SCHOLAR);
                self.set_anim(u, crate::units::anim::DEFAULT, true, true);
            }
            let un = &self.units[u];
            if !self.cities.nation[un.owner as usize].human
                && !(0x32..=0x35).contains(&un.type_index)
                && !self.is_plane(u)
            {
                self.clear_orders(u);
            }
            self.come_out_counts_nuke(u);
            if self.frame != 0 {
                self.units[u].casting = false;
                self.clear_partial_path(u);
                self.update_action(u);
            }
            self.come_out_join_army(u);
        }
        true
    }

    /// One unit's place in [`Sim::come_out_ashore`], to `6186fd`: its spot,
    /// and a CEO's city.
    ///
    /// SEAM: a plane in the air, whose figure the tail puts on the ground at
    /// the spot (`618709`); read, not run (`docs/RECGAME.md` §115).
    fn come_out_step(&mut self, u: usize) {
        self.come_out_own_point(u);
        let tile = self.units[u].pos.tile();
        self.update_ceo_position(u, None, Some(tile));
    }

    /// **`Unit::come_out@00617c10`'s Oil Platform arm, past the boat's
    /// birth** (`617e83`..`617fb5`; item 5132, `docs/RECGAME.md` §35.6): a
    /// unit whose type's domain is land (`+0x218 == 0`) does not walk out of
    /// a host that `is(OILPLATFORM)`; it leaves aboard `boat`, the
    /// `current_upgrade(TRANSPORTBARGE)` [`SimComeOut`]'s `barge` leaf has
    /// just born on the platform's point.
    ///
    /// ```text
    /// same_damage(boat, unit)          the boat as damaged as the unit
    /// insert_inside(boat, unit, who)   under the unit's chain, so the
    ///                                  boat's get_inside is the platform
    /// if come_out(boat, 0) == 0:       the boat's own sea ring
    ///     remove_from_inside(unit); insert_inside(unit, boat, who)
    ///     return 0
    /// boat->die(0, −1, 0); return 1    (vslot +0x158, Object::die)
    /// ```
    ///
    /// run2246, 3465: who=6's Citizen `6/36` (TI 50, `damage` 78 of 85)
    /// leaves the Oil Platform `6/2031` (TI 422) under `Group::
    /// action_alarm`'s ejection; the Transport Freighter `6/247` (TI 322)
    /// is born, comes out at (34200, 8136) with `damage` 118, and holds it.
    ///
    /// SEAM: a squad (`uber_size > 1`) leaving a platform this way — the
    /// listing moves `this` aboard alone, and what becomes of its `o_down`
    /// figures is not read; row 132's Citizen is one figure.
    pub(crate) fn come_out_by_barge(&mut self, unit: usize, b: usize, boat: usize) -> bool {
        self.same_damage(boat, unit);
        // `Object::insert_inside(boat, unit, who)`: `remove_from_world`,
        // and the boat at the bottom of the unit's chain — here, the
        // garrison list right behind the unit.
        self.coll_remove(boat);
        self.chain_remove(boat);
        self.insert_inside(boat, Obj::Building(b));
        let k = self.buildings[b]
            .garrison
            .iter()
            .position(|&c| c == unit)
            .map_or(self.buildings[b].garrison.len(), |k| k + 1);
        self.buildings[b].garrison.insert(k, boat);
        if self.come_out(boat) {
            // `remove_from_inside(unit)`, then `insert_inside(unit, boat)`:
            // the unit's peasant count leaves the building, and the boat,
            // on the map, is no building, so the second moves none.
            self.buildings[b].garrison.retain(|&c| c != unit);
            self.track_garrison(unit, -1);
            // **The unit heads its old cell for a moment**:
            // `remove_from_inside@006480f0` ends in `add_to_world` on the
            // point the unit went in at, and `insert_inside` opens on
            // `remove_from_world`. What is left on the chain is its stale
            // words — the unit's own
            // `down_who` and the head's `up_who`, as [`Sim::
            // boat_dies_into`]'s splice leaves them. run2246's 3465:
            // `6/36` (at (32254, 9080)) reads `down_who` 6, and the
            // Citizen `6/135` that heads that cell `up_who` 6.
            //
            // **And the disc is painted there and cleared again** (item
            // 5263, `docs/RECGAME.md` §142): `remove_from_inside` writes
            // `inside_up` −1 before its `add_to_world@0064d8c0`, so
            // `UnitData::is_on_map` answers yes there and the unit's disc
            // is set round guy 0's retained point, which allocates its
            // blocks; `insert_inside` then opens on
            // `remove_from_world`, which clears the same disc. What stays
            // is that disc cleared, a bit another unit left there with it.
            // Row 103's Citizen `3/172`, in the Oil Platform `3/2026`,
            // goes aboard `3/14` on 18653 and theirs clears (816, 1253)
            // and (816, 1254) round (39182, 60167).
            let retained = self.units[unit].movement.body.pos;
            self.coll_paint(unit, retained, true);
            self.chain_add(unit);
            self.coll_paint(unit, retained, false);
            self.chain_remove(unit);
            self.remove_from_inside(unit);
            self.insert_inside(unit, Obj::Unit(boat));
            return true;
        }
        self.buildings[b].garrison.retain(|&c| c != boat);
        self.remove_from_inside(boat);
        self.die_quietly(boat);
        false
    }

    /// `CommandPackage::process_group@0094a0c0`'s push of a player's
    /// command group of buildings (`0x94a6cf`, `Groups::push_group(who, g,
    /// 1)`), before the command behind it — an eject, a build mask, a
    /// queue-up — runs (`docs/GOLDEN.md` §32, §33, §37). The group is
    /// every listed building `Group::add@00714350` takes, in the
    /// command's order: a second copy of one is `GroupData::member`'s and
    /// is dropped. Seated by [`Sim::push_buildings_group`]
    /// (`docs/PRODUCTION.md`, "The command on a selection of buildings").
    pub fn push_command_buildings(&mut self, who: crate::world::Player, list: &[usize]) {
        let mut group: Vec<usize> = Vec::with_capacity(list.len());
        for &b in list {
            if !group.contains(&b) {
                group.push(b);
            }
        }
        if !group.is_empty() {
            self.push_buildings_group(who, &group);
        }
    }

    /// The record of the building group a command has just pushed, for an
    /// action that writes it: `last_group`'s, when it lists `buildings`.
    pub(crate) fn pushed_buildings_state_mut(
        &mut self,
        who: Player,
        buildings: &[usize],
    ) -> Option<&mut crate::groups::group::GroupState> {
        let last = self.orders.last_group[who as usize];
        self.orders
            .pushed
            .iter_mut()
            .find(|p| p.who == who && p.state.pool == Some(last) && p.builds == buildings)
            .map(|p| &mut p.state)
    }

    /// The building group `who`'s pool slot `s` holds, if it holds one and
    /// no army: its record and its buildings' object numbers, as the dump's
    /// `GROUPDATA` lists them (`buildings 1`). [`Sim::pool_list`] and
    /// [`Sim::pool_state`] list units alone. For a widening.
    pub fn pool_building_group(
        &self,
        who: Player,
        s: u8,
    ) -> Option<(&crate::groups::group::GroupState, Vec<i16>)> {
        let army = self
            .ai
            .armies
            .get(who as usize)
            .is_some_and(|x| x.list.iter().any(|a| a.valid && a.group.pool == Some(s)));
        if army {
            return None;
        }
        self.orders
            .pushed
            .iter()
            .find(|p| {
                p.who == who && p.state.pool == Some(s) && p.list.is_empty() && !p.builds.is_empty()
            })
            .map(|p| {
                let o = p.builds.iter().map(|&b| self.buildings[b].index).collect();
                (&p.state, o)
            })
    }

    /// `come_out`'s **unit-host** arm: the ring around another unit.
    ///
    /// `Unit::come_out` reads its host out of `get_inside`, but at
    /// `618022`..`618044` a unit that is **not** the captain of its squad
    /// throws that host away and puts `get_captain()` (vslot `0xe4`) in its
    /// place, together with its own `who`. The host then chooses the arm:
    /// `0x1c` on the host's vtable is `1` for a `Build` and `0` for a
    /// `Unit`, so a squad member leaving a building takes the very arm a
    /// passenger leaving a boat does — centre, bearing and inner radius all
    /// the **captain's** (`61845c`..`618483`):
    ///
    /// - centre: the host's position, which for a member is where the
    ///   captain has *just* been placed by the ring around the trainer;
    /// - bearing: the host's `angle` (`+0x50`), [`Movement::heading`] here,
    ///   and for a freshly trained squad that is still `Angle::INITIAL`;
    /// - `[block_radius, block_radius + UNIT_DISEMBARK_DISTANCE]`, the
    ///   **host's** `+0x240`, with the sweep's own `(max − min) / 8` step.
    ///
    /// Only the fallback arm is the leaving unit's own: `618490` reads
    /// `0x240` off `this`, so a `block_radius == 0` type sweeps `FILTER_ALL`,
    /// then the doubled ring, then the host's own point and never fails,
    /// while a non-zero one sweeps `FILTER_NOT_ME`, then the same ring with
    /// collision off, and **refuses** — the unit stays inside.
    ///
    /// run76 pins every term of it at once (`docs/CITIES.md` §6.5.1): the
    /// AI's three Archers are born of Barracks `1/2016` at `(45120, 25728)`,
    /// the captain `1/27` lands on the trainer's ring at `(45144, 26424)`,
    /// and from *there* the ring is `[48, 624]` step `72` swept from
    /// `Angle::INITIAL`. `1/28` is the sweep's 37th candidate,
    /// `(45144, 26568)` — the first one the captain's own body does not
    /// block — and `1/29` its 63rd, `(45288, 26520)`, the first that clears
    /// both. Neither is a candidate of the *trainer's* ring at all.
    pub(crate) fn come_out_unit_host_spot(
        &mut self,
        unit: usize,
        host: usize,
    ) -> Option<crate::Pos> {
        // The steps' unit-host arm (item 3362): `hostx, hosty` ringed from
        // the host's `block_radius` out `UNIT_DISEMBARK_DISTANCE`, its heading
        // the sweep's bearing.
        crate::units::come_out_view::SimComeOut::unit_host(self, unit, host).run()
    }

    /// The rest of `Unit::come_out` for one unit: out of the building, onto
    /// the spot, into both collision indices and the vision map.
    ///
    /// `set_new_location` moves the unit and keeps its own `+0x50`: **the
    /// unit keeps the heading it went in with** (run208's chariot comes out
    /// on 902 with the heading of its last step on 698), and its figures
    /// are snapped to it (item 4751). A member is given its captain's
    /// (`angle`).
    ///
    /// `turn` is a member's `Unit::set_angle@00605400(host->angle)`,
    /// whose `reversing` test flips the figure's mirror on a turn past 90°
    /// (run312's `0/12` and `0/13` on 856, turned from `Unit::init`'s
    /// angle to their captain's north-west one); the captain's own angle
    /// from a gather point is a bare store at `+0x50` (`6182e3`) and flips
    /// nothing.
    fn come_out_place(
        &mut self,
        f: usize,
        spot: crate::Pos,
        angle: Option<crate::movement::Angle>,
        turn: bool,
    ) {
        self.remove_from_inside(f);
        let u = &mut self.units[f];
        // Guy 0's retained point: where the figure stood when it went in,
        // or where `Unit::init` seated it, since nothing moves it inside.
        let retained = u.movement.body.pos;
        let flip = turn
            && angle.is_some_and(|a| {
                crate::groups::group::reversing(crate::movement::Angle(
                    a.0.wrapping_sub(u.movement.heading.0),
                ))
            });
        u.on_map = true;
        u.pos = spot;
        // **The unit's `z` is the ground at the spot** (item 4684,
        // `docs/RECGAME.md` §13.5): `Unit::come_out@00617c10:510`–`:513`
        // stores `find_tcoord_z` of the spot's tile into `+0xc` before
        // `remove_from_inside`, and `:518`'s `set_new_location(spot, 1, 1)`
        // finds the point already stored and falls to `LAB_005f9033`, which
        // writes it again. A height a terraform held while the unit was
        // inside ([`Sim::wall_init_z`]) does not come out with it: run1797's
        // Citizen `2/3`, held at 661 in `2/2018`, out on 3613 at (19320,
        // 29496), where the ground reads 770.
        u.z_held = None;
        // **Every figure is snapped to the unit's angle** (item 4751,
        // `docs/RECGAME.md` §14.4): `set_new_location(spot, 1, 1)`'s
        // `param_4` reaches `Guy::set_angle(guy, +0x50, 1)@005d9010` on each
        // squad figure (`005f8d20:156`, `:206`), which writes `angle`,
        // `last_angle` and `des_angle` (`+0x18`, `+0x1c`, `+0x64`) all to the
        // unit's heading. A unit that went in mid-turn comes out facing its
        // heading: run1846's General `1/101` (TI 54), in `1/2011` on 4380
        // facing 1757755093 with heading 2110717952, out on 4384 facing
        // 2110717952 in the original.
        let (heading, facing, frame_facing, des_angle) = match angle {
            Some(a) => (a, a, a, u.movement.des_angle),
            None => (
                u.movement.heading,
                u.movement.heading,
                u.movement.heading,
                u.movement.des_angle,
            ),
        };
        // The body's two speeds stand through the snap: `set_new_location
        // (·, ·, 1, 1)` moves the guys and writes neither, so a unit that
        // walked in comes out with the average it froze at the door
        // (run430's `0/5` on 902: 15 inside, 11 after one frame out —
        // item 1167).
        let body = crate::movement::Body {
            pos: spot,
            ..u.movement.body
        };
        u.movement = crate::Movement {
            speed: u.movement.speed,
            turning: u.movement.turning,
            heading,
            facing,
            frame_facing,
            turned: u.movement.turned,
            des_angle,
            mirror: u.movement.mirror != flip,
            body,
            ..crate::Movement::at(spot)
        };
        // `Object::add_to_world` (`remove_from_inside`'s, at `6186a7`):
        // both collision indices (`docs/COLLISION.md` §2, §3) — and **no
        // disc**. Every inside arm of `Unit::come_out@00617c10` stores the
        // spot into `+0x10`/`+0x14` (`618667`, `618675`) before
        // `set_new_location(spot, 1, 1)` at `6186bc`, so the half-cell test
        // that gates its `update_seen` (`005f8d20`, vslot `+0x174`) sees no
        // change; a trained unit's disc is the one `Unit::init` wrote at
        // its trainer's snapped centre ([`Sim::add_unit`]). Only the
        // gather point's re-placement of a captain (`619381`, `619c08`,
        // `619f86`) moves it off the first spot, and that lights the whole
        // disc from its own call, when the half-cell changes
        // ([`Sim::gather_reseat`], `docs/VISION.md` §6). The battery's
        // Aztec Horse Archer `1/45`, out on 8655 at (44184, 19704) with no
        // gather point, lit fog (117, 55) and (119, 53) here and not in
        // run989c (item 3361); the sample's person's three type-107s out
        // of their trainer on 1715 with a gather point lit nine cells round
        // (74, 39) here and not in run1710 (item 4424).
        // **An aircraft's figure takes the ground at the spot** — the tail
        // after `set_new_location` (`00617c10`, `6186c1`..): for a type of
        // domain 2, `Guy::update_z(guy 0)` writes `z` (`+0x14`) from
        // `find_data_z` of its point, and a helicopter (`+0x2b4 & 0x20`)
        // then stores `z + 500` into both `z` and `last_z` (`+0x70`). A
        // fixed-wing figure's `last_z` is `set_new_location`'s `param_3`
        // copy, the `z` it held before (item 4428, `docs/CHECKSUM.md`
        // §23.9): a missile leaves its silo at the ground, not at 0, and
        // run1164's Mustang `1/140` inherits the 398 its number's dead
        // missile reached.
        if self.unit_domain_of(f) == Domain::Air {
            let ground = self.ground_z(spot);
            let heli = self.is_helicopter(f);
            let af = &mut self.units[f].airframe;
            af.last_z = af.z;
            af.z = ground;
            if heli {
                af.z += 500;
                af.last_z = af.z;
            }
        }
        // **The disc is painted where the figure stood inside, then moved**
        // (item 4456, `docs/COLLISION.md` §25): `remove_from_inside`'s
        // `add_to_world` (`00617c10:514`) paints each guy's disc at its
        // `+0xc`/`+0x10`, which still hold the point it went in at, and
        // `:518`'s `set_new_location(spot, 1, 1)` reaches
        // `CollCheck::move_unit(old, spot)`. The old footprint's block is
        // allocated and its bits cleared again in one frame: the sample's
        // Inca Citizen `4/4`, in at (10152, 10104), out on 3878 at (10488,
        // 10968), leaves cell 793 an empty block in run1724's world line.
        self.coll_come_out(f, retained);
        self.chain_add(f);
        // **A CEO coming out enters its city** (item 4519): `00617c10:519`–
        // `524`, `update_ceo_position(-1, the spot's tile)` for the CEO bit.
        self.update_ceo_position(f, None, Some(spot.tile()));
        // **And the crew comes out with it.** The original places the
        // unit with `set_new_location(·, ·, 1, 1)` (`00617c10:518`),
        // whose snap flag reaches `Guy::set_new_location(guy 0, spot,
        // 1)` and *puts* every tracked figure on its rotated offset
        // (`docs/MOVEMENT.md`, "Who writes it, and when"). Without it
        // a trained figure keeps the seat `Unit::init` gave it at the
        // trainer's own centre and stands there for the rest of its
        // life: run67's block 6572 has the second Merchant's figure
        // 696 units from where this crate left it.
        let facing = self.units[f].movement.facing;
        self.crew_des(f, spot, facing, true);
        // **And every figure's `last` is its new point** (item 4449): the
        // same `set_new_location(spot, 1, 1)` (`00617c10:518`) hands each
        // figure to `Guy::set_new_location(…, 1)`, whose `param_3` copies
        // the point into `last_x`/`last_y` and the new `z` into `last_z`
        // (`005d86f0:66–70`), and `param_4`'s `Guy::set_angle(…, 1)` writes
        // `last_angle` beside `angle` on guy 0. A unit that went in walking
        // came out with `last` on the door it entered by: the sample's Inca
        // Citizen `4/4` out of its building on 3878 at (10488, 10968),
        // `last` ours (10152, 10104, 332), theirs (10488, 10968, 304),
        // run1724.
        self.guys_last_on_point(f);
        // Guy 0's snap recurses into its crew (`Guy::set_angle@005d9010:33`,
        // `set_angle(crew, a, 1)`), so a trackless crew figure's `last_angle`
        // is the heading too; a tracked one's is [`Sim::crew_des`]'s snap.
        // run1846's General `1/101` on 4384, its crew figure: ours
        // 1757755093, theirs 2110717952 (item 4751).
        let facing = self.units[f].movement.facing;
        for g in &mut self.units[f].guys {
            if g.follow.is_none() {
                g.last = g.last.map(|(at, _)| (at, facing));
            }
        }
    }

    /// `Object::eject_contents` on a building: deferred — one squad a frame
    /// from the head, through [`Sim::process_ejection`] — unless it is a
    /// hangar.
    ///
    /// **A hangar ejects at once** (item 4873, ledger A-8): the deferral
    /// (`0064cd20:58`–`:66`, `+0x60 |= 0x4000` and return) asks
    /// `can_carry(AIR) == 0`, so an Airbase or a Missile Silo falls to the
    /// chain walk ([`Sim::eject_hangar_now`]). run1853's packet (logger
    /// frame 5182): `Build::swap_team(2)` on who=1's Airbase `1/2011` (TI
    /// 447) calls `eject_contents(1, −1, 0, 1)` and then `Unit::come_out`
    /// on the MiG `1/36` (TI 299) inside, before `Wall::swap_team`.
    pub fn eject_contents(&mut self, b: usize, kill_if_stuck: bool) {
        let site = &self.buildings[b];
        if site.ty.is_some_and(|ty| self.is_hangar(ty)) {
            self.eject_hangar_now(b, kill_if_stuck);
            return;
        }
        let deferred = site.alive && site.index < crate::WALL_BASE;
        if deferred || !site.garrison.is_empty() {
            self.buildings[b].eject_pending = true;
        }
    }

    /// `Object::eject_contents(kill, −1, 0, 1)@0064cd20`'s chain walk on a
    /// hangar: the head of the garrison, again after every squad. The
    /// `param_4` arm clears the captain's orders and partial path
    /// (`:115`); `come_out(p, 0)`; one that comes out of an Airbase
    /// (`this->is(0x1bf)`, `:196`) takes `add_strafe_order(−1, −1, −1,
    /// −1, 1, QUEUE_NEW, 0)`. A refused `come_out` ends the walk unless
    /// `kill`, when the squad dies inside (`:218`, vslot `+0x158`).
    pub(crate) fn eject_hangar_now(&mut self, b: usize, kill: bool) {
        let airbase = self.buildings[b].ty.is_some_and(|t| {
            self.tables.build_types[t].ident == crate::cities::build::Ident::Airbase
        });
        for _ in 0..self.units.len() {
            let Some(&head) = self.buildings[b].garrison.first() else {
                break;
            };
            let captain = self.captain_of(head);
            self.units[captain].path.clear();
            self.close_orders(captain);
            self.clear_partial_path(captain);
            self.update_action(captain);
            if self.come_out(captain) {
                if airbase {
                    self.add_strafe_order(
                        captain,
                        None,
                        None,
                        true,
                        crate::orders::QueuePos::New,
                        false,
                    );
                }
                continue;
            }
            if !kill {
                break;
            }
            self.leave_garrison_dead(b, captain);
            self.die_uber_quietly(captain, None);
        }
    }

    /// `Object::kill_contents@00645550` on a building (item 4873, ledger
    /// A-8): while the chain has a head, `Unit::come_out(head, 0)` and then
    /// `Unit::die_uber(head, 0)` ([`Sim::die_uber_quietly`]). A squad whose
    /// `come_out` refuses dies inside, and leaves the list as it dies.
    pub(crate) fn kill_garrison(&mut self, b: usize) {
        for _ in 0..self.units.len() {
            let Some(&head) = self.buildings[b].garrison.first() else {
                break;
            };
            let captain = self.captain_of(head);
            if !self.come_out(captain) {
                self.leave_garrison_dead(b, captain);
            }
            self.die_uber_quietly(captain, None);
        }
    }

    /// A squad that dies inside `b` leaves its list and its seat count,
    /// as `Object::close`'s `remove_from_inside` takes a dead figure off
    /// the chain. Its figures keep `inside` into the close, whose off-map
    /// arm paints and clears each one's disc (item 4944,
    /// [`Sim::close_supply_in`]).
    fn leave_garrison_dead(&mut self, b: usize, captain: usize) {
        self.buildings[b].garrison.retain(|&c| c != captain);
        self.track_garrison(captain, -1);
    }

    /// `Build::process_ejection`: the head squad out, FIFO; a dead building
    /// keeps its slot while it empties.
    pub fn process_ejection(&mut self, b: usize) {
        let Some(&head) = self.buildings[b].garrison.first() else {
            self.buildings[b].eject_pending = false;
            return;
        };
        self.come_out(head);
        if !self.buildings[b].alive {
            self.buildings[b].hold_frames += 1;
        }
    }

    /// The `inside_up ≥ 0` branch of `Unit::process_healing`: the garrison
    /// heal. Runs for every unit, every frame; does something only for a
    /// damaged captain inside a building that heals its kind.
    pub(crate) fn garrison_heal(&mut self, i: usize, frame: i64) {
        let u = &self.units[i];
        let Some(b) = u.inside else {
            return;
        };
        if !u.alive() || self.captain_of(i) != i || matches!(u.kind.domain, Domain::Air) {
            return;
        }
        // `UnitData::has_damage(this, 1)` (`005e0670:34`): a dead figure
        // still linked counts, which is what regrows it (item 3993).
        if !self.has_damage(i) {
            return;
        }
        let u = &self.units[i];
        let bd = &self.buildings[b];
        let Some(bty) = bd.ty else {
            return;
        };
        let owner = u.owner as usize;
        let n = &self.cities.nation[owner];
        let level = self.heal_level(u.owner);
        let mut period = self.tables.tuning.unit_heal_rate[level];
        if self.tables.build_types[bty].ident == Ident::RedFort || n.red_fort {
            period = period * 100 / (self.tables.tuning.red_fort_heal + 100);
        }
        if matches!(u.kind.domain, Domain::Sea) && build::is_dock(&self.tables.build_types, bty) {
            period = (2 * period + 2) / 3;
        }
        let period = i64::from(period.max(1));
        if (i64::from(u.index) + frame) % period != 0 {
            return;
        }
        let types = &self.tables.build_types;
        let trained =
            u.ty.and_then(|t| self.tables.unit_types[t].garrison.trained_at)
                .is_some_and(|w| build::is(types, bty, types[w].ident));
        let eligible = trained
            || build::is_city(types, bty)
            || build::is_fort(types, bty)
            || build::is_tower(types, bty);
        if !eligible {
            return;
        }
        // `repair_damage(1, 1, 1)` (`005e08c5`): one point, down the chain
        // from the captain.
        self.repair_unit_damage(i, 1);
        // `LAB_005e08c5`: the garrison heal clears the slay mark whatever
        // the damage (item 4637, [`crate::Unit::slay_marked`]).
        self.units[i].slay_marked = false;
        self.mark_healed(i, period);
    }

    /// The garrison's contribution to a tower's arrows —
    /// `count_inside(GARRISON_ARROWS)`: `attack / 10` per garrisoned captain
    /// that is FOOT and not siege, halved for a melee one; **a militia
    /// counts a third of its line's attack**. `docs/COMBAT.md` §8.6.
    ///
    /// **The militia arm** (item 4535, `docs/RECGAME.md` §7):
    /// `ObjectData::count_inside@0064dda0`'s `COUNT_GARRISON_ARROWS` case
    /// takes a figure that is a worker (`is_worker`) whose owner
    /// `has_tech` its tribe's militia — `MILITIA` when `tribe_can_type`
    /// allows it, else the type's slot `+0x68`, the tribe's graft — or one
    /// that `is(MILITIA)`, and adds `(attack / 10 + 2) / 3` of the
    /// **building owner's** `current_upgrade(MILITIA)` type (its `+0x1e8`)
    /// in place of the figure's own attack. The 2017 sample's Village
    /// `0/2000` held five of its owner's Citizens on 5999: ours counted
    /// `(4 + 1) / 2` each, 10, and reloaded in 30; theirs counted the
    /// militia's third and reloaded in 15 (`recharging` 30|15 on 6000).
    pub(crate) fn garrison_attack_sum(&self, b: usize) -> i32 {
        let owner = self.buildings[b].owner as usize;
        let mut sum = 0;
        for &c in &self.buildings[b].garrison {
            let u = &self.units[c];
            if !u.alive() || u.kind.siege {
                continue;
            }
            let p = self.profile(Obj::Unit(c));
            // FOOT is obj_masks letter `F`, bit 5.
            if p.obj_masks & 0x20 == 0 {
                continue;
            }
            if self.garrisons_as_militia(c) {
                sum += (self.militia_upgrade_attack(owner) / 10 + 2) / 3;
                continue;
            }
            let a = self.attack_of(Obj::Unit(c)) / 10;
            sum += if p.max_range == 0 { (a + 1) / 2 } else { a };
        }
        sum
    }

    /// Whether a garrisoned figure counts as militia in
    /// [`Sim::garrison_attack_sum`]: a worker whose owner has its tribe's
    /// militia (`get_graft(MILITIA)`: `MILITIA` itself when the tribe can
    /// make it, else the tribe's graft), or a unit of the `MILITIA` line.
    fn garrisons_as_militia(&self, c: usize) -> bool {
        const MILITIA: crate::tech::TypeId = crate::spells::cast::MILITIA as crate::tech::TypeId;
        let who = self.units[c].owner as usize;
        if self.is_worker(c) {
            let tree = &self.tables.tech_tree;
            let setup = &self.tables.setup;
            let p = &self.tech[who];
            if tree.types.get(MILITIA).is_some() {
                let t = tree.get_graft(setup, p, Some(MILITIA)).unwrap_or(MILITIA);
                if tree.has_tech(setup, p, t) {
                    return true;
                }
            }
        }
        self.unit_is_index(c, MILITIA as i32)
    }

    /// `unittypes[current_upgrade(MILITIA)] +0x1e8` for player `who`: the
    /// base attack, in tenths, of the newest type of its militia line.
    fn militia_upgrade_attack(&self, who: usize) -> i32 {
        const MILITIA: crate::tech::TypeId = crate::spells::cast::MILITIA as crate::tech::TypeId;
        let tree = &self.tables.tech_tree;
        if tree.types.get(MILITIA).is_none() {
            return 0;
        }
        let up = tree.current_upgrade(&self.tables.setup, &self.tech[who], MILITIA);
        self.unit_rec_of_index(up as i32)
            .map_or(0, |r| self.tables.unit_types[r].combat.attack)
    }

    /// Whether a building type is a hangar — `can_carry(AIR)`.
    pub fn is_hangar(&self, ty: usize) -> bool {
        matches!(
            self.tables.build_types[ty].ident,
            Ident::Airbase | Ident::MissileSilo
        )
    }

    /// A building's garrison-related flags, for tests: whether it needs a
    /// city and its limit.
    pub fn needs_city(&self, ty: usize) -> bool {
        !self.tables.build_types[ty].has(flags::NO_CITY)
    }
}

/// One tile, in position units — the exit ring is measured in these.
pub const TILE: i32 = UNITS_PER_TILE;

/// A player index, re-exported for the garrison tests.
pub type Who = Player;

/// `ObjectData::num_inside@00646d50`'s count over the figures inside, in
/// the order the original walks them: nothing when the building is not on
/// the map (slot `+0xbc`, asked once, first); else each figure that is a
/// captain (`+0xe8`) counts 1 when `squads` (the argument non-zero),
/// otherwise only a unit (`+0x18`) counts — 1 for a government patriot
/// (`is_gov_hero`, `+0xc8`), 0 for a decoy (`unit_masks & 1`), else its
/// type's `control_cost` (`+0x2f0`). Each question is asked only where the
/// original asks it, so a test can answer them in call order.
#[allow(clippy::too_many_arguments)]
pub(crate) fn inside_count<T>(
    on_map: impl FnOnce() -> bool,
    squads: bool,
    figures: impl IntoIterator<Item = T>,
    mut captain: impl FnMut(&T) -> bool,
    mut unit: impl FnMut(&T) -> bool,
    mut gov_hero: impl FnMut(&T) -> bool,
    mut decoy: impl FnMut(&T) -> bool,
    mut control_cost: impl FnMut(&T) -> i32,
) -> i32 {
    if !on_map() {
        return 0;
    }
    let mut n = 0i32;
    for f in figures {
        if !captain(&f) {
            continue;
        }
        if squads {
            n = n.wrapping_add(1);
        } else if unit(&f) {
            n = n.wrapping_add(if gov_hero(&f) {
                1
            } else if decoy(&f) {
                0
            } else {
                control_cost(&f)
            });
        }
    }
    n
}
