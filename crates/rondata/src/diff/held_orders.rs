//! **The human who gives every order** (item 5522; `docs/RECGAME.md` §215).
//! At its booking the scored takes entered 31 of the original's 83 order
//! handlers (§214), and 18 more had a mint in our client, an arm in the
//! stream and no scored game. The rule here is beside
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
pub(super) struct Effect {
    pub(super) kind: &'static str,
    pub(super) packages: usize,
    pub(super) first: i32,
    pub(super) parted: Option<(i32, Vec<String>)>,
    /// The lines still apart [`LASTING`] frames on.
    pub(super) lasting: Vec<&'static str>,
    /// The arms its packages enter ([`arm`]), each with its count, in the
    /// order they are first entered.
    pub(super) arms: Vec<(&'static str, usize)>,
    /// The packages of this kind the stream delivered nothing of.
    pub(super) skipped: usize,
    /// The frames of the `siege_attack`s whose group holds an MLRS
    /// ([`MLRS`]), which walks in ours (parked 5563a).
    pub(super) mlrs: Vec<i32>,
}

/// The MLRS's `TypeIndex`.
const MLRS: i32 = 273;

/// The frames past its first parting a twin is walked on.
const LASTING: i32 = 100;

/// **The arm the last of `cmds` enters**, read off what it did: `was` is
/// the state it lands on and `is` the state it leaves, ahead of the tick. A kind that parts a state by another arm than the one it was
/// sent for acts all the same, so the parting's frame cannot tell (the
/// file's nine `reject`s, item 5529).
fn arm(was: &sim::Sim, is: &sim::Sim, cmds: &[Command]) -> &'static str {
    use sim::orders::Body;
    let deal = |s: &sim::Sim, a: i32, b: i32| s.leaders.tribute[a as usize].dip[b as usize];
    let view =
        |s: &sim::Sim, a: i32, b: i32| (s.is_enemy(a as u8, b as u8), s.is_ally(a as u8, b as u8));
    let empty = sim::leaders::tribute::Diplomacy::default();
    let (cmd, before) = cmds.split_last().expect("a command");
    let objects = before.iter().rev().find_map(|c| match c {
        Command::Group { objects, .. } => Some(objects.as_slice()),
        _ => None,
    });
    let members = |s: &sim::Sim| -> Vec<usize> {
        let named = |i: i16| objects.is_some_and(|l| l.contains(&i));
        (0..s.units.len())
            .filter(|&u| s.units[u].owner == 0 && s.units[u].alive() && named(s.units[u].index))
            .collect()
    };
    // A plane among a group's members sends the call to its air arm
    // (`action_patrol@007030c0`'s `count(COUNT_DOMAIN, 4)`), and a halt and
    // a form pass it by.
    let planes = members(is).iter().any(|&u| is.is_plane(u));
    let walkers = || {
        members(is)
            .into_iter()
            .filter(|&u| !is.is_plane(u))
            .collect::<Vec<_>>()
    };
    let given = |f: fn(&Body) -> bool| {
        members(is)
            .iter()
            .filter_map(|&u| is.current_order(u))
            .any(|o| f(&o.body))
    };
    // The planes of the named Airbases that hold an order they did not.
    let sent = |f: fn(&Body) -> bool| {
        let base = |s: &sim::Sim, u: usize| {
            s.units[u].inside.is_some_and(|b| {
                let b = &s.buildings[b];
                b.owner == 0 && objects.is_some_and(|l| l.contains(&b.index))
            })
        };
        let holds = |s: &sim::Sim, u: usize| s.units[u].orders.iter().any(|o| f(&o.body));
        (0..was.units.len()).any(|u| base(was, u) && !holds(was, u) && holds(is, u))
    };
    match *cmd {
        Command::Treaty { who, whom, treaty } => match deal(is, who, whom).treaty == treaty {
            true => "asked",
            false => "dropped",
        },
        Command::Tribute { who, whom, .. } | Command::DemandTribute { who, whom, .. } => {
            match deal(is, who, whom).offers == deal(was, who, whom).offers {
                true => "a purse too short",
                false => "offered",
            }
        }
        Command::ProposeAttack {
            who, whom, whose, ..
        } => match deal(is, who, whom).attacks[whose as usize] {
            1 => "asked",
            _ => "dropped",
        },
        Command::ClearTributes { who, whom } | Command::ClearAll { who, whom } => {
            let (d, e) = (deal(was, who, whom), deal(is, who, whom));
            match (d.offers == empty.offers, d == empty, e == empty) {
                (_, true, _) => "nothing to clear",
                (_, false, true) => "the record cleared",
                (false, false, false) => "the offers cleared",
                (true, false, false) => "no offer to clear",
            }
        }
        Command::Accept { who, whom } => {
            let (d, e) = (deal(was, who, whom), deal(is, who, whom));
            match (d.agree, e.agree) {
                _ if view(was, who, whom) != view(is, who, whom) => "the deal made",
                (1, 1) => "committed before",
                (_, 1) => "committed",
                _ if e == empty && d != empty => "both records cleared",
                _ => "refused",
            }
        }
        // `process_reject@00946e90`: `action_respond` with 0 on a committed
        // record, whose treaty stands, and with 2 on any other.
        Command::Reject { who, whom } => {
            let (d, e) = (deal(was, who, whom), deal(is, who, whom));
            match (d.agree, e.agree, e == empty) {
                (1, 0, false) => "withdrawn, code 0",
                (1, ..) => "a commit not withdrawn",
                (_, _, true) if d == empty => "refused, code 2, no proposal",
                (_, _, true) => "refused, code 2",
                _ => "not refused",
            }
        }
        Command::Declare { who, whom, .. } => match (view(was, who, whom), view(is, who, whom)) {
            ((false, _), (true, _)) => "war",
            ((_, true), (false, false)) => "an alliance ended",
            _ => "refused",
        },
        Command::Patrol { .. } => match (planes, given(|b| matches!(b, Body::Patrol(_)))) {
            (true, _) => "the air arm",
            (false, true) => "a patrol given",
            (false, false) => "nobody ordered",
        },
        Command::AttackGround { .. } => match (
            given(|b| matches!(b, Body::AttackGround(_))),
            given(|b| matches!(b, Body::AirAttackGround(_))),
        ) {
            (true, _) => "the ground arm",
            (_, true) => "the air arm",
            _ => "nobody ordered",
        },
        Command::Trade { .. } => match given(|b| matches!(b, Body::Trade(_))) {
            true => "a route given",
            false => "nobody ordered",
        },
        Command::Form { form, .. } => {
            let formed = |&u: &usize| i32::from(is.units[u].form) == form;
            match (
                walkers().iter().all(formed),
                given(|b| matches!(b, Body::Patrol(_))),
            ) {
                (true, true) => "formed, the patrol kept",
                (true, false) => "formed",
                _ => "not formed",
            }
        }
        Command::Halt => match walkers().iter().all(|&u| is.is_idle(u)) {
            true => "every order dropped",
            false => "an order kept",
        },
        Command::Alarm | Command::Recall => {
            let city = |s: &sim::Sim| {
                let b = s.building_by_o(0, *objects?.first()?)?;
                Some((b, s.cities.cities[s.buildings[b].city?].alarm))
            };
            let inside = |s: &sim::Sim, b: usize| {
                let within = |u: &&sim::Unit| u.alive() && u.inside == Some(b);
                s.units.iter().filter(within).count()
            };
            match (cmd, city(was), city(is)) {
                (Command::Alarm, Some((_, false)), Some((_, true))) => "the bell",
                (Command::Alarm, Some((_, true)), Some((_, false))) => "the all-clear",
                (Command::Recall, Some((b, _)), _) if inside(is, b) < inside(was, b) => {
                    "the garrison out"
                }
                (Command::Recall, Some(_), _) => "the rally cleared",
                _ => "no city",
            }
        }
        Command::LaunchPatrol { .. } => match sent(|b| matches!(b, Body::AirPatrol(_))) {
            true => "a plane sent",
            false => "no plane ready",
        },
        Command::Flight { .. } => match sent(|b| matches!(b, Body::Strafe(_))) {
            true => "a plane sent",
            false => "no plane ready",
        },
        Command::ChatSet { .. } => {
            let words = |s: &sim::Sim| (0..8u8).map(|k| s.chat_status(0, k)).collect::<Vec<_>>();
            match words(was) == words(is) {
                true => "the statuses as they stood",
                false => "a status changed",
            }
        }
        // `Leader::action_ping@006d18a0` writes the hold on the one army an
        // ally sends.
        Command::Ping { .. } => {
            let held = |s: &sim::Sim| -> Vec<i32> {
                let all = s.ai.armies.iter().flat_map(|a| &a.list);
                all.map(|a| a.human_frame).collect()
            };
            match held(was) == held(is) {
                true => "nobody sent",
                false => "an ally's army sent",
            }
        }
        Command::EjectAll { .. } => {
            let out = |b: &sim::Building| {
                b.owner == 0
                    && objects.is_some_and(|l| l.contains(&b.index))
                    && b.eject_pending
                    && !b.garrison.is_empty()
            };
            match is.buildings.iter().any(out) {
                true => "the garrison sent out",
                false => "nobody inside",
            }
        }
        Command::Scramble => match sent(|b| matches!(b, Body::AirPatrol(_))) {
            true => "a plane sent",
            false => "no plane ready",
        },
        Command::StopSpell => match casters(is).len() < casters(was).len() {
            true => "a cast stopped",
            false => "no cast stopped",
        },
        // Any order, not the head: a siege engine packs ahead of its attack.
        Command::SiegeAttack { .. } => {
            let laid = |siege: bool, f: fn(&Body) -> bool| {
                members(is)
                    .iter()
                    .filter(|&&u| is.is_siege_unit(u) == siege)
                    .any(|&u| is.units[u].orders.iter().any(|o| f(&o.body)))
            };
            match (
                laid(true, |b| matches!(b, Body::Attack(_))),
                laid(false, |b| matches!(b, Body::Guard(_))),
                laid(false, |b| matches!(b, Body::Attack(_))),
                laid(true, |b| matches!(b, Body::Move(_))),
            ) {
                (true, true, ..) => "the siege attacks, the rest guards",
                (false, true, _, true) => "the siege walks up, the rest guards",
                (_, false, true, _) => "the whole group attacks",
                (true, ..) => "the siege attacks alone",
                _ => "nobody ordered",
            }
        }
        _ => "no arm read",
    }
}

