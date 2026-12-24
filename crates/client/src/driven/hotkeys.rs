//! **The hot-key group's keys, by a press** (item 5509, `docs/PLAY.md` P32,
//! `docs/CLIENT_INPUT.md` §116): each row of the original's table
//! (tools/recomp/window_keys.py) pressed
//! on each of the eighteen keys through [`App::deliver`], and its whole
//! effect read back: the selection, the armed pick, the build page, the
//! camera, the pause and what was minted.
//!
//! A shifted digit is handed as its symbol with the bare digit beside it, as
//! winit names it (C5): `ch("1")` under shift would pass under the fault.
use super::*;
use rondata::commands::Command;
use sim::groups::hotkey::HotKey;
use sim::observe::ObjId;
use winit::keyboard::ModifiersState as M;

const KEYS: u8 = 18;
/// The table's rows pressed.
const P32: usize = 293 + 60 + SEATS;
/// [`seats`]' presses.
const SEATS: usize = 6 * 8 + 3 * 18 + 3 * 10;

/// What stands after a press, and the orders it minted.
#[derive(Clone, Debug, PartialEq)]
struct After {
    selection: Vec<i16>,
    building: bool,
    armed: bool,
    page: Option<i32>,
    camera: (i32, i32),
    /// `parallel_distance`, whole.
    zoom: i32,
    pan: Option<(i32, i32)>,
    paused: bool,
    /// The diplomacy screen: shut, the overview, or a leader's negotiation.
    screen: Option<Option<u8>>,
    /// The leader looked at, the one ordered for, and the drawn console.
    seat: [u8; 3],
    minted: Vec<Vec<Command>>,
}

struct Stage {
    d: Driver,
    /// Three citizens, and two soldiers' captains: a slot holds a soldier's
    /// whole squad, and the client's selection its captain alone.
    units: [i16; 3],
    squads: [i16; 2],
    capital: i16,
    ms: u64,
}

fn stage() -> Option<Stage> {
    stage_of(0)
}

/// The stage with `more` seats of the computer's on the page.
fn stage_of(more: usize) -> Option<Stage> {
    let mut d = Driver::page()?;
    let roster = rondata::lobby::Roster::read(&d.app.args.install).expect("the roster");
    let page = d.app.page.as_mut().expect("the page");
    for _ in 0..more {
        let add = rondata::lobby::Event::AddSeat;
        page.choices.apply(&add, &roster).expect("a seat more");
    }
    d.start();
    d.tick(0);
    let sim = d.app.world.runner.sim_mut_for_a_test();
    let at = sim.units.iter().find(|u| u.owner == 0).expect("a unit").pos;
    let mut unit = |ty: i32| {
        let i = sim.init_unit(0, (ty - rondata::load::BASE_UNITTYPES) as usize, at);
        sim.units[i].index
    };
    let units = [0x32; 3].map(&mut unit);
    let squads = [82; 2].map(&mut unit);
    let own = |b: &&sim::Building| b.owner == 0 && b.alive;
    // The driver's game starts revealed, and the table's worlds are not.
    d.app.world.fog = Some(0);
    let sim = d.app.world.runner.sim();
    let capital = sim.buildings.iter().find(own).expect("a capital").index;
    Some(Stage {
        d,
        units,
        squads,
        capital,
        ms: 0,
    })
}

impl Stage {
    /// The selection, with a pick armed and a build page open, far from
    /// everything the slots hold.
    fn set(&mut self, list: &[i16], building: bool) {
        let a = &mut self.d.app;
        a.input.selection = list.iter().map(|&o| ObjId { who: 0, o }).collect();
        a.input.building = building;
        a.input.picking = Some(input::OPTION_MOVE_TO);
        a.input.page = Some(0);
        a.input.line = None;
        a.input.menu = false;
        a.input.paused = false;
        // No group sent yet: a group ordered twice running rides empty.
        a.input.sent = input::Sent::default();
        a.camera.loc_x = 9000.0;
        a.camera.loc_y = 9000.0;
        a.camera.parallel_distance = 13_905.87;
        a.feel.pan_to = None;
        a.diplomacy.close();
    }

