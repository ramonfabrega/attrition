//! Item 5730 (`docs/CLIENT_INPUT.md` §153.4): an armed pick let go over a
//! group that cannot act, each cell what `Console::left_click@007c3bc0` did on
//! run2393's packet, seat 4, and run1164's, seat 1
//! (`~/Library/Caches/attrition/pass-1243/runner-4/empty.py`, `empty.tsv`,
//! `empty-run1164.tsv`), the group changed under the pick as the run pokes it.
use super::ally_garrison::{ALLY, ARCHERS, FARM, Set, TOWER, set};
use super::map_pick::drawn;
use super::right_pick::ground;
use super::*;
use input::{
    OPTION_AIRSTRIKE as AIR, OPTION_ATTACK_GROUND as GROUND, OPTION_ATTACK_TO as ATTACK,
    OPTION_MOVE_TO as GO, OPTION_PATROL as PATROL, OPTION_PING as PING, OPTION_REPAIR as REPAIR,
    OPTION_TRANSFER as TRANSFER, PARADROP,
};

const GATHER: i32 = frame::slots::OPTION_GATHER;
const AIRBASE: i32 = 0x1bf;

/// What is armed.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Arm {
    Garrison,
    Farm,
    Craft,
    Pick(i32),
}

/// The group at the click.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Group {
    AsArmed,
    Empty,
    Dead,
    /// `inside_up` alone poked to a building's.
    Inside,
    DeadAndLive,
    /// Garrisoned by the simulation.
    WentIn,
}
use Group::*;

/// The run's picks: the arm, its member's type, whether the pick as armed
/// sends an order (the run's craft was none of its member's).
const PICKS: [(Arm, i32, bool); 12] = [
    (Arm::Garrison, ARCHERS, true),
    (Arm::Pick(REPAIR), CITIZEN, true),
    (Arm::Pick(PATROL), SOLDIER, true),
    (Arm::Pick(GO), SOLDIER, true),
    (Arm::Pick(ATTACK), SOLDIER, true),
    (Arm::Pick(GROUND), CATAPULT, true),
    (Arm::Pick(GATHER), BARRACKS, true),
    (Arm::Farm, CITIZEN, true),
    (Arm::Craft, CATAPULT, false),
    (Arm::Pick(AIR), PLANE, true),
    (Arm::Pick(TRANSFER), PLANE, true),
    (Arm::Pick(PING), SOLDIER, true),
];

/// The groups the run gave a member's type: a building goes inside nothing,
/// and run1164's two were four groups of the six.
fn groups(member: i32, arm: Arm) -> &'static [Group] {
    match arm {
        _ if member == BARRACKS => &[AsArmed, Empty, Dead],
        Arm::Craft => &[AsArmed, Empty, Dead, Inside],
        _ if member == PLANE => &[AsArmed, Empty, Dead, Inside],
        _ => &[AsArmed, Empty, Dead, Inside, DeadAndLive, WentIn],
    }
}

/// The stage, the pixel of a clear Farm's site.
struct Picks {
    set: Set,
    bare: (i32, i32),
}

fn picks() -> Option<Picks> {
    let mut set = set()?;
    set.pose(ALLY, &[CITIZEN]);
    let sim = set.s.d.app.world.runner.sim_mut_for_a_test();
    sim.economy.ledgers[0].bucket = [1_000_000; 6];
    let farm = (FARM - BUILD0) as usize;
    let bare = bare_ground_where(&mut set.s.d, |d, px| {
        let (x, y) = ground(&mut d.app, px);
        let sim = d.app.world.runner.sim();
        let site = sim.snap_center_placed(farm, sim::Pos::new(x, y), Some(0));
        sim.blocked_site(Some(0), farm, site, None) == sim::cities::place::Blocked::Clear
    });
    Some(Picks { set, bare })
}

/// What the click did: the packages, whether the pick stands, whether the
/// window said or played anything.
type Did = (usize, bool, bool);

impl Picks {
    /// A new object of `ty`, selected.
    fn member(&mut self, ty: i32) -> ObjId {
        let sim = self.set.s.d.app.world.runner.sim_mut_for_a_test();
        let o = if ty == BARRACKS {
            let at = sim.buildings[self.set.s.capital].pos;
            let b = sim.add_building(0, at, (ty - BUILD0) as usize);
            sim.buildings[b].active = true;
            sim.buildings[b].index
        } else {
            let u = sim.init_unit(0, (ty - UNIT0) as usize, sim.units[0].pos);
            sim.units[u].index
        };
        ObjId { who: 0, o }
    }

