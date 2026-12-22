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
}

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
                    Some((a, z)) => format!(
                        "{name} {}/{} {:x?} without {}/{} {:x?}",
                        a.record, a.field, a.bytes, z.record, z.field, z.bytes
                    ),
                    None => format!("{name} {} ranges without {}", a.len(), z.len()),
                });
            }
            out[*k].parted = Some((frame + 1, rows));
            false
        });
    }
    out
}

/// **The army's three** (`patrol`, `form`, `halt`), each on the round's
/// [`soldiers`](super::held_fought::soldiers): a patrol from where they
/// stand to the capital, a formation while they walk it, and a halt.
fn army_orders(s: &sim::Sim, frame: i32, at: i32, capital: sim::Pos) -> Vec<Order> {
    let army: Vec<i16> = super::held_fought::soldiers(s)
        .into_iter()
        .map(|(o, _)| o)
        .collect();
    if army.is_empty() {
        return Vec::new();
    }
    let cmd = match at {
        PATROL_AFTER => Command::Patrol {
            to_x: capital.x,
            to_y: capital.y,
            queued: QUEUE_NEW,
        },
        FORM_AFTER => Command::Form {
            form: FORM,
            rotate: 0,
            queued: i32::from(QUEUE_NEW),
        },
        HALT_AFTER => Command::Halt,
        _ => return Vec::new(),
    };
    let group = Command::Group {
        who: 0,
        objects: army,
    };
    vec![(frame, 0, vec![group, cmd])]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_fought::{WAR_AT_HALF, fought_walk_also};
    use crate::diff::held_out::{ROUND_EVERY, Toggle};
    use crate::diff::held_twenty_seventh::{TWENTY_SEVENTH_HUMANS, TWENTY_SEVENTH_ROUND_LAST};

    /// **The army's three on row 6's war**, the fought game's own lobby.
    #[test]
    fn the_army_s_orders_act() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let dir = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default())
            .join("ron-golden/recordings");
        let Some(p) = crate::testenv::experiment(&dir, "item5245-row006-24000.rcx") else {
            eprintln!("skipping: no row 6 file");
            return;
        };
        let rec = crate::recgame::read(&p.to_string_lossy()).expect("row 6's file");
        let loaded = crate::load::load(&inst).unwrap();
        let human = &TWENTY_SEVENTH_HUMANS[0];
        let o = human.kinded.ordering.first.capital;
        let w = fought_walk_also(
            &loaded,
            &rec,
            human,
            TWENTY_SEVENTH_ROUND_LAST,
            WAR_AT_HALF,
            Toggle::Once,
            |_, _| true,
            |f, s| {
                let at = s.building_by_o(0, o).map(|b| s.buildings[b].pos);
                at.map_or_else(Vec::new, |c| army_orders(s, f, f % ROUND_EVERY, c))
            },
        );
        let kinds = ["patrol", "form", "halt"];
        let got = effects(&inst, &loaded, &rec, &w.orders, &kinds, 24_000);
        for e in &got {
            eprintln!("ORDER EFFECT {e:?}");
        }
        assert_eq!(got.len(), kinds.len(), "every kind is carried");
        assert!(got.iter().all(|e| e.parted.is_some()), "every kind acts");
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
                let dip: Vec<i32> = (0..t.len()).map(|p| p as u8).map(|p| if s.is_enemy(0, p) { 0 } else { 1 + i32::from(s.is_ally(0, p)) }).collect();
                let mut held = std::collections::BTreeMap::new();
                for u in s.units.iter().filter(|u| u.owner == 0 && u.alive()) {
                    if let Some(t) = u.ty {
                        *held.entry(s.tables.unit_types[t].type_index).or_insert(0) += 1;
                    }
                }
                for b in s.buildings.iter().filter(|b| b.owner == 0 && b.alive) {
                    if let Some(t) = b.ty {
                        *held.entry(t as i32 + crate::load::BASE_BUILDTYPES).or_insert(0) += 1;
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
