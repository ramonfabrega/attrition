//! Item 5754 (`docs/CLIENT_INPUT.md` §155.5): what an armed option writes on
//! the feedback line, each cell the text `MessageWin::add_instructions
//! @007e9850` was handed by `Options::exec@0072c4b0` and what emptied it
//! after (`~/Library/Caches/attrition/pass-1241/runner-13/`, `e1.tsv`,
//! `e2.txt` and `e3.py`'s caps; the crafts' `pass-1244/runner-5/
//! armed_lines.tsv`; run1164 seat 1), posed on the stage.
use super::*;
use input::Event;

const SPY: i32 = 0x3a;
const COMMANDO: i32 = 0x49;
const HELICOPTER: i32 = 0x136;
const FARM: i32 = 0x1a1;

/// How a row arms: through the client's own door, or by the pick's own
/// where the client offers no cell or key for it.
#[derive(Clone, Debug)]
enum By {
    Event(Event),
    Key(char),
    /// No door of ours: Patrol's button asks `prefs & 2`, and four crafts
    /// have no caster on either stage.
    Arm(input::Arm),
}
use By::{Arm, Event as Ev, Key as Press};

/// The options ours arms, by the slot of `translated_strings.xml` whose text
/// the run read back: the fifteen texts, and the crafts whose text is among
/// them or that no unit of the packet casts.
fn armings() -> Vec<(&'static str, By, i32, usize)> {
    let pick = |o| Ev(Event::Pick(o));
    let craft = |t| Arm(input::Arm::Craft(t));
    vec![
        ("build a Farm", Ev(Event::Place(FARM)), CITIZEN, 3016),
        ("repair", pick(input::OPTION_REPAIR), CITIZEN, 2987),
        ("repair, V", Press('v'), CITIZEN, 2987),
        (
            "patrol",
            Arm(input::Arm::Pick(input::OPTION_PATROL)),
            SOLDIER,
            2983,
        ),
        ("move", pick(input::OPTION_MOVE_TO), SOLDIER, 2979),
        ("attack", pick(input::OPTION_ATTACK_TO), SOLDIER, 2980),
        (
            "attack, planes",
            Arm(input::Arm::Pick(input::OPTION_ATTACK_TO)),
            PLANE,
            2988,
        ),
        (
            "attack, Helicopters",
            Arm(input::Arm::Pick(input::OPTION_ATTACK_TO)),
            HELICOPTER,
            2980,
        ),
        ("attack ground, B", Press('b'), CATAPULT, 2991),
        ("airstrike", pick(input::OPTION_AIRSTRIKE), PLANE, 2988),
        ("garrison", Ev(Event::Garrison), SOLDIER, 2976),
        ("gather", pick(frame::slots::OPTION_GATHER), BARRACKS, 2985),
        ("ping", Ev(Event::ArmPing), SOLDIER, 2992),
        ("Bribe", Ev(Event::Spell(0x275)), SPY, 2969),
        ("Counterintelligence", Ev(Event::Spell(0x277)), SPY, 2975),
        ("Informer", Ev(Event::Spell(0x27f)), SPY, 2971),
        ("Sabotage", Ev(Event::Spell(0x280)), COMMANDO, 2973),
        ("Sniper", Ev(Event::Spell(0x281)), COMMANDO, 2975),
        ("Pilfer", craft(0x276), SPY, 2972),
        ("Assimilate", craft(0x278), SPY, 2975),
        ("Blow Tread", craft(0x282), SPY, 2975),
        ("Paradrop", craft(0x284), SPY, 2974),
    ]
}

/// The gatherers' buildings with their good, as `e3.py` ran them: at its
/// Commerce Cap the line is 3015's, the good's name in it.
const CAPPED: [(i32, usize, &str); 6] = [
    (0x1a1, 0, "Food"),
    (0x1a2, 1, "Timber"),
    (0x1a3, 4, "Metal"),
    (0x1a4, 3, "Knowledge"),
    (0x1a5, 5, "Oil"),
    (0x1a6, 5, "Oil"),
];

