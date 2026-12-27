//! Item 5678 (`docs/CLIENT_INPUT.md` §160): the right press and the pointer
//! of a Missile Silo with a missile inside over another leader's unit and
//! building, each held to the original's own handler on run1164's packet,
//! the silo posed (`tools/recomp/right_press.py --hold --put`,
//! `~/ron-data/right-press/run1164-seat1-silo-{press,cursor}-*.tsv`).
use super::map_pick::{drawn, mapped, select};
use super::*;

const TOWER: i32 = 0x1ba;
const AIRBASE: i32 = 0x1bf;
const SILO: i32 = 0x208;
const V2: i32 = 0x139;
const NUKE: i32 = 0x13b;

/// What stands selected: the loaded silo, an empty one, a Tower, and an
/// Airbase with a plane inside or nobody.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pick {
    Silo,
    EmptySilo,
    Tower,
    Air,
    EmptyAir,
}
use Pick::{Air, EmptyAir, EmptySilo, Silo, Tower};

/// What the press sends.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Sent {
    Flight,
    Nothing,
    /// The Tower's own gather point.
    Point,
}

#[derive(Clone, Copy, Debug)]
enum State {
    Near,
    Far,
    Peace,
    Ally,
}

/// The original's answer: `(the press, the cursor)`.
fn wanted(sel: &[Pick], nuke: bool, state: State) -> (Sent, i32) {
    let air = sel.contains(&Air) || sel.contains(&EmptyAir);
    match state {
        State::Near => (Sent::Flight, if nuke { 42 } else { 61 }),
        State::Far | State::Peace => (Sent::Nothing, if nuke { 63 } else { 62 }),
        State::Ally if air => (Sent::Flight, 30),
        State::Ally if sel.contains(&Tower) => (Sent::Point, -1),
        State::Ally => (Sent::Nothing, -1),
    }
}

#[test]
fn a_loaded_silo_flies_its_missile() {
    let Some((mut s, foe, _)) = mapped() else {
        return;
    };
    let plane = s.placed[&PLANE];
    select(&mut s, 2022, foe);
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let plane = sim.unit_by_o(0, plane.o).expect("the stage's plane");
    let base = sim.buildings[s.plain].pos;
    let unit_at = sim.units[sim.unit_by_o(1, foe.o).expect("the foe")].pos;
    let building_at = sim::Pos::new(unit_at.x, unit_at.y + 1500);
    let theirs = sim.add_building(1, building_at, 0);
    sim.buildings[theirs].active = true;
    sim.buildings[theirs].ty = Some((BARRACKS - BUILD0) as usize);
    sim.buildings[theirs].visible |= 1;
    let mut stand = |dx: i32, ty: i32| {
        let b = sim.add_building(0, sim::Pos::new(base.x + dx, base.y), 0);
        sim.buildings[b].active = true;
        sim.buildings[b].ty = Some((ty - BUILD0) as usize);
        b
    };
    let own = [
        (Silo, stand(1500, SILO)),
        (EmptySilo, stand(3000, SILO)),
        (Tower, stand(4500, TOWER)),
        (Air, stand(6000, AIRBASE)),
        (EmptyAir, stand(7500, AIRBASE)),
    ];
    let of = |p: Pick| own.iter().find(|o| o.0 == p).expect("stands").1;
    sim.buildings[of(Air)].garrison = vec![plane];
    let missiles = [V2, NUKE].map(|ty| {
        let u = sim.init_unit(0, (ty - UNIT0) as usize, base);
        sim.units[u].on_map = false;
        sim.units[u].inside = Some(of(Silo));
        u
    });
    let building = ObjId {
        who: 1,
        o: sim.buildings[theirs].index,
    };
    let mut flown = missiles.to_vec();
    flown.push(plane);
    let reach: Vec<(usize, i32)> = flown
        .iter()
        .map(|&u| {
            let ty = sim.units[u].ty.expect("typed");
            (ty, sim.tables.unit_types[ty].mana)
        })
        .collect();
    let sels: [&[Pick]; 7] = [
        &[Silo],
        &[Silo, Tower],
        &[Air, Silo],
        &[Silo, Air],
        &[EmptyAir, Silo],
        // Item 5659's: planes aboard beside an empty silo, no missile's.
        &[Air, EmptySilo],
        &[EmptySilo, Air],
    ];
    let (mut wrong, mut cells) = (Vec::new(), 0);
    for sel in sels {
        for (nuke, missile) in [false, true].into_iter().zip(missiles) {
            for state in [State::Near, State::Far, State::Peace, State::Ally] {
                for (id, pos) in [(foe, unit_at), (building, building_at)] {
                    let sim = s.d.app.world.runner.sim_mut_for_a_test();
                    sim.buildings[of(Silo)].garrison = vec![missile];
                    let level = match state {
                        State::Near | State::Far => 0,
                        State::Peace => 1,
                        State::Ally => 2,
                    };
                    sim.set_diplo(0, 1, level);
                    sim.set_diplo(1, 0, level);
                    for &(ty, mana) in &reach {
                        let far = matches!(state, State::Far);
                        sim.tables.unit_types[ty].mana = if far { 1 } else { 10 * mana.max(1) };
                    }
                    let members = Vec::from_iter(sel.iter().map(|&p| sim.buildings[of(p)].index));
                    let a = &mut s.d.app;
                    a.input.selection = members.iter().map(|&o| ObjId { who: 0, o }).collect();
                    a.input.building = true;
                    // A group sent twice goes out empty the second time.
                    a.input.sent = Default::default();
                    (a.camera.loc_x, a.camera.loc_y) = (pos.x as f32, pos.y as f32);
                    let (x, y) = drawn(a, pos);
                    s.d.move_to(x, y);
                    let shown = s.d.app.pointer_number();
                    let n = s.d.app.minted.len();
                    s.d.click(MouseButton::Right, x, y);
                    let got = Vec::from_iter(s.d.app.minted[n..].iter().map(|o| o.2.clone()));
                    let flight = vec![
                        Command::Group {
                            who: 0,
                            objects: members,
                        },
                        Command::Flight {
                            ox: id.o.into(),
                            whom: 1,
                            shift: 0,
                            ctrl: 0,
                            alt: 0,
                            orders: 0xa,
                        },
                    ];
                    let sent = match &got[..] {
                        [] => Some(Sent::Nothing),
                        [one] if *one == flight => Some(Sent::Flight),
                        [one] if matches!(one[1], Command::GatherPoint { .. }) => Some(Sent::Point),
                        _ => None,
                    };
                    cells += 1;
                    let nuke = nuke && sel.contains(&Silo);
                    let want = wanted(sel, nuke, state);
                    if (sent, shown) != (Some(want.0), want.1) {
                        wrong.push(format!(
                            "{sel:?}, a nuke {nuke}, {state:?}, on {id:?}: {got:?}, {shown}; not {want:?}"
                        ));
                    }
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert_eq!(cells, 112);
    assert!(
        wrong.is_empty(),
        "{} of {cells}:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}
