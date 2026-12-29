//! Item 5718 (`docs/CLIENT_INPUT.md` §32.16): TRANSFER's and DISEMBARK's
//! picks, each cell what `Options::exec@0072c4b0` and `Console::left_click`
//! did on run1164's and run1655's packets, seat 1
//! (`~/Library/Caches/attrition/pass-1242/runner-7/options.tsv`), posed on
//! the stage: the arm by its cell, the pick by a click.
use super::allied::beside;
use super::map_pick::drawn;
use super::*;

const AIRBASE: i32 = 0x1bf;
const REDOUBT: i32 = 0x1be;
const SILO: i32 = input::MISSILE_SILO;
const CITY: i32 = 0x19e;
const APART: i32 = 1536;

/// What the pick is let go on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum On {
    /// One's own building of a type, `(finished, planes inside)`.
    Own(i32, bool, usize),
    /// Slot 1's building of a type, `(slot 0's word, its)`.
    Theirs(i32, i32),
    /// One's own unit.
    Unit,
    Ground,
}
use On::*;

/// A key held: none, shift, ctrl, alt.
const KEYS: [char; 4] = [' ', 's', 'c', 'a'];

/// The stage, slot 0's building the picks fall on, its planes, slot 1's
/// building, and a pixel of bare ground.
struct Picks {
    s: Stage,
    mine: usize,
    planes: Vec<usize>,
    theirs: usize,
    bare: (i32, i32),
    /// The install's lines 2989 and 2990, by the option.
    lines: BTreeMap<i32, String>,
}

fn picks() -> Option<Picks> {
    let (mut s, _, id) = beside()?;
    let bare = bare_ground(&mut s.d);
    s.plant(AIRBASE);
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let theirs = sim.building_by_o(id.who, id.o).expect("the building");
    let mut at = sim.buildings[theirs].pos;
    at.x -= APART;
    let mine = sim.add_building(0, at, 0);
    let planes = (0..10).map(|_| {
        let u = sim.init_unit(0, (PLANE - UNIT0) as usize, at);
        sim.units[u].on_map = false;
        u
    });
    let planes = planes.collect();
    let all = rondata::help::translated_strings(&driven::install()?).expect("the texts");
    let line = |(option, slot): (i32, usize)| (option, all[slot].clone());
    let lines = [
        (input::OPTION_TRANSFER, 2989),
        (input::OPTION_DISEMBARK, 2990),
    ];
    Some(Picks {
        s,
        mine,
        planes,
        theirs,
        bare,
        lines: lines.map(line).into(),
    })
}

impl Picks {
    /// The target posed, and the pixel it is drawn at.
    fn aim(&mut self, on: On) -> (i32, i32) {
        let (mine, theirs) = (self.mine, self.theirs);
        let citizen = self.s.placed[&CITIZEN];
        let a = &mut self.s.d.app;
        a.camera = self.s.camera;
        let sim = a.world.runner.sim_mut_for_a_test();
        for &u in &self.planes {
            sim.units[u].inside = None;
        }
        sim.buildings[mine].garrison.clear();
        let pos = match on {
            Own(ty, done, inside) => {
                let b = &mut sim.buildings[mine];
                b.ty = Some((ty - BUILD0) as usize);
                b.active = done;
                b.garrison = self.planes[..inside].to_vec();
                for &u in &self.planes[..inside] {
                    sim.units[u].inside = Some(mine);
                }
                sim.buildings[mine].pos
            }
            Theirs(ty, word) => {
                sim.leaders.at_war[0][1] = word == 0;
                sim.leaders.at_war[1][0] = word == 0;
                sim.leaders.allied[0][1] = word == 2;
                sim.leaders.allied[1][0] = word == 2;
                sim.buildings[theirs].ty = Some((ty - BUILD0) as usize);
                sim.buildings[theirs].pos
            }
            Unit => sim.units[sim.unit_by_o(0, citizen.o).expect("a Citizen")].pos,
            Ground => return self.bare,
        };
        drawn(a, pos)
    }

