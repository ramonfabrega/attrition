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
use sim::world::Owner;
use winit::keyboard::ModifiersState as M;

const BUILD_AT: i32 = sim::ids::order::BUILD_AT as i32;
const REPAIR: i32 = sim::ids::order::REPAIR as i32;

const ARCHERS: i32 = 0xab;
const CITY: i32 = 0x19e;
const TOWN: i32 = 0x19f;
const FARM: i32 = 0x1a1;
const TOWER: i32 = 0x1b7;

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
    /// No order, the sound and the line.
    Refused,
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
    Some(Set {
        s,
        foe,
        theirs,
        mine,
        archers: ObjId { who: 0, o },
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
        // The run's gatherer has no room.
        of.gather_max = Some(0);
        of.visible = of.visible & !1 | u8::from(over.seen);
        let cell = of.pos.cell();
        let land = over.land.map_or(Owner::None, Owner::Player);
        sim.world.set_owner(cell, land, Owner::None);
        assert_eq!(sim.world.owner(cell), land, "the land, on the map");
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
    ) -> (Vec<Vec<Command>>, Vec<&'static str>, String) {
        let a = &self.s.d.app;
        match (did, of) {
            (Swarm(orders), Some(of)) => {
                let b = &a.world.runner.sim().buildings[self.at(of)];
                let objects = a.input.selection.iter().map(|id| id.o).collect();
                let swarm = Command::SwarmAround {
                    ox: b.index.into(),
                    whom: b.owner.into(),
                    queued: 2,
                    orders,
                };
                (
                    vec![vec![Command::Group { who: 0, objects }, swarm]],
                    vec![],
                    String::new(),
                )
            }
            (Refused, _) => {
                let line = a.input.feedback.words.text(said).expect("a line");
                (vec![], vec![INVALID_ORDER], line)
            }
            _ => (vec![], vec![], String::new()),
        }
    }
}

/// `b1.tsv`'s 25 targets, `None` the ground.
const PICKS: [(&str, Option<Over>, Did); 25] = {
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
        ("the ground", None, Nothing),
    ]
};

/// The cells of [`PICKS`] that do as the original's, with a Citizen in the
/// selection. As found: 68.
const REPAIR_PICKS: usize = 100;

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
            let want = set.want(of, did, &Said::RepairPicked);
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
    println!("REPAIR PICKS {count} of 100");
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
                let want = set.want(Some(tower.of), did, &said);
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
