//! **The arms' rider**: which arm of its handler each named command of a file
//! enters in ours, read off the states on either side of it (`docs/RECGAME.md`
//! §214; moved from `diff::held_orders` by item 5767).

use super::{At, Rider, Sent};
use crate::commands::Command;

pub(crate) const QUEUE_LAST: i8 = 1;

/// The queue position a command carries, of the kinds item 5649 gives at
/// another than [`QUEUE_NEW`].
pub(crate) fn queue_of(c: &Command) -> Option<i32> {
    match *c {
        Command::MoveTo { queued, .. }
        | Command::Patrol { queued, .. }
        | Command::AttackGround { queued, .. } => Some(i32::from(queued)),
        Command::Attack { queued, .. }
        | Command::SwarmAround { queued, .. }
        | Command::Trade { queued, .. }
        | Command::Form { queued, .. }
        | Command::Follow { queued, .. }
        | Command::Guard { queued, .. } => Some(queued),
        _ => None,
    }
}

/// **The kinds at the head of a queue**, each beside its command's name, and
/// at its end ([`LAST`]).
pub(crate) const FIRST: [(&str, &str); 8] = [
    ("move_to", "move_to at the head"),
    ("attack", "attack at the head"),
    ("swarm_around", "swarm_around at the head"),
    ("trade", "trade at the head"),
    ("form", "form at the head"),
    ("attack_ground", "attack_ground at the head"),
    ("follow", "follow at the head"),
    ("guard", "guard at the head"),
];

pub(crate) const LAST: [(&str, &str); 7] = [
    ("attack", "attack at the end"),
    ("patrol", "patrol at the end"),
    ("attack_ground", "attack_ground at the end"),
    ("trade", "trade at the end"),
    ("form", "form at the end"),
    ("follow", "follow at the end"),
    ("guard", "guard at the end"),
];

/// **What a command is counted as**: its name, and at the head or the end of
/// a queue its [`FIRST`] or [`LAST`] word. A file whose orders are all
/// `QUEUE_NEW` counts by name alone.
pub(crate) fn key(c: &Command) -> &'static str {
    let words: &[(&str, &'static str)] = match queue_of(c) {
        Some(0) => &FIRST,
        Some(1) => &LAST,
        _ => return c.name(),
    };
    let word = words.iter().find(|w| w.0 == c.name());
    word.unwrap_or_else(|| panic!("{} at {:?}: no such word", c.name(), queue_of(c)))
        .1
}

/// The MLRS's `TypeIndex`.
pub(crate) const MLRS: i32 = 273;

