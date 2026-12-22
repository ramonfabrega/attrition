//! **P21: the original's keys that do nothing do nothing here** (item
//! 5366, `docs/CLIENT_INPUT.md` §70). Each key of
//! [`wholekey::DOES_NOTHING`] and [`wholekey::CHEAT_OFF`] pressed through
//! the window's own key path, as `window_event` hands it (the bare key,
//! the modifiers, then the logical key), on a started game with one of
//! slot 0's units selected: no event reaches `Input::event`, no order is
//! issued, and the window's state is as it was.
use super::*;
use rondata::commands::Command;
use sim::observe::ObjId;

/// The press a whole key is: the logical key, the bare character, and the
/// modifiers.
fn press_of(whole: i32) -> (Key, Option<char>, input::Mods) {
    let mods = input::Mods {
        shift: whole & wholekey::SHIFT != 0,
        ctrl: whole & wholekey::CTRL != 0,
        alt: whole & wholekey::ALT != 0,
    };
    let vk = whole & 0xffff;
    let n = |k| (named(k), None, mods);
    match vk {
        0x08 => n(NamedKey::Backspace),
        0x21 => n(NamedKey::PageUp),
        0x22 => n(NamedKey::PageDown),
        0x23 => n(NamedKey::End),
        0x24 => n(NamedKey::Home),
        0x2d => n(NamedKey::Insert),
        0x2e => n(NamedKey::Delete),
        0x70..=0x7b => n(wholekey::F_KEYS[(vk - 0x70) as usize]),
        0x30..=0x39 => {
            let c = vk as u8 as char;
            (ch(&c.to_string()), Some(c), mods)
        }
        0xc0 if mods.shift => (ch("~"), Some('`'), mods),
        0xc0 => (ch("`"), Some('`'), mods),
        0xbb => (ch("="), Some('='), mods),
        0xbd => (ch("-"), Some('-'), mods),
        0xdb => (ch("["), Some('['), mods),
        0xdd => (ch("]"), Some(']'), mods),
        0x41..=0x5a => {
            let c = (vk as u8 as char).to_ascii_lowercase();
            (ch(&c.to_string()), Some(c), mods)
        }
        _ => panic!("no press for {whole:#x}"),
    }
}

/// What a press may change: the events fed, the orders issued, and the
/// window's own state.
#[derive(Debug, PartialEq)]
struct Seen {
    fed: usize,
    issued: usize,
    paused: bool,
    menu: bool,
    quitting: bool,
    diplomacy: bool,
    line: bool,
    playing: bool,
    selection: Vec<sim::observe::ObjId>,
    building: bool,
    camera: render::Camera,
    quit: bool,
}

/// The fields a press changed, by name.
fn changed(a: &Seen, b: &Seen) -> String {
    let mut out = Vec::new();
    let mut f = |n: &str, d: bool| {
        if d {
            out.push(n.to_string())
        }
    };
    f("fed", a.fed != b.fed);
    f("issued", a.issued != b.issued);
    f("paused", a.paused != b.paused);
    f("menu", a.menu != b.menu);
    f("quitting", a.quitting != b.quitting);
    f("diplomacy", a.diplomacy != b.diplomacy);
    f("line", a.line != b.line);
    f("playing", a.playing != b.playing);
    f("selection", a.selection != b.selection);
    f("building", a.building != b.building);
    f("camera", a.camera != b.camera);
    f("quit", a.quit != b.quit);
    out.join(", ")
}

fn seen(d: &Driver) -> Seen {
    Seen {
        fed: d.app.fed.len(),
        issued: d.app.issued.len(),
        paused: d.app.input.paused,
        menu: d.app.input.menu,
        quitting: d.app.input.quitting,
        diplomacy: d.app.diplomacy.open,
        line: d.app.input.line.is_some(),
        playing: d.app.playing,
        selection: d.app.input.selection.clone(),
        building: d.app.input.building,
        camera: d.app.camera,
        quit: d.app.quit,
    }
}

