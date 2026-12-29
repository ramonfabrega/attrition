//! Item 5729 (`docs/CLIENT_INPUT.md` §148.4, §155.4, §23.6): what a press
//! that orders nothing flashes, plays and says, held to the original's own
//! run on run1164's packet, seat 1, and run2393's, seat 4
//! (`~/Library/Caches/attrition/pass-1243/runner-4/refused.tsv`), the
//! packets' types placed on the stage. And a Helicopter's garrison pick
//! (`~/Library/Caches/attrition/item-5729/heli.txt`).
use super::ally_garrison::{ALLY, ARCHERS, CITY, FARM, Over, Set, TOWER, TOWN, set};
use super::map_pick::drawn;
use super::*;
use crate::frame::feedback::{GARRISON_ORDER_ACK, INVALID_ORDER};
use crate::input::OPTION_ATTACK_GROUND;
use crate::marks::{ATTACK_WAYPOINT, Colour};
use sim::world::Owner;

const UNIVERSITY: i32 = 0x1a4;
const CAMP: i32 = 0x1a2;
const FORT: i32 = 0x1bb;
const AIRBASE: i32 = 0x1bf;
const SILO: i32 = 0x208;
const HELICOPTER: i32 = 0x136;
/// An Airbase whose plane reaches nothing.
const SHORT: i32 = AIRBASE | 0x1000;

/// Where the press falls.
#[derive(Clone, Copy, Debug, PartialEq)]
enum On {
    /// Slot 1's unit, and its building of a type.
    Foe,
    Theirs(i32),
    /// The seat's own of a type, not selected.
    Mine(i32),
    /// The selection's member of this place.
    Member(usize),
}
use On::*;

/// What a refusal shows and tells: the flash, whether the invalid sound
/// plays, and the line's slot of `translated_strings.xml`.
type Tells = (Option<Colour>, bool, Option<usize>);
const RED: Option<Colour> = Some(Colour::Red);
const GREEN: Option<Colour> = Some(Colour::Green);
const NO_WAR: Tells = (RED, true, Some(687));
const NO_REACH: Tells = (RED, true, Some(689));
const SCHOLARS: Tells = (RED, true, Some(690));
const INSIDE: Tells = (RED, true, Some(691));
const NOTHING: Tells = (None, false, None);

const WAR: i32 = 0;
const PEACE: i32 = 1;
/// The seat's word for slot 1 an ally's, slot 1's for it not.
const ONE_WAY: i32 = 3;

