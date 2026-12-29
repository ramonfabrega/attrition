//! Item 5753 (`docs/CLIENT_INPUT.md` §154.5, §154.6): a card's first line is
//! the one the original draws, for a typed button, a panel's own, the hot
//! key and a craft's cost behind it, and none at the help's level 0.
use super::*;
use crate::playfeel::Tooltip;
use frame::slots::Slot;

const BARRACKS: i32 = 0x1ab;
const TECH0: i32 = rondata::load::BASE_TECHTYPES;

/// A run's line as our one ink draws it: no mark of colour, no icon.
pub(super) fn drawn(line: &str) -> String {
    crate::cards::plain(line)
}

fn rows(table: &'static str) -> impl Iterator<Item = Vec<&'static str>> {
    let lines = table.lines().filter(|l| !l.starts_with('#'));
    lines.map(|l| l.split('\t').collect())
}

fn hex(t: &str) -> i32 {
    i32::from_str_radix(&t[2..], 16).expect("a type")
}

fn cell(slot: Slot) -> hud::Cell {
    let rect = hud::Rect {
        x: 0,
        y: 0,
        w: 8,
        h: 8,
    };
    hud::Cell { slot, rect }
}

fn typed(option: i32, ty: i32) -> Slot {
    let mut slot = Slot::typeless(option, (0, 0));
    slot.ty = ty;
    slot
}

impl Stage {
    /// The card of `slot` at the help's level `verbosity`.
    fn card_at(&self, slot: Slot, verbosity: i32) -> Option<Tooltip> {
        let of = crate::cards::Of {
            verbosity,
            ..self.of()
        };
        let scene = self.d.app.world.runner.scene(Some(0));
        let at = Some((4, 4));
        crate::playfeel::tooltip(at, &[cell(slot)], &scene, &of)
    }

    /// Slot 0's technologies as the run's lines have slot 1's: each that
    /// says so held, each that says so being researched, no other.
    fn holdings(&mut self) {
        let names = self.d.app.world.names.clone();
        let sim = self.d.app.world.runner.sim_mut_for_a_test();
        let p = &mut sim.tech[0];
        (p.ages, p.epochs, p.discovered, p.epoch) = (0, 0, 0, [0; 4]);
        for r in rows(include_str!("typed.tsv")).filter(|r| r.len() == 6) {
            let ty = hex(r[1]);
            let t = names.tree_id_of_type_index(ty).expect("a technology");
            p.tech[t] = r[2].contains("Already Researched");
            p.queued[t] = i32::from(r[2].contains("(Researching)"));
            let held = i32::from(p.tech[t]);
            match ty - TECH0 {
                0..7 => p.ages += held,
                k @ 7..35 => {
                    p.epochs += held;
                    p.epoch[rondata::rules_section::tech_cat(TECH0 + k) as usize] += held;
                }
                _ => p.discovered += held,
            }
        }
    }
}

/// **A typed button's card opens with the original's line**: all 85
/// technologies by four pairs of ages, and 20 units, upgrades and
/// buildings (`typed.tsv`).
#[test]
fn a_typed_button_s_card_is_the_original_s() {
    let Some(mut s) = stage(true) else {
        return;
    };
    s.plant(BARRACKS);
    s.holdings();
    let (mut typed_of, mut lines) = ([0; 2], [0; 2]);
    let mut wrong = Vec::new();
    for r in rows(include_str!("typed.tsv")) {
        let (option, ty) = (r[0].parse().expect("an option"), hex(r[1]));
        let tech = r.len() == 6;
        let mut whole = true;
        for (k, ages) in [(0, 7), (3, 7), (5, 7), (0, 4)].into_iter().enumerate() {
            let (want, (start, end)) = match r.get(2 + k) {
                Some(&"=") => (r[2], ages),
                Some(line) if tech => (*line, ages),
                Some(line) => (*line, (6, 6)),
                None => break,
            };
            let sim = s.d.app.world.runner.sim_mut_for_a_test();
            let setup = &mut sim.tables.setup;
            (setup.starting_age, setup.ending) = (start, end);
            let tip = s.card_at(typed(option, ty), 2);
            let got = tip.map(|t| t.title);
            lines[1] += 1;
            if got.as_deref() == Some(drawn(want).as_str()) {
                lines[0] += 1;
            } else {
                whole = false;
                wrong.push(format!(
                    "{option} {} {start} {end}: {want}\n    ours {got:?}",
                    r[1]
                ));
            }
        }
        typed_of[0] += usize::from(whole);
        typed_of[1] += 1;
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("TYPED_CARDS {typed_of:?}, lines {lines:?}");
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!((typed_of, lines), TYPED_CARDS);
}

/// (types whose every line agrees, types), (lines that agree, lines).
const TYPED_CARDS: ([usize; 2], [usize; 2]) = ([107, 107], [362, 362]);

/// **A greyed button's line says what it wants** (`grey.tsv`): 482 units and
/// buildings, 35 technologies whose building wants an upgrade, and 11
/// buttons at the help's levels 1 and 3, live and greyed.
#[test]
fn a_greyed_button_says_what_it_wants() {
    let Some(mut s) = stage(true) else {
        return;
    };
    s.plant(BARRACKS);
    s.holdings();
    let setup = &mut s.d.app.world.runner.sim_mut_for_a_test().tables.setup;
    (setup.starting_age, setup.ending) = (6, 6);
    let names = s.d.app.world.names.clone();
    let mut wrong = Vec::new();
    let (mut agree, mut all) = ([0; 2], [0; 2]);
    for r in rows(include_str!("grey.tsv")) {
        if r[0] == "level" {
            let level: i32 = r[1].parse().expect("a level");
            let mut slot = typed(r[2].parse().expect("an option"), hex(r[3]));
            slot.disable = i32::from(r[4] == "1");
            let got = s.card_at(slot, level).map(|t| t.title);
            // Ours, with no icon to draw, has the words at level 1.
            let bare = [
                ("#ICON24, #ICON34", "7 Military, Information Age"),
                ("#ICON25, Social", "6 Civic, Social"),
            ];
            let mut want = r[5].to_string();
            for (icon, words) in bare.iter().filter(|_| level == 1) {
                want = want.replace(icon, words);
            }
            all[1] += 1;
            if got.as_deref() == Some(drawn(&want).trim_end()) || got == Some(drawn(&want)) {
                agree[1] += 1;
            } else {
                wrong.push(format!("{r:?}\n    ours {got:?}"));
            }
            continue;
        }
        let option: i32 = r[0].parse().expect("an option");
        for ty in r[2].split(' ').map(hex) {
            // The Senate's clause is read and not built (item 5753's park
            // a), and the run past the buildings' last type drew no line.
            if ty == 0x1b6 || ty == 0x21f {
                continue;
            }
            let mut slot = typed(option, ty);
            slot.disable = if option == 48 { 4 } else { 1 };
            let got = s.card_at(slot, 2).map(|t| t.title);
            let verb = match option {
                0 => "build",
                47 => "create",
                _ => "research",
            };
            let name = match ty {
                0x19e => "City".to_string(),
                _ => names.of_type_index(ty),
            };
            let behind = if r[1] == "-" { "" } else { r[1] };
            let want = drawn(&format!("Click to {verb} {{{name}}}{behind}"));
            all[0] += 1;
            if got.as_deref() == Some(want.as_str()) {
                agree[0] += 1;
            } else {
                wrong.push(format!("{ty:#x}: {want}\n    ours {got:?}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("GREY_CARDS {agree:?} of {all:?}");
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!((agree, all), GREY_CARDS);
}

/// (the greyed, those at the levels) that agree, and all of them.
const GREY_CARDS: ([usize; 2], [usize; 2]) = ([515, 44], [515, 44]);

/// **The hot key and a craft's cost stand behind the line, and at the
/// help's level 0 there is no card** (`drawn.tsv`): seven cards at each of
/// four levels.
#[test]
fn a_card_s_line_is_the_one_drawn() {
    let Some(mut s) = stage(true) else {
        return;
    };
    let mut agree = [0; 4];
    let mut wrong = Vec::new();
    for r in rows(include_str!("drawn.tsv")) {
        let level: usize = r[0].parse().expect("a level");
        let option: i32 = r[1].parse().expect("an option");
        let ty = r[2].strip_prefix("0x").map_or(-1, |_| hex(r[2]));
        let member = if ty < 0 { 0x8b } else { 0x3a };
        s.turned(option, &[member], &[false]);
        let slot = typed(option, ty);
        let got = s.card_at(slot, level as i32).map(|t| t.title + &t.tail);
        let want = Some(drawn(r[3])).filter(|l| !l.is_empty());
        if got == want {
            agree[level] += 1;
        } else {
            wrong.push(format!("{r:?}\n    ours {got:?}"));
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("DRAWN_CARDS {agree:?}");
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!(agree, [7; 4]);
}

/// **A panel's own button has its card** (`panels.tsv`): the garrison's, the
/// infinite queue's, a queue's entry's and a site's or a group's.
#[test]
fn every_panel_button_has_its_card() {
    let Some(mut s) = stage(true) else {
        return;
    };
    let install = s.d.app.args.install.clone();
    let help = rondata::help::Help::load(&install).expect("the help");
    let (mut agree, mut all) = (0, 0);
    let mut wrong = Vec::new();
    for r in rows(include_str!("panels.tsv")) {
        let option: i32 = r[0].parse().expect("an option");
        let level = r[3].parse().expect("a level");
        let slot = s.panel(option, &Vec::from_iter(r[1].split(' ').map(hex)), r[2]);
        let got = s.card_at(slot, level).map(|t| (t.title, t.help));
        let want = (drawn(r[4]), help.lines(r[5], level));
        all += 1;
        if got.as_ref() == Some(&want) {
            agree += 1;
        } else {
            wrong.push(format!("{r:?}\n    ours {got:?}"));
        }
    }
    // Each is a cell of the window's own, and hovered there.
    s.panel(frame::buttons::OPTION_EJECT, &[BARRACKS], "0x8b");
    let cells = s.cells();
    let out = cells
        .iter()
        .find(|c| c.slot.option == frame::buttons::OPTION_EJECT);
    let out = s.card(out.expect("the garrison's cell")).expect("its card");
    assert!(out.title.starts_with("Bazooka (Garrisoned"), "{out:?}");
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("PANEL_CARDS {agree} of {all}");
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!((agree, all), (36, 36));
}

impl Stage {
    /// The selection and the pose of a row of `panels.tsv`, and its button.
    fn panel(&mut self, option: i32, types: &[i32], pose: &str) -> Slot {
        let bits = Vec::from_iter(pose.chars().map(|c| c == '1'));
        self.turned(0, types, &vec![false; types.len()]);
        let sel = self.d.app.input.selection.clone();
        let sim = self.d.app.world.runner.sim_mut_for_a_test();
        let item = |ty: i32| sim::cities::production::Item {
            ty: (ty - UNIT0) as usize,
            ..Default::default()
        };
        let mut slot = Slot::typeless(option, (0, -1));
        if option == frame::buttons::OPTION_EJECT {
            let ty = hex(&pose[..pose.find(' ').unwrap_or(pose.len())]);
            let u = sim.init_unit(0, (ty - UNIT0) as usize, sim.buildings[self.plain].pos);
            sim.units[u].mana_burn = i16::from(pose.ends_with("burnt"));
            if types[0] >= BUILD0 {
                let b = sim.building_by_o(0, sel[0].o).expect("the building");
                sim.units[u].on_map = false;
                sim.units[u].inside = Some(b);
                sim.buildings[b].garrison = vec![u];
            } else {
                let holder = |x: &sim::Unit| x.alive() && x.owner == 0 && x.index == sel[0].o;
                let holder = sim.units.iter().position(holder).expect("the holder");
                sim.setup().board(u, holder);
            }
            if pose.ends_with("group") {
                slot.grid.1 = ty;
            }
            return slot;
        }
        for (k, id) in sel.iter().enumerate() {
            let Some(b) = sim.building_by_o(0, id.o) else {
                continue;
            };
            let queue = &mut sim.buildings[b].queue;
            queue.items = match option {
                frame::buttons::OPTION_INFINITE => vec![item(0x32)],
                frame::buttons::OPTION_QUEUE => vec![item(hex(pose))],
                _ => Vec::new(),
            };
            queue.infinite = bits.get(k) == Some(&true);
        }
        slot.grid.0 = match option {
            frame::buttons::OPTION_OBJECT => sel[0].o.into(),
            frame::buttons::OPTION_INFINITE => -1,
            _ => 0,
        };
        slot
    }
}

/// **A nation's own unit has the help of the plain one** (`help_names.tsv`):
/// 61 units had none, their `GRAPH` being no entry's name.
#[test]
fn a_nation_s_own_unit_has_its_help() {
    let Some(s) = stage(true) else {
        return;
    };
    let help = rondata::help::Help::load(&s.d.app.args.install).expect("the help");
    let names = &s.d.app.world.names;
    let mut alike = [0; 2];
    for r in rows(include_str!("help_names.tsv")) {
        let want = help.lines(&format!("UNITS/{}", r[1]), 2);
        assert!(!want.is_empty(), "{r:?}: an entry");
        alike[0] += usize::from(names.help_at(hex(r[0]), 2) == want);
        alike[1] += 1;
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("HELP_NAMES {alike:?}");
    assert_eq!(alike, [61, 61]);
}