/// **The 36 and the 19, each a press that changes nothing.** A failing
/// key is listed with what it changed; the count of them is the assert.
#[test]
fn the_original_s_empty_keys_change_nothing_here() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.tick(100);
    let own = d
        .app
        .world
        .runner
        .scene(Some(0))
        .units
        .iter()
        .find(|u| u.owner == 0)
        .expect("slot 0 has a unit")
        .id;
    let mut acted = Vec::new();
    for &(entry, key) in wholekey::DOES_NOTHING.iter().chain(&wholekey::CHEAT_OFF) {
        d.app.input.selection = vec![own];
        d.app.input.building = false;
        let before = seen(&d);
        let (k, bare, mods) = press_of(key);
        d.app.input.mods = mods;
        d.app.ctrl = mods.ctrl;
        d.app.bare_key = bare;
        d.key(k);
        d.app.bare_key = None;
        d.app.ctrl = false;
        d.app.input.mods = input::Mods::default();
        let after = seen(&d);
        if after != before {
            println!("entry {entry} {key:#x} acted: {}", changed(&before, &after));
            acted.push(entry);
        }
        // Put back what a key changed, so the next starts as this one did.
        d.app.input.paused = before.paused;
        d.app.input.menu = false;
        d.app.input.quitting = false;
        d.app.input.line = None;
        d.app.input.console = false;
        if d.app.diplomacy.open {
            d.app.diplomacy.close();
        }
        d.app.playing = before.playing;
        d.app.camera = before.camera;
        d.app.quit = false;
    }
    println!(
        "keys that do nothing in the original: {} pressed, {} acted here",
        wholekey::DOES_NOTHING.len() + wholekey::CHEAT_OFF.len(),
        acted.len()
    );
    assert_eq!(acted, Vec::<usize>::new(), "entries whose key acted here");
}

/// **Option −1's two behind ours' `cheat_keys`** (item 5472,
/// `docs/CLIENT_INPUT.md` §106): `` ` `` and shift `` ` `` (entries 2 and
/// 3) on a started game, through the window's own key path with the bare
/// key, and `~` as a test types it with none. At 0, the original's retail
/// default, each press changes nothing; at 1 each opens the console's line,
/// as `Console::exec_keymap@007c2ce0`'s case 2 and 3 show its window.
#[test]
fn option_minus_one_s_two_answer_only_under_cheat_keys() {
    for cheat in [false, true] {
        let Some(mut d) = Driver::game() else {
            return;
        };
        d.app.args.cheat_keys = cheat;
        d.tick(0);
        d.tick(100);
        let presses = [
            (0xc0, press_of(0xc0)),
            (0x100c0, press_of(0x100c0)),
            (0xc0, (ch("`"), None, input::Mods::default())),
            (0x100c0, (ch("~"), None, input::Mods::default())),
        ];
        for (whole, (k, bare, mods)) in presses {
            let before = seen(&d);
            d.app.input.mods = mods;
            d.app.bare_key = bare;
            d.key(k.clone());
            d.app.bare_key = None;
            d.app.input.mods = input::Mods::default();
            let after = seen(&d);
            if cheat {
                assert!(
                    d.app.input.line.is_some() && d.app.input.console,
                    "{k:?} ({whole:#x}, bare {bare:?}) under cheat_keys opened no console"
                );
                assert_eq!((after.fed, after.issued), (before.fed + 1, before.issued));
            } else {
                assert_eq!(
                    after,
                    before,
                    "{k:?} ({whole:#x}, bare {bare:?}) at cheat_keys 0 acted: {}",
                    changed(&before, &after)
                );
            }
            d.app.input.line = None;
            d.app.input.console = false;
        }
    }
}

/// **Ours' `StartConsole`** (item 5472, §106): a game started from the
/// page under `--start-console` opens on the console's line, as
/// `Game::solo_checks@00588110` shows the original's console window at
/// the game's start; with no switch it opens on no line.
#[test]
fn start_console_opens_the_console_at_the_game_s_start() {
    for on in [false, true] {
        let Some(mut d) = Driver::page_with(if on { &["--start-console"] } else { &[] }) else {
            return;
        };
        d.start();
        assert_eq!(
            (d.app.input.line.is_some(), d.app.input.console),
            (on, on),
            "the console's line at the start, --start-console {on}"
        );
    }
}

