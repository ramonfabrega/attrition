//! Item 5701 (`docs/CLIENT_INPUT.md` §32.10.6): the Repair pick and the right
//! press on a building of one's own or an ally's, by its state and by whose
//! land it stands on, each cell what the original did on run2393's packet,
//! seat 4 beside its ally 6
//! (`~/Library/Caches/attrition/pass-1241/runner-13/b1.tsv`, `b2.tsv`), the
//! packet's types placed on the stage.
use super::allied::beside;
use super::map_pick::{drawn, select};
use super::*;
use crate::frame::feedback::{INVALID_ORDER, Said};
use crate::input::OPTION_REPAIR;
use crate::marks::Colour;
use sim::world::Owner;
use winit::keyboard::ModifiersState as M;

const BUILD_AT: i32 = sim::ids::order::BUILD_AT as i32;
const REPAIR: i32 = sim::ids::order::REPAIR as i32;

const ARCHERS: i32 = 0xab;
const SCHOLAR: i32 = 0x34;
const CITY: i32 = 0x19e;
const TOWN: i32 = 0x19f;
const FARM: i32 = 0x1a1;
const TOWER: i32 = 0x1b7;
const CAMP: i32 = 0x1a2;
const MINE: i32 = 0x1a3;
const UNIVERSITY: i32 = 0x1a4;
const WELL: i32 = 0x1a5;
const PLATFORM: i32 = 0x1a6;

/// Two cells, past the pick's radius.
const APART: i32 = 1536;

/// The relation words of the run: war, peace, allied.
const WAR: [i32; 2] = [0, 0];
const PEACE: [i32; 2] = [1, 1];
const ALLIED: [i32; 2] = [2, 2];

/// Whose the building is: the seat's (the run's 4), or slot 1's (its 6).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Of {
    Mine,
    Theirs,
}
use Of::*;

/// What a click does.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Did {
    /// `swarm_around` with this kind.
    Swarm(i32),
    Gathers,
    /// No order, the sound and the line.
    Refused,
    /// The same, the line by its slot of `translated_strings.xml`.
    Line(usize),
    /// `move_to` and `attack` (item 5732).
    Walks,
    Attacks,
    Nothing,
}
use Did::*;

/// A target as the run found or poked it.
#[derive(Clone, Copy, Debug)]
struct Over {
    of: Of,
    ty: i32,
    done: bool,
    damaged: bool,
    seen: bool,
    /// Slot 0's word for slot 1 and slot 1's for slot 0.
    diplo: [i32; 2],
    /// Whose land it stands on, slot 2 the run's enemy.
    land: Option<u8>,
    /// Both words between slot 2 and slot 0, and between it and slot 1.
    third: [i32; 2],
    /// How many gather there, of how many (item 5715).
    held: (usize, i32),
}

const ALLY: Over = Over {
    of: Theirs,
    ty: TOWER,
    done: true,
    damaged: true,
    seen: true,
    diplo: ALLIED,
    land: Some(1),
    third: [0, 0],
    held: (0, 0),
};

const OWN: Over = Over {
    of: Mine,
    land: Some(0),
    ..ALLY
};

struct Set {
    s: Stage,
    foe: ObjId,
    theirs: usize,
    mine: usize,
    archers: ObjId,
    /// Citizens to gather in one's own building.
    hands: Vec<usize>,
    scholar: ObjId,
    /// Another Scholar, and another Citizen.
    beside: [ObjId; 2],
    /// The install's `translated_strings.xml`.
    texts: Vec<String>,
}

fn set() -> Option<Set> {
    let (mut s, foe, id) = beside()?;
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let theirs = sim.building_by_o(id.who, id.o).expect("the building");
    let mut at = sim.buildings[theirs].pos;
    at.x -= APART;
    let mine = sim.add_building(0, at, 0);
    // The lobby's two leaders, and a third whose land it may be: no tick runs
    // under it.
    for words in [&mut sim.leaders.at_war, &mut sim.leaders.allied] {
        words.resize(3, vec![]);
        words.iter_mut().for_each(|w| w.resize(3, false));
    }
    let u = sim.init_unit(0, (ARCHERS - UNIT0) as usize, sim.units[0].pos);
    let o = sim.units[u].index;
    let u = sim.init_unit(0, (SCHOLAR - UNIT0) as usize, sim.units[0].pos);
    let scholar = sim.units[u].index;
    let beside = [SCHOLAR, CITIZEN].map(|ty| {
        let u = sim.init_unit(0, (ty - UNIT0) as usize, sim.units[0].pos);
        let o = sim.units[u].index;
        ObjId { who: 0, o }
    });
    let hands = (0..5)
        .map(|_| sim.init_unit(0, (CITIZEN - UNIT0) as usize, sim.units[0].pos))
        .collect();
    Some(Set {
        s,
        foe,
        theirs,
        mine,
        archers: ObjId { who: 0, o },
        hands,
        scholar: ObjId { who: 0, o: scholar },
        beside,
        texts: rondata::help::translated_strings(&crate::driven::install_path())?,
    })
}

