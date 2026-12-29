//! Item 5625 (`docs/CLIENT_INPUT.md` §128.5): a right click on another
//! leader's unit and building at war, at peace and allied, each held to the
//! package the original writes on run1164's packet with the two leaders'
//! `diplos` poked (`right_press.py --diplo`), its objects named as the
//! stage's.
use super::map_pick::{drawn, mapped, open_sight, select};
use super::six::bytes;
use super::*;
use winit::keyboard::ModifiersState as M;

const GUARD: &str = "00010158001f050000000000000002000000";
const FOLLOW: &str = "00010158001e050000000000000002000000";
const ATTACK: &str = "00010158000405000000000000000000000002000000";
const ATTACK_BUILDING: &str = "000101580004d0070000000000000000000002000000";
const SIEGE: &str = "000101580005050000000000000002000000";
const SIEGE_BUILDING: &str = "000101580005d00700000000000002000000";
const MOVE: &str = "000101580007601800006075000000000000000000000102003200";
/// The Citizen's `swarm_around`, `orders` 13 (`REPAIR`).
const REPAIR: &str = "000101010006d007000000000000020000000d000000";

/// The run's package with its member, target and point the stage's.
fn renamed(hex: &str, members: &[i16], target: ObjId, at: Option<(i32, i32)>) -> Vec<Command> {
    let mut cmds = rondata::commands::decode(&bytes(hex)).expect("a package");
    for c in &mut cmds {
        match c {
            // An empty one is the repeat of the group before it (§20).
            Command::Group { who, objects } if objects.is_empty() => *who = 0,
            Command::Group { who, objects } => (*who, *objects) = (0, members.to_vec()),
            Command::Spell { ox, whom, .. } => {
                (*ox, *whom) = (target.o.into(), target.who.into());
            }
            Command::Guard { ox, whom, .. } => {
                (*ox, *whom) = (target.o.into(), target.who.into());
            }
            Command::MoveTo { to_x, to_y, .. } => (*to_x, *to_y) = at.expect("a point"),
            Command::Attack { ox, whom, .. }
            | Command::SiegeAttack { ox, whom, .. }
            | Command::Follow { ox, whom, .. }
            | Command::SwarmAround { ox, whom, .. } => (*ox, *whom) = (target.o.into(), 1),
            c => panic!("{c:?} is not in the run"),
        }
    }
    cmds
}

/// `(the relation, slot 0's word for slot 1 and slot 1's for slot 0, the
/// Artillery's plain click on the unit and the building, its alt click on
/// each, the Citizen's on the unit, on the damaged building and on the whole
/// one, the General's, who attacks nothing, on the unit and the building)`: `diplos` 0 war, 1 peace, 2 allied.
type Row = (&'static str, [i32; 2], [&'static str; 9]);

const ROWS: [Row; 6] = {
    const PEACE: [&str; 9] = ["", "", "", "", "", "", "", FOLLOW, MOVE];
    const WAR: [&str; 9] = [
        ATTACK,
        ATTACK_BUILDING,
        SIEGE,
        SIEGE_BUILDING,
        ATTACK,
        ATTACK_BUILDING,
        ATTACK_BUILDING,
        FOLLOW,
        MOVE,
    ];
    [
        ("war", [0, 0], WAR),
        ("war, theirs alone", [1, 0], WAR),
        ("war, ours alone", [0, 1], WAR),
        ("peace", [1, 1], PEACE),
        ("allied one way", [1, 2], PEACE),
        (
            "allied",
            [2, 2],
            [GUARD, MOVE, GUARD, MOVE, GUARD, REPAIR, "", GUARD, MOVE],
        ),
    ]
};

/// The stage with the foe seen, and a finished building of slot 1's beside
/// it, seen.
pub(super) fn beside() -> Option<(Stage, ObjId, ObjId)> {
    let (mut s, foe, _) = mapped()?;
    open_sight(&mut s, foe);
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let mut at = sim.units[sim.unit_by_o(1, foe.o).expect("the foe")].pos;
    at.y += 1500;
    let b = sim.add_building(1, at, 0);
    sim.buildings[b].active = true;
    sim.buildings[b].visible |= 1;
    let id = ObjId {
        who: 1,
        o: sim.buildings[b].index,
    };
    Some((s, foe, id))
}

/// What a right click at `id` mints, its selection and relation set first.
fn click(
    s: &mut Stage,
    member: i16,
    id: ObjId,
    foe: ObjId,
    diplo: [i32; 2],
    mods: M,
) -> Vec<Vec<Command>> {
    select(s, member, foe);
    if member == 167 {
        s.d.app.input.selection = vec![s.placed[&GENERAL]];
    }
    press(s, id, diplo, mods)
}

