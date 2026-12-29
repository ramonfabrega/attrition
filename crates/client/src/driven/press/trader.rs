//! Item 5716 (`docs/CLIENT_INPUT.md` §157.4): the right press and the pointer
//! of a selection with a trader, each cell what the original did on run2393's
//! packet, seat 4 beside its ally 6 and its enemy 2
//! (`~/Library/Caches/attrition/pass-1242/runner-7/trader.tsv`; the cells
//! under [`MORE`] `pass-1242/item-5716/more.tsv`), its objects and types
//! placed on the stage, slot 1 at the relation the cell names.
use super::allied::beside;
use super::map_pick::{drawn, select};
use super::*;
use crate::frame::feedback::INVALID_ORDER;
use crate::marks::Colour;
use sim::world::Owner;
use winit::keyboard::ModifiersState as M;

const CARAVAN: i32 = 0x3b;
const FLEET: i32 = 0x13e;
const FLEET_LATER: i32 = 0x13f;
const ARCHERS: i32 = 0xab;
const CITY: i32 = 0x19e;
const TOWER: i32 = 0x1b7;
const CAMP: i32 = 0x1a2;
const UNIVERSITY: i32 = 0x1a4;

/// Two cells, past the pick's radius.
const APART: i32 = 1536;

const WAR: i32 = 0;
const PEACE: i32 = 1;
const ALLIED: i32 = 2;

/// What the pointer is over: the seat's or slot 1's Tower, retyped, or city,
/// the seat's other unit, or the bare ground.
#[derive(Clone, Copy, Debug, PartialEq)]
enum On {
    Mine(i32),
    Theirs(i32),
    MyCity,
    TheirCity,
    MyUnit,
    Ground,
}
use On::*;

/// How its building stands.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Is {
    Whole,
    Damaged,
    /// Damaged, on slot 2's land.
    Abroad,
    /// Not finished, its city's record standing (the run's poke).
    Site,
    /// The packet's own unfinished city, in no city yet.
    Unfounded,
}
use Is::*;

/// What a press does: the order and the flash, or the line by its slot of
/// `translated_strings.xml` with the sound.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Did {
    Trades,
    Walks,
    /// The same, the target flashed red: the reveal alone shows it.
    WalksUnseen,
    AttackMoves,
    Guards,
    Attacks,
    Repairs,
    Builds,
    Refused(usize),
    /// `tell_no_war`, slot 687.
    NoWar,
    /// The Citizen's line at a building he cannot work in.
    Citizen(usize),
    Nothing,
}
use Did::*;