/// **Item 5465a, riding 5472: the window loads the goods' and the goody
/// box's volumes.** An empty box's good and item walks test against
/// `Input::good_volumes` and `item_volumes`; the window built its `Input`
/// with neither, so ours' game selected no good and no item. Both are the
/// install's, on the page's `Input` and on the started game's.
#[test]
fn the_window_loads_the_good_and_item_volumes() {
    let Some(mut d) = Driver::page() else {
        return;
    };
    let loaded = |d: &Driver| {
        (
            d.app.input.good_volumes.is_empty(),
            d.app.input.item_volumes.is_empty(),
        )
    };
    assert_eq!(loaded(&d), (false, false), "the page's input");
    d.start();
    assert_eq!(loaded(&d), (false, false), "the started game's input");
}

/// **The default arm's six** (item 5397, `docs/CLIENT_INPUT.md` §76.6): each
/// key of [`wholekey::DEFAULT`] pressed through the window's own key path
/// on a started game, with one of slot 0's units selected, a build page
/// open, a placement and a pick armed. `Options::exec` with option −1
/// clears `selecting_spot` and `drop_type` and leaves the mode and the
/// selection: here every arm goes, the page and the selection stay, no
/// order is issued, nothing else moves, and the feedback sound is owed
/// once a press.
#[test]
fn the_default_arm_s_keys_clear_the_armed_option_here() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.tick(100);
    let own = d
        .app
        .world
        .runner
        .scene(Some(0))
        .units
        .iter()
        .find(|u| u.owner == 0)
        .expect("slot 0 has a unit")
        .id;
    let mut wrong = Vec::new();
    for &(entry, key) in &wholekey::DEFAULT {
        d.app.input.selection = vec![own];
        d.app.input.building = false;
        d.app.input.page = Some(0);
        d.app.input.placing = Some(424);
        d.app.input.picking = Some(input::OPTION_MOVE_TO);
        d.app.input.casting = Some(0);
        d.app.input.garrisoning = true;
        let before = seen(&d);
        let sounds = d.app.feedback;
        let (k, bare, mods) = press_of(key);
        d.app.input.mods = mods;
        d.app.ctrl = mods.ctrl;
        d.app.bare_key = bare;
        d.key(k);
        d.app.bare_key = None;
        d.app.ctrl = false;
        d.app.input.mods = input::Mods::default();
        let after = seen(&d);
        let i = &d.app.input;
        let armed = (i.placing, i.picking, i.casting, i.garrisoning);
        let played = d.app.feedback - sounds;
        let ok = after == before
            && armed == (None, None, None, false)
            && i.page == Some(0)
            && played == 1;
        if !ok {
            println!(
                "entry {entry} {key:#x}: changed [{}], armed {armed:?}, page {:?}, feedback {played}",
                changed(&before, &after),
                i.page
            );
            wrong.push(entry);
        }
        d.app.input.paused = before.paused;
        d.app.input.menu = false;
        d.app.input.line = None;
        d.app.input.console = false;
        d.app.playing = before.playing;
        d.app.camera = before.camera;
    }
    assert_eq!(wrong, Vec::<usize>::new(), "the default arm's entries");
}