/// The click of [`click`], the selection as it stands.
fn press(s: &mut Stage, id: ObjId, diplo: [i32; 2], mods: M) -> Vec<Vec<Command>> {
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    for (a, b, level) in [(0, 1, diplo[0]), (1, 0, diplo[1])] {
        sim.leaders.at_war[a][b] = level == 0;
        sim.leaders.allied[a][b] = level == 2;
    }
    let pos = match sim.unit_by_o(id.who, id.o) {
        Some(u) => sim.units[u].pos,
        None => {
            let b = |b: &&sim::Building| (b.owner, b.index) == (id.who, id.o);
            sim.buildings.iter().find(b).expect("the building").pos
        }
    };
    let (x, y) = drawn(&s.d.app, pos);
    s.d.app.deliver(Delivered::Modifiers(mods));
    let n = s.d.app.minted.len();
    s.d.click(MouseButton::Right, x, y);
    s.d.app.deliver(Delivered::Modifiers(M::empty()));
    s.d.app.minted[n..].iter().map(|o| o.2.clone()).collect()
}

/// Whether `got` is the run's `hex`; a move's point is where ours' click
/// met the ground.
fn differs(got: &[Vec<Command>], hex: &str, members: &[i16], id: ObjId) -> Option<String> {
    let at = got.iter().flatten().find_map(|c| match c {
        Command::MoveTo { to_x, to_y, .. } => Some((*to_x, *to_y)),
        _ => None,
    });
    let want = match hex {
        "" => vec![],
        hex => vec![renamed(hex, members, id, at.or(Some((0, 0))))],
    };
    (got != want).then(|| format!("{got:?}, not {want:?}"))
}

