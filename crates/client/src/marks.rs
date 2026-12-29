//! **An order's mark** (item 5717, `docs/CLIENT_INPUT.md` §32.10.6): what a
//! press shows of the order it gave or was refused.
//!
//! `Console::ping_target@007cb870` keeps one object, a colour and the wall
//! clock, and `Console::is_target@007cbb90` answers the two `draw_underlays`:
//! lit, dark, or none of it. A flashing object draws its own circles or
//! rectangle in the flash's colour while lit, and nothing while dark, its
//! selection's neither. `Console::ping_dest@007cb3d0` marks the ground on the
//! minimap alone, and forgets the object. The flags under Shift are
//! `UnitOut::draw_orders@006075f0`'s.

use rondata::commands::Command;
use rondata::recgame::Order;
use sim::observe::ObjId;

use crate::input::{Event, OPTION_AIRSTRIKE};

/// The flash's last millisecond, its period, and how much of one is lit.
const LAST_MS: u64 = 1_500;
const PERIOD_MS: u64 = 500;
const LIT_MS: u64 = 333;

/// The original's `GREEN` and `RED`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Colour {
    Green,
    Red,
}

impl Colour {
    pub fn rgb(self) -> [f32; 3] {
        match self {
            Self::Green => [0.0, 1.0, 0.0],
            Self::Red => [1.0, 0.0, 0.0],
        }
    }
}

/// `add_event`'s kind for the ground of an order, and of an attack's.
pub const WAYPOINT: i32 = -3;
pub const ATTACK_WAYPOINT: i32 = -2;
/// Its kind for what the minimap's own press marks, white.
pub const EVENT: i32 = -1;

/// What one press marks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Object(ObjId, Colour),
    /// A point and [`WAYPOINT`] or [`ATTACK_WAYPOINT`].
    Ground((i32, i32), i32),
    /// A point the minimap's own press marks (`WorldMap::on_right_up
    /// @008c7050`, item 5756): the flash that stands is left.
    Event((i32, i32)),
}

/// `is_target`'s answer for an object.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Is {
    /// 0: the object draws what its selection does.
    Not,
    /// 1: nothing.
    Dark,
    /// 2: its circles or rectangle in this colour.
    Lit(Colour),
}

/// The console's `target_o`, `target_who`, `target_color` and
/// `target_stamp`, and the wall clock it is asked at.
#[derive(Clone, Copy, Debug, Default)]
pub struct Flash {
    on: Option<(ObjId, Colour, u64)>,
    pub now: u64,
}

impl Flash {
    pub fn press(&mut self, id: ObjId, colour: Colour) {
        self.on = Some((id, colour, self.now));
    }

    pub fn clear(&mut self) {
        self.on = None;
    }

    pub fn is(&self, id: ObjId) -> Is {
        match self.on {
            Some((on, colour, since)) if on == id => match self.now.saturating_sub(since) {
                ms if ms > LAST_MS => Is::Not,
                ms if ms % PERIOD_MS < LIT_MS => Is::Lit(colour),
                _ => Is::Dark,
            },
            _ => Is::Not,
        }
    }

    /// The object lit now.
    pub fn lit(&self) -> Option<(ObjId, Colour)> {
        let (id, ..) = self.on?;
        match self.is(id) {
            Is::Lit(colour) => Some((id, colour)),
            _ => None,
        }
    }
}