/// **The help keys, option 126** (item 5400, `docs/CLIENT_INPUT.md` §80):
/// ctrl Z and ctrl alt 1 to 3 pressed through the window's own key path,
/// in an order that walks every step of [`wholekey::next_verbosity`], on
/// a started game with one of slot 0's units selected, a build page open,
/// a placement and a pick armed. `exec_keymap`'s default arm plays
/// `S_FEEDBACK`; `Options::exec`'s common block clears `selecting_spot`
/// and `drop_type`; its arm for 126 sets `prefs.verbosity` and plays
/// `S_PREF_CHANGE`. Here every arm goes, the page and the selection stay,
/// no order is issued, nothing else moves, both sounds are owed once a
/// press, and the level is the original's.
#[test]
fn the_help_keys_set_the_help_s_level_here() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.tick(100);
    let own = d
        .app
        .world
        .runner
        .scene(Some(0))
        .units
        .iter()
        .find(|u| u.owner == 0)
        .expect("slot 0 has a unit")
        .id;
    assert_eq!(d.app.verbosity, rondata::help::DEFAULT_VERBOSITY);
    // `(the whole key, the level before, the level after)`: ctrl Z from
    // medium walks high, low, medium; each of ctrl alt 1 to 3 sets its
    // own; ctrl Z again; then ctrl shift Z (entry 115, option 127, item
    // 5427) walks down, high, medium, low, high, and takes none to high.
    // The keys are the install's (`play::keys`), not `wholekey::HELP`'s.
    let (z, z_down) = (0x2005a, 0x3005a);
    let presses = [
        (z, None, 3),
        (z, None, 1),
        (z, None, 2),
        (0x60031, None, 1),
        (0x60033, None, 3),
        (0x60032, None, 2),
        (z, None, 3),
        (z_down, None, 2),
        (z_down, None, 1),
        (z_down, None, 3),
        (z_down, Some(0), 3),
    ];
    let mut wrong = Vec::new();
    for (i, &(key, from, level)) in presses.iter().enumerate() {
        if let Some(v) = from {
            d.app.verbosity = v;
        }
        let entry = wholekey::action(key);
        d.app.input.selection = vec![own];
        d.app.input.building = false;
        d.app.input.page = Some(0);
        d.app.input.placing = Some(424);
        d.app.input.picking = Some(input::OPTION_MOVE_TO);
        d.app.input.casting = Some(0);
        d.app.input.garrisoning = true;
        let before = seen(&d);
        let sounds = (d.app.feedback, d.app.pref_changes);
        let (k, bare, mods) = press_of(key);
        d.app.input.mods = mods;
        d.app.ctrl = mods.ctrl;
        d.app.bare_key = bare;
        d.key(k);
        d.app.bare_key = None;
        d.app.ctrl = false;
        d.app.input.mods = input::Mods::default();
        let after = seen(&d);
        let i_ = &d.app.input;
        let armed = (i_.placing, i_.picking, i_.casting, i_.garrisoning);
        let played = (d.app.feedback - sounds.0, d.app.pref_changes - sounds.1);
        let ok = after == before
            && armed == (None, None, None, false)
            && i_.page == Some(0)
            && played == (1, 1)
            && d.app.verbosity == level;
        if !ok {
            println!(
                "press {i}: {entry:?} {key:#x}: changed [{}], armed {armed:?}, page {:?}, \
                 sounds {played:?}, level {} for {level}",
                changed(&before, &after),
                i_.page,
                d.app.verbosity
            );
            wrong.push(i);
        }
        d.app.verbosity = level;
        d.app.input.paused = before.paused;
        d.app.input.menu = false;
        d.app.input.line = None;
        d.app.input.console = false;
        d.app.input.selection = before.selection.clone();
        d.app.playing = before.playing;
        d.app.camera = before.camera;
    }
    assert_eq!(wrong, Vec::<usize>::new(), "the help keys' presses");
}