/// **The arm an order at the head or the end of a queue enters**, off the
/// order lists of the group's members on either side of it.
///
/// - At the head, `Group::set_up_insert@0070e520`'s copies are the leader's
///   orders that carry the action bit, and `finish_insert` gives each again
///   behind the new one. So the last order the leader then holds is of the
///   last copy's class ([`Order::index`](sim::orders::Order::index), the
///   group's moves as their own), or the copy is lost, as a route's is in
///   the original (item 5663). A `form` gives no
///   order of its own there, so its copy stands alone.
/// - At the end, a list that held an order is longer.
pub(crate) fn queued_arm(
    was: &sim::Sim,
    is: &sim::Sim,
    members: &[usize],
    cmd: &Command,
    queued: i32,
) -> &'static str {
    use sim::orders::Body;
    let lists = |s: &sim::Sim| -> Vec<Vec<sim::orders::Order>> {
        let of = |&u: &usize| s.units[u].orders.iter().cloned().collect();
        members.iter().map(of).collect()
    };
    let (before, after) = (lists(was), lists(is));
    if before == after {
        return "nobody ordered";
    }
    if queued == i32::from(QUEUE_LAST) {
        let behind = |(b, a): (&Vec<_>, &Vec<_>)| !b.is_empty() && a.len() > b.len();
        return match before.iter().zip(&after).any(behind) {
            true => "queued behind",
            false => "given at once",
        };
    }
    let mut g = sim::groups::group::Group::stack(0);
    for &u in members {
        was.group_add(&mut g, u);
    }
    let Some(leader) = was.group_find_leader(&g) else {
        return "nobody ordered";
    };
    let mut copies = was.units[leader].orders.iter();
    let copy = copies.rfind(|o| o.has(sim::orders::flag::ACTION));
    let Some(copy) = copy else {
        return "nothing to copy";
    };
    let held = &is.units[leader].orders;
    let same = |o: &sim::orders::Order| match (&o.body, &copy.body) {
        (Body::Move(a), Body::Move(b)) => a.kind == b.kind,
        (a, b) => std::mem::discriminant(a) == std::mem::discriminant(b),
    };
    let own = usize::from(!matches!(cmd, Command::Form { .. }));
    // A craft's copy takes no queue: it is given over the inserted order, or in
    // front of it (item 5665, `docs/RECGAME.md` §267).
    if matches!(copy.body, Body::Cast(_)) && held.iter().any(same) {
        return "a craft given again";
    }
    // A follow of a dead unit is refused behind its insert, and the copy stands
    // alone (item 5680, §273).
    let follows = |o: &sim::orders::Order| matches!(o.body, Body::Follow(_));
    if matches!(cmd, Command::Follow { .. }) && !held.iter().any(follows) && held.iter().any(same) {
        return "refused, the copy given again";
    }
    match held.len() > own && held.iter().next_back().is_some_and(same) {
        true => match copy.body {
            Body::Gather(_) => "a gather given again",
            Body::Follow(_) => "a follow given again",
            Body::Garrison { .. } => "a garrison given again",
            _ => "the copy behind it",
        },
        false => match copy.body {
            Body::Gather(_) => "a gather lost",
            Body::Follow(_) => "a follow lost",
            Body::Garrison { .. } => "a garrison lost",
            Body::Cast(_) => "a craft lost",
            Body::Trade(_) => "a route lost",
            _ => "the copy lost",
        },
    }
}

/// **The arm the last of `cmds` enters**, read off what it did: `was` is
/// the state it lands on and `is` the state it leaves, ahead of the tick. A kind that parts a state by another arm than the one it was
/// sent for acts all the same, so the parting's frame cannot tell (the
/// file's nine `reject`s, item 5529).
pub(crate) fn arm(was: &sim::Sim, is: &sim::Sim, cmds: &[Command]) -> &'static str {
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
    if let Some(queued @ (0 | 1)) = queue_of(cmd) {
        return queued_arm(was, is, &members(was), cmd, queued);
    }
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
                walkers().is_empty(),
                walkers().iter().all(formed),
                given(|b| matches!(b, Body::Patrol(_))),
            ) {
                (true, ..) => "nobody ordered",
                (_, true, true) => "formed, the patrol kept",
                (_, true, false) => "formed",
                _ => "not formed",
            }
        }
        Command::Halt => {
            let idle = |s: &sim::Sim| walkers().iter().all(|&u| s.is_idle(u));
            match (walkers().is_empty(), idle(was), idle(is)) {
                (true, ..) => "nobody ordered",
                (_, true, true) => "no order to drop",
                (_, _, true) => "every order dropped",
                _ => "an order kept",
            }
        }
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
        Command::CheatIncreaseBuckets { .. } | Command::CheatZeroBuckets { .. } => {
            match was.economy.ledgers[0].bucket == is.economy.ledgers[0].bucket {
                true => "the purse as it stood",
                false => "the purse changed",
            }
        }
        Command::SpeedUp
        | Command::SpeedDown
        | Command::SpeedSet { .. }
        | Command::Spline { .. }
        // Our stream skips the five; the original's coverage is their witness.
        | Command::CheatViewAll { .. } => "the window's own",
        _ => "no arm read",
    }
}