impl Set {
    fn at(&self, of: Of) -> usize {
        match of {
            Mine => self.mine,
            Theirs => self.theirs,
        }
    }

    /// The target poked to `over`, a Citizen selected, with Archers or not.
    fn pose(&mut self, over: Over, archers: bool) {
        select(&mut self.s, 1, self.foe);
        // Under the fog: the reveal would admit what the seat does not see.
        self.s.d.app.world.fog = Some(0);
        self.s.d.app.read_reveal();
        let b = self.at(over.of);
        let sim = self.s.d.app.world.runner.sim_mut_for_a_test();
        let [ours, theirs] = over.diplo;
        let [with_me, with_them] = over.third;
        for (x, y, level) in [
            (0, 1, ours),
            (1, 0, theirs),
            (0, 2, with_me),
            (2, 0, with_me),
            (1, 2, with_them),
            (2, 1, with_them),
        ] {
            sim.leaders.at_war[x][y] = level == 0;
            sim.leaders.allied[x][y] = level == 2;
        }
        let of = &mut sim.buildings[b];
        of.ty = Some((over.ty - BUILD0) as usize);
        of.active = over.done;
        // A site's hits are what is built of it, so an undamaged one stands
        // below its type's.
        (of.hits, of.construct_hits) = (4000, 1000);
        of.damage = if over.damaged { 500 } else { 0 };
        of.health = of.hits_now() - of.damage;
        of.gather_max = Some(over.held.1);
        of.garrison.clear();
        of.gather_head = None;
        of.visible = of.visible & !1 | u8::from(over.seen);
        let cell = of.pos.cell();
        let land = over.land.map_or(Owner::None, Owner::Player);
        sim.world.set_owner(cell, land, Owner::None);
        assert_eq!(sim.world.owner(cell), land, "the land, on the map");
        // Each at work there by its own order: a Platform's inside, the
        // others down the chain.
        let hands = &self.hands[..over.held.0];
        for &u in hands {
            sim.add_gather_order(u, b, sim::orders::QueuePos::New, false);
        }
        for (i, &u) in hands.iter().enumerate() {
            sim.units[u].gather_down = hands.get(i + 1).copied();
            sim.units[u].on_map = true;
        }
        if over.ty == PLATFORM {
            for &u in hands {
                (sim.units[u].gather_down, sim.units[u].on_map) = (None, false);
            }
            sim.buildings[b].garrison = hands.to_vec();
        } else {
            sim.buildings[b].gather_head = hands.first().copied();
        }
        assert_eq!(
            sim.num_gatherers(b, false, false),
            hands.len() as i32,
            "those at work there: {over:?}"
        );
        if archers {
            self.s.d.app.input.selection.push(self.archers);
        }
        self.s.d.app.refusals.clear();
        self.s.d.app.input.feedback.clear();
    }

    /// The click's orders, what was heard and what was said.
    #[allow(clippy::type_complexity)]
    fn click(
        &mut self,
        of: Option<Of>,
        button: MouseButton,
        mods: M,
    ) -> (Vec<Vec<Command>>, Vec<&'static str>, String) {
        let at = |b: usize| self.s.d.app.world.runner.sim().buildings[b].pos;
        let (x, y) = match of {
            Some(of) => drawn(&self.s.d.app, at(self.at(of))),
            // The ground, clear of both buildings.
            None => {
                let mut p = at(self.theirs);
                p.y += APART;
                drawn(&self.s.d.app, p)
            }
        };
        self.s.d.app.deliver(Delivered::Modifiers(mods));
        let n = self.s.d.app.minted.len();
        self.s.d.click(button, x, y);
        self.s.d.app.deliver(Delivered::Modifiers(M::empty()));
        let a = &mut self.s.d.app;
        let minted = a.minted[n..].iter().map(|o| o.2.clone()).collect();
        let heard = std::mem::take(&mut a.refusals);
        (minted, heard, std::mem::take(&mut a.input.feedback.text))
    }