/// **`OPTION_ADVANCE` and `OPTION_ABOUT`** (item 5411,
/// `docs/CLIENT_INPUT.md` §80.6): F (156), ctrl Up (157) and ctrl Down
/// (169) through the window's own key path on a started game. On one of
/// slot 0's units alone, a unit no group holds, each mints the arm's
/// group and `move_to(x, y, QUEUE_NEW, 1, angle, ATTACK_TO, −1, −1, 0)`,
/// the point the unit's own record stepped `0x480` ahead or `0xc0`
/// behind along its heading, computed here from the record. F reaches
/// the arm for every unit selection with the page shut (a citizen's too,
/// where ours' Farm key stood), and not on a building or with the page
/// open (the Farm, entry 195). Shift F is no unit entry's.
#[test]
fn the_advance_keys_step_the_selection_here() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.tick(100);
    let sim = d.app.world.runner.sim();
    let units: Vec<(ObjId, usize, sim::Pos, i32, bool, Option<usize>)> = sim
        .units
        .iter()
        .enumerate()
        .filter(|(_, u)| u.owner == 0 && u.alive() && u.on_map)
        .map(|(i, u)| {
            let id = ObjId { who: 0, o: u.index };
            let gathering = sim.worker_is_gathering(i);
            (id, i, u.pos, u.movement.heading.0, gathering, u.ty)
        })
        .collect();
    let citizen = units
        .iter()
        .find(|u| u.5 == Some(0))
        .copied()
        .expect("a citizen");
    let mut wrong = Vec::new();
    let press = |d: &mut Driver, sel: &[ObjId], key: Key, mods: input::Mods, page| {
        d.app.input.selection = sel.to_vec();
        d.app.input.building = false;
        d.app.input.page = page;
        d.app.input.placing = None;
        d.app.input.mods = mods;
        d.app.ctrl = mods.ctrl;
        let n = d.app.minted.len();
        d.key(key);
        d.app.ctrl = false;
        d.app.input.mods = input::Mods::default();
        d.app.minted.get(n).map(|o| o.2.clone())
    };
    let ctrl = input::Mods {
        ctrl: true,
        ..input::Mods::default()
    };
    let step = |p: sim::Pos, h: i32, dist: i32| {
        let a = sim::movement::Angle(h);
        (
            p.x + sim::movement::sin_component(a, dist),
            p.y - sim::movement::cos_component(a, dist),
        )
    };
    // The arm's `local_34`, read: `0x480` for 24, `0xffffff40` for 23
    // (not `input::ADVANCE` and `ABOUT`, so a wrong constant parts here).
    let presses = [
        ("F", ch("f"), input::Mods::default(), 0x480),
        ("ctrl Up", named(NamedKey::ArrowUp), ctrl, 0x480),
        ("ctrl Down", named(NamedKey::ArrowDown), ctrl, -0xc0),
    ];
    for &(id, i, p, h, gathering, ty) in &units {
        for (name, key, mods, dist) in presses.clone() {
            let got = press(&mut d, &[id], key, mods, None);
            let want = (!gathering).then(|| {
                let (x, y) = step(p, h, dist);
                (x, y, h)
            });
            let move_to = got.as_ref().and_then(|cmds| match cmds.last() {
                Some(&Command::MoveTo {
                    to_x,
                    to_y,
                    set_angle: 1,
                    angle,
                    orders,
                    queued: 2,
                    form: -1,
                    width: -1,
                    disembark: 0,
                }) if orders == sim::ids::order::ATTACK_TO as i8 && cmds.len() == 2 => {
                    Some((to_x, to_y, angle))
                }
                _ => None,
            });
            println!("{name} on unit {i} ({ty:?}, at {p:?}, heading {h:#x}): {got:?}");
            if move_to != want {
                wrong.push(format!("{name} on unit {i}: {move_to:?} for {want:?}"));
            }
        }
    }
    // The reach: a citizen with the page open takes the Farm (195), not
    // the step; shift F is no unit's.
    let got = press(
        &mut d,
        &[citizen.0],
        ch("f"),
        input::Mods::default(),
        Some(0),
    );
    if got.is_some() || d.app.input.placing.is_none() {
        wrong.push(format!(
            "F, page open: {got:?}, placing {:?}",
            d.app.input.placing
        ));
    }
    let shift = input::Mods {
        shift: true,
        ..input::Mods::default()
    };
    if let Some(got) = press(&mut d, &[citizen.0], ch("F"), shift, None) {
        wrong.push(format!("shift F: {got:?}"));
    }
    assert!(units.len() > 1, "slot 0's units");
    assert_eq!(wrong, Vec::<String>::new(), "the advance keys");
}