/// **Each kind's effect on our walk of `orders`' file**, and whether the
/// game is over at its end. With `twinned` false no twin is forked, and an
/// effect holds its arms alone.
pub(super) fn effects(
    inst: &crate::Install,
    loaded: &crate::load::Loaded,
    rec: &crate::recgame::RecGame,
    orders: &[Order],
    kinds: &[&'static str],
    last: i32,
    twinned: bool,
) -> (Vec<Effect>, bool) {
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
                if twinned {
                    twins.push((out.len(), built.clone(), stream.clone()));
                }
                out.push(Effect {
                    kind,
                    packages: n(orders),
                    first: frame,
                    parted: None,
                    lasting: Vec::new(),
                    arms: Vec::new(),
                    skipped: 0,
                    mlrs: Vec::new(),
                });
            }
        }
        let ahead = stream.clone();
        for o in here {
            stream.push(o);
            for (k, _, s) in &mut twins {
                s.push(&without(o, out[*k].kind));
            }
        }
        // Each named command's arm, on the state the commands ahead of it
        // leave: an `accept` and the `reject` behind it share a package.
        let mut at = Vec::new();
        for (p, o) in here.iter().enumerate() {
            for k in (0..o.2.len()).filter(|&k| kinds.contains(&o.2[k].name())) {
                let upto = |n: usize| {
                    let (mut b, mut s) = (built.clone(), ahead.clone());
                    here[..p].iter().for_each(|o| s.push(o));
                    s.push(&(o.0, o.1, o.2[..n].to_vec()));
                    s.apply(frame, &mut b);
                    b.sim.clone()
                };
                at.push((o.2[k].name(), arm(&upto(k), &upto(k + 1), &o.2[..=k])));
            }
        }
        for o in here {
            let [Command::Group { objects, .. }, Command::SiegeAttack { .. }] = o.2.as_slice()
            else {
                continue;
            };
            let s = &built.sim;
            let holds = s.units.iter().any(|u| {
                let ty = u.ty.map(|t| s.tables.unit_types[t].type_index);
                u.owner == 0 && u.alive() && objects.contains(&u.index) && ty == Some(MLRS)
            });
            if let Some(e) = out.iter_mut().find(|e| holds && e.kind == "siege_attack") {
                e.mlrs.push(frame);
            }
        }
        let done = stream.apply(frame, &mut built);
        for (kind, at) in at {
            let e = out.iter_mut().find(|e| e.kind == kind).expect("a twin");
            match e.arms.iter_mut().find(|a| a.0 == at) {
                Some(a) => a.1 += 1,
                None => e.arms.push((at, 1)),
            }
        }
        for ((name, _), n) in &done.skipped {
            if let Some(e) = out.iter_mut().find(|e| e.kind == *name) {
                e.skipped += n;
            }
        }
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
    (out, built.sim.game_over())
}

/// **The eighteen kinds** (`docs/RECGAME.md` §214.4): minted by our client,
/// with an arm in the stream, and entered by no scored game. `resign`, the
/// nineteenth, is the thirty-eighth battery's.
pub(super) const KINDS: [&str; 18] = [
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

/// **The six kinds of item 5530** (`docs/RECGAME.md` §214.6), which the
/// next mint carries beside [`KINDS`]. A list of their own: the two filed
/// files hold none of them, and their pins are [`KINDS`]' rows.
pub(super) const SIX: [&str; 6] = [
    "chat_set",
    "ping",
    "eject_all",
    "scramble",
    "stop_spell",
    "siege_attack",
];

/// The works' order in a round: one building placed or one technology.
const WORKS_AFTER: i32 = 40;
/// The siege's and the planes' trains.
const ARM_AFTER: i32 = 60;
/// The first frame of a round a Caravan's route may be sent on.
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
/// The third round's second `reject`, the frame after its first.
const REJECT_AFTER: i32 = TALK_AFTER + 7;

/// The most of one good a round offers, and what it demands.
const GIFT: i32 = 100;
const DEMAND: i32 = 50;
/// `orders` 10, `ATTACK`: a flight on an enemy.
const FLIGHT_ATTACK: i32 = 10;

/// Every other round's `scramble`, ahead of the launch.
const SCRAMBLE_AFTER: i32 = 320;
/// The word of the calm slot's `chat_status`, cycled a round.
const CHAT_SET_AFTER: i32 = 420;
/// The line that asks the allies for help, and the ping behind it.
const HELP_AFTER: i32 = 460;
const PING_AFTER: i32 = 470;
/// A craft cast, and stopped before it is done.
const SPELL_AFTER: i32 = 480;
const STOP_AFTER: i32 = 482;
/// The garrison sent out, 60 frames behind the alarm that filled it.
const EJECT_AFTER: i32 = 500;
/// The army with its siege on the enemy's city.
const SIEGE_AFTER: i32 = 560;

/// The research of World Government's chain ([`govern`]): the first of its
/// frames in a round and the step between them, each left free by the rest.
const GOVERN_AFTER: i32 = 130;
const GOVERN_EVERY: i32 = 150;

/// **What a lobby sets of the rule**: each is an order the thirty-ninth's
/// human never gives, and with the default the rule is the thirty-ninth's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Asks {
    /// The first round the lowest ally may be broken with in
    /// ([`break_with_ally`], item 5594).
    pub(crate) breaks: Option<i32>,
    /// The first round World Government is researched toward in ([`govern`],
    /// item 5622).
    pub(crate) governs: Option<i32>,
}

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

