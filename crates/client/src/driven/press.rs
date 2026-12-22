//! **P21 counted by a press** (item 5512, `docs/CLIENT_INPUT.md` §113.6).
//! `play::keys::count` compares two tables' rows and never the window's
//! path, so ctrl M counted while a mute of ours took it. Here every row
//! of [`keys::answered`] is a key delivered to the window
//! ([`App::deliver`], the door `window_event` uses) on a started game, with
//! what its entry needs selected ([`needs`]), and the press's whole effect
//! is read back: the last command minted, and every field of [`state`] that
//! moved.
//!
//! The expected side ([`want`]) is the entry's `(option, param)`, kind and
//! mode as the install has them, through the option's arm as the document
//! reads it; never the client's own table. Where it leans on ours: the type
//! a train or research param resolves to is `input::key_type`'s, whether a
//! craft takes a target is the scene's, and the units a military or a
//! general cycle walks are the predicates `playfeel` hands it. The feedback
//! sound, which `exec_keymap`'s default arm plays for every option, is read
//! only where ours counts it.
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
    /// The one unit type of its line had, so the panel offers its upgrade.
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
        armed: matches!(r.option, 126 | 127)
            || crate::wholekey::DEFAULT.iter().any(|d| d.0 == r.entry),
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

/// A cycle's single pick from an empty selection, the first of `is` past
/// object 0, or every one of them; with the camera where the option looks.
fn cycled(sim: &sim::Sim, every: bool, look: bool, is: impl Fn(usize) -> bool) -> Want {
    let first = (0..sim.units.len())
        .filter(|&i| stands(&sim.units[i]) && is(i))
        .min_by_key(|&i| (sim.units[i].index == 0, sim.units[i].index));
    let mut out = Vec::new();
    if look && !every {
        out.push("camera".to_string());
    }
    out.push(if every {
        histogram(sim, is)
    } else {
        histogram(sim, |i| Some(i) == first)
    });
    Ok(out)
}

/// `LeaderData::get_key_type`'s object for a train or a research, on the
/// selection's panel: ours' reading of it.
fn queued(d: &Driver, option: i32, param: i32) -> i32 {
    let sim = d.app.world.runner.sim();
    let scene = d.app.world.runner.scene(Some(0));
    let panel = d.app.input.panel(&scene, Some(sim));
    let panel: Vec<_> = panel.into_iter().map(|p| p.1).collect();
    input::key_type(Some(sim), 0, option, param, &panel)
}

