//! Item 5682 (`docs/CLIENT_INPUT.md` §23.6): the garrison pick on another
//! leader's building, each cell what the original's own `do_garrison` and
//! `left_click` did on run2393's packet, seat 4 beside its ally 6
//! (`~/Library/Caches/attrition/pass-1241/runner-2/ai1.tsv`, `ai4.py`), the
//! packet's types placed on the stage.
use super::allied::beside;
use super::map_pick::{drawn, select};
use super::*;

const ARCHERS: i32 = 0xab;
const HORSE: i32 = 0xd1;
const LEADER: i32 = 0x39;
const SCOUT: i32 = 0x45;
const CITY: i32 = 0x19e;
const TOWN: i32 = 0x19f;
const TOWER: i32 = 0x1b7;
const FORT: i32 = 0x1bb;

/// The run's eight selections; the fourth is the one a Tower's type refuses.
const HELD: [&[i32]; 8] = [
    &[CITIZEN],
    &[ARCHERS],
    &[HORSE],
    &[CATAPULT],
    &[LEADER],
    &[SCOUT],
    &[CITIZEN, ARCHERS],
    &[ARCHERS, HORSE],
];

/// What the pick does: orders for every selection, for all but the
/// Catapult, or for none, and is spent; or stands.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Did {
    All,
    ButSiege,
    Spent,
    Stands,
}
use Did::*;

/// A target as the run found or poked it.
#[derive(Clone, Copy, Debug)]
struct Over {
    ty: i32,
    whole: bool,
    done: bool,
    /// The slots left; `None` an empty building.
    left: Option<i32>,
    seen: bool,
    /// Slot 0's word for the owner and the owner's for slot 0.
    diplo: [i32; 2],
}

const ALLY: Over = Over {
    ty: TOWER,
    whole: true,
    done: true,
    left: None,
    seen: true,
    diplo: [2, 2],
};

/// `(the run's target, its state, what the pick did)`. The first ten are
/// the item's count, 80 cells of which 52 are orders. Of the last four the
/// run holds the two poked relations whole and the unseen Tower with the
/// Citizen and the Archers; allied one way is `is_ally@006edb50`'s reading.
const ROWS: [(&str, Over, Did); 14] = [
    ("Tower", ALLY, ButSiege),
    ("Fort", Over { ty: FORT, ..ALLY }, All),
    ("city", Over { ty: TOWN, ..ALLY }, All),
    (
        "damaged town",
        Over {
            ty: TOWN,
            whole: false,
            ..ALLY
        },
        All,
    ),
    (
        "unfinished city",
        Over {
            ty: CITY,
            done: false,
            ..ALLY
        },
        Spent,
    ),
    (
        "unfinished Tower",
        Over {
            done: false,
            ..ALLY
        },
        Spent,
    ),
    (
        "damaged Tower",
        Over {
            whole: false,
            ..ALLY
        },
        ButSiege,
    ),
    (
        "Tower, one slot left",
        Over {
            left: Some(1),
            ..ALLY
        },
        ButSiege,
    ),
    (
        "full Tower",
        Over {
            left: Some(0),
            ..ALLY
        },
        Spent,
    ),
    // The run's 2/2011, an enemy's until poked: the stage's own at war is
    // the row "Tower at war".
    ("enemy's Tower poked allied", ALLY, ButSiege),
    (
        "Tower at peace",
        Over {
            diplo: [1, 1],
            ..ALLY
        },
        Stands,
    ),
    (
        "Tower at war",
        Over {
            diplo: [0, 0],
            ..ALLY
        },
        Stands,
    ),
    (
        "Tower allied one way",
        Over {
            diplo: [2, 1],
            ..ALLY
        },
        Stands,
    ),
    (
        "Tower unseen",
        Over {
            seen: false,
            ..ALLY
        },
        Stands,
    ),
];

/// Of [`ROWS`]' first ten, the cells that do as the original's, and those
/// of them that are orders. As found: `(0, 0)`, every pick standing.
const ALLY_PICKS: (usize, usize) = (80, 52);

/// The stage, slot 1's building, its index in the sim's list, five of its
/// units to fill it with, and the members by type.
struct Set {
    s: Stage,
    foe: ObjId,
    id: ObjId,
    b: usize,
    inmates: Vec<usize>,
    members: BTreeMap<i32, ObjId>,
}