    /// `option`'s cell pressed, then `on` under `key`: what the pick minted,
    /// the pointer and the line while it stood, and whether it still does.
    fn pick(&mut self, option: i32, on: On, key: char) -> Did {
        let cells = self.s.cells();
        let cell = cells.iter().find(|c| c.slot.option == option);
        let armed = self.s.click_at(cell.expect("the cell").rect);
        assert_eq!(armed, None, "the cell orders nothing");
        let (x, y) = self.aim(on);
        let a = &mut self.s.d.app;
        a.input.sent = Default::default();
        a.input.mods.shift = key == 's';
        a.input.mods.ctrl = key == 'c';
        a.input.mods.alt = key == 'a';
        let n = a.minted.len();
        a.refusals.clear();
        let arms = a.input.picking == Some(option);
        let line = a.input.feedback.asked(a.input.picking).map(String::from);
        assert_eq!(line, arms.then(|| self.lines[&option].clone()), "the line");
        self.s.d.move_to(x, y);
        let pointer = self.s.d.app.pointer_number();
        self.s.d.click(MouseButton::Left, x, y);
        let a = &mut self.s.d.app;
        a.input.mods = Default::default();
        let minted: Vec<Vec<Command>> = a.minted[n..].iter().map(|o| o.2.clone()).collect();
        for cmds in &minted {
            let bytes = rondata::commands::encode(cmds);
            let back = rondata::commands::decode(&bytes);
            assert_eq!(&back.expect("a package"), cmds, "the package's bytes");
        }
        let stands = a.input.picking.take() == Some(option);
        Did {
            arms,
            pointer: arms.then_some(pointer),
            minted,
            stands,
            heard: std::mem::take(&mut a.refusals),
        }
    }
}

#[derive(Debug, PartialEq)]
struct Did {
    arms: bool,
    pointer: Option<i32>,
    minted: Vec<Vec<Command>>,
    stands: bool,
    heard: Vec<&'static str>,
}

/// The run's fifteen presses of TRANSFER.
fn transfers() -> Vec<(On, char)> {
    let mut v = Vec::from_iter(KEYS.map(|k| (Own(AIRBASE, true, 0), k)));
    v.extend(
        [
            Own(AIRBASE, true, 1),
            Own(AIRBASE, true, 10),
            Own(AIRBASE, false, 0),
            Own(REDOUBT, true, 0),
            Own(0x1ba, true, 0),
            Own(CITY, true, 0),
            Unit,
            Ground,
        ]
        .map(|on| (on, ' ')),
    );
    v.push((Ground, 's'));
    v.push((Theirs(AIRBASE, 0), ' '));
    v.push((Theirs(AIRBASE, 2), ' '));
    v
}

