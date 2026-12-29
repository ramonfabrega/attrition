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

/// **Every craft's hover card has its name** (item 5681, the drive of
/// pass-1240's fault 6): a unit of each type a craft is cast from
/// (`craftrules.xml`'s `FROM` and `FROM2`) alone selected, then each
/// building of the seat's own, a Market among them, every cell its bar lays is hovered, and the
/// card's title is the type's own name off the install, never the number's
/// fallback. **Red first**: a craft's `TypeIndex` is in none of the three
/// tables the names read (19 cards of 11 crafts), nor is a sale's good (8).
/// Item 5742 asks the help too, of all 55: 0 of the 45 that have an entry.
#[test]
fn every_craft_s_card_has_its_name() {
    const SIZE: (i32, i32) = (1920, 1080);
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.tick(100);
    let sim = d.app.world.runner.sim_mut_for_a_test();
    sim.tech[0].ages = 9;
    sim.tech[0].tech.iter_mut().for_each(|t| *t = true);
    let from = sim.orders.spells.iter().flat_map(|s| s.from).flatten();
    let casters: std::collections::BTreeSet<i32> = from
        .map(|t| t as i32)
        .filter(|t| sim::core::type_index::is_unit_type(*t))
        .collect();
    assert!(casters.contains(&0x36) && casters.contains(&0x3a));
    let at = sim.units.iter().find(|u| u.owner == 0).expect("a unit").pos;
    let mut selections: Vec<(String, bool, ObjId)> = casters
        .iter()
        .map(|&ty| (format!("unit {ty:#x}"), false, place(&mut d, ty, at)))
        .collect();
    // A Market's sales are typed by their good, which no table held either.
    let markets = |b: &sim::cities::build::BuildType| b.ident == sim::cities::build::Ident::Market;
    let sim = d.app.world.runner.sim_mut_for_a_test();
    let market = sim.tables.build_types.iter().position(markets);
    let mut setup = sim.setup();
    let spot = sim::Pos::new(at.x, at.y + 4_000);
    let market = setup.init_build(0, market.expect("a Market's record"), spot, false);
    setup.activate(market, false, true);
    let own = sim.buildings.iter().filter(|b| b.alive && b.owner == 0);
    selections.extend(own.map(|b| {
        let id = ObjId { who: 0, o: b.index };
        (format!("building {:?}", b.orig_ty), true, id)
    }));
    d.tick(200);
    let root = crate::driven::install_path();
    let crafts = rondata::Install::new(&root).crafts().expect("the crafts");
    let names: Vec<&str> = crafts
        .iter()
        .map(|(_, r)| r.text("NAME").unwrap_or("").trim())
        .collect();
    let (mut hovered, mut wrong) = (std::collections::BTreeSet::new(), Vec::new());
    for (what, building, id) in selections {
        d.app.input.selection = vec![id];
        d.app.input.building = building;
        let cells = crate::frame::laid_cells(&d.app.world, &d.app.input, SIZE);
        let scene = d.app.world.runner.scene(Some(0));
        for cell in &cells {
            let Some(tip) = crate::playfeel::tooltip_for_hover(
                Some(cell.rect.centre()),
                std::slice::from_ref(cell),
                &d.app.world.names,
                &scene,
                d.app.world.runner.sim(),
                0,
                rondata::help::DEFAULT_VERBOSITY,
            ) else {
                continue;
            };
            let ty = cell.slot.ty;
            println!(
                "{what}: option {:#x} type {ty}: {}",
                cell.slot.option, tip.title
            );
            let craft = usize::try_from(ty - sim::ids::spell::FIRST).ok();
            let craft = craft.and_then(|i| names.get(i));
            if craft.is_some() {
                hovered.insert(ty);
            }
            if craft.is_some_and(|n| tip.title != *n) || tip.title.starts_with("TYPE ") {
                wrong.push(format!("{what}, type {ty}: {}", tip.title));
            }
        }
    }
    // The plain row's label, where no bar is laid.
    for (i, n) in names.iter().enumerate() {
        let t = sim::ids::spell::FIRST + i as i32;
        let rect = hud::Rect {
            x: 0,
            y: 0,
            w: 8,
            h: 8,
        };
        let label = hud::SpellButton { t, rect }.label(&d.app.world.names);
        assert_eq!(label, n.to_uppercase());
    }
    assert_eq!(names.len(), 55);
    // The run's slot was in the Modern Age: the radar's upgrade names the
    // Radar, and past the last age the SAM.
    let last = d.app.world.names.tree_id_of_type_index(0x226);
    let sim = d.app.world.runner.sim_mut_for_a_test();
    sim.tech[0].tech[last.expect("the last age")] = false;
    // Item 5742: every craft's card, its first line and its help, under a
    // unit and under a building (`craft_cards.tsv`, the original's run). The
    // control is the General's own train, whose help stood.
    let help = rondata::help::Help::load(&root).expect("the help");
    let scene = d.app.world.runner.scene(Some(0));
    let card = |ty: i32, sel: &[ObjId]| {
        let rect = hud::Rect {
            x: 0,
            y: 0,
            w: 8,
            h: 8,
        };
        let mut slot = crate::frame::slots::Slot::typeless(input::OPTION_SPELL, (0, 0));
        slot.ty = ty;
        craft_card(&d, &scene, sel, &hud::Cell { slot, rect })
    };
    assert!(!card(0x36, &[]).help.is_empty(), "the control");

    let sim = d.app.world.runner.sim();
    let building = sim.buildings.iter().find(|b| b.alive && b.owner == 0);
    let building = building.expect("a building").index;
    let unit = sim.units.iter().find(|u| u.alive() && u.owner == 0);
    let unit = unit.expect("a unit").index;
    let (mut helped, mut with, mut lines) = ([0; 2], [0; 2], [0; 2]);
    let table = include_str!("craft_cards.tsv").lines();
    for l in table.filter(|l| !l.starts_with('#')) {
        let c = Vec::from_iter(l.split('\t'));
        let ty = i32::from_str_radix(&c[0][2..], 16).expect("a type");
        let k = usize::from(c[1] == "building");
        let o = [unit, building][k];
        let tip = card(ty, &[ObjId { who: 0, o }]);
        let want = help.lines(c[3], rondata::help::DEFAULT_VERBOSITY);
        with[k] += usize::from(!want.is_empty());
        helped[k] += usize::from(!want.is_empty() && tip.help == want);
        let first = c[2].trim_matches(['{', '}']);
        lines[k] += usize::from(tip.title == first);
        if tip.help != want || tip.title != first {
            wrong.push(format!(
                "{l}: ours {:?}, {} lines",
                tip.title,
                tip.help.len()
            ));
        }
    }
    println!("CRAFT_CARDS lines {lines:?}, helped {helped:?} of {with:?}");
    println!("{} crafts hovered: {hovered:?}", hovered.len());
    assert!(
        (634..=637).all(|t| hovered.contains(&t)),
        "the General's four"
    );
    assert!(
        [629, 631, 639].iter().all(|t| hovered.contains(t)),
        "the Spy's"
    );
    assert!(wrong.is_empty(), "{} cards: {wrong:#?}", wrong.len());
    assert_eq!((lines, helped, with), ([55, 4], [45, 4], [45, 4]));
}

/// The card of `cell` under the selection `sel`, as the window has it.
fn craft_card(
    d: &Driver,
    scene: &sim::observe::Scene,
    sel: &[ObjId],
    cell: &hud::Cell,
) -> crate::playfeel::Tooltip {
    let of = crate::cards::Of {
        names: &d.app.world.names,
        sim: d.app.world.runner.sim(),
        player: 0,
        verbosity: rondata::help::DEFAULT_VERBOSITY,
        sel,
    };
    let at = Some(cell.rect.centre());
    crate::playfeel::tooltip(at, std::slice::from_ref(cell), scene, &of).expect("a card")
}