    /// The whole of what `did` leaves, `said` the refusal's line.
    fn want(
        &self,
        of: Option<Of>,
        did: Did,
        said: &Said,
        queued: i32,
    ) -> (Vec<Vec<Command>>, Vec<&'static str>, String) {
        let a = &self.s.d.app;
        let on = |of| &a.world.runner.sim().buildings[self.at(of)];
        let sent = |cmd| {
            let objects = a.input.selection.iter().map(|id| id.o).collect();
            let group = Command::Group { who: 0, objects };
            (vec![vec![group, cmd]], vec![], String::new())
        };
        match (did, of) {
            (Swarm(orders), Some(of)) => sent(Command::SwarmAround {
                ox: on(of).index.into(),
                whom: on(of).owner.into(),
                queued,
                orders,
            }),
            (Gathers, Some(of)) => sent(Command::Gather {
                ox: on(of).index.into(),
                queued,
            }),
            (Line(slot), Some(of)) => {
                let name = &a.world.names.builds[on(of).ty.expect("a type")];
                let line = self.texts[slot].replace("$BUILDINGNAME0", name);
                (vec![], vec![INVALID_ORDER], line)
            }
            (Refused, _) => {
                let line = a.input.feedback.words.text(said).expect("a line");
                (vec![], vec![INVALID_ORDER], line)
            }
            _ => (vec![], vec![], String::new()),
        }
    }
}

/// `b1.tsv`'s 25 targets, `None` the ground, and `pick.tsv`'s two with room
/// (item 5715).
const PICKS: [(&str, Option<Over>, Did); 27] = {
    const fn site(o: Over) -> Over {
        Over { done: false, ..o }
    }
    const fn whole(o: Over) -> Over {
        Over {
            damaged: false,
            ..o
        }
    }
    const fn on(o: Over, land: Option<u8>) -> Over {
        Over { land, ..o }
    }
    const fn are(diplo: [i32; 2]) -> Over {
        Over { diplo, ..ALLY }
    }
    const REPAIRS: Did = Swarm(REPAIR);
    [
        (
            "ally town, damaged",
            Some(Over { ty: TOWN, ..ALLY }),
            REPAIRS,
        ),
        ("ally Tower, whole", Some(whole(ALLY)), Nothing),
        ("ally Tower, damaged", Some(ALLY), REPAIRS),
        (
            "ally city site, damage 0",
            Some(site(whole(Over { ty: CITY, ..ALLY }))),
            Nothing,
        ),
        (
            "ally city site, damaged",
            Some(site(Over { ty: CITY, ..ALLY })),
            REPAIRS,
        ),
        ("ally Tower site, damaged", Some(site(ALLY)), REPAIRS),
        (
            "ally Tower site, damage 0",
            Some(site(whole(ALLY))),
            Nothing,
        ),
        ("peace Tower, damaged", Some(are(PEACE)), Nothing),
        ("peace Tower site, damaged", Some(site(are(PEACE))), Nothing),
        ("half ally's Tower, damaged", Some(are([2, 1])), Nothing),
        ("war (poked) Tower, damaged", Some(are(WAR)), Nothing),
        // The run's 2/2011, an enemy's of its own.
        ("enemy Tower, damaged", Some(are(WAR)), Nothing),
        ("enemy Tower site, damaged", Some(site(are(WAR))), Nothing),
        (
            "ally Tower, damaged, unseen",
            Some(Over {
                seen: false,
                ..ALLY
            }),
            Nothing,
        ),
        (
            "ally Tower, on nobody's land",
            Some(on(ALLY, None)),
            REPAIRS,
        ),
        ("ally Tower, on mine", Some(on(ALLY, Some(0))), REPAIRS),
        (
            "ally Tower, on an enemy's",
            Some(on(ALLY, Some(2))),
            Refused,
        ),
        ("own Tower, whole", Some(whole(OWN)), Nothing),
        ("own Tower, damaged", Some(OWN), REPAIRS),
        ("own Tower, on an enemy's", Some(on(OWN, Some(2))), Refused),
        ("own Tower, on the ally's", Some(on(OWN, Some(1))), REPAIRS),
        ("own Tower site", Some(site(OWN)), Swarm(BUILD_AT)),
        (
            "own Tower site, on an enemy's",
            Some(site(on(OWN, Some(2)))),
            Swarm(BUILD_AT),
        ),
        (
            "own gatherer, whole",
            Some(whole(Over { ty: FARM, ..OWN })),
            Nothing,
        ),
        (
            "own University, whole, with room",
            Some(whole(Over {
                ty: UNIVERSITY,
                held: (0, 3),
                ..OWN
            })),
            Nothing,
        ),
        (
            "own Camp, whole, with room",
            Some(whole(Over {
                ty: CAMP,
                held: (0, 3),
                ..OWN
            })),
            Gathers,
        ),
        ("the ground", None, Nothing),
    ]
};

/// The cells of [`PICKS`] that do as the original's, with a Citizen in the
/// selection. As found: 68.
const REPAIR_PICKS: usize = 108;

