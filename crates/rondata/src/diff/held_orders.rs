//! **The human who gives every order** (item 5522; `docs/RECGAME.md` §215).
//! The scored takes enter 31 of the original's 83 order handlers (§214),
//! and 18 more have a mint in our client, an arm in the stream and no
//! scored game. The rule here is beside
//! [`fought_orders`](super::held_fought::fought_orders): the war's walk,
//! and in its rounds, each on the state its package lands on, the orders
//! no battery's human gives.
//!
//! **An order is counted by its effect in ours**, never by being carried:
//! [`effects`] plays the file's packages and, for each kind, a twin forked
//! ahead of the kind's first package whose packages have that kind's
//! commands taken out, and reads the first state the twelve lines part on.
//! In ours each group arm pushes its own group into the pool (the original
//! does it in `process_group`), so a twin that only dropped the command
//! would part on the push: the command is replaced by one that pushes the
//! same group and orders nothing ([`neutral`]).

use crate::commands::Command;
use crate::recgame::Order;
use sim::cities::build::Ident;
use sim::tech::Preq;

/// The frame of a round the first of these orders is sent on, after the
/// march's [`FIGHT_AFTER`](super::held_fought::FIGHT_AFTER).
const PATROL_AFTER: i32 = 100;
/// The army's `form`, on the patrol's walk.
const FORM_AFTER: i32 = 160;
/// The army's `halt`.
const HALT_AFTER: i32 = 220;

/// `form` 1 with no turn: an option of the formation buttons.
const FORM: i32 = 1;
/// `queued` 2, `QUEUE_NEW`: the unshifted click's.
const QUEUE_NEW: i8 = 2;

/// `TEAM_STYLE`'s place in [`RecGame::options`](crate::recgame::RecGame).
const TEAM_STYLE: usize = 0;

/// **What replaces a kind's command in its twin**: a command of the same
/// group that is pushed and orders nothing. On units an `attack` on object
/// −1, which `Group::action_attack` drops on its `o < 0` gate; on
/// buildings a `buildmask` of no bit. Diplomacy names no group and is
/// replaced by nothing.
fn neutral(cmds: &[Command], k: usize) -> Option<Command> {
    let Command::Group { objects, .. } = cmds[..k].iter().rev().find(|c| c.name() == "group")?
    else {
        return None;
    };
    Some(if *objects.first()? >= sim::units::unit::BUILD_BASE {
        Command::Buildmask { mask: 0, set: 0 }
    } else {
        Command::Attack {
            ox: -1,
            whom: -1,
            ignore: 0,
            queued: 2,
        }
    })
}

/// `o` with every command of `kind` made [`neutral`].
fn without(o: &Order, kind: &str) -> Order {
    let cmds = (0..o.2.len())
        .filter_map(|k| {
            if o.2[k].name() == kind {
                neutral(&o.2, k)
            } else {
                Some(o.2[k].clone())
            }
        })
        .collect();
    (o.0, o.1, cmds)
}

/// One kind's effect: its packages, the first's frame, and the first state
/// its twin parts on with each parted line's first parted record:
/// `(line, record, field, with, without)`.
#[derive(Debug, Clone)]
struct Effect {
    kind: &'static str,
    packages: usize,
    first: i32,
    parted: Option<(i32, Vec<String>)>,
    /// The lines still apart [`LASTING`] frames on.
    lasting: Vec<&'static str>,
}

/// The frames past its first parting a twin is walked on.
const LASTING: i32 = 100;

