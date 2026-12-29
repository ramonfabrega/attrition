//! Item 5732 (`docs/CLIENT_INPUT.md` §42): the pointer while a pick is
//! armed, each cell the number the original last gave `Cursors::set`, arming
//! by `Options::exec` and then under `Console::on_mouse_move@007cef20`
//! (`~/Library/Caches/attrition/pass-1241/runner-13/e4.tsv`, run1164 seat 1,
//! and `c1.tsv`, run2393 seat 4), posed on the stage.
use super::ally_garrison::{ALLY, On, PICKED, TOLD};
use super::map_pick::drawn;
use super::*;

const SPY: i32 = 0x3a;
const HELICOPTER: i32 = 0x136;
const CITY: i32 = 0x19e;

/// What the row arms, over what selection.
#[derive(Clone, Copy, Debug)]
enum Arm {
    Site(i32),
    Craft(i32),
    Pick(i32),
}
use Arm::*;

/// `e4.tsv`'s eleven options: 33 cells, three targets each.
const ARMED: [(&str, Arm, i32, i32); 11] = [
    ("build a Farm", Site(0x1a1), CITIZEN, 16),
    ("repair", Pick(input::OPTION_REPAIR), CITIZEN, 9),
    ("spell 0x275, a Spy", Craft(0x275), SPY, 31),
    ("patrol", Pick(input::OPTION_PATROL), SOLDIER, 8),
    ("move", Pick(input::OPTION_MOVE_TO), SOLDIER, 40),
    ("attack", Pick(input::OPTION_ATTACK_TO), SOLDIER, 35),
    (
        "attack, a Helicopter",
        Pick(input::OPTION_ATTACK_TO),
        HELICOPTER,
        35,
    ),
    (
        "attack ground",
        Pick(input::OPTION_ATTACK_GROUND),
        CATAPULT,
        5,
    ),
    ("airstrike", Pick(input::OPTION_AIRSTRIKE), PLANE, 10),
    ("gather", Pick(frame::slots::OPTION_GATHER), BARRACKS, 1),
    ("ping", Pick(input::OPTION_PING), SOLDIER, 6),
];

/// `c1.tsv`'s 65 moves by [`TOLD`]'s targets and [`PICKED`]'s selections:
/// 7, or `0x36` over a building that would refuse.
const GARRISON: [[i32; 5]; 13] = {
    const YES: [i32; 5] = [7; 5];
    const NO: [i32; 5] = [0x36; 5];
    const BUT_SIEGE: [i32; 5] = [7, 7, 0x36, 7, 7];
    [
        BUT_SIEGE, // own Tower
        NO,        // full
        BUT_SIEGE, // 4 of 5
        BUT_SIEGE, // unfinished
        YES,       // own city
        NO,        // own Farm, limit 0
        BUT_SIEGE, // ally Tower
        NO,        // full
        YES,       // ally city, unfinished
        NO,        // peace Tower
        NO,        // enemy Tower
        YES,       // own unit
        YES,       // the ground
    ]
};

/// Of the run's 98 cells, those that part. As found 97: the one alike was a
/// plane's airstrike over an enemy, 10 by its press too.
const PARTS: (usize, usize) = (0, 98);

