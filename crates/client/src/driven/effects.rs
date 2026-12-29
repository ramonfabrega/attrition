//! **Every order kind the client mints reaches the game, counted by its
//! effect** (item 5498, `docs/CLIENT_INPUT.md` §110.3).
//!
//! The kinds are read off the client's own source ([`minted_kinds`]), so a
//! kind a later key mints joins by itself and fails here until it has a
//! case. Each case is one package on a real game, and three things are
//! asked of it: whether [`rondata::input::is_input`] keeps it, what the
//! pump's `Applied` says, and whether the simulation parts from its twins.
//! There are two twins: the package's `group` alone, and that `group`
//! pushed into the pool with nothing behind it, since every entry pushes
//! before it acts and a push alone is no effect.
use super::*;
use rondata::commands::Command;
use rondata::diff::Built;
use rondata::input::{Stream, is_input};
use sim::ids::order::{
    AIR_ATTACK_GROUND, AIR_PATROL, ATTACK_GROUND, GARRISON, GROUP_PATROL, MOVE_TO, STRAFE,
    TRADE_ROUTE,
};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

/// Comments, strings and character literals blanked, newlines kept.
fn code(src: &str) -> String {
    let b: Vec<char> = src.chars().collect();
    let mut out = String::with_capacity(src.len());
    let mut i = 0;
    let at = |i: usize| b.get(i).copied().unwrap_or('\0');
    while i < b.len() {
        let c = b[i];
        let ident = i > 0 && (b[i - 1].is_alphanumeric() || b[i - 1] == '_');
        if c == '/' && at(i + 1) == '/' {
            while i < b.len() && b[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && at(i + 1) == '*' {
            let mut depth = 0;
            while i < b.len() {
                if b[i] == '/' && at(i + 1) == '*' {
                    depth += 1;
                    i += 2;
                } else if b[i] == '*' && at(i + 1) == '/' {
                    depth -= 1;
                    i += 2;
                    if depth == 0 {
                        break;
                    }
                } else {
                    i += 1;
                }
            }
        } else if c == 'r' && !ident && (at(i + 1) == '"' || at(i + 1) == '#') {
            let mut n = 0;
            while at(i + 1 + n) == '#' {
                n += 1;
            }
            if at(i + 1 + n) != '"' {
                out.push(c);
                i += 1;
                continue;
            }
            i += n + 2;
            while i < b.len() && !(b[i] == '"' && (0..n).all(|k| at(i + 1 + k) == '#')) {
                i += 1;
            }
            i += n + 1;
            out.push_str("\"\"");
        } else if c == '"' {
            i += 1;
            while i < b.len() && b[i] != '"' {
                i += if b[i] == '\\' { 2 } else { 1 };
            }
            i += 1;
            out.push_str("\"\"");
        } else if c == '\'' && (at(i + 1) == '\\' || at(i + 2) == '\'') {
            i += if at(i + 1) == '\\' { 3 } else { 2 };
            while i < b.len() && b[i] != '\'' {
                i += 1;
            }
            i += 1;
            out.push_str("' '");
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

/// The index past the bracket that closes the one at `open`.
fn past(b: &[u8], open: usize) -> usize {
    let mut depth = 0;
    for (i, &c) in b.iter().enumerate().skip(open) {
        match c {
            b'{' | b'(' | b'[' => depth += 1,
            b'}' | b')' | b']' => {
                depth -= 1;
                if depth == 0 {
                    return i + 1;
                }
            }
            _ => {}
        }
    }
    b.len()
}

/// `code` with every item under `#[cfg(test)]` cut.
fn without_tests(mut s: String) -> String {
    const MARK: &str = "#[cfg(test)]";
    while let Some(at) = s.find(MARK) {
        let b = s.as_bytes();
        let mut i = at + MARK.len();
        while i < b.len() && b[i] != b'{' && b[i] != b';' {
            i = if b[i] == b'(' || b[i] == b'[' {
                past(b, i)
            } else {
                i + 1
            };
        }
        let end = if b.get(i) == Some(&b'{') {
            past(b, i)
        } else {
            (i + 1).min(b.len())
        };
        s.replace_range(at..end, "");
    }
    s
}

/// The kinds one file's code constructs: a `Command::X` that is no pattern.
/// A pattern has `..` in its braces, or stands before `=>`, `|`, `if` or a
/// lone `=`.
fn constructed(s: &str, into: &mut BTreeSet<String>) {
    const NAME: &str = "Command::";
    let b = s.as_bytes();
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let blank = |mut i: usize| {
        while i < b.len() && b[i].is_ascii_whitespace() {
            i += 1;
        }
        i
    };
    for (at, _) in s.match_indices(NAME) {
        if at > 0 && word(b[at - 1]) {
            continue;
        }
        let from = at + NAME.len();
        let mut i = from;
        while i < b.len() && word(b[i]) {
            i += 1;
        }
        let kind = &s[from..i];
        if !kind.starts_with(|c: char| c.is_ascii_uppercase()) {
            continue;
        }
        i = blank(i);
        if b.get(i) == Some(&b'{') {
            let end = past(b, i);
            if s[i..end].contains("..") {
                continue;
            }
            i = blank(end);
        }
        while b.get(i) == Some(&b')') {
            i = blank(i + 1);
        }
        let rest = &s[i..];
        let pattern = rest.starts_with("=>")
            || (rest.starts_with('|') && !rest.starts_with("||"))
            || rest.starts_with("if ")
            || (rest.starts_with('=') && !rest.starts_with("=="));
        if !pattern {
            into.insert(kind.to_string());
        }
    }
}

/// The kinds the functions of one of `rondata`'s files hand out: a `pub fn`
/// whose signature answers a `Command`, by its name and what its own body
/// constructs. The decoder's builds none itself, so it names nothing.
fn handed(s: &str, into: &mut Vec<(String, BTreeSet<String>)>) {
    for (at, _) in s.match_indices("pub fn ") {
        let sig = &s[at + 7..];
        let Some(open) = sig.find(['{', ';']).filter(|&i| sig[i..].starts_with('{')) else {
            continue;
        };
        let answers = sig[..open].rsplit_once("->").map_or("", |r| r.1);
        if !answers.contains("Command") {
            continue;
        }
        let name = sig.split(['(', '<']).next().unwrap_or("").to_string();
        let mut kinds = BTreeSet::new();
        constructed(&sig[open..past(sig.as_bytes(), open)], &mut kinds);
        if !kinds.is_empty() {
            into.push((name, kinds));
        }
    }
}

/// **The kinds the client mints**, by variant name: every file `main.rs`
/// reaches by its `mod` lines, what `#[cfg(test)]` covers left out, and
/// what a function of `rondata`'s that one of them calls hands it (item
/// 5516: `leader_options` is built in `rondata::prefs`).
fn minted_kinds() -> BTreeSet<String> {
    let src = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src");
    let ours = sources(src.join("main.rs"), src.clone());
    let lib = src.join("../../rondata/src");
    let mut handed_out = Vec::new();
    for s in sources(lib.join("lib.rs"), lib) {
        handed(&s, &mut handed_out);
    }
    let mut kinds = BTreeSet::new();
    for s in &ours {
        constructed(s, &mut kinds);
        for (name, built) in &handed_out {
            if s.contains(&format!("{name}(")) {
                kinds.extend(built.iter().cloned());
            }
        }
    }
    kinds
}

/// The text of every file `root` reaches by its `mod` lines, tests out.
fn sources(root: PathBuf, src: PathBuf) -> Vec<String> {
    let mut out = Vec::new();
    let mut open = vec![(root, src)];
    while let Some((file, dir)) = open.pop() {
        let text =
            std::fs::read_to_string(&file).unwrap_or_else(|e| panic!("{}: {e}", file.display()));
        let s = without_tests(code(&text));
        for line in s.lines() {
            let line = line.trim();
            let line = line.strip_prefix("pub ").unwrap_or(line);
            let line = line.strip_prefix("pub(crate) ").unwrap_or(line);
            if let Some(m) = line.strip_prefix("mod ").and_then(|r| r.strip_suffix(';')) {
                open.push((dir.join(format!("{m}.rs")), dir.join(m)));
            }
        }
        out.push(s);
    }
    out
}

/// The scan reads constructions and not patterns, and nothing of a test's.
#[test]
fn the_scan_reads_what_is_constructed() {
    let s = r##"
        // Command::Ping in a comment
        fn a() -> Command { Command::Halt }
        fn b(c: &Command) { match c { Command::Alarm | Command::Quit { .. } => (),
            Some(Command::Buy { who, good }) => (), Command::Recall if x => () } }
        fn c() { let s = "Command::Begin"; let r = r#"Command::Chat"#; if let Command::Trade { ox } = c {} }
        fn d() -> Vec<Command> { vec![g, Command::Sell { who: f(1), good: '}' }] }
        #[cfg(test)]
        mod tests { fn t() { Command::Resign { play: 0 } } }
        #[cfg(test)]
        const T: [i32; 2] = [1, 2];
        fn e() { f(Command::Patrol { to_x }) }
    "##;
    let mut got = BTreeSet::new();
    constructed(&without_tests(code(s)), &mut got);
    let got: Vec<&str> = got.iter().map(String::as_str).collect();
    assert_eq!(got, ["Halt", "Patrol", "Sell"]);
    let lib = r"
        pub fn issue(&self, who: i32) -> Command { Command::Halt }
        pub fn read(c: &mut Cur) -> Result<Command, Error> { one(c) }
        fn one(c: &mut Cur) -> Result<Command, Error> { Ok(Command::Alarm) }
        pub fn skip(c: &Command) { f(Command::Recall) }
    ";
    let mut got = Vec::new();
    handed(&without_tests(code(lib)), &mut got);
    let halt = BTreeSet::from(["Halt".to_string()]);
    assert_eq!(got, [("issue".to_string(), halt)]);
}

/// A hash of everything the simulation prints of itself.
struct Digest(u64);

impl std::fmt::Write for Digest {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        for b in s.bytes() {
            self.0 = (self.0 ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
        }
        Ok(())
    }
}

fn digest(built: &Built) -> u64 {
    let mut d = Digest(0xcbf2_9ce4_8422_2325);
    write!(d, "{:?}", built.sim).expect("the hash takes every byte");
    d.0
}

/// The game the cases are asked on, with the objects they name.
struct Stage {
    built: Built,
    frame: i32,
    /// Object numbers of slot 0's, by the name a case gives them.
    own: BTreeMap<&'static str, i16>,
    /// An enemy's unit of slot 1's.
    foe: i16,
    at: sim::Pos,
    /// The point the orders on the ground name.
    to: sim::Pos,
}

const UNITS: i32 = rondata::load::BASE_UNITTYPES;
const BUILDS: i32 = rondata::load::BASE_BUILDTYPES;

fn stage() -> Option<Stage> {
    use sim::ids::ty;
    // Three seats: a third leader for the orders on one at peace.
    let mut d = Driver::page()?;
    let roster = rondata::lobby::Roster::read(&d.app.args.install).expect("the roster");
    let page = d.app.page.as_mut().expect("the page");
    page.choices
        .apply(&rondata::lobby::Event::AddSeat, &roster)
        .expect("a third seat");
    d.start();
    d.tick(0);
    d.tick(100);
    let mut built = d.app.world.runner.built_for_a_test();
    let mut frame = d.app.world.runner.frame() as i32;
    let sim = &mut built.sim;
    // Every technology, in the last age, a full purse, and slot 1 at war.
    sim.tech[0].ages = 9;
    for t in 0..sim.tech[0].tech.len() {
        sim.tech[0].tech[t] = true;
    }
    sim.economy.ledgers[0].bucket = [5_000; 6];
    sim.set_diplo(0, 1, 0);
    sim.set_diplo(0, 2, 1);
    let first = sim.units.iter().position(|u| u.owner == 0).expect("a unit");
    let at = sim.units[first].pos;
    // Towards the map's middle: the seat stands by the east edge, and a
    // point past it is clamped onto the Airbase.
    let inward = if at.x > sim.world.width() * sim::world::UNITS_PER_CELL / 2 {
        -1
    } else {
        1
    };
    let mut own = BTreeMap::new();
    let mut handle = BTreeMap::new();
    for (name, t, dx) in [
        ("citizen", ty::PEASANTS as i32, 0),
        ("citizen in", ty::PEASANTS as i32, 0),
        ("scout", ty::SCOUT as i32, 200),
        ("catapult", ty::CATAPULT as i32, 400),
        ("general", ty::GENERAL as i32, 600),
        ("caravan", ty::CARAVAN as i32, 800),
        ("carrier", ty::AIRCRAFTCARRIER as i32, 0),
        // `FIGHTERBOMBER`, the one line a Carrier carries.
        ("plane aboard", 0x134, 0),
        ("plane", ty::BOMBER as i32, 0),
        ("plane in", ty::BOMBER as i32, 0),
        ("missile", ty::CRUISE as i32, 0),
        ("missile, the second", ty::CRUISE as i32, 0),
    ] {
        let u = sim.init_unit(
            0,
            (t - UNITS) as usize,
            sim::Pos::new(at.x + inward * dx, at.y),
        );
        own.insert(name, sim.units[u].index);
        handle.insert(name, u);
    }
    // Carried across water: a leader of transport level 0 may only clear it.
    sim.units[handle["catapult"]].auto_transport = true;
    let mut stand = |sim: &mut sim::Sim, name, t: i32, dx: i32, dy: i32| {
        let pos = sim::Pos::new(at.x + inward * dx, at.y + dy);
        let mut s = sim.setup();
        let b = s.init_build(0, (t - BUILDS) as usize, pos, false);
        s.activate(b, false, true);
        own.insert(name, sim.buildings[b].index);
        b
    };
    let airbase = stand(sim, "airbase", ty::AIRBASE as i32, 3_000, 0);
    let silo = stand(sim, "silo", crate::input::MISSILE_SILO, 3_000, 3_000);
    let farm = ty::FARM as i32;
    stand(sim, "farm", farm, 1_500, 2_500);
    let site = sim.setup().init_build(
        0,
        ((ty::BARRACKS as i32) - BUILDS) as usize,
        sim::Pos::new(at.x + inward * 1_500, at.y - 2_500),
        false,
    );
    own.insert("site", sim.buildings[site].index);
    let city = sim
        .buildings
        .iter()
        .position(|b| b.owner == 0 && b.alive && b.city.is_some())
        .expect("slot 0 has a city");
    own.insert("city", sim.buildings[city].index);
    sim.go_inside(handle["plane"], airbase);
    sim.go_inside(handle["plane in"], airbase);
    sim.go_inside(handle["citizen in"], city);
    sim.go_inside(handle["missile"], silo);
    sim.go_inside(handle["missile, the second"], silo);
    sim.setup().board(handle["plane aboard"], handle["carrier"]);
    // One plane out on a patrol of its own, the other still inside.
    let out = sim::Pos::new(at.x + inward * 15_000, at.y);
    let u = handle["plane"];
    let mut g = sim::groups::group::Group::stack(0);
    sim.group_add(&mut g, u);
    sim.command()
        .group_action_patrol(&g, out, sim::orders::QueuePos::New);
    for _ in 0..120 {
        sim.command().tick();
        frame += 1;
    }
    assert!(
        sim.units[u].on_map && sim.units[u].inside.is_none(),
        "it flies"
    );
    // The foe last, so no tick fights it.
    let f = sim.init_unit(
        1,
        ((ty::CATAPULT as i32) - UNITS) as usize,
        sim::Pos::new(at.x + inward * 1_000, at.y),
    );
    let foe = sim.units[f].index;
    Some(Stage {
        built,
        frame,
        own,
        foe,
        at,
        to: sim::Pos::new(at.x + inward * 9_000, at.y + 1_000),
    })
}

/// What one package did: kept as input, what `Applied` skipped, and
/// whether the simulation parts from both twins.
#[derive(Debug)]
struct Did {
    input: bool,
    skipped: Vec<&'static str>,
    parts: bool,
}

impl Stage {
    /// The package on a copy of the game, and its `Applied`.
    fn after(&self, cmds: Vec<Command>) -> (Built, Vec<&'static str>) {
        let mut built = self.built.clone();
        let mut stream = Stream::pump_empty();
        stream.push(&(self.frame, 0, cmds));
        let done = stream.apply(self.frame, &mut built);
        (built, done.skipped.keys().map(|k| k.1).collect())
    }

    /// The twins' digests: `group` alone, and `group` pushed.
    fn twins(&self, group: Option<&Vec<i16>>) -> [u64; 2] {
        let Some(objects) = group else {
            return [digest(&self.built); 2];
        };
        let (mut built, _) = self.after(vec![group_of(objects)]);
        let alone = digest(&built);
        let buildings: Vec<usize> = objects
            .iter()
            .filter_map(|&o| built.sim.building_by_o(0, o))
            .collect();
        if buildings.is_empty() {
            let mut g = sim::groups::group::Group::stack(0);
            for &o in objects {
                let u = built.sim.unit_by_o(0, o).expect("a staged unit");
                built.sim.group_add(&mut g, u);
            }
            assert!(built.sim.command().push_group(&mut g, true));
        } else {
            built.sim.command().push_command_buildings(0, &buildings);
        }
        [alone, digest(&built)]
    }

    /// The game with a case's own set-up package played.
    fn set_up(&self, before: Vec<Command>) -> Stage {
        let (built, skipped) = self.after(before);
        assert_eq!(skipped, Vec::<&str>::new(), "a set-up was dropped");
        Stage {
            built,
            own: self.own.clone(),
            ..*self
        }
    }

    fn ask(&self, group: Option<&Vec<i16>>, cmd: &Command) -> Did {
        let twins = self.twins(group);
        let mut cmds: Vec<Command> = group.map(|o| group_of(o)).into_iter().collect();
        cmds.push(cmd.clone());
        let (built, skipped) = self.after(cmds);
        Did {
            input: is_input(cmd),
            skipped,
            parts: !twins.contains(&digest(&built)),
        }
    }
}

fn group_of(objects: &[i16]) -> Command {
    Command::Group {
        who: 0,
        objects: objects.to_vec(),
    }
}

/// A case: its kind and selection in words, the package that sets it up,
/// the selection's names (`None` for an order that takes no group) and the
/// order.
type Case = (
    &'static str,
    Vec<Command>,
    Option<Vec<&'static str>>,
    Command,
);

fn cases(s: &Stage) -> Vec<Case> {
    use Command as C;
    let on = |names: &[&'static str]| Some(names.to_vec());
    let o = |name: &str| i32::from(s.own[name]);
    let (x, y) = (s.to.x, s.to.y);
    let foe = i32::from(s.foe);
    let uid = |name: &str| {
        let u = s.built.sim.unit_by_o(0, s.own[name]).expect("staged");
        s.built.sim.units[u].uid as i16
    };
    let move_to = C::MoveTo {
        to_x: x,
        to_y: y,
        set_angle: 0,
        angle: 0,
        orders: 1,
        queued: 2,
        form: 0,
        width: -1,
        disembark: 0,
    };
    let queue_up = C::QueueUp {
        unit: (sim::ids::ty::PEASANTS as i32),
        num: 1,
    };
    let patrol = C::Patrol {
        to_x: x,
        to_y: y,
        queued: 2,
    };
    let attack_ground = C::AttackGround {
        to_x: x,
        to_y: y,
        queued: 2,
    };
    let launch_patrol = C::LaunchPatrol {
        to_x: x,
        to_y: y,
        queued: 2,
        shift: 0,
        ctrl: 0,
        alt: 0,
    };
    let flight = C::Flight {
        ox: foe,
        whom: 1,
        shift: 0,
        ctrl: 0,
        alt: 0,
        orders: i32::from(sim::ids::order::ATTACK),
    };
    let form = |form| C::Form {
        form,
        rotate: 0,
        queued: 2,
    };
    let grp = |name: &str| group_of(&[s.own[name]]);
    let catapult = s.built.sim.unit_by_o(0, s.own["catapult"]).expect("staged");
    let carried = i32::from(!input::group_can_transport(&s.built.sim, &[catapult]));
    // (case, set up by, selection, order)
    let mut all: Vec<Case> = Vec::new();
    let mut add = |name, before: Vec<Command>, sel, cmd| all.push((name, before, sel, cmd));
    let no = Vec::new;
    let other = C::Group {
        who: 0,
        objects: vec![s.own["catapult"]],
    };
    add("group", no(), on(&["scout"]), other);
    add("move_to", no(), on(&["scout"]), move_to.clone());
    let walks = vec![grp("scout"), move_to];
    add("halt, a unit that walks", walks, on(&["scout"]), C::Halt);
    let attack = C::Attack {
        ox: foe,
        whom: 1,
        ignore: 0,
        queued: 2,
    };
    add("attack", no(), on(&["catapult"]), attack.clone());
    // Item 5647 (`docs/CLIENT_INPUT.md` §148.3).
    add("attack, a city", no(), on(&["city"]), attack);
    // Item 5569 (`docs/CLIENT_INPUT.md` §128.5): the engine attacks, the
    // rest guards it.
    let siege = C::SiegeAttack {
        ox: foe,
        whom: 1,
        queued: 2,
    };
    add("siege_attack", no(), on(&["catapult", "scout"]), siege);
    let ground = attack_ground.clone();
    add("attack_ground, a Catapult", no(), on(&["catapult"]), ground);
    let ground = attack_ground.clone();
    add("attack_ground, a Silo", no(), on(&["silo"]), ground);
    add(
        "attack_ground, a plane",
        no(),
        on(&["plane"]),
        attack_ground,
    );
    add("patrol, a Scout", no(), on(&["scout"]), patrol.clone());
    add("patrol, a plane", no(), on(&["plane"]), patrol);
    let launch = launch_patrol.clone();
    add("launch_patrol, an Airbase", no(), on(&["airbase"]), launch);
    add(
        "launch_patrol, a Carrier",
        no(),
        on(&["carrier"]),
        launch_patrol,
    );
    add("flight, an Airbase", no(), on(&["airbase"]), flight.clone());
    let strike = flight.clone();
    add("flight, a plane inside", no(), on(&["plane in"]), strike);
    add("flight, a plane on patrol", no(), on(&["plane"]), flight);
    add("recall, an Airbase", no(), on(&["airbase"]), C::Recall);
    add("recall, a plane", no(), on(&["plane"]), C::Recall);
    // Item 5564 (`docs/CLIENT_INPUT.md` §128.1).
    let eject = C::EjectAll {
        back_to_work: 0,
        who: -1,
        eject_o: -1,
        eject_who: -1,
    };
    add("eject_all, the city", no(), on(&["city"]), eject);
    let back = C::EjectAll {
        back_to_work: 1,
        who: -1,
        eject_o: -1,
        eject_who: -1,
    };
    add("eject_all, back to work", no(), on(&["city"]), back);
    add("scramble, an Airbase", no(), on(&["airbase"]), C::Scramble);
    add("form, a button", no(), on(&["catapult", "scout"]), form(2));
    add(
        "form, the cycle",
        no(),
        on(&["catapult", "scout"]),
        form(-1),
    );
    add("alarm, a City", no(), on(&["city"]), C::Alarm);
    add("alarm, a Citizen", no(), on(&["citizen"]), C::Alarm);
    let ox = o("catapult");
    let (whom, queued) = (0, 2);
    add(
        "follow",
        no(),
        on(&["scout"]),
        C::Follow { ox, whom, queued },
    );
    let ox = o("citizen");
    add(
        "guard",
        no(),
        on(&["catapult"]),
        C::Guard { ox, whom, queued },
    );
    let ox = o("city");
    let garrison = C::Garrison { ox, whom, queued };
    add("garrison", no(), on(&["citizen"]), garrison);
    let trade = C::Trade {
        ox,
        whom,
        oxx: -1,
        whose: -1,
        queued,
    };
    add("trade", no(), on(&["caravan"]), trade);
    let ox = o("farm");
    add("gather", no(), on(&["citizen"]), C::Gather { ox, queued });
    let swarm = C::SwarmAround {
        ox: o("site"),
        whom,
        queued,
        orders: 13,
    };
    add("swarm_around", no(), on(&["citizen"]), swarm);
    let build = C::Build {
        x: s.at.x,
        y: s.at.y + 3_000,
        x2: 0,
        y2: 0,
        build: sim::ids::ty::BARRACKS as i32,
        queued,
    };
    add("build", no(), on(&["citizen"]), build);
    let cmd = C::Disband { all: 0 };
    add("disband", no(), on(&["catapult"]), cmd);
    let cmd = C::Disband { all: 1 };
    add("disband, all", no(), on(&["catapult", "scout"]), cmd);
    let cmd = C::Stance { stance: -1 };
    add("stance", no(), on(&["catapult"]), cmd);
    let cmd = C::SetTransport { flag: carried };
    add("set_transport", no(), on(&["catapult"]), cmd);
    let cmd = input::spell(sim::ids::spell::ENTRENCH, -1, -1, sim::Pos::new(0, 0));
    let cast = vec![group_of(&[s.own["general"]]), cmd.clone()];
    add(
        "stop_spell, a General",
        cast,
        on(&["general"]),
        C::StopSpell,
    );
    add("spell, a General entrenches", no(), on(&["general"]), cmd);
    let explore = C::Unitmask {
        mask: 0x100,
        set: -1,
    };
    add("unitmask, AUTO EXPLORE", no(), on(&["scout"]), explore);
    let repeat = C::Unitmask {
        mask: input::AIR_REPEAT_MASK,
        set: 1,
    };
    add("unitmask, the air repeat", no(), on(&["plane"]), repeat);
    let repeat = C::Buildmask { mask: 0x80, set: 1 };
    add("buildmask", no(), on(&["airbase"]), repeat);
    add("queue_up", no(), on(&["city"]), queue_up.clone());
    let rally = C::GatherPoint {
        x,
        y,
        action: 0,
        add_to_end: 0,
    };
    add("gather_point", no(), on(&["city"]), rally);
    let cmd = C::CityGather { t: -1, queued: 0 };
    add("city_gather", no(), on(&["city"]), cmd);
    let key = C::Hotkey {
        group: 1,
        clear: 0,
        valid: 1,
        x: 0,
        y: 0,
        zoom: 0,
    };
    add("hotkey", no(), on(&["scout"]), key);
    let who = 0;
    let out = C::ComeOut {
        who,
        o: o("citizen in"),
        uid: uid("citizen in"),
    };
    add("come_out", no(), None, out);
    let cancel = C::Unqueue {
        who,
        o: o("city"),
        unit: -1,
        uid: 0,
    };
    add("unqueue", vec![grp("city"), queue_up], None, cancel);
    let name = input::rename(0, s.own["city"], "Five").expect("a name");
    add("rename_city", no(), None, name);
    let (good, flags) = (1, 0);
    add("buy", no(), None, C::Buy { who, good, flags });
    add("sell", no(), None, C::Sell { who, good, flags });
    add("cheat_ai_toggle", no(), None, C::CheatAiToggle);
    let (whom, amount) = (2, 100);
    let offer = C::Tribute {
        who,
        whom,
        good,
        amount,
    };
    let ask = C::DemandTribute {
        who,
        whom,
        good,
        amount,
    };
    let given = || vec![offer.clone()];
    let ally = C::Treaty {
        who,
        whom,
        treaty: 2,
    };
    add("treaty", no(), None, ally);
    let war = C::Declare {
        who,
        whom,
        treaty: 0,
    };
    add("declare", no(), None, war);
    let status = [0, 1, 0, 0, 0, 0, 0, 0];
    add("chat_set", no(), None, C::ChatSet { status });
    add("ping", no(), None, C::Ping { x, y });
    add("demand_tribute", no(), None, ask);
    let joint = C::ProposeAttack {
        who,
        whom,
        whose: 1,
        onoff: 1,
    };
    add("propose_attack", no(), None, joint);
    add("accept", given(), None, C::Accept { who, whom });
    add("reject", given(), None, C::Reject { who, whom });
    add(
        "clear_tributes",
        given(),
        None,
        C::ClearTributes { who, whom },
    );
    add("clear_all", given(), None, C::ClearAll { who, whom });
    add("tribute", no(), None, offer.clone());
    add("resign", no(), None, C::Resign { play: 0 });
    add("pause", no(), None, C::Pause { state: 1 });
    add("speed_up", no(), None, C::SpeedUp);
    add("speed_down", no(), None, C::SpeedDown);
    add("speed_set", no(), None, C::SpeedSet { speed: 3 });
    let chat = C::Chat {
        bits: -1,
        taunt: 0,
        taunt_num: 0,
        text: "hello".into(),
    };
    add("chat", no(), None, chat);
    // A profile that is not the fresh one: the fresh one's record is
    // `init`'s own, and changes nothing (`docs/CLIENT_INPUT.md` §26.1).
    let prefs = rondata::prefs::Prefs {
        peasants: 1,
        ..rondata::prefs::Prefs::FRESH
    };
    add("leader_options", no(), None, prefs.issue_leader_option(0));
    all
}

/// The kinds every case of which acts, of the kinds minted: 34 of 47 as
/// item 5498 found the pump, 38 of 47 with its arms, `resign` since (a
/// `--drive` line of item 5492 mints it), the four of item 5499 and the Carrier's
/// launch of item 5515. The 49th is item 5516's: the scan read the client's
/// files alone, and `leader_options` is built in `rondata::prefs`. The 53rd
/// is item 5569's `siege_attack`, the 54th and 55th item 5592's `chat_set`
/// and `ping`. `attack` left the count at item 5647, whose right press gives
/// a city's, and is back since item 5653 marks one. The 56th kind is item
/// 5735's `speed_set`, the Options window's, which moves the window's clock.
const EFFECTS: (usize, usize) = (50, 56);

/// **The cases that act on nothing, each with what it lacks**, the reason
/// as `Applied` gives it, or `""` for one the pump calls answered and the
/// simulation drops.
const DROPPED: [(&str, &str); 6] = [
    // It moves an allied computer's army that asked for help, and the stage
    // holds none: `leaders::taunt::tests` has the thirteen rows that act.
    ("ping", ""),
    // The window's own, and a line that carries no request: nothing is owed.
    ("pause", "the turn control's, not the simulation's"),
    ("speed_up", "the window's clock, not the simulation's"),
    ("speed_down", "the window's clock, not the simulation's"),
    ("speed_set", "the window's clock, not the simulation's"),
    ("chat", "a line that asks nothing"),
];

#[test]
fn every_minted_kind_is_asked_for_its_effect() {
    let Some(s) = stage() else {
        return;
    };
    assert_eq!(digest(&s.built), digest(&s.built.clone()), "a copy parts");
    let kinds = minted_kinds();
    // By kind, whether every case acts.
    let mut acts: BTreeMap<String, bool> = BTreeMap::new();
    let mut dropped = Vec::new();
    let all = cases(&s);
    let n = all.len();
    for (name, before, on, cmd) in all {
        let group: Option<Vec<i16>> = on.map(|n| n.iter().map(|n| s.own[n]).collect());
        let did = s.set_up(before).ask(group.as_ref(), &cmd);
        println!("{name:32} {did:?}");
        assert!(did.input, "{name}: no input of a recording");
        let ok = did.parts && did.skipped.is_empty();
        if !ok {
            assert!(!did.parts, "{name}: skipped, and the game parts");
            dropped.push((name, did.skipped.first().copied().unwrap_or("")));
        }
        let kind = format!("{cmd:?}");
        let kind = kind.split([' ', '{']).next().unwrap_or("").to_string();
        *acts.entry(kind).or_insert(true) &= ok;
    }
    let k = kinds.iter().filter(|k| acts.get(*k) == Some(&true)).count();
    println!(
        "{k} of {} kinds, {} of {n} cases",
        kinds.len(),
        n - dropped.len()
    );
    let asked: BTreeSet<String> = acts.into_keys().collect();
    assert_eq!(asked, kinds, "a kind minted has no case, or the reverse");
    assert_eq!(dropped, DROPPED);
    assert_eq!((k, kinds.len()), EFFECTS);
}

impl Stage {
    /// The order on `on`, and what `see` reads after its `group` alone and
    /// after the whole package.
    fn both<T>(&self, on: &[&str], cmd: Command, see: impl Fn(&sim::Sim) -> T) -> [T; 2] {
        let group = group_of(&on.iter().map(|n| self.own[n]).collect::<Vec<_>>());
        let (alone, _) = self.after(vec![group.clone()]);
        let (built, _) = self.after(vec![group, cmd]);
        [see(&alone.sim), see(&built.sim)]
    }

    /// The orders `name` holds, by [`sim::orders::Order::index`].
    fn orders(&self, sim: &sim::Sim, name: &str) -> Vec<u8> {
        let u = sim.unit_by_o(0, self.own[name]).expect("staged");
        sim.units[u].orders.iter().map(|o| o.index()).collect()
    }

    fn queued(&self, on: &'static str, unit: &str, cmd: Command) -> [Vec<u8>; 2] {
        self.both(&[on], cmd, |sim| self.orders(sim, unit))
    }

    /// Whether `name`'s front order names the point the cases order.
    fn at_the_point(&self, on: &str, unit: &str, cmd: Command) -> [bool; 2] {
        let to = format!("{:?}", self.to);
        self.both(&[on], cmd, |sim| {
            let u = sim.unit_by_o(0, self.own[unit]).expect("staged");
            format!("{:?}", sim.units[u].orders.front()).contains(&to)
        })
    }

    /// The case's own order.
    fn order_of(&self, case: &str) -> Command {
        cases(self)
            .into_iter()
            .find(|c| c.0 == case)
            .unwrap_or_else(|| panic!("no case {case}"))
            .3
    }
}

#[test]
fn a_patrol_minted_patrols() {
    let Some(s) = stage() else {
        return;
    };
    let cmd = s.order_of("patrol, a Scout");
    let got = s.at_the_point("plane", "plane", cmd.clone());
    assert_eq!(got, [false, true]);
    let got = s.queued("scout", "scout", cmd);
    assert_eq!(got, [vec![], vec![GROUP_PATROL]]);
}

#[test]
fn a_form_minted_forms_the_group() {
    let Some(s) = stage() else {
        return;
    };
    let on = ["catapult", "scout"];
    let forms =
        |sim: &sim::Sim| on.map(|n| sim.units[sim.unit_by_o(0, s.own[n]).expect("staged")].form);
    let got = ["form, a button", "form, the cycle"].map(|c| s.both(&on, s.order_of(c), forms));
    assert_eq!(got, [[[0; 2], [2; 2]], [[0; 2], [1; 2]]]);
}

#[test]
fn an_alarm_minted_rings_the_city_or_sends_the_citizen_in() {
    let Some(s) = stage() else {
        return;
    };
    let bell = s.both(&["city"], Command::Alarm, |sim| {
        let b = sim.building_by_o(0, s.own["city"]).expect("staged");
        sim.cities.cities[sim.buildings[b].city.expect("a city")].alarm
    });
    assert_eq!(bell, [false, true]);
    let got = s.queued("citizen", "citizen", Command::Alarm);
    assert_eq!(got, [vec![], vec![GARRISON]]);
}

#[test]
fn a_recall_minted_turns_the_plane_home() {
    let Some(s) = stage() else {
        return;
    };
    let got = [
        s.queued("plane", "plane", Command::Recall),
        s.queued("airbase", "plane", Command::Recall),
    ];
    assert_eq!(
        got,
        [
            [vec![AIR_PATROL], vec![STRAFE]],
            [vec![AIR_PATROL], vec![STRAFE]]
        ]
    );
}

#[test]
fn a_flight_minted_strikes() {
    let Some(s) = stage() else {
        return;
    };
    let cmd = s.order_of("flight, a plane inside");
    let got = [
        s.queued("plane in", "plane in", cmd.clone()),
        s.queued("airbase", "plane in", cmd.clone()),
    ];
    assert_eq!(got, [[vec![], vec![STRAFE]], [vec![], vec![STRAFE]]]);
    // A silo's missile takes the press of item 5678 as an attack on the
    // target's point (`Sim::strike_from_inside`).
    let got = s.queued("silo", "missile", cmd.clone());
    assert_eq!(got, [vec![], vec![AIR_ATTACK_GROUND]]);
    // A plane on patrol strikes from its patrol's home (item 5499), and
    // the strafe is homed there.
    let home = s
        .built
        .sim
        .building_by_o(0, s.own["airbase"])
        .map(sim::combat::Obj::Building);
    let got = s.both(&["plane"], cmd, |sim| {
        let u = sim.unit_by_o(0, s.own["plane"]).expect("staged");
        match sim.units[u].orders.front().map(|o| &o.body) {
            Some(sim::orders::Body::Strafe(sf)) => (STRAFE, sf.home, sf.returning),
            Some(sim::orders::Body::AirPatrol(p)) => (AIR_PATROL, p.home, p.returning),
            other => panic!("{other:?}"),
        }
    });
    assert_eq!(got, [(AIR_PATROL, home, false), (STRAFE, home, false)]);
}

/// **TRANSFER's `flight` with `MOVE_TO`** (item 5718, `docs/CLIENT_INPUT.md`
/// §32.16): a plane inside one Airbase and one on patrol from it go home to
/// another, and neither takes an order for the base it stands in.
#[test]
fn a_transfer_minted_sends_the_plane_to_the_other_airbase() {
    let Some(mut s) = stage() else {
        return;
    };
    let sim = &mut s.built.sim;
    let at = sim::Pos::new(s.at.x, s.at.y + 4_000);
    let ty = (sim::ids::ty::AIRBASE as i32 - BUILDS) as usize;
    let mut setup = sim.setup();
    let other = setup.init_build(0, ty, at, false);
    setup.activate(other, false, true);
    let base = |s: &Stage, o: i16| {
        s.built
            .sim
            .building_by_o(0, o)
            .map(sim::combat::Obj::Building)
    };
    let (home, other) = (s.own["airbase"], s.built.sim.buildings[other].index);
    let to = |o: i16| Command::Flight {
        ox: o.into(),
        whom: 0,
        shift: 0,
        ctrl: 0,
        alt: 0,
        orders: i32::from(sim::ids::order::MOVE_TO),
    };
    for name in ["plane in", "plane"] {
        let strafe = |sim: &sim::Sim| {
            let u = sim.unit_by_o(0, s.own[name]).expect("staged");
            match sim.units[u].orders.front().map(|o| &o.body) {
                Some(sim::orders::Body::Strafe(sf)) => Some((sf.home, sf.returning, sf.target)),
                _ => None,
            }
        };
        let got = s.both(&[name], to(other), strafe);
        assert_eq!(got, [None, Some((base(&s, other), true, None))], "{name}");
    }
    let got = s.queued("plane in", "plane in", to(home));
    assert_eq!(got, [vec![], vec![]], "its own base");
}

/// **DISEMBARK's package on the game** (item 5718, §32.16): the loaded hull
/// takes the `move_to` to the point, and its `disembark` byte marks the order
/// (item 5744, `docs/RECGAME.md` §115): flags 0x25 for the byte 1 and 0x5 for
/// 0, the original's own on nine hulls (`pass-1243/runner-2/hull1.py`).
#[test]
fn a_disembark_minted_moves_the_hull_and_its_last_byte_marks_the_order() {
    let Some(mut s) = stage() else {
        return;
    };
    let sim = &mut s.built.sim;
    let hull = sim.init_unit(0, (0x142 - UNITS) as usize, s.at);
    let rider = sim.unit_by_o(0, s.own["scout"]).expect("staged");
    sim.setup().board(rider, hull);
    let o = s.built.sim.units[hull].index;
    let sent = |disembark| {
        let to = Command::MoveTo {
            to_x: s.to.x,
            to_y: s.to.y,
            set_angle: 0,
            angle: 0,
            orders: 1,
            queued: 2,
            form: -1,
            width: -1,
            disembark,
        };
        let flag = Command::SetTransport { flag: 1 };
        s.after(vec![group_of(&[o]), flag, group_of(&[]), to])
    };
    let (built, skipped) = sent(1);
    assert_eq!(skipped, Vec::<&str>::new());
    let u = &built.sim.units[hull];
    let orders: Vec<u8> = u.orders.iter().map(|o| o.index()).collect();
    assert_eq!(orders, [sim::ids::order::MOVE_TO]);
    let flags = |b: &Built| -> Vec<u8> {
        let held = &b.sim.units[hull].orders;
        held.iter().map(|o| o.flags).collect()
    };
    assert_eq!(flags(&built), [0x25]);
    assert_eq!(flags(&sent(0).0), [0x5]);
}

#[test]
fn a_trade_minted_sends_the_caravan() {
    let Some(s) = stage() else {
        return;
    };
    let got = s.queued("caravan", "caravan", s.order_of("trade"));
    assert_eq!(got, [vec![], vec![TRADE_ROUTE]]);
    // A unit that is no caravan takes none.
    let got = s.queued("scout", "scout", s.order_of("trade"));
    assert_eq!(got, [vec![], vec![]]);
}

/// **A far end that is named and closed is no order** (item 5516, §110.5):
/// `CommandPackage::process_trade@00948b20` calls `action_trade` only when
/// each named end is open, so a drag onto a city razed before its turn
/// changes nothing, where `(-1, -1)` lets the route pick.
#[test]
fn a_trade_whose_named_far_end_is_closed_is_no_order() {
    let Some(mut s) = stage() else {
        return;
    };
    let near = s.built.sim.building_by_o(0, s.own["city"]).expect("staged");
    let ty = s.built.sim.buildings[near].ty.expect("a city's type");
    let at = sim::Pos::new(s.at.x, s.at.y + 9_000);
    let mut setup = s.built.sim.setup();
    let far = setup.init_build(0, ty, at, false);
    setup.activate(far, false, true);
    let sim = &s.built.sim;
    let (o, city) = (sim.buildings[far].index, sim.buildings[far].city);
    assert!(city.is_some(), "a second city");
    let Command::Trade {
        ox, whom, queued, ..
    } = s.order_of("trade")
    else {
        panic!("the trade case is a trade");
    };
    let to = Command::Trade {
        ox,
        whom,
        oxx: i32::from(o),
        whose: 0,
        queued,
    };
    let dest = |s: &Stage| {
        s.both(&["caravan"], to.clone(), |sim| {
            let u = sim.unit_by_o(0, s.own["caravan"]).expect("staged");
            sim.units[u].orders.front().map(|o| match &o.body {
                sim::orders::Body::Trade(t) => t.dest,
                other => panic!("{other:?}"),
            })
        })
    };
    assert_eq!(dest(&s), [None, Some(city)], "open: its far end");
    s.built.sim.buildings[far].alive = false;
    assert_eq!(dest(&s), [None, None], "closed: no order");
    // The end left to the route is still an order.
    let got = s.queued("caravan", "caravan", s.order_of("trade"));
    assert_eq!(got, [vec![], vec![TRADE_ROUTE]]);
}

/// **A ground attack an order is inserted over is laid again behind it, and a
/// route is lost** (items 5516, 5663): `Group::finish_insert@0070e620`'s case
/// `0x17` hands the attack back to `action_attack_ground` at `QUEUE_LAST`;
/// `copy_order@0072f900` has no case for a route, whose copy is null.
#[test]
fn a_move_inserted_leaves_the_ground_attack_behind_it_and_loses_the_route() {
    let Some(mut s) = stage() else {
        return;
    };
    s.built.sim.set_diplo(0, 1, 1);
    let Command::MoveTo { .. } = s.order_of("move_to") else {
        panic!("the move case is a move");
    };
    let behind = |unit: &'static str, case: &str| {
        let mut first = s.order_of("move_to");
        if let Command::MoveTo { queued, .. } = &mut first {
            *queued = 0;
        }
        let laid = s.order_of(case);
        let (built, _) = s.after(vec![group_of(&[s.own[unit]]), laid, first]);
        let u = built.sim.unit_by_o(0, s.own[unit]).expect("staged");
        let last = built.sim.units[u].orders.back().map(|o| o.body.clone());
        (s.orders(&built.sim, unit), last)
    };
    let (kinds, _) = behind("caravan", "trade");
    assert_eq!(kinds, [MOVE_TO]);
    let (kinds, last) = behind("catapult", "attack_ground, a Catapult");
    assert_eq!(kinds, [MOVE_TO, ATTACK_GROUND]);
    let at = match last {
        Some(sim::orders::Body::AttackGround(a)) => Some(a.at),
        _ => None,
    };
    assert_eq!(at, Some(s.to), "its own point");
}

#[test]
fn an_air_repeat_minted_turns_the_plane_s_bit() {
    let Some(s) = stage() else {
        return;
    };
    let got = ["plane", "carrier"].map(|n| {
        s.both(&[n], s.order_of("unitmask, the air repeat"), |sim| {
            sim.units[sim.unit_by_o(0, s.own[n]).expect("staged")].repeat_toggled
        })
    });
    assert_eq!(got, [[false, true]; 2]);
}

/// A Catapult ordered at the ground out of its range walks in, the order
/// behind the move, and fires from there; run1029 holds the shot itself
/// (`chapter_three_s_attack_ground_is_widened_whole`), never the walk.
#[test]
fn an_attack_ground_minted_walks_the_catapult_into_range() {
    let Some(mut s) = stage() else {
        return;
    };
    s.built.sim.set_diplo(0, 1, 1);
    let cmd = s.order_of("attack_ground, a Catapult");
    // It stands deploying when the order comes (its unpack cast).
    let got = s.queued("catapult", "catapult", cmd.clone());
    assert_eq!(
        got,
        [vec![sim::ids::order::CAST_SPELL], vec![ATTACK_GROUND]]
    );
    let (mut built, _) = s.after(vec![group_of(&[s.own["catapult"]]), cmd]);
    let sim = &mut built.sim;
    let u = sim.unit_by_o(0, s.own["catapult"]).expect("staged");
    let far = |sim: &sim::Sim| {
        let p = sim.units[u].pos;
        sim::world::vector_dist(p.x - s.to.x, p.y - s.to.y)
    };
    let start = far(sim);
    let mut walked = false;
    let mut fired = None;
    for f in 0..1_500 {
        sim.command().tick();
        let kinds: Vec<u8> = sim.units[u].orders.iter().map(|o| o.index()).collect();
        walked |= kinds == [MOVE_TO, ATTACK_GROUND];
        assert_eq!(kinds.last(), Some(&ATTACK_GROUND), "the order stands");
        if sim.units[u].combat.recharging != 0 {
            fired = Some((f, far(sim)));
            break;
        }
    }
    println!("from {start} fired {fired:?}");
    let (_, at) = fired.expect("it fires");
    assert!(walked && at < start, "it walked in");
}

#[test]
fn a_launch_patrol_minted_launches_the_plane_inside() {
    let Some(s) = stage() else {
        return;
    };
    let cmd = s.order_of("launch_patrol, an Airbase");
    let got = s.at_the_point("airbase", "plane in", cmd.clone());
    assert_eq!(got, [false, true]);
    assert_eq!(
        s.queued("airbase", "plane in", cmd),
        [vec![], vec![AIR_PATROL]]
    );
}

#[test]
fn an_attack_ground_minted_sends_the_plane_to_bomb() {
    let Some(s) = stage() else {
        return;
    };
    let cmd = s.order_of("attack_ground, a plane");
    let got = s.at_the_point("plane", "plane", cmd.clone());
    assert_eq!(got, [false, true]);
    assert_eq!(
        s.queued("plane", "plane", cmd),
        [vec![AIR_PATROL], vec![AIR_ATTACK_GROUND]]
    );
}

/// Item 5520 (`docs/CLIENT_INPUT.md` §110.7): the Silo's first missile takes
/// the point, its second nothing, and the slot pushed for the Silo holds the
/// missiles. `Group::action_attack_ground@00704520` clears the group and fills
/// it off the members' `inside_down`.
#[test]
fn an_attack_ground_minted_sends_a_silo_s_first_missile() {
    let Some(s) = stage() else {
        return;
    };
    let cmd = s.order_of("attack_ground, a Silo");
    let got = s.at_the_point("silo", "missile", cmd.clone());
    assert_eq!(got, [false, true]);
    assert_eq!(
        s.queued("silo", "missile", cmd.clone()),
        [vec![], vec![AIR_ATTACK_GROUND]]
    );
    assert_eq!(
        s.queued("silo", "missile, the second", cmd.clone()),
        [vec![], vec![]]
    );
    // The launch: `Object::do_launch` counts the Silo's recharge down and the
    // missile goes; the second stays.
    let (mut built, skipped) = s.after(vec![group_of(&[s.own["silo"]]), cmd]);
    assert_eq!(skipped, Vec::<&str>::new());
    for _ in 0..60 {
        built.sim.command().tick();
    }
    let gone = |n: &str| built.sim.unit_by_o(0, s.own[n]).is_none();
    assert!(gone("missile"), "the first is fired");
    assert!(!gone("missile, the second"), "the second waits");
}

/// The same hand-off off a leader that `can_carry(AIR)` (`00704520`): the
/// Carrier takes no order and its plane takes the point (item 5520).
#[test]
fn an_attack_ground_minted_sends_a_carrier_s_plane() {
    let Some(s) = stage() else {
        return;
    };
    let cmd = s.order_of("attack_ground, a Silo");
    let got = s.queued("carrier", "plane aboard", cmd.clone());
    assert_eq!(got, [vec![], vec![AIR_ATTACK_GROUND]]);
    assert_eq!(s.queued("carrier", "carrier", cmd), [vec![], vec![]]);
}