/// `refused.tsv`'s 35 right presses that send nothing: the selected
/// buildings, the relation, the target, and what it shows.
fn presses() -> Vec<(&'static [i32], i32, On, Tells)> {
    let mut t: Vec<(&'static [i32], i32, On, Tells)> = Vec::new();
    for sel in [
        &[TOWER][..],
        &[FORT],
        &[CITY],
        &[BARRACKS, TOWER],
        &[AIRBASE],
    ] {
        for relation in [PEACE, ONE_WAY] {
            t.extend([Foe, Theirs(CITY)].map(|on| (sel, relation, on, NO_WAR)));
        }
    }
    t.extend([Foe, Theirs(CITY), Theirs(CAMP)].map(|on| (&[SILO][..], WAR, on, NOTHING)));
    for relation in [PEACE, ONE_WAY] {
        t.extend([Foe, Theirs(CITY)].map(|on| (&[SILO][..], relation, on, NOTHING)));
    }
    for sel in [&[SHORT][..], &[SHORT, TOWER]] {
        t.extend([Foe, Theirs(CITY)].map(|on| (sel, WAR, on, NO_REACH)));
    }
    t.push((&[CITY], WAR, Mine(UNIVERSITY), SCHOLARS));
    t.push((&[CITY], WAR, Member(0), INSIDE));
    t.push((&[CITY, CITY], WAR, Member(1), INSIDE));
    t.push((&[BARRACKS], WAR, Member(0), INSIDE));
    t
}

/// Its 20 garrison picks that send nothing: whose building, its state, and
/// what a Citizen, Archers and a Catapult each show; `None` an order.
fn picks() -> [(bool, Over, [Option<Tells>; 3]); 8] {
    let line = |slot| Some((GREEN, true, Some(slot)));
    let site = |ty| Over {
        ty,
        done: false,
        ..ALLY
    };
    let full = Over {
        left: Some(0),
        ..ALLY
    };
    let peace = Over {
        diplo: [1, 1],
        ..ALLY
    };
    let open = [None, None, line(1643)];
    let filled = [line(1645), line(1645), line(1643)];
    let unfinished = [line(1644), line(1644), line(1643)];
    [
        (true, ALLY, open),
        (true, full, filled),
        (true, site(TOWER), unfinished),
        (
            true,
            Over { ty: FARM, ..ALLY },
            [Some((None, true, None)); 3],
        ),
        (false, ALLY, open),
        (false, full, filled),
        (false, site(CITY), unfinished),
        (false, peace, [Some(NOTHING); 3]),
    ]
}

/// The stage with two buildings of the seat's to select, a plane to put
/// inside one, and a Helicopter on the map.
struct Refuses {
    set: Set,
    selected: [usize; 2],
    theirs: usize,
    crews: [Vec<usize>; 2],
    plane: usize,
    lines: Vec<String>,
}

fn refuses() -> Option<Refuses> {
    let mut set = set()?;
    let plane = set.s.placed[&PLANE];
    let sim = set.s.d.app.world.runner.sim_mut_for_a_test();
    let plane = sim.unit_by_o(0, plane.o).expect("the stage's plane");
    // Two cells apart each, past the pick's radius, and clear of slot 1's.
    let at = sim.buildings[set.mine].pos;
    let selected = [1536, 3072].map(|off| {
        let b = sim.add_building(0, sim::Pos::new(at.x - off, at.y), 0);
        sim.buildings[b].active = true;
        b
    });
    let u = sim.init_unit(0, (HELICOPTER - UNIT0) as usize, sim.units[0].pos);
    let o = sim.units[u].index;
    set.members.insert(HELICOPTER, ObjId { who: 0, o });
    Some(Refuses {
        selected,
        theirs: set.b,
        crews: [set.crew.clone(), set.inmates.clone()],
        plane,
        lines: rondata::help::translated_strings(&crate::driven::install_path())?,
        set,
    })
}

fn at_level(sim: &mut sim::Sim, relation: i32) {
    let words = match relation {
        ONE_WAY => [2, 1],
        level => [level; 2],
    };
    sim.set_diplo(0, 1, words[0]);
    sim.set_diplo(1, 0, words[1]);
}

impl Refuses {
    /// The selection and the target of a right press, and where it falls.
    fn pose(&mut self, sel: &[i32], relation: i32, on: On) -> (ObjId, sim::Pos) {
        self.set.b = self.theirs;
        self.set.pose(ALLY, &[CITIZEN]);
        let foe = self.set.foe;
        let sim = self.set.s.d.app.world.runner.sim_mut_for_a_test();
        at_level(sim, relation);
        let mut ids = Vec::new();
        for (&ty, b) in sel.iter().zip(self.selected) {
            let of = &mut sim.buildings[b];
            of.ty = Some(((ty & 0xfff) - BUILD0) as usize);
            of.visible |= 1;
            of.garrison.clear();
            if ty & 0xfff == AIRBASE {
                of.garrison.push(self.plane);
            }
            ids.push(ObjId {
                who: 0,
                o: of.index,
            });
        }
        let ty = sim.units[self.plane].ty.expect("typed");
        // Its reach, `mana` times its speed: everything, or nothing.
        sim.tables.unit_types[ty].mana = if sel.contains(&SHORT) { 1 } else { 1 << 14 };
        let mut stand = |b: usize, ty: i32| {
            let of = &mut sim.buildings[b];
            (of.ty, of.active) = (Some((ty - BUILD0) as usize), true);
            of.visible |= 1;
            b
        };
        let b = match on {
            Foe => {
                let u = sim.unit_by_o(1, foe.o).expect("the foe");
                sim.units[u].visible |= 1;
                self.arm(&ids);
                let sim = self.set.s.d.app.world.runner.sim();
                return (foe, sim.units[u].pos);
            }
            Theirs(ty) => stand(self.theirs, ty),
            Mine(ty) => stand(self.set.mine, ty),
            Member(i) => self.selected[i],
        };
        let (who, o, pos) = (
            sim.buildings[b].owner,
            sim.buildings[b].index,
            sim.buildings[b].pos,
        );
        self.arm(&ids);
        (ObjId { who, o }, pos)
    }

    fn arm(&mut self, ids: &[ObjId]) {
        let a = &mut self.set.s.d.app;
        a.input.selection = ids.to_vec();
        a.input.building = true;
        // Under the reveal, as the run.
        a.world.fog = None;
        a.read_reveal();
    }

    /// The press or the pick at `at`: its orders, and what it tells.
    fn tells(
        &mut self,
        id: ObjId,
        act: impl FnOnce(&mut Self) -> Vec<Vec<Command>>,
    ) -> (Vec<Vec<Command>>, Result<Tells, String>) {
        let a = &mut self.set.s.d.app;
        a.refusals.clear();
        a.input.feedback.clear();
        a.input.flash = Default::default();
        let got = act(self);
        let a = &mut self.set.s.d.app;
        let heard = std::mem::take(&mut a.refusals);
        let said = std::mem::take(&mut a.input.feedback.text);
        // The key the person opens the screen by is the line's own word.
        let is = |l: &String| *l == said || l.replace("$HOTKEY0", "F9") == said;
        let slot = [687, 689, 690, 691, 1643, 1644, 1645]
            .into_iter()
            .find(|&i| is(&self.lines[i]));
        let flash = a.input.flash.lit();
        let known = (said.is_empty() || slot.is_some())
            && flash.is_none_or(|(on, _)| on == id)
            && (heard.is_empty() || heard == [INVALID_ORDER]);
        let tells = (flash.map(|(_, c)| c), !heard.is_empty(), slot);
        (
            got,
            known
                .then_some(tells)
                .ok_or(format!("{flash:?}, {heard:?}, {said:?}")),
        )
    }

    fn right(&mut self, at: sim::Pos) -> Vec<Vec<Command>> {
        let d = &mut self.set.s.d;
        (d.app.camera.loc_x, d.app.camera.loc_y) = (at.x as f32, at.y as f32);
        let (x, y) = drawn(&d.app, at);
        let n = d.app.minted.len();
        d.click(MouseButton::Right, x, y);
        d.app.minted[n..].iter().map(|o| o.2.clone()).collect()
    }

    /// A garrison pick's building, posed, with the selection.
    fn target(&mut self, mine: bool, over: Over, held: &[i32]) -> (ObjId, sim::Pos, Vec<i16>) {
        self.set.b = if mine { self.set.mine } else { self.theirs };
        self.set.inmates = self.crews[usize::from(!mine)].clone();
        let objects = self.set.pose(over, held);
        let b = &self.set.s.d.app.world.runner.sim().buildings[self.set.b];
        let id = ObjId {
            who: b.owner,
            o: b.index,
        };
        (id, b.pos, objects)
    }
}

/// The refused presses that part from the original's: of 55, by the flash,
/// the sound, the line, and nothing sent. As found: 38.
const PARTS: usize = 0;

/// **A refused press flashes what it names, and says why** (item 5729): the
/// run's 55.
#[test]
fn a_refused_press_flashes_what_it_names() {
    let Some(mut r) = refuses() else {
        return;
    };
    let (mut wrong, mut cells) = (Vec::new(), 0);
    for (sel, relation, on, want) in presses() {
        let (id, at) = r.pose(sel, relation, on);
        let (got, tells) = r.tells(id, |r| r.right(at));
        cells += 1;
        if !got.is_empty() || tells != Ok(want) {
            wrong.push(format!(
                "{sel:x?} at {relation} on {on:?}: {got:?}, {tells:?}, not {want:?}"
            ));
        }
    }
    for (mine, over, by) in picks() {
        for (held, want) in [CITIZEN, ARCHERS, CATAPULT].into_iter().zip(by) {
            let Some(want) = want else {
                continue;
            };
            let (id, at, _) = r.target(mine, over, &[held]);
            let (got, tells) = r.tells(id, |r| r.set.pick_at(at).0);
            cells += 1;
            if !got.is_empty() || tells != Ok(want) {
                wrong.push(format!(
                    "{held:x} into {over:?}: {got:?}, {tells:?}, not {want:?}"
                ));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&r.set.s.saves);
    println!("REFUSED {} of {cells} part", wrong.len());
    assert_eq!((wrong.len(), cells), (PARTS, 55), "{}", wrong.join("\n"));
}

/// **A Helicopter's garrison pick on an Airbase is an order** (item 5729,
/// §23.6), past the limit of 0: a site's and an ally's too, with a Citizen
/// beside it, and one that is inside. The Airbase flashes green and the
/// garrison's own sound plays. A Citizen alone is refused by the sound, and
/// a Helicopter elsewhere as the run was.
#[test]
fn a_helicopter_s_garrison_pick_on_an_airbase_orders() {
    let Some(mut r) = refuses() else {
        return;
    };
    let whole = |ty| Over { ty, ..ALLY };
    let site = Over {
        done: false,
        ..whole(AIRBASE)
    };
    let both = [CITIZEN, HELICOPTER];
    // `heli.txt`, nothing poked, and `reader-e/e3.txt`: the building whose,
    // the selection, a Helicopter inside, and the refusal; `None` an order.
    let refused = |slot| Some((GREEN, true, Some(slot)));
    let sound = Some((None, true, None));
    type Row<'a> = (bool, Over, &'a [i32], bool, Option<Tells>);
    let rows: [Row; 12] = [
        (true, whole(AIRBASE), &[HELICOPTER], false, None),
        (true, whole(AIRBASE), &both, false, None),
        (true, site, &[HELICOPTER], false, None),
        (true, site, &both, false, None),
        (false, whole(AIRBASE), &[HELICOPTER], false, None),
        (true, whole(AIRBASE), &[HELICOPTER], true, None),
        (true, whole(AIRBASE), &[CITIZEN], false, sound),
        (true, whole(FARM), &[HELICOPTER], false, sound),
        (true, whole(SILO), &[HELICOPTER], true, sound),
        (true, whole(TOWER), &[HELICOPTER], false, refused(1643)),
        (true, whole(TOWN), &[HELICOPTER], false, refused(1643)),
        (true, whole(TOWN), &[HELICOPTER], true, refused(1643)),
    ];
    let mut wrong = Vec::new();
    for (mine, over, held, inside, want) in rows {
        let (id, at, objects) = r.target(mine, over, held);
        let heli = r.set.members[&HELICOPTER];
        let within = r.selected[0];
        let sim = r.set.s.d.app.world.runner.sim_mut_for_a_test();
        let u = sim.unit_by_o(0, heli.o).expect("the Helicopter");
        let b = &mut sim.buildings[within];
        b.ty = Some((AIRBASE - BUILD0) as usize);
        b.garrison.clear();
        b.garrison.extend(inside.then_some(u));
        sim.units[u].on_map = !inside;
        sim.units[u].inside = inside.then_some(within);
        let a = &mut r.set.s.d.app;
        a.refusals.clear();
        a.input.feedback.clear();
        a.input.flash = Default::default();
        a.input.sent = Default::default();
        let (got, stands) = r.set.pick_at(at);
        let a = &mut r.set.s.d.app;
        let heard = std::mem::take(&mut a.refusals);
        let said = std::mem::take(&mut a.input.feedback.text);
        let got = (got, stands, a.input.flash.lit(), heard, said);
        let want = match want {
            None => {
                let orders = r.set.order_into(id, objects);
                let ack = vec![GARRISON_ORDER_ACK];
                (orders, false, Some((id, Colour::Green)), ack, String::new())
            }
            Some((flash, _, slot)) => {
                let line = slot.map_or_else(String::new, |i| r.lines[i].clone());
                (
                    vec![],
                    false,
                    flash.map(|c| (id, c)),
                    vec![INVALID_ORDER],
                    line,
                )
            }
        };
        if got != want {
            wrong.push(format!(
                "{held:x?}, inside {inside}, into {over:?}: {got:?}, not {want:?}"
            ));
        }
    }
    let _ = std::fs::remove_dir_all(&r.set.s.saves);
    println!("HELICOPTER {} of {} part", wrong.len(), rows.len());
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **An attack on the ground refused by peace marks its ground** (item 5729,
/// §155.4; run, `pass-1243/reader-f/ground.txt`): the invalid sound, the
/// line, the attack's waypoint on the minimap, the standing flash ended and
/// the pick spent, by a Citizen, Archers and a Catapult.
#[test]
fn a_refused_attack_on_the_ground_marks_it() {
    let Some(mut r) = refuses() else {
        return;
    };
    let mut wrong = Vec::new();
    for held in [CITIZEN, ARCHERS, CATAPULT] {
        for peace in [true, false] {
            let (id, mut at, _) = r.target(false, ALLY, &[held]);
            at.y += 1536;
            let sim = r.set.s.d.app.world.runner.sim_mut_for_a_test();
            at_level(sim, i32::from(peace));
            sim.world
                .set_owner(at.cell(), Owner::Player(1), Owner::None);
            let (x, y) = drawn(&r.set.s.d.app, at);
            let a = &mut r.set.s.d.app;
            a.refusals.clear();
            a.input.feedback.clear();
            a.world.waypoints.clear();
            a.input.flash.now = 0;
            a.input.flash.press(id, Colour::Green);
            a.input.picking = Some(OPTION_ATTACK_GROUND);
            let n = a.minted.len();
            r.set.s.d.click(MouseButton::Left, x, y);
            let a = &mut r.set.s.d.app;
            let marks = Vec::from_iter(a.world.waypoints.iter().map(|e| e.ping));
            let got = (
                a.minted.len() - n,
                a.input.picking,
                marks,
                a.input.flash.lit(),
                std::mem::take(&mut a.refusals).len(),
                std::mem::take(&mut a.input.feedback.text).is_empty(),
            );
            let want = (
                usize::from(!peace),
                None,
                vec![ATTACK_WAYPOINT],
                None,
                usize::from(peace),
                !peace,
            );
            if got != want {
                wrong.push(format!("{held:x}, at peace {peace}: {got:?}, not {want:?}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&r.set.s.saves);
    println!("GROUND {} of 6 part", wrong.len());
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **A drawn frame holds the flash** (item 5729, §32.10.6): a press driven
/// through the window, and the frame's own layers as its clock goes on: lit
/// for 333 ms of each 500, three times, and nothing while dark. A Tower's
/// press at peace on slot 1's building and on its unit, a Barracks' on
/// itself, whose own band is gone meanwhile and comes back, and a Catapult's
/// garrison pick on an ally's Tower, green. Slot 0's own colour is red too,
/// so a selected building's band is told by its points.
#[test]
fn a_drawn_frame_holds_the_flash() {
    let Some(mut r) = refuses() else {
        return;
    };
    const FRAMES: [(u64, bool); 8] = [
        (0, true),
        (332, true),
        (400, false),
        (500, true),
        (900, false),
        (1000, true),
        (1400, false),
        (1600, false),
    ];
    let count = |of: &[[f32; 3]], c: Colour| of.iter().filter(|&&v| v == c.rgb()).count();
    let presses = [
        (Some(TOWER), Theirs(CITY), Colour::Red),
        (Some(TOWER), Foe, Colour::Red),
        (Some(BARRACKS), Member(0), Colour::Red),
        (None, Theirs(TOWER), Colour::Green),
    ];
    for (i, (sel, on, colour)) in presses.into_iter().enumerate() {
        let start = 100_000 + 10_000 * i as u64;
        let at = match sel {
            Some(sel) => r.pose(&[sel], PEACE, on).1,
            None => r.target(false, ALLY, &[CATAPULT]).1,
        };
        let d = &mut r.set.s.d;
        // The stage's minimap has no picture to draw.
        d.app.world.minimap = None;
        d.app.input.paused = true;
        d.app.input.flash = Default::default();
        (d.app.camera.loc_x, d.app.camera.loc_y) = (at.x as f32, at.y as f32);
        d.tick(start);
        let calm = (d.app.bands_drawn(), d.app.overlay_drawn().1);
        let got = match sel {
            Some(_) => r.right(at),
            None => r.set.pick_at(at).0,
        };
        assert!(got.is_empty(), "{sel:x?} on {on:?} orders nothing");
        for (ms, lit) in FRAMES {
            r.set.s.d.tick(start + ms);
            let a = &mut r.set.s.d.app;
            let (bands, over) = (a.bands_drawn(), a.overlay_drawn().1);
            let what = format!("{sel:x?} on {on:?} at {ms} ms");
            let more = count(&bands, colour).cmp(&count(&calm.0, colour));
            if on == Member(0) {
                assert!(!calm.0.is_empty(), "{what}: the Barracks has a band");
                assert_eq!(bands.is_empty(), !lit && ms < 1500, "{what}: its band");
                assert!(ms < 1500 || bands == calm.0, "{what}: its own is back");
            } else {
                let band = lit && on != Foe;
                assert_eq!(more.is_gt(), band, "{what}: the building's band");
                assert!(band || bands == calm.0, "{what}: nothing but its own");
            }
            let rings = count(&over, colour) > count(&calm.1, colour);
            assert_eq!(rings, lit && on == Foe, "{what}: the unit's circles");
        }
    }
    let _ = std::fs::remove_dir_all(&r.set.s.saves);
}