/// **The Repair pick takes an ally's damaged building**, finished or not, as
/// it takes one's own, and is spent on anything (item 5701, §32.10.6).
#[test]
fn a_repair_pick_takes_an_ally_s_building() {
    let Some(mut set) = set() else {
        return;
    };
    let (mut wrong, mut count) = (Vec::new(), 0);
    for (name, over, did) in PICKS {
        for (keys, mods, archers) in [
            ("plain", M::empty(), false),
            ("shift", M::SHIFT, false),
            ("ctrl", M::CONTROL, false),
            ("with Archers", M::empty(), true),
        ] {
            set.pose(over.unwrap_or(ALLY), archers);
            set.s.d.app.input(input::Event::Pick(OPTION_REPAIR));
            assert_eq!(set.s.d.app.input.picking, Some(OPTION_REPAIR), "armed");
            let of = over.map(|o| o.of);
            let want = set.want(of, did, &Said::RepairPicked, 2);
            let got = set.click(of, MouseButton::Left, mods);
            let stands = set.s.d.app.input.picking.take().is_some();
            if got == want && stands == !mods.is_empty() {
                count += 1;
            } else {
                wrong.push(format!("{name}, {keys}: {got:?}, {stands}, not {want:?}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&set.s.saves);
    println!("REPAIR PICKS {count} of 108");
    assert_eq!(count, REPAIR_PICKS, "{}", wrong.join("\n"));
}

/// `b2.tsv`'s lands: whose, slot 2's words with the seat and with slot 1,
/// and whether the pick and the press repair on it, on one's own Tower and
/// on the ally's.
type Land = (&'static str, Option<u8>, [i32; 2], [[bool; 2]; 2]);

const LANDS: [Land; 7] = {
    const YES: [[bool; 2]; 2] = [[true; 2]; 2];
    const NO: [[bool; 2]; 2] = [[false; 2]; 2];
    [
        ("nobody's", None, [0, 0], YES),
        ("mine", Some(0), [0, 0], YES),
        ("the ally's", Some(1), [0, 0], YES),
        ("an enemy's", Some(2), [0, 0], NO),
        ("a peace partner's", Some(2), [1, 1], NO),
        (
            "my ally's, no ally of the ally",
            Some(2),
            [2, 1],
            [[true, true], [false, true]],
        ),
        (
            "the ally's ally, no ally of mine",
            Some(2),
            [1, 2],
            [[false, false], [true, false]],
        ),
    ]
};

/// **No repair is ordered on a foreigner's land**, one's own building's
/// neither, and the person is told: the pick asks the alliance of the
/// building's owner, the right press the seat's (item 5701, §32.10.6).
#[test]
fn no_repair_is_ordered_on_a_foreigner_s_land() {
    let Some(mut set) = set() else {
        return;
    };
    let (mut wrong, mut count) = (Vec::new(), [0; 2]);
    for (name, land, third, repairs) in LANDS {
        for (tower, [pick, press]) in [OWN, ALLY].into_iter().zip(repairs) {
            for (way, ordered) in [(0, pick), (1, press)] {
                set.pose(
                    Over {
                        land,
                        third,
                        ..tower
                    },
                    false,
                );
                let (button, said) = match way {
                    0 => {
                        set.s.d.app.input(input::Event::Pick(OPTION_REPAIR));
                        (MouseButton::Left, Said::RepairPicked)
                    }
                    _ => (MouseButton::Right, Said::RepairPressed),
                };
                let did = if ordered { Swarm(REPAIR) } else { Refused };
                let want = set.want(Some(tower.of), did, &said, 2);
                let got = set.click(Some(tower.of), button, M::empty());
                if got == want {
                    count[way] += 1;
                } else {
                    let way = ["pick", "press"][way];
                    wrong.push(format!(
                        "{:?} on {name}, {way}: {got:?}, not {want:?}",
                        tower.of
                    ));
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&set.s.saves);
    println!("REPAIRS BY LAND, pick and press: {count:?} of 14 each");
    assert_eq!(count, [14, 14], "{}", wrong.join("\n"));
}

/// The run's words on a building with no room, for a Citizen at a
/// University, and on a foreigner's land.
const FULL: Did = Line(692);
const STUDY: Did = Line(693);
const LAND: Did = Line(694);

/// Who is selected beside the Citizen, or shift held.
#[derive(Clone, Copy, Debug, PartialEq)]
enum With {
    None,
    Archers,
    Scholar,
    /// Two Scholars.
    Scholars,
    /// A second Citizen and a Scholar, he last or first.
    Citizens,
    ScholarFirst,
    Shift,
}

/// A cell of the run: its name, the target, what is with the Citizen, the
/// number `Cursors::set` is given last, and the press.
type Cell = (&'static str, Over, With, i32, Did);

/// **The 92 cells of a selection with a Citizen** over a building of the
/// seat's own or an ally's, of the original's own handler on run2393's packet
/// (`~/Library/Caches/attrition/pass-1242/runner-7/cursor.tsv`, 72, and
/// `cursor2.tsv`, 20), and the Platform's eight of `item-5715/args.txt` and
/// `nobody.txt` there, and the Scholar's 14 beside one Citizen; those again
/// with two Scholars and, twice, with two Citizens
/// (`pass-1243/reader-f/two_citizens.txt`, 42, item 5732). The run poked its Universities' slots, not who is
/// inside: nothing there counts them.
fn cells() -> Vec<Cell> {
    const fn whole(o: Over) -> Over {
        Over {
            damaged: false,
            ..o
        }
    }
    const fn site(o: Over) -> Over {
        Over { done: false, ..o }
    }
    const fn of(ty: i32, held: (usize, i32), damaged: bool) -> Over {
        Over {
            ty,
            held,
            damaged,
            ..OWN
        }
    }
    let (repairs, builds, no) = (Swarm(REPAIR), Swarm(BUILD_AT), Nothing);
    let mut t = Vec::new();
    let camp = |o: Over| Over { ty: CAMP, ..o };
    let far = Over {
        land: Some(2),
        ..ALLY
    };
    let mut both = |name, over, pointer, press| {
        t.push((name, over, With::None, pointer, press));
        t.push((name, over, With::Archers, pointer, press));
    };
    both("own Tower, whole", whole(OWN), 0, no);
    both("own Tower, damaged", OWN, 9, repairs);
    both("own Tower site", site(whole(OWN)), 16, builds);
    both("own Tower site, damaged", site(OWN), 16, builds);
    both("own city, whole", whole(Over { ty: CITY, ..OWN }), 0, no);
    both("own city, damaged", Over { ty: CITY, ..OWN }, 9, repairs);
    both("own 0x1b5, damaged", Over { ty: 0x1b5, ..OWN }, 9, repairs);
    both("ally Tower, whole", whole(ALLY), 0, no);
    both("ally Tower, damaged", ALLY, 9, repairs);
    both("ally Tower site", site(whole(ALLY)), 0, no);
    both("ally Tower site, damaged", site(ALLY), 0, no);
    both("ally town, damaged", Over { ty: TOWN, ..ALLY }, 9, repairs);
    both("ally Camp, whole", whole(camp(ALLY)), 0, no);
    both("ally Camp, damaged", camp(ALLY), 9, repairs);
    both("ally Tower, on an enemy's land", far, 9, LAND);
    let gathers = Gathers;
    // The room of each, then its slots all taken: the pointer whole with
    // room, damaged with room, and full.
    for (name, ty, room, full, [w, d, f], [pw, pd, pf]) in [
        (
            "own Farm",
            FARM,
            (1, 4),
            (1, 1),
            [44, 9, 44],
            [gathers, gathers, FULL],
        ),
        (
            "own Camp",
            CAMP,
            (3, 6),
            (3, 3),
            [19, 19, 45],
            [gathers, gathers, FULL],
        ),
        (
            "own Mine",
            MINE,
            (5, 8),
            (5, 5),
            [21, 21, 46],
            [gathers, gathers, FULL],
        ),
        (
            "own University",
            UNIVERSITY,
            (0, 3),
            (0, 0),
            [48, 9, 48],
            [STUDY, repairs, STUDY],
        ),
    ] {
        both(name, of(ty, room, false), w, pw);
        both(name, of(ty, room, true), d, pd);
        both(name, of(ty, full, false), f, pf);
        both(name, of(ty, full, true), 9, repairs);
        both(name, site(of(ty, full, false)), 16, builds);
    }
    t.push(("own Tower, whole", whole(OWN), With::Shift, 0, no));
    t.push(("own Tower, damaged", OWN, With::Shift, 9, repairs));
    // `cursor2.tsv`: nobody inside, then its own gatherers; whole, damaged.
    // Then the Platform, which the packet has none of and the run poked.
    for (name, ty, held, w, d, pw, pd) in [
        ("own Farm", FARM, (0, 1), 18, 18, gathers, gathers),
        ("own Farm", FARM, (1, 1), 44, 9, FULL, repairs),
        ("own Camp", CAMP, (0, 3), 19, 19, gathers, gathers),
        ("own Camp", CAMP, (3, 3), 45, 9, FULL, repairs),
        ("own Mine", MINE, (0, 6), 21, 21, gathers, gathers),
        ("own Mine", MINE, (5, 6), 21, 21, gathers, gathers),
        ("own Well", WELL, (0, 6), 22, 22, gathers, gathers),
        ("own Well", WELL, (5, 6), 47, 9, gathers, gathers),
        ("own University", UNIVERSITY, (0, 7), 48, 9, STUDY, repairs),
        ("own University", UNIVERSITY, (0, 0), 48, 9, STUDY, repairs),
        ("own Platform", PLATFORM, (0, 1), 22, 22, gathers, gathers),
        ("own Platform", PLATFORM, (0, 0), 22, 22, FULL, repairs),
        ("own Platform", PLATFORM, (5, 9), 47, 9, gathers, gathers),
        ("own Platform", PLATFORM, (5, 0), 47, 9, FULL, repairs),
    ] {
        t.push((name, of(ty, held, false), With::None, w, pw));
        t.push((name, of(ty, held, true), With::None, d, pd));
    }
    // `both.txt`: a Scholar beside the Citizen, in either order.
    // Then the number where the Citizens outnumber the Scholars.
    for (name, over, pointer, outnumbered, press) in [
        (
            "own University",
            of(UNIVERSITY, (0, 3), false),
            26,
            0,
            gathers,
        ),
        (
            "own University",
            of(UNIVERSITY, (0, 3), true),
            9,
            9,
            gathers,
        ),
        ("own University", of(UNIVERSITY, (0, 0), false), 26, 0, FULL),
        (
            "own University",
            of(UNIVERSITY, (0, 0), true),
            9,
            9,
            repairs,
        ),
        (
            "own University site",
            site(of(UNIVERSITY, (0, 0), false)),
            16,
            16,
            builds,
        ),
        ("own Camp", of(CAMP, (3, 9), false), 0, 19, gathers),
        ("own Camp", of(CAMP, (3, 9), true), 9, 19, gathers),
        ("own Camp", of(CAMP, (3, 3), false), 0, 45, FULL),
        ("own Camp", of(CAMP, (3, 3), true), 9, 9, repairs),
        ("own Farm", of(FARM, (0, 1), false), 0, 18, gathers),
        ("own Farm", of(FARM, (1, 4), false), 0, 44, gathers),
        ("own Tower, whole", whole(OWN), 0, 0, no),
        ("own Tower, damaged", OWN, 9, 9, repairs),
        ("own Tower site", site(whole(OWN)), 16, 16, builds),
    ] {
        t.push((name, over, With::Scholar, pointer, press));
        t.push((name, over, With::Scholars, pointer, press));
        t.push((name, over, With::Citizens, outnumbered, press));
        t.push((name, over, With::ScholarFirst, outnumbered, press));
    }
    t
}

/// Every cell posed, the pointer moved over its building: `each` hears it
/// with the building's pixel.
fn over_each(mut each: impl FnMut(&Cell, &mut Set, (i32, i32))) -> bool {
    let Some(mut set) = set() else {
        return false;
    };
    for cell in &cells() {
        let (_, over, with, ..) = *cell;
        set.pose(over, with == With::Archers);
        let [scholar, citizen] = set.beside;
        let selection = &mut set.s.d.app.input.selection;
        match with {
            With::Scholar => selection.push(set.scholar),
            With::Scholars => selection.extend([set.scholar, scholar]),
            With::Citizens => selection.extend([citizen, set.scholar]),
            With::ScholarFirst => {
                selection.insert(0, set.scholar);
                selection.push(citizen);
            }
            _ => {}
        }
        let keys = if with == With::Shift {
            M::SHIFT
        } else {
            M::empty()
        };
        let a = &set.s.d.app;
        let at = drawn(a, a.world.runner.sim().buildings[set.at(over.of)].pos);
        set.s.d.app.deliver(Delivered::Modifiers(keys));
        set.s.d.move_to(at.0, at.1);
        each(cell, &mut set, at);
        set.s.d.app.deliver(Delivered::Modifiers(M::empty()));
    }
    let _ = std::fs::remove_dir_all(&set.s.saves);
    true
}

/// **A Citizen's pointer over a building says what his press does** (item
/// 5715, §6.1): the image of the number the original's preview gives, 0 and
/// −1 one image.
#[test]
fn a_citizen_s_pointer_over_a_building() {
    use rondata::cursors::shown;
    let (mut wrong, mut count) = (Vec::new(), 0);
    let ran = over_each(|&(name, over, with, want, _), set, _| {
        let got = set.s.d.app.pointer_number();
        count += 1;
        if shown(got) != shown(want) {
            wrong.push(format!(
                "{name}, {:?} damaged {}, {with:?}: {got}, not {want}",
                over.held, over.damaged
            ));
        }
    });
    if !ran {
        return;
    }
    println!("CITIZEN POINTER {} part of {count}", wrong.len());
    assert_eq!(count, 156);
    assert!(
        wrong.is_empty(),
        "{} part:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// **A University takes no Citizen**, and what has no room says so (item
/// 5715, §6.1): each cell's press sends the run's order, or none with the
/// invalid sound and the install's own line, and flashes the building as the
/// run's does.
#[test]
fn a_university_takes_no_citizen() {
    let (mut wrong, mut count) = (Vec::new(), 0);
    let ran = over_each(|&(name, over, with, _, press), set, _| {
        let (mods, queued) = match with {
            With::Shift => (M::SHIFT, 1),
            _ => (M::empty(), 2),
        };
        set.s.d.app.input.flash = Default::default();
        let got = set.click(Some(over.of), MouseButton::Right, mods);
        let want = set.want(Some(over.of), press, &Said::RepairPressed, queued);
        // The object flashes green for an order and for the land's refusal,
        // red for the rest (item 5717, the run's own pings).
        let b = &set.s.d.app.world.runner.sim().buildings[set.at(over.of)];
        let id = ObjId {
            who: b.owner,
            o: b.index,
        };
        let marked = match press {
            Nothing => None,
            FULL | STUDY => Some((id, Colour::Red)),
            _ => Some((id, Colour::Green)),
        };
        let flash = set.s.d.app.input.flash.lit();
        count += 1;
        if got != want || flash != marked {
            wrong.push(format!(
                "{name}, {:?} damaged {}, {with:?}: {got:?}, {flash:?}, not {want:?}, {marked:?}",
                over.held, over.damaged
            ));
        }
    });
    if !ran {
        return;
    }
    println!("CITIZEN PRESS {} part of {count}", wrong.len());
    assert_eq!(count, 156);
    assert!(
        wrong.is_empty(),
        "{} part:\n{}",
        wrong.len(),
        wrong.join("\n")
    );
}

/// Who is selected with no Citizen among them.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Out {
    Scholar,
    Two,
    /// With Archers.
    Soldier,
    /// The Scholar inside a building.
    Inside,
}

/// `scholar2.tsv`'s cells with no Citizen: the target, who, the key held, the
/// number last given `Cursors::set`, and the press; `Gathers` and
/// `Line(1645)` at the University alone.
fn scholars() -> Vec<(&'static str, Over, Out, char, i32, Did)> {
    let at = |held, damaged| Over {
        ty: UNIVERSITY,
        held,
        damaged,
        ..OWN
    };
    let (room, full) = (at((0, 3), false), at((0, 0), false));
    let not = |o: Over| Over {
        damaged: false,
        ..o
    };
    let theirs = |diplo, damaged| Over {
        ty: UNIVERSITY,
        held: (0, 3),
        diplo,
        damaged,
        ..ALLY
    };
    let of = |ty, held| not(Over { ty, held, ..OWN });
    let attack = Attacks;
    let mut t = Vec::new();
    for (name, over, pointer, press) in [
        // The packet's own, seven at work of seven.
        ("own, packet", at((5, 5), false), 26, Line(1645)),
        ("own, room", room, 26, Gathers),
        ("own, full", full, 26, Line(1645)),
        ("own, room, damaged", at((0, 3), true), 26, Gathers),
        ("own, full, damaged", at((0, 0), true), 26, Line(1645)),
        (
            "own site",
            Over {
                done: false,
                ..full
            },
            -1,
            Walks,
        ),
        ("allied, room", theirs(ALLIED, false), -1, Walks),
        ("at peace", theirs(PEACE, false), 27, Line(687)),
        ("at war", theirs(WAR, false), 14, attack),
        ("allied, damaged", theirs(ALLIED, true), -1, Walks),
        ("own Farm, room", of(FARM, (0, 1)), -1, Walks),
        ("own Farm, full", of(FARM, (1, 1)), -1, Walks),
        ("own Camp, room", of(CAMP, (0, 3)), -1, Walks),
        ("own Camp, full", of(CAMP, (3, 3)), -1, Walks),
        ("own Tower", not(OWN), -1, Walks),
    ] {
        for who in [Out::Scholar, Out::Two, Out::Soldier] {
            t.push((name, over, who, ' ', pointer, press));
        }
        t.push((name, over, Out::Inside, ' ', -1, press));
    }
    for (name, over, press) in [
        ("own, room", room, Gathers),
        ("own, full", full, Line(1645)),
    ] {
        t.push((name, over, Out::Scholar, 's', 26, press));
        t.push((name, over, Out::Scholar, 'c', -1, Walks));
        t.push((name, over, Out::Scholar, 'a', -1, press));
        t.push((name, over, Out::Scholar, 'b', -1, Walks));
    }
    t
}

/// Of the run's 53 cells with a Scholar out and no Citizen: the pointers and
/// the presses that part. As found `(17, 19)`. Then the pointers of the 15 of
/// one inside a building, 0 as found: his press is not asked, for the rig
/// called the dispatch below `Console::on_right_up`'s `can_activate(1)`, which
/// sends nothing for him (item 5739), and only that he never studies is held.
const SCHOLARS: [(usize, usize); 2] = [(0, 0); 2];

/// **A Scholar studies at his own finished University** (item 5732, §6.1):
/// with no Citizen selected his pointer is 26 there, damaged or full, and his
/// press is `gather`; at a full one the garrison's full line, with the
/// University's own sound after and a green flash. Anywhere else, and under
/// ctrl, he walks.
#[test]
fn a_scholar_studies_at_his_university() {
    use rondata::cursors::shown;
    let Some(mut set) = set() else {
        return;
    };
    let mut wrong = Vec::new();
    let (mut parts, mut cells) = ([(0, 0); 2], [0; 2]);
    for (name, over, who, key, pointer, press) in scholars() {
        set.pose(over, false);
        let inside = who == Out::Inside;
        let sim = set.s.d.app.world.runner.sim_mut_for_a_test();
        let u = sim.unit_by_o(0, set.scholar.o).expect("the Scholar");
        sim.units[u].on_map = !inside;
        sim.units[u].inside = inside.then_some(set.s.capital);
        // The stage's own has none, and nothing without one is a target.
        sim.buildings[set.theirs].combat = Some(sim::combat::Profile::default());
        let mut members = vec![set.scholar];
        match who {
            Out::Two => members.push(set.beside[0]),
            Out::Soldier => members.push(set.archers),
            Out::Scholar | Out::Inside => {}
        }
        let keys = match key {
            's' => M::SHIFT,
            'c' => M::CONTROL,
            'a' => M::ALT,
            'b' => M::SHIFT | M::CONTROL,
            _ => M::empty(),
        };
        let b = set.at(over.of);
        let a = &mut set.s.d.app;
        a.input.selection.clone_from(&members);
        a.input.sent = Default::default();
        a.input.flash = Default::default();
        let of = &a.world.runner.sim().buildings[b];
        let (id, at) = (
            ObjId {
                who: of.owner,
                o: of.index,
            },
            of.pos,
        );
        let (x, y) = drawn(a, at);
        a.deliver(Delivered::Modifiers(keys));
        set.s.d.move_to(x, y);
        let shows = set.s.d.app.pointer_number();
        let (minted, heard, said) = set.click(Some(over.of), MouseButton::Right, keys);
        let flash = set.s.d.app.input.flash.lit();
        let did: Vec<Command> = minted.into_iter().flatten().collect();
        let queued = if matches!(key, 's' | 'b') { 1 } else { 2 };
        let (ox, whom) = (i32::from(id.o), i32::from(id.who));
        let group = Command::Group {
            who: 0,
            objects: members.iter().map(|m| m.o).collect(),
        };
        let none = String::new();
        let green = Some((id, Colour::Green));
        let studied = did.iter().any(|c| matches!(c, Command::Gather { .. }));
        let same = match press {
            _ if inside => !studied && said != set.texts[1645],
            Gathers => {
                let cmd = Command::Gather { ox, queued };
                (did, heard, said, flash) == (vec![group, cmd], vec![], none, green)
            }
            Attacks => {
                let cmd = Command::Attack {
                    ox,
                    whom,
                    ignore: 0,
                    queued,
                };
                (did, heard, said, flash) == (vec![group, cmd], vec![], none, green)
            }
            Walks => {
                let orders = if keys.contains(M::CONTROL) { 2 } else { 1 };
                heard.is_empty()
                    && said.is_empty()
                    && flash.is_none()
                    && did.first() == Some(&group)
                    && matches!(did[1..], [Command::MoveTo { orders: o, queued: q, .. }]
                        if (i32::from(o), i32::from(q)) == (orders, queued))
            }
            Line(1645) => {
                let line = set.texts[1645].clone();
                let heard = heard == [INVALID_ORDER, "UNIVERSITY_GATHER_ACK"];
                did.is_empty() && heard && said == line && flash == green
            }
            // At peace: the no-war line, `right_press`'s own.
            Line(_) => {
                let red = Some((id, Colour::Red));
                did.is_empty() && heard == [INVALID_ORDER] && !said.is_empty() && flash == red
            }
            other => panic!("{other:?} is not in the run"),
        };
        let i = usize::from(inside);
        cells[i] += 1;
        if shown(shows) != shown(pointer) {
            parts[i].0 += 1;
            wrong.push(format!("{name}, {who:?} {key:?}: {shows}, not {pointer}"));
        }
        if !same {
            parts[i].1 += 1;
            wrong.push(format!("{name}, {who:?} {key:?}: the press, not {press:?}"));
        }
    }
    let _ = std::fs::remove_dir_all(&set.s.saves);
    println!("SCHOLARS {parts:?} part of {cells:?}\n{}", wrong.join("\n"));
    assert_eq!((parts, cells), (SCHOLARS, [53, 15]));
}