/// The run's name, the target, how it stands, slot 1's relation, whether the
/// seat sees it, the pointer's number and the press.
type Cell = (&'static str, On, Is, i32, bool, i32, Did);

const FULL: Did = Refused(686);
const ENEMY: Did = Refused(683);

/// `trader.tsv`'s 22 targets under a Caravan, a Merchant Fleet of either type.
#[rustfmt::skip]
const ALONE: [Cell; 22] = [
    ("own Tower damaged", Mine(TOWER), Damaged, ALLIED, true, -1, Walks),
    ("own Tower whole", Mine(TOWER), Whole, ALLIED, true, -1, Walks),
    ("own Tower unfinished", Mine(TOWER), Site, ALLIED, true, -1, Walks),
    ("own Tower damaged, an enemy's land", Mine(TOWER), Abroad, ALLIED, true, -1, Walks),
    ("own city whole", MyCity, Whole, ALLIED, true, 24, Trades),
    ("own city damaged", MyCity, Damaged, ALLIED, true, 24, Trades),
    ("own Woodcutter whole, full", Mine(CAMP), Whole, ALLIED, true, -1, Walks),
    ("own University whole, full", Mine(UNIVERSITY), Whole, ALLIED, true, -1, Walks),
    ("own 0x1ab", Mine(0x1ab), Whole, ALLIED, true, -1, Walks),
    ("own 0x1ac", Mine(0x1ac), Whole, ALLIED, true, -1, Walks),
    ("own 0x1a7", Mine(0x1a7), Whole, ALLIED, true, -1, Walks),
    ("ally city whole", TheirCity, Whole, ALLIED, true, 24, Trades),
    ("ally town damaged", TheirCity, Damaged, ALLIED, true, 24, Trades),
    ("ally Tower whole", Theirs(TOWER), Whole, ALLIED, true, -1, Walks),
    ("ally Tower damaged", Theirs(TOWER), Damaged, ALLIED, true, -1, Walks),
    ("ally unfinished city", TheirCity, Unfounded, ALLIED, true, 53, FULL),
    ("peace city", TheirCity, Whole, PEACE, true, 24, Trades),
    ("peace Tower", Theirs(TOWER), Whole, PEACE, true, -1, Walks),
    ("enemy city", TheirCity, Whole, WAR, false, 53, ENEMY),
    ("enemy Tower", Theirs(TOWER), Whole, WAR, true, -1, Walks),
    ("own unit", MyUnit, Whole, ALLIED, true, -1, Guards),
    ("the ground", Ground, Whole, ALLIED, true, -1, Walks),
];

/// Its four rows that Archers beside the Caravan change.
#[rustfmt::skip]
const ARCHERS_TOO: [Cell; 4] = [
    ("peace city", TheirCity, Whole, PEACE, true, 24, NoWar),
    ("peace Tower", Theirs(TOWER), Whole, PEACE, true, 27, NoWar),
    ("enemy city", TheirCity, Whole, WAR, false, 27, WalksUnseen),
    ("enemy Tower", Theirs(TOWER), Whole, WAR, true, 14, Attacks),
];

/// Its 22 under a Caravan and a Citizen.
#[rustfmt::skip]
const CITIZEN_TOO: [Cell; 22] = [
    ("own Tower damaged", Mine(TOWER), Damaged, ALLIED, true, 9, Repairs),
    ("own Tower whole", Mine(TOWER), Whole, ALLIED, true, 0, Nothing),
    ("own Tower unfinished", Mine(TOWER), Site, ALLIED, true, 16, Builds),
    ("own Tower damaged, an enemy's land", Mine(TOWER), Abroad, ALLIED, true, 9, Citizen(694)),
    ("own city whole", MyCity, Whole, ALLIED, true, 0, Nothing),
    ("own city damaged", MyCity, Damaged, ALLIED, true, 9, Repairs),
    ("own Woodcutter whole, full", Mine(CAMP), Whole, ALLIED, true, 45, Citizen(692)),
    ("own University whole, full", Mine(UNIVERSITY), Whole, ALLIED, true, 48, Citizen(693)),
    ("own 0x1ab", Mine(0x1ab), Whole, ALLIED, true, 0, Nothing),
    ("own 0x1ac", Mine(0x1ac), Whole, ALLIED, true, 0, Nothing),
    ("own 0x1a7", Mine(0x1a7), Whole, ALLIED, true, 0, Nothing),
    ("ally city whole", TheirCity, Whole, ALLIED, true, 0, Nothing),
    ("ally town damaged", TheirCity, Damaged, ALLIED, true, 9, Repairs),
    ("ally Tower whole", Theirs(TOWER), Whole, ALLIED, true, 0, Nothing),
    ("ally Tower damaged", Theirs(TOWER), Damaged, ALLIED, true, 9, Repairs),
    ("ally unfinished city", TheirCity, Unfounded, ALLIED, true, 0, Nothing),
    ("peace city", TheirCity, Whole, PEACE, true, 24, NoWar),
    ("peace Tower", Theirs(TOWER), Whole, PEACE, true, 27, NoWar),
    ("enemy city", TheirCity, Whole, WAR, false, 27, WalksUnseen),
    ("enemy Tower", Theirs(TOWER), Whole, WAR, true, 14, Attacks),
    ("own unit", MyUnit, Whole, ALLIED, true, -1, Guards),
    ("the ground", Ground, Whole, ALLIED, true, -1, Walks),
];

/// `more.tsv`'s: a site whose record stands trades, a refusal at peace is the
/// trader's alone, and the keys, by who is beside the Caravan.
type Keyed = (Beside, char, Cell);
#[rustfmt::skip]
const MORE: [Keyed; 23] = [
    (NoOne, ' ', ("own city site", MyCity, Site, ALLIED, true, 24, Trades)),
    (NoOne, ' ', ("peace city site", TheirCity, Site, PEACE, true, 24, Trades)),
    (NoOne, ' ', ("peace city, unfounded", TheirCity, Unfounded, PEACE, true, 53, FULL)),
    (NoOne, ' ', ("enemy city site", TheirCity, Site, WAR, false, 53, ENEMY)),
    (NoOne, 's', ("own city", MyCity, Whole, ALLIED, true, 24, Trades)),
    (NoOne, 'a', ("own city", MyCity, Whole, ALLIED, true, -1, Trades)),
    (NoOne, 'c', ("own city", MyCity, Whole, ALLIED, true, -1, AttackMoves)),
    (NoOne, 'b', ("own city", MyCity, Whole, ALLIED, true, 24, Trades)),
    (NoOne, 's', ("own Tower", Mine(TOWER), Whole, ALLIED, true, -1, Walks)),
    (NoOne, 'a', ("enemy city", TheirCity, Whole, WAR, false, -1, ENEMY)),
    (Archers, ' ', ("own city site", MyCity, Site, ALLIED, true, 24, Trades)),
    (Archers, ' ', ("peace city site", TheirCity, Site, PEACE, true, 24, NoWar)),
    (Archers, ' ', ("peace city, unfounded", TheirCity, Unfounded, PEACE, true, 53, NoWar)),
    (Archers, 's', ("own city", MyCity, Whole, ALLIED, true, 24, Trades)),
    (Archers, 'a', ("own city", MyCity, Whole, ALLIED, true, -1, Trades)),
    (Archers, 'c', ("own city", MyCity, Whole, ALLIED, true, -1, AttackMoves)),
    (Archers, 'b', ("own city", MyCity, Whole, ALLIED, true, 24, Trades)),
    (Worker, ' ', ("own city site", MyCity, Site, ALLIED, true, 16, Builds)),
    (Worker, ' ', ("peace city site", TheirCity, Site, PEACE, true, 24, NoWar)),
    (Worker, ' ', ("peace city, unfounded", TheirCity, Unfounded, PEACE, true, 53, NoWar)),
    (Worker, 's', ("own city", MyCity, Whole, ALLIED, true, 0, Nothing)),
    (Worker, 'a', ("own city", MyCity, Whole, ALLIED, true, -1, Nothing)),
    (Worker, 'c', ("own city", MyCity, Whole, ALLIED, true, -1, AttackMoves)),
];

/// Who is selected with the trader.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Beside {
    NoOne,
    Archers,
    Worker,
}
use Beside::*;