/// Slot 0's units under a To Arms: their head order is the craft.
pub(crate) fn casters(s: &sim::Sim) -> Vec<i16> {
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

/// Slot 0's units by object number.
pub(crate) fn unit_of(s: &sim::Sim, o: i16) -> Option<&sim::Unit> {
    let named = |u: &&sim::Unit| u.owner == 0 && u.alive() && u.index == o;
    s.units.iter().find(named)
}

/// The kinds of a file by the arm they enter, folded as they are met.
pub(crate) struct Arms {
    /// The words of [`key`] asked.
    kinds: Vec<String>,
    /// `(kind, arm, count, the first frame)`, in the order first entered.
    arms: Vec<(&'static str, &'static str, usize, i32)>,
    /// `(kind, frame)`, a package the stream delivered nothing of.
    skips: Vec<(&'static str, i32)>,
    /// The frames of the `siege_attack`s whose group holds an MLRS.
    mlrs: Vec<i32>,
    /// The arms of the frame at hand, read ahead of its packages.
    at: Vec<(&'static str, &'static str)>,
}

impl Arms {
    pub(crate) fn of(kinds: &[String]) -> Self {
        Arms {
            kinds: kinds.to_vec(),
            arms: Vec::new(),
            skips: Vec::new(),
            mlrs: Vec::new(),
            at: Vec::new(),
        }
    }

    /// The word a command is asked under, if it is.
    fn asked(&self, c: &Command) -> Option<&'static str> {
        // `key` has no word for a kind no file was minted at the head or the end
        // of a queue with, and none of those is asked.
        let name = c.name();
        let near = self.kinds.iter().any(|k| k.split(' ').next() == Some(name));
        near.then(|| key(c))
            .filter(|k| self.kinds.iter().any(|a| a == k))
    }
}

impl Rider for Arms {
    fn name(&self) -> &'static str {
        "arms"
    }

    /// Each asked command's arm, on the state the commands ahead of it leave: an
    /// `accept` and the `reject` behind it share a package. **It plays them on
    /// copies**, and the walk's own state is not touched.
    fn state(&mut self, at: &At) -> bool {
        if at.over || at.frame > at.closing {
            return false;
        }
        self.at.clear();
        for (p, o) in at.sent.iter().enumerate() {
            for k in 0..o.2.len() {
                // The file's frame-0 order is its lobby's and no kind's.
                let Some(kind) = self.asked(&o.2[k]).filter(|_| at.first + p > 0) else {
                    continue;
                };
                let upto = |n: usize| {
                    let (mut b, mut s) = (at.built.clone(), at.stream.emptied());
                    at.sent[..p].iter().for_each(|o| s.push(o));
                    s.push(&(o.0, o.1, o.2[..n].to_vec()));
                    s.apply(at.frame, &mut b);
                    b.sim.clone()
                };
                self.at
                    .push((kind, arm(&upto(k), &upto(k + 1), &o.2[..=k])));
            }
            let [Command::Group { objects, .. }, Command::SiegeAttack { .. }] = o.2.as_slice()
            else {
                continue;
            };
            let s = &at.built.sim;
            let holds = s.units.iter().any(|u| {
                let ty = u.ty.map(|t| s.tables.unit_types[t].type_index);
                u.owner == 0 && u.alive() && objects.contains(&u.index) && ty == Some(MLRS)
            });
            if holds {
                self.mlrs.push(at.frame);
            }
        }
        true
    }

    fn applied(&mut self, at: &Sent, done: &crate::input::Applied) {
        for (kind, arm) in self.at.drain(..) {
            match self.arms.iter_mut().find(|a| (a.0, a.1) == (kind, arm)) {
                Some(a) => a.2 += 1,
                None => self.arms.push((kind, arm, 1, at.frame)),
            }
        }
        for ((name, _), n) in &done.skipped {
            // The stream names the command; its key is the package's.
            let mut of = at.sent.iter().flat_map(|o| &o.2);
            let of = of.find(|c| c.name() == *name);
            if let Some(kind) = of.and_then(|c| self.asked(c)) {
                self.skips.extend(std::iter::repeat_n((kind, at.frame), *n));
            }
        }
    }

    fn lines(&self) -> Vec<String> {
        let arms = self.arms.iter();
        let mut out: Vec<String> = arms
            .map(|(kind, arm, n, first)| format!("arm | {kind} | {arm} | {n} | {first}"))
            .collect();
        out.extend(
            self.skips
                .iter()
                .map(|(k, f)| format!("skipped | {k} | {f}")),
        );
        out.extend(self.mlrs.iter().map(|f| format!("mlrs | {f}")));
        out
    }
}
