//! **P21 counted by a press** (item 5512, `docs/CLIENT_INPUT.md` §113.6).
//! `play::keys::count` compares two tables' rows and never the window's
//! path, so ctrl M counted while a mute of ours took it. Here every row
//! of [`keys::answered`] is a key delivered to the window
//! ([`App::deliver`], the door `window_event` uses) on a started game, with
//! what its entry needs selected ([`needs`]), and the press's whole effect
//! is read back: the last command minted, and every field of [`state`] that
//! moved.
//!
//! The expected side comes from window_keys.py running on the packet.
//! The input is the pre-press state, including the offered research
//! panel. QueueUp compares the arguments issued before validation. Seven
//! live UI routes stop after dispatch. See CLIENT_INPUT §113.7.
use super::*;
use play::keys;
use rondata::commands::Command;
use sim::observe::ObjId;
use std::collections::BTreeMap;

const UNIT0: i32 = rondata::load::BASE_UNITTYPES;
const BUILD0: i32 = rondata::load::BASE_BUILDTYPES;
const CITIZEN: i32 = 0x32;
const GENERAL: i32 = 0x36;
const SOLDIER: i32 = 82;
const CATAPULT: i32 = 265;
const PLANE: i32 = 287;
const CARRIER: i32 = 351;
const PATRIOT: i32 = 352;
const BARRACKS: i32 = 427;

/// What stands selected before a press.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Sel {
    /// Nothing.
    Empty,
    /// Slot 0's unit of a `TypeIndex`, the one [`prepare`] placed.
    Unit(i32),
    /// Slot 0's building of a type.
    Building(i32),
    /// Slot 0's capital.
    City,
    /// Nothing, with a building of the type standing (a cycle's quarry).
    Standing(i32),
}

/// A row's state before its press.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Needs {
    sel: Sel,
    /// The build page open.
    page: Option<i32>,
    /// Every technology had, in the last age.
    learned: bool,
    /// A pick armed, for the arms whose whole effect is to clear it.
    armed: bool,
    /// Stage the line that offers this upgrade.
    upgrade: Option<i32>,
}

/// One row: the entry, its whole key and its install columns.
#[derive(Clone, Copy, Debug)]
struct Row {
    entry: usize,
    key: i32,
    kind: i32,
    mode: i32,
    option: i32,
    param: i32,
}

/// **What each row needs**: its kind's selection (`KeyMap::lookup@007d4780`),
/// and the few whose arm asks more of it than the kind does.
fn needs(r: &Row) -> Needs {
    let upgrade = (r.option == 48 && (UNIT0..BUILD0).contains(&r.param)).then_some(r.param);
    let mut n = Needs {
        sel: match r.kind {
            -5 => Sel::Unit(PLANE),
            -4 | -2 => Sel::Building(BARRACKS),
            0x19e => Sel::City,
            k if (BUILD0..0x21f).contains(&k) => Sel::Building(k),
            k if (UNIT0..BUILD0).contains(&k) => Sel::Unit(k),
            _ => Sel::Unit(CITIZEN),
        },
        page: (r.mode == 1).then_some(0),
        // The page's buildings, the crafts and Transport are greyed before
        // their technology.
        learned: r.mode == 1 || matches!(r.option, 4 | 14) || upgrade.is_some(),
        upgrade,
        armed: matches!(r.option, 126 | 127) || matches!(r.entry, 31 | 51 | 53 | 80 | 459 | 460),
    };
    if r.entry == 104 {
        n.sel = Sel::Empty;
    }
    match r.option {
        // `do_stance`'s combat test, a formation, and attack-to.
        10 | 17 | 19 => n.sel = Sel::Unit(SOLDIER),
        // 159 asks its leader `can_attack_ground`.
        34 if r.kind == -3 => n.sel = Sel::Unit(CATAPULT),
        // The page's next from the middle one, so next and back part.
        65 | 66 => n.page = Some(1),
        101 | 109 | 116 => n.sel = Sel::Standing(r.param),
        95..=99 | 103..=107 | 110..=114 | 117..=119 | 325 | 326 => n.sel = Sel::Empty,
        _ => {}
    }
    n
}

/// **What the press should do**, a line an effect in [`did`]'s words, or why
/// the driver cannot say.
type Want = Result<Vec<String>, &'static str>;

fn order(c: Command) -> Want {
    Ok(vec![format!("order {c:?}")])
}

fn one(s: impl Into<String>) -> Want {
    Ok(vec![s.into()])
}

/// The histogram of slot 0's own units on the map that `is` takes.
fn histogram(sim: &sim::Sim, is: impl Fn(usize) -> bool) -> String {
    let mut n = BTreeMap::new();
    for (i, u) in sim.units.iter().enumerate() {
        if stands(u) && is(i) {
            *n.entry(u.ty.map_or(-1, |t| t as i32 + UNIT0)).or_insert(0) += 1;
        }
    }
    format!("selection {n:?}")
}

/// A unit of slot 0's a cycle walks: alive, on the map, in no building.
fn stands(u: &sim::Unit) -> bool {
    u.owner == 0 && u.health > 0 && u.on_map && u.inside.is_none()
}

/// Translate the observed route to the fields read by did(). Commands
/// recorded in the packet have the original's object IDs. P21 compares
/// the order following the group, P32 compares both.
fn want(r: &Row, answer: &key_oracle::Answer) -> Want {
    if answer.whole != answer.raw {
        assert!(matches!(r.entry, 143 | 144) && answer.entry < 0 && answer.selected.is_empty());
        return Err("the window delivered a different key");
    }
    if r.entry == 61 {
        assert_eq!(answer.entry, 27, "Alt F3's first binding");
    } else {
        assert_eq!(answer.entry, r.entry as i32, "{r:?}");
    }
    match answer.action.as_str() {
        "-" => {
            // A missing binding and an explicit no-op have identical effects.
            assert_eq!(
                crate::wholekey::action(answer.whole),
                crate::wholekey::Action::Nothing(answer.entry as usize)
            );
            assert!(
                answer.returned && answer.package.is_empty() && !answer.calls.contains("reset=")
            );
            return Ok(vec![]);
        }
        "shot" => return one("shot owed"),
        "hilite" => return one("hilite"),
        "save" => return one("saved"),
        "load" => return Ok(vec!["camera".into(), "loaded".into()]),
        "event" => return one("camera"),
        "exec" => {}
        other => panic!("unhandled packet action {other}"),
    }
    let [option, object, from_click] = answer.exec.unwrap();
    assert_eq!((option, from_click), (r.option, 0), "{r:?}");
    let call = |name: &str| {
        answer
            .calls
            .split_whitespace()
            .find_map(|w| w.strip_prefix(name))
            .map(key_oracle::numbers)
    };
    if let Some(selected) = call("selected_types=") {
        assert_eq!(selected.len(), answer.selected.len());
        if answer.building {
            let list = selected.iter().map(|t| format!(" {t}")).collect::<String>();
            return Ok(vec![
                "building true".into(),
                format!("selection building{list}"),
            ]);
        }
        let mut counts = BTreeMap::new();
        for ty in selected {
            *counts.entry(ty).or_insert(0) += 1;
        }
        let mut out = vec![];
        if call("loc=").is_some() || call("zoom_to=").is_some() {
            out.push("camera".into());
        }
        out.push(format!("selection {counts:?}"));
        return Ok(out);
    }
    if let Some(queue) = call("queue=") {
        assert_eq!(queue[0], object);
        let request = Command::QueueUp {
            unit: queue[0],
            num: queue[1],
        };
        if let Some(encoded) = answer.package.last() {
            assert_eq!(encoded, &request);
        }
        return order(request);
    }
    if let Some(cmd) = answer.package.last() {
        let mut out = order(cmd.clone())?;
        if let Command::Pause { state } = cmd {
            assert_eq!(*state, 1);
            out.push("paused".to_owned());
        }
        if arrow_feedback(answer) {
            out.insert(0, "feedback".into());
        }
        return Ok(out);
    }
    let [spot, mode, page, opt] = answer.panel;
    match option {
        -1 => Ok(vec!["disarmed".into(), "feedback".into()]),
        0..=2 if spot == 0 && mode == 1 => one(format!("page Some({page})")),
        0 | 1 if spot != 0 => one(format!("placing Some({object})")),
        4 if spot != 0 => one(format!("casting Some({object})")),
        _ if spot != 0 => one(format!("pick {opt}")),
        65 | 66 if mode == 1 => one(format!("page Some({page})")),
        67 if answer.selected.is_empty() => one("selection {}"),
        82 => one("line"),
        88 => one("quitting"),
        89 if answer.decided => one("end"),
        89 => one("menu"),
        126 | 127 => {
            let level = match (option, object) {
                (127, _) => 1,
                (_, p) if p < 0 => 3,
                (_, p) => p,
            };
            let mut out = vec!["disarmed".into(), "feedback".into(), "preference".into()];
            if level != 2 {
                out.push(format!("verbosity {level}"));
            }
            Ok(out)
        }
        148 => one("zoom in"),
        149 => one("zoom out"),
        163 => one("diplomacy"),
        279 => Ok(vec!["line".into(), "renaming".into()]),
        _ => panic!("no effect for {r:?}, {answer:?}"),
    }
}