#[test]
fn a_right_click_asks_what_the_other_leader_is() {
    let Some((mut s, foe, building)) = beside() else {
        return;
    };
    let mut wrong = Vec::new();
    for (relation, diplo, hexes) in ROWS {
        let cells = [
            ("unit", 88, foe, M::empty(), true),
            ("building", 88, building, M::empty(), true),
            ("unit, alt", 88, foe, M::ALT, true),
            ("building, alt", 88, building, M::ALT, true),
            ("unit, Citizen", 1, foe, M::empty(), true),
            ("building, Citizen", 1, building, M::empty(), true),
            ("whole building, Citizen", 1, building, M::empty(), false),
            ("unit, General", 167, foe, M::empty(), true),
            ("building, General", 167, building, M::empty(), true),
        ];
        for ((name, member, id, mods, damaged), hex) in cells.into_iter().zip(hexes) {
            let sim = s.d.app.world.runner.sim_mut_for_a_test();
            let b = |b: &&mut sim::Building| (b.owner, b.index) == (1, building.o);
            let b = sim.buildings.iter_mut().find(b).expect("the building");
            b.hits = 2000;
            b.damage = if damaged { 1200 } else { 0 };
            b.health = b.hits - b.damage;
            let got = click(&mut s, member, id, foe, diplo, mods);
            let me = s.d.app.input.selection[0].o;
            if let Some(e) = differs(&got, hex, &[me], id) {
                wrong.push(format!("{relation}, {name}: {e}"));
            }
            // At peace a press that attacks is told why (item 5685, §155.4).
            let peace = hex.is_empty() && diplo[0] == 1;
            if told(&mut s) != peace {
                wrong.push(format!("{relation}, {name}: told {}", !peace));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(
        wrong.is_empty(),
        "{} of 54:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// Whether the last click said no war's first line, as [`told_of`].
pub(super) fn told(s: &mut Stage) -> bool {
    use crate::frame::feedback::{NoWar, Said};
    told_of(s, &Said::NoWar(NoWar::Declare))
}

/// Whether the last click said `said`, with `S_INVALID_ORDER` once and ahead
/// of nothing else; a line of another text is a failure.
pub(super) fn told_of(s: &mut Stage, said: &crate::frame::feedback::Said) -> bool {
    use crate::frame::feedback::INVALID_ORDER;
    let a = &mut s.d.app;
    let heard = std::mem::take(&mut a.refusals);
    let line = std::mem::take(&mut a.input.feedback.text);
    if line.is_empty() {
        assert!(heard.is_empty(), "{heard:?} with no line");
        return false;
    }
    let want = a.input.feedback.words.text(said);
    assert_eq!((Some(line), heard), (want, vec![INVALID_ORDER]));
    true
}

/// **The picks at peace** (item 5685, §155.4): the Attack pick, the
/// airstrike's with a plane and with none, and the attack on the ground,
/// each ordering nothing and saying why; at war none says a word.
#[test]
fn a_pick_at_peace_says_why_and_orders_nothing() {
    use crate::input::{OPTION_AIRSTRIKE, OPTION_ATTACK_GROUND, OPTION_ATTACK_TO};
    let Some((mut s, foe, _)) = beside() else {
        return;
    };
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let at = sim.units[sim.unit_by_o(1, foe.o).expect("the foe")].pos;
    let theirs = sim::world::Owner::Player(1);
    sim.world
        .set_owner(at.cell(), theirs, sim::world::Owner::None);
    let mut wrong = Vec::new();
    for level in [1, 0] {
        for (member, option) in [
            (88, OPTION_ATTACK_TO),
            (45, OPTION_AIRSTRIKE),
            (88, OPTION_AIRSTRIKE),
            (88, OPTION_ATTACK_GROUND),
        ] {
            select(&mut s, member, foe);
            let sim = s.d.app.world.runner.sim_mut_for_a_test();
            for (a, b) in [(0, 1), (1, 0)] {
                sim.leaders.at_war[a][b] = level == 0;
                sim.leaders.allied[a][b] = false;
            }
            s.d.app.input.picking = Some(option);
            let (x, y) = drawn(&s.d.app, at);
            let n = s.d.app.minted.len();
            s.d.click(MouseButton::Left, x, y);
            let sent = s.d.app.minted.len() - n;
            let got = (sent == 0, told(&mut s));
            if got != (level == 1, level == 1) {
                wrong.push(format!("{member} option {option} at {level}: {got:?}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// Counterintelligence and Bribe, and both arms' two in one package: a
/// Scout's line with a Spy on what another slot has infiltrated, the ally in
/// play and defeated under locked teams.
const COUNTER: &str = "0001010100170500000000000000770200000000000000000000";
const BRIBE: &str = "0001010100170500000000000000750200000000000000000000";
const COUNTER_TWICE: &str = "00020101000000170500000000000000770200000000000000000000000001170500000000000000770200000000000000000000";
const COUNTER_BRIBE: &str = "00020101000000170500000000000000770200000000000000000000000001170500000000000000750200000000000000000000";

/// **The spy arms at peace and on an ally's object** (item 5636,
/// `docs/CLIENT_INPUT.md` §143), each cell the original's package on
/// run1164's packet with the members' types, the two `diplos`, the target's
/// `infiltrated`, slot 0's `leader_flags & 2` and the teams' lock poked
/// (`~/ron-data/right-press/run1164-seat1-spy-infiltrated.tsv`).
#[test]
fn a_spy_s_right_click_asks_the_relation_and_who_is_in() {
    let Some((mut s, foe, building)) = beside() else {
        return;
    };
    // One's own unit, clear of the stage's, which stand on one point.
    let own = {
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        let mut at = sim.units[sim.unit_by_o(1, foe.o).expect("the foe")].pos;
        at.y -= 1500;
        let u = sim.init_unit(0, (CITIZEN - UNIT0) as usize, at);
        ObjId {
            who: 0,
            o: sim.units[u].index,
        }
    };
    const SPY: i32 = 0x3a;
    const SCOUT: i32 = 0x45;
    const COMMANDO: i32 = 0x49;
    // The seat is slot 0: bit 4 is a third slot's, bit 1 the seat's own.
    let mut cells = Vec::new();
    for ty in [SPY, SCOUT, COMMANDO] {
        for inside in [0, 4, 1, 5] {
            for (defeated, locked) in [(false, false), (false, true), (true, true), (true, false)] {
                let state = (inside, defeated, locked);
                for (diplo, unit, plain) in [
                    ([1, 1], FOLLOW, MOVE),
                    ([1, 2], FOLLOW, MOVE),
                    ([2, 2], GUARD, MOVE),
                ] {
                    let (on_unit, on_building) = if diplo != [2, 2] {
                        (unit, plain)
                    } else if ty == SPY && defeated && locked {
                        (BRIBE, BRIBE)
                    } else if inside == 4 {
                        (COUNTER, COUNTER)
                    } else {
                        (unit, plain)
                    };
                    cells.push((vec![ty], foe, diplo, state, on_unit));
                    cells.push((vec![ty], building, diplo, state, on_building));
                }
            }
            // One's own unit: anyone's mark, and never the seat's.
            if inside & 1 == 0 {
                let want = if inside == 0 { GUARD } else { COUNTER };
                cells.push((vec![ty], own, [2, 2], (inside, false, true), want));
            }
        }
    }
    for first in [SCOUT, COMMANDO] {
        for id in [foe, building] {
            for (state, want) in [
                ((4, false, true), COUNTER_TWICE),
                ((4, true, true), COUNTER_BRIBE),
                ((0, true, true), BRIBE),
            ] {
                cells.push((vec![first, SPY], id, [2, 2], state, want));
            }
        }
    }
    let mut wrong = Vec::new();
    let all = cells.len();
    for (types, id, diplo, (inside, defeated, locked), hex) in cells {
        select(&mut s, 1, foe);
        s.d.app.input.selection = types.iter().map(|t| s.placed[t]).collect();
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        sim.ai.lobby.team_style = i32::from(locked);
        sim.leaders.defeated[1] = defeated;
        match sim.unit_by_o(id.who, id.o) {
            Some(u) => sim.units[u].infiltrated = inside,
            None => {
                let b = |b: &&mut sim::Building| (b.owner, b.index) == (id.who, id.o);
                let b = sim.buildings.iter_mut().find(b).expect("the building");
                b.infiltrated = inside;
            }
        }
        let got = press(&mut s, id, diplo, M::empty());
        let members: Vec<_> = types.iter().map(|t| s.placed[t].o).collect();
        if let Some(e) = differs(&got, hex, &members, id) {
            wrong.push(format!(
                "{types:x?} on {id:?}, {diplo:?}, inside {inside}, defeated {defeated}, locked \
                 {locked}: {e}"
            ));
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(
        wrong.is_empty(),
        "{} of {all}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// **The spy arms at war, and the dispatch past them** (item 5657,
/// `docs/CLIENT_INPUT.md` §143.5): each row of the original's table, the
/// members placed in its order, the target's `infiltrated` poked, clicked
/// through the window. The Informer on what the seat has infiltrated is
/// refused; beside a member that attacks the `attack` follows the spells,
/// its `ignore` the arms that took the object; under the reveal an object
/// the seat does not see draws the ground's move in the attack's place. The
/// lone Commando is the control: its type attacks nothing.
#[test]
fn a_spy_s_right_click_at_war_goes_on_to_the_attack() {
    let Some((mut s, foe, building)) = beside() else {
        return;
    };
    let (general, theirs) = {
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        let at = sim.units[sim.unit_by_o(1, foe.o).expect("the foe")].pos;
        let mut place = |ty: i32, dx, dy| {
            let (x, y) = (at.x + dx, at.y + dy);
            let u = sim.init_unit(1, (ty - UNIT0) as usize, sim::Pos { x, y });
            let o = sim.units[u].index;
            ObjId { who: 1, o }
        };
        (place(GENERAL, 0, -1500), place(0x3a, 1500, 0))
    };
    let (mut wrong, mut all) = (Vec::new(), 0);
    let rows = include_str!("spy_war_run1164.tsv").lines();
    for row in rows.filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = row.split('\t').collect();
        let [members, target, sight, inside, hex] = f[..] else {
            panic!("{row}");
        };
        let id = match target {
            "citizen" => foe,
            "bribable" => general,
            "spy" => theirs,
            "building" => building,
            t => panic!("{t}"),
        };
        let types = members.split('+').map(|m| match m {
            "citizen" => CITIZEN,
            "spy" => 0x3a,
            "scout" => 0x45,
            "commando" => 0x49,
            m => panic!("{m}"),
        });
        select(&mut s, 1, foe);
        let selection: Vec<_> = types.map(|t| s.placed[&t]).collect();
        let members: Vec<_> = selection.iter().map(|id| id.o).collect();
        s.d.app.input.selection = selection;
        // The run's seat is slot 1 and the stage's slot 0.
        let inside: u8 = inside.parse().expect("the mark");
        let inside = inside & !2 | (inside & 2) >> 1;
        let seen = sight == "seen";
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        let (infiltrated, visible) = match sim.unit_by_o(id.who, id.o) {
            Some(u) => {
                let u = &mut sim.units[u];
                // A Spy is seen once blown.
                u.blown = seen;
                (&mut u.infiltrated, &mut u.visible)
            }
            None => {
                let b = |b: &&mut sim::Building| (b.owner, b.index) == (id.who, id.o);
                let b = sim.buildings.iter_mut().find(b).expect("the building");
                (&mut b.infiltrated, &mut b.visible)
            }
        };
        *infiltrated = inside;
        *visible = *visible & !1 | u8::from(seen);
        let a = &mut s.d.app;
        a.world.fog = seen.then_some(0);
        a.read_reveal();
        let scene = a.world.runner.scene(Some(0));
        let shown = scene.units.iter().any(|u| u.id == id && u.seen)
            || scene.buildings.iter().any(|b| b.id == id && b.seen);
        assert_eq!(shown, seen, "{row}");
        let mut got = press(&mut s, id, [0, 0], M::empty());
        // The run pokes `drag_form` 0; a Citizen's press here holds its own.
        for c in got.iter_mut().flatten() {
            if let Command::MoveTo { form, .. } = c {
                *form = 0;
            }
        }
        let hex = if hex == "-" { "" } else { hex };
        all += 1;
        if let Some(e) = differs(&got, hex, &members, id) {
            wrong.push(format!("{}: {e}", f[..4].join(" ")));
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert_eq!(all, 107);
    assert!(
        wrong.is_empty(),
        "{} of {all}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
