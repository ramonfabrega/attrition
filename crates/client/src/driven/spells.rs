//! **P21: the spell keys** (item 5372, `docs/CLIENT_INPUT.md` §73):
//! the 13 `OPTION_SPELL` entries, each pressed through the window's own
//! key path on a started game with one unit of its caster type selected,
//! answer what the craft button answers on the same selection
//! (`Console::exec_keymap@007c2ce0` hands the entry's spell to
//! `Options::do_spell`, the button's arm); the walk takes the first row
//! the selection holds, after the entries ahead of a row on its key
//! (B's 159, item 5417; Y's 162 and 165, item 5442).
use super::*;
use input::{SPELL_KEYS, spell};
use rondata::commands::Command;
use sim::observe::ObjId;

/// A unit of `ty` (a `TypeIndex`) for slot 0 at `at`.
fn place(d: &mut Driver, ty: i32, at: sim::Pos) -> ObjId {
    let sim = d.app.world.runner.sim_mut_for_a_test();
    let i = sim.init_unit(0, (ty - rondata::load::BASE_UNITTYPES) as usize, at);
    ObjId {
        who: 0,
        o: sim.units[i].index,
    }
}

/// The selection, one key, and what it did: the order minted, if any,
/// and the craft armed.
fn press(d: &mut Driver, selection: &[ObjId], key: char) -> (Option<Vec<Command>>, Option<i32>) {
    d.app.input.selection = selection.to_vec();
    d.app.input.casting = None;
    let n = d.app.minted.len();
    d.key(ch(&key.to_string()));
    let order = d.app.minted.get(n).map(|o| o.2.clone());
    (order, d.app.input.casting)
}

#[test]
fn the_original_s_spell_keys_cast_here() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.tick(100);
    {
        // Every technology, in the last age: each caster offers its craft.
        let sim = d.app.world.runner.sim_mut_for_a_test();
        sim.tech[0].ages = 9;
        for t in 0..sim.tech[0].tech.len() {
            sim.tech[0].tech[t] = true;
        }
    }
    let at = {
        let scene = d.app.world.runner.scene(Some(0));
        scene
            .units
            .iter()
            .find(|u| u.owner == 0)
            .expect("a unit")
            .pos
    };
    let mut types: Vec<i32> = SPELL_KEYS.iter().map(|r| r.2).collect();
    types.dedup();
    types.sort_unstable();
    types.dedup();
    let placed: Vec<(i32, ObjId)> = types
        .iter()
        .map(|&ty| (ty, place(&mut d, ty, at)))
        .collect();
    let of = |ty: i32| placed.iter().find(|p| p.0 == ty).expect("placed").1;
    d.tick(200);
    let scene = d.app.world.runner.scene(Some(0));
    let no_point = sim::Pos { x: 0, y: 0 };
    let mut wrong = Vec::new();
    for &(entry, key, ty, t) in &SPELL_KEYS {
        let id = of(ty);
        let craft = scene
            .units
            .iter()
            .find(|u| u.id == id)
            .and_then(|u| u.crafts.iter().find(|c| c.t == t).copied())
            .unwrap_or_else(|| panic!("entry {entry}: type {ty:#x} offers no craft {t:#x}"));
        let got = press(&mut d, &[id], key);
        let want = if craft.targeted {
            (None, Some(t))
        } else {
            let group = Command::Group {
                who: 0,
                objects: vec![id.o],
            };
            (Some(vec![group, spell(t, -1, -1, no_point)]), None)
        };
        // The group may repeat the last one sent (`add_group`): compare
        // the spell and what was armed.
        let last = |o: &Option<Vec<Command>>| o.as_ref().and_then(|c| c.last().cloned());
        println!(
            "entry {entry} {key} on {ty:#x}: targeted {}, armed {:?}, minted {:?}",
            craft.targeted,
            got.1,
            last(&got.0)
        );
        if (last(&got.0), got.1) != (last(&want.0), want.1) {
            wrong.push((entry, key, got.1));
        }
    }
    assert_eq!(wrong, [], "the spell keys that cast nothing, or another");
    // The walk takes the first row the selection holds: the Spy's
    // Informer (379) before the General's Decoy (382) on Y, and the Spy's
    // Bribe (377) before a citizen's B (387, the economic page).
    let (spy, general) = (of(0x3a), of(0x36));
    assert_eq!(
        press(&mut d, &[general, spy], 'y').1,
        Some(0x27f),
        "Y on a Spy and a General"
    );
    assert_eq!(
        press(&mut d, &[of(0x32), spy], 'b').1,
        Some(0x275),
        "B on a citizen and a Spy"
    );
    assert_eq!(
        d.app.input.page, None,
        "B opened the economic page over the Bribe"
    );
    d.app.input.casting = None;
    // A modifier is another entry: shift Q is no spell key.
    d.app.input.mods.shift = true;
    let shifted = press(&mut d, &[general], 'q');
    d.app.input.mods.shift = false;
    assert_eq!(shifted, (None, None), "shift Q cast Forced March");
    // B is 159's, `OPTION_ATTACK_GROUND`, where the select group's
    // `find_leader` member attacks the ground (item 5417, §80.8): the
    // Catapult alone arms the pick; beside the General, the General leads
    // (the lower formation category) and B is the Entrench (383). A Bomber
    // is an air unit's return (162, Y), answered ahead of the General's
    // Ambush (382; item 5442, §90.4): the group's `recall`.
    let catapult = place(&mut d, sim::ids::ty::CATAPULT as i32, at);
    let bomber = place(&mut d, sim::ids::ty::BOMBER as i32, at);
    d.tick(300);
    assert_eq!(
        press(&mut d, &[catapult], 'b'),
        (None, None),
        "B on a Catapult"
    );
    assert_eq!(
        d.app.input.picking,
        Some(input::OPTION_ATTACK_GROUND),
        "B on a Catapult arms the attack-ground pick"
    );
    d.app.input.picking = None;
    let led = press(&mut d, &[general, catapult], 'b');
    assert_eq!(
        led.0.as_ref().and_then(|c| c.last().cloned()),
        Some(spell(0x27d, -1, -1, sim::Pos { x: 0, y: 0 })),
        "B on a General beside a Catapult: the General leads, the Entrench"
    );
    assert_eq!(
        d.app.input.picking, None,
        "B beside the General armed the pick"
    );
    assert_eq!(
        press(&mut d, &[general, bomber], 'y'),
        (
            Some(vec![
                Command::Group {
                    who: 0,
                    objects: vec![general.o, bomber.o],
                },
                Command::Recall,
            ]),
            None
        ),
        "Y beside a Bomber"
    );
}
