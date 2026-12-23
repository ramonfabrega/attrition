//! Item 5564 (`docs/CLIENT_INPUT.md` §128): six orders by a press, each
//! package held to the one the original's own handler writes on run1164's
//! packet (`tools/recomp/six_orders.py`), byte for byte once the packet's
//! objects are named as the stage's.
use super::*;

/// J, shift J, `\` and G: held here, on `six_orders.py`'s rows.
pub(super) const ENTRIES: [usize; 4] = [188, 189, 190, 329];

const J: i32 = 0x4a;
const G: i32 = 0x47;
const S: i32 = crate::wholekey::SHIFT;
const C: i32 = crate::wholekey::CTRL;
const Q: i32 = crate::wholekey::STOP_SPELL_KEY;

pub(super) fn bytes(hex: &str) -> Vec<u8> {
    let pair = |i| u8::from_str_radix(&hex[i..i + 2], 16).expect("hex");
    (0..hex.len()).step_by(2).map(pair).collect()
}

/// The original's package with its objects renamed: `(the packet's o, the
/// stage's o, the stage's uid)`.
pub(super) fn renamed(hex: &str, names: &[(i16, i16, i16)]) -> Vec<Command> {
    let of = |o: i16| *names.iter().find(|n| n.0 == o).expect("a named object");
    let mut cmds = rondata::commands::decode(&bytes(hex)).expect("the original's package");
    for c in &mut cmds {
        match c {
            Command::Group { objects, .. } => objects.iter_mut().for_each(|o| *o = of(*o).1),
            Command::Unqueue { o, uid, .. } => {
                let n = of(*o as i16);
                (*o, *uid) = (i32::from(n.1), n.2);
            }
            _ => {}
        }
    }
    cmds
}

const EJECT: &str = "1a00000000ffffffffffffffffffffffff";
/// Shift J's: `back_to_work` 1 (item 5577, §131).
const WORK: &str = "1a01000000ffffffffffffffffffffffff";

/// **The four keys, 45 presses of the original's**: `(the selection, the
/// key, the package; empty where it sends none)`. A decided game sends none
/// on any of them (the same run).
fn table() -> Vec<(&'static str, i32, String)> {
    let mut t = vec![
        ("none", J, String::new()),
        ("citizen", J, String::new()),
        ("citizen", G, String::new()),
        ("capital", J, format!("000100d007{EJECT}")),
        ("capital", G, String::new()),
        ("airbase", J, format!("000100d107{EJECT}")),
        ("airbase", G, "000100d10724".into()),
        ("airbase", G | S, String::new()),
        ("both", J, format!("000200d007d107{EJECT}")),
        ("both", G, "000200d007d10724".into()),
        ("foreign", J, String::new()),
        ("barge", J, format!("0001000100{EJECT}")),
        ("fleet", J, format!("0001000100{EJECT}")),
        ("none", J | S, String::new()),
        ("citizen", J | S, String::new()),
        ("capital", J | S, format!("000100d007{WORK}")),
        ("airbase", J | S, format!("000100d107{WORK}")),
        ("both", J | S, format!("000200d007d107{WORK}")),
        ("foreign", J | S, String::new()),
        ("barge", J | S, String::new()),
        ("fleet", J | S, String::new()),
    ];
    for (m, slot) in [(0, "ff"), (S, "fb"), (C, "f6"), (S | C, "fb")] {
        t.extend([
            ("none", Q | m, String::new()),
            ("foreign", Q | m, String::new()),
            ("citizen", Q | m, "00010001001d".into()),
            ("two", Q | m, "000200010002001d0000001d".into()),
            ("carrier", Q | m, "300000000001000000000000000800".into()),
            (
                "capital",
                Q | m,
                format!("3000000000d0070000{slot}ffffff0000"),
            ),
        ]);
    }
    t
}

#[test]
fn eject_scramble_and_stop_spell_write_the_original_s_packages() {
    let Some(mut s) = stage(true) else {
        return;
    };
    let at = s.d.app.world.runner.sim().units[0].pos;
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let mut lay = |who: sim::Player, ty: i32| {
        let u = sim.init_unit(who, (ty - UNIT0) as usize, at);
        ObjId {
            who,
            o: sim.units[u].index,
        }
    };
    let (barge, fleet) = (lay(0, input::EJECTS[1]), lay(0, input::EJECTS[0]));
    let theirs = lay(1, CITIZEN);
    let base = Needs {
        sel: Sel::Building(input::AIRPORT),
        page: None,
        armed: false,
        upgrade: None,
        learned: true,
    };
    let mut wrong = Vec::new();
    let rows = table();
    for decided in [false, true] {
        for (name, key, hex) in &rows {
            s.set(&base, decided);
            let sim = s.d.app.world.runner.sim_mut_for_a_test();
            let b = |i: usize| ObjId {
                who: 0,
                o: sim.buildings[i].index,
            };
            let (capital, plain) = (b(s.capital), b(s.plain));
            let (held, first): (Vec<ObjId>, i16) = match *name {
                "none" => (vec![], 1),
                "citizen" => (vec![s.placed[&CITIZEN]], 1),
                "two" => (vec![s.placed[&CITIZEN], s.placed[&SOLDIER]], 1),
                "carrier" => (vec![s.placed[&CARRIER]], 1),
                "barge" => (vec![barge], 1),
                "fleet" => (vec![fleet], 1),
                "foreign" => (vec![theirs], 1),
                "capital" => (vec![capital], 2000),
                "airbase" => (vec![plain], 2001),
                _ => (vec![capital, plain], 2000),
            };
            let mut names = Vec::new();
            for (id, k) in held.iter().zip(first..) {
                let uid = if id.o >= 2000 {
                    sim.buildings[sim.building_by_o(id.who, id.o).unwrap()].uid
                } else {
                    let u = sim.unit_by_o(id.who, id.o).unwrap();
                    sim.units[u].num_queued = i16::from(*name == "carrier");
                    sim.units[u].uid
                };
                names.push((k, id.o, uid as i16));
            }
            let i = &mut s.d.app.input;
            i.building = first >= 2000;
            i.selection = held;
            i.sent = Default::default();
            let n = s.d.app.minted.len();
            s.press(*key);
            let got = &s.d.app.minted[n..];
            let want = match hex.as_str() {
                h if h.is_empty() || decided => vec![],
                h => vec![renamed(h, &names)],
            };
            let ours: Vec<_> = got.iter().map(|o| o.2.clone()).collect();
            let same = ours
                .iter()
                .zip(&want)
                .all(|(a, b)| rondata::commands::encode(a) == rondata::commands::encode(b));
            if ours != want || !same {
                wrong.push(format!(
                    "{name} {key:#x} decided {decided}: {ours:?}, not {want:?}"
                ));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(
        wrong.is_empty(),
        "{} of {}:\n{}",
        wrong.len(),
        2 * rows.len(),
        wrong.join("\n")
    );
    assert_eq!(rows.len(), 45);
}