    /// The pick armed over a live member of `ty`.
    fn arm(&mut self, arm: Arm, ty: i32) -> ObjId {
        self.set.pose(ALLY, &[CITIZEN]);
        let id = self.member(ty);
        let mine = self.set.mine;
        let sim = self.set.s.d.app.world.runner.sim_mut_for_a_test();
        let b = &mut sim.buildings[mine];
        let of = if arm == Arm::Pick(TRANSFER) {
            AIRBASE
        } else {
            TOWER
        };
        (b.ty, b.active) = (Some((of - BUILD0) as usize), true);
        (b.hits, b.damage, b.health) = (4000, 1000, 3000);
        b.visible |= 1;
        b.garrison.clear();
        let input = &mut self.set.s.d.app.input;
        input.selection = vec![id];
        input.building = ty == BARRACKS;
        match arm {
            Arm::Garrison => input.garrisoning = true,
            Arm::Farm => input.placing = Some(FARM),
            Arm::Craft => input.casting = Some(PARADROP),
            Arm::Pick(o) => input.picking = Some(o),
        }
        id
    }

    /// The group changed to `group` under the pick.
    fn change(&mut self, group: Group, ty: i32, id: ObjId) {
        let live = (group == DeadAndLive).then(|| self.member(ty));
        let mine = self.set.mine;
        let a = &mut self.set.s.d.app;
        let sim = a.world.runner.sim_mut_for_a_test();
        let unit = sim.unit_by_o(0, id.o);
        match group {
            AsArmed => {}
            Empty => a.input.selection.clear(),
            Dead | DeadAndLive => {
                match unit {
                    Some(u) => sim.cheat_die_unit(u),
                    None => sim.die_building(sim.building_by_o(0, id.o).expect("the member")),
                }
                a.input.selection.extend(live);
            }
            Inside => {
                let u = unit.expect("a unit");
                sim.units[u].on_map = false;
                sim.units[u].inside = Some(mine);
            }
            WentIn => {
                let u = unit.expect("a unit");
                sim.go_inside(u, mine);
                assert!(!sim.units[u].on_map, "{ty:#x} went in");
            }
        }
    }

    /// Where the pick is let go.
    fn aim(&self, arm: Arm) -> (i32, i32) {
        match arm {
            Arm::Garrison | Arm::Pick(REPAIR | TRANSFER) => {
                let a = &self.set.s.d.app;
                drawn(a, a.world.runner.sim().buildings[self.set.mine].pos)
            }
            _ => self.bare,
        }
    }

    /// A left click where the pointer stands.
    fn click(&mut self) -> Did {
        let d = &mut self.set.s.d;
        d.app.double_click.reset();
        d.app.input.sent = Default::default();
        d.app.refusals.clear();
        d.app.input.feedback.clear();
        let n = d.app.minted.len();
        d.press(MouseButton::Left);
        d.release(MouseButton::Left);
        let a = &mut d.app;
        let told = !a.refusals.is_empty() || !a.input.feedback.text.is_empty();
        a.refusals.clear();
        (a.minted.len() - n, a.input.armed(), told)
    }

    /// The pick dropped, and the member off the map.
    fn done(&mut self) {
        let a = &mut self.set.s.d.app;
        a.input.exec_no_option();
        a.input.placing_gather_points = false;
        a.input.selection.clear();
        let mine = self.set.mine;
        let sim = a.world.runner.sim_mut_for_a_test();
        for u in 0..sim.units.len() {
            if sim.units[u].inside == Some(mine) {
                sim.units[u].inside = None;
            }
        }
        sim.buildings[mine].garrison.clear();
    }
}

/// The run's refused cells that part from the original's: of 37 clicks, and
/// of 37 clicks behind a move of the pointer. As found `(29, 13)`.
const PARTS: (usize, usize) = (0, 0);