struct Set {
    s: Stage,
    foe: ObjId,
    mine: usize,
    theirs: usize,
    /// The seat's city and slot 1's, each with another of its owner's to
    /// trade with, and the record of each.
    cities: [(usize, Option<usize>); 2],
    trader: usize,
    archers: usize,
    friend: usize,
    texts: Vec<String>,
}

fn set() -> Option<Set> {
    let (mut s, foe, id) = beside()?;
    let sim = s.d.app.world.runner.sim_mut_for_a_test();
    let at = sim.buildings[sim.building_by_o(id.who, id.o).expect("the building")].pos;
    let off = |x: i32, y: i32| sim::Pos::new(at.x + x * APART, at.y + y * APART);
    for words in [&mut sim.leaders.at_war, &mut sim.leaders.allied] {
        words.resize(3, vec![]);
        words.iter_mut().for_each(|w| w.resize(3, false));
    }
    let mut setup = sim.setup();
    // Founded as the game founds them: `add_building`'s record has no combat
    // of its type, and no soldier may attack it.
    let mut found = |who, ty: i32, x, y| {
        let b = setup.init_build(who, (ty - BUILD0) as usize, off(x, y), false);
        setup.activate(b, false, true);
        b
    };
    let (mine, theirs) = (found(0, TOWER, -1, 0), found(1, TOWER, 1, 0));
    let built = [found(0, CITY, -1, 2), found(1, CITY, 1, 2)];
    found(0, CITY, -8, 8);
    found(1, CITY, 8, 8);
    let cities = built.map(|b| (b, sim.buildings[b].city));
    assert!(cities.iter().all(|c| c.1.is_some()), "founded: {cities:?}");
    let from = sim.units[0].pos;
    let mut unit = |ty: i32, x| {
        let at = sim::Pos::new(from.x - x, from.y);
        sim.init_unit(0, (ty - UNIT0) as usize, at)
    };
    let (trader, archers, friend) = (unit(CARAVAN, 0), unit(ARCHERS, 0), unit(ARCHERS, APART));
    Some(Set {
        s,
        foe,
        mine,
        theirs,
        cities,
        trader,
        archers,
        friend,
        texts: rondata::help::translated_strings(&crate::driven::install_path())?,
    })
}