/// **The expected side of a row**: the arm of `Console::exec_keymap`
/// (option −1) or of `Options::exec` its option names, on the state
/// [`needs`] sets.
fn want(d: &Driver, r: &Row, n: &Needs) -> Want {
    use crate::wholekey as w;
    let sim = d.app.world.runner.sim();
    let input = &d.app.input;
    let at = |ty: i32| move |i: usize| sim.units[i].ty.map(|t| t as i32 + UNIT0) == Some(ty);
    let idle = |i: usize| sim.units[i].orders.is_empty();
    let pick = |o: i32| one(format!("pick {o}"));
    let hush = r.entry == 85
        || w::DOES_NOTHING.iter().any(|e| e.0 == r.entry)
        || w::CHEAT_OFF.iter().any(|e| e.0 == r.entry);
    if hush {
        return Ok(vec![]);
    }
    match r.option {
        -1 => match r.entry {
            9 => one("shot owed"),
            // Acts only inside a scenario test.
            73 => Ok(vec![]),
            83 | 84 => one("hilite"),
            103 => one("saved"),
            // The loaded game is the one the window opened, at its camera.
            104 => Ok(vec!["camera".into(), "loaded".into()]),
            // The one event [`stage`] tells: the camera on its place.
            108 | 109 => one("camera"),
            _ => Ok(vec!["disarmed".into(), "feedback".into()]),
        },
        0..=2 if r.mode == 0 => one(format!("page Some({})", r.option)),
        0 | 1 => one(format!(
            "placing Some({})",
            input::built_as(Some(sim), 0, r.param)
        )),
        3 | 9 | 10 | 26 | 34 | 36 | 51 => pick(r.option),
        4 => {
            let scene = d.app.world.runner.scene(Some(0));
            let craft = scene
                .units
                .iter()
                .filter(|u| input.selection.contains(&u.id))
                .find_map(|u| u.crafts.iter().find(|c| c.t == r.param));
            match craft {
                None => Err("the caster offers no such craft here"),
                Some(c) if c.targeted => one(format!("casting Some({})", r.param)),
                Some(_) => order(Command::Spell {
                    ox: -1,
                    whom: -1,
                    spell: r.param,
                    x: 0,
                    y: 0,
                }),
            }
        }
        14 => order(Command::SetTransport { flag: 0 }),
        15 => order(Command::Disband { all: 0 }),
        16 => order(Command::Disband { all: 1 }),
        17 => order(Command::Stance { stance: r.param }),
        19 => order(Command::Form {
            form: r.param,
            rotate: 0,
            // The queue off the keys held: shift the last, else alt the first.
            queued: i32::from(r.key & w::SHIFT != 0),
        }),
        23 | 24 => {
            let id = input.selection[0];
            let u = &sim.units[sim.unit_by_o(id.who, id.o).expect("the unit")];
            let dist = if r.option == 24 { 0x480 } else { -0xc0 };
            let a = u.movement.heading;
            let mut out = order(Command::MoveTo {
                to_x: u.pos.x + sim::movement::sin_component(a, dist),
                to_y: u.pos.y - sim::movement::cos_component(a, dist),
                set_angle: 1,
                angle: a.0,
                orders: sim::ids::order::ATTACK_TO as i8,
                queued: 2,
                form: -1,
                width: -1,
                disembark: 0,
            });
            // Ours plays the default arm's sound on the arrows' two alone.
            if r.entry != keys::OPTION_FORWARD_ENTRY
                && let Ok(o) = &mut out
            {
                o.insert(0, "feedback".into());
            }
            out
        }
        25 => order(Command::Halt),
        27..=29 => order(Command::Alarm),
        33 => order(Command::Unitmask {
            mask: 0x100,
            set: -1,
        }),
        44 if matches!(n.sel, Sel::Building(_)) => order(Command::Buildmask { mask: 0x80, set: 1 }),
        44 => order(Command::Unitmask {
            mask: 0x20_0000,
            set: 1,
        }),
        45 | 46 => order(Command::Recall),
        47 | 48 => match queued(d, r.option, r.param) {
            unit if unit < 0 => Err("the panel holds no such upgrade: `TYPE_NONE`, no order"),
            unit => order(Command::QueueUp { unit, num: 1 }),
        },
        57 => order(Command::Buy {
            who: 0,
            good: r.param,
            flags: 0,
        }),
        60 => order(Command::Sell {
            who: 0,
            good: r.param,
            flags: 0,
        }),
        53..=56 => order(Command::CityGather {
            t: [417, 418, 419, -1][(r.option - 53) as usize],
            queued: 2,
        }),
        64 => order(Command::Buildmask { mask: 0x40, set: 1 }),
        // `OPTION_CANCEL` in the standard panel with nothing armed.
        67 => one("selection {}"),
        82 => one("line"),
        91 => order(Command::SpeedDown),
        92 => order(Command::SpeedUp),
        153 => {
            let on = !input.paused;
            let state = u8::from(on);
            let word = if on { "paused" } else { "paused off" };
            Ok(vec![
                format!("order {:?}", Command::Pause { state }),
                word.into(),
            ])
        }
        65 => one("page Some(2)"),
        66 => one("page Some(0)"),
        88 => one("quitting"),
        // The end window in the menu's place once the game is decided (item
        // 5497, §117.2).
        89 if d.app.world.runner.sim().leaders.victory_checked => one("end"),
        89 => one("menu"),
        95 | 96 | 99 | 103 | 104 | 107 | 110 | 111 | 114 | 117..=119 => {
            let ty = match r.option {
                96 | 104 | 111 => 0x45,
                99 | 107 | 114 => 0x3a,
                _ => CITIZEN,
            };
            // The idle ones: `.`'s own three (§49).
            let resting = matches!(r.option, 95 | 103 | 110);
            let every = matches!(r.option, 103 | 104 | 107 | 118);
            let look = matches!(r.option, 95 | 96 | 99 | 117);
            cycled(sim, every, look, |i| {
                sim.unit_cycle_is(i, ty as usize) && (!resting || idle(i))
            })
        }
        97 | 105 | 112 => cycled(sim, r.option == 105, r.option == 97, |i| {
            let m = playfeel::military_of(sim, i);
            m.walks && !m.sea && sim.units[i].captain
        }),
        // A single pick takes the government's hero first (§53.2).
        98 | 106 | 113 | 325 | 326 => {
            let every = r.option == 106;
            cycled(sim, every, matches!(r.option, 98 | 325), |i| {
                let (hero, gov) = sim.unit_cycle_hero(i);
                hero && (every || gov)
            })
        }
        101 | 109 | 116 => {
            // A single pick, or every one standing.
            let every = r.option == 109;
            let n = sim
                .buildings
                .iter()
                .filter(|b| b.owner == 0 && b.alive && b.active)
                .filter(|b| b.ty == Some((r.param - BUILD0) as usize))
                .count();
            let picked = format!(" {}", r.param).repeat(if every { n } else { 1 });
            Ok(vec![
                "building true".into(),
                format!("selection building{picked}"),
            ])
        }
        120 => Ok(vec![histogram(sim, at(CITIZEN))]),
        126 | 127 => {
            let level = match (r.option, r.param) {
                (127, _) => 1,
                (_, p) if p < 0 => 3,
                (_, p) => p,
            };
            let mut out = vec!["disarmed".into(), "feedback".into(), "preference".into()];
            if level != d.app.verbosity {
                out.push(format!("verbosity {level}"));
            }
            Ok(out)
        }
        148 => one("zoom in"),
        149 => one("zoom out"),
        163 => one("diplomacy"),
        279 => Ok(vec!["line".into(), "renaming".into()]),
        _ => Err("no arm written for the option"),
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
    let saves =
        std::env::temp_dir().join(format!("attrition-5512-{learned}-{}", std::process::id()));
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
        a.verbosity = rondata::help::DEFAULT_VERBOSITY;
        a.camera = self.camera;
        a.camera.loc_x += 4000.0;
        if let Some(param) = n.upgrade {
            self.offer(param);
        }
    }

    /// **A state in which the panel offers an upgrade of `param`'s line**:
    /// the first age with every type of it and before it had, and what is
    /// after it not, that does; else the line's own type alone not had, and
    /// where neither offers one the row is unreached.
    fn offer(&mut self, param: i32) {
        let sim = self.d.app.world.runner.sim();
        let (tree, setup) = (&sim.tables.tech_tree, &sim.tables.setup);
        let own = sim.tables.unit_types[(param - UNIT0) as usize].tree;
        let ages: Vec<i32> = (0..tree.types.len())
            .map(|t| tree.age_in(setup, t))
            .collect();
        // A line one nation alone has (the War Elephants, ctrl M's) is
        // offered to no other: slot 0 is of its own nation first, then of
        // the first the line's mask takes.
        let mask = own.map_or(0, |t| tree.types[t].tribe_mask);
        let tribes: Vec<usize> = std::iter::once(self.tribe)
            .chain((0..tree.tribes.len()).filter(|t| mask >> t & 1 != 0))
            .collect();
        for (tribe, age) in tribes.iter().flat_map(|&t| (0..=9).map(move |a| (t, a))) {
            let sim = self.d.app.world.runner.sim_mut_for_a_test();
            sim.tech[0].tribe = tribe;
            sim.tech[0].ages = age;
            for (had, &of) in sim.tech[0].tech.iter_mut().zip(&ages) {
                *had = of <= age;
            }
            if queued(&self.d, 48, param) >= 0 {
                return;
            }
        }
        let sim = self.d.app.world.runner.sim_mut_for_a_test();
        sim.tech[0].ages = self.ages;
        sim.tech[0].tribe = self.tribe;
        sim.tech[0].tech.clone_from(&self.known);
        if let Some(own) = own {
            sim.tech[0].tech[own] = false;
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

/// The rows of [`keys::answered`] with their install columns, by entry.
fn rows(install: &std::path::Path) -> Vec<Row> {
    let (map, options) = keys::default_tables(install).expect("the key map");
    let modes = keys::default_modes(install).expect("the modes");
    let mut out: Vec<Row> = keys::answered()
        .into_iter()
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

/// **Whether a decided game stops the option's arm** (`semaphore[0] & 0x40`
/// at `Options::exec@007188c0`'s `caseD_3`, ahead of its second and third
/// switches). The cycles, the zoom, the pause, the windows, the help and a
/// page's next and back are the first switch's, ahead of it. A page's opener
/// is too, and asks `Group::can_activate(1)`, 0 under the same bit; a page's
/// building falls through to the gate.
fn gated(r: &Row) -> bool {
    matches!(r.option, 0..=4 | 9 | 10 | 14..=17 | 19 | 23..=29 | 33 | 34 | 36 | 44..=48
        | 51 | 53..=57 | 60 | 64 | 91 | 92 | 279)
}

/// **The states no row holds**: a name, the row whose state it is, the key
/// pressed (the keypad's `.` arrives as the `.` key, [`FOLD`]: entry 255
/// plain, and no entry under ctrl), the page open, and what the original
/// does.
/// `Options::do_auto_explore@0071cbf0` ends in `Options::reset`, the mode
/// back to standard.
fn states() -> [(&'static str, usize, i32, Option<i32>, Want); 4] {
    let explore = Command::Unitmask {
        mask: 0x100,
        set: -1,
    };
    [
        (
            "ctrl E, a build page open",
            151,
            0x2_0045,
            Some(0),
            Ok(vec![format!("order {explore:?}"), "page None".into()]),
        ),
        // Entry 255, the next idle Citizen: the one selected is the only one.
        ("keypad .", 147, 0x6e, None, one("camera")),
        ("ctrl keypad .", 147, 0x2_006e, None, Ok(vec![])),
        // No entry is on it: the mute of ours went with ctrl M's.
        ("ctrl shift M at a Stable", 301, 0x3_004d, None, Ok(vec![])),
    ]
}

/// **The keypad at the message** (item 5525): a virtual key of `WM_KEYDOWN`
/// and the one `SysMessageHandler::OnKey@00549450` is handed for it.
/// `d3dgl.dll`'s window procedure folds it at `0x10012750`, on the press and
/// the release, run under unicorn on the install's own DLL (the pass of
/// 2026-12-22, reader C's C1; `docs/GOLDEN.md`'s run1057 read the same). The
/// last three pass as they are.
const FOLD: [(i32, i32); 14] = [
    (0x60, 0x30),
    (0x61, 0x31),
    (0x62, 0x32),
    (0x63, 0x33),
    (0x64, 0x34),
    (0x65, 0x35),
    (0x66, 0x36),
    (0x67, 0x37),
    (0x68, 0x38),
    (0x69, 0x39),
    (0x6e, 0xbe),
    (0x6b, 0x6b),
    (0x6d, 0x6d),
    (0x2e, 0x2e),
];

/// **Every keypad key does what the key it arrives as does**: each of
/// [`FOLD`]'s taken eleven pressed at the window's door, plain and under
/// shift, ctrl, alt and ctrl alt, on a selected Citizen, against its folded
/// key's press on the same state; then typed into an open line. That the
/// folded key does something is held for the ten digits and the `.`: two
/// silences would agree. **Seen red** before item 5525's build.
#[test]
fn a_keypad_key_does_what_the_key_it_arrives_as_does() {
    use crate::wholekey::{ALT, CTRL, SHIFT};
    let Some(mut s) = stage(false) else {
        return;
    };
    let rows = rows(&install().expect("the install"));
    let citizen = needs(rows.iter().find(|r| r.entry == 147).expect("a row"));
    let mut wrong = Vec::new();
    for (vk, on_key) in FOLD.into_iter().filter(|f| f.0 != f.1) {
        for mods in [0, SHIFT, CTRL, ALT, CTRL | ALT] {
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

/// **P21 by a press**: `(agree, red, unreached)` of [`keys::answered`]'s
/// rows. The K of `play::keys::ORIGINAL_KEYS` is the three's sum; what the
/// window does is the first alone. The two unreached are 143 and 144, the
/// zoom's twins on the keypad's 3 and 9, which no press reaches in the
/// original either ([`FOLD`]).
const PRESSED: (usize, usize, usize) = (308, 0, 2);

/// `(red, pressed)` in a decided game, of the rows [`gated`] names (166 of
/// 167 before item 5519's one gate, `App::input`'s).
const DECIDED: (usize, usize) = (0, 167);

/// The rows [`gated`] does not name, pressed in a decided game and doing
/// there what they do in an open one: all but the save and load screens'
/// two, whose files the first round's press has made.
const DECIDED_OPEN: usize = 139;

/// The panel's cells an open game answers over the five selections of
/// [`a_decided_game_s_panel_answers_no_button`].
const PANEL_ACTED: usize = 26;

/// **P21 by a press, as found**: every [`keys::answered`] row pressed once
/// on [`needs`]' state, its whole effect against [`want`]'s, and pressed
/// again in a decided game where [`gated`] says it does nothing; then
/// [`states`]. **Seen red** on ctrl M under the mute item 5519 took out.
#[test]
fn every_answered_row_does_by_a_press_what_its_entry_does() {
    let Some(mut start) = stage(false) else {
        return;
    };
    let mut learned = stage(true).expect("the same install");
    let rows = rows(&install().expect("the install"));
    let mut wrong = Vec::new();
    // One press judged: whether it agrees.
    let mut judge = |what: String, got: &[String], want: &[String]| {
        let agrees = got == want;
        if !agrees {
            println!("RED {what}: {got:?} for {want:?}");
            wrong.push(format!("{what}: {got:?} for {want:?}"));
        }
        agrees
    };
    // Insert is entry 101, option 86, which ours does not answer.
    let (map, options) = keys::default_tables(&install().expect("the install")).expect("the map");
    let insert: Vec<usize> = (0..map.len()).filter(|&e| map[e].0 == 0x2d).collect();
    assert_eq!((&insert[..], options[101]), (&[101][..], (86, -1)));
    assert!(rows.iter().all(|r| r.entry != 101), "101 is answered");
    let citizen = needs(rows.iter().find(|r| r.entry == 147).expect("a row"));
    start.set(&citizen, false);
    judge("101 on 0x2d".into(), &start.press(0x2d), &[]);
    for (name, entry, key, page, want) in states() {
        let r = rows.iter().find(|r| r.entry == entry).expect("a row");
        start.set(&Needs { page, ..needs(r) }, false);
        let got = start.press(key);
        let want = want.expect("a state says its effect");
        judge(name.into(), &got, &want);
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
        let files = matches!(r.entry, 103 | 104);
        if files {
            s.d.app.recording = s.recording.take();
        }
        // The key the console is handed is the folded one, so no press
        // reaches an entry on a key the fold takes.
        let want = match FOLD.iter().find(|f| f.0 == r.key && f.1 != r.key) {
            Some(_) => Err("the window hands its key over as another"),
            None => want(&s.d, r, &n),
        };
        let reached = want.is_ok();
        let got = s.press(r.key);
        if files {
            s.recording = s.d.app.recording.take();
        }
        let what = format!("entry {} on {:#x}", r.entry, r.key);
        match want {
            Err(why) => {
                println!("UNREACHED {what}: {why}");
                count.2 += 1;
            }
            Ok(want) if judge(what.clone(), &got, &want) => count.0 += 1,
            Ok(_) => count.1 += 1,
        }
        if !reached {
            continue;
        }
        if gated(r) {
            s.set(&n, true);
            // The arrows' two play the default arm's sound ahead of `exec`.
            let heard = matches!(r.entry, 157 | 169).then(|| "feedback".to_string());
            let want: Vec<String> = heard.into_iter().collect();
            let got = s.press(r.key);
            let agrees = judge(format!("{what}, the game decided"), &got, &want);
            decided = (decided.0 + usize::from(!agrees), decided.1 + 1);
        } else if !files {
            s.set(&n, true);
            let want = self::want(&s.d, r, &n).expect("reached above");
            let got = s.press(r.key);
            open += usize::from(judge(format!("{what}, decided, no gate"), &got, &want));
        }
    }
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
        rows.len(),
        keys::ORIGINAL_KEYS.0,
        "a row a press for each of K"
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
/// (the keypad's digits and point arrive as the row's, [`FOLD`]).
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
        if keys::pressable(m.0) && !ide.contains(&e) {
            *by.entry(m.0 & 0xffff).or_default() |= 1 << (m.0 >> 16);
        }
    }
    let theirs: Vec<(i32, u8)> = by.into_iter().collect();
    assert_eq!(crate::wholekey::BOUND.as_slice(), theirs);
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
    let mut boxed = |decided: bool, x0: i32| {
        s.set(&n, decided);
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
        boxed(false, 560),
        (false, 0),
        "a live game's box in the fog"
    );
    let (reveal, taken) = boxed(true, 500);
    assert!(
        reveal && taken > 0,
        "a decided game's box took {taken}, the reveal {reveal}"
    );
    assert_eq!(boxed(false, 440), (false, 0), "the bit is read live");
    let _ = std::fs::remove_dir_all(&s.saves);
}