/// **A pick over a group that is empty, dead or inside a building sends
/// nothing, says nothing and stands** (item 5730): `Options::picked_spot
/// @00721c40` asks `Group::can_activate(1, −1)` ahead of its switch, so of
/// every pick but the ping's. A plane inside is let through. A move of the
/// pointer first drops the pick over an empty or a dead group (§153) and
/// leaves it over one inside, for the click to find.
#[test]
fn a_pick_on_a_group_inside_stands() {
    let Some(mut p) = picks() else {
        return;
    };
    let (mut wrong, mut other) = ((Vec::new(), Vec::new()), Vec::new());
    let (mut refused, mut taken) = (0, 0);
    for (arm, ty, sends) in PICKS {
        for &group in groups(ty, arm) {
            let at = p.aim(arm);
            let through = match group {
                AsArmed | DeadAndLive => true,
                Inside => ty == PLANE,
                Empty | Dead | WentIn => false,
            } || arm == Arm::Pick(PING);
            let id = p.arm(arm, ty);
            let at = if at == p.bare { at } else { p.aim(arm) };
            p.set.s.d.move_to(at.0, at.1);
            p.change(group, ty, id);
            let got = p.click();
            p.done();
            if through {
                taken += 1;
                // The rig stopped ahead of the mixed group's order.
                let order = group == DeadAndLive || got.0 == usize::from(sends);
                if got.1 || !order {
                    other.push(format!("{arm:?} {group:?}: {got:?}, not spent"));
                }
                continue;
            }
            refused += 1;
            if got != (0, true, false) {
                (wrong.0).push(format!("{arm:?} {group:?}: {got:?}, not (0, true, false)"));
            }
            let id = p.arm(arm, ty);
            p.set.s.d.move_to(at.0, at.1);
            p.change(group, ty, id);
            p.set.s.d.move_to(at.0 + 1, at.1);
            let moved = p.set.s.d.app.input.armed();
            let got = p.click();
            p.done();
            let stands = matches!(group, Inside | WentIn);
            if (moved, got) != (stands, (0, stands, false)) {
                (wrong.1).push(format!(
                    "{arm:?} {group:?}, moved first: {moved} {got:?}, not {stands}"
                ));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&p.set.s.saves);
    assert_eq!((refused, taken), (37, 26), "the run's cells");
    assert!(other.is_empty(), "{}", other.join("\n"));
    let parts = (wrong.0.len(), wrong.1.len());
    println!("PARTS {parts:?}");
    assert_eq!(
        parts,
        PARTS,
        "{}\n{}",
        wrong.0.join("\n"),
        wrong.1.join("\n")
    );
}

/// One cell of `group_inside_right.tsv`: the right button's release on a
/// group, as `inside.py` and `more.py` ran it
/// (`~/Library/Caches/attrition/pass-1244/runner-1/`).
#[derive(Clone, Debug)]
struct Right {
    seer: bool,
    way: &'static str,
    armed: &'static str,
    execute: bool,
    target: &'static str,
    group: &'static str,
    refused: bool,
    sent: &'static str,
    stands: bool,
    /// Whether a feedback line is up after, where the run had one to see.
    line: Option<bool>,
}

fn right_cells() -> Vec<Right> {
    let lines = include_str!("group_inside_right.tsv").lines().skip(1);
    let row = |l: &'static str| {
        let [run, way, armed, prefs, target, group, can, sent, pick, line] =
            l.split('\t').collect::<Vec<_>>()[..]
        else {
            panic!("{l}");
        };
        Right {
            seer: run == "run1164",
            way,
            armed,
            execute: prefs == "x20",
            target,
            group,
            refused: can == "refused",
            sent,
            stands: pick == "1",
            line: (line != "-").then_some(line == "1"),
        }
    };
    lines.map(row).collect()
}

/// The line that stands at the press.
const STANDING: &str = "a line that stands";

/// The stage of the right button's cells: its members, each made once in the
/// state its word says, and what holds those inside.
struct Rights {
    p: Picks,
    /// A Tower and an Airbase, apart from every target.
    holds: [usize; 2],
    members: BTreeMap<&'static str, ObjId>,
}

impl Rights {
    fn new() -> Option<Rights> {
        let mut p = picks()?;
        let sim = p.set.s.d.app.world.runner.sim_mut_for_a_test();
        let mut at = sim.buildings[p.set.mine].pos;
        at.y -= 6_000;
        let holds = [TOWER, AIRBASE].map(|ty| {
            let b = sim.add_building(0, at, (ty - BUILD0) as usize);
            sim.buildings[b].active = true;
            b
        });
        Some(Rights {
            p,
            holds,
            members: BTreeMap::new(),
        })
    }

    /// The member `word` names, `type:state`.
    fn member(&mut self, word: &'static str) -> ObjId {
        if let Some(&id) = self.members.get(word) {
            return id;
        }
        if word == "19e:out" {
            let s = &self.p.set.s;
            let o = s.d.app.world.runner.sim().buildings[s.capital].index;
            return ObjId { who: 0, o };
        }
        let (ty, state) = word.split_once(':').expect("type:state");
        let ty = i32::from_str_radix(ty, 16).expect("a type");
        let set = &mut self.p.set;
        let sim = set.s.d.app.world.runner.sim_mut_for_a_test();
        let id = if ty == super::ally_garrison::CITY {
            let at = sim.buildings[self.holds[0]].pos;
            let b = sim.add_building(0, at, (ty - BUILD0) as usize);
            assert_eq!(state, "dead");
            sim.die_building(b);
            sim.buildings[b].index
        } else {
            let u = sim.init_unit(0, (ty - UNIT0) as usize, sim.units[0].pos);
            let hold = self.holds[usize::from(sim.unit_is_air(u))];
            match state {
                "out" => {}
                "dead" => sim.cheat_die_unit(u),
                "in" => {
                    sim.units[u].on_map = false;
                    sim.units[u].inside = Some(hold);
                }
                "went" => {
                    sim.go_inside(u, hold);
                    assert!(!sim.units[u].on_map, "{word} went in");
                }
                _ => panic!("{word}"),
            }
            sim.units[u].index
        };
        self.members.insert(word, ObjId { who: 0, o: id });
        ObjId { who: 0, o: id }
    }

    /// The cell pressed: what it sent, whether the pick stands, whether a
    /// line is up and whether it is the one that stood, and whether the
    /// window played or marked anything.
    fn press(&mut self, c: &Right) -> (Vec<String>, bool, (bool, bool), bool) {
        let words: Vec<_> = c.group.split(' ').filter(|w| *w != "none").collect();
        let group: Vec<_> = words.iter().map(|w| self.member(w)).collect();
        let city = super::ally_garrison::Over {
            ty: super::ally_garrison::CITY,
            seen: c.seer,
            diplo: [0, 0],
            ..ALLY
        };
        let set = &mut self.p.set;
        set.pose(city, &[CITIZEN]);
        let sim = set.s.d.app.world.runner.sim_mut_for_a_test();
        let of = &mut sim.buildings[set.mine];
        (of.ty, of.active) = (Some((city.ty - BUILD0) as usize), true);
        (of.hits, of.damage, of.health) = (4000, 0, 4000);
        of.visible |= 1;
        // The runs' enemy units are none the seat sees.
        let foe = sim.unit_by_o(set.foe.who, set.foe.o).expect("the foe");
        sim.world.clear_seen();
        sim.units[foe].visible &= !1;
        let at = match c.target {
            "ground" => None,
            "mine" => Some(sim.buildings[set.mine].pos),
            "theirs" => Some(sim.buildings[set.b].pos),
            "foe" | "foe-revealed" => Some(sim.units[foe].pos),
            t => panic!("{t}"),
        };
        let a = &mut set.s.d.app;
        if c.target == "foe-revealed" {
            a.world.fog = None;
            a.read_reveal();
        }
        let at = at.map_or(self.p.bare, |at| drawn(a, at));
        let at = if c.way == "map" { MINIMAP } else { at };
        let fresh = a.input.prefs.prefs & !input::RIGHT_CLICK_EXECUTE;
        a.input.prefs.prefs = fresh | (u32::from(c.execute) * input::RIGHT_CLICK_EXECUTE);
        set.s.d.move_to(at.0, at.1);
        let a = &mut set.s.d.app;
        // Armed on a unit outside, and the group the cell's at the press.
        match c.armed {
            "-" => {}
            "patrol" => a.input.picking = Some(PATROL),
            "disembark" => a.input.picking = Some(input::OPTION_DISEMBARK),
            "farm" => a.input.placing = Some(FARM),
            p => panic!("{p}"),
        }
        a.input.selection = group;
        a.input.building = c.group.starts_with("19e");
        a.input.sent = Default::default();
        a.refusals.clear();
        a.input.feedback.sounds.clear();
        a.input.feedback.text = STANDING.into();
        a.input.feedback.duration = 1_000_000;
        a.input.flash = Default::default();
        a.input.waypoints.clear();
        a.world.waypoints.clear();
        let n = a.minted.len();
        set.s.d.press(MouseButton::Right);
        if c.way == "drag" {
            // Past the slop as the run pokes it: a move here would drop a
            // pick over nobody ahead of the release (§153.1).
            let a = &mut set.s.d.app;
            a.cursor = (at.0 + 120, at.1);
            if let Some(stroke) = &mut a.right_down {
                stroke.dragged = true;
            }
        }
        set.s.d.release(MouseButton::Right);
        let a = &mut set.s.d.app;
        let sent = a.minted[n..].iter().map(|o| named(&o.2)).collect();
        let text = &a.input.feedback.text;
        let line = (!text.is_empty(), text == STANDING);
        let told = !a.refusals.is_empty()
            || !a.input.feedback.sounds.is_empty()
            || a.input.flash.lit().is_some()
            || !a.world.waypoints.is_empty();
        let stands = a.input.armed();
        a.input.exec_no_option();
        a.input.selection.clear();
        a.input.prefs.prefs = fresh;
        a.refusals.clear();
        (sent, stands, line, told)
    }
}

/// The pixel of the minimap `map_pick` presses.
const MINIMAP: (i32, i32) = (485, 996);

/// The order behind a package's `group`, as the table names it.
fn named(cmds: &[Command]) -> String {
    match cmds.iter().find(|c| !matches!(c, Command::Group { .. })) {
        Some(Command::MoveTo { .. }) => "move_to",
        Some(Command::Patrol { .. }) => "patrol",
        Some(Command::Flight { .. }) => "flight",
        Some(Command::GatherPoint { .. }) => "gather_point",
        _ => "other",
    }
    .into()
}

/// The run's 308 refused cells that part: an order sent, the pick dropped,
/// neither and something told or marked, the standing line alone emptied.
/// As found `[96, 108, 0, 41]`.
const RIGHT_PARTS: [usize; 4] = [0; 4];

/// **A right click with every selected unit inside a building sends nothing,
/// and an armed pick stands** (item 5739): `Console::on_right_up@007cd3c0`
/// asks `Group::can_activate(1, −1)` ahead of the click and of the drag, and
/// `WorldMap::on_right_up@008c7050` ahead of the pick. Refused there is no
/// order, sound, mark or line, and what stood stands. A plane inside is let
/// through, and so is one inside beside one outside.
#[test]
fn a_right_click_on_a_group_inside_sends_nothing() {
    let Some(mut r) = Rights::new() else {
        return;
    };
    let (mut parts, mut cells) = ([0; 4], [0; 2]);
    let (mut wrong, mut other, mut unbuilt) = (Vec::new(), Vec::new(), 0);
    for c in right_cells() {
        let got = r.press(&c);
        let (sent, stands, (line, stood), told) = &got;
        cells[usize::from(!c.refused)] += 1;
        if c.refused {
            let how = [!sent.is_empty(), *stands != c.stands, *told, !*stood];
            if let Some(k) = how.iter().position(|&p| p) {
                parts[k] += 1;
                wrong.push(format!("{c:?}: {got:?}"));
            }
            continue;
        }
        // §134.3: the minimap's pick under the preference, not built.
        if c.way == "map" && c.execute {
            unbuilt += usize::from(sent.is_empty() && c.sent == "patrol");
            continue;
        }
        let want: Vec<_> = (c.sent != "-").then_some(c.sent).into_iter().collect();
        // run2393's enemy is not seen under the reveal either, and the
        // stage's is: an order there, whichever.
        let same = *sent == want || (c.target == "foe-revealed" && sent.len() == want.len());
        if !same || *stands != c.stands || c.line.is_some_and(|l| l != *line) {
            other.push(format!("{c:?}: {got:?}"));
        }
    }
    let _ = std::fs::remove_dir_all(&r.p.set.s.saves);
    println!("RIGHT_PARTS {parts:?} of {cells:?}, {} beside", other.len());
    println!("{}\nBESIDE\n{}", wrong.join("\n"), other.join("\n"));
    assert_eq!(cells, [308, 223], "the run's cells");
    assert_eq!(unbuilt, 6, "§134.3's");
    assert_eq!(parts, RIGHT_PARTS);
    assert_eq!(other.len(), 0);
}