/// **The mark of an order a press gave**: its last command that names an
/// object, green, or a point. `pick` is the option armed at the press and
/// `casting` whether a craft was: `picked_spot`'s spell arm marks nothing.
/// The minimap's right press marks an attack-move alone here; a trade's cities
/// are its arm's own ([`Mark::Event`]). A key's order marks nothing.
pub fn of(order: &Order, ev: Event, pick: Option<i32>, casting: bool) -> Option<Mark> {
    let map = matches!(ev, Event::MapRightPress { .. });
    let pressed = matches!(
        ev,
        Event::Press { .. }
            | Event::Click { .. }
            | Event::RightPress { .. }
            | Event::RightDrag { .. }
            | Event::MapPick { .. }
    );
    if casting || !(pressed || map) {
        return None;
    }
    let who = order.2.iter().find_map(|c| match c {
        Command::Group { who, .. } => Some(i32::from(*who)),
        _ => None,
    });
    let object = |o: i32, who: i32| {
        let id = ObjId {
            who: u8::try_from(who).ok()?,
            o: i16::try_from(o).ok().filter(|&o| o >= 0)?,
        };
        Some(Mark::Object(id, Colour::Green))
    };
    let ground = |x, y, kind| Some(Mark::Ground((x, y), kind));
    let mark = order.2.iter().rev().find_map(|c| match *c {
        Command::Attack { ox, whom, .. }
        | Command::SiegeAttack { ox, whom, .. }
        | Command::Follow { ox, whom, .. }
        | Command::Guard { ox, whom, .. }
        | Command::SwarmAround { ox, whom, .. }
        | Command::Garrison { ox, whom, .. }
        | Command::Flight { ox, whom, .. }
        | Command::Spell { ox, whom, .. } => object(ox, whom),
        Command::Gather { ox, .. } => object(ox, who?),
        // `Console::on_right_up` marks the first end, then the second.
        Command::Trade {
            ox,
            whom,
            oxx,
            whose,
            ..
        } => object(oxx, whose).or_else(|| object(ox, whom)),
        Command::GatherPoint {
            x, y, action: 3, ..
        } => object(x, y),
        Command::MoveTo {
            to_x, to_y, orders, ..
        } if orders as u8 == sim::ids::order::ATTACK_TO => ground(to_x, to_y, ATTACK_WAYPOINT),
        Command::AttackGround { to_x, to_y, .. } => ground(to_x, to_y, ATTACK_WAYPOINT),
        Command::LaunchPatrol { to_x, to_y, .. } if pick == Some(OPTION_AIRSTRIKE) => {
            ground(to_x, to_y, ATTACK_WAYPOINT)
        }
        Command::MoveTo { to_x, to_y, .. }
        | Command::Patrol { to_x, to_y, .. }
        | Command::LaunchPatrol { to_x, to_y, .. } => ground(to_x, to_y, WAYPOINT),
        _ => None,
    })?;
    (!map || matches!(mark, Mark::Ground(_, ATTACK_WAYPOINT))).then_some(mark)
}

/// **The points a selected unit's flags stand at** (`UnitOut::draw_orders
/// @006075f0`, item 5717): every order of the move family's destination and
/// every point of a patrol's, in the list's order, where the unit's own side
/// sees the ground now. The seat's own units alone. The original stops at 31
/// ahead of the last order (§32.10.6, the ledger's A-27); ours does not.
pub fn flags(input: &crate::input::Input, sim: &sim::Sim) -> Vec<(ObjId, sim::Pos)> {
    use sim::orders::Body;
    let seat = input.player;
    let own = input.selection.iter().filter(|id| id.who == seat);
    let mut out = Vec::new();
    for &id in own {
        let Some(u) = sim.unit_by_o(id.who, id.o) else {
            continue;
        };
        for order in &sim.units[u].orders {
            match &order.body {
                Body::Move(m) => out.push((id, m.dest)),
                Body::Patrol(p) => out.extend(p.live().iter().map(|&at| (id, at))),
                Body::AirPatrol(p) => out.extend(p.live().iter().map(|&at| (id, at))),
                _ => {}
            }
        }
    }
    let seen = |at: sim::Pos| {
        let bits = sim.world.seen(at.x / FOG, at.y / FOG);
        let eyes = |b: u8| (0..8).any(|p| b & 1 << p != 0 && (p == seat || sim.is_ally(seat, p)));
        input.sees_all() || bits.is_none_or(eyes)
    };
    out.retain(|&(_, at)| seen(at));
    out
}

/// A fog cell's side, in world units.
const FOG: i32 = 384;

/// **The flags drawn**, in the seat's neon. Ours: a pole and a pennant for
/// each, where `draw_dest_preview@00607300` stands a waving flag model for
/// the group's leader and a textured square for the others.
pub fn paint_flags(
    p: &mut crate::overlay::Painter,
    input: &crate::input::Input,
    sim: &sim::Sim,
    terrain: &sim::observe::TerrainScene,
    project: &dyn Fn(i32, i32, i32) -> Option<(i32, i32)>,
) {
    let neon = crate::minimap::pings::NEON.get(usize::from(input.player));
    let colour = neon.map_or([1.0; 3], |c| c.map(|v| f32::from(v) / 255.0));
    for (_, at) in flags(input, sim) {
        let z = crate::playfeel::terrain_height(terrain, at.x, at.y);
        if let Some((x, y)) = project(at.x, at.y, z) {
            p.line((x, y), (x, y - 24), 2, colour);
            p.line((x, y - 24), (x + 14, y - 19), 2, colour);
            p.line((x + 14, y - 19), (x, y - 14), 2, colour);
        }
    }
}