    fn clear(&mut self, group: i32, screen: Option<(f32, f32)>) {
        let (x, y) = screen.unwrap_or((-1.0, -1.0));
        let key = HotKey {
            group,
            clear: 1,
            valid: i32::from(screen.is_some()),
            loc: (x.to_bits(), y.to_bits()),
            zoom: if screen.is_some() { 5 } else { 0 },
        };
        let sim = self.d.app.world.runner.sim_mut_for_a_test();
        assert!(sim.process_hotkey(0, key));
    }

    /// A pair stored on `key` as a person stores it.
    fn store(&mut self, key: u8, pair: [i16; 2], num: i32) {
        self.set(&pair, false);
        self.press(key, M::CONTROL, false);
        for _ in 0..40 {
            self.ms += 100;
            self.d.tick(self.ms);
            let slot = self.d.app.world.runner.sim().hotkey_slot(key.into());
            if slot.is_some_and(|s| s.num == num) {
                return;
            }
        }
        let sim = self.d.app.world.runner.sim();
        panic!(
            "the store on key {key} reached no slot: frame {}, playing {}, page {}, {:?}, {:?}",
            self.d.app.world.runner.frame(),
            self.d.app.playing,
            self.d.app.page.is_some(),
            sim.hotkey_slot(key.into()),
            self.d.app.minted.last(),
        );
    }

    fn press(&mut self, key: u8, mods: M, pad: bool) -> After {
        let n = self.d.app.minted.len();
        let (named_or_char, bare) = if key >= 10 {
            (named(wholekey::F_KEYS[usize::from(key) - 10]), None)
        } else {
            let digit = char::from(b'0' + key);
            let symbol = b")!@#$%^&*("[usize::from(key)] as char;
            let shown = if mods.contains(M::SHIFT) && !pad {
                symbol
            } else {
                digit
            };
            (ch(&shown.to_string()), Some(digit))
        };
        let hand = |down| Delivered::Key {
            key: named_or_char.clone(),
            bare,
            pad: pad.then_some(key),
            down,
        };
        self.d.app.deliver(Delivered::Modifiers(mods));
        self.d.app.deliver(hand(true));
        self.d.app.deliver(hand(false));
        self.d.app.deliver(Delivered::Modifiers(M::empty()));
        self.after(n)
    }

    fn after(&self, n: usize) -> After {
        let (a, i) = (&self.d.app, &self.d.app.input);
        After {
            selection: i.selection.iter().map(|id| id.o).collect(),
            building: i.building,
            armed: i.picking.is_some(),
            page: i.page,
            camera: (a.camera.loc_x as i32, a.camera.loc_y as i32),
            zoom: a.camera.parallel_distance as i32,
            pan: a.feel.pan_to,
            paused: i.paused,
            screen: a.diplomacy.open.then_some(a.diplomacy.whom),
            seat: [i.player, i.play, a.world.console],
            minted: a.minted[n..].iter().map(|o| o.2.clone()).collect(),
        }
    }
}