/// The first technology on `id`'s chain of prerequisites that may be
/// queued, at slot 0's lowest-numbered building that queues it.
fn research(s: &sim::Sim, frame: i32, id: usize, type_index: &[i32]) -> Vec<Order> {
    let tree = &s.tables.tech_tree;
    let held = |q| tree.has_tech(&s.tables.setup, &s.tech[0], q);
    let (mut next, mut seen) = (vec![id], vec![id]);
    while let Some(at) = next.pop() {
        if at != id && held(at) {
            continue;
        }
        let hall = s
            .buildings
            .iter()
            .filter(|b| b.owner == 0 && b.alive && b.active)
            .filter(|b| {
                b.ty.and_then(|t| s.tables.build_types[t].tree)
                    .is_some_and(|here| tree.queue_here(here, at))
            })
            .map(|b| b.index)
            .min();
        if let Some(hall) = hall
            && s.type_avail(0, at) == sim::tech::AVAILABLE
            && !s.researching(0, at)
        {
            let unit = type_index[at];
            return package(frame, vec![hall], Command::QueueUp { unit, num: 1 });
        }
        // A last technology's own cells are not read: it asks for five others
        // (`LeaderData::has_preq`, `Kind::Final`).
        let asks: Vec<usize> = if tree.kind(at) == sim::tech::Kind::Final {
            tree.roles.final_needs.to_vec()
        } else {
            (0..3)
                .filter_map(
                    |i| match tree.get_preq(&s.tables.setup, Some(&s.tech[0]), at, i) {
                        Preq::Of(q) => Some(q),
                        _ => None,
                    },
                )
                .collect()
        };
        for q in asks {
            if !seen.contains(&q) {
                seen.push(q);
                next.push(q);
            }
        }
    }
    Vec::new()
}