/// **The window's state a press may move**, each field a name and its value.
fn state(d: &Driver, saves: &std::path::Path) -> Vec<(&'static str, String)> {
    let (a, i) = (&d.app, &d.app.input);
    let sim = a.world.runner.sim();
    let picked = if i.building {
        let mut out = String::from("building");
        for id in &i.selection {
            let b = sim.building_by_o(id.who, id.o).expect("a building");
            let ty = sim.buildings[b].ty.map_or(-1, |t| t as i32 + BUILD0);
            out += &format!(" {ty}");
        }
        out
    } else {
        histogram(sim, |u| {
            i.selection.contains(&ObjId {
                who: 0,
                o: sim.units[u].index,
            })
        })
        .replace("selection ", "")
    };
    let armed = i.picking.or(i.garrisoning.then_some(26));
    let files = std::fs::read_dir(saves).map_or(0, |r| r.count());
    vec![
        ("page", format!("{:?}", i.page)),
        ("placing", format!("{:?}", i.placing)),
        ("pick", armed.map_or("none".into(), |o| o.to_string())),
        ("casting", format!("{:?}", i.casting)),
        ("building", i.building.to_string()),
        ("selection", picked),
        ("paused", i.paused.to_string()),
        ("menu", i.menu.to_string()),
        ("end", a.end.open.to_string()),
        ("quitting", i.quitting.to_string()),
        ("diplomacy", a.diplomacy.open.to_string()),
        ("line", i.line.is_some().to_string()),
        ("console", i.console.to_string()),
        ("renaming", i.renaming.is_some().to_string()),
        ("playing", a.playing.to_string()),
        ("page of the lobby", a.page.is_some().to_string()),
        ("quit", a.quit.to_string()),
        ("verbosity", a.verbosity.to_string()),
        ("camera", format!("{:?}", (a.camera.loc_x, a.camera.loc_y))),
        ("zoom", format!("{:09.3}", a.camera.parallel_distance)),
        ("feedback", a.feedback.to_string()),
        ("preference", a.pref_changes.to_string()),
        ("shot owed", a.shot_owed.to_string()),
        ("hilite", i.hilite.index.to_string()),
        ("saved", files.to_string()),
        ("loaded", sim.units.len().to_string()),
    ]
}