/// Normalize only identities and coordinates. The seven packet units are
/// stand-ins for the three citizens or the ordered six members of a slot.
/// The camera's displacement from the first unit is preserved.
fn expected(s: &Stage, case: &str, key: u8, actors: &[i16]) -> After {
    let row = key_oracle::answer("p32", &format!("{case} {key}"));
    assert!(row.returned && row.entry < 0, "{case} {key}: {row:?}");
    let unit = |o: i16| match o {
        2000 => s.capital,
        _ => {
            actors[[1, 2, 5, 6, 7, 8, 10]
                .iter()
                .position(|&x| x == o)
                .expect("packet unit")]
        }
    };
    let sim = s.d.app.world.runner.sim();
    let at = sim.units[sim.unit_by_o_open(0, s.units[0]).unwrap()].pos;
    let capital = sim.buildings[sim.building_by_o(0, s.capital).unwrap()].pos;
    let coords = |(x, y)| match (x, y) {
        (6240, 30048) => (capital.x, capital.y),
        (_, 28296) => (at.x + x - 4200, at.y),
        _ => (x, y),
    };
    let mut orders = row.package.clone();
    for cmd in &mut orders {
        if let Command::Group { objects, .. } = cmd {
            for o in objects {
                *o = unit(*o);
            }
        }
    }
    After {
        selection: row.selected.iter().copied().map(unit).collect(),
        building: row.building,
        armed: row.panel[0] != 0,
        page: (row.panel[1] == 1).then_some(row.panel[2]),
        camera: coords(row.camera),
        zoom: match row.zoom {
            4 => 13905,
            5 => 10429,
            6 => 6952,
            x => panic!("level {x}"),
        },
        pan: row.pan.map(coords),
        paused: orders
            .iter()
            .any(|c| matches!(c, Command::Pause { state: 1 })),
        // No row of the packet's opens the diplomacy screen or moves the
        // console off leader 0; those are `nations` and `seats`.
        screen: None,
        seat: [0; 3],
        minted: if orders.is_empty() {
            vec![]
        } else {
            vec![orders]
        },
    }
}

/// **P32.** Every case on every key, including the six presses intercepted
/// by the original key map (counted in the packet, outside P32).
#[test]
fn a_hot_key_does_by_a_press_what_the_original_s_table_says() {
    let Some(mut s) = stage() else {
        return;
    };
    let [a, b, c] = s.units;
    let capital = s.capital;
    let mut wrong = Vec::new();
    let mut rows = 0;
    let mut check = |s: &mut Stage, case: &str, key: u8, held: &[i16], squad: &[i16]| {
        let row = key_oracle::answer("p32", &format!("{case} {key}"));
        if row.entry >= 0 {
            assert_eq!(case, "alt");
            return;
        }
        s.set(held, held == [capital]);
        if let Some(off) = match case {
            "point" => Some(0),
            "near" => Some(0x480),
            "far" | "pan" => Some(0x480 + 1),
            _ => None,
        } {
            let sim = s.d.app.world.runner.sim();
            let at = sim.units[sim.unit_by_o_open(0, a).unwrap()].pos;
            s.d.app.camera.loc_x = (at.x + off) as f32;
            s.d.app.camera.loc_y = at.y as f32;
            s.d.app.feel.pan_to = (case == "pan").then_some((1, 1));
        }
        let mut mods = M::empty();
        for (bit, m) in [(1, M::SHIFT), (2, M::CONTROL), (4, M::ALT)] {
            if (row.raw >> 16) & bit != 0 {
                mods |= m;
            }
        }
        let pad = case == "pad";
        let vk = if key >= 10 {
            0x70 + key - 10
        } else if pad {
            0x60 + key
        } else {
            0x30 + key
        };
        assert_eq!(row.raw & 0xffff, i32::from(vk));
        let want = expected(
            s,
            case,
            key,
            if squad.is_empty() { &s.units } else { squad },
        );
        let got = s.press(key, mods, pad);
        rows += 1;
        if got != want {
            wrong.push(format!("{case} {key}: {got:?} for {want:?}"));
        }
    };
    check(&mut s, "start", 10, &[a], &[]);
    for key in 0..KEYS {
        let group = i32::from(key);
        s.clear(group, None);
        for case in ["store", "store_screen", "clear", "alt", "pad"] {
            if case == "pad" && key >= 10 {
                continue;
            }
            check(
                &mut s,
                case,
                key,
                if case == "store_screen" {
                    &[]
                } else {
                    std::slice::from_ref(&a)
                },
                &[],
            );
        }
        s.clear(group, None);
        for case in ["empty", "shift_empty"] {
            check(&mut s, case, key, &[a], &[]);
        }
        s.clear(group, Some((4000., 5000.)));
        for case in ["screen", "shift_screen"] {
            check(&mut s, case, key, &[a], &[]);
        }
        s.store(key, s.squads, 6);
        let members =
            s.d.app
                .world
                .runner
                .sim()
                .hotkey_slot(key.into())
                .unwrap()
                .list
                .clone();
        assert_eq!(members.len(), 6);
        // The third actor is the selection before the press.
        let actors = [
            members[0], members[1], c, members[2], members[3], members[4], members[5],
        ];
        check(&mut s, "squads", key, &[c], &actors);
        s.store(key, [a, b], 2);
        for case in ["group", "add"] {
            check(&mut s, case, key, &[c], &[]);
        }
        check(&mut s, "other", key, &[capital], &[]);
        for case in ["point", "near", "far", "pan"] {
            check(&mut s, case, key, &[a, b], &[]);
        }
    }
    // The rows of `seat_keys.py` (§116.7 to §116.9), which the packet of
    // `window_keys.py`, a console on leader 0, has not.
    let mut red: std::collections::BTreeMap<&str, Vec<String>> = Default::default();
    let mut judge = |case: &'static str, key: u8, got: &After, want: &After| {
        rows += 1;
        if got != want {
            red.entry(case)
                .or_default()
                .push(format!("key {key}: {got:?}\n    for {want:?}"));
        }
    };
    nations(&mut judge);
    seats(&mut judge);
    for (case, lines) in &red {
        println!("RED {case}: {} keys, {}", lines.len(), lines[0]);
    }
    println!(
        "P32: {rows} rows, {} red, {} cases red",
        wrong.len(),
        red.len()
    );
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!((rows, red.len()), (P32, 0), "rows, and cases red");
}