/// **The works**: the technology a trade with an ally asks for
/// (`ally_caravan_preq`), the Factory (the Siege Factory's successor at the
/// draft's age), the Airbase, then a second city. The first that does
/// not stand, built or building, is placed as the war's trainer is
/// ([`site_order`](super::held_fought::site_order)) once it is available;
/// until then the first technology on its chain of prerequisites that may
/// be queued is, at slot 0's lowest-numbered building that queues it.
fn works(s: &sim::Sim, frame: i32, capital: sim::Pos, type_index: &[i32]) -> Vec<Order> {
    let tree = &s.tables.tech_tree;
    if let Some(id) = tree.roles.ally_caravan_preq
        && !tree.has_tech(&s.tables.setup, &s.tech[0], id)
    {
        let order = research(s, frame, id, type_index);
        if !order.is_empty() {
            return order;
        }
    }
    for ident in [Ident::Factory, Ident::Airbase, Ident::Village] {
        let Some(t) = s.tables.build_types.iter().position(|b| b.ident == ident) else {
            continue;
        };
        let same = |x: usize| x == t || ident == Ident::Village && is_city(s, x);
        let stand = s
            .buildings
            .iter()
            .filter(|b| b.owner == 0 && b.alive && b.ty.is_some_and(same))
            .count();
        // A trade wants two ends, so a second city; one of each works.
        if stand > usize::from(ident == Ident::Village) {
            continue;
        }
        let Some(id) = s.tables.build_types[t].tree else {
            continue;
        };
        if s.type_avail(0, id) == sim::tech::AVAILABLE {
            let ti = t as i32 + crate::load::BASE_BUILDTYPES;
            let Some(site) = super::held_fought::site_order(s, frame, capital, ti) else {
                continue;
            };
            return vec![site];
        }
        let order = research(s, frame, id, type_index);
        if !order.is_empty() {
            return order;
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
///    the foe, committed and withdrawn in one package (`accept`, `reject`),
///    and the proposal, which stands, taken back by a second `reject`,
///    [`every_order`]'s.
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
        (2, 3) => {
            let both = |whom| vec![Command::Accept { who, whom }, Command::Reject { who, whom }];
            return foe.map(|whom| (frame, 0, both(whom))).into_iter().collect();
        }
        (3, 0) if calm.len() > 1 => peace.map(|whom| Command::Declare {
            who,
            whom,
            treaty: 0,
        }),
        _ => None,
    };
    cmd.map(|c| (frame, 0, vec![c])).into_iter().collect()
}

/// The step of a war's round (`r % 4 == 3`) the break is sent on, the one
/// behind the war's own.
const BREAK_STEP: i32 = 1;

/// **The alliance ended by an order** (item 5594; `docs/RECGAME.md`
/// §239.1): `declare` with `treaty` 1 on the lowest ally, the window's
/// Declare on an ally (`Options::do_declare_war@007216b0` asks for level 1
/// there, `CANCEL_ALLIANCE`'s price). `breaks` is the first round it may be
/// sent in; it waits for a war's round and for the purse, as the window
/// does, and is sent until one lands, which `broke_alliance` keeps. The
/// partner is then at peace with slot 0, so a later round's war may name it.
fn break_with_ally(s: &sim::Sim, frame: i32, r: i32, breaks: Option<i32>) -> Vec<Order> {
    let (who, level) = (0, 1);
    let done = s.leaders.declare[0].broke_alliance != [0; 8];
    if done || r % 4 != 3 || breaks.is_none_or(|first| r < first) {
        return Vec::new();
    }
    (1..s.leaders.defeated.len())
        .filter(|&p| !s.leaders.defeated[p] && s.is_ally(0, p as u8))
        .take(1)
        .filter(|&p| s.afford_dow(0, p as u8, level))
        .map(|p| {
            let (whom, treaty) = (p as i32, level);
            (frame, 0, vec![Command::Declare { who, whom, treaty }])
        })
        .collect()
}

/// **World Government researched by an order** (item 5622; `docs/RECGAME.md`
/// §248.1): from the round `governs` on, four times a round, the first
/// technology on its chain of prerequisites that may be queued
/// ([`research`]), until slot 0 holds it. The tech is found by its role,
/// `GLOBAL_GOVERNMENT_BONUS`'s prerequisite, and never by a name.
fn govern(s: &sim::Sim, frame: i32, governs: Option<i32>, type_index: &[i32]) -> Vec<Order> {
    use super::held_out::ROUND_EVERY;
    let (r, at) = (frame / ROUND_EVERY, frame % ROUND_EVERY);
    if at % GOVERN_EVERY != GOVERN_AFTER || governs.is_none_or(|first| r < first) {
        return Vec::new();
    }
    let tree = &s.tables.tech_tree;
    tree.roles
        .global_government_preq
        .filter(|&id| !tree.has_tech(&s.tables.setup, &s.tech[0], id))
        .map_or_else(Vec::new, |id| research(s, frame, id, type_index))
}

/// **A Caravan's route**, on a pair of cities the window would take: from
/// the capital to a second city of slot 0's, then to an ally's. A free
/// Caravan takes an open pair by itself within a few frames, so a pair is
/// asked for on every frame and not on one of a round's (item 5563).
fn route(s: &sim::Sim, frame: i32, capital: i16) -> Vec<Order> {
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

/// **What the human who gives every order sends on `frame`**, read off the
/// state the package lands on; `capital` is slot 0's first capital's
/// object, `type_index` the tree ids' `TypeIndex`es, `asked` the slot the
/// last `accept` named and `traded` the last round a route was sent in, both
/// kept between the calls.
///
/// **A commit is withdrawn in the package that makes it** (item 5529). A
/// computer answers inside the tick the `accept` lands on, so one frame on
/// `agree` is 0 in every round and a `reject` there is `action_respond`'s
/// code 2; a paused person's two clicks, or one package, reach code 0. The
/// second `reject` goes to the slot the first named, whatever has become
/// of it.
fn every_order(
    s: &sim::Sim,
    frame: i32,
    capital: i16,
    type_index: &[i32],
    asked: &mut Option<i32>,
    traded: &mut i32,
    breaks: Option<i32>,
) -> Vec<Order> {
    use super::held_fought::{nearest_enemy_city, soldiers};
    use super::held_out::ROUND_EVERY;
    let (r, at) = (frame / ROUND_EVERY, frame % ROUND_EVERY);
    let Some(home) = s.building_by_o(0, capital).map(|b| s.buildings[b].pos) else {
        return Vec::new();
    };
    if r == 0 {
        return Vec::new();
    }
    if at >= TRADE_AFTER && *traded < r {
        let sent = route(s, frame, capital);
        if !sent.is_empty() {
            *traded = r;
            return sent;
        }
    }
    let army = || soldiers(s).into_iter().map(|(o, _)| o).collect::<Vec<_>>();
    let foe = nearest_enemy_city(s, home);
    match at {
        WORKS_AFTER => works(s, frame, home, type_index),
        ARM_AFTER => arms(s, frame, r as usize),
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
            let step = (at - TALK_AFTER) / 2;
            let mut said = talk(s, frame, r, step);
            if step == BREAK_STEP {
                said.extend(break_with_ally(s, frame, r, breaks));
            }
            for (.., cmds) in &said {
                if let Some(Command::Accept { whom, .. }) = cmds.first() {
                    *asked = Some(*whom);
                }
            }
            said
        }
        REJECT_AFTER if r % 4 == 2 => asked
            .map(|whom| (frame, 0, vec![Command::Reject { who: 0, whom }]))
            .into_iter()
            .collect(),
        _ => Vec::new(),
    }
}

/// Slot 0's units under a To Arms: their head order is the craft.
fn casters(s: &sim::Sim) -> Vec<i16> {
    let arms = |o: &sim::orders::Order| match o.body {
        sim::orders::Body::Cast(c) => c.spell == sim::orders::spell::TO_ARMS,
        _ => false,
    };
    s.units
        .iter()
        .enumerate()
        .filter(|(_, u)| u.owner == 0 && u.alive() && u.on_map)
        .filter(|&(k, _)| s.current_order(k).is_some_and(arms))
        .map(|(_, u)| u.index)
        .collect()
}

/// **What item 5563's human sends beside [`every_order`]'s**: the six
/// kinds of item 5530, each in a round's frames that rule leaves free and
/// only on a state where the order acts.
///
/// - `chat_set`: the word toward the lowest slot at peace or at war, stepped
///   0, 1, 2, 0 a round as the overview's button steps it. Slot 0's own
///   word stays 0, which its ping asks.
/// - `ping`: at the enemy's city the war goes to, ten frames behind the
///   chat line that asks an ally for `HELP`.
/// - `eject_all`: the lowest-numbered building with a garrison, no Airbase.
///   Not in five rounds of fifteen: the garrison sent out clears the bell,
///   and the next `alarm` would never be the all-clear.
/// - `scramble`: the Airbases that hold a full plane, every other round.
/// - `stop_spell`: the lowest-numbered Citizen that may take To Arms, two
///   frames behind the craft, whose job time is 5. It is the untargeted
///   craft two chapters hold against the original (`docs/GOLDEN.md` §48,
///   §49); a siege engine's pack is a cast its own order lays as well.
/// - `siege_attack`: the army with its siege, at the enemy's city.
fn six_orders(s: &sim::Sim, frame: i32, capital: i16) -> Vec<Order> {
    use super::held_fought::{nearest_enemy_city, soldiers};
    use super::held_out::ROUND_EVERY;
    let (r, at) = (frame / ROUND_EVERY, frame % ROUND_EVERY);
    let Some(home) = s.building_by_o(0, capital).map(|b| s.buildings[b].pos) else {
        return Vec::new();
    };
    if r == 0 {
        return Vec::new();
    }
    let live = |p: &usize| !s.leaders.defeated[*p];
    let slots = || (1..s.leaders.defeated.len()).filter(live);
    let foe = || nearest_enemy_city(s, home);
    match at {
        CHAT_SET_AFTER => slots()
            .find(|&p| !s.is_ally(0, p as u8))
            .map(|p| {
                let mut status = [0; 8];
                for (k, w) in status.iter_mut().enumerate() {
                    *w = s.chat_status(0, k as u8) as u8;
                }
                status[p] = (status[p] + 1) % 3;
                (frame, 0, vec![Command::ChatSet { status }])
            })
            .into_iter()
            .collect(),
        HELP_AFTER | PING_AFTER => {
            let Some(p) = foe().filter(|_| slots().any(|p| s.is_ally(0, p as u8))) else {
                return Vec::new();
            };
            let cmd = if at == PING_AFTER {
                Command::Ping { x: p.x, y: p.y }
            } else {
                Command::Chat {
                    bits: -1,
                    taunt: sim::leaders::taunt::TAUNT_HELP,
                    taunt_num: 0,
                    text: "help".into(),
                }
            };
            vec![(frame, 0, vec![cmd])]
        }
        SPELL_AFTER => {
            let spell = sim::orders::spell::TO_ARMS;
            let can = s
                .units
                .iter()
                .enumerate()
                .filter(|(_, u)| u.owner == 0 && u.alive() && u.on_map)
                .filter(|&(k, _)| s.spell_castable(spell, k))
                .map(|(_, u)| u.index)
                .min();
            let (ox, whom, x, y) = (-1, -1, 0, 0);
            let cast = Command::Spell {
                ox,
                whom,
                spell,
                x,
                y,
            };
            package(frame, can.into_iter().collect(), cast)
        }
        STOP_AFTER => package(frame, casters(s), Command::StopSpell),
        EJECT_AFTER if (r / 5) % 3 != 1 => {
            let full = s
                .buildings
                .iter()
                .filter(|b| b.owner == 0 && b.alive && b.active && !b.garrison.is_empty())
                .filter(|b| {
                    b.ty.is_some_and(|t| s.tables.build_types[t].ident != Ident::Airbase)
                })
                .map(|b| b.index)
                .min();
            let eject = Command::EjectAll {
                back_to_work: 0,
                who: -1,
                eject_o: -1,
                eject_who: -1,
            };
            package(frame, full.into_iter().collect(), eject)
        }
        SCRAMBLE_AFTER if r % 2 == 1 => {
            let mut bases = standing(s, Ident::Airbase);
            bases.retain(|&o| {
                let b = s.building_by_o(0, o);
                s.units.iter().enumerate().any(|(k, u)| {
                    u.alive()
                        && u.inside == b
                        && u.mana_burn == 0
                        && s.is_plane(k)
                        && !s.is_missile(k)
                })
            });
            package(frame, bases, Command::Scramble)
        }
        SIEGE_AFTER => {
            let target = foe().and_then(|p| {
                s.buildings
                    .iter()
                    .find(|b| b.alive && b.pos == p && s.is_enemy(0, b.owner))
            });
            let army: Vec<i16> = soldiers(s).into_iter().map(|(o, _)| o).collect();
            let siege = |o: &i16| {
                let named = |u: &sim::Unit| u.owner == 0 && u.alive() && u.index == *o;
                s.units
                    .iter()
                    .position(named)
                    .is_some_and(|u| s.is_siege_unit(u))
            };
            target
                .filter(|_| army.iter().any(siege) && !army.iter().all(siege))
                .map_or_else(Vec::new, |b| {
                    let attack = Command::SiegeAttack {
                        ox: i32::from(b.index),
                        whom: i32::from(b.owner),
                        queued: i32::from(QUEUE_NEW),
                    };
                    package(frame, army.clone(), attack)
                })
        }
        _ => Vec::new(),
    }
}

/// **The rule walked on `rec`'s start** to the round `last`: the building
/// `human`'s orders, the war from its first round, [`every_order`]'s and
/// [`six_orders`]'. It walks on past our own close, since the original may
/// play on. `asks` holds the lobby's own orders.
pub(super) fn orders_walk(
    loaded: &crate::load::Loaded,
    rec: &crate::recgame::RecGame,
    human: &super::held_out::Builds,
    last: i32,
    asks: Asks,
) -> super::held_fought::Fought {
    let type_index = crate::checksum::playback::recording_start(loaded, rec)
        .type_index
        .clone();
    let capital = human.kinded.ordering.first.capital;
    let (mut asked, mut traded) = (None, 0);
    super::held_fought::fought_walk_also(
        loaded,
        rec,
        human,
        last,
        super::held_fought::WAR_FROM_START,
        super::held_out::Toggle::Pair,
        |_, _| true,
        |f, s| {
            let mut o = every_order(s, f, capital, &type_index, &mut asked, &mut traded, asks.breaks);
            o.extend(six_orders(s, f, capital));
            o.extend(govern(s, f, asks.governs, &type_index));
            o
        },
    )
}

/// **The original's games of the rule's two files** (items 5522 and 5529),
/// scored on every checksum by `scores_as_pinned`, so scored takes
/// (`handlers::scored_takes`), and walked for their seams as a battery's
/// rows are (`held_seams::count_orders`).
pub(super) const RULE_RUNS: [usize; 2] = [RULE_FILES[0].0, RULE_FILES[1].0];

/// Each of [`RULE_RUNS`] with its file under `~/ron-golden/recordings`.
pub(super) const RULE_FILES: [(usize, &str); 2] = [
    (2866, "item5522-orders-24000.rcx"),
    (2877, "item5529-orders-24000.rcx"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_twenty_seventh::TWENTY_SEVENTH_ROUND_LAST;

    /// **The draft's lobby**: a declared row's (109, item 5377's file), with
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

    /// **Item 5522's file**, pinned: what the rule sent on the draft at the
    /// mint (the building human's packages and the war's with them, and
    /// their [`war_digest`](crate::diff::held_fought::war_digest)), and each
    /// kind's effect in ours. `trade` parted on 21,081 until item 5537: our
    /// game parts from the mint's before the first trade.
    ///
    /// **None of its nine `reject`s withdraws a commit** (item 5529): each
    /// lands with `agree` 0, three of them on a proposal whose commit is
    /// gone and six on a slot nothing was asked of.
    const FIRST: Filed = Filed {
        name: FILE,
        sent: (802, 0x5e3d41d2455b038c),
        acts: [
            (
                "patrol",
                35,
                2500,
                2501,
                &[("a patrol given", 7), ("the air arm", 28)],
            ),
            (
                "form",
                35,
                2560,
                2561,
                &[
                    ("formed, the patrol kept", 6),
                    ("formed", 4),
                    ("not formed", 25),
                ],
            ),
            (
                "halt",
                35,
                2620,
                2621,
                &[("every order dropped", 30), ("an order kept", 5)],
            ),
            (
                "attack_ground",
                36,
                2100,
                2101,
                &[("the ground arm", 32), ("nobody ordered", 4)],
            ),
            (
                "alarm",
                7,
                3440,
                3441,
                &[("the bell", 4), ("the all-clear", 3)],
            ),
            ("recall", 7, 3540, 3541, &[("the rally cleared", 7)]),
            (
                "trade",
                4,
                21080,
                21681,
                &[("nobody ordered", 3), ("a route given", 1)],
            ),
            (
                "launch_patrol",
                32,
                4540,
                5741,
                &[("no plane ready", 14), ("a plane sent", 18)],
            ),
            (
                "flight",
                32,
                4600,
                6401,
                &[("no plane ready", 22), ("a plane sent", 10)],
            ),
            ("treaty", 28, 844, 845, &[("asked", 28)]),
            ("tribute", 9, 2642, 2643, &[("offered", 9)]),
            ("accept", 27, 2644, 2645, &[("committed", 27)]),
            ("demand_tribute", 10, 840, 841, &[("offered", 10)]),
            (
                "clear_tributes",
                10,
                842,
                843,
                &[("the record cleared", 10)],
            ),
            ("clear_all", 10, 846, 847, &[("the record cleared", 10)]),
            ("propose_attack", 9, 3840, 3841, &[("asked", 9)]),
            (
                "reject",
                9,
                3848,
                3849,
                &[("refused, code 2", 2), ("refused, code 2, no proposal", 7)],
            ),
            ("declare", 9, 2040, 2041, &[("war", 9)]),
        ],
    };

    /// **Item 5529's file**, the rule as it stands walked on our game with
    /// the alliance's victory built: every kind entered the arm it is sent
    /// for. Since item 5558 our game of the file leaves the mint's at 5,681,
    /// as the original's does, and the later packages' numbers name other
    /// objects: planes among a `patrol`'s, so the counts below are the
    /// file's on the game as it is now. **Since item 5559 its one `trade`,
    /// on 22,880, orders nobody**, so the kind parts no state here (-1);
    /// item 5522's file still gives a route. Its `reject`s are two a round, the commit withdrawn in the
    /// package that makes it (code 0) and the proposal that is left refused
    /// on the next frame (code 2). The original's game of it is run2877
    /// ([`SECOND_TAKE`]), not over at 24,000, as predicted. Since item 5600
    /// the walk is the original's to the end, and two `attack_ground`s that
    /// ordered nobody reach their units.
    const SECOND: Filed = Filed {
        name: RULE_FILES[1].1,
        sent: (797, 0x1ea5639d185c2404),
        acts: [
            (
                "patrol",
                35,
                2500,
                2501,
                &[("a patrol given", 16), ("the air arm", 19)],
            ),
            (
                "form",
                35,
                2560,
                2561,
                &[
                    ("formed, the patrol kept", 15),
                    ("formed", 5),
                    ("not formed", 15),
                ],
            ),
            (
                "halt",
                35,
                2620,
                2621,
                &[("every order dropped", 30), ("an order kept", 5)],
            ),
            (
                "attack_ground",
                34,
                2100,
                2101,
                &[
                    ("the ground arm", 31),
                    ("the air arm", 1),
                    ("nobody ordered", 2),
                ],
            ),
            (
                "alarm",
                7,
                3440,
                3441,
                &[("the bell", 4), ("the all-clear", 3)],
            ),
            ("recall", 7, 3540, 3541, &[("the rally cleared", 7)]),
            ("trade", 1, 22880, -1, &[("nobody ordered", 1)]),
            (
                "launch_patrol",
                32,
                4540,
                5741,
                &[("no plane ready", 13), ("a plane sent", 19)],
            ),
            (
                "flight",
                32,
                4600,
                6401,
                &[("no plane ready", 22), ("a plane sent", 10)],
            ),
            ("treaty", 28, 844, 845, &[("asked", 28)]),
            ("tribute", 9, 2642, 2643, &[("offered", 9)]),
            ("accept", 27, 2644, 2645, &[("committed", 27)]),
            ("demand_tribute", 10, 840, 841, &[("offered", 10)]),
            (
                "clear_tributes",
                10,
                842,
                843,
                &[("the record cleared", 10)],
            ),
            ("clear_all", 10, 846, 847, &[("the record cleared", 10)]),
            ("propose_attack", 9, 3840, 3841, &[("asked", 9)]),
            (
                "reject",
                18,
                3846,
                3847,
                &[("withdrawn, code 0", 9), ("refused, code 2", 9)],
            ),
            ("declare", 9, 2040, 2041, &[("war", 9)]),
        ],
    };

    /// **The original's game of the file as found** (run2866, the pass of
    /// 2026-12-22): ours parted first on `leaders`, 1,721.
    const FOUND: (i32, &str) = (1_721, "leaders");

    /// **Item 5522's file against the original now.** `leaders` 1,721 ->
    /// 2,481 with the peace's one message (seat 5 to seat 1 on 1,720:
    /// `agendas[1]` ours 0, theirs 0x40; seat 1's `got_diplo_message` ours 0,
    /// theirs 1,720), then 2,481 -> 3,843 with a computer's own peace at war
    /// (seat 1 to seat 2 on 2,480; item 5537). `units` 2,501 -> 6,337 with
    /// the body of the human's `patrol` (item 5546: units `0/21` to `0/27`,
    /// order 22, ours no range, theirs 14 each: `waypoint` 1, x 38,808 and
    /// 46,968, y 10,680 and 10,104, the group row 21, 0, 2,500,200, 0, 0).
    /// `leaders` 3,843 -> 5,682 with the pass that goes on past an ally (item
    /// 5547: slot 2 to slot 0 on 3,842, `counteroffer[0]` ours 0, theirs 1;
    /// slot 0's `dip[2].agree` ours 1, theirs 0). `leaders` 5,682 -> 6,709
    /// and the first parting 5,682 -> 6,701 with the demand a computer
    /// refuses (item 5558: slot 2 of slot 7's 600 on 5,681, slot 7's
    /// `got_diplo_message` ours 5,000, theirs 5,681; its `dip[2].agree` ours
    /// 1, theirs 0); `units`, `groups`, `guys` and `world` 6,337 -> 6,701
    /// with the three peaces the standing demands had held back. The four,
    /// 6,701 -> `leaders` alone, 7,809, with the march of a mixed group's
    /// walkers (item 5559: unit `0/22`, a patrol of 30 members with planes
    /// among them on 6,700; path length ours 6, theirs 24).
    /// 7,809 stands; past it a computer's peace brings goods (item 5571), and
    /// ten lines are whole where `walls` and `items` were. `groups`, 9,541,
    /// is whole with the `form` a `recall` leaves (item 5586).
    const TAKE: crate::diff::held_out::Score = crate::diff::held_out::Score {
        states: 24_001,
        agreed: [
            24001, 24001, 24001, 24001, 24001, 24001, 24001, 7809, 24001, 24001, 24001, 24001,
        ],
        first: &[("leaders", (7809, Some(1218576185), 2356475865))],
        over: None,
    };

    /// **Item 5529's file against the original** (run2877; pinned by item
    /// 5546). It parted first on `units`, 2,501, by the same body, then on
    /// `leaders`, 3,843, by the same pass (item 5547), then on `leaders`,
    /// 5,682, by the same refusal (item 5558: 5,682 -> 7,908), then on
    /// `units`, `groups`, `guys` and `world`, 7,901, by the same march (item
    /// 5559), then on `units` and `guys`, 8,344, by the Arab MLRS's turret
    /// (item 5568: 8,344 -> 11,457), then on `units`, `ammo`, `guys` and
    /// `leaders`, 11,457, by the goods a computer's peace brings (item 5571,
    /// seat 5 to slot 0, 800 Oil: 11,457 -> 18,541), then on `groups` alone,
    /// 18,541, by the `form` a `recall` leaves (item 5586, group record 5,
    /// ours 0, theirs -1: 18,541 -> 21,889), then on `leaders`, `units`,
    /// `groups`, `guys` and `world`, 21,889, by the war a computer declares on
    /// one researching World Government (item 5600: 21,889 -> 23,963), then on
    /// `leaders` alone, 23,963, by the deal a city's fall withdraws (item
    /// 5600, run2941). **Whole since.**
    const SECOND_TAKE: crate::diff::held_out::Score = crate::diff::held_out::Score {
        states: 24_001,
        agreed: [24001; 12],
        first: &[],
        over: None,
    };

    /// **A file of the rule scores as pinned** against `run`, held as a
    /// battery's row is ([`held_verdict`](crate::diff::held_out::held_verdict)):
    /// the whole lines and the first parting are asserted, the later
    /// partings printed.
    fn scores_as_pinned(name: &str, run: &str, pin: &crate::diff::held_out::Score) {
        use crate::diff::held_out::{First, held_verdict};
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let golden =
            std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default()).join("ron-golden");
        let file = crate::testenv::experiment(&golden.join("recordings"), name);
        let take = crate::testenv::experiment(&golden, &format!("{run}/map-7/rontrace.log"));
        let (Some(file), Some(take)) = (file, take) else {
            eprintln!("skipping: no {name} or no {run} take");
            return;
        };
        let score = crate::checksum::playback::compare_until(inst.root(), &file, &take, None)
            .expect("the file scores");
        let first: Vec<First> = crate::checksum::CHECKSUM_LINES
            .iter()
            .zip(&score.first)
            .filter_map(|(l, f)| f.map(|f| (l.0, f)))
            .collect();
        let got = (score.states, score.agreed, first, score.over);
        eprintln!("ORDERS FILE {run}: {got:?}");
        let (fails, drift) = held_verdict(pin, &got);
        for d in &drift {
            eprintln!("ORDERS FILE {run} DRIFT: {d} (printed, not held)");
        }
        assert!(fails.is_empty(), "{run}: {}", fails.join("; "));
        let parts = pin.first.iter().map(|f| f.1.0).min();
        assert!(
            parts.is_none_or(|p| p > FOUND.0),
            "past {FOUND:?}, as found"
        );
    }

    /// [`scores_as_pinned`] on item 5522's file (run2866).
    #[test]
    fn the_orders_file_scores_as_pinned() {
        scores_as_pinned(FILE, "run2866", &TAKE);
    }

    /// [`scores_as_pinned`] on item 5529's file (run2877), the rule's
    /// package that takes an `accept` and its `reject` together.
    #[test]
    fn the_second_orders_file_scores_as_pinned() {
        scores_as_pinned(SECOND.name, "run2877", &SECOND_TAKE);
    }

    /// The file's name under `~/ron-golden/recordings`.
    const FILE: &str = RULE_FILES[0].1;
    const FRAMES: i32 = 24_000;

    /// The filed mint's packages past its frame-0 one, its close left out.
    fn filed_orders(rec: &crate::recgame::RecGame) -> Vec<Order> {
        rec.packages[1..]
            .iter()
            .filter(|p| !p.data.is_empty())
            .map(|p| (p.frame, p.play, crate::commands::decode(&p.data).unwrap()))
            .collect()
    }

    /// A kind's row of a filed mint: its packages, the first's frame, the
    /// first state its twin parts on, and the arms its packages enter
    /// ([`arm`]), each with its count.
    type Act<'a> = (&'a str, usize, i32, i32, &'a [(&'a str, usize)]);

    /// **A filed mint's pins**: its name, its lobby's draft and packages
    /// ([`SENT`]), and each kind's row.
    struct Filed {
        name: &'static str,
        sent: (usize, u64),
        acts: [Act<'static>; 18],
    }

    /// The rows of `got`, printed as the pins are written.
    fn acts_of<'a>(got: &'a [Effect], kinds: &[&'a str]) -> Vec<Act<'a>> {
        let mut acts: Vec<Act> = Vec::new();
        for &kind in kinds {
            let e = got.iter().find(|e| e.kind == kind);
            let e = e.unwrap_or_else(|| panic!("{kind}: not carried"));
            eprintln!("ORDER EFFECT {e:?}");
            let parted = e.parted.as_ref().map_or(-1, |p| p.0);
            acts.push((kind, e.packages, e.first, parted, &e.arms));
        }
        for a in &acts {
            let (kind, packages, first, parts, arms) = a;
            eprintln!("ACT ({kind:?}, {packages}, {first}, {parts}, &{arms:?}),");
        }
        acts
    }

    /// **Every kind of a filed mint acts in ours, by the arm it was sent
    /// for**, and the file carries them. The packages are read off the file,
    /// as a battery's are, never walked again: the rule reads our own game's
    /// state, and a mechanic built since the mint (item 5537's peace on
    /// 2,480) sends the walk elsewhere, while the original plays the file.
    fn holds(filed: &Filed) {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let name = filed.name;
        let dir = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default())
            .join("ron-golden/recordings");
        let Some(file) = crate::testenv::experiment(&dir, name) else {
            eprintln!("skipping: no {name}");
            return;
        };
        let rec = crate::recgame::read(&file.to_string_lossy()).expect("the filed mint");
        let lobby = draft();
        assert!(
            lobby.is_none_or(|d| d.options == rec.options),
            "the file's lobby is the draft's"
        );
        let orders = filed_orders(&rec);
        let sent = (orders.len(), crate::diff::held_fought::war_digest(&orders));
        assert_eq!(sent, filed.sent, "{name}'s packages");
        let loaded = crate::load::load(&inst).unwrap();
        let (got, over) = effects(&inst, &loaded, &rec, &orders, &KINDS, FRAMES, true);
        assert!(!over, "{name}: our game runs to the file's end");
        assert_eq!(
            acts_of(&got, &KINDS).as_slice(),
            filed.acts.as_slice(),
            "{name}: each kind's effect and arms"
        );
    }

    /// [`holds`] on item 5522's file, which the original has played.
    #[test]
    fn every_order_acts() {
        holds(&FIRST);
    }

    /// [`holds`] on item 5529's file, minted by the mended rule.
    #[test]
    fn every_order_acts_by_the_arm_it_is_sent_for() {
        holds(&SECOND);
    }

    /// **The rule walked on our game now**, on the draft's lobby, to the
    /// round `last`: the recording's head, its orders and what each of
    /// `kinds` did.
    fn walked(
        last: i32,
        frames: i32,
        kinds: &[&'static str],
        asks: Asks,
    ) -> Option<(crate::recgame::RecGame, Vec<Order>, Vec<Effect>)> {
        walked_on(draft()?, last, frames, kinds, asks)
    }

    /// [`walked`] on `rec`'s lobby.
    fn walked_on(
        rec: crate::recgame::RecGame,
        last: i32,
        frames: i32,
        kinds: &[&'static str],
        asks: Asks,
    ) -> Option<(crate::recgame::RecGame, Vec<Order>, Vec<Effect>)> {
        let inst = crate::testenv::install()?;
        let loaded = crate::load::load(&inst).unwrap();
        let built = crate::checksum::playback::recording_start(&loaded, &rec);
        let human = crate::diff::held_out::building_rule(&built, last).expect("the human");
        let w = orders_walk(&loaded, &rec, &human, last, asks);
        assert_eq!(w.over, None, "our game runs to the walk's end");
        let mut to = w.orders;
        to.retain(|o| o.0 <= frames);
        let (got, _) = effects(&inst, &loaded, &rec, &to, kinds, frames, true);
        Some((rec, to, got))
    }

    /// **The human ends their alliance by an order** (`docs/RECGAME.md`
    /// §223.4, §239.1), on the draft's lobby, whose slot 0 opens allied to
    /// slot 2, with slot 4 put on their team: once, though an ally is left,
    /// in the first war's round at or behind the setting's. With no setting
    /// no `declare` of the walk is toward an ally, as the thirty-ninth's
    /// files hold none. On one ally a second break could not show.
    #[test]
    fn the_break_ends_an_alliance_once_and_only_where_it_is_set() {
        use crate::diff::held_out::ROUND_EVERY;
        // Two war's rounds behind the setting's first.
        let frames = 12 * ROUND_EVERY;
        for (breaks, ended) in [(None, vec![]), (Some(4), vec![(7 * ROUND_EVERY + 242, 2)])] {
            let lobby = draft().map(|mut rec| {
                rec.slots[4].team = rec.slots[0].team;
                rec
            });
            let asks = Asks {
                breaks,
                ..Asks::default()
            };
            let on = |rec| walked_on(rec, frames, frames, &["declare"], asks);
            let Some((rec, sent, got)) = lobby.and_then(on) else {
                eprintln!("skipping: no install or no draft");
                return;
            };
            let team = rec.slots[0].team;
            assert_eq!(
                [2, 4].map(|k| rec.slots[k].team),
                [team; 2],
                "the two allies"
            );
            let asked: Vec<(i32, i32)> = sent
                .iter()
                .filter_map(|o| match o.2.as_slice() {
                    [
                        Command::Declare {
                            whom, treaty: 1, ..
                        },
                    ] => Some((o.0, *whom)),
                    _ => None,
                })
                .collect();
            assert_eq!(asked, ended, "{breaks:?}: the alliances the walk ends");
            let e = got.iter().find(|e| e.kind == "declare").expect("a war");
            eprintln!("BREAK {breaks:?} {e:?}");
            let n = e.arms.iter().find(|a| a.0 == "an alliance ended");
            assert_eq!(
                n.map_or(0, |a| a.1),
                ended.len(),
                "{breaks:?}: {:?}",
                e.arms
            );
        }
    }

    /// **Item 5530's six kinds act where the rule sends them**
    /// (`docs/RECGAME.md` §214.7). Asked of the walk and never of a file:
    /// none is minted, and a mechanic built since moves the frames, so the
    /// arms are held and the frames printed.
    #[test]
    fn the_six_orders_act_by_the_arm_they_are_sent_for() {
        let frames = std::env::var("RON_ORDERS_FRAMES")
            .ok()
            .and_then(|f| f.parse().ok())
            .unwrap_or(SIX_FRAMES);
        let last = frames.min(TWENTY_SEVENTH_ROUND_LAST);
        let Some((_, sent, got)) = walked(last, frames, &SIX, Asks::default()) else {
            eprintln!("skipping: no install or no draft");
            return;
        };
        for (f, _, cmds) in &sent {
            let c = cmds.last().expect("a command");
            if SIX.contains(&c.name()) || matches!(c, Command::Spell { .. }) {
                eprintln!("SIX {f}: {cmds:?}");
            }
        }
        for e in &got {
            eprintln!("ORDER EFFECT {e:?}");
        }
        let mut faults = Vec::new();
        for (kind, arm) in SIX_ARMS {
            match got.iter().find(|e| e.kind == kind) {
                None => faults.push(format!("{kind}: not carried")),
                Some(e) if e.parted.is_none() => {
                    faults.push(format!("{kind}: its twin never parts"));
                }
                Some(e) if e.arms.iter().all(|a| a.0 != arm) => {
                    faults.push(format!("{kind}: {:?}", e.arms));
                }
                Some(_) => {}
            }
        }
        assert!(faults.is_empty(), "{}", faults.join("; "));
    }

    /// The arm each of [`SIX`] is sent for.
    const SIX_ARMS: [(&str, &str); 6] = [
        ("chat_set", "a status changed"),
        ("ping", "an ally's army sent"),
        ("eject_all", "the garrison sent out"),
        ("scramble", "a plane sent"),
        ("stop_spell", "a cast stopped"),
        ("siege_attack", "the siege attacks, the rest guards"),
    ];
    /// The walk's length: the file's. At 12,000 a `scramble` rode three
    /// times, and a break of another kind left the walk with none.
    const SIX_FRAMES: i32 = FRAMES;

    /// **The rule walked on our game now, and minted**: `RON_ORDERS_OUT=<file>`
    /// names it, never over one.
    #[test]
    #[ignore = "a mint: RON_ORDERS_OUT names the file"]
    fn the_rule_mints_a_file() {
        let path = std::env::var_os("RON_ORDERS_OUT").expect("RON_ORDERS_OUT");
        let kinds: Vec<&str> = KINDS.into_iter().chain(SIX).collect();
        let (mut rec, orders, got) = walked(TWENTY_SEVENTH_ROUND_LAST, FRAMES, &kinds, Asks::default())
            .expect("the install and row 109");
        let leader = crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
        rec.packages = crate::recgame::minted_packages(leader, &orders, FRAMES).expect("mints");
        let sent = crate::diff::held_fought::war_digest(&orders);
        eprintln!("SENT ({}, {sent:#x})", orders.len());
        acts_of(&got, &kinds);
        let path = std::path::PathBuf::from(path);
        let mut f = std::fs::File::create_new(&path).expect("an unused path");
        std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
        eprintln!("wrote {}: {} packages", path.display(), orders.len());
    }
}

#[cfg(test)]
mod govern_probe {
    use super::*;
    use crate::diff::held_thirty_sixth::tests::setting;

    /// `RON_GOVERN_PROBE`: lobbies, one a line, `name|KEY=V,..|teams|seed|breaks|governs|frames`.
    #[test]
    fn who_researches_world_government() {
        let Ok(list) = std::env::var("RON_GOVERN_PROBE") else {
            return;
        };
        let inst = crate::testenv::install().unwrap();
        let loaded = crate::load::load(&inst).unwrap();
        let base = std::path::PathBuf::from(std::env::var("HOME").unwrap())
            .join("ron-golden/recordings/item5594-row2036-24000.rcx");
        let base = crate::recgame::read(&base.to_string_lossy()).unwrap();
        let text = std::fs::read_to_string(list).unwrap();
        let lines: Vec<&str> = text.lines().filter(|l| !l.is_empty()).collect();
        crate::diff::held_thirty_seventh::tests::eight_at_a_time(&lines, |l| {
            let f: Vec<&str> = l.split('|').collect();
            let (name, num) = (f[0], |s: &str| s.parse::<i32>().ok());
            let mut rec = base.clone();
            for kv in f[1].split(',') {
                let (k, v) = kv.split_once('=').unwrap();
                rec.options[setting(k)] = v.parse().unwrap();
            }
            let mut seated = 0;
            for (s, t) in rec.slots.iter_mut().zip(f[2].split(' ')) {
                match t.split_once('+') {
                    Some((t, h)) => {
                        s.team = t.parse().unwrap();
                        s.handicap = h.parse().unwrap();
                    }
                    None if t == "-" => {
                        s.flags = 0;
                        continue;
                    }
                    None => s.team = t.parse().unwrap(),
                }
                seated += 1;
            }
            rec.options[setting("PLAYERS")] = seated - 1;
            rec.seed = f[3].parse().unwrap();
            let asks = Asks {
                breaks: num(f[4]),
                governs: num(f[5]),
            };
            let last = num(f[6]).unwrap();
            let start = crate::checksum::playback::recording_start(&loaded, &rec);
            let round_last = crate::diff::held_sixteenth::SIXTEENTH_ROUND_LAST;
            let human = match crate::diff::held_out::building_rule(&start, round_last) {
                Ok(h) => h,
                Err(e) => return println!("GOV {name} no human: {e}"),
            };
            let type_index = &start.type_index.clone();
            let capital = human.kinded.ordering.first.capital;
            let (mut asked, mut traded) = (None, 0);
            let mut was: std::collections::BTreeMap<String, String> = Default::default();
            let mut out = Vec::new();
            crate::diff::held_fought::fought_walk_also(
                &loaded,
                &rec,
                &human,
                round_last,
                crate::diff::held_fought::WAR_FROM_START,
                crate::diff::held_out::Toggle::Pair,
                |fr, s| {
                    if fr > last || s.game_over() {
                        let e: Vec<String> = s
                            .leaders
                            .endgame
                            .iter()
                            .enumerate()
                            .take(s.leaders.defeated.len().min(8))
                            .map(|(k, e)| {
                                format!("{k}:{}/{}/{}", s.leaders.defeated[k], e.victory_type, e.defeat_type)
                            })
                            .collect();
                        println!("GOV {name} {fr} END over {} {e:?}", s.game_over());
                        return false;
                    }
                    let mut say = |k: String, v: String, quiet: &str| {
                        let old = was.insert(k.clone(), v.clone());
                        if old.as_ref() != Some(&v) && !(old.is_none() && v == quiet) {
                            println!("GOV {name} {fr} {k} {} -> {v}", old.unwrap_or_default());
                        }
                    };
                    let tree = &s.tables.tech_tree;
                    let gg = tree.roles.global_government_preq.unwrap();
                    for p in 0..s.leaders.defeated.len().min(8) {
                        let w = p as u8;
                        say(format!("defeated {p}"), s.leaders.defeated[p].to_string(), "false");
                        say(format!("research {p}"), s.researching(w, gg).to_string(), "false");
                        let h = tree.has_tech(&s.tables.setup, &s.tech[p], gg);
                        say(format!("HOLDS {p}"), h.to_string(), "false");
                        if p > 0 {
                            let side = if s.is_enemy(0, w) {
                                "war"
                            } else if s.is_ally(0, w) {
                                "ally"
                            } else {
                                "peace"
                            };
                            say(format!("side {p}"), side.into(), "");
                            say(
                                format!("turned on 0 {p}"),
                                (s.leaders.agendas[p][0] & 0x20 != 0).to_string(),
                                "false",
                            );
                        }
                    }
                    let city = |b: &&sim::cities::building::Building| {
                        b.alive && b.city.is_some() && b.ty.is_some_and(|t| is_city(s, t))
                    };
                    if fr >= 900 {
                        let sc: Vec<i32> = (0..8)
                            .map(|p| if s.leaders.defeated.get(p as usize).is_none_or(|&d| d) { -1 } else { s.leader_score(p).score })
                            .collect();
                        let led = sc[1..].iter().all(|&x| x < sc[0]);
                        say("human leads".into(), led.to_string(), "false");
                    }
                    if asks.governs.is_some() && fr % 150 == 131 {
                        let mut at = vec![gg];
                        let mut next = Some(gg);
                        while let Some(x) = next {
                            next = (0..3).find_map(|i| {
                                match tree.get_preq(&s.tables.setup, Some(&s.tech[0]), x, i) {
                                    Preq::Of(q) if !tree.has_tech(&s.tables.setup, &s.tech[0], q) => Some(q),
                                    _ => None,
                                }
                            });
                            at.extend(next);
                        }
                        let v: Vec<String> = at
                            .iter()
                            .map(|&x| format!("{}:{}{}", type_index[x], s.type_avail(0, x), if s.researching(0, x) { "R" } else { "" }))
                            .collect();
                        say("human's chain".into(), v.join(" "), "");
                    }
                    for b in s.buildings.iter().filter(city) {
                        say(
                            format!("city at {},{}", b.pos.x, b.pos.y),
                            b.owner.to_string(),
                            &b.owner.to_string(),
                        );
                    }
                    if fr % 2250 == 0 {
                        let sc: Vec<i32> = (0..8).map(|p| s.leader_score(p).score).collect();
                        let own: Vec<usize> = (0..8)
                            .map(|p| {
                                s.buildings
                                    .iter()
                                    .filter(city)
                                    .filter(|b| b.owner == p)
                                    .count()
                            })
                            .collect();
                        println!("GOV {name} {fr} scores {sc:?} cities {own:?}");
                    }
                    true
                },
                |f, s| {
                    let mut o = every_order(
                        s, f, capital, type_index, &mut asked, &mut traded, asks.breaks,
                    );
                    o.extend(six_orders(s, f, capital));
                    let g = govern(s, f, asks.governs, type_index);
                    for x in &g {
                        out.push((f, format!("{:?}", x.2.last())));
                    }
                    o.extend(g);
                    o
                },
            );
            println!("GOV {name} ordered {out:?}");
        });
    }
}