/// **An armed pick's pointer is its own**, whatever it is over; the
/// garrison's alone looks.
#[test]
fn an_armed_option_keeps_its_pointer() {
    let Some(mut set) = ally_garrison::set() else {
        return;
    };
    let sim = set.s.d.app.world.runner.sim_mut_for_a_test();
    let at = sim.units[0].pos;
    let u = sim.init_unit(0, (HELICOPTER - UNIT0) as usize, at);
    let o = sim.units[u].index;
    set.members.insert(HELICOPTER, ObjId { who: 0, o });
    let (theirs, inmates) = (set.b, set.inmates.clone());
    let (mut wrong, mut cells) = (Vec::new(), 0);
    let mut told = |name: String, got: i32, want: i32| {
        cells += 1;
        if got != want {
            wrong.push(format!("{name}: {got}, not {want}"));
        }
    };
    // Slot 1 at war, as the run's enemy; one's own building made a city.
    let own = ally_garrison::Over {
        ty: CITY,
        diplo: [0, 0],
        ..ALLY
    };
    for (name, arm, by, want) in ARMED {
        for over in ["an enemy unit", "one's own city", "the ground"] {
            set.b = set.mine;
            set.pose(own, &[CITIZEN]);
            let a = &mut set.s.d.app;
            let sim = a.world.runner.sim_mut_for_a_test();
            let city = sim.buildings[set.mine].pos;
            let foe = sim.unit_by_o(1, set.foe.o).expect("the foe");
            sim.units[foe].visible |= 1;
            let at = match over {
                "an enemy unit" => sim.units[foe].pos,
                "one's own city" => city,
                _ => sim::Pos::new(city.x, city.y + 1536),
            };
            a.input.building = by == BARRACKS;
            let member = if by == BARRACKS {
                let b = &mut sim.buildings[set.s.plain];
                b.ty = Some((BARRACKS - BUILD0) as usize);
                ObjId { who: 0, o: b.index }
            } else {
                *set.members.get(&by).expect("a member of the type")
            };
            a.input.selection = vec![member];
            match arm {
                Site(ty) => a.input.placing = Some(ty),
                Craft(t) => a.input.casting = Some(t),
                Pick(option) => a.input.picking = Some(option),
            }
            let (x, y) = drawn(a, at);
            set.s.d.move_to(x, y);
            assert!(set.s.d.app.input.armed(), "{name}: the pick stands");
            told(
                format!("{name} over {over}"),
                set.s.d.app.pointer_number(),
                want,
            );
            set.s.d.app.input.exec_no_option();
        }
    }
    for ((name, on, over, _), wants) in TOLD.into_iter().zip(GARRISON) {
        (set.b, set.inmates) = match on {
            On::Mine => (set.mine, set.crew.clone()),
            _ => (theirs, inmates.clone()),
        };
        for (held, want) in PICKED.into_iter().zip(wants) {
            set.pose(over, held);
            let at = set.told_at(on);
            let (x, y) = drawn(&set.s.d.app, at);
            set.s.d.app.input(input::Event::Garrison);
            set.s.d.move_to(x, y);
            assert!(set.s.d.app.input.garrisoning, "{name}: the pick stands");
            told(
                format!("garrison over {name}, {held:x?}"),
                set.s.d.app.pointer_number(),
                want,
            );
            set.s.d.app.input.garrisoning = false;
        }
    }
    // `item-5732/carrier.txt`: Attack armed on Carriers alone, one beside a
    // Citizen, and the ping with nothing selected.
    let attack = Some(input::OPTION_ATTACK_TO);
    for (held, option, want) in [
        (&[CARRIER][..], attack, 10),
        (&[CARRIER, CITIZEN], attack, 35),
        (&[], Some(input::OPTION_PING), 6),
        // Aircraft alone, a Helicopter among them in either order (item 5754).
        (&[PLANE, HELICOPTER], attack, 10),
        (&[HELICOPTER, PLANE], attack, 10),
        (&[HELICOPTER, HELICOPTER], attack, 35),
        (&[HELICOPTER, SOLDIER], attack, 35),
    ] {
        set.pose(ALLY, held);
        set.s.d.app.input.picking = option;
        assert_eq!(set.s.d.app.pointer_number(), want, "{held:x?}");
        set.s.d.app.input.exec_no_option();
    }
    let _ = std::fs::remove_dir_all(&set.s.saves);
    println!("ARMED POINTER {} part of {cells}", wrong.len());
    assert_eq!((wrong.len(), cells), PARTS, "{}", wrong.join("\n"));
}