impl Set {
    fn building(&self, on: On) -> Option<usize> {
        Some(match on {
            Mine(_) => self.mine,
            Theirs(_) => self.theirs,
            MyCity => self.cities[0].0,
            TheirCity => self.cities[1].0,
            MyUnit | Ground => return None,
        })
    }

    /// The target's name, and its pixel.
    fn aim(&self, on: On) -> (Option<ObjId>, (i32, i32)) {
        let sim = self.s.d.app.world.runner.sim();
        let (id, pos) = match (on, self.building(on)) {
            (_, Some(b)) => {
                let b = &sim.buildings[b];
                (Some((b.owner, b.index)), b.pos)
            }
            (MyUnit, _) => {
                let u = &sim.units[self.friend];
                (Some((0, u.index)), u.pos)
            }
            _ => {
                let mut p = sim.buildings[self.theirs].pos;
                (p.x, p.y) = (p.x - APART, p.y + APART);
                (None, p)
            }
        };
        let id = id.map(|(who, o)| ObjId { who, o });
        (id, drawn(&self.s.d.app, pos))
    }

    fn pose(&mut self, trader: i32, beside: Beside, (_, on, is, relation, seen, ..): Cell) {
        select(&mut self.s, 1, self.foe);
        let citizen = self.s.d.app.input.selection[0];
        // The enemy's city is what the reveal alone shows.
        self.s.d.app.world.fog = if seen { Some(0) } else { None };
        self.s.d.app.read_reveal();
        let target = self.building(on);
        let sim = self.s.d.app.world.runner.sim_mut_for_a_test();
        for (a, b) in [(0, 1), (1, 0)] {
            sim.leaders.at_war[a][b] = relation == WAR;
            sim.leaders.allied[a][b] = relation == ALLIED;
        }
        for (b, city) in self.cities {
            sim.buildings[b].city = city;
        }
        if let Some(b) = target {
            let of = &mut sim.buildings[b];
            if let Mine(ty) | Theirs(ty) = on {
                of.ty = Some((ty - BUILD0) as usize);
                of.gather_max = Some(0);
            }
            of.active = !matches!(is, Site | Unfounded);
            if is == Unfounded {
                of.city = None;
            }
            (of.hits, of.construct_hits) = (4000, 1000);
            of.damage = if matches!(is, Damaged | Abroad) {
                500
            } else {
                0
            };
            of.health = of.hits_now() - of.damage;
            of.visible = of.visible & !1 | u8::from(seen);
            // A building once seen is seen.
            of.ever_seen = of.ever_seen & !1 | u8::from(seen);
            let land = if is == Abroad { 2 } else { of.owner };
            let cell = of.pos.cell();
            sim.world.set_owner(cell, Owner::Player(land), Owner::None);
        }
        // Its ground is seen or not with it: the pointer asks the target's.
        sim.world.clear_seen();
        if let Some(b) = target.filter(|_| seen) {
            let at = sim.buildings[b].pos.cell();
            for (x, y) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                sim.world.set_seen(2 * at.x + x, 2 * at.y + y, 1);
            }
        }
        let ty = (trader - UNIT0) as usize;
        (sim.units[self.trader].ty, sim.units[self.trader].type_index) = (Some(ty), trader);
        let id = |u: usize| ObjId {
            who: 0,
            o: sim.units[u].index,
        };
        let mut members = vec![id(self.trader)];
        match beside {
            NoOne => {}
            Archers => members.push(id(self.archers)),
            Worker => members.insert(0, citizen),
        }
        let a = &mut self.s.d.app;
        a.input.selection = members;
        a.input.flash = Default::default();
        a.input.feedback.clear();
        a.refusals.clear();
    }

    /// The pointer's number and what the press did, in the cell's words;
    /// `Err` is what it did that none of them says.
    fn run(&mut self, key: char, cell: Cell) -> (i32, Result<(), String>) {
        let (id, (x, y)) = self.aim(cell.1);
        let (mods, queued) = match key {
            's' => (M::SHIFT, 1),
            'a' => (M::ALT, 2),
            'c' => (M::CONTROL, 2),
            'b' => (M::SHIFT | M::ALT, 0),
            _ => (M::empty(), 2),
        };
        self.s.d.app.deliver(Delivered::Modifiers(mods));
        self.s.d.move_to(x, y);
        let pointer = self.s.d.app.pointer_number();
        let n = self.s.d.app.minted.len();
        self.s.d.click(MouseButton::Right, x, y);
        self.s.d.app.deliver(Delivered::Modifiers(M::empty()));
        let a = &mut self.s.d.app;
        let got: Vec<Vec<Command>> = a.minted[n..].iter().map(|o| o.2.clone()).collect();
        let heard = std::mem::take(&mut a.refusals);
        let said = std::mem::take(&mut a.input.feedback.text);
        let a = &self.s.d.app;
        let flash = a.input.flash.lit();
        let line = |slot: usize| {
            let sim = a.world.runner.sim();
            let name = self.building(cell.1).and_then(|b| sim.buildings[b].ty);
            let name = name.map_or("", |t| &a.world.names.builds[t]);
            let line = self.texts[slot].replace("$BUILDINGNAME0", name);
            line.replace("$HOTKEY0", "F9")
        };
        let lit = |colour| id.map(|id| (id, colour));
        let (green, red) = (lit(Colour::Green), lit(Colour::Red));
        let (ox, whom) = id.map_or((-1, -1), |id| (id.o.into(), id.who.into()));
        let swarm = |orders: u8| Command::SwarmAround {
            ox,
            whom,
            queued,
            orders: orders.into(),
        };
        let trade = Command::Trade {
            ox,
            whom,
            oxx: -1,
            whose: -1,
            queued,
        };
        // An order to the ground is held by its point, drawn: the pixel.
        let (kind, to) = match got.first().and_then(|c| c.last()) {
            Some(&Command::MoveTo {
                to_x,
                to_y,
                orders,
                queued: q,
                ..
            }) => {
                let (px, py) = drawn(a, sim::Pos::new(to_x, to_y));
                let near = (px - x).abs() <= 1 && (py - y).abs() <= 1 && q as i32 == queued;
                (near.then_some(orders as u8), got[0].last().cloned())
            }
            _ => (None, None),
        };
        use sim::ids::order as o;
        let moved = |orders| to.clone().filter(|_| kind == Some(orders));
        let (cmd, sounds, text, mark) = match cell.6 {
            Trades => (Some(trade), vec!["TRADE_ACK"], String::new(), green),
            Walks => (moved(o::MOVE_TO), vec![], String::new(), None),
            // Its line, slot 700, ours does not say (item 5729).
            WalksUnseen => (moved(o::MOVE_TO), vec![], String::new(), red),
            AttackMoves => (moved(o::ATTACK_TO), vec![], String::new(), None),
            Guards => (
                Some(Command::Guard { ox, whom, queued }),
                vec![],
                String::new(),
                green,
            ),
            Attacks => (
                Some(Command::Attack {
                    ox,
                    whom,
                    ignore: 0,
                    queued,
                }),
                vec![],
                String::new(),
                green,
            ),
            Repairs => (Some(swarm(o::REPAIR)), vec![], String::new(), green),
            Builds => (Some(swarm(o::BUILD_AT)), vec![], String::new(), green),
            Refused(slot) => (None, vec!["INVALID_TRADE"], line(slot), None),
            NoWar => (None, vec![INVALID_ORDER], line(687), red),
            Citizen(slot @ 694) => (None, vec![INVALID_ORDER], line(slot), green),
            Citizen(slot) => (None, vec![INVALID_ORDER], line(slot), red),
            Nothing => (None, vec![], String::new(), None),
        };
        let orders = match (&cmd, cell.6) {
            (None, Walks | WalksUnseen | AttackMoves) => None,
            (None, _) => Some(vec![]),
            (Some(cmd), _) => {
                let objects = a.input.selection.iter().map(|id| id.o).collect();
                let group = Command::Group { who: 0, objects };
                Some(vec![vec![group, cmd.clone()]])
            }
        };
        let same = orders.is_some_and(|w| w == got) && heard == sounds && said == text;
        let did = if same && flash == mark {
            Ok(())
        } else {
            Err(format!("{got:?}, {heard:?}, {said:?}, {flash:?}"))
        };
        (pointer, did)
    }
}