/// Of the fifteen texts the run read, those ours says: 0 as found.
const TEXTS: (usize, usize) = (15, 15);

struct Lines {
    s: Stage,
    all: Vec<String>,
    members: BTreeMap<i32, ObjId>,
    bare: (i32, i32),
}

fn lines() -> Option<Lines> {
    let (mut s, _, _) = allied::beside()?;
    let bare = bare_ground(&mut s.d);
    let all = rondata::help::translated_strings(&driven::install()?).expect("the texts");
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let at = sim.units[0].pos;
    let mut members = s.placed.clone();
    for ty in [SPY, COMMANDO, HELICOPTER] {
        let u = sim.init_unit(0, (ty - UNIT0) as usize, at);
        let o = sim.units[u].index;
        members.insert(ty, ObjId { who: 0, o });
    }
    let b = &mut sim.buildings[s.plain];
    b.ty = Some((BARRACKS - BUILD0) as usize);
    members.insert(BARRACKS, ObjId { who: 0, o: b.index });
    Some(Lines {
        s,
        all,
        members,
        bare,
    })
}

impl Lines {
    /// `by` a selection of one `ty`, and the line that stands after.
    fn arm(&mut self, by: By, ty: i32) -> Option<String> {
        let a = &mut self.s.d.app;
        a.input.exec_no_option();
        a.input.building = ty == BARRACKS;
        a.input.selection = vec![self.members[&ty]];
        match by {
            Ev(ev) => a.input(ev),
            Press(k) => self.s.d.key(ch(&k.to_string())),
            Arm(arm) => a.arm_for_a_test(arm),
        }
        self.line()
    }

    fn line(&self) -> Option<String> {
        self.s.d.app.input.instruction().map(String::from)
    }
}

