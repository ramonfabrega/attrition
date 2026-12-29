//! Item 5742 (`docs/CLIENT_INPUT.md` §154.6): an option's hover card opens
//! with the original's line for the selection's state, and gives its help.
use super::*;
use frame::slots::Slot;

const DOCK: i32 = 0x1b0;
/// The Science whose first level opens the transports.
const SCIENCE: i32 = 0x227;

/// A row of `cards.tsv`.
struct Row {
    line: &'static str,
    option: i32,
    types: Vec<i32>,
    bits: Vec<bool>,
    state: &'static str,
    first: String,
    key: &'static str,
}

fn table() -> Vec<Row> {
    let hex = |t: &str| i32::from_str_radix(&t[2..], 16).expect("a type");
    let row = |line: &'static str| {
        let c = Vec::from_iter(line.split('\t'));
        let types: Vec<i32> = match c[1] {
            "*" => Vec::new(),
            t => t.split(' ').map(hex).collect(),
        };
        let bits = match c[2] {
            "-" => vec![false; types.len()],
            b => b.chars().map(|b| b == '1').collect(),
        };
        Row {
            line,
            option: c[0].parse().expect("an option"),
            types,
            bits,
            state: c[3],
            first: shown(c[4]),
            key: c[5],
        }
    };
    let lines = include_str!("cards.tsv").lines();
    lines.filter(|l| !l.starts_with('#')).map(row).collect()
}

/// A line of the run's with its marks of colour and its icon not drawn.
fn shown(line: &str) -> String {
    let line = line.replace("#ICON27 ", "").replace(" #ICON27", "");
    line.chars().filter(|c| !"{}[]".contains(*c)).collect()
}

/// **An option's card is the original's**: its first line and its help,
/// for every option a bar lays, each hovered on its own cell, and for every
/// row of `cards.tsv` that poses the members' bits, their types, the
/// Science and the Docks. The control is a train's card, whose help stands.
#[test]
fn an_option_s_card_is_the_original_s() {
    let Some(mut s) = stage(true) else {
        return;
    };
    let install = s.d.app.args.install.clone();
    let help = rondata::help::Help::load(&install).expect("the help");
    let lines = |key: &str| help.lines(key, rondata::help::DEFAULT_VERBOSITY);
    let rows = table();
    s.plant(0x1ab);
    let cells = s.cells();
    let train = cells
        .iter()
        .find(|c| c.slot.ty >= UNIT0 && c.slot.ty < BUILD0);
    let train = s.card(train.expect("a train")).expect("its card");
    assert!(!train.help.is_empty(), "the control: {train:?}");

    // Every option a bar lays.
    let mut laid = std::collections::BTreeMap::new();
    s.every_bar(&mut |s: &Stage| {
        for (option, tip) in s.option_cards() {
            let tip = tip.expect("a card");
            laid.entry(option).or_insert_with(Vec::new).push(tip);
        }
    });
    let mut wrong = Vec::new();
    let (mut first, mut helped, mut with) = (0, 0, 0);
    for (option, tips) in &laid {
        let of = Vec::from_iter(rows.iter().filter(|r| r.option == *option));
        assert!(!of.is_empty(), "{option}: no row");
        let title = |t: &crate::playfeel::Tooltip| of.iter().any(|r| r.first == t.title);
        let helps = |t: &crate::playfeel::Tooltip| of.iter().any(|r| lines(r.key) == t.help);
        with += usize::from(!lines(of[0].key).is_empty());
        let (a, b) = (tips.iter().all(title), tips.iter().all(helps));
        first += usize::from(a);
        helped += usize::from(b && !lines(of[0].key).is_empty());
        if !(a && b) {
            wrong.push(format!("option {option}: {:?}", tips[0]));
        }
    }
    println!(
        "OPTION_LINES {first} of {}, helped {helped} of {with}",
        laid.len()
    );

    // Every pose of the table.
    let mut agree = 0;
    for r in &rows {
        s.posed(r);
        let rect = hud::Rect {
            x: 0,
            y: 0,
            w: 8,
            h: 8,
        };
        let slot = Slot {
            disable: i32::from(r.state.contains(' ')),
            ..Slot::typeless(r.option, (0, 0))
        };
        let tip = s.card(&hud::Cell { slot, rect });
        let got = tip.map(|t| (t.title, t.help));
        let want = (r.first.clone(), lines(r.key));
        if got.as_ref() == Some(&want) {
            agree += 1;
        } else {
            wrong.push(format!("{}\n    ours {:?}", r.line, got.map(|g| g.0)));
        }
    }
    // At the help's lowest level a line is the name, and nothing under it;
    // a state's words stand (the same run, its level poked to 1).
    for (option, types, first) in [
        (input::OPTION_HALT, 0x8b, "Halt"),
        (input::OPTION_GARRISON, 0x8b, "Garrison/Heal"),
        (frame::slots::OPTION_DISBAND, 0x8b, "Disband"),
        (frame::slots::OPTION_DISBAND, 0x1ab, "Raze"),
        (frame::slots::OPTION_REPEAT, 0x1bf, "Repeat Orders: OFF"),
        (
            input::OPTION_AUTO_EXPLORE,
            0x8b,
            "Auto Explore: OFF - Click to turn on Auto Explore.",
        ),
    ] {
        s.turned(option, &[types], &[false]);
        let of = crate::cards::Of {
            verbosity: 1,
            ..s.of()
        };
        let names = &s.d.app.world.names;
        let low = names.cards.option(&Slot::typeless(option, (0, 0)), &of);
        assert_eq!(low, Some((first.to_string(), Vec::new())), "{option}");
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("OPTION_CARD_ROWS {agree} of {}", rows.len());
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
    assert_eq!((laid.len(), with), OPTION_CARDS);
}

/// The options a bar lays, and those of them whose key has an entry.
const OPTION_CARDS: (usize, usize) = (28, 23);

impl Stage {
    /// The row's members stood and selected in its order, each with its bit,
    /// and slot 0's Science and Docks as its state has them.
    fn posed(&mut self, r: &Row) {
        if r.types.is_empty() {
            self.select(Sel::City);
            return;
        }
        self.turned(r.option, &r.types, &r.bits);
        let science = self.d.app.world.names.tree_id_of_type_index(SCIENCE);
        let dock = self.d.app.world.names.tree_id_of_type_index(DOCK);
        let sel = self.d.app.input.selection.clone();
        let sim = self.d.app.world.runner.sim_mut_for_a_test();
        sim.tech[0].tech[science.expect("the Science")] = !r.state.starts_with("lacking");
        let civilian = r.state.starts_with("civilian");
        sim.ai.transport[0].civilian = civilian;
        if r.state == "stays" {
            let of = |u: &sim::Unit| u.owner == 0 && u.index == sel[0].o && u.alive();
            let u = sim.units.iter().position(of).expect("the unit");
            sim.units[u].never_transport = true;
        }
        // A Dock of the row's own is not finished where it says none stands.
        let stands = !r.state.ends_with(" 0");
        for b in &mut sim.buildings {
            let is = b.ty.and_then(|t| sim.tables.build_types[t].tree) == dock;
            if b.owner == 0 && b.alive && is {
                b.active = stands;
            }
        }
        if stands && r.types[0] != DOCK && r.state.ends_with(" 1") {
            let at = sim.units[0].pos;
            let mut setup = sim.setup();
            let b = setup.init_build(0, (DOCK - BUILD0) as usize, at, false);
            setup.activate(b, false, true);
        }
    }
}