fn set() -> Option<Set> {
    let (mut s, foe, id) = beside()?;
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let b = sim.building_by_o(id.who, id.o).expect("the building");
    let at = sim.units[0].pos;
    let mut members = s.placed.clone();
    for ty in [ARCHERS, HORSE, LEADER] {
        let u = sim.init_unit(0, (ty - UNIT0) as usize, at);
        let o = sim.units[u].index;
        members.insert(ty, ObjId { who: 0, o });
    }
    let citizen = (CITIZEN - UNIT0) as usize;
    let inmates: Vec<usize> = (0..5).map(|_| sim.init_unit(1, citizen, at)).collect();
    for &u in &inmates {
        // Off the map, as one inside is: no click finds it.
        sim.units[u].on_map = false;
        sim.units[u].visible = 0;
    }
    Some(Set {
        s,
        foe,
        id,
        b,
        inmates,
        members,
    })
}

impl Set {
    /// The target poked to `over`, the selection to `held`.
    fn pose(&mut self, over: Over, held: &[i32]) -> Vec<i16> {
        select(&mut self.s, 1, self.foe);
        // Under the fog: the reveal would admit what the seat does not see.
        self.s.d.app.world.fog = Some(0);
        self.s.d.app.read_reveal();
        let sim = self.s.d.app.world.runner.sim_mut_for_a_test();
        let b = self.b;
        for (x, y, level) in [(0, 1, over.diplo[0]), (1, 0, over.diplo[1])] {
            sim.leaders.at_war[x][y] = level == 0;
            sim.leaders.allied[x][y] = level == 2;
        }
        let of = &mut sim.buildings[b];
        of.ty = Some((over.ty - BUILD0) as usize);
        of.active = over.done;
        of.hits = 4000;
        of.damage = if over.whole { 0 } else { 2551 };
        of.health = of.hits - of.damage;
        of.visible = of.visible & !1 | u8::from(over.seen);
        of.garrison.clear();
        if let Some(left) = over.left {
            let limit = sim.garrison_limit(b);
            for &u in &self.inmates {
                if sim.num_inside(b) < limit - left {
                    sim.buildings[b].garrison.push(u);
                }
            }
            assert_eq!(sim.num_inside(b), limit - left, "the slots left");
        }
        assert_ne!(sim.garrison_limit(b), 0);
        let sel: Vec<_> = held.iter().map(|t| self.members[t]).collect();
        self.s.d.app.input.selection.clone_from(&sel);
        sel.iter().map(|id| id.o).collect()
    }

    /// The orders a click of `button` on the building mints.
    fn click(&mut self, button: MouseButton) -> Vec<Vec<Command>> {
        let at = self.s.d.app.world.runner.sim().buildings[self.b].pos;
        let (x, y) = drawn(&self.s.d.app, at);
        let n = self.s.d.app.minted.len();
        self.s.d.click(button, x, y);
        let minted = &self.s.d.app.minted[n..];
        minted.iter().map(|o| o.2.clone()).collect()
    }

    /// The pick armed by the button and pressed on the building: what it
    /// minted, and whether it stands after.
    fn pick(&mut self) -> (Vec<Vec<Command>>, bool) {
        self.s.d.app.input(input::Event::Garrison);
        assert!(self.s.d.app.input.garrisoning, "the pick is armed");
        let got = self.click(MouseButton::Left);
        let stands = self.s.d.app.input.garrisoning;
        self.s.d.app.input.garrisoning = false;
        (got, stands)
    }

    /// The package of [`HELD`]'s member list into the building.
    fn order(&self, objects: Vec<i16>) -> Vec<Vec<Command>> {
        vec![vec![
            Command::Group { who: 0, objects },
            Command::Garrison {
                ox: self.id.o.into(),
                whom: self.id.who.into(),
                queued: 2,
            },
        ]]
    }
}