/// **An armed option says what to click**: each of the options ours arms
/// writes the original's own line, and a gatherers' building at its good's
/// cap the cap's.
#[test]
fn an_armed_option_says_what_to_click() {
    let Some(mut l) = lines() else {
        return;
    };
    let (mut wrong, mut met, mut texts) = (Vec::new(), Vec::new(), Vec::new());
    let mut cells = 0;
    let mut told = |name: String, slot: usize, got: Option<String>, want: String| {
        cells += 1;
        texts.push(slot);
        if got.as_ref() == Some(&want) {
            met.push(slot);
        } else {
            wrong.push(format!("{name}: {got:?}, not {want:?}"));
        }
    };
    for (name, by, ty, slot) in armings() {
        let got = l.arm(by, ty);
        assert!(l.s.d.app.input.armed(), "{name}: the option arms");
        told(name.to_string(), slot, got, l.all[slot].clone());
    }
    for (ty, good, name) in CAPPED {
        for at_cap in [false, true] {
            let sim = l.s.d.app.world.runner.sim_mut_for_a_test();
            sim.economy.ledgers[0].over_cap = Default::default();
            if at_cap {
                sim.economy.ledgers[0].over_cap[good] = sim::economy::OverCap::At;
            }
            let got = l.arm(Arm(input::Arm::Site(ty)), CITIZEN);
            let slot = if at_cap { 3015 } else { 3016 };
            let want = l.all[slot].replace("$RESOURCENAME0", name);
            told(
                format!("build {ty:#x}, at its cap {at_cap}"),
                slot,
                got,
                want,
            );
        }
    }
    let _ = std::fs::remove_dir_all(&l.s.saves);
    for v in [&mut met, &mut texts] {
        v.sort_unstable();
        v.dedup();
    }
    // The run's fifteen: two of the crafts' were read there and run since.
    let run = |v: &[usize]| v.iter().filter(|s| ![2972, 2974].contains(s)).count();
    println!(
        "ARMED LINES {} of {}, {} cells",
        run(&met),
        run(&texts),
        cells
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!((run(&met), run(&texts)), TEXTS);
}

/// `e2.txt`'s acts: what empties the line, and what the pick does.
#[derive(Clone, Copy, Debug)]
enum Act {
    /// A left click on the bare ground under shift, ctrl or neither.
    Pick(char),
    /// The same on the minimap.
    MapPick,
    RightClick,
    Option(Event),
    /// `SelectGroup::clear` of the seat's group.
    Taken,
    Said,
    /// A pointer's move, and 900 ticks of the window's clock: nothing.
    Moved,
    Waited,
}

/// **The line has no clock, and any pick's click empties it, spent or not**;
/// so do a right click, an option, a cleared group and a feedback line, and
/// another option armed puts its own.
#[test]
fn an_armed_option_s_line_goes_at_a_click_an_option_and_a_cleared_group() {
    use Act::*;
    let Some(mut l) = lines() else {
        return;
    };
    let attack = input::OPTION_ATTACK_TO;
    let gather = frame::slots::OPTION_GATHER;
    let of = |o| Ev(Event::Pick(o));
    let halt = Option(Event::Halt);
    let moves = Option(Event::Pick(input::OPTION_MOVE_TO));
    let (mut wrong, mut ms) = (Vec::new(), 1000);
    // The slot of the line that stands after, and whether the pick does.
    for (by, ty, act, after, stands) in [
        (of(attack), SOLDIER, Moved, Some(2980), true),
        (of(attack), SOLDIER, Waited, Some(2980), true),
        (of(attack), SOLDIER, Pick(' '), None, false),
        (of(attack), SOLDIER, Pick('s'), None, true),
        (of(attack), SOLDIER, MapPick, None, false),
        (Ev(Event::Garrison), SOLDIER, Pick(' '), None, true),
        (of(input::OPTION_REPAIR), CITIZEN, Pick(' '), None, false),
        (of(input::OPTION_REPAIR), CITIZEN, Pick('c'), None, true),
        (of(gather), BARRACKS, Pick('s'), None, true),
        (of(attack), SOLDIER, RightClick, None, false),
        (of(attack), SOLDIER, halt, None, false),
        (of(attack), SOLDIER, Option(Event::Pause), Some(2980), true),
        (of(attack), SOLDIER, moves, Some(2979), true),
        (of(attack), SOLDIER, Option(Event::Escape), None, false),
        (of(attack), SOLDIER, Taken, None, false),
        (of(attack), SOLDIER, Said, None, true),
        // Armed again over a pick that stands, the line is back.
        (
            of(attack),
            SOLDIER,
            Option(Event::Pick(attack)),
            Some(2980),
            true,
        ),
    ] {
        let name = format!("{by:?}, then {act:?}");
        // Past the double's time: a double under a pick does nothing, and
        // its line stands (§66.6).
        ms += 2000;
        l.s.d.tick(ms);
        let armed = l.arm(by, ty);
        assert!(armed.is_some(), "{name}: the line stands");
        let (x, y) = l.bare;
        let a = &mut l.s.d.app;
        match act {
            Pick(key) => {
                (a.input.mods.shift, a.input.mods.ctrl) = (key == 's', key == 'c');
                l.s.d.click(MouseButton::Left, x, y);
                l.s.d.app.input.mods = Default::default();
            }
            MapPick => a.input(Event::MapPick { x: 9000, y: 9000 }),
            RightClick => l.s.d.click(MouseButton::Right, x, y),
            Option(ev) => a.input(ev),
            Taken => a.input.take(vec![l.members[&SOLDIER]], false),
            Said => {
                use frame::feedback::Said;
                a.input.feedback.say(&Said::Inside, a.world.graphic_tick);
            }
            Moved => l.s.d.move_to(x, y),
            Waited => a.world.graphic_tick += 900,
        }
        let want = after.map(|s: usize| l.all[s].clone());
        let got = (l.line(), l.s.d.app.input.armed());
        if got != (want.clone(), stands) {
            wrong.push(format!("{name}: {got:?}, not {:?}", (want, stands)));
        }
    }
    let _ = std::fs::remove_dir_all(&l.s.saves);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
