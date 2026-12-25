//! Item 5592 (`docs/CLIENT_INPUT.md` §138): the overview's status button and
//! the armed ping, each held to what the original's own handlers did on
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

/// The press and the moves; where it is let go; whether it pings.
type Line<'a> = (&'a [(i32, i32)], (i32, i32), bool);

/// The package of a `ping` at `(x, y)`, as the run writes it.
fn ping((x, y): (i32, i32)) -> Vec<u8> {
    [&[0x32][..], &x.to_le_bytes(), &y.to_le_bytes()].concat()
}

/// **The armed ping on the minimap** (`WorldMap::on_left_down@008c79b0`,
/// `on_mouse_move@008c6f00`, `on_left_up@008c7b40`; the run's `map` rows,
/// live and decided): nothing at the press, no camera and no capture; one
/// `ping` at the point let go under three points kept, and the pick spent.
/// Three kept is the `spline`, not sent (5592a). Let go off the map, nothing,
/// and the pick stands. **Seen red** with
/// the bound of three at two.
#[test]
fn the_armed_ping_on_the_minimap_writes_the_original_s_ping() {
    let Some((mut s, _, _)) = map_pick::mapped() else {
        return;
    };
    let (a, b, c) = ((485, 996), (505, 996), (485, 980));
    for p in [a, b, c] {
        assert!(s.d.app.on_minimap(p), "{p:?}");
    }
    let off = (900, 300);
    assert!(!s.d.app.on_minimap(off));
    let rows: [Line; 5] = [
        (&[a], a, true),
        (&[a, b], b, true),
        (&[a, b, b], b, true),
        (&[a, b, c], c, false),
        (&[c], c, true),
    ];
    let mut wrong = Vec::new();
    for decided in [false, true] {
        for selected in [false, true] {
            for (at, last, pings) in rows {
                s.set(&needs_nothing(), decided);
                if !selected {
                    s.d.app.input.selection.clear();
                }
                let n = s.d.app.minted.len();
                s.press(wholekey::PING.1);
                s.d.move_to(at[0].0, at[0].1);
                let eye = |a: &App| (a.camera.loc_x, a.camera.loc_y);
                let was = eye(&s.d.app);
                s.d.press(MouseButton::Left);
                for p in &at[1..] {
                    s.d.move_to(p.0, p.1);
                }
                let held = s.d.app.minimap_held || s.d.app.mouse_capture.is_some();
                assert!(!held && eye(&s.d.app) == was, "the camera's press");
                assert_eq!(s.d.app.minted.len(), n, "an order before the release");
                s.d.release(MouseButton::Left);
                let point = s.d.app.minimap_point(last.0, last.1).expect("on the map");
                let got: Vec<_> = s.d.app.minted[n..]
                    .iter()
                    .map(|o| rondata::commands::encode(&o.2))
                    .collect();
                let want = if pings { vec![ping(point)] } else { vec![] };
                let stands = s.d.app.input.picking;
                if got != want || stands.is_some() {
                    wrong.push(format!(
                        "{at:?} decided {decided}: {got:02x?} {stands:?}, not {want:02x?}"
                    ));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    // Off the map: nothing, and the pick waits for the next press.
    s.set(&needs_nothing(), false);
    let n = s.d.app.minted.len();
    s.press(wholekey::PING.1);
    s.d.move_to(a.0, a.1);
    s.d.press(MouseButton::Left);
    s.d.app.map_left_up(off);
    assert_eq!(s.d.app.minted.len(), n);
    assert_eq!(s.d.app.input.picking, Some(input::OPTION_PING));
    s.d.release(MouseButton::Left);
    assert_eq!(s.d.app.minted.len(), n, "a release with no line open");
    s.d.click(MouseButton::Left, a.0, a.1);
    assert_eq!(s.d.app.minted.len(), n + 1);
    // Issued, the simulation takes it on the next frame.
    let frame = s.d.app.world.runner.frame();
    step_past(&mut s.d, frame + 1);
    let _ = std::fs::remove_dir_all(&s.saves);
}

/// **The armed ping on the main view** (`Console::down@007cd8f0` :44-:62,
/// `on_left_up@007cde90` :165-:172; read, not run): one `ping` at the ground
/// let go on, held to the map, the selection left as it stood.
#[test]
fn the_armed_ping_on_the_main_view_pings_the_ground() {
    let Some((mut s, _, bare)) = map_pick::mapped() else {
        return;
    };
    s.set(&needs_nothing(), false);
    s.d.app.camera = s.camera;
    let held = s.d.app.input.selection.clone();
    let (w, h) = s.d.app.map_extent().expect("the map's extent");
    let pos = s.d.app.world.runner.sim().units[0].pos;
    let mut on_map = Vec::new();
    for at in [bare, map_pick::drawn(&s.d.app, pos)] {
        let n = s.d.app.minted.len();
        s.press(wholekey::PING.1);
        s.d.click(MouseButton::Left, at.0, at.1);
        let ground =
            s.d.app
                .under_view(|_, v| input::ground_at(v, at.0, at.1))
                .expect("ground");
        let point = (ground.x.clamp(0, w - 1), ground.y.clamp(0, h - 1));
        on_map.push(point == (ground.x, ground.y));
        let got: Vec<_> = s.d.app.minted[n..]
            .iter()
            .map(|o| rondata::commands::encode(&o.2))
            .collect();
        assert_eq!(got, [ping(point)], "{at:?}");
        let a = &s.d.app;
        assert_eq!((a.input.picking, a.dragging), (None, 0));
        assert_eq!(a.input.selection, held);
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert_eq!(on_map, [false, true], "one press off the map and one on it");
}

/// **A ping held on the main view goes out whatever was disarmed meanwhile**
/// (`Console::on_left_up@007cde90` :165 asks `dragging == 4` alone; run,
/// item 5640, §146.1): Escape under the held button, a pick's key, and
/// Insert again each leave the release its one `ping`; the pick armed
/// meanwhile gives no order of its own and is spent with it
/// (`Options::picked_spot@00721c40` :316, :374). **Seen red** on the base.
#[test]
fn a_ping_held_on_the_main_view_outlives_its_pick() {
    let Some((mut s, _, bare)) = map_pick::mapped() else {
        return;
    };
    const ESCAPE: i32 = 0x1b;
    const MOVE_TO: i32 = b'M' as i32;
    let rows = [
        ("Escape", ESCAPE, None),
        ("Move To", MOVE_TO, Some(input::OPTION_MOVE_TO)),
        ("Insert", wholekey::PING.1, Some(input::OPTION_PING)),
    ];
    let mut wrong = Vec::new();
    for (name, key, armed) in rows {
        s.set(&needs_nothing(), false);
        s.d.app.camera = s.camera;
        let held = s.d.app.input.selection.clone();
        let (w, h) = s.d.app.map_extent().expect("the map's extent");
        s.press(wholekey::PING.1);
        s.d.move_to(bare.0, bare.1);
        s.d.press(MouseButton::Left);
        let n = s.d.app.minted.len();
        s.press(key);
        assert_eq!(s.d.app.input.picking, armed, "{name} under the button");
        assert_eq!(s.d.app.minted.len(), n, "{name}: an order at the key");
        let at = s.d.app.cursor;
        let ground =
            s.d.app
                .under_view(|_, v| input::ground_at(v, at.0, at.1))
                .expect("ground");
        let want = ping((ground.x.clamp(0, w - 1), ground.y.clamp(0, h - 1)));
        s.d.release(MouseButton::Left);
        let a = &s.d.app;
        let got: Vec<_> = a.minted[n..]
            .iter()
            .map(|o| rondata::commands::encode(&o.2))
            .collect();
        if got != [want.clone()] || a.input.armed() || a.dragging != 0 {
            wrong.push(format!(
                "{name}: {got:02x?} {:?}, not {want:02x?}",
                a.input.picking
            ));
        }
        assert_eq!(a.input.selection, held, "{name}: the selection");
        // The hold is over: a second release is nobody's.
        let n = a.minted.len();
        s.d.release(MouseButton::Left);
        assert_eq!(s.d.app.minted.len(), n, "{name}: a release with no press");
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **A right press on the minimap takes the held ping away**
/// (`WorldMap::on_right_down@008c7000` writes `dragging` 1 and
/// `on_left_up@008c7b40` :46 asks 4; run, item 5640, §146.2): the left's
/// release sends nothing and the pick stands, for the next press to send.
/// **Seen red** on the base. Beside it what both sides already did (read):
/// Escape under the held button drops the pick and the release sends
/// nothing; a right click drops the armed pick with a selection and
/// leaves it with none, on the minimap and on the main view.
#[test]
fn a_right_press_on_the_minimap_takes_the_held_ping() {
    let Some((mut s, _, bare)) = map_pick::mapped() else {
        return;
    };
    let at = (485, 996);
    assert!(s.d.app.on_minimap(at));
    let armed = Some(input::OPTION_PING);
    s.set(&needs_nothing(), false);
    s.press(wholekey::PING.1);
    s.d.move_to(at.0, at.1);
    let n = s.d.app.minted.len();
    s.d.press(MouseButton::Left);
    s.d.press(MouseButton::Right);
    s.d.release(MouseButton::Left);
    let sent: Vec<_> = s.d.app.minted[n..].iter().map(|o| o.2.clone()).collect();
    assert_eq!((sent, s.d.app.input.picking), (vec![], armed));
    // The left again, the right still down: a line of its own, and sent.
    s.d.click(MouseButton::Left, at.0, at.1);
    let point = s.d.app.minimap_point(at.0, at.1).expect("on the map");
    let sent: Vec<_> = s.d.app.minted[n..]
        .iter()
        .map(|o| rondata::commands::encode(&o.2))
        .collect();
    assert_eq!(sent, [ping(point)]);
    s.d.release(MouseButton::Right);

    s.set(&needs_nothing(), false);
    s.press(wholekey::PING.1);
    s.d.move_to(at.0, at.1);
    let n = s.d.app.minted.len();
    s.d.press(MouseButton::Left);
    s.press(0x1b);
    s.d.release(MouseButton::Left);
    assert_eq!((s.d.app.minted.len(), s.d.app.input.picking), (n, None));

    for (selected, stands) in [(false, armed), (true, None)] {
        for (name, to) in [("minimap", at), ("main view", bare)] {
            s.set(&needs_nothing(), false);
            s.d.app.camera = s.camera;
            if !selected {
                s.d.app.input.selection.clear();
            }
            s.press(wholekey::PING.1);
            let n = s.d.app.minted.len();
            s.d.click(MouseButton::Right, to.0, to.1);
            let a = &s.d.app;
            let sent = a.minted.len() - n;
            assert_eq!(a.input.picking, stands, "{name}, selected {selected}");
            // The main view's click over a selection still orders in ours,
            // which `Console::right_click@007c4e70` :32 does not (5640a).
            if (name, selected) != ("main view", true) {
                assert_eq!(sent, 0, "{name}, selected {selected}");
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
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
