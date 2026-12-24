//! Item 5592 (`docs/CLIENT_INPUT.md` §138): the overview's status button and
//! the ping's arm, each held to what the original's own handlers did on
//! run1164's packet (`tools/recomp/two_presses.py`).
use super::*;
use diplomacy::{Act, Click, Diplomacy};

/// Insert: held here, not on the filed table of `every_answered_row`.
pub(super) const ENTRIES: [usize; 1] = [wholekey::PING.0];

/// The run's rows on slot 2: the word before the press, the package.
const STATUS: [(i32, &str); 8] = [
    (-1, "450001000304050607"),
    (0, "450001010304050607"),
    (1, "450001020304050607"),
    (2, "450001000304050607"),
    (3, "450001040304050607"),
    (5, "450001060304050607"),
    (254, "450001ff0304050607"),
    (255, "450001000304050607"),
];

/// **A press on the overview's status button writes `chat_set`**
/// (`IFaceDiplo::on_button_clicked@00800160` :33-:46): the word one up, 3
/// alone to 0, the other seven as they stand; and a word the simulation
/// takes on the next frame, under the button's next caption. **Seen red**
/// with the wrap at 2.
#[test]
fn the_status_button_writes_the_original_s_chat_set() {
    let Some(mut s) = stage(false) else {
        return;
    };
    let me = s.d.app.input.player;
    let others = Diplomacy::others(s.d.app.world.runner.sim(), me);
    assert!(!others.is_empty());
    s.d.key(named(NamedKey::F9));
    let mut wrong = Vec::new();
    for &whom in &others {
        assert_ne!(whom, me);
        for (word, hex) in STATUS {
            let mut words: [i32; 8] = std::array::from_fn(|i| i as i32);
            words[usize::from(whom)] = word;
            let sim = s.d.app.world.runner.sim_mut_for_a_test();
            sim.leaders.taunts[usize::from(me)].chat_status = Some(words);
            // The run's package with its slot 2 as `whom`.
            let run = six::bytes(hex);
            let mut want: Vec<u8> = vec![0x45, 0, 1, 2, 3, 4, 5, 6, 7];
            assert_eq!((run[1..3].to_vec(), &run[4..]), (vec![0, 1], &want[4..]));
            want[1 + usize::from(whom)] = run[3];
            let n = s.d.app.issued.len();
            press_line(&mut s.d, Act::Do(whom, Click::Status));
            let got: Vec<Vec<u8>> = s.d.app.issued[n..]
                .iter()
                .flat_map(|o| &o.2)
                .map(|c| rondata::commands::encode(std::slice::from_ref(c)))
                .collect();
            if got != [want.clone()] {
                wrong.push(format!("{whom} {word}: {got:02x?}, not {want:02x?}"));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // The words it starts from, pressed around.
    let whom = others[0];
    s.d.app
        .world
        .runner
        .sim_mut_for_a_test()
        .process_chat_set(me, [0; 8]);
    let mut seen = Vec::new();
    for _ in 0..4 {
        let lines = s.d.app.diplomacy_lines();
        let of = format!("[Chat with {}: ", diplomacy::name(whom));
        let line = lines.iter().find_map(|l| l.strip_prefix(&of));
        seen.push(line.expect("a status button").to_string());
        press_line(&mut s.d, Act::Do(whom, Click::Status));
        let frame = s.d.app.world.runner.frame();
        step_past(&mut s.d, frame + 1);
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert_eq!(seen, ["on]", "off]", "blocked]", "on]"]);
    assert_eq!(s.d.app.world.runner.sim().chat_status(me, whom), 1);
}

/// **Insert arms the ping** (`Options::do_ping@0071c0e0`; the run's 6 rows):
/// nothing selected, a unit or a building, the game open or decided, and no
/// order; Escape drops it. A seat out of an open game is refused. **Seen red**
/// with the arm cut.
#[test]
fn insert_arms_the_ping() {
    let Some(mut s) = stage(false) else {
        return;
    };
    let mut wrong = Vec::new();
    for sel in [
        None,
        Some(Sel::Unit(CITIZEN)),
        Some(Sel::Building(BARRACKS)),
    ] {
        for decided in [false, true] {
            let base = needs_nothing();
            let held = sel.unwrap_or(base.sel);
            s.set(&Needs { sel: held, ..base }, decided);
            if sel.is_none() {
                s.d.app.input.selection.clear();
            }
            let before = s.d.app.minted.len();
            s.press(wholekey::PING.1);
            let i = &s.d.app.input;
            if i.picking != Some(input::OPTION_PING) || s.d.app.minted.len() != before {
                wrong.push(format!("decided {decided}: {:?}", i.picking));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    s.set(&needs_nothing(), false);
    s.press(wholekey::PING.1);
    s.press(0x1b);
    assert_eq!(s.d.app.input.picking, None, "Escape");
    let me = usize::from(s.d.app.input.player);
    s.d.app.world.runner.sim_mut_for_a_test().leaders.defeated[me] = true;
    s.press(wholekey::PING.1);
    let _ = std::fs::remove_dir_all(&s.saves);
    assert_eq!(s.d.app.input.picking, None, "a seat out of the game");
}

fn needs_nothing() -> Needs {
    Needs {
        sel: Sel::Unit(CITIZEN),
        page: None,
        armed: false,
        upgrade: None,
        learned: false,
    }
}