/// **A garrison pick takes an ally's building** (item 5682, §23.6): on one
/// it is spent, and orders where the first member its type admits finds the
/// building finished and with room; on one at peace, at war, allied one way
/// or unseen it stands.
#[test]
fn a_garrison_pick_takes_an_ally_s_building() {
    let Some(mut set) = set() else {
        return;
    };
    let (mut wrong, mut count, mut stood) = (Vec::new(), (0, 0), 0);
    for (i, (name, over, did)) in ROWS.into_iter().enumerate() {
        for held in HELD {
            let members = set.pose(over, held);
            let ordered = match did {
                All => true,
                ButSiege => held != [CATAPULT],
                Spent | Stands => false,
            };
            let want = match ordered {
                true => set.order(members),
                false => vec![],
            };
            let got = set.pick();
            if got != (want.clone(), did == Stands) {
                wrong.push(format!("{name}, {held:x?}: {got:?}, not {want:?}"));
            } else if i < 10 {
                count.0 += 1;
                count.1 += usize::from(ordered);
            } else {
                stood += 1;
            }
        }
    }
    let _ = std::fs::remove_dir_all(&set.s.saves);
    println!("ALLY PICKS {count:?}, standing {stood}");
    assert_eq!((count, stood), (ALLY_PICKS, 32), "{}", wrong.join("\n"));
}

/// **The right press on an ally's finished, whole building garrisons
/// nobody** (item 5682, §23.6): the original's with `prefs & 0x200` clear, a
/// Citizen nothing and a soldier a `move_to`, on the Tower and the city.
#[test]
fn a_right_press_on_an_ally_s_tower_garrisons_nobody() {
    let Some(mut set) = set() else {
        return;
    };
    let mut wrong = Vec::new();
    for ty in [TOWER, TOWN] {
        for held in HELD {
            set.pose(Over { ty, ..ALLY }, held);
            let got = set.click(MouseButton::Right);
            let right = match held.contains(&CITIZEN) {
                true => got.is_empty(),
                false => matches!(
                    &got[..],
                    [c] if matches!(c[..], [Command::Group { .. }, Command::MoveTo { .. }])
                ),
            };
            if !right {
                wrong.push(format!("{ty:x}, {held:x?}: {got:?}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&set.s.saves);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **The order the pick sends is carried out** (item 5682, §23.6): of a
/// Citizen and a Catapult ordered into an ally's Tower, `action_garrison
/// @00700490` orders all but the Catapult (`ai3.tsv`), and the Citizen goes
/// inside.
#[test]
fn a_citizen_ordered_into_an_ally_s_tower_goes_in() {
    let Some(mut set) = set() else {
        return;
    };
    // The stage's own stand some 43,000 units from the Tower.
    let sim = set.s.d.app.world.runner.sim_mut_for_a_test();
    let mut at = sim.buildings[set.b].pos;
    at.y += 1500;
    for ty in [CITIZEN, CATAPULT] {
        let u = sim.init_unit(0, (ty - UNIT0) as usize, at);
        let o = sim.units[u].index;
        set.members.insert(ty, ObjId { who: 0, o });
    }
    let members = set.pose(ALLY, &[CITIZEN, CATAPULT]);
    let (got, stands) = set.pick();
    assert_eq!((&got, stands), (&set.order(members.clone()), false));
    let of = |set: &Set, o: i16| {
        let sim = set.s.d.app.world.runner.sim();
        let u = &sim.units[sim.unit_by_o(0, o).expect("the member")];
        let ordered = u.orders.iter().any(
            |o| matches!(o.body, sim::orders::Body::Garrison { building, .. } if building == set.b),
        );
        (ordered, u.inside == Some(set.b))
    };
    let (mut ordered, mut entered) = ([false; 2], None);
    for n in 1..600 {
        set.s.d.tick(100 + 67 * n);
        for (seen, &o) in ordered.iter_mut().zip(&members) {
            *seen |= of(&set, o).0;
        }
        if of(&set, members[0]).1 {
            entered = Some(set.s.d.app.world.runner.sim().frame);
            break;
        }
    }
    println!("ALLY TOWER ordered {ordered:?}, entered on {entered:?}");
    let _ = std::fs::remove_dir_all(&set.s.saves);
    assert_eq!(ordered, [true, false], "the Citizen alone is ordered");
    assert!(entered.is_some(), "the Citizen goes inside");
    assert!(!of(&set, members[1]).1);
}