/// **TRANSFER's pick takes one's own Airbase or Missile Silo**: `flight(o,
/// who, 0, 0, 0, MOVE_TO)`, full or unfinished too, and it is spent, shift or
/// not; else it stands. The Silo's cells are run1164's own three, by a plane
/// (`pass-1243/reader-f/silo2.txt`, item 5732).
#[test]
fn a_transfer_pick_takes_an_airbase_or_a_silo() {
    let Some(mut p) = picks() else {
        return;
    };
    let (mut wrong, mut count, mut flown) = (Vec::new(), 0, 0);
    let soldier = p.s.placed[&SOLDIER];
    for (name, inside, with) in [
        ("a plane aboard", true, false),
        ("a plane flying", false, false),
        ("a plane and infantry", false, true),
    ] {
        let silo = [' ', 's'].map(|key| (Own(SILO, true, 0), key));
        let silo = silo.into_iter().filter(|_| !with);
        for (on, key) in transfers().into_iter().chain(silo) {
            let id = p.s.pose(PLANE, inside, None);
            let mut members = vec![id];
            members.extend(with.then_some(soldier));
            p.s.d.app.input.selection.clone_from(&members);
            let got = p.pick(input::OPTION_TRANSFER, on, key);
            let takes = matches!(on, Own(AIRBASE | SILO, ..));
            let o = p.s.d.app.world.runner.sim().buildings[p.mine].index;
            let order = vec![
                Command::Group {
                    who: 0,
                    objects: members.iter().map(|m| m.o).collect(),
                },
                Command::Flight {
                    ox: o.into(),
                    whom: 0,
                    shift: 0,
                    ctrl: 0,
                    alt: 0,
                    orders: 1,
                },
            ];
            let want = Did {
                arms: true,
                pointer: Some(11),
                minted: if takes { vec![order] } else { vec![] },
                stands: !takes,
                heard: takes.then_some("GARRISON_ORDER_ACK").into_iter().collect(),
            };
            if got == want {
                count += 1;
                flown += usize::from(takes);
            } else {
                wrong.push(format!("{name}, {on:x?} {key:?}: {got:?}, not {want:?}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&p.s.saves);
    println!("TRANSFER_PICKS {count} {flown}");
    assert_eq!((count, flown), TRANSFER_PICKS, "{}", wrong.join("\n"));
}

/// Of the run's cells of the selections that hold TRANSFER, 49, those as
/// the original's, and those of them that fly. As found `(0, 0)`, and before
/// item 5732 `(45, 21)`, the Silo's four apart.
const TRANSFER_PICKS: (usize, usize) = (49, 25);

const TRANSPORT: i32 = 0x142;
const FLEET: i32 = 0x13f;
const WARSHIP: i32 = 0x14a;

/// The run's seven presses of DISEMBARK.
fn landings() -> Vec<(On, char)> {
    let mut v = Vec::from_iter(KEYS.map(|k| (Ground, k)));
    v.extend([Own(CITY, true, 0), Unit, Theirs(AIRBASE, 0)].map(|on| (on, ' ')));
    v
}

/// **DISEMBARK's pick lands where it falls**, a building or a unit too:
/// `group`, `set_transport(1)`, the group again, empty, and `move_to(..,
/// MOVE_TO)` with form and width −1 and `disembark` 1, queued by the keys;
/// the pick is spent, shift or not.
#[test]
fn a_disembark_pick_lands_where_it_falls() {
    let Some(mut p) = picks() else {
        return;
    };
    let (mut wrong, mut count) = (Vec::new(), 0);
    for (name, ships) in [
        ("a transport", &[(TRANSPORT, Some(SOLDIER))][..]),
        ("a Merchant Fleet", &[(FLEET, Some(CITIZEN))]),
        (
            "a transport and a warship",
            &[(TRANSPORT, Some(SOLDIER)), (WARSHIP, None)],
        ),
        (
            "two transports",
            &[(TRANSPORT, Some(SOLDIER)), (TRANSPORT, Some(CITIZEN))],
        ),
    ] {
        for (on, key) in landings() {
            let ships = ships
                .iter()
                .map(|&(ty, aboard)| p.s.pose(ty, false, aboard));
            let members: Vec<ObjId> = ships.collect();
            p.s.d.app.input.selection.clone_from(&members);
            let got = p.pick(input::OPTION_DISEMBARK, on, key);
            let at = p.aim(on);
            // The point is the pixel's own: drawn, it is the pixel.
            let to = got.minted.first().and_then(|cmds| match cmds.last() {
                Some(&Command::MoveTo { to_x, to_y, .. }) => Some(sim::Pos::new(to_x, to_y)),
                _ => None,
            });
            let near = to.is_some_and(|to| {
                let (x, y) = drawn(&p.s.d.app, to);
                (x - at.0).abs() <= 1 && (y - at.1).abs() <= 1
            });
            let to = to.filter(|_| near).unwrap_or(sim::Pos::new(-1, -1));
            let group = |objects| Command::Group { who: 0, objects };
            let order = vec![
                group(members.iter().map(|m| m.o).collect()),
                Command::SetTransport { flag: 1 },
                group(vec![]),
                Command::MoveTo {
                    to_x: to.x,
                    to_y: to.y,
                    set_angle: 0,
                    angle: 0,
                    orders: 1,
                    queued: match key {
                        's' => 1,
                        'a' => 0,
                        _ => 2,
                    },
                    form: -1,
                    width: -1,
                    disembark: 1,
                },
            ];
            let want = Did {
                arms: true,
                pointer: Some(29),
                minted: vec![order],
                stands: false,
                heard: vec!["DISEMBARK_ACK"],
            };
            if got == want {
                count += 1;
            } else {
                wrong.push(format!("{name}, {on:x?} {key:?}: {got:?}, not {want:?}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&p.s.saves);
    println!("DISEMBARK_PICKS {count}");
    assert_eq!(count, DISEMBARK_PICKS, "{}", wrong.join("\n"));
}

/// Of the run's cells of the selections that hold DISEMBARK, 28, those as
/// the original's. As found 0. A warship alone arms it in the original and
/// has no such cell: the run's seven of it are not pressed.
const DISEMBARK_PICKS: usize = 28;
