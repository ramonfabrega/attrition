//! Item 5585 (`docs/CLIENT_INPUT.md` §134): the minimap's two buttons with a
//! pick armed, each package held to the one the original's own handlers write
//! on run1164's packet (`tools/recomp/map_pick.py`), byte for byte once the
//! packet's objects are named as the stage's.
use super::six::renamed;
use super::*;
use input::{OPTION_PATROL as PATROL, PARADROP};

/// A pixel of the minimap and the world point it names on a map of 46,080
/// square (`driven::map_right`, §127), the run's `--point`.
const AT: (i32, i32) = (485, 996);
const POINT: (i32, i32) = (24990, 24845);

/// Where the main view's pointer was left before the minimap's press: the
/// box `Console::find_target` searches.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Left {
    /// Over nothing (the run's `off`).
    Off,
    /// On another slot's unit, which the fog hides and the reveal names
    /// (`on`).
    Foe,
    /// The same, the seat's own fog open on it (`seen`).
    Seen,
}
use Left::{Foe, Off, Seen};

/// What a left press does: the package (empty: none), whether the pick
/// stands after, and whether the camera takes the press.
type Did = (&'static str, bool, bool);

/// `(arm, the packet's member, the option, the pointer, the key, the run's
/// answer)`.
type Case = (&'static str, i16, Option<i32>, Left, char, Did);

const MOVE: &str = "0001015800079e6100000d6100000000000000000000010200ff00";
const ON_GROUND: &str = "0001015800099e6100000d61000002";
const FOLLOW: &str = "00010158001e010000000000000002000000";
const ATTACK_0_1: &str = "00010158000401000000000000000000000002000000";
const ATTACK_TO: &str = "0001015800079e6100000d61000000000000000000000202ffff00";

/// `~/ron-data/map-pick/run1164.tsv`'s left presses.
fn table() -> Vec<Case> {
    use input::{
        OPTION_AIRSTRIKE as AIR, OPTION_ATTACK_GROUND as GROUND, OPTION_ATTACK_TO as ATTACK,
        OPTION_MOVE_TO as GO, OPTION_REPAIR as REPAIR,
    };
    const GATHER: i32 = frame::slots::OPTION_GATHER;
    let gather = "000101e607169e6100000d6100000000000000000000";
    vec![
        ("none", 88, None, Off, ' ', ("", false, true)),
        ("none", 88, None, Foe, ' ', ("", false, true)),
        ("repair", 1, Some(REPAIR), Off, ' ', ("", true, true)),
        (
            "attack_to",
            88,
            Some(ATTACK),
            Off,
            ' ',
            (ATTACK_TO, false, false),
        ),
        (
            "attack_to",
            88,
            Some(ATTACK),
            Foe,
            ' ',
            (MOVE, false, false),
        ),
        (
            "attack_to",
            88,
            Some(ATTACK),
            Off,
            's',
            (
                "0001015800079e6100000d61000000000000000000000201ffff00",
                true,
                false,
            ),
        ),
        (
            "attack_to",
            88,
            Some(ATTACK),
            Off,
            'c',
            (ATTACK_TO, false, false),
        ),
        ("move_to", 88, Some(GO), Off, ' ', (MOVE, false, false)),
        (
            "move_to",
            88,
            Some(GO),
            Foe,
            ' ',
            ("00010158001e010000000000000002000000", false, false),
        ),
        (
            "move_to",
            88,
            Some(GO),
            Off,
            's',
            (
                "0001015800079e6100000d6100000000000000000000010100ff00",
                true,
                false,
            ),
        ),
        (
            "patrol",
            88,
            Some(PATROL),
            Off,
            ' ',
            ("00010158000a9e6100000d61000002", false, false),
        ),
        (
            "patrol",
            88,
            Some(PATROL),
            Foe,
            ' ',
            ("00010158000a9e6100000d61000002", false, false),
        ),
        (
            "patrol",
            88,
            Some(PATROL),
            Off,
            's',
            ("00010158000a9e6100000d61000001", true, false),
        ),
        (
            "attack_ground",
            88,
            Some(GROUND),
            Off,
            ' ',
            ("0001015800099e6100000d61000002", false, false),
        ),
        (
            "attack_ground",
            88,
            Some(GROUND),
            Off,
            's',
            ("0001015800099e6100000d61000001", false, false),
        ),
        (
            "airstrike",
            88,
            Some(AIR),
            Off,
            ' ',
            (
                "00010158000b9e6100000d61000002000000000000000000000000000000",
                false,
                false,
            ),
        ),
        (
            "airstrike",
            88,
            Some(AIR),
            Off,
            's',
            (
                "00010158000b9e6100000d61000001000000000000000000000000000000",
                true,
                false,
            ),
        ),
        (
            "airstrike",
            45,
            Some(AIR),
            Off,
            ' ',
            ("0001012d000a9e6100000d61000002", false, false),
        ),
        (
            "airstrike",
            45,
            Some(AIR),
            Foe,
            ' ',
            (
                "0001012d001c01000000000000000000000000000000000000000a000000",
                false,
                false,
            ),
        ),
        (
            "gather",
            2022,
            Some(GATHER),
            Off,
            ' ',
            (gather, false, false),
        ),
        (
            "gather",
            2022,
            Some(GATHER),
            Off,
            's',
            (gather, true, false),
        ),
        (
            "gather",
            2022,
            Some(GATHER),
            Off,
            'c',
            (gather, true, false),
        ),
        (
            "spell",
            88,
            Some(input::OPTION_SPELL),
            Off,
            ' ',
            ("", false, false),
        ),
        (
            "attack_ground",
            88,
            Some(GROUND),
            Foe,
            ' ',
            (ON_GROUND, false, false),
        ),
        ("airstrike", 88, Some(AIR), Foe, ' ', (MOVE, false, false)),
        (
            "gather",
            2022,
            Some(GATHER),
            Foe,
            ' ',
            (gather, false, false),
        ),
        (
            "attack_to",
            88,
            Some(ATTACK),
            Seen,
            ' ',
            (ATTACK_0_1, false, false),
        ),
        ("move_to", 88, Some(GO), Seen, ' ', (FOLLOW, false, false)),
        (
            "airstrike",
            88,
            Some(AIR),
            Seen,
            ' ',
            (ATTACK_0_1, false, false),
        ),
    ]
}

/// The window pixel the main view draws `p` at.
pub(super) fn drawn(a: &App, p: sim::Pos) -> (i32, i32) {
    let (scene, terrain) = (a.world.runner.scene(None), a.world.runner.terrain());
    let view = input::View {
        matrix: a.camera.to_screen_matrix(),
        screen: pinned_screen(),
        size: a.size(),
        scene: &scene,
        terrain: &terrain,
        sim: Some(a.world.runner.sim()),
        cells: &[],
        bar: false,
    };
    view.pixel(p.x, p.y, view.ground_z(p.x, p.y))
}

/// The stage with the minimap laid, and slot 1's citizen beside slot 0's.
pub(super) fn mapped() -> Option<(Stage, ObjId, (i32, i32))> {
    let mut s = stage(true)?;
    let t = s.d.app.world.runner.terrain();
    let side = |n: i32| n * input::TILES_PER_CELL * input::TILE;
    let extent = (side(t.width), side(t.height));
    s.d.app.world.minimap = Some(minimap::Background {
        rgba: Vec::new(),
        extent,
    });
    s.d.app.camera = s.camera;
    let bare = bare_ground(&mut s.d);
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let mut at = sim.units[0].pos;
    at.x += 900;
    let u = sim.init_unit(1, (CITIZEN - UNIT0) as usize, at);
    let foe = ObjId {
        who: 1,
        o: sim.units[u].index,
    };
    Some((s, foe, bare))
}

/// The packet's member as the stage's: the selection, and its names for
/// [`renamed`] beside the target's.
pub(super) fn select(s: &mut Stage, member: i16, foe: ObjId) -> Vec<(i16, i16, i16)> {
    let sel = match member {
        2022 => Sel::Building(BARRACKS),
        45 => Sel::Unit(PLANE),
        1 => Sel::Unit(CITIZEN),
        _ => Sel::Unit(CATAPULT),
    };
    let base = Needs {
        sel,
        page: None,
        learned: true,
        armed: false,
        upgrade: None,
    };
    s.set(&base, false);
    s.d.app.camera = s.camera;
    s.d.app.input.sent = Default::default();
    let id = s.d.app.input.selection[0];
    vec![(member, id.o, 0), (1, foe.o, 0)]
}

/// The run's package as the stage's: its objects renamed, its target slot 0
/// the stage's slot 1, its point the pixel's own on the stage's map.
fn expected(hex: &str, names: &[(i16, i16, i16)], point: (i32, i32)) -> Vec<Vec<Command>> {
    expected_at(hex, names, POINT, point)
}

/// [`expected`] of a run whose point was `run`.
pub(super) fn expected_at(
    hex: &str,
    names: &[(i16, i16, i16)],
    run: (i32, i32),
    point: (i32, i32),
) -> Vec<Vec<Command>> {
    if hex.is_empty() {
        return vec![];
    }
    let mut cmds = renamed(hex, names);
    let target = i32::from(names.last().expect("the target").1);
    for c in &mut cmds {
        match c {
            Command::Group { who, .. } => *who = 0,
            Command::MoveTo { to_x, to_y, .. }
            | Command::Patrol { to_x, to_y, .. }
            | Command::AttackGround { to_x, to_y, .. }
            | Command::LaunchPatrol { to_x, to_y, .. }
            | Command::GatherPoint {
                x: to_x, y: to_y, ..
            } => {
                assert_eq!((*to_x, *to_y), run);
                (*to_x, *to_y) = point;
            }
            Command::Attack { ox, whom, .. }
            | Command::SiegeAttack { ox, whom, .. }
            | Command::Follow { ox, whom, .. }
            | Command::Flight { ox, whom, .. } => {
                assert_eq!((*ox, *whom), (1, 0));
                (*ox, *whom) = (target, 1);
            }
            c => panic!("{c:?} is not in the run"),
        }
    }
    vec![cmds]
}

/// Slot 0's bit of `foe`'s `visible`, `UnitData::is_seen@00607a60`'s last
/// arm: the seat sees it.
pub(super) fn open_sight(s: &mut Stage, foe: ObjId) {
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let u = sim.unit_by_o(foe.who, foe.o).expect("the foe");
    sim.units[u].visible |= 1;
}

fn arm(s: &mut Stage, option: Option<i32>) {
    match option {
        Some(input::OPTION_SPELL) => s.d.app.input.casting = Some(PARADROP),
        // Its own arm, which clears `placing_gather_points` (`do_gather`).
        Some(o @ frame::slots::OPTION_GATHER) => s.d.app.input(input::Event::Pick(o)),
        o => s.d.app.input.picking = o,
    }
}

/// **A left press on the minimap with a pick armed** (`WorldMap::on_left_down
/// @008c79b0` :29-51): the pick's order at the map's point, the target looked
/// for where the main view's pointer was left, no camera and no capture; with
/// none armed, or one the map does not take, the camera's press.
#[test]
fn a_left_press_on_the_minimap_gives_the_armed_pick_s_order() {
    let Some((mut s, foe, bare)) = mapped() else {
        return;
    };
    let mut wrong = Vec::new();
    let rows = table();
    for &(name, member, option, left, key, (hex, stands, camera)) in &rows {
        let names = select(&mut s, member, foe);
        if left == Seen {
            open_sight(&mut s, foe);
        }
        arm(&mut s, option);
        let a = &mut s.d.app;
        a.input.mods.shift = key == 's';
        a.input.mods.ctrl = key == 'c';
        let pos = {
            let sim = a.world.runner.sim();
            sim.units[sim.unit_by_o(foe.who, foe.o).expect("the foe")].pos
        };
        let from = if left == Off { bare } else { drawn(a, pos) };
        let hidden = !a
            .world
            .runner
            .scene(Some(0))
            .units
            .iter()
            .any(|u| u.id == foe && u.seen);
        assert_eq!(hidden, left != Seen, "{name} {left:?}: the foe's sight");
        let point = a.minimap_point(AT.0, AT.1).expect("on the map");
        s.d.move_to(from.0, from.1);
        s.d.move_to(AT.0, AT.1);
        let eye = |a: &App| (a.camera.loc_x, a.camera.loc_y);
        let (n, was) = (s.d.app.minted.len(), eye(&s.d.app));
        s.d.press(MouseButton::Left);
        let a = &s.d.app;
        let got: Vec<_> = a.minted[n..].iter().map(|o| o.2.clone()).collect();
        let did = (a.input.armed(), eye(a) != was);
        let held = a.minimap_held && a.mouse_capture.is_some();
        let want = expected(hex, &names, point);
        let same = got.len() == want.len()
            && got
                .iter()
                .zip(&want)
                .all(|(a, b)| rondata::commands::encode(a) == rondata::commands::encode(b));
        if !same || did != (stands, camera) || held != camera {
            wrong.push(format!(
                "{name} {member} {left:?} {key:?}: {got:?} (armed, camera) {did:?} held {held}, \
                 not {want:?} {:?}",
                (stands, camera)
            ));
        }
        s.d.release(MouseButton::Left);
        s.d.app.input.mods = Default::default();
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(
        wrong.is_empty(),
        "{} of {}:\n{}",
        wrong.len(),
        rows.len(),
        wrong.join("\n")
    );
    assert_eq!(rows.len(), 29);
}

/// **A right release on the minimap with a pick armed**
/// (`WorldMap::on_right_up@008c7050` :71, :254): the pick gone and nothing
/// ordered, whichever pick it is; with none, the move.
#[test]
fn a_right_release_on_the_minimap_drops_the_armed_pick() {
    let Some((mut s, foe, bare)) = mapped() else {
        return;
    };
    let mut wrong = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for (name, member, option, ..) in table() {
        if !seen.insert((name, member)) {
            continue;
        }
        let names = select(&mut s, member, foe);
        arm(&mut s, option);
        s.d.move_to(bare.0, bare.1);
        let n = s.d.app.minted.len();
        s.d.click(MouseButton::Right, AT.0, AT.1);
        let a = &s.d.app;
        let got: Vec<_> = a.minted[n..].iter().map(|o| o.2.clone()).collect();
        let point = a.minimap_point(AT.0, AT.1).expect("on the map");
        // The map's own move writes -1/-1 where the pick's writes the form.
        let hex = "0001015800079e6100000d61000000000000000000000102ffff00";
        let want = expected(if option.is_none() { hex } else { "" }, &names, point);
        if got != want || a.input.armed() {
            wrong.push(format!(
                "{name} {member}: {got:?} armed {}, not {want:?}",
                a.input.armed()
            ));
        }
        // Off the map the bound comes first: no order, and the pick stands
        // (:65-:71; the pass of 2026-12-24, C4).
        if option.is_some() {
            select(&mut s, member, foe);
            arm(&mut s, option);
            let a = &mut s.d.app;
            let n = a.minted.len();
            assert_eq!(a.minimap_point(900, 300), None);
            a.map_right_up((900, 300));
            if a.minted.len() != n || !a.input.armed() {
                wrong.push(format!("{name} {member}: off the map"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(
        wrong.is_empty(),
        "{} of {}:\n{}",
        wrong.len(),
        seen.len(),
        wrong.join("\n")
    );
    assert_eq!(seen.len(), 10);
}