/// **What a press did**: the last command of each order minted, and each
/// field that moved, the switches by name and the rest with their value.
fn did(
    a: &[(&'static str, String)],
    b: &[(&'static str, String)],
    minted: &[rondata::recgame::Order],
) -> Vec<String> {
    let mut out: Vec<String> = minted
        .iter()
        .filter_map(|o| o.2.last())
        .map(|c| format!("order {c:?}"))
        .collect();
    for ((name, was), (_, is)) in a.iter().zip(b) {
        if was == is {
            continue;
        }
        out.push(match *name {
            "pick" if is == "none" => "disarmed".into(),
            "zoom" => format!("zoom {}", if is < was { "in" } else { "out" }),
            "page" | "placing" | "pick" | "casting" | "building" | "selection" | "verbosity" => {
                format!("{name} {is}")
            }
            _ if is == "false" => format!("{name} off"),
            _ => name.to_string(),
        });
    }
    out.sort();
    out
}

/// The press of a whole key as winit hands it: ctrl's logical key is the
/// letter, shift's its capital, and alt's a composed character the map
/// does not hold (alt F is `ƒ`); the bare character beside each.
fn press_of(whole: i32) -> (Delivered, winit::keyboard::ModifiersState) {
    use crate::wholekey::{ALT, CTRL, F_KEYS, SHIFT};
    use winit::keyboard::ModifiersState as M;
    let on = |bit: i32| whole & bit != 0;
    let (shift, alt) = (on(SHIFT), on(ALT));
    let mods = [(SHIFT, M::SHIFT), (CTRL, M::CONTROL), (ALT, M::ALT)]
        .into_iter()
        .filter(|m| on(m.0))
        .fold(M::empty(), |a, m| a | m.1);
    let vk = whole & 0xffff;
    let hand = |key, bare, pad| Delivered::Key {
        key,
        bare,
        pad,
        down: true,
    };
    let key = match vk {
        0x08 => NamedKey::Backspace,
        0x0d => NamedKey::Enter,
        0x13 => NamedKey::Pause,
        0x1b => NamedKey::Escape,
        0x20 => NamedKey::Space,
        0x21 => NamedKey::PageUp,
        0x22 => NamedKey::PageDown,
        0x23 => NamedKey::End,
        0x24 => NamedKey::Home,
        0x26 => NamedKey::ArrowUp,
        0x28 => NamedKey::ArrowDown,
        0x2d => NamedKey::Insert,
        0x2e => NamedKey::Delete,
        0x70..=0x7b => F_KEYS[(vk - 0x70) as usize],
        _ => {
            let (c, up, pad) = match vk {
                0x30..=0x39 => (vk as u8 as char, ')', None),
                0x41..=0x5a => {
                    let c = vk as u8 as char;
                    (c.to_ascii_lowercase(), c, None)
                }
                0x60..=0x69 => {
                    let c = (vk as u8 - 0x30) as char;
                    (c, c, Some(vk as u8 - 0x60))
                }
                0x6b => ('+', '+', None),
                0x6d => ('-', '-', None),
                0x6e => ('.', '.', Some(PAD_POINT)),
                0xba => (';', ':', None),
                0xbb => ('=', '+', None),
                0xbc => (',', '<', None),
                0xbd => ('-', '_', None),
                0xbe => ('.', '>', None),
                0xbf => ('/', '?', None),
                0xc0 => ('`', '~', None),
                0xdb => ('[', '{', None),
                0xdc => ('\\', '|', None),
                0xdd => (']', '}', None),
                0xde => ('\'', '"', None),
                _ => panic!("no press for {whole:#x}"),
            };
            let logical = if alt {
                '\u{192}'
            } else if shift {
                up
            } else {
                c
            };
            return (hand(ch(&logical.to_string()), Some(c), pad), mods);
        }
    };
    (hand(named(key), None, None), mods)
}

/// A started game with a unit of every type a row selects standing, and the
/// first event past them.
struct Stage {
    d: Driver,
    placed: BTreeMap<i32, ObjId>,
    /// A building that is no city, as an index of the sim's list, and the
    /// capital's.
    plain: usize,
    capital: usize,
    saves: PathBuf,
    recording: Option<recording::Recording>,
    camera: render::Camera,
    /// Slot 0's technologies as the stage opened.
    known: Vec<bool>,
    ages: i32,
    tribe: usize,
}

fn stage(learned: bool) -> Option<Stage> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let saves = std::env::temp_dir().join(format!(
        "attrition-5512-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    assert!(!saves.exists(), "save stage already in use");
    let mut d = Driver::page_with(&["--saves", saves.to_str().expect("a UTF-8 path")])?;
    d.start();
    d.tick(0);
    d.tick(100);
    let sim = d.app.world.runner.sim_mut_for_a_test();
    if learned {
        sim.tech[0].ages = 9;
        sim.tech[0].epoch = [7; 4];
        sim.ai.transport[0].civilian = true;
        sim.tech[0].tech.iter_mut().for_each(|t| *t = true);
    }
    let at = sim.units.iter().find(|u| u.owner == 0).expect("a unit").pos;
    let mut placed = BTreeMap::new();
    for ty in [
        CITIZEN, 0x34, GENERAL, 0x3a, 0x42, 0x45, 0x49, SOLDIER, CATAPULT, PLANE, CARRIER, PATRIOT,
    ] {
        let i = sim.init_unit(0, (ty - UNIT0) as usize, at);
        placed.insert(
            ty,
            ObjId {
                who: 0,
                o: sim.units[i].index,
            },
        );
    }
    let own = |b: &sim::Building| b.owner == 0 && b.alive;
    let capital = sim.buildings.iter().position(own).expect("a capital");
    let plain = sim.add_building(0, sim.buildings[capital].pos, 0);
    sim.buildings[plain].active = true;
    sim.buildings[plain].city = sim.buildings[capital].city;
    sim.buildings[plain].health = sim.buildings[capital].health;
    sim.alerts.log.push(sim::observe::alerts::Alert {
        frame: 1,
        ping: -1,
        x: at.x,
        y: at.y,
        told: 1,
        tint: sim::observe::alerts::Tint::White,
        times: 1,
        radius: 0,
    });
    let tribe = sim.tech[0].tribe;
    let (known, ages) = (sim.tech[0].tech.clone(), sim.tech[0].ages);
    let recording = d.app.recording.take();
    let camera = d.app.camera;
    Some(Stage {
        d,
        placed,
        plain,
        capital,
        saves,
        recording,
        camera,
        known,
        ages,
        tribe,
    })
}

impl Stage {
    /// The state [`Needs`] names, on a window with nothing else open.
    fn set(&mut self, n: &Needs, decided: bool) {
        let a = &mut self.d.app;
        // A pose has no press behind it: the clock stands, and the last
        // pose's on this pixel would make its own a double (item 5714).
        a.double_click.reset();
        let sim = a.world.runner.sim_mut_for_a_test();
        sim.leaders.victory_checked = decided;
        sim.tech[0].tech.clone_from(&self.known);
        sim.tech[0].ages = self.ages;
        sim.tech[0].tribe = self.tribe;
        if let Sel::Building(ty) | Sel::Standing(ty) = n.sel
            && ty != 0x19e
        {
            sim.buildings[self.plain].ty = Some((ty - BUILD0) as usize);
        }
        let object = |b: usize| ObjId {
            who: 0,
            o: sim.buildings[b].index,
        };
        let selection = match n.sel {
            Sel::Empty | Sel::Standing(_) => vec![],
            Sel::Unit(ty) => vec![self.placed[&ty]],
            Sel::Building(_) => vec![object(self.plain)],
            Sel::City => vec![object(self.capital)],
        };
        let i = &mut a.input;
        i.building = matches!(n.sel, Sel::Building(_) | Sel::City);
        i.selection = selection;
        i.page = n.page;
        i.placing = None;
        i.casting = None;
        i.garrisoning = false;
        i.picking = n.armed.then_some(input::OPTION_MOVE_TO);
        i.menu = false;
        i.quitting = false;
        i.paused = false;
        i.line = None;
        i.console = false;
        i.renaming = None;
        a.diplomacy.close();
        a.end.open = false;
        a.page = None;
        a.quit = false;
        a.playing = true;
        a.shot_owed = false;
        a.cycle_clock = Default::default();
        a.verbosity = 2; // The normal starting level (§80).
        a.camera = self.camera;
        a.camera.loc_x += 4000.0;
        if let Some(param) = n.upgrade {
            self.offer(param);
        }
    }

    /// Stable preconditions from the original stage search. Do not
    /// choose the state by asking the very resolver under comparison.
    fn offer(&mut self, param: i32) {
        let sim = self.d.app.world.runner.sim_mut_for_a_test();
        let (tree, setup) = (&sim.tables.tech_tree, &sim.tables.setup);
        let age = match param {
            69 => 1,
            346 => 2,
            281 | 287 => 4,
            123 | 351 | 304 | 310 | 315 | 313 => 5,
            _ => 0,
        };
        let p = &mut sim.tech[0];
        p.ages = age;
        if param == 261 {
            p.tribe = 21;
        }
        for (t, had) in p.tech.iter_mut().enumerate() {
            *had = tree.age_in(setup, t) <= age;
        }
    }

    /// One press through [`App::deliver`], and what it did.
    fn press(&mut self, key: i32) -> Vec<String> {
        let (down, mods) = press_of(key);
        let before = state(&self.d, &self.saves);
        let n = self.d.app.minted.len();
        self.d.app.deliver(Delivered::Modifiers(mods));
        self.d.app.deliver(down.clone());
        let Delivered::Key { key, bare, pad, .. } = down else {
            unreachable!("a key");
        };
        self.d.app.deliver(Delivered::Key {
            key,
            bare,
            pad,
            down: false,
        });
        self.d.app.deliver(Delivered::Modifiers(
            winit::keyboard::ModifiersState::empty(),
        ));
        let after = state(&self.d, &self.saves);
        did(&before, &after, &self.d.app.minted[n..])
    }
}

/// The entries `driven::grid` presses: the strip's three, the bar's and the
/// score list's ten and two steps (items 5560, 5562, 5589 and 5620).
fn in_grid() -> Vec<usize> {
    let strip = wholekey::STRIP.iter().map(|r| r.0);
    let stats = wholekey::STATS.iter().map(|r| r.0);
    let steps = wholekey::STAT_STEPS.iter().map(|r| r.0);
    let bar = [wholekey::BAR.0];
    strip.chain(bar).chain(stats).chain(steps).collect()
}

/// The rows of [`keys::answered`] with their install columns, by entry, but
/// for [`six::ENTRIES`], [`two::ENTRIES`] and [`in_grid`]'s, which the filed table was made before.
fn rows(install: &std::path::Path) -> Vec<Row> {
    let grid = in_grid();
    let (map, options) = keys::default_tables(install).expect("the key map");
    let modes = keys::default_modes(install).expect("the modes");
    let mut out: Vec<Row> = keys::answered()
        .into_iter()
        .filter(|r| {
            !six::ENTRIES.contains(&r.0) && !two::ENTRIES.contains(&r.0) && !grid.contains(&r.0)
        })
        .map(|(entry, key)| Row {
            entry,
            key,
            kind: map[entry].1,
            mode: modes[entry],
            option: i32::from(options[entry].0),
            param: i32::from(options[entry].1),
        })
        .collect();
    out.sort_by_key(|r| r.entry);
    // The load last: it replaces the game the others were pressed on.
    out.sort_by_key(|r| r.entry == 104);
    out
}

/// Of the two bindings for each move only the arrow reports feedback
/// in the client. Require the packet to have played it before dispatch.
fn arrow_feedback(row: &key_oracle::Answer) -> bool {
    matches!(row.whole, 0x2_0026 | 0x2_0028) && row.calls.contains("sound=37 ")
}

/// The live press issued a request, armed a spot, changed the panel
/// mode, or entered the rename popup. The decided press did not.
fn gated(live: &key_oracle::Answer, end: &key_oracle::Answer) -> bool {
    live.package != end.package
        || live.panel[..2] != end.panel[..2]
        || (live.calls.contains("queue=") && !end.calls.contains("queue="))
        || (live.calls.contains("popup=") && !end.calls.contains("popup="))
}

/// Extra controls from §113.6. An unchanged selection can conceal a
/// real dispatch. Ctrl + decimal cycles the sole idle citizen in place.
fn extra(key: i32) -> Vec<String> {
    let a = key_oracle::key("extra", key);
    assert!(a.returned);
    assert_eq!(a.raw, key);
    let mut out = Vec::new();
    if let Some(command) = a.package.last() {
        out.push(format!("order {command:?}"));
    }
    if a.calls.contains("loc=") {
        out.push("camera".into());
    }
    match key {
        0x2_0045 => {
            assert_eq!(a.entry, 151);
            if a.panel[1] == 0 {
                out.push("page None".into());
            }
        }
        0x3_004d => assert_eq!(a.entry, -1),
        _ => assert_eq!(a.selected, [5]),
    }
    out
}

/// **Every keypad key does what the key it arrives as does**: each of
/// the eleven folds pressed at the window's door, plain and under
/// shift, ctrl, alt and all combinations, on a selected Citizen, against its folded
/// key's press on the same state; then typed into an open line. That the
/// folded key does something is held for the ten digits and the `.`: two
/// silences would agree. **Seen red** before item 5525's build.
#[test]
fn a_keypad_key_does_what_the_key_it_arrives_as_does() {
    use crate::wholekey::CTRL;
    let Some(mut s) = stage(false) else {
        return;
    };
    let rows = rows(&install().expect("the install"));
    let citizen = needs(rows.iter().find(|r| r.entry == 147).expect("a row"));
    let mut wrong = Vec::new();
    for vk in 0..256 {
        let on_key = key_oracle::key("live", vk).whole;
        if vk == on_key {
            continue;
        }
        let pad = if vk == 0x6e {
            PAD_POINT
        } else {
            (vk - 0x60) as u8
        };
        let typed = crate::wholekey::folded(pad);
        assert_eq!(
            typed,
            if on_key == 0xbe {
                '.'
            } else {
                char::from(on_key as u8)
            }
        );
        for mods in (0..8).map(|n| n << 16) {
            s.set(&citizen, false);
            let want = s.press(on_key | mods);
            s.set(&citizen, false);
            let got = s.press(vk | mods);
            if got != want {
                wrong.push(format!("{:#x}: {got:?} for {want:?}", vk | mods));
            }
            if mods == 0 || (mods == CTRL && on_key != 0xbe) {
                assert!(!want.is_empty(), "{:#x} does nothing", on_key | mods);
            }
        }
        for vk in [on_key, vk] {
            s.d.app.input.line = Some(String::new());
            s.press(vk);
            let typed = s.d.app.input.line.take();
            let c = if on_key == 0xbe {
                '.'
            } else {
                on_key as u8 as char
            };
            if typed != Some(c.to_string()) {
                wrong.push(format!("{vk:#x} typed {typed:?} for {c:?}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(
        wrong.is_empty(),
        "{} part:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// Only pre-press inputs cross this boundary. The probe never receives an
/// expected option, chosen upgrade, command or after-state.
fn stimulus(d: &Driver, r: &Row, n: &Needs) -> String {
    let a = &d.app;
    let sim = a.world.runner.sim();
    let census = &sim.tech[0];
    let mut bits = [0u8; 101];
    for (t, &on) in census.tech.iter().enumerate().take(806) {
        if on {
            bits[t / 8] |= 1 << (t % 8);
        }
    }
    use std::fmt::Write;
    let mut hex = String::new();
    for b in bits {
        write!(hex, "{b:02x}").unwrap();
    }
    let mut offered = vec![];
    if n.upgrade.is_some() {
        let scene = a.world.runner.scene(Some(0));
        for (_, b) in a.input.panel(&scene, Some(sim)) {
            if b.option == 48 {
                offered.push(b.ty.to_string());
            }
        }
    }
    let ty = match n.sel {
        Sel::City => BUILD0,
        Sel::Building(t) | Sel::Unit(t) => t,
        Sel::Empty | Sel::Standing(_) => -1,
    };
    let point = if matches!(r.option, 23 | 24) {
        let id = a.input.selection[0];
        let u = &sim.units[sim.unit_by_o(id.who, id.o).unwrap()];
        format!("{},{},{}", u.pos.x, u.pos.y, u.movement.heading.0)
    } else {
        "-".to_owned()
    };
    let epoch = census.epoch.map(|v| v.to_string()).join(",");
    format!(
        "{} {} {} {} {} {} {} {} {} {} {} {point}",
        r.entry,
        r.key,
        ty,
        r.mode,
        n.page.unwrap_or(-1),
        i32::from(n.armed),
        census.tribe,
        census.ages,
        epoch,
        hex,
        if offered.is_empty() {
            "-".to_owned()
        } else {
            offered.join(",")
        }
    )
}

/// Reproducible stage input for the offline generator, even before the
/// first table exists. The output is exclusive and contains no answers.
#[test]
fn packet_key_stimuli() {
    use std::io::Write;
    let Some(mut start) = stage(false) else {
        return;
    };
    let mut learned = stage(true).unwrap();
    let mut cases = String::new();
    for r in rows(&install().unwrap()) {
        let n = needs(&r);
        let s = if n.learned { &mut learned } else { &mut start };
        s.set(&n, false);
        cases.push_str(&stimulus(&s.d, &r, &n));
        cases.push('\n');
    }
    assert_eq!(cases.lines().count(), 310);
    if let Some(path) = std::env::var_os("RON_KEY_CASES") {
        std::fs::File::create_new(path)
            .unwrap()
            .write_all(cases.as_bytes())
            .unwrap();
    }
}

/// **P21 by a press**: `(agree, red, unreached)` of [`keys::answered`]'s
/// rows. The K of `play::keys::ORIGINAL_KEYS` is the three's sum; what the
/// window does is the first alone. The two unreached are 143 and 144, the
/// zoom's twins on the keypad's 3 and 9, which no press reaches in the
/// original either (§113.7).
const PRESSED: (usize, usize, usize) = (308, 0, 2);

/// `(red, pressed)` in a decided game, of the rows [`gated`] names (166 of
/// 167 before item 5519's one gate, `App::input`'s).
const DECIDED: (usize, usize) = (0, 167);

/// The rows [`gated`] does not name, pressed in a decided game and doing
/// there what they do in an open one: all but the save and load screens'
/// two, whose files the first round's press has made.
const DECIDED_OPEN: usize = 139;

/// The panel's cells an open game answers over the five selections of
/// [`a_decided_game_s_panel_answers_no_button`]; 26 before item 5676's
/// trainers' window.
const PANEL_ACTED: usize = 31;

/// The console can keep a key, drop capture, or pass the key on to
/// the game. Give this pass its own save and load, as in the live test.
/// This reads window effects and orders. Line editing is driven::console's.
#[test]
fn every_answered_key_over_console() {
    let Some(mut start) = stage(false) else {
        return;
    };
    let mut learned = stage(true).unwrap();
    let mut wrong = Vec::new();
    let mut forwarded = 0;
    let rows = rows(&install().unwrap());
    for r in &rows {
        let n = needs(r);
        let s = if n.learned { &mut learned } else { &mut start };
        s.set(&n, false);
        let console = key_oracle::answer("p21-console", &stimulus(&s.d, r, &n));
        s.d.app.input.console = true;
        s.d.app.input.under = None;
        s.d.app.input.line = Some(String::new());
        s.d.app.console_win = crate::console::ConsoleWin::new(
            crate::console::Clipboard::Own(String::new()),
            Vec::new(),
        );
        assert_eq!(console.raw, r.key);
        let mut expected = if console.entry >= 0 {
            forwarded += 1;
            want(r, console).unwrap()
        } else {
            vec![]
        };
        if !console.captured {
            expected.extend(["console off".to_owned(), "line off".to_owned()]);
        }
        let files = matches!(r.entry, 103 | 104);
        if files {
            s.d.app.recording = s.recording.take();
        }
        let got = s.press(r.key);
        if files {
            s.recording = s.d.app.recording.take();
        }
        if got != expected {
            wrong.push(format!("console {}: {got:?} for {expected:?}", r.entry));
        }
    }
    for s in [&start, &learned] {
        let _ = std::fs::remove_dir_all(&s.saves);
    }
    println!(
        "P21 console: {} rows, {forwarded} dispatched, {} red",
        rows.len(),
        wrong.len()
    );
    assert_eq!((rows.len(), forwarded), (310, 123));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **P21 by a press, as found**: every [`keys::answered`] row pressed once
/// on [`needs`]' state, its whole effect against [`want`]'s, and pressed
/// again in a decided game. Four other presses are checked by [`extra`]. **Seen red** on ctrl M under the mute item 5519 took out.
#[test]
fn every_answered_row_does_by_a_press_what_its_entry_does() {
    let Some(mut start) = stage(false) else {
        return;
    };
    let mut learned = stage(true).expect("the same install");
    let rows = rows(&install().expect("the install"));
    let mut wrong = Vec::new();
    let mut reached_entries = std::collections::BTreeSet::new();
    let mut queue_count = 0;
    let mut queue_encoded = 0;
    let mut returned = 0;
    // One press judged: whether it agrees.
    let mut judge = |what: String, got: &[String], want: &[String]| {
        let agrees = got == want;
        if !agrees {
            println!("RED {what}: {got:?} for {want:?}");
            wrong.push(format!("{what}: {got:?} for {want:?}"));
        }
        agrees
    };
    // Insert is entry 101, option 86, `two`'s.
    let (map, options) = keys::default_tables(&install().expect("the install")).expect("the map");
    let insert: Vec<usize> = (0..map.len()).filter(|&e| map[e].0 == 0x2d).collect();
    assert_eq!((&insert[..], options[101]), (&[101][..], (86, -1)));
    let citizen = needs(rows.iter().find(|r| r.entry == 147).expect("a row"));
    start.set(&citizen, false);
    for (entry, key, page) in [
        (151, 0x2_0045, Some(0)),
        (147, 0x6e, None),
        (147, 0x2_006e, None),
        (301, 0x3_004d, None),
    ] {
        let r = rows.iter().find(|r| r.entry == entry).expect("a row");
        start.set(&Needs { page, ..needs(r) }, false);
        let got = start.press(key);
        judge(format!("extra {key:#x}"), &got, &extra(key));
    }
    // Under an open line the keypad's `.` is a typed one.
    start.d.app.input.line = Some(String::new());
    start.press(0x6e);
    assert_eq!(start.d.app.input.line.take().as_deref(), Some("."));
    let (mut count, mut decided, mut open) = ((0, 0, 0), (0, 0), 0);
    for r in &rows {
        let n = needs(r);
        let s = if n.learned { &mut learned } else { &mut start };
        s.set(&n, false);
        let case = stimulus(&s.d, r, &n);
        let files = matches!(r.entry, 103 | 104);
        if files {
            s.d.app.recording = s.recording.take();
        }
        let live = key_oracle::answer("p21-live", &case);
        let end = key_oracle::answer("p21-decided", &case);
        assert_eq!(live.raw, r.key);
        assert_eq!(map[r.entry].0, r.key);
        assert_eq!(live.entry, end.entry);
        let expected = want(r, live);
        let reached = expected.is_ok();
        if reached {
            reached_entries.insert(live.entry);
            if live.calls.contains("queue=") {
                queue_count += 1;
                queue_encoded += usize::from(!live.package.is_empty());
            }
            returned += usize::from(live.returned);
        }
        let got = s.press(r.key);
        if files {
            s.recording = s.d.app.recording.take();
        }
        let what = format!("entry {} on {:#x}", r.entry, r.key);
        match expected {
            Err(why) => {
                println!("UNREACHED {what}: {why}");
                count.2 += 1;
            }
            Ok(want) if judge(what.clone(), &got, &want) => count.0 += 1,
            Ok(_) => count.1 += 1,
        }
        if !reached {
            judge(
                format!("{what}, folded"),
                &got,
                &["selection {}".to_string()],
            );
            continue;
        }
        if gated(live, end) {
            assert!(end.returned && end.package.is_empty() && !end.calls.contains("queue="));
            s.set(&n, true);
            // The arrows' two play the default arm's sound ahead of `exec`.
            let heard = arrow_feedback(end).then(|| "feedback".to_string());
            let want: Vec<String> = heard.into_iter().collect();
            let got = s.press(r.key);
            let agrees = judge(format!("{what}, the game decided"), &got, &want);
            decided = (decided.0 + usize::from(!agrees), decided.1 + 1);
        } else if !files {
            s.set(&n, true);
            let want = want(r, end).expect("reached above");
            let got = s.press(r.key);
            open += usize::from(judge(format!("{what}, decided, no gate"), &got, &want));
        }
    }
    println!(
        "P21: {} distinct dispatches, {returned} presses returned, {queue_count} queue requests",
        reached_entries.len()
    );
    assert_eq!(
        (reached_entries.len(), returned, queue_count, queue_encoded),
        (307, 301, 71, 10)
    );
    for s in [&start, &learned] {
        let _ = std::fs::remove_dir_all(&s.saves);
    }
    println!(
        "P21 by a press: {count:?} of {}; decided: {decided:?} red, {open} ungated",
        rows.len()
    );
    assert!(
        wrong.is_empty(),
        "{} part:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
    assert_eq!((count, decided, open), (PRESSED, DECIDED, DECIDED_OPEN));
    assert_eq!(
        rows.len() + six::ENTRIES.len() + two::ENTRIES.len() + in_grid().len(),
        keys::ORIGINAL_KEYS.0,
        "a row a press for each of K, some of them in `six`, in `two` and in `grid`"
    );
}

/// **A decided game's panel answers no button** (item 5519): every cell the
/// bar lays for each selection, clicked in an open game, and each one that
/// did something clicked again in a decided one. C13 has the buttons go as
/// the keys do. A page's next, back and cancel are the first switch's.
/// **Seen red** with the gate out: 23 of the 26 act.
#[test]
fn a_decided_game_s_panel_answers_no_button() {
    let Some(mut s) = stage(false) else {
        return;
    };
    let size = s.d.app.size().unwrap_or((1920, 1080));
    let (mut acted, mut wrong) = (0, Vec::new());
    for (sel, page) in [
        (Sel::Unit(CITIZEN), None),
        (Sel::Unit(CITIZEN), Some(0)),
        (Sel::Unit(SOLDIER), None),
        (Sel::Building(BARRACKS), None),
        (Sel::City, None),
    ] {
        let n = Needs {
            sel,
            page,
            learned: false,
            armed: false,
            upgrade: None,
        };
        s.set(&n, false);
        let cells = frame::laid_cells(&s.d.app.world, &s.d.app.input, size);
        for c in cells {
            let at = (c.rect.x + c.rect.w / 2, c.rect.y + c.rect.h / 2);
            let mut click = |decided| {
                s.set(&n, decided);
                let before = state(&s.d, &s.saves);
                let minted = s.d.app.minted.len();
                s.d.click(MouseButton::Left, at.0, at.1);
                did(&before, &state(&s.d, &s.saves), &s.d.app.minted[minted..])
            };
            let open = click(false);
            if open.is_empty() {
                continue;
            }
            acted += 1;
            let first = matches!(
                c.slot.option,
                input::OPTION_NEXT | input::OPTION_BACK | input::OPTION_CANCEL
            );
            let want = if first { open.clone() } else { vec![] };
            let got = click(true);
            println!(
                "{sel:?} {page:?} option {}: {open:?}, decided {got:?}",
                c.slot.option
            );
            if got != want {
                wrong.push(format!(
                    "{sel:?} option {}: {got:?} for {want:?}",
                    c.slot.option
                ));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(acted, PANEL_ACTED, "the cells an open game answers");
}

/// The keys [`press_of`] can press, one a virtual key as the window hears it
/// (the keypad's digits and point arrive as the row's, `wholekey::folded`).
fn whole_keys() -> Vec<i32> {
    let vks = [0x08, 0x0d, 0x13, 0x1b, 0x26, 0x28, 0x2d, 0x2e]
        .into_iter()
        .chain(0x20..=0x24)
        .chain(0x30..=0x39)
        .chain(0x41..=0x5a)
        .chain(0x70..=0x7b)
        .chain(0xba..=0xc0)
        .chain([0xdb, 0xdd, 0xde]);
    vks.flat_map(|vk| (0..8).map(move |m| vk | m << 16))
        .collect()
}

/// **A key the map holds no entry for does nothing** (item 5526, reader C's
/// C6, `docs/CLIENT_INPUT.md` §119.3): `KeyMap::lookup@007d4780` compares
/// the whole key, and `exec_keymap(KEYMAP_NONE)` is no arm. Every whole key
/// the install's `default_keys` leaves out is pressed in a live game, in a
/// decided one and under the menu, and moves no field of [`state`]. The hot
/// keys (0 to 9 and F1 to F8 without alt) are `Console::on_key_down`'s own,
/// ahead of no entry, and are left out here; alt with a digit is its
/// `check_nation_hotkey`.
#[test]
fn a_key_with_no_entry_does_nothing() {
    use crate::wholekey::ALT;
    let Some(mut s) = stage(false) else {
        return;
    };
    let install = install_path();
    let (map, _) = keys::default_tables(&install).expect("the key map");
    let modes = keys::default_modes(&install).expect("the modes");
    let ide = keys::script_ide(&modes);
    let (mut pressed, mut wrong) = (0, Vec::new());
    for key in whole_keys() {
        let vk = key & 0xffff;
        let hot = matches!(vk, 0x30..=0x39) || (matches!(vk, 0x70..=0x77) && key & ALT == 0);
        // An entry of the script editor's mode is one no game's press finds.
        let bound = |(e, m): (usize, &(i32, i32))| m.0 == key && !ide.contains(&e);
        if hot || map.iter().enumerate().any(bound) {
            continue;
        }
        for sel in [Sel::Empty, Sel::Unit(CITIZEN)] {
            let n = Needs {
                sel,
                page: None,
                learned: false,
                armed: true,
                upgrade: None,
            };
            for at in ["live", "decided", "menu"] {
                s.set(&n, at == "decided");
                s.d.app.input.menu = at == "menu";
                let before = state(&s.d, &s.saves);
                let minted = s.d.app.minted.len();
                let (press, mods) = press_of(key);
                s.d.app.deliver(crate::Delivered::Modifiers(mods));
                s.d.app.deliver(press);
                s.d.app
                    .deliver(crate::Delivered::Modifiers(Default::default()));
                let got = did(&before, &state(&s.d, &s.saves), &s.d.app.minted[minted..]);
                pressed += 1;
                if !got.is_empty() {
                    wrong.push(format!("{key:#x} {sel:?} {at}: {got:?}"));
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("{pressed} presses, {} act", wrong.len());
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(pressed, NO_ENTRY, "the presses with no entry");
}

/// The presses of [`a_key_with_no_entry_does_nothing`].
const NO_ENTRY: usize = 1476;

/// **[`wholekey::BOUND`](crate::wholekey::BOUND) is the install's**: every
/// whole key of `default_keys` outside the script editor's mode, no other.
#[test]
fn the_bound_keys_are_the_install_s() {
    let Some(install) = install() else {
        return;
    };
    let (map, _) = keys::default_tables(&install).expect("the key map");
    let ide = keys::script_ide(&keys::default_modes(&install).expect("the modes"));
    let mut by: BTreeMap<i32, u8> = BTreeMap::new();
    for (e, m) in map.iter().enumerate() {
        // Virtual key 0's unbound entries too, as the original's lookup.
        if m.0 >= 0 && !ide.contains(&e) {
            *by.entry(m.0 & 0xffff).or_default() |= 1 << (m.0 >> 16);
        }
    }
    let theirs: Vec<(i32, u8)> = by.into_iter().collect();
    assert_eq!(crate::wholekey::BOUND.as_slice(), theirs);
}

/// **[`wholekey::SCOPED`](crate::wholekey::SCOPED) and the two masks are the
/// install's** (item 5551): the kinds of each key no mode-0 entry of kind −1
/// holds, and the entries of options `0x2f` and `0xa6`, no other.
#[test]
fn the_scoped_keys_are_the_install_s() {
    use crate::wholekey::{GROUND, SCOPED, STOP_SPELL_KEY};
    let Some(install) = install() else {
        return;
    };
    let (map, options) = keys::default_tables(&install).expect("the key map");
    let modes = keys::default_modes(&install).expect("the modes");
    let mut by: BTreeMap<(i32, i32), (bool, Vec<i32>)> = BTreeMap::new();
    for (e, &(key, kind)) in map.iter().enumerate() {
        if !keys::pressable(key) || !matches!(modes[e], 0 | 1) {
            continue;
        }
        let row = by.entry((key & 0xffff, key >> 16)).or_default();
        match (modes[e], kind, options[e].0) {
            (1, ..) => row.0 = true,
            (_, -3, 34) => row.1.push(GROUND),
            _ => row.1.push(kind),
        }
    }
    let mut theirs = vec![];
    for ((vk, mods), (page, mut kinds)) in by {
        kinds.sort_unstable();
        kinds.dedup();
        if !kinds.contains(&-1) {
            theirs.push((vk, mods, page, kinds));
        }
    }
    let ours: Vec<_> = SCOPED
        .iter()
        .map(|r| (r.0, r.1, r.2, r.3.to_vec()))
        .collect();
    assert_eq!(ours, theirs);
    let of = |option: i16| {
        let of = |e: &usize| options[*e].0 == option && keys::pressable(map[*e].0);
        (0..map.len())
            .filter(of)
            .map(|e| (e, map[e]))
            .collect::<Vec<_>>()
    };
    let trains: Vec<_> = input::typed_rows()
        .into_iter()
        .filter(|r| r.4 == input::OPTION_TRAIN)
        .map(|r| (r.0, (r.1.to_ascii_uppercase() as i32, r.3)))
        .collect();
    assert_eq!(of(0x2f), trains);
    assert_eq!(of(0xa6), [(190, (STOP_SPELL_KEY, -1))]);
}

/// **C10 (item 5526, `docs/CLIENT_INPUT.md` §119.4)**: a pick armed before
/// the game was decided orders nothing, and stands:
/// `Options::picked_spot@00721c40` :399 returns under `semaphore[0] & 0x40`
/// ahead of every arm and of every `reset`. **Red first**: the move went.
#[test]
fn a_pick_let_go_in_a_decided_game_orders_nothing() {
    let Some(mut s) = stage(false) else {
        return;
    };
    let mut got = Vec::new();
    s.d.app.camera = s.camera;
    let ground = bare_ground(&mut s.d);
    for decided in [false, true] {
        for arm in ["move", "place", "garrison"] {
            let n = Needs {
                sel: Sel::Unit(CITIZEN),
                page: None,
                learned: false,
                armed: arm == "move",
                upgrade: None,
            };
            s.set(&n, decided);
            s.d.app.camera = s.camera;
            s.d.app.input.garrisoning = arm == "garrison";
            if arm == "place" {
                s.d.app.input.placing = Some((BARRACKS - BUILD0) as _);
            }
            let (x, y) = ground;
            let armed = |d: &Driver| {
                let i = &d.app.input;
                (i.picking, i.garrisoning, i.placing.is_some())
            };
            let before = armed(&s.d);
            let minted = s.d.app.minted.len();
            s.d.click(MouseButton::Left, x, y);
            let sent = s.d.app.minted.len() - minted;
            got.push((decided, arm, sent, armed(&s.d) == before));
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    assert_eq!(
        got,
        [
            (false, "move", 1, false),
            (false, "place", 1, false),
            // No building under it: the pick stands in a live game too.
            (false, "garrison", 0, true),
            (true, "move", 0, true),
            (true, "place", 0, true),
            (true, "garrison", 0, true),
        ]
    );
}

/// **D7 (item 5526, `docs/CLIENT_INPUT.md` §119.5)**: the display reveal is
/// `semaphore[0] & 0x42` read at each call, and `0x40` is the decided bit:
/// a box over another seat's units the fog hides takes none in a live game,
/// and takes them once the game is decided. **Red first**: none either way.
///
/// The seat out of a game that goes on (item 5556, §126.2) is the arm
/// beside it, `Player::is_over && !is_tournament`: the box takes the same.
/// **Red first**: none. Another leader's defeat opens nothing.
#[test]
fn a_box_in_a_decided_game_takes_what_the_fog_hid() {
    let Some(mut s) = stage(false) else {
        return;
    };
    let sim = s.d.app.world.runner.sim();
    let theirs = sim
        .units
        .iter()
        .find(|u| u.owner == 1 && u.health > 0 && u.on_map && u.inside.is_none())
        .expect("a unit of slot 1");
    let (x, y) = (theirs.pos.x, theirs.pos.y);
    // The driver's game starts revealed; this one draws slot 0's fog.
    s.d.app.world.fog = Some(0);
    s.d.app.input.reveal = false;
    let n = Needs {
        sel: Sel::Empty,
        page: None,
        learned: false,
        armed: false,
        upgrade: None,
    };
    // Each box from its own pixel: a second press on one is a double click.
    let mut boxed = |decided: bool, beaten: Option<usize>, x0: i32| {
        s.set(&n, decided);
        let leaders = &mut s.d.app.world.runner.sim_mut_for_a_test().leaders;
        leaders.defeated.fill(false);
        if let Some(b) = beaten {
            leaders.defeated[b] = true;
        }
        s.d.app.camera.loc_x = x as f32;
        s.d.app.camera.loc_y = y as f32;
        // The driver's mouse enters below `App::deliver`, which reads the bit.
        s.d.app
            .deliver(crate::Delivered::Modifiers(Default::default()));
        s.d.move_to(x0, 240);
        s.d.press(MouseButton::Left);
        s.d.move_to(900, 500);
        s.d.move_to(1360, 760);
        s.d.release(MouseButton::Left);
        let i = &s.d.app.input;
        (i.reveal, i.selection.iter().filter(|o| o.who == 1).count())
    };
    assert_eq!(
        boxed(false, None, 560),
        (false, 0),
        "a live game's box in the fog"
    );
    let (reveal, taken) = boxed(true, None, 500);
    assert!(
        reveal && taken > 0,
        "a decided game's box took {taken}, the reveal {reveal}"
    );
    assert_eq!(boxed(false, None, 440), (false, 0), "the bit is read live");
    assert_eq!(
        boxed(false, Some(0), 380),
        (false, taken),
        "the person out: the reveal's word unmoved, what it hid taken"
    );
    assert_eq!(boxed(false, Some(1), 320), (false, 0), "leader 1 out");
    assert_eq!(boxed(false, None, 260), (false, 0), "and nobody out");
    let _ = std::fs::remove_dir_all(&s.saves);
}

/// **The gate is the original's lookup** (item 5551, `docs/CLIENT_INPUT.md`
/// §121): over the generated matrix's 2,048 presses, a Citizen selected, the
/// keys [`App::finds`] lets past are those the original's `KeyMap::lookup`
/// answers with an entry, live and decided. **Red first**: 2,032 of each.
#[test]
fn the_gate_is_the_original_s_lookup() {
    let Some(mut s) = stage(false) else {
        return;
    };
    let n = Needs {
        sel: Sel::Unit(CITIZEN),
        page: None,
        learned: false,
        armed: false,
        upgrade: None,
    };
    let (mut agree, mut parting) = ([0, 0], Vec::new());
    for (at, state) in ["live", "decided"].into_iter().enumerate() {
        s.set(&n, at == 1);
        for raw in (0..8).flat_map(|m| (0..256).map(move |vk| m << 16 | vk)) {
            let theirs = key_oracle::key(state, raw);
            if s.d.app.finds(theirs.whole) == (theirs.entry >= 0) {
                agree[at] += 1;
            } else {
                parting.push(format!("{state} {raw:#x}: theirs {}", theirs.entry));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("{agree:?} of 2048\n{}", parting.join("\n"));
    assert_eq!(agree, [2048, 2048]);
}

/// **A train key under shift queues five** (item 5551, §121): every entry of
/// option 47 on the building it names, plain, shift, ctrl, alt and the rest.
/// The type is the packet's own `issue_queue_up`; the original's five is
/// `tools/recomp/shift_train.py`'s 30 of 30. **Red first**: none queued five.
#[test]
fn a_train_key_under_shift_queues_five() {
    use crate::wholekey::{CTRL, SHIFT};
    let Some(mut s) = stage(false) else {
        return;
    };
    let (mut five, mut wrong) = (0, Vec::new());
    let all = rows(&install_path());
    for r in all.iter().filter(|r| r.option == input::OPTION_TRAIN) {
        let n = needs(r);
        s.set(&n, false);
        let theirs = key_oracle::answer("p21-live", &stimulus(&s.d, r, &n));
        let Ok(plain) = want(r, theirs) else {
            panic!("{r:?}")
        };
        let by_five = vec![plain[0].replace("num: 1", "num: 5")];
        for m in 0..8 {
            s.set(&n, false);
            let got = s.press(r.key | m << 16);
            let ok = match m << 16 {
                0 => got == plain,
                SHIFT => got == by_five,
                // Another entry's or nobody's: under ctrl alone an upgrade's,
                // one of another type; else no queue at all.
                CTRL => !got.contains(&plain[0]) && !got.contains(&by_five[0]),
                _ => !got.iter().any(|g| g.contains("QueueUp")),
            };
            five += usize::from(m << 16 == SHIFT && ok);
            if !ok {
                wrong.push(format!("{} {:#x}: {got:?}", r.entry, r.key | m << 16));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    println!("{five} by five\n{}", wrong.join("\n"));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert_eq!(five, 30);
}

/// **What five does to a queue and a purse that hold fewer** (item 5551,
/// §121.3), the capital's shift V played into the simulation:
/// `Group::action_queue_up@006fdbb0` calls `Build::queue_up` five times and
/// reads no answer, so the queue takes what fits and the purse what it pays.
/// A decided game's press sends nothing.
#[test]
fn five_fill_a_queue_and_a_purse_as_far_as_they_go() {
    let Some(mut s) = stage(false) else {
        return;
    };
    let n = Needs {
        sel: Sel::City,
        page: None,
        learned: false,
        armed: false,
        upgrade: None,
    };
    let shift_v = 86 | crate::wholekey::SHIFT;
    let mut ms = 100;
    // (room left, citizens the purse pays for) -> laid.
    let mut laid = Vec::new();
    for (room, pays) in [(5, 9), (2, 9), (5, 3), (0, 9), (5, 0)] {
        s.set(&n, false);
        let c = s.capital;
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        let q = &mut sim.buildings[c].queue;
        q.items.clear();
        let full = q.capacity;
        sim.economy.ledgers[0].bucket = [100_000; 6];
        for _ in room..full {
            sim.queue_up(c, 0).expect("room and a purse");
        }
        let price = sim.price_of(0, 0);
        for (b, p) in sim.economy.ledgers[0].bucket.iter_mut().zip(price) {
            // Half a price over, which buys none and the ramp may eat.
            *b = if p > 0 { p * pays + p / 2 } else { 0 };
        }
        let was = sim.buildings[c].queue.items.len();
        let sent = s.press(shift_v);
        assert_eq!(sent, ["order QueueUp { unit: 50, num: 5 }"]);
        let frame = s.d.app.world.runner.sim().frame;
        while s.d.app.world.runner.sim().frame < frame + 3 {
            ms += 50;
            s.d.tick(ms);
        }
        let now = s.d.app.world.runner.sim().buildings[c].queue.items.len();
        laid.push((room, pays, now - was));
    }
    // The panel's own button under shift runs the key's arm.
    s.set(&n, false);
    let minted = s.d.app.minted.len();
    s.d.app
        .deliver(Delivered::Modifiers(winit::keyboard::ModifiersState::SHIFT));
    s.d.app.input(input::Event::Train(50));
    s.d.app.deliver(Delivered::Modifiers(Default::default()));
    let button = s.d.app.minted[minted..][0].2.last().cloned();
    assert_eq!(button, Some(Command::QueueUp { unit: 50, num: 5 }));
    s.set(&n, true);
    assert!(s.press(shift_v).is_empty(), "a decided game's");
    let _ = std::fs::remove_dir_all(&s.saves);
    assert_eq!(
        laid,
        [(5, 9, 5), (2, 9, 2), (5, 3, 3), (0, 9, 0), (5, 0, 0)]
    );
}

/// **The Library's W is a research** (entry 184, option 48; item 5551,
/// §121.2): the military line's next, 572 then 573 (both run), and shift W
/// is no entry there.
#[test]
fn the_library_s_w_queues_the_line_s_next() {
    let Some(mut s) = stage(false) else {
        return;
    };
    let all = rows(&install_path());
    let r = all.iter().find(|r| r.entry == 184).expect("entry 184");
    let n = needs(r);
    let mut got = Vec::new();
    for (level, key) in [(0, r.key), (1, r.key), (1, r.key | crate::wholekey::SHIFT)] {
        s.set(&n, false);
        let sim = s.d.app.world.runner.sim_mut_for_a_test();
        sim.tech[0].epoch = [level; 4];
        got.push(s.press(key));
    }
    let _ = std::fs::remove_dir_all(&s.saves);
    let one = |unit| vec![format!("order QueueUp {{ unit: {unit}, num: 1 }}")];
    assert_eq!(got, [one(572), one(573), vec![]]);
}

mod air_sea_picks;
mod allied;
mod ally_garrison;
mod ally_repair;
mod alt_siege;
mod armed_lines;
mod armed_pointer;
mod beside;
mod building_attack;
mod building_cursor;
mod cards;
mod double;
mod group_inside;
mod lit;
mod map_pick;
mod marks;
mod refused;
mod resource;
mod right_pick;
mod silo;
mod six;
mod trader;
mod two;
mod typed;
mod unit_cells;
mod unit_cursor;
