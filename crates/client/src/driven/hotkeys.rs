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
const P32: usize = 293;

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
    let mut d = Driver::page()?;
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
    println!("P32: {rows} rows, {} red", wrong.len());
    assert_eq!(rows, P32);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
