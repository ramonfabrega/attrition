//! **The hot-key group's keys, by a press** (item 5509, `docs/PLAY.md` P32,
//! `docs/CLIENT_INPUT.md` §116): each row of the original's table
//! (`tools/recomp/recall_keys.py`, amended by reader C's C2 to C5) pressed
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
const P32: usize = 293 + 60;
const NONE: u32 = 0xbf80_0000;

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
            minted: a.minted[n..].iter().map(|o| o.2.clone()).collect(),
        }
    }
}

fn hot(group: i32, clear: i32, valid: i32, x: u32, y: u32, zoom: i32) -> Command {
    Command::Hotkey {
        group,
        clear,
        valid,
        x,
        y,
        zoom,
    }
}

/// **P32.** Every case on every key; a case is whole when all its keys agree.
#[test]
fn a_hot_key_does_by_a_press_what_the_original_s_table_says() {
    let Some(mut s) = stage() else {
        return;
    };
    let mut red: std::collections::BTreeMap<&str, Vec<String>> = Default::default();
    let mut rows = 0;
    let mut judge = |case: &'static str, key: u8, got: &After, want: &After| {
        rows += 1;
        if got != want {
            red.entry(case)
                .or_default()
                .push(format!("key {key}: {got:?}\n    for {want:?}"));
        }
    };
    let [a, b, c] = s.units;
    let capital = s.capital;
    let sim = s.d.app.world.runner.sim();
    let at = sim.buildings[sim.building_by_o(0, capital).expect("it stands")].pos;
    let capital_at = (at.x, at.y);
    // The capital stands in F1's slot before the first frame.
    s.set(&[a], false);
    let n = s.d.app.minted.len();
    let mut want = s.after(n);
    (want.selection, want.building) = (vec![capital], true);
    (want.armed, want.page) = (false, None);
    let got = s.press(10, M::empty(), false);
    judge("F1 at the start", 10, &got, &want);
    for key in 0..KEYS {
        let group = i32::from(key);
        // A press that does nothing, and what each case changes of it.
        let mut case = |s: &mut Stage,
                        name: &'static str,
                        (held, building): (&[i16], bool),
                        (mods, pad): (M, bool),
                        change: &dyn Fn(&mut After)| {
            s.set(held, building);
            let n = s.d.app.minted.len();
            let mut want = s.after(n);
            change(&mut want);
            let got = s.press(key, mods, pad);
            judge(name, key, &got, &want);
        };
        let (none, ctrl, shift) = (M::empty(), M::CONTROL, M::SHIFT);
        let reset = |w: &mut After| (w.armed, w.page) = (false, None);
        s.clear(group, None);
        case(
            &mut s,
            "ctrl, a selection",
            (&[a], false),
            (ctrl, false),
            &|w| {
                let ride = Command::Group {
                    who: 0,
                    objects: vec![a],
                };
                w.minted = vec![vec![ride, hot(group, 0, 0, NONE, NONE, 0)]];
            },
        );
        case(
            &mut s,
            "ctrl, nothing selected",
            (&[], false),
            (ctrl, false),
            &|w| {
                let at = 9000f32.to_bits();
                w.minted = vec![vec![hot(group, 1, 1, at, at, 4)]];
            },
        );
        case(
            &mut s,
            "ctrl shift",
            (&[a], false),
            (ctrl | shift, false),
            &|w| {
                w.minted = vec![vec![hot(group, 1, 0, NONE, NONE, 0)]];
            },
        );
        // Entries 116 to 118, 60, 62 and 66 take ctrl alt on these.
        if ![1, 2, 3, 11, 14, 16].contains(&key) {
            case(
                &mut s,
                "ctrl alt",
                (&[a], false),
                (ctrl | M::ALT, false),
                &|_| {},
            );
        }
        // The window's procedure hands a keypad digit over as the digit
        // (`driven::press::FOLD`, item 5525): the group is stored.
        if key < 10 {
            case(
                &mut s,
                "ctrl on the keypad",
                (&[a], false),
                (ctrl, true),
                &|w| {
                    let ride = Command::Group {
                        who: 0,
                        objects: vec![a],
                    };
                    w.minted = vec![vec![ride, hot(group, 0, 0, NONE, NONE, 0)]];
                },
            );
        }
        s.clear(group, None);
        case(
            &mut s,
            "plain, an empty slot",
            (&[a], false),
            (none, false),
            &|w| {
                // F1's own arm, the person at leader 0: the capital, with
                // no reset.
                if key == 10 {
                    (w.selection, w.building) = (vec![capital], true);
                    w.camera = capital_at;
                } else {
                    reset(w);
                    w.selection.clear();
                }
            },
        );
        case(
            &mut s,
            "shift, an empty slot",
            (&[a], false),
            (shift, false),
            &|_| {},
        );
        s.clear(group, Some((4000.0, 5000.0)));
        let there = |w: &mut After| (w.camera, w.zoom) = ((4000, 5000), 10_429);
        case(
            &mut s,
            "plain, a screen",
            (&[a], false),
            (none, false),
            &there,
        );
        case(
            &mut s,
            "shift, a screen",
            (&[a], false),
            (shift, false),
            &there,
        );
        s.store(key, s.squads, 6);
        // The slot holds each captain's whole squad, and so does a box.
        let sim = s.d.app.world.runner.sim();
        let squads = sim.hotkey_slot(key.into()).expect("stored").list.clone();
        assert_eq!(squads.len(), 6);
        case(
            &mut s,
            "plain, squads",
            (&[c], false),
            (none, false),
            &|w| {
                reset(w);
                w.selection = squads.clone();
            },
        );
        s.store(key, [a, b], 2);
        case(
            &mut s,
            "plain, a group",
            (&[c], false),
            (none, false),
            &|w| {
                reset(w);
                w.selection = vec![a, b];
            },
        );
        case(
            &mut s,
            "shift, a group of the kind",
            (&[c], false),
            (shift, false),
            &|w| {
                w.selection = vec![c, a, b];
            },
        );
        case(
            &mut s,
            "shift, the other kind",
            (&[capital], true),
            (shift, false),
            &|_| {},
        );
        // The camera on the leader, at `0x480` of it, one unit past that,
        // and past it with a pan under way (§116.3's rows).
        for (case, off, pan) in [
            ("plain again, on the point", 0, false),
            ("plain again, near", 0x480, false),
            ("plain again, far", 0x480 + 1, false),
            ("plain again, a pan under way", 0x480 + 1, true),
        ] {
            s.set(&[a, b], false);
            let sim = s.d.app.world.runner.sim();
            let pos = sim.units[sim.unit_by_o_open(0, a).expect("the leader")].pos;
            let to = (pos.x, pos.y);
            s.d.app.camera.loc_x = (pos.x + off) as f32;
            s.d.app.camera.loc_y = pos.y as f32;
            s.d.app.feel.pan_to = pan.then_some((1, 1));
            let mut want = s.after(s.d.app.minted.len());
            reset(&mut want);
            match case {
                "plain again, on the point" => want.zoom = 6_952,
                "plain again, far" => want.pan = Some(to),
                _ => want.camera = to,
            }
            let got = s.press(key, none, false);
            judge(case, key, &got, &want);
        }
    }
    nations(&mut judge);
    for (case, lines) in &red {
        println!("RED {case}: {} keys, {}", lines.len(), lines[0]);
    }
    println!("P32: {rows} rows, {} cases red", red.len());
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