/// **Alt and each digit** in a game of four, `seat_keys.py`'s worlds
/// (§116.7, seven leaders of run2538's and run2821's packets): the leader
/// each digit opens, or nothing.
fn nations(judge: &mut dyn FnMut(&'static str, u8, &After, &After)) {
    let Some(mut s) = stage_of(2) else {
        return;
    };
    let a = s.units[0];
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    assert_eq!(sim.leaders.endgame.len(), 4, "the seats");
    // Team style 1 locks the teams; the lobby's own seats are on none.
    sim.ai.lobby.team_style = 1;
    // The table's own seat, slot 1: the digit is no slot.
    let ids = |sim: &sim::Sim, me| [0, 1, 2, 3, 4].map(|l| crate::hotkeys::nation_id(sim, me, l));
    sim.leaders.team = vec![8; 4];
    assert_eq!(ids(sim, 1), [Some(1), Some(0), Some(2), Some(3), None]);
    sim.leaders.team = vec![8, 0, 8, 0];
    assert_eq!(ids(sim, 1), [Some(2), Some(0), Some(3), Some(1), None]);
    // Each world, and the leaders digits 1, 2 and 3 open.
    let worlds: [(&'static str, [Option<u8>; 3]); 6] = [
        ("alt, all met", [Some(1), Some(2), Some(3)]),
        ("alt, leader 1 not met", [None, Some(2), Some(3)]),
        ("alt, leader 1 defeated", [None, Some(2), Some(3)]),
        ("alt, leader 3 a teammate", [Some(3), Some(1), Some(2)]),
        ("alt, the screen up", [Some(1), Some(2), Some(3)]),
        ("alt, a declaration to confirm", [None; 3]),
    ];
    for (case, opens) in worlds {
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        for l in 0..4 {
            sim.leaders.treaties[0][l] |= 1;
        }
        sim.leaders.treaties[0][1] &= !i32::from(case == "alt, leader 1 not met");
        sim.leaders.defeated[1] = case == "alt, leader 1 defeated";
        let mate = case == "alt, leader 3 a teammate";
        sim.leaders.team = vec![if mate { 0 } else { 8 }, 8, 8, if mate { 0 } else { 8 }];
        for digit in 0..10 {
            s.set(&[a], false);
            let screen = &mut s.d.app.diplomacy;
            match case {
                "alt, the screen up" => screen.open(),
                "alt, a declaration to confirm" => {
                    screen.open();
                    screen.confirm = Some(diplomacy::Confirm { whom: 2, level: 0 });
                }
                _ => {}
            }
            let mut want = s.after(s.d.app.minted.len());
            let whom = usize::from(digit)
                .checked_sub(1)
                .and_then(|n| *opens.get(n)?);
            if whom.is_some() {
                (want.armed, want.page, want.screen) = (false, None, Some(whom));
            }
            let got = s.press(digit, M::ALT, false);
            judge(case, digit, &got, &want);
        }
    }
}

/// **An F key on another leader's console, and the way home**
/// (`seat_keys.py`'s `seat`, `out`, `back` and `home` rows, §116.8 and
/// §116.9), in a game of four: leader 2 defeated, nobody at 4 to 7.
fn seats(judge: &mut dyn FnMut(&'static str, u8, &After, &After)) {
    let Some(mut s) = stage_of(2) else {
        return;
    };
    let a = s.units[0];
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    sim.leaders.defeated[2] = true;
    for l in 0..4 {
        for m in 0..4 {
            sim.leaders.treaties[l][m] |= 1;
        }
    }
    let first: Vec<Option<(i32, i32)>> = (0..4)
        .map(|l| {
            let b = sim.building_by_o(l, 2000)?;
            Some((sim.buildings[b].pos.x, sim.buildings[b].pos.y))
        })
        .collect();
    assert!(first.iter().all(Option::is_some), "each leader's capital");
    // Each world, and whether an F key opens on a computer's leader.
    let worlds = [
        ("F, neither bit", false),
        ("F, revealed", true),
        ("F, decided", true),
        ("F, the person out", true),
        ("F, revealed, from leader 1", true),
        ("F, decided, from leader 1", true),
    ];
    let world = |s: &mut Stage, case: &str| {
        let app = &mut s.d.app;
        app.world.fog = (!case.contains("revealed")).then_some(0);
        let leaders = &mut app.world.runner.sim_mut_for_a_test().leaders;
        leaders.victory_checked = case.contains("decided");
        leaders.defeated[0] = case.contains("person out");
    };
    let seat = |s: &mut Stage, l: u8, held: &[i16]| {
        s.d.app.input.player = l;
        s.d.app.input.play = l;
        s.d.app.world.console = l;
        s.set(held, held == [2000]);
        for id in &mut s.d.app.input.selection {
            id.who = l;
        }
    };
    for (case, opens) in worlds {
        world(&mut s, case);
        for l in 0..8u8 {
            let from = u8::from(case.ends_with("leader 1"));
            s.clear(10 + i32::from(l), None);
            seat(&mut s, from, &[if from == 1 { 2000 } else { a }]);
            let mut want = s.after(s.d.app.minted.len());
            (want.armed, want.page) = (false, None);
            (want.selection, want.building) = (vec![], false);
            if l == 0 || (l < 4 && opens) {
                (want.selection, want.building) = (vec![2000], true);
                want.camera = first[usize::from(l)].expect("asserted");
                want.seat = [l; 3];
            }
            let got = s.press(10 + l, M::empty(), false);
            judge(case, 10 + l, &got, &want);
        }
    }
    // Leader 1's console: every hot key empties the selection.
    for (case, mods) in [
        ("a computer's console, plain", M::empty()),
        ("a computer's console, ctrl", M::CONTROL),
        ("a computer's console, shift", M::SHIFT),
    ] {
        world(&mut s, "neither");
        for key in 0..KEYS {
            seat(&mut s, 1, &[2000]);
            let mut want = s.after(s.d.app.minted.len());
            (want.armed, want.page) = (false, None);
            (want.selection, want.building) = (vec![], false);
            // Home, by F1, which opens on the person's own leader.
            if key == 10 && mods.is_empty() {
                (want.selection, want.building) = (vec![2000], true);
                want.camera = first[0].expect("asserted");
                want.seat = [0; 3];
            }
            let got = s.press(key, mods, false);
            judge(case, key, &got, &want);
        }
    }
    // Home by alt and the person's digit, 1 from leader 1's console: the
    // camera stands. Leader 3 is 3; leader 2, out of the game, opens none.
    for case in ["alt home", "alt home, decided", "alt home, the person out"] {
        world(&mut s, case);
        for digit in 0..10 {
            seat(&mut s, 1, &[2000]);
            let mut want = s.after(s.d.app.minted.len());
            if digit == 1 && case != "alt home, the person out" {
                (want.armed, want.page, want.seat) = (false, None, [0; 3]);
                (want.selection, want.building) = (vec![], false);
            } else if digit == 3 {
                (want.armed, want.page, want.screen) = (false, None, Some(Some(3)));
            }
            let got = s.press(digit, M::ALT, false);
            judge(case, digit, &got, &want);
        }
    }
}

/// **An order goes out under the leader the console is on**, in a revealed
/// live game (§116.8's `issue_halt` rows): the package is leader 1's, its
/// group names leader 1, and the kept file takes it. The bar follows, and
/// the next game opens on the person's own seat.
#[test]
fn an_order_from_another_leader_s_console_is_that_leader_s() {
    let Some(mut s) = stage() else {
        return;
    };
    s.d.app.world.fog = None;
    s.set(&[], false);
    let bar = |s: &Stage, l| format!("{:?}", frame::tally_lines(&s.d.app.world, l));
    assert_ne!(bar(&s, 0), "", "a bar");
    s.press(11, M::empty(), false);
    assert_eq!(s.d.app.input.player, 1);
    let sim = s.d.app.world.runner.sim();
    let own = |u: &&sim::Unit| u.owner == 1 && u.alive() && u.on_map;
    let unit = sim.units.iter().find(own).expect("leader 1's unit").index;
    s.d.app.input.take(vec![ObjId { who: 1, o: unit }], false);
    let n = s.d.app.minted.len();
    s.d.app.input(input::Event::Halt);
    let (_, play, cmds) = s.d.app.minted[n..].first().expect("an order").clone();
    assert_eq!(play, 1, "the package's player");
    let ride = Command::Group {
        who: 1,
        objects: vec![unit],
    };
    assert_eq!(cmds, [ride, Command::Halt]);
    for _ in 0..10 {
        s.ms += 100;
        s.d.tick(s.ms);
    }
    s.d.app.forget_the_last_game();
    let i = &s.d.app.input;
    assert_eq!((i.player, i.play), (0, 0), "the next game's seat");
}

/// What `tools/recomp/seat_keys.py --under 0` printed on run2821's packet
/// (item 5552, `docs/CLIENT_INPUT.md` §122.3): the person at slot 0, unit 1
/// selected, a pick armed, no slot stored, the end window
/// `Window::modal`. A row is the world and the key capture; a cell is F1, F2,
/// F3, F4, ctrl F2, shift F3, then alt 0 to alt 3: `home` the capital
/// selected and looked at, `clear` the selection emptied, `seatN` the console
/// on leader N with its first building selected, `store` the package
/// [`UNDER_STORE`], `diploN` the negotiation with leader N, and `-` nothing.
/// F2 under the console is the console window's own (`ConsoleWin::
/// on_key_click@007d5fb0`'s case 0x71): `Console::on_key_down` is not asked.
const ORIGINAL_UNDER: &str = "\
live console    ; home - clear clear store - - diplo1 diplo2 diplo3
live none       ; -    - -     -     -     - - -      -      -
decided console ; home - seat2 seat3 store - - diplo1 diplo2 diplo3
decided none    ; -    - -     -     -     - - -      -      -
reveal console  ; home - seat2 seat3 store - - diplo1 diplo2 diplo3
reveal none     ; -    - -     -     -     - - -      -      -";

/// ctrl F2's package in every world: unit 1, and slot 11 stored.
const UNDER_STORE: &str = "0001000100220b0000000000000000000000000080bf000080bf00000000";

/// **Under the `~` console a hot key is the game's, whatever window is
/// modal** (item 5552, §122.3; A-18, reader C's C5). `Window::get_key_window
/// @00a4f5b0` asks the key capture ahead of the modal window and the console
/// hands what it declines to `Console::on_key_down@007cc210`, which asks for
/// no modal window. Each of the run's cells pressed over the end window; then
/// the console's three rows over ours' three other modal windows, whose hold
/// the original's one test is. **Red first**: every key but F2 was dead.
#[test]
fn under_the_console_a_hot_key_is_the_game_s_over_a_modal_window() {
    let Some(mut s) = stage_of(2) else {
        return;
    };
    let a = s.units[0];
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    for l in 0..4 {
        sim.leaders.treaties[0][l] |= 1;
    }
    let first: Vec<(i32, i32)> = (0..4)
        .map(|l| {
            let b = sim.building_by_o(l, 2000).expect("a leader's capital");
            (sim.buildings[b].pos.x, sim.buildings[b].pos.y)
        })
        .collect();
    let bytes: Vec<u8> = (0..UNDER_STORE.len() / 2)
        .map(|i| u8::from_str_radix(&UNDER_STORE[2 * i..2 * i + 2], 16).unwrap())
        .collect();
    let mut store = rondata::commands::decode(&bytes).expect("the run's package");
    for c in &mut store {
        if let Command::Group { objects, .. } = c {
            assert_eq!(*objects, [1], "the packet's unit");
            *objects = vec![a];
        }
    }
    let keys = [
        (10, M::empty()),
        (11, M::empty()),
        (12, M::empty()),
        (13, M::empty()),
        (11, M::CONTROL),
        (12, M::SHIFT),
        (0, M::ALT),
        (1, M::ALT),
        (2, M::ALT),
        (3, M::ALT),
    ];
    let (mut pressed, mut parted) = (0, Vec::new());
    for modal in ["end", "menu", "question", "diplomacy"] {
        for row in ORIGINAL_UNDER.lines() {
            let (state, cells) = row.split_once(';').expect("a row");
            let (world, capture) = state.trim().split_once(' ').expect("two words");
            let console = capture == "console";
            // The run's modal window is the end window: what each other one
            // does with a key of its own is not this table's.
            if modal != "end" && !console {
                continue;
            }
            for (&(key, mods), cell) in keys.iter().zip(cells.split_whitespace()) {
                s.clear(10, None);
                s.clear(11, None);
                s.clear(12, None);
                s.clear(13, None);
                s.set(&[a], false);
                let app = &mut s.d.app;
                (app.input.player, app.input.play, app.world.console) = (0, 0, 0);
                app.world.fog = (world != "reveal").then_some(0);
                let leaders = &mut app.world.runner.sim_mut_for_a_test().leaders;
                leaders.victory_checked = world == "decided";
                app.input.line = console.then(String::new);
                app.input.console = console;
                app.end.open = modal == "end";
                app.input.menu = modal == "menu";
                app.input.quitting = modal == "question";
                if modal == "diplomacy" {
                    app.diplomacy.open();
                }
                let mut want = s.after(s.d.app.minted.len());
                let digit = |c: &str| c.chars().last().and_then(|c| c.to_digit(10)).unwrap() as u8;
                if !matches!(cell, "-" | "store") {
                    (want.armed, want.page) = (false, None);
                }
                match cell {
                    "-" => {}
                    "store" => want.minted = vec![store.clone()],
                    "clear" => want.selection = vec![],
                    c if c.starts_with("diplo") => want.screen = Some(Some(digit(c))),
                    c => {
                        let l = if c == "home" { 0 } else { digit(c) };
                        (want.selection, want.building) = (vec![2000], true);
                        want.camera = first[usize::from(l)];
                        want.seat = [l; 3];
                    }
                }
                let got = s.press(key, mods, false);
                pressed += 1;
                if got != want {
                    parted.push(format!(
                        "{modal}, {state}, {key} {mods:?} {cell}: {got:?}\n    for {want:?}"
                    ));
                }
                let i = &s.d.app.input;
                assert_eq!(
                    (i.console, i.line.is_some()),
                    (console, console),
                    "the console"
                );
            }
        }
    }
    s.d.app.input.quitting = false;
    let first_lines: Vec<&String> = parted.iter().take(12).collect();
    assert!(
        parted.is_empty(),
        "{} of {pressed} presses part: {first_lines:#?}",
        parted.len()
    );
    assert_eq!(pressed, 60 + 3 * 30);
}

/// **The groups page reads ours' own slots** (item 5604,
/// `docs/CLIENT_INPUT.md` §137.4): a squad's figures are counted by their
/// captain, a worker by its `CAT`, and a stored view is a line of its own
/// on an F key too. The names and pictures of the two types are the
/// original's, `tools/recomp/group_names.py`'s rows of 82 and 50.
#[test]
fn the_groups_page_names_what_ours_own_keys_hold() {
    use crate::frame::score::{Item, Spot};
    let Some(mut s) = stage() else {
        return;
    };
    s.store(1, s.squads, 6);
    s.store(2, [s.units[0], s.units[1]], 2);
    s.clear(12, Some((4000., 5000.)));
    let app = &s.d.app;
    let laid = frame::score_lines(&app.world, 0, frame::group_page::GROUPS, (1920, 1080));
    let line = |key: u16| {
        let of = Some(Spot::Group(key));
        let line = laid.iter().find(|l| l.spot.map(|s| s.0) == of)?;
        let words = line.items.iter().find_map(|i| match i {
            Item::Text(_, _, s) => Some(s.as_str()),
            _ => None,
        })?;
        let picture = line.items.iter().find_map(|i| match i {
            Item::Picture(_, _, n) => Some(*n),
            _ => None,
        })?;
        Some((words, picture))
    };
    assert_eq!(line(1), Some(("1st Infantry (1)", 9)));
    assert_eq!(line(2), Some(("2nd Support (2)", 4)));
    assert_eq!(line(3), Some(("Empty (3)", 0x11)));
    assert_eq!(line(12), Some(("Camera (F3)", 0x12)));
    assert_eq!(line(13), None);
    // The sheet has a picture for units alone: 117 and 126 of 9's and 4's
    // texels are lit in the 12 rows no neighbour's picture touches, and
    // none of an empty key's or a view's.
    let f = frame::console_frame(&app.world, 0).expect("the frame");
    let (face, caps) = (f.caption_face.as_ref(), f.caps.as_ref());
    let (face, caps) = (face.expect("the face"), caps.expect("the caps"));
    let art = caps.score.as_ref().expect("the page's art");
    let t = art.compose((1920, 1080), face, &caps.common, &laid);
    let lit = |key: u16| {
        let of = Some(Spot::Group(key));
        let line = laid.iter().find(|l| l.spot.map(|s| s.0) == of);
        let (_, (_, top, right, bottom)) = line.and_then(|l| l.spot).expect("a spot");
        let x = (right - 23) as usize..(right - 3) as usize;
        let rows = top as usize + 4..bottom as usize - 4;
        let at = rows.flat_map(|y| x.clone().map(move |x| (y, x)));
        at.filter(|(y, x)| t.rgba[(y * t.w + x) * 4 + 3] != 0)
            .count()
    };
    assert_eq!([1, 2, 3, 12].map(lit), [117, 126, 0, 0]);
}