/// How many of the cells part, the press and the pointer.
#[derive(Debug, Default, PartialEq)]
struct Parted {
    cells: usize,
    press: usize,
    pointer: usize,
}

fn walk(cells: impl IntoIterator<Item = (&'static str, i32, Keyed)>) -> Option<Parted> {
    let mut set = set()?;
    let mut parted = Parted::default();
    for (who, trader, (beside, key, cell)) in cells {
        set.pose(trader, beside, cell);
        let (pointer, did) = set.run(key, cell);
        parted.cells += 1;
        if rondata::cursors::shown(pointer) != rondata::cursors::shown(cell.5) {
            parted.pointer += 1;
            println!("{who} {key:?}, {}: {pointer}, not {}", cell.0, cell.5);
        }
        if let Err(got) = did {
            parted.press += 1;
            println!("{who} {key:?}, {}: {got}, not {:?}", cell.0, cell.6);
        }
    }
    let _ = std::fs::remove_dir_all(&set.s.saves);
    println!("TRADER {parted:?}");
    Some(parted)
}

const NONE_OF: fn(usize) -> Parted = |cells| Parted {
    cells,
    ..Parted::default()
};

/// **A trader's right press trades with a city and walks to any other
/// building**, and its pointer says which (item 5716): the run's four
/// selections with no Citizen, 22 targets each.
#[test]
fn a_caravan_s_right_press_trades_or_walks() {
    let soldiers = ALONE.map(|c| *ARCHERS_TOO.iter().find(|a| a.0 == c.0).unwrap_or(&c));
    let of = |who, ty, beside, cells: [Cell; 22]| cells.map(|c| (who, ty, (beside, ' ', c)));
    let cells = [
        of("Caravan", CARAVAN, NoOne, ALONE),
        of("Caravan+Archers", CARAVAN, Archers, soldiers),
        of("Merchant Fleet", FLEET_LATER, NoOne, ALONE),
        of("type 0x13e", FLEET, NoOne, ALONE),
    ];
    if let Some(parted) = walk(cells.into_iter().flatten()) {
        assert_eq!(parted, NONE_OF(88));
    }
}

/// **With a Citizen along the press is his** (item 5716), and the pointer the
/// trader's over a peace partner's city alone.
#[test]
fn a_caravan_beside_a_citizen_leaves_the_press_to_them() {
    let cells = CITIZEN_TOO.map(|c| ("Caravan+Citizen", CARAVAN, (Worker, ' ', c)));
    if let Some(parted) = walk(cells) {
        assert_eq!(parted, NONE_OF(22));
    }
}

/// **A site trades where its city stands, and the keys are the dispatch's**
/// (item 5716): this item's own run.
#[test]
fn a_caravan_s_press_under_the_keys_and_on_a_site() {
    if let Some(parted) = walk(MORE.map(|c| ("Caravan", CARAVAN, c))) {
        assert_eq!(parted, NONE_OF(MORE.len()));
    }
}