/// **Each kind's effect on our walk of `orders`' file.**
fn effects(
    inst: &crate::Install,
    loaded: &crate::load::Loaded,
    rec: &crate::recgame::RecGame,
    orders: &[Order],
    kinds: &[&'static str],
    last: i32,
) -> Vec<Effect> {
    use crate::checksum::state;
    let look = crate::artdata::BuildLook::new(inst).with_types(&loaded.build_types);
    let rules = inst.rules().expect("the rules");
    let tribes = inst.tribe_defs(&rules).expect("the tribes");
    let mut built = crate::checksum::playback::recording_start(loaded, rec);
    built.sim.trace.trace_phases = false;
    let mut head = rec.clone();
    head.packages.truncate(1);
    let mut stream = crate::input::Stream::pump(&head);
    let mut out: Vec<Effect> = Vec::new();
    let mut twins: Vec<(usize, crate::diff::Built, crate::input::Stream)> = Vec::new();
    let mut next = 0;
    for frame in 0..=last {
        let here = &orders[next..];
        let here = &here[..here.iter().take_while(|o| o.0 == frame).count()];
        next += here.len();
        for &kind in kinds {
            let n = |os: &[Order]| {
                os.iter()
                    .filter(|o| o.2.iter().any(|c| c.name() == kind))
                    .count()
            };
            if n(here) > 0 && out.iter().all(|e| e.kind != kind) {
                twins.push((out.len(), built.clone(), stream.clone()));
                out.push(Effect {
                    kind,
                    packages: n(orders),
                    first: frame,
                    parted: None,
                    lasting: Vec::new(),
                });
            }
        }
        for o in here {
            stream.push(o);
            for (k, _, s) in &mut twins {
                s.push(&without(o, out[*k].kind));
            }
        }
        let done = stream.apply(frame, &mut built);
        for (what, n) in &done.skipped {
            if kinds.iter().any(|k| format!("{what:?}").contains(k)) {
                eprintln!("ORDER SKIPPED {frame}: {what:?} {n}");
            }
        }
        built.sim.command().tick();
        for (_, b, s) in &mut twins {
            s.apply(frame, b);
            b.sim.command().tick();
        }
        if twins.is_empty() {
            continue;
        }
        let ours = state::adlers(&built.sim, &look, &tribes);
        twins.retain(|(k, b, _)| {
            let theirs = state::adlers(&b.sim, &look, &tribes);
            if let Some((f, _)) = out[*k].parted {
                if frame + 1 < f + LASTING {
                    return true;
                }
                out[*k].lasting = (0..12)
                    .filter(|&i| ours[i] != theirs[i])
                    .map(|i| crate::checksum::CHECKSUM_LINES[i].0)
                    .collect();
                return false;
            }
            if ours == theirs {
                return true;
            }
            let mut rows = Vec::new();
            for i in (0..12).filter(|&i| ours[i] != theirs[i]) {
                let name = crate::checksum::CHECKSUM_LINES[i].0;
                let at = |s| {
                    state::line_at(s, &look, &tribes, i)
                        .unwrap_or_default()
                        .ranges
                };
                let (a, z) = (at(&built.sim), at(&b.sim));
                let row = a.iter().zip(&z).find(|(a, z)| a != z);
                rows.push(match row {
                    Some((a, z)) if (a.record, a.field) == (z.record, z.field) => {
                        let at = a.bytes.iter().zip(&z.bytes).position(|(a, z)| a != z);
                        let at = at.unwrap_or_default() & !3;
                        let word = |b: &[u8]| {
                            let mut w = [0; 4];
                            for (w, b) in w.iter_mut().zip(&b[at..]) {
                                *w = *b;
                            }
                            i32::from_le_bytes(w)
                        };
                        format!(
                            "{name} {}/{}+{at:#x} {} without {}",
                            a.record,
                            a.field,
                            word(&a.bytes),
                            word(&z.bytes)
                        )
                    }
                    Some((a, z)) => format!(
                        "{name} {}/{} without {}/{}",
                        a.record, a.field, z.record, z.field
                    ),
                    None => format!("{name} {} ranges without {}", a.len(), z.len()),
                });
            }
            out[*k].parted = Some((frame + 1, rows));
            true
        });
    }
    out
}

/// **The eighteen kinds** (`docs/RECGAME.md` §214.4): minted by our client,
/// with an arm in the stream, and entered by no scored game. `resign`, the
/// nineteenth, is the thirty-eighth battery's.
const KINDS: [&str; 18] = [
    "patrol",
    "form",
    "halt",
    "attack_ground",
    "alarm",
    "recall",
    "trade",
    "launch_patrol",
    "flight",
    "treaty",
    "tribute",
    "accept",
    "demand_tribute",
    "clear_tributes",
    "clear_all",
    "propose_attack",
    "reject",
    "declare",
];

/// The works' order in a round: one building placed or one technology.
const WORKS_AFTER: i32 = 40;
/// The siege's and the planes' trains.
const ARM_AFTER: i32 = 60;
/// A Caravan's route.
const TRADE_AFTER: i32 = 80;
/// The Caravan's `TypeIndex`, the one unit a trade is given to
/// (`Group::action_trade@00701cc0`'s `is(CARAVAN)`).
const CARAVAN: i32 = sim::groups::trade_view::TYPE_CARAVAN;
/// The siege on the ground at the enemy's city.
const GROUND_AFTER: i32 = 300;
/// The Airbase's two.
const LAUNCH_AFTER: i32 = 340;
const FLIGHT_AFTER: i32 = 400;
/// The capital's alarm, every fifth round, and its recall.
const ALARM_AFTER: i32 = 440;
const RECALL_AFTER: i32 = 540;
/// The diplomacy's first order of a round; the rest follow it.
const TALK_AFTER: i32 = 240;

/// The most of one good a round offers, and what it demands.
const GIFT: i32 = 100;
const DEMAND: i32 = 50;
/// `orders` 10, `ATTACK`: a flight on an enemy.
const FLIGHT_ATTACK: i32 = 10;

/// One package of slot 0's.
fn package(frame: i32, objects: Vec<i16>, cmd: Command) -> Vec<Order> {
    if objects.is_empty() {
        return Vec::new();
    }
    vec![(frame, 0, vec![Command::Group { who: 0, objects }, cmd])]
}

/// Whether a building type is a city's.
fn is_city(s: &sim::Sim, t: usize) -> bool {
    let ident = s.tables.build_types[t].ident;
    matches!(ident, Ident::Village | Ident::Town | Ident::Metropolis)
}

/// Slot 0's live, finished buildings of `ident`, by object number.
fn standing(s: &sim::Sim, ident: Ident) -> Vec<i16> {
    let mut v: Vec<i16> = s
        .buildings
        .iter()
        .filter(|b| b.owner == 0 && b.alive && b.active)
        .filter(|b| b.ty.is_some_and(|t| s.tables.build_types[t].ident == ident))
        .map(|b| b.index)
        .collect();
    v.sort_unstable();
    v
}

/// **The works**: the Siege Factory, then the Airbase. The first that does
/// not stand, built or building, is placed as the war's trainer is
/// ([`site_order`](super::held_fought::site_order)) once it is available;
/// until then the first technology on its chain of prerequisites that may
/// be queued is, at slot 0's lowest-numbered building that queues it.
fn works(s: &sim::Sim, frame: i32, capital: sim::Pos, type_index: &[i32]) -> Vec<Order> {
    let tree = &s.tables.tech_tree;
    for ident in [Ident::Factory, Ident::Airbase] {
        let Some(t) = s.tables.build_types.iter().position(|b| b.ident == ident) else {
            continue;
        };
        if s.buildings
            .iter()
            .any(|b| b.owner == 0 && b.alive && b.ty == Some(t))
        {
            continue;
        }
        let Some(id) = s.tables.build_types[t].tree else {
            continue;
        };
        if s.type_avail(0, id) == sim::tech::AVAILABLE {
            let ti = t as i32 + crate::load::BASE_BUILDTYPES;
            return super::held_fought::site_order(s, frame, capital, ti)
                .into_iter()
                .collect();
        }
        let (mut next, mut seen) = (vec![id], vec![id]);
        while let Some(at) = next.pop() {
            for i in 0..3 {
                let Preq::Of(q) = tree.get_preq(&s.tables.setup, Some(&s.tech[0]), at, i) else {
                    continue;
                };
                if seen.contains(&q) || tree.has_tech(&s.tables.setup, &s.tech[0], q) {
                    continue;
                }
                seen.push(q);
                next.push(q);
                if s.type_avail(0, q) != sim::tech::AVAILABLE || s.researching(0, q) {
                    continue;
                }
                let hall = s
                    .buildings
                    .iter()
                    .filter(|b| b.owner == 0 && b.alive && b.active)
                    .filter(|b| {
                        b.ty.and_then(|t| s.tables.build_types[t].tree)
                            .is_some_and(|here| tree.queue_here(here, q))
                    })
                    .map(|b| b.index)
                    .min();
                if let Some(hall) = hall {
                    let unit = type_index[q];
                    return package(frame, vec![hall], Command::QueueUp { unit, num: 1 });
                }
            }
        }
    }
    Vec::new()
}

/// **The siege's and the planes' trains**: one of the types each standing
/// works queues, the `r`-th by `TypeIndex`, wrapping; a second Caravan is
/// the building human's own.
fn arms(s: &sim::Sim, frame: i32, r: usize) -> Vec<Order> {
    use sim::territory::attrition::Domain;
    let tree = &s.tables.tech_tree;
    let mut out = Vec::new();
    for (k, (ident, domain)) in [
        (Ident::Factory, Domain::Land),
        (Ident::Airbase, Domain::Air),
    ]
    .into_iter()
    .enumerate()
    {
        let Some(&hall) = standing(s, ident).first() else {
            continue;
        };
        let here = s.tables.build_types.iter().find(|b| b.ident == ident);
        let Some(here) = here.and_then(|b| b.tree) else {
            continue;
        };
        let mut can: Vec<i32> = s
            .tables
            .unit_types
            .iter()
            .filter(|t| t.kind.domain == domain && t.combat.attack > 0)
            .filter(|t| {
                t.tree.is_some_and(|id| {
                    s.type_avail(0, id) == sim::tech::AVAILABLE && tree.queue_here(here, id)
                })
            })
            .map(|t| t.type_index)
            .collect();
        can.sort_unstable();
        if !can.is_empty() {
            let unit = can[r % can.len()];
            let at = frame + 2 * k as i32;
            out.extend(package(at, vec![hall], Command::QueueUp { unit, num: 2 }));
        }
    }
    out
}

/// **A round's talk**, by the round's place in a cycle of four, one order
/// a frame from [`TALK_AFTER`] on. `foe` is the lowest slot at war with
/// slot 0, `ally` its lowest ally, `calm` the lowest slot at peace, each
/// undefeated.
///
/// 1. Peace asked of the foe with a gift, and accepted: `accept` on one's
///    own proposal is its commit, the window's Propose.
/// 2. A good demanded of the calm slot and the tributes cleared, then an
///    alliance asked of it and everything cleared.
/// 3. The ally asked to attack the foe, and committed; then peace asked of
///    the foe, committed and withdrawn (`reject`).
/// 4. War declared on the calm slot, while another is at peace.
fn talk(s: &sim::Sim, frame: i32, r: i32, step: i32) -> Vec<Order> {
    let slots: Vec<i32> = (1..s.leaders.defeated.len())
        .filter(|&p| !s.leaders.defeated[p])
        .map(|p| p as i32)
        .collect();
    let foes = |p: &&i32| s.is_enemy(0, **p as u8);
    let allies = |p: &&i32| s.is_ally(0, **p as u8);
    let foe = slots.iter().find(foes).copied();
    let ally = slots.iter().find(allies).copied();
    let calm: Vec<i32> = slots
        .iter()
        .filter(|p| !foes(p) && !allies(p))
        .copied()
        .collect();
    let peace = calm.first().copied();
    let who = 0;
    let cmd = match (r % 4, step) {
        (0, 0) => foe.map(|whom| Command::Treaty {
            who,
            whom,
            treaty: 1,
        }),
        (0, 1) => {
            let stock = &s.economy.ledgers[0].bucket[..4];
            let good = (0..4).max_by_key(|&g| (stock[g], -(g as i32))).unwrap_or(0);
            let amount = stock[good].min(GIFT);
            foe.filter(|_| amount > 0).map(|whom| Command::Tribute {
                who,
                whom,
                good: good as i32,
                amount,
            })
        }
        (0, 2) => foe.map(|whom| Command::Accept { who, whom }),
        (1, 0) => peace.map(|whom| Command::DemandTribute {
            who,
            whom,
            good: 0,
            amount: DEMAND,
        }),
        (1, 1) => peace.map(|whom| Command::ClearTributes { who, whom }),
        (1, 2) => peace.map(|whom| Command::Treaty {
            who,
            whom,
            treaty: 2,
        }),
        (1, 3) => peace.map(|whom| Command::ClearAll { who, whom }),
        (2, 0) => ally.zip(foe).map(|(whom, whose)| Command::ProposeAttack {
            who,
            whom,
            whose,
            onoff: 1,
        }),
        (2, 1) => ally.zip(foe).map(|(whom, _)| Command::Accept { who, whom }),
        (2, 2) => foe.map(|whom| Command::Treaty {
            who,
            whom,
            treaty: 1,
        }),
        (2, 3) => foe.map(|whom| Command::Accept { who, whom }),
        (2, 4) => foe.map(|whom| Command::Reject { who, whom }),
        (3, 0) if calm.len() > 1 => peace.map(|whom| Command::Declare {
            who,
            whom,
            treaty: 0,
        }),
        _ => None,
    };
    cmd.map(|c| (frame, 0, vec![c])).into_iter().collect()
}

/// **What the human who gives every order sends on `frame`**, read off the
/// state the package lands on; `capital` is slot 0's first capital's
/// object, `type_index` the tree ids' `TypeIndex`es.
fn every_order(s: &sim::Sim, frame: i32, capital: i16, type_index: &[i32]) -> Vec<Order> {
    use super::held_fought::{nearest_enemy_city, soldiers};
    use super::held_out::ROUND_EVERY;
    let (r, at) = (frame / ROUND_EVERY, frame % ROUND_EVERY);
    let Some(home) = s.building_by_o(0, capital).map(|b| s.buildings[b].pos) else {
        return Vec::new();
    };
    if r == 0 {
        return Vec::new();
    }
    let army = || soldiers(s).into_iter().map(|(o, _)| o).collect::<Vec<_>>();
    let foe = nearest_enemy_city(s, home);
    match at {
        WORKS_AFTER => works(s, frame, home, type_index),
        ARM_AFTER => arms(s, frame, r as usize),
        TRADE_AFTER => {
            let caravan = s
                .units
                .iter()
                .filter(|u| u.owner == 0 && u.alive() && u.inside.is_none())
                .filter(|u| {
                    u.ty.is_some_and(|t| s.tables.unit_types[t].type_index == CARAVAN)
                })
                .map(|u| u.index)
                .min();
            let near = (0, capital);
            let ends = |mine: bool| {
                s.buildings
                    .iter()
                    .filter(move |b| b.alive && (b.owner == 0) == mine && s.is_ally(0, b.owner))
                    .filter(move |b| (b.owner, b.index) != near)
                    .filter(|b| b.city.is_some() && b.ty.is_some_and(|t| is_city(s, t)))
                    .map(|b| Some((b.owner, b.index)))
            };
            let far = ends(true)
                .chain(ends(false))
                .chain([None])
                .find(|&far| !s.verify_trade(0, near, far));
            let Some(far) = far else {
                return Vec::new();
            };
            let route = Command::Trade {
                ox: i32::from(capital),
                whom: 0,
                oxx: far.map_or(-1, |(_, o)| i32::from(o)),
                whose: far.map_or(-1, |(p, _)| i32::from(p)),
                queued: i32::from(QUEUE_NEW),
            };
            package(frame, caravan.into_iter().collect(), route)
        }
        PATROL_AFTER => {
            let (to_x, to_y, queued) = (home.x, home.y, QUEUE_NEW);
            package(frame, army(), Command::Patrol { to_x, to_y, queued })
        }
        FORM_AFTER => {
            let (form, rotate, queued) = (FORM, 0, i32::from(QUEUE_NEW));
            package(
                frame,
                army(),
                Command::Form {
                    form,
                    rotate,
                    queued,
                },
            )
        }
        HALT_AFTER => package(frame, army(), Command::Halt),
        GROUND_AFTER => {
            let siege = s
                .units
                .iter()
                .enumerate()
                .filter(|(_, u)| u.owner == 0 && u.alive() && u.inside.is_none())
                .filter(|(_, u)| {
                    u.ty.is_some_and(|t| super::held_fought::is_soldier(&s.tables.unit_types[t]))
                })
                .filter(|&(k, _)| s.can_attack_ground(k))
                .map(|(_, u)| u.index)
                .collect();
            foe.map_or_else(Vec::new, |p| {
                let (to_x, to_y, queued) = (p.x, p.y, QUEUE_NEW);
                package(frame, siege, Command::AttackGround { to_x, to_y, queued })
            })
        }
        LAUNCH_AFTER => foe.map_or_else(Vec::new, |p| {
            let launch = Command::LaunchPatrol {
                to_x: p.x,
                to_y: p.y,
                queued: i32::from(QUEUE_NEW),
                shift: 0,
                ctrl: 0,
                alt: 0,
            };
            package(frame, standing(s, Ident::Airbase), launch)
        }),
        FLIGHT_AFTER => {
            let target = foe.and_then(|p| {
                s.buildings
                    .iter()
                    .find(|b| b.alive && b.pos == p && s.is_enemy(0, b.owner))
            });
            target.map_or_else(Vec::new, |b| {
                let flight = Command::Flight {
                    ox: i32::from(b.index),
                    whom: i32::from(b.owner),
                    shift: 0,
                    ctrl: 0,
                    alt: 0,
                    orders: FLIGHT_ATTACK,
                };
                package(frame, standing(s, Ident::Airbase), flight)
            })
        }
        ALARM_AFTER if r % 5 == 0 => package(frame, vec![capital], Command::Alarm),
        RECALL_AFTER if r % 5 == 0 => package(frame, vec![capital], Command::Recall),
        _ if (TALK_AFTER..TALK_AFTER + 10).contains(&at) && at % 2 == 0 => {
            talk(s, frame, r, (at - TALK_AFTER) / 2)
        }
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_fought::{WAR_FROM_START, fought_walk_also};
    use crate::diff::held_out::Toggle;
    use crate::diff::held_twenty_seventh::TWENTY_SEVENTH_ROUND_LAST;

    /// **The draft's lobby**: the thirtieth-odd's row 109 (item 5377), with
    /// its teams open (`TEAM_STYLE` 0), so slot 0 starts allied to slot 2
    /// and at peace with the rest.
    fn draft() -> Option<crate::recgame::RecGame> {
        let dir = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default())
            .join("ron-golden/recordings");
        let p = crate::testenv::experiment(&dir, "item5377-row109-24000.rcx")?;
        let mut rec = crate::recgame::read(&p.to_string_lossy()).expect("row 109's file");
        rec.options[TEAM_STYLE] = 0;
        Some(rec)
    }

    /// **Every kind acts in ours.**
    #[test]
    fn every_order_acts() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let Some(rec) = draft() else {
            eprintln!("skipping: no row 109 file");
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let built = crate::checksum::playback::recording_start(&loaded, &rec);
        let last = TWENTY_SEVENTH_ROUND_LAST;
        let human = crate::diff::held_out::building_rule(&built, last).expect("the human");
        let capital = human.kinded.ordering.first.capital;
        let ti = built.type_index.clone();
        let mut held = String::new();
        let w = fought_walk_also(
            &loaded,
            &rec,
            &human,
            last,
            WAR_FROM_START,
            Toggle::Pair,
            |_, _| true,
            |f, s| {
                if f % 3000 == 1 {
                    let n = |i| standing(s, i).len();
                    held += &format!(
                        "HELD {f}: army {} siege {} base {} over {}\n",
                        crate::diff::held_fought::soldiers(s).len(),
                        n(Ident::Factory),
                        n(Ident::Airbase),
                        s.game_over()
                    );
                }
                every_order(s, f, capital, &ti)
            },
        );
        eprint!("{held}");
        for (f, _, c) in w.orders.iter().filter(|o| o.0 % 600 == WORKS_AFTER) {
            eprintln!("WORKS {f} {:?}", c.last());
        }
        let got = effects(&inst, &loaded, &rec, &w.orders, &KINDS, 24_000);
        for kind in KINDS {
            match got.iter().find(|e| e.kind == kind) {
                Some(e) => eprintln!("ORDER EFFECT {e:?}"),
                None => eprintln!("ORDER EFFECT {kind}: not carried"),
            }
        }
        eprintln!("OVER {:?}", w.over);
        assert_eq!(
            got.iter().filter(|e| e.parted.is_some()).count(),
            KINDS.len(),
            "every kind acts"
        );
    }

    /// A probe, not a pin: every filed recording's lobby, and with
    /// `RON_ORDERS_WALK=<part of a name>` each computer's standing proposal
    /// to slot 0 on the file's own walk.
    #[test]
    fn probe_the_lobbies() {
        let Ok(want) = std::env::var("RON_ORDERS_WALK") else {
            return;
        };
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let dir = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default())
            .join("ron-golden/recordings");
        let mut names: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|n| n.ends_with("-24000.rcx"))
            .collect();
        names.sort();
        let loaded = crate::load::load(&inst).unwrap();
        let mut walks = Vec::new();
        for n in names {
            let Ok(rec) = crate::recgame::read(&dir.join(&n).to_string_lossy()) else {
                continue;
            };
            if want.is_empty() {
                let (info, players) = crate::diff::sample::header_lobby(&rec);
                eprintln!("LOBBY {n} {info:?} {}", players.len());
                continue;
            }
            for w in want.split(',') {
                let (w, style) = w.split_once('@').unwrap_or((w, "1"));
                if n.starts_with(w) {
                    let mut rec = rec.clone();
                    rec.options[TEAM_STYLE] = style.parse().unwrap();
                    walks.push((format!("{}@{style}", &n[4..15]), rec));
                }
            }
        }
        std::thread::scope(|scope| {
            for (n, rec) in &walks {
                let loaded = &loaded;
                scope.spawn(move || walk(loaded, n, rec));
            }
        });
    }

    fn walk(loaded: &crate::load::Loaded, n: &str, rec: &crate::recgame::RecGame) {
        let mut built = crate::checksum::playback::recording_start(loaded, rec);
        let mut stream = crate::input::Stream::pump(rec);
        let mut last = String::new();
        for f in 0..=20_000 {
            let s = &built.sim;
            let t = &s.leaders.tribute;
            let now: String = (1..t.len())
                .filter(|&p| t[p].dip[0].agree == 1)
                .map(|p| format!(" {p}: {:?}", t[p].dip[0]))
                .collect();
            if now != last {
                eprintln!("PROPOSAL {n} {f}{now}");
                last = now;
            }
            if f % 6000 == 1 {
                let dip: Vec<i32> = (0..t.len())
                    .map(|p| p as u8)
                    .map(|p| {
                        if s.is_enemy(0, p) {
                            0
                        } else {
                            1 + i32::from(s.is_ally(0, p))
                        }
                    })
                    .collect();
                let mut held = std::collections::BTreeMap::new();
                for u in s.units.iter().filter(|u| u.owner == 0 && u.alive()) {
                    if let Some(t) = u.ty {
                        *held.entry(s.tables.unit_types[t].type_index).or_insert(0) += 1;
                    }
                }
                for b in s.buildings.iter().filter(|b| b.owner == 0 && b.alive) {
                    if let Some(t) = b.ty {
                        *held
                            .entry(t as i32 + crate::load::BASE_BUILDTYPES)
                            .or_insert(0) += 1;
                    }
                }
                eprintln!("HELD {n} {f} diplos {dip:?} {held:?}");
            }
            if s.game_over() {
                eprintln!("OVER {n} {f}");
                break;
            }
            stream.apply(f, &mut built);
            built.sim.command().tick();
        }
    }
}
