//! Item 5717 (`docs/CLIENT_INPUT.md` §32.10.6): what each press marks, held
//! to the original's own run on run2393's packet, seat 4 beside its ally 6
//! and its enemy 2 (`~/Library/Caches/attrition/pass-1242/runner-7/ping.tsv`),
//! the packet's types placed on the stage.
use super::allied::beside;
use super::map_pick::{drawn, select};
use super::*;
use crate::input::{
    OPTION_ATTACK_TO as ATTACK, OPTION_MOVE_TO as GO, OPTION_PATROL as PATROL,
    OPTION_REPAIR as REPAIR,
};
use crate::marks::{ATTACK_WAYPOINT, Colour, WAYPOINT};
use sim::world::Owner;

const ARCHERS: i32 = 0xab;
const CAMP: i32 = 0x1a2;
const TOWER: i32 = 0x1b7;
/// Two cells, past the pick's radius.
const APART: i32 = 1536;

/// What the press falls on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum On {
    /// The seat's building, and slot 1's.
    Mine,
    Theirs,
    /// The seat's Archers beside the selected, and slot 1's unit.
    Own,
    Foe,
    Ground,
}
use On::*;

#[derive(Clone, Copy, Debug, PartialEq)]
enum By {
    Right,
    Pick(i32),
    Garrison,
}
use By::*;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shows {
    Flash(Colour),
    /// The minimap's, of this kind, and nothing in the world.
    Waypoint(i32),
    Nothing,
}
use Shows::*;

/// The building's state: a camp or a Tower, damaged, finished, on slot 2's
/// land.
#[derive(Clone, Copy, Debug)]
struct State {
    camp: bool,
    damaged: bool,
    done: bool,
    foreign: bool,
}
const WHOLE: State = State {
    camp: false,
    damaged: false,
    done: true,
    foreign: false,
};
const DAMAGED: State = State {
    damaged: true,
    ..WHOLE
};
const FOREIGN: State = State {
    foreign: true,
    ..DAMAGED
};
const SITE: State = State {
    done: false,
    ..WHOLE
};
const FULL: State = State {
    camp: true,
    ..WHOLE
};