/// **Ctrl Up's reach, entry 157's kind −3** (item 5427,
/// `docs/CLIENT_INPUT.md` §84.1): `KeyMap::lookup@007d4780` takes entry
/// 157 (`OPTION_FORWARD2`, ctrl Up) only on a select group with members
/// and no building, and no other entry binds ctrl Up, so on a Missile
/// Silo, or on nothing, `Console::on_key_down` never runs `exec_keymap`:
/// no `S_FEEDBACK`, and `Options::exec`'s common block never clears the
/// armed pick. Entry 169 (`OPTION_DOWN`, ctrl Down) is kind −1 and reaches
/// every selection: the feedback, and the pick cleared.
#[test]
fn ctrl_up_is_a_unit_selection_s_alone_here() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.tick(100);
    // Slot 0's first building made a Missile Silo, the selection B arms
    // the attack-ground pick on (entry 330).
    let silo = {
        let sim = d.app.world.runner.sim_mut_for_a_test();
        let b = sim
            .buildings
            .iter()
            .position(|b| b.owner == 0 && b.alive)
            .expect("slot 0 has a building");
        sim.buildings[b].ty = Some((input::MISSILE_SILO - rondata::load::BASE_BUILDTYPES) as usize);
        ObjId {
            who: 0,
            o: sim.buildings[b].index,
        }
    };
    d.tick(300);
    let ctrl = input::Mods {
        ctrl: true,
        ..input::Mods::default()
    };
    let mut wrong = Vec::new();
    // `(what, selection, building, key, the pick kept, feedback owed)`.
    let presses = [
        (
            "ctrl Up on the Silo",
            vec![silo],
            true,
            NamedKey::ArrowUp,
            true,
            0,
        ),
        (
            "ctrl Up on nothing",
            vec![],
            false,
            NamedKey::ArrowUp,
            true,
            0,
        ),
        (
            "ctrl Down on the Silo",
            vec![silo],
            true,
            NamedKey::ArrowDown,
            false,
            1,
        ),
        (
            "ctrl Down on nothing",
            vec![],
            false,
            NamedKey::ArrowDown,
            false,
            1,
        ),
    ];
    for (name, sel, building, key, kept, owed) in presses {
        d.app.input.selection = sel.clone();
        d.app.input.building = building;
        d.app.input.page = None;
        d.app.input.picking = None;
        if building {
            d.key(ch("b"));
            assert_eq!(
                d.app.input.picking,
                Some(input::OPTION_ATTACK_GROUND),
                "B on the Silo arms the attack-ground pick"
            );
        } else {
            d.app.input.picking = Some(input::OPTION_ATTACK_GROUND);
        }
        let before = seen(&d);
        let sounds = d.app.feedback;
        d.app.input.mods = ctrl;
        d.app.ctrl = true;
        d.key(named(key));
        d.app.ctrl = false;
        d.app.input.mods = input::Mods::default();
        let mut after = seen(&d);
        // A reached press feeds the step's one event.
        let fed = after.fed - before.fed;
        after.fed = before.fed;
        let picking = d.app.input.picking;
        let played = d.app.feedback - sounds;
        let want = kept.then_some(input::OPTION_ATTACK_GROUND);
        if after != before || picking != want || played != owed || fed != owed {
            wrong.push(format!(
                "{name}: changed [{}], picking {picking:?} for {want:?}, feedback {played} for {owed}",
                changed(&before, &after)
            ));
        }
    }
    assert_eq!(
        wrong,
        Vec::<String>::new(),
        "ctrl Up's and ctrl Down's reach"
    );
}

/// **The panel's keys through the window's own path** (item 5506,
/// `docs/CLIENT_INPUT.md` §113.4), on a citizen: alt Z, which a platform
/// hands over composed, ctrl Delete and ctrl E, their orders; and B, the
/// economic page, with nothing placed.
#[test]
fn the_panel_s_keys_reach_the_layer() {
    let Some(mut d) = Driver::game() else {
        return;
    };
    d.tick(0);
    d.tick(100);
    let sim = d.app.world.runner.sim();
    let own = sim
        .units
        .iter()
        .filter(|u| u.owner == 0)
        .map(|u| ObjId { who: 0, o: u.index })
        .find(|&id| input::citizen_of(sim, 0, id).is_some())
        .expect("slot 0 has a citizen");
    for (key, bare, ctrl, want) in [
        (ch("Ω"), Some('z'), false, Command::Alarm),
        (
            named(NamedKey::Delete),
            None,
            true,
            Command::Disband { all: 1 },
        ),
        (
            ch("\u{5}"),
            Some('e'),
            true,
            Command::Unitmask {
                mask: 0x100,
                set: -1,
            },
        ),
    ] {
        d.app.input.selection = vec![own];
        d.app.input.building = false;
        let before = d.app.minted.len();
        d.app.input.mods.ctrl = ctrl;
        d.app.input.mods.alt = !ctrl;
        d.app.ctrl = ctrl;
        d.app.bare_key = bare;
        d.key(key);
        d.app.bare_key = None;
        d.app.ctrl = false;
        d.app.input.mods = input::Mods::default();
        let got: Vec<&Command> = d.app.minted[before..]
            .iter()
            .filter_map(|o| o.2.last())
            .collect();
        assert_eq!(got, [&want], "{bare:?}");
    }
    d.app.input.selection = vec![own];
    d.key(ch("b"));
    assert_eq!(
        (d.app.input.page, d.app.input.placing),
        (Some(input::OPTION_BUILD), None),
        "B opens the economic page"
    );
}