/// `(the run's name, a Citizen or Archers, the relation to slot 1, the
/// building, the press, on, what it shows)`.
type Row = (&'static str, bool, u8, State, By, On, Shows);
const WAR: u8 = 0;
const PEACE: u8 = 1;
const ALLY: u8 = 2;
const GREEN: Shows = Flash(Colour::Green);
const RED: Shows = Flash(Colour::Red);
const MOVED: Shows = Waypoint(WAYPOINT);

/// `ping.tsv`'s 19 presses.
#[rustfmt::skip]
const PRESSES: [Row; 19] = [
    ("own Tower damaged", true, ALLY, DAMAGED, Right, Mine, GREEN),
    ("the same on an enemy's land", true, ALLY, FOREIGN, Right, Mine, GREEN),
    ("the pick, ally Tower damaged", true, ALLY, DAMAGED, Pick(REPAIR), Theirs, GREEN),
    ("the pick, on an enemy's land", true, ALLY, FOREIGN, Pick(REPAIR), Theirs, GREEN),
    ("the pick, nothing to repair", true, ALLY, WHOLE, Pick(REPAIR), Theirs, Nothing),
    ("own site", true, ALLY, SITE, Right, Mine, GREEN),
    ("own gatherer, full", true, ALLY, FULL, Right, Mine, RED),
    ("the ground", false, ALLY, WHOLE, Right, Ground, MOVED),
    ("an enemy unit, unseen", false, WAR, WHOLE, Right, Foe, RED),
    ("an enemy Tower", false, WAR, WHOLE, Right, Theirs, GREEN),
    ("a unit at peace", false, PEACE, WHOLE, Right, Foe, RED),
    ("an ally unit", false, ALLY, WHOLE, Right, Foe, GREEN),
    ("own unit", false, ALLY, WHOLE, Right, Own, GREEN),
    ("own Tower whole", false, ALLY, WHOLE, Right, Mine, MOVED),
    ("the garrison pick, own Tower", false, ALLY, WHOLE, Garrison, Mine, GREEN),
    ("the attack pick, an enemy unit, unseen", false, WAR, WHOLE, Pick(ATTACK), Foe, RED),
    ("the attack pick, the ground", false, ALLY, WHOLE, Pick(ATTACK), Ground,
        Waypoint(ATTACK_WAYPOINT)),
    ("the move pick, the ground", false, ALLY, WHOLE, Pick(GO), Ground, MOVED),
    ("the patrol pick, the ground", false, ALLY, WHOLE, Pick(PATROL), Ground, MOVED),
];

/// The stage, slot 1's unit, the two buildings, and the seat's two Archers.
struct Set {
    s: Stage,
    foe: ObjId,
    theirs: ObjId,
    mine: ObjId,
    archers: [ObjId; 2],
}

fn set() -> Option<Set> {
    let (mut s, foe, theirs) = beside()?;
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let mut at = sim.buildings[sim.building_by_o(1, theirs.o).expect("theirs")].pos;
    at.x -= APART;
    let b = sim.add_building(0, at, 0);
    let mine = ObjId {
        who: 0,
        o: sim.buildings[b].index,
    };
    for words in [&mut sim.leaders.at_war, &mut sim.leaders.allied] {
        words.resize(3, vec![]);
        words.iter_mut().for_each(|w| w.resize(3, false));
    }
    let from = sim.units[0].pos;
    let archers = [0, APART].map(|off| {
        let at = sim::Pos::new(from.x - off, from.y);
        let u = sim.init_unit(0, (ARCHERS - UNIT0) as usize, at);
        ObjId {
            who: 0,
            o: sim.units[u].index,
        }
    });
    Some(Set {
        s,
        foe,
        theirs,
        mine,
        archers,
    })
}

impl Set {
    fn pos(&self, on: On) -> sim::Pos {
        let sim = self.s.d.app.world.runner.sim();
        let building = |id: ObjId| sim.buildings[sim.building_by_o(id.who, id.o).unwrap()].pos;
        let unit = |id: ObjId| sim.units[sim.unit_by_o(id.who, id.o).unwrap()].pos;
        match on {
            Mine => building(self.mine),
            Theirs => building(self.theirs),
            Own => unit(self.archers[1]),
            Foe => unit(self.foe),
            // Clear of both buildings.
            Ground => {
                let mut p = building(self.theirs);
                p.y += APART;
                p
            }
        }
    }

    fn id(&self, on: On) -> Option<ObjId> {
        match on {
            Mine => Some(self.mine),
            Theirs => Some(self.theirs),
            Own => Some(self.archers[1]),
            Foe => Some(self.foe),
            Ground => None,
        }
    }

    fn pose(&mut self, citizen: bool, relation: u8, is: State) {
        select(&mut self.s, 1, self.foe);
        if !citizen {
            self.s.d.app.input.selection = vec![self.archers[0]];
        }
        // Under the reveal, slot 1's unit in nobody's sight.
        self.s.d.app.world.fog = None;
        self.s.d.app.read_reveal();
        let sim = self.s.d.app.world.runner.sim_mut_for_a_test();
        for (a, b) in [(0, 1), (1, 0)] {
            sim.leaders.at_war[a][b] = relation == WAR;
            sim.leaders.allied[a][b] = relation == ALLY;
        }
        // Seen by its own bit alone (§151): no sight stands on the ground,
        // and no technology shows the slot's own land.
        sim.world.clear_seen();
        sim.tech[0].tech.fill(false);
        let foe = sim.unit_by_o(1, self.foe.o).unwrap();
        sim.units[foe].visible &= !1;
        for id in [self.mine, self.theirs] {
            let b = sim.building_by_o(id.who, id.o).unwrap();
            let of = &mut sim.buildings[b];
            let ty = if is.camp { CAMP } else { TOWER };
            of.ty = Some((ty - BUILD0) as usize);
            of.active = is.done;
            (of.hits, of.construct_hits) = (4000, 1000);
            of.damage = if is.damaged { 500 } else { 0 };
            of.health = of.hits_now() - of.damage;
            of.gather_max = Some(0);
            of.visible |= 1;
            let land = if is.foreign { 2 } else { id.who };
            let cell = of.pos.cell();
            sim.world.set_owner(cell, Owner::Player(land), Owner::None);
        }
        let a = &mut self.s.d.app;
        a.input.flash = Default::default();
        a.input.waypoints.clear();
        a.world.waypoints.clear();
    }

    /// The press, and what it shows.
    fn press(&mut self, by: By, on: On) -> Shows {
        let (x, y) = drawn(&self.s.d.app, self.pos(on));
        let button = match by {
            Right => MouseButton::Right,
            Pick(option) => {
                self.s.d.app.input.picking = Some(option);
                MouseButton::Left
            }
            Garrison => {
                self.s.d.app.input.garrisoning = true;
                MouseButton::Left
            }
        };
        self.s.d.click(button, x, y);
        let a = &self.s.d.app;
        match (a.input.flash.lit(), a.world.waypoints.as_slice()) {
            (None, []) => Nothing,
            (Some((id, colour)), []) if Some(id) == self.id(on) => Flash(colour),
            (None, [e]) => Waypoint(e.ping),
            other => panic!("{other:?}"),
        }
    }
}

/// The presses marked as the original marks them. As found: 1.
const PRESSES_MARKED: usize = 19;

/// **A press flashes the object it names, refused too, and the ground's goes
/// to the minimap alone** (item 5717, §32.10.6): the run's 19 presses.
#[test]
fn a_press_flashes_what_it_names() {
    let Some(mut set) = set() else {
        return;
    };
    let mut wrong = Vec::new();
    for (name, citizen, relation, is, by, on, want) in PRESSES {
        set.pose(citizen, relation, is);
        let got = set.press(by, on);
        if got != want {
            wrong.push(format!("{name}: {got:?}, the original {want:?}"));
        }
    }
    println!(
        "{} of {} marked as theirs",
        PRESSES.len() - wrong.len(),
        PRESSES.len()
    );
    assert_eq!(PRESSES.len() - wrong.len(), PRESSES_MARKED, "{wrong:#?}");
}

/// **An order on the ground leaves nothing on the ground** (item 5717,
/// §32.10.6): the main view's overlay is the same before and after it.
#[test]
fn a_ground_order_leaves_no_mark() {
    let Some(mut set) = set() else {
        return;
    };
    // The stage's minimap has no picture to draw.
    set.s.d.app.world.minimap = None;
    let (x, y) = drawn(&set.s.d.app, set.pos(Ground));
    for by in [Right, Pick(ATTACK), Pick(GO), Pick(PATROL)] {
        set.pose(false, ALLY, WHOLE);
        set.s.d.move_to(x, y);
        let before = set.s.d.app.overlay_drawn();
        let n = set.s.d.app.minted.len();
        set.press(by, Ground);
        assert_eq!(set.s.d.app.minted.len(), n + 1, "{by:?} orders");
        let after = set.s.d.app.overlay_drawn();
        assert_eq!(
            after.0.len(),
            before.0.len(),
            "{by:?}: points on the overlay"
        );
        assert!(after == before, "{by:?} marks the main view");
    }
}

/// `ping.tsv`'s twelve samples: the milliseconds since the press, and
/// `Console::is_target`'s answer.
const SAMPLES: [(u64, u8); 12] = [
    (0, 2),
    (332, 2),
    (333, 1),
    (499, 1),
    (500, 2),
    (832, 2),
    (833, 1),
    (1000, 2),
    (1332, 2),
    (1333, 1),
    (1500, 2),
    (1501, 0),
];

/// **What the flashed object draws, and its selection's own hidden
/// meanwhile** (item 5717, §32.10.6): the run's 120 drawings, a building's
/// band and a unit's circles by the milliseconds since the press.
#[test]
fn a_flash_is_drawn_three_times_and_hides_the_selection_s_own() {
    let Some(mut set) = set() else {
        return;
    };
    set.pose(true, ALLY, WHOLE);
    let citizen = set.s.d.app.input.selection[0];
    let (mine, theirs) = (set.mine, set.theirs);
    let a = &mut set.s.d.app;
    let team = render::silhouette::team_unit(0).map(|v| f32::from(v) / 255.0);
    let scene = a.world.runner.scene(None);
    let mut drawings = 0;
    for selected in [citizen, mine] {
        a.input.selection = vec![selected];
        for colour in [Colour::Green, Colour::Red] {
            for (ms, is) in SAMPLES {
                for on in [mine, theirs, citizen] {
                    if selected == mine && on == theirs {
                        continue;
                    }
                    a.input.flash = Default::default();
                    a.input.flash.now = 7_000;
                    a.input.flash.press(on, colour);
                    a.input.flash.now = 7_000 + ms;
                    let want = match is {
                        2 => Some(colour.rgb()),
                        0 if on == selected => Some(team),
                        _ => None,
                    };
                    let mut got: Vec<[f32; 3]> = if on == citizen {
                        hud::rings(&a.input, &scene, &a.world.names)
                            .iter()
                            .filter(|_| selected == citizen || is == 2)
                            .map(|r| r.flash.map_or(team, Colour::rgb))
                            .collect()
                    } else {
                        let sel = &a.input.selection;
                        let l = crate::selection::underlay(&a.world, sel, a.input.flash);
                        l.iter().flat_map(|l| l.col.iter().copied()).collect()
                    };
                    got.dedup();
                    let want: Vec<_> = want.into_iter().collect();
                    assert_eq!(got, want, "{selected:?}, {colour:?}, {ms} ms, {on:?}");
                    drawings += 1;
                }
            }
        }
    }
    assert_eq!(drawings, 120);
}

/// **A ground order's waypoint is laid on the minimap, and its flag stands
/// under Shift alone** (item 5717, §32.10.6), where the seat sees the point.
#[test]
fn a_ground_order_shows_on_the_minimap_and_a_flag_under_shift() {
    let Some(mut set) = set() else {
        return;
    };
    set.pose(false, ALLY, WHOLE);
    let archer = set.archers[0];
    let extent = set.s.d.app.world.minimap.take().expect("laid").extent;
    assert_eq!(set.press(Right, Ground), MOVED);
    let a = &mut set.s.d.app;
    let point = a.minted.last().unwrap().2.iter().find_map(|c| match c {
        Command::MoveTo { to_x, to_y, .. } => Some((*to_x, *to_y)),
        _ => None,
    });
    let e = a.world.waypoints[0];
    assert_eq!(Some((e.x, e.y)), point, "at the order's point");
    assert_eq!((e.times, e.doober), (1, 1));
    assert_eq!(e.colour, crate::minimap::pings::neon(0));
    if let Some(ping_set) = &a.world.ping_set {
        let laid = |tick: i32| {
            let of = std::slice::from_ref(&e);
            let quads = crate::minimap::pings::build(ping_set, of, tick, (1920, 1080), extent);
            quads.iter().map(Vec::len).sum::<usize>()
        };
        assert!((0..8).any(|t| laid(e.stamp + t) > 0), "no square is laid");
        assert_eq!(laid(e.stamp + 24), 0, "it ends");
    }

    // The order as the unit holds it, its destination snapped to its cell; and
    // an air patrol's point behind it.
    let sim = a.world.runner.sim_mut_for_a_test();
    let u = sim.unit_by_o(0, archer.o).unwrap();
    sim.units[u].orders.clear();
    sim.order_move(u, sim::Pos::new(e.x, e.y));
    let sim::orders::Body::Move(m) = sim.units[u].orders[0].body else {
        panic!("no move: {:?}", sim.units[u].orders);
    };
    let patrolled = sim::Pos::new(e.x - 400, e.y);
    sim.units[u].orders.push_back(sim::orders::Order {
        flags: 0,
        body: sim::orders::Body::AirPatrol(sim::orders::AirPatrolOrder::over(patrolled, None)),
    });
    let want = [(archer, m.dest), (archer, patrolled)];
    let sim = a.world.runner.sim();
    assert_eq!(crate::marks::flags(&a.input, sim), want);
    let plain = a.overlay_drawn().0.len();
    a.input.mods.shift = true;
    let held = a.overlay_drawn().0.len();
    assert_eq!(held, plain + 2 * 3 * 6, "two flags of three strokes");
    // Out of the seat's sight, none.
    a.world.fog = Some(0);
    a.read_reveal();
    let sim = a.world.runner.sim_mut_for_a_test();
    if sim.world.has_fog() {
        sim.world.clear_seen();
        assert!(crate::marks::flags(&a.input, a.world.runner.sim()).is_empty());
    } else {
        panic!("the stage has no fog to hide the point under");
    }
}
