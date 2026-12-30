//! The recorded order stream, into the simulation.
//!
//! A recorded game is the only source of what the players *did*
//! (`docs/RECGAME.md`), and until it is fed in, the harness's simulation
//! stands its roster up from the initial dump and then runs on the engine's
//! own start-of-game logic alone — which is why `docs/DATALAYER.md` §3
//! scored one tick. This module is the seam between the two: the packages
//! decoded by [`crate::commands`] on one side, the order calls of
//! `sim::orders` on the other.
//!
//! **The AI is not in here, and cannot be.** Every class that issues a
//! command is a UI class or the turn pump (`docs/COMMANDS.md` §7); no AI
//! class appears, and `issue_cheat_ai_toggle` — turning the AI on and off is
//! itself a replicated command — only makes sense if the AI runs identically
//! on every client from the same simulation state. So a recording replays
//! the AI by *re-simulating* it. What this module can drive is the units the
//! commands name, and nothing else.
//!
//! ## The frame convention
//!
//! The gamelog's `FRAME n` is the state at the **end** of frame `n` and its
//! frames are numbered from 1; a recording's packages are numbered from 0.
//! A command in the package for recording frame `f` is processed by the game
//! frame that the gamelog then reports as `FRAME f + 1`, so [`Stream::apply`]
//! is called with the frame about to be stepped *into* minus one — i.e.
//! immediately before the tick that produces `FRAME f + 1`.
//!
//! Established from the sample: the recording's `MoveTo` for unit `0/1` sits
//! at frame 376, and the un-fed harness's first order disagreement for that
//! unit is at gamelog frame 377. And diff-backed on a file written here
//! (item 4059, `docs/RECGAME.md` §9): the original's playback of a `move_to`,
//! a `queue_up` and a `build` on recording frames 30, 60 and 90 shows each
//! effect on gamelog frames 31, 61 and 91, and [`Stream::pump`] applied at
//! this convention keeps lockstep with it.

use std::collections::BTreeMap;

use crate::commands::Command;
use crate::diff::Built;
use crate::recgame::RecGame;
use sim::Pos;
use sim::orders::{MoveKind, QueuePos};

/// One command with the frame and the player that issued it.
#[derive(Clone, Debug)]
pub struct Input {
    pub frame: i32,
    /// The issuing player, from the package head.
    pub play: i32,
    /// The issuing player's leader, `GameInfo.player[play].who` — what
    /// `process_group@0094a0c0` and the `process_*` entries act as (item
    /// 4336). Equal to `play` in every lobby this crate mints; the 2017
    /// sample's person is `play` 0 at `who` 3.
    pub who: i32,
    pub cmd: Command,
}

/// Whether a command is input or per-frame housekeeping.
///
/// `Camera` is one a frame and `PlayerSpeed` is the turn pump's; neither
/// reaches the simulation. Everything else is something a player did.
pub fn is_input(cmd: &Command) -> bool {
    !matches!(
        cmd,
        Command::Camera { .. } | Command::PlayerSpeed { .. } | Command::CheckSums { .. }
    )
}

/// Every input command in a recording, in frame order.
///
/// Packages whose payload does not decode are skipped rather than fatal: a
/// multiplayer recording needs [`crate::commands::decode_mp`] and this
/// harness has no MP sample (`docs/COMMANDS.md` §5).
pub fn input(rec: &RecGame) -> Vec<Input> {
    let mut out = Vec::new();
    for p in &rec.packages {
        let who = usize::try_from(p.play)
            .ok()
            .and_then(|k| rec.slots.get(k))
            .map_or(p.play, |s| i32::from(s.who));
        let Ok(cmds) = crate::commands::decode(&p.data) else {
            continue;
        };
        for cmd in cmds {
            if is_input(&cmd) {
                out.push(Input {
                    frame: p.frame,
                    play: p.play,
                    who,
                    cmd,
                });
            }
        }
    }
    out
}

/// **The orders nearest before a state** (item 5502's reading, `docs/CLIENT_INPUT.md`
/// §114.5): every input of the last frame that has one before `state`, in
/// the file's order. The orders of frame `f` are first seen on state
/// `f + 1`, so an order on `state` itself is not before it. Empty when none is.
pub fn nearest_before(rec: &RecGame, state: i32) -> Vec<Input> {
    let mut all = input(rec);
    all.retain(|i| i.frame < state);
    let last = all.last().map(|i| i.frame);
    all.retain(|i| Some(i.frame) == last);
    all
}

/// One order as a line reads it: the frame, the slot, the kind under the
/// engine's own name, and the arguments as [`Command`] holds them.
pub fn told(i: &Input) -> String {
    let all = format!("{:?}", i.cmd);
    let args = all.split_once(' ').map_or("", |(_, a)| a);
    format!(
        "frame {}, slot {}: {} {args}",
        i.frame,
        i.play,
        i.cmd.name()
    )
    .trim_end()
    .to_owned()
}

/// The wire's `queued` field, as the simulation's enqueue mode.
///
/// `docs/ORDERS.md` §1.5: 0 ctrl-click, 1 shift-click, 2 plain click. The
/// values are the engine's own and are settled in the listing of
/// `Unit::add_move_facing_order`.
fn queue_pos(queued: i32) -> QueuePos {
    match queued {
        0 => QueuePos::First,
        1 => QueuePos::Last,
        _ => QueuePos::New,
    }
}

/// **The unit a package's number names now** (item 4917, `docs/RECGAME.md`
/// §17.3): `CommandPackage::process_group@0094a0c0` hands `Group::add` the
/// number, and `Group::add@00714350` reads `objects[who][o]`, the object
/// that holds the number on the frame the package runs, behind its
/// `flags & 1` test. A number the start gave a unit that has since closed
/// is handed on by `Objects::find_free` to the next unit born, so the
/// start's link is the answer only while its unit lives; after that the
/// live table's holder is, and the dead link only when nothing holds the
/// number (each caller's own test then refuses it, as before).
pub(crate) fn unit_numbered(built: &Built, who: i32, o: i16) -> Option<usize> {
    let link = built
        .units
        .iter()
        .find(|l| l.who == i64::from(who) && l.o == i64::from(o))
        .map(|l| l.unit);
    link.filter(|&u| built.sim.units.get(u).is_some_and(|x| x.alive()))
        .or_else(|| built.sim.unit_by_o(who as sim::Player, o))
        .or(link)
}

/// A listed object `CommandPackage::process_group@0094a0c0` hands to
/// `Group::add`: only one whose slot's bit is set (`:144` on the replayed
/// list, `:195` on a new one, `+8 & 1`). `Group::add@00714350` itself tests
/// no liveness before its append, so the test is the command's (item 5401,
/// `docs/RECGAME.md` §195.2): row 29's who 0 lists its `o` 0, closed at
/// `health` −129, on 4,200.
pub(crate) fn listed_unit(built: &Built, who: i32, o: i16) -> Option<usize> {
    unit_numbered(built, who, o).filter(|&u| built.sim.units[u].open())
}

/// A `group` command (0x00) and the `move_to` (0x07) behind it, into the
/// simulation the way the turn pump walks them (`docs/COMMANDS.md` §1 and
/// §3; `docs/ORDERS.md` §8.1) — the command's entry, as the original has
/// it rather than as a per-unit order.
///
/// `CommandPackage::process_group@0094a0c0` builds a `Group` on the stack
/// from the listed objects — `Group::add(o, who, 0, 0)` each, and each
/// captain's `o_down` chain behind it, so a squad's figures come with its
/// captain — and installs it with `Groups::push_group(who, &g, 1)`, forced.
/// `CommandPackage::process_move_to@009497c0` then calls
/// `Group::action_move_to(g, to_x, to_y, queued, set_angle, angle, orders,
/// 1, form, width, disembark)`: the action bit is set on every order it
/// makes, and the group — not each unit — decides who gets a
/// `GroupMoveOrder` and who a plain move (`docs/ORDERS.md` §8.2).
///
/// Returns the group's size, 0 when no listed object is a live unit of
/// `who` in the simulation (the original's group is then empty and
/// `process_group` sets `group = -1`, so the move acts on nothing).
///
/// `form` and `width` are the command's bytes, sign extended, which
/// `CommandPackage::process_move_to@009497c0` hands to `action_move_near`
/// whole (item 4904, `docs/RECGAME.md` §9.5): an issuer line sends −1, and
/// a player's ground press the `drag_form`/`drag_form_mod` its last right
/// press wrote. `disembark` is the command's last byte, non-zero the flag
/// 0x20 of every order given (item 5744, `docs/RECGAME.md` §115).
/// SEAMS, each with what it leaves out: the
/// `num = 0` replay of the previous selection is the caller's; and
/// `UnitData::play` (`+0xb6`), which `process_group` sets to the issuing
/// player on every member, is the caller's: [`Stream`]'s `group` arm and
/// `golden::group_play` (item 4900, `docs/ORDERS.md` §8.1).
#[expect(
    clippy::too_many_arguments,
    reason = "the group and the move_to command's own fields"
)]
pub fn group_move_to(
    built: &mut Built,
    who: i32,
    objects: &[i16],
    to: Pos,
    queued: i32,
    set_angle: bool,
    angle: i32,
    orders: i32,
    form: i32,
    width: i32,
    disembark: bool,
) -> usize {
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    // `Group::add@00714350`'s first-kind gate (`:61`–`:67`): the first
    // object `process_group` keeps fixes the group's kind (`+0x49`), and an
    // object of the other kind is dropped. A group of buildings takes the
    // push, and `action_move_near`'s body is the units arm alone, so the
    // move acts on nothing.
    let mut buildings = Vec::new();
    for &o in objects {
        if o >= sim::units::unit::BUILD_BASE {
            if g.list.is_empty()
                && let Some(b) = built.sim.building_by_o(player, o)
                && !buildings.contains(&b)
            {
                buildings.push(b);
            }
            continue;
        }
        if !buildings.is_empty() {
            continue;
        }
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if !buildings.is_empty() {
        built
            .sim
            .command()
            .push_command_buildings(player, &buildings);
        return 0;
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    // `OrderIndex`: 1 `MOVE_TO`, 2 `ATTACK_TO`, 3 `EXPLORE_TO`, 4
    // `FLEE_TO` (`docs/ORDERS.md` §1.2). `action_move_near` hands any
    // other value to `add_move_facing_order`, which makes a `MOVE_TO`.
    let kind = match orders {
        2 => MoveKind::AttackTo,
        3 => MoveKind::ExploreTo,
        4 => MoveKind::FleeTo,
        _ => MoveKind::MoveTo,
    };
    built.sim.command().group_action_move_formed(
        &g,
        to,
        queue_pos(queued),
        set_angle,
        sim::movement::Angle(angle),
        kind,
        true,
        form,
        width,
        disembark,
    );
    g.list.len()
}

/// A `group` command (0x00) and the `halt` behind it (item 5490,
/// `docs/CLIENT_INPUT.md` §110): [`group_move_to`]'s group, then
/// `CommandPackage::process_halt@00949140`'s one call
/// ([`sim::Sim::process_halt`]).
///
/// Returns the group's size, 0 when no listed object is a live unit of
/// `who` in the simulation: `action_halt` returns on a building group.
pub fn group_halt(built: &mut Built, who: i32, objects: &[i16]) -> usize {
    let mut g = sim::groups::group::Group::stack(who as sim::Player);
    for &o in objects {
        if let Some(u) = listed_unit(built, who, o) {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    built.sim.command().process_halt(&g);
    g.list.len()
}

/// A `group` command (0x00) and the `trade` behind it (item 5499,
/// `docs/CLIENT_INPUT.md` §110.5): [`group_move_to`]'s group, then
/// `Group::action_trade@00701cc0` ([`sim::Sim::group_action_trade`]) on the
/// building `near`, an `(object, player)` pair, its far end `far` or, at
/// `(-1, -1)`, the route's own pick. A far end that is named and closed is
/// no order (`CommandPackage::process_trade@00948b20`, item 5516).
///
/// Returns the group's size, 0 when no listed object is a live unit of
/// `who` in the simulation; a building this simulation cannot name gives
/// no order, and the group is still pushed.
pub fn group_trade(
    built: &mut Built,
    who: i32,
    objects: &[i16],
    near: (i32, i32),
    far: (i32, i32),
    queued: i32,
) -> usize {
    let mut g = sim::groups::group::Group::stack(who as sim::Player);
    for &o in objects {
        if let Some(u) = listed_unit(built, who, o) {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    let named = |(o, p): (i32, i32)| {
        let p = sim::Player::try_from(p).ok()?;
        built.sim.building_by_o(p, i16::try_from(o).ok()?)
    };
    // `00948b20:54`: an end is open or not named at all, a negative half;
    // named and closed, near or far, is no order (item 5516).
    let far_named = far.0 >= 0 && far.1 >= 0;
    let far = named(far).filter(|_| far_named);
    if let Some(b) = named(near)
        && far.is_some() == far_named
    {
        built
            .sim
            .command()
            .group_action_trade(&g, b, far, queue_pos(queued));
    }
    g.list.len()
}

/// A `group` command (0x00) and the `patrol` (0x0a) behind it, into the
/// simulation the way the turn pump walks them (`docs/COMMANDS.md` §3;
/// `docs/ORDERS.md` §27) — [`group_move_to`]'s group, then
/// `CommandPackage::process_patrol@00949380`'s one call,
/// `Group::action_patrol(g, to_x, to_y, queued)`
/// ([`sim::Sim::group_action_patrol`]).
///
/// Returns the group's size, 0 when no listed object is a live unit of
/// `who` in the simulation. The same seams as [`group_move_to`]'s: the
/// `num = 0` replay is the caller's, and `UnitData::play` is not carried.
pub fn group_patrol(built: &mut Built, who: i32, objects: &[i16], to: Pos, queued: i32) -> usize {
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    for &o in objects {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    built
        .sim
        .command()
        .group_action_patrol(&g, to, queue_pos(queued));
    g.list.len()
}

/// A `group` command (0x00) and the `attack_ground` behind it, for a group
/// whose leader is a plane (item 3911, `docs/GOLDEN.md` §158):
/// `CommandPackage::process_attack_ground@009494a0` →
/// `Group::action_attack_ground`, whose air arm is
/// [`sim::Sim::group_action_air_attack_ground`]; and since item 5499 any
/// other group of units, whose ground arm gives each member that can
/// attack ground its order ([`sim::Sim::group_action_attack_ground`]).
///
/// Returns the group's size, 0 when no listed object is a live unit of
/// `who` in the simulation.
pub fn group_attack_ground(
    built: &mut Built,
    who: i32,
    objects: &[i16],
    to: Pos,
    queued: i32,
) -> usize {
    let mut g = sim::groups::group::Group::stack(who as sim::Player);
    for &o in objects {
        if let Some(u) = listed_unit(built, who, o) {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    built
        .sim
        .command()
        .group_action_attack_ground(&g, to, queue_pos(queued));
    g.list.len()
}

/// [`group_attack_ground`] on the player's own buildings, a Silo's
/// (option 34): `Group::action_attack_ground`'s building arm hands what is
/// inside to `action_air_attack_ground`
/// ([`sim::Sim::group_action_attack_ground_buildings`], item 5520,
/// `docs/CLIENT_INPUT.md` §110.7).
///
/// Returns the number of the player's live buildings named.
fn building_attack_ground(
    built: &mut Built,
    who: i32,
    buildings: &[i16],
    to: Pos,
    queued: i32,
) -> usize {
    let player = who as sim::Player;
    let mut list: Vec<usize> = Vec::new();
    for &o in buildings {
        if let Some(b) = built.sim.building_by_o(player, o)
            && !list.contains(&b)
        {
            list.push(b);
        }
    }
    if list.is_empty() {
        return 0;
    }
    let mut cmd = built.sim.command();
    cmd.push_command_buildings(player, &list);
    cmd.group_action_attack_ground_buildings(player, &list, to, queue_pos(queued));
    list.len()
}

/// A `group` command (0x00) and the `recall` (0x23) behind it (item 3911,
/// `docs/GOLDEN.md` §158): [`group_patrol`]'s group, then
/// `CommandPackage::process_recall@00947bd0`'s one call,
/// `Group::action_recall`.
pub fn group_recall_units(built: &mut Built, who: i32, objects: &[i16]) -> usize {
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    for &o in objects {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    built.sim.command().group_action_recall(&g);
    g.list.len()
}

/// **`Options::do_alarm@0071c3f0`** on a selection of units: one `group`
/// and one `alarm` (0x1b), so the pump's `CommandPackage::process_alarm
/// @00947ef0` → `Group::action_alarm@0070ec30` takes its unit arm,
/// [`sim::Sim::action_alarm_peasant`] (item 3916, `docs/GOLDEN.md` §163).
pub fn group_alarm_peasant(built: &mut Built, who: i32, objects: &[i16]) -> usize {
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    for &o in objects {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    built.sim.command().action_alarm_peasant(&g);
    g.list.len()
}

/// A `group` command (0x00) and the `guard` (0x1f) behind it, into the
/// simulation the way the turn pump walks them (`docs/COMMANDS.md` §3;
/// `docs/GOLDEN.md` §19) — [`group_move_to`]'s group, then
/// `CommandPackage::process_guard@009478a0`'s one call,
/// `Group::action_guard(g, ox, whom, queued, 0)`.
///
/// The charge is `whom`'s object `ox`. `action_guard@006fcd30` asks it
/// `is_valid_unit` (object vslot `+0x8`, named by the PDB's `SubObjectData`
/// method list) before anything else, and that is a folded `return 0` on
/// `Build::vftable`: a building charge returns having written only the
/// group's `disband`. So a charge that is no unit of the simulation is
/// that exit, and the group is still pushed, as `process_group` forces it.
/// A unit charge is [`sim::Sim::group_action_guard`] with the siege filter
/// off (the command passes 0).
///
/// Returns the group's size, 0 when no listed object is a live unit of
/// `who` in the simulation. The same seams as [`group_move_to`]'s.
pub fn group_guard(
    built: &mut Built,
    who: i32,
    objects: &[i16],
    ox: i32,
    whom: i32,
    queued: i32,
) -> usize {
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    for &o in objects {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    let charge = i16::try_from(ox)
        .ok()
        .and_then(|o| unit_numbered(built, whom, o));
    if let Some(t) = charge {
        built
            .sim
            .command()
            .group_action_guard(&g, t, queue_pos(queued), false);
    }
    g.list.len()
}

/// A `group` command (0x00) and the `follow` (0x1e) behind it, into the
/// simulation the way the turn pump walks them (`docs/COMMANDS.md` §3;
/// `docs/GOLDEN.md` §20) — [`group_move_to`]'s group, then
/// `CommandPackage::process_follow@009479c0`'s one call,
/// `Group::action_follow(g, ox, whom, queued)`
/// ([`sim::Sim::group_action_follow`]).
///
/// The leader is `whom`'s object `ox`. **Neither the package nor the
/// insert tests it** (item 5680, `docs/RECGAME.md` §273): at `QUEUE_FIRST`
/// `action_follow@006fd510` halts the group and gives its copies again
/// before it asks the leader `is_valid_unit`, so a number no live unit
/// holds is handed on as none. A negative `ox` or `whom` returns ahead of
/// everything. The group is pushed in every case, as `process_group`
/// forces it.
///
/// Returns the group's size, 0 when no listed object is a live unit of
/// `who` in the simulation. The same seams as [`group_move_to`]'s.
pub fn group_follow(
    built: &mut Built,
    who: i32,
    objects: &[i16],
    ox: i32,
    whom: i32,
    queued: i32,
) -> usize {
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    for &o in objects {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    if ox < 0 || whom < 0 {
        return g.list.len();
    }
    let leader = i16::try_from(ox)
        .ok()
        .and_then(|o| unit_numbered(built, whom, o));
    built
        .sim
        .command()
        .group_action_follow(&g, leader, queue_pos(queued));
    g.list.len()
}

/// A `group` command (0x00) and the `garrison` (0x14) behind it, into the
/// simulation the way the turn pump walks them (`docs/COMMANDS.md` §3;
/// `docs/GOLDEN.md` §21) — [`group_move_to`]'s group, then
/// `CommandPackage::process_garrison@00948760`'s one call,
/// `Group::action_garrison(g, ox, whom, queued, 0)`
/// ([`sim::Sim::group_action_garrison`]).
///
/// The building is `whom`'s object `ox`; `process_garrison` drops a
/// command whose building is dead, and the group is still pushed, as
/// `process_group` forces it.
///
/// Returns the group's size, 0 when no listed object is a live unit of
/// `who` in the simulation. The same seams as [`group_move_to`]'s.
pub fn group_garrison(
    built: &mut Built,
    who: i32,
    objects: &[i16],
    ox: i32,
    whom: i32,
    queued: i32,
) -> usize {
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    for &o in objects {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    let b = i16::try_from(ox)
        .ok()
        .and_then(|o| built.sim.building_by_o(whom as sim::Player, o));
    if let Some(b) = b {
        built
            .sim
            .command()
            .group_action_garrison(&g, b, queue_pos(queued));
    }
    g.list.len()
}

/// A `group` command (0x00) and the `form` (0x03) behind it, into the
/// simulation the way the turn pump walks them (`docs/COMMANDS.md` §3;
/// `docs/GOLDEN.md` §22) — [`group_move_to`]'s group, then
/// `CommandPackage::process_form@00949d90`'s one call,
/// `Group::action_form(g, form, rotate, queued, g, 0)`
/// ([`sim::Sim::group_action_form`]).
///
/// Returns the group's size, 0 when no listed object is a live unit of
/// `who` in the simulation. The same seams as [`group_move_to`]'s.
pub fn group_form(
    built: &mut Built,
    who: i32,
    objects: &[i16],
    form: i32,
    rotate: i32,
    queued: i32,
) -> usize {
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    for &o in objects {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    built
        .sim
        .command()
        .group_action_form(&g, form, rotate, queue_pos(queued));
    g.list.len()
}

/// A `group` command (0x00) and the `attack` (0x04) behind it, into the
/// simulation the way the turn pump walks them (`docs/COMMANDS.md` §3;
/// `docs/GOLDEN.md` §23) — [`group_move_to`]'s group, then
/// `CommandPackage::process_attack@00949c30`'s one call,
/// `Group::action_attack(g, ox, whom, mandatory 1, queued, ignore)`
/// ([`sim::Sim::group_action_attack`]).
///
/// The target is `whom`'s object `ox`, a unit or a building.
/// `process_attack` hands the command on when the target's object is
/// active (or either index is negative, which `action_attack` then drops
/// on its `o < 0` gate), so a target that is no live object of the
/// simulation gives no order, and the group is still pushed, as
/// `process_group` forces it. **`mandatory` is 1**: a player's click
/// names its target, and the `find_melee_target` retarget is the AI's
/// `engagement` alone (`docs/GROUPS.md` §10).
///
/// **A group of buildings is marked** ([`building_attack`]; item 5653,
/// `docs/GROUPS.md` §10.1).
///
/// Returns the group's size, 0 when no listed object is a live unit or
/// building of `who` in the simulation. The same seams as
/// [`group_move_to`]'s.
pub fn group_attack(
    built: &mut Built,
    who: i32,
    objects: &[i16],
    ox: i32,
    whom: i32,
    ignore: i32,
    queued: i32,
) -> usize {
    if led_by_a_building(built, who, objects) {
        return building_attack(built, who, objects, ox, whom);
    }
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    for &o in objects {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    let target = i16::try_from(ox).ok().and_then(|o| {
        unit_numbered(built, whom, o)
            .map(sim::combat::Obj::Unit)
            .or_else(|| {
                built
                    .sim
                    .building_by_o(whom as sim::Player, o)
                    .map(sim::combat::Obj::Building)
            })
    });
    if let Some(t) = target {
        built
            .sim
            .command()
            .group_action_attack(&g, t, true, queue_pos(queued), ignore);
    }
    g.list.len()
}

/// [`group_attack`] on the player's own buildings
/// ([`sim::Sim::group_action_attack_buildings`]). **The group is pushed
/// whatever the target**, as `process_group` runs before
/// `process_attack`'s test of the target's slot.
///
/// Returns the number of the player's live buildings named.
fn building_attack(built: &mut Built, who: i32, buildings: &[i16], ox: i32, whom: i32) -> usize {
    let player = who as sim::Player;
    let list: Vec<usize> = buildings
        .iter()
        .filter_map(|&o| built.sim.building_by_o(player, o))
        .collect();
    built.sim.command().push_command_buildings(player, &list);
    let target = i16::try_from(ox).ok().and_then(|o| {
        listed_unit(built, whom, o)
            .map(sim::combat::Obj::Unit)
            .or_else(|| {
                let b = built.sim.building_by_o(whom as sim::Player, o)?;
                Some(sim::combat::Obj::Building(b))
            })
    });
    if let Some(t) = target {
        built
            .sim
            .command()
            .group_action_attack_buildings(player, &list, t);
    }
    list.len()
}

/// A `group` and the `siege_attack` (0x05) behind it (item 5530):
/// [`group_attack`]'s group and target, then
/// `CommandPackage::process_siege_attack@00949ae0`'s one call,
/// [`sim::Sim::group_action_siege_attack`]. A group led by a building does
/// nothing (`action_siege_attack@00706ff0`'s `+0x49`), and is no unit's here.
///
/// **A target whose slot is closed gives no order** (:45-:47, `+8 & 1`; item
/// 5569, `docs/CLIENT_INPUT.md` §128.5), so the target is a
/// [`listed_unit`] or a standing building. A negative one enters the action,
/// which returns at once.
///
/// Returns the group's size, as [`group_attack`] does.
pub fn group_siege_attack(
    built: &mut Built,
    who: i32,
    objects: &[i16],
    ox: i32,
    whom: i32,
    queued: i32,
) -> usize {
    let mut g = sim::groups::group::Group::stack(who as sim::Player);
    for &o in objects {
        if let Some(u) = listed_unit(built, who, o) {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    let target = i16::try_from(ox).ok().and_then(|o| {
        listed_unit(built, whom, o)
            .map(sim::combat::Obj::Unit)
            .or_else(|| {
                let b = built.sim.building_by_o(whom as sim::Player, o)?;
                Some(sim::combat::Obj::Building(b))
            })
    });
    if let Some(t) = target {
        built
            .sim
            .command()
            .group_action_siege_attack(&g, t, queue_pos(queued));
    }
    g.list.len()
}

/// A `group` of units and the `eject_all` (0x1a) behind it (item 5530):
/// `Group::action_eject_all@00710b40` walks its members last first
/// whatever they are, so each that carries others puts them down
/// ([`sim::Sim::group_action_eject_all`]).
///
/// Returns the group's size, as [`group_attack`] does.
pub fn group_eject_units(built: &mut Built, who: i32, objects: &[i16]) -> usize {
    let mut g = sim::groups::group::Group::stack(who as sim::Player);
    for &o in objects {
        if let Some(u) = listed_unit(built, who, o) {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    built.sim.command().group_action_eject_all(&g);
    g.list.len()
}

/// A `group` and one `stop_spell` (0x1d) behind it (item 5530), the
/// command [`group_stop_spell`] sends once a member.
///
/// Returns the group's size, as [`group_attack`] does.
fn stop_spell(built: &mut Built, who: i32, objects: &[i16]) -> usize {
    let mut g = sim::groups::group::Group::stack(who as sim::Player);
    for &o in objects {
        if let Some(u) = listed_unit(built, who, o) {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    built.sim.command().group_action_stop_spell(&g);
    g.list.len()
}

/// A `group` command (0x00) and the `flight` (0x1c) behind it, into the
/// simulation the way the turn pump walks them (`docs/COMMANDS.md` §3;
/// `docs/GOLDEN.md` §25) — [`group_attack`]'s group, then
/// `CommandPackage::process_flight@00947db0`'s one call,
/// `Group::action_flight(g, ox, whom, orders, shift, ctrl, alt)`
/// ([`sim::Sim::group_action_flight`]).
///
/// `orders` is the command's: `MOVE_TO` (1) sends the aircraft home to
/// the base `ox`, `ATTACK` (10) at the target `ox`. The target is `whom`'s
/// object, a unit or a building; one this simulation cannot name gives no
/// order, and the group is still pushed, as `process_group` forces it
/// (run223's block 622). `shift`, `ctrl` and `alt` are 0 on the DLL's
/// call, and `action_flight` reads none of them on the arms here.
///
/// Returns the group's size, 0 when no listed object is a live unit of
/// `who` in the simulation.
pub fn group_flight(
    built: &mut Built,
    who: i32,
    objects: &[i16],
    ox: i32,
    whom: i32,
    orders: i32,
) -> usize {
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    for &o in objects {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    let target = i16::try_from(ox).ok().and_then(|o| {
        unit_numbered(built, whom, o)
            .map(sim::combat::Obj::Unit)
            .or_else(|| {
                built
                    .sim
                    .building_by_o(whom as sim::Player, o)
                    .map(sim::combat::Obj::Building)
            })
    });
    let kind = match orders {
        1 => Some(sim::groups::group::Flight::Home),
        10 => Some(sim::groups::group::Flight::Strike),
        _ => None,
    };
    if let (Some(t), Some(k)) = (target, kind) {
        built.sim.command().group_action_flight(&g, t, k);
    }
    g.list.len()
}

/// A `group` command (0x00) and the `build` (0x19) behind it, into the
/// simulation the way the turn pump walks them (`docs/COMMANDS.md` §3;
/// `docs/GOLDEN.md` §26) — [`group_attack`]'s group, then
/// `CommandPackage::process_build@00948110`'s one call,
/// `Group::action_build(g, x, y, x2, y2, type, queued)`
/// ([`sim::Sim::group_action_build`]).
///
/// `build` is the command's `TypeIndex`; the building record is its
/// offset from [`crate::load::BASE_BUILDTYPES`], since the loader keeps
/// record index as identity. `action_build` reads only the first point,
/// so the command's `x2`/`y2` are not carried. A type that is no
/// building record gives no site, and the group is still pushed, as
/// `process_group` forces it.
///
/// Returns the group's size, 0 when no listed object is a live unit of
/// `who` in the simulation.
pub fn group_build(
    built: &mut Built,
    who: i32,
    objects: &[i16],
    at: Pos,
    build: i32,
    queued: i32,
) -> usize {
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    for &o in objects {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    let record = usize::try_from(build - crate::load::BASE_BUILDTYPES)
        .ok()
        .filter(|&r| r < built.sim.tables.build_types.len());
    if let Some(ty) = record {
        built
            .sim
            .command()
            .group_action_build(&g, at, ty, queue_pos(queued));
    }
    g.list.len()
}

/// A `group` command (0x00) and the `spell` (0x17) behind it
/// (`docs/COMMANDS.md` §3; `docs/GOLDEN.md` §27) — [`group_attack`]'s
/// group, then `CommandPackage::process_spell@00948340`'s one call,
/// `Group::action_spell(g, type, ox, whom, x, y)` when the target is
/// `(−1, −1)` or active ([`sim::Sim::group_action_spell`]).
///
/// Returns the group's size, 0 when no listed object is a live unit of
/// `who` in the simulation.
#[allow(clippy::too_many_arguments)] // the command's six fields and the harness
pub fn group_spell(
    built: &mut Built,
    who: i32,
    objects: &[i16],
    spell: i32,
    ox: i32,
    whom: i32,
    at: Pos,
) -> usize {
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    for &o in objects {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    let target = i16::try_from(ox).ok().and_then(|o| {
        unit_numbered(built, whom, o)
            .map(sim::combat::Obj::Unit)
            .or_else(|| {
                built
                    .sim
                    .building_by_o(whom as sim::Player, o)
                    .map(sim::combat::Obj::Building)
            })
    });
    built
        .sim
        .command()
        .group_action_spell(&g, spell, target, at);
    g.list.len()
}

/// A `group` command (0x00) and the `set_transport` (0x0e) behind it
/// (`docs/COMMANDS.md` §3; `docs/GOLDEN.md` §28) — [`group_spell`]'s
/// group, then `CommandPackage::process_set_transport@00948f60`'s one call,
/// `Group::action_set_transport(g, flag)@007024b0`
/// ([`sim::Sim::set_transport`]): every active member that can ever
/// transport has its auto-transport bit set, or cleared for a flag of 0,
/// and a leader whose transport level is 0 forces the flag to 0. It lays no
/// order and spends no draw. `action_begin`, the call before the loop,
/// zeroes a field of the group's that nothing here reads.
///
/// Returns the group's size, 0 when no listed object is a live unit of
/// `who` in the simulation.
pub fn group_set_transport(built: &mut Built, who: i32, objects: &[i16], flag: i32) -> usize {
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    for &o in objects {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    built
        .sim
        .command()
        .set_transport(player, &g.list, flag != 0);
    g.list.len()
}

/// A `group` command (0x00) and the `stance` (0x02) behind it (item 2165,
/// `docs/GOLDEN.md` §79) — [`group_set_transport`]'s group, then
/// `CommandPackage::process_stance@00949ed0`'s one call, unchecked:
/// `Group::action_stance(g, stance)@0070d440`
/// ([`sim::Sim::group_action_stance`]).
///
/// Returns the group's size, 0 when no listed object is a live unit of
/// `who` in the simulation.
pub fn group_stance(built: &mut Built, who: i32, objects: &[i16], stance: i32) -> usize {
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    for &o in objects {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    built.sim.command().group_action_stance(&g, stance);
    g.list.len()
}

/// **A stance press on the package's group** (item 4282,
/// `docs/CLIENT_INPUT.md` §27): `CommandPackage::process_stance@00949ed0`'s
/// `Group::action_stance(g, stance)@0070d440`. A group of buildings (every
/// object 2000 and up) takes the building arm,
/// [`sim::Sim::action_stance_buildings`], with the group pushed as
/// `process_group` pushes one; any other takes [`group_stance`].
///
/// Returns the members written, or the unit group's size.
pub fn group_stance_any(built: &mut Built, who: i32, objects: &[i16], stance: i32) -> usize {
    let player = who as sim::Player;
    if !objects.is_empty() && objects.iter().all(|&o| o >= 2000) {
        let list: Vec<usize> = objects
            .iter()
            .filter_map(|&o| built.sim.building_by_o(player, o))
            .collect();
        if list.is_empty() {
            return 0;
        }
        built.sim.command().push_command_buildings(player, &list);
        return built.sim.command().action_stance_buildings(&list, stance);
    }
    group_stance(built, who, objects, stance)
}

/// A `group` command (0x00) and the `swarm_around` (0x06) behind it
/// (`docs/COMMANDS.md` §3; `docs/GOLDEN.md` §29) — [`group_spell`]'s
/// group, then `CommandPackage::process_swarm_around@00949970`'s one call,
/// `Group::action_swarm_around(ox, whom, queued, orders, 1)` when the
/// target is `(−1, −1)` or active ([`sim::Sim::group_swarm_around`]). A
/// player's repair is this command with `orders` `REPAIR` (13).
///
/// Returns the group's size, 0 when no listed object is a live unit of
/// `who` in the simulation.
pub fn group_swarm_around(
    built: &mut Built,
    who: i32,
    objects: &[i16],
    ox: i32,
    whom: i32,
    queued: i32,
    orders: i32,
) -> usize {
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    for &o in objects {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    let site = i16::try_from(ox)
        .ok()
        .and_then(|o| built.sim.building_by_o(whom as sim::Player, o));
    if let (Some(b), Ok(orders)) = (site, u8::try_from(orders)) {
        built
            .sim
            .command()
            .group_swarm_around(&g, b, queue_pos(queued), orders);
    }
    g.list.len()
}

/// A `group` of buildings (0x00) and the `alarm` (0x1b) behind it —
/// `CommandPackage::process_alarm@00947ef0`'s one call,
/// `Group::action_alarm@0070ec30` ([`sim::Sim::action_alarm`]): the
/// City's alarm button (item 1167, `docs/GOLDEN.md` §49). The command's
/// `process_group` pushes the building group into the pool first
/// ([`sim::Sim::push_command_buildings`]), as [`group_buildmask`]'s does.
///
/// Returns the number of the player's live buildings named.
pub fn group_alarm(built: &mut Built, who: i32, buildings: &[i16]) -> usize {
    let player = who as sim::Player;
    let list: Vec<usize> = buildings
        .iter()
        .filter_map(|&o| built.sim.building_by_o(player, o))
        .collect();
    if list.is_empty() {
        return 0;
    }
    built.sim.command().push_command_buildings(player, &list);
    built.sim.command().action_alarm(player, &list);
    list.len()
}

/// A `group` command (0x00) and the `gather` (0x13) behind it —
/// [`group_swarm_around`]'s group, then `CommandPackage::process_gather@
/// 009488b0`'s one call, `Group::action_gather(ox, queued)` when `ox` is
/// negative or the player's building `ox` is active (`+8 & 1`)
/// ([`sim::Sim::group_gather`]), item 1167, `docs/GOLDEN.md` §49. The
/// building is the group's own player's: the command carries no `whom`.
///
/// Returns the group's size, 0 when no listed object is a live unit of
/// `who` in the simulation.
pub fn group_gather(built: &mut Built, who: i32, objects: &[i16], ox: i32, queued: i32) -> usize {
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    for &o in objects {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    let site = i16::try_from(ox)
        .ok()
        .and_then(|o| built.sim.building_by_o(player, o))
        .filter(|&b| built.sim.buildings[b].alive);
    if let Some(b) = site {
        built.sim.command().group_gather(&g, b, queue_pos(queued));
    }
    g.list.len()
}

/// A `group` of buildings (0x00) and the `eject_all` (0x1a) behind it —
/// `CommandPackage::process_eject_all@00947fe0`'s one call,
/// `Group::action_eject_all(g, back_to_work, who, eject_o, eject_who)`
/// ([`sim::Sim::action_eject_all`]), with `who −1, eject_o −1, eject_who
/// −1`: the Eject button's `back_to_work` 0 (`docs/GOLDEN.md` §21), Back to
/// Work's 1 (item 5577, `docs/CLIENT_INPUT.md` §131).
///
/// SEAM: the command's `process_group` pushes the building group into the
/// pool, which this crate's pool of units does not hold; no capture on
/// file pushes a group after an eject.
///
/// Returns the number of the player's live buildings named.
pub fn group_eject_all(built: &mut Built, who: i32, buildings: &[i16], back_to_work: i32) -> usize {
    let player = who as sim::Player;
    let list: Vec<usize> = buildings
        .iter()
        .filter_map(|&o| built.sim.building_by_o(player, o))
        .collect();
    if list.is_empty() {
        return 0;
    }
    built.sim.command().push_command_buildings(player, &list);
    built
        .sim
        .command()
        .action_eject_all(back_to_work, player, &list, -1, -1);
    list.len()
}

/// The `eject_all` (0x1a) that names another slot's building
/// ([`sim::Sim::action_eject_from`]): `true` when the building stands and
/// held a unit of `who`'s.
fn eject_from(built: &mut Built, who: i32, eject_o: i32, eject_who: i32) -> bool {
    let slot = |s: i32| sim::Player::try_from(s).ok();
    let (Some(who), Some(whose), Ok(o)) = (slot(who), slot(eject_who), i16::try_from(eject_o))
    else {
        return false;
    };
    let Some(b) = built.sim.building_by_o(whose, o) else {
        return false;
    };
    let sim = &built.sim;
    let held = sim.buildings[b].garrison.iter();
    let any = held.clone().any(|&u| sim.units[u].owner == who);
    built.sim.command().action_eject_from(who, b);
    any
}

/// A `group` of buildings (0x00) and the `buildmask` (0x21) behind it —
/// `CommandPackage::process_buildmask@00947680`'s one call,
/// `Group::action_buildmask(g, buildmask, set)` ([`sim::Sim::action_buildmask`]),
/// which toggles and never reads `set` (`docs/GOLDEN.md` §32). The repeat
/// button's mask is 0x80.
///
/// The command's `process_group` pushes the building group into the pool
/// first (`Groups::push_group@0070f9e0`, called at `0x94a6cf`;
/// [`sim::Sim::push_command_buildings`]): run281's slot 0 holds `[2007]`
/// from 1442, a slot `Groups::get_open_slot@006fa460` counts as open.
///
/// Returns the number of the player's live buildings named.
pub fn group_buildmask(built: &mut Built, who: i32, buildings: &[i16], mask: i32) -> usize {
    let player = who as sim::Player;
    let list: Vec<usize> = buildings
        .iter()
        .filter_map(|&o| built.sim.building_by_o(player, o))
        .collect();
    if list.is_empty() {
        return 0;
    }
    built.sim.command().push_command_buildings(player, &list);
    built.sim.command().action_buildmask(&list, mask);
    list.len()
}

/// **`CommandPackage::process_queue_up@00948230`** on a group of the
/// player's own buildings: `process_group`'s group, then
/// `Group::action_queue_up@006fdbb0(type, num)` — a unit's button
/// (`GroupOut::issue_queue_up@00708c90`, item 877, `docs/GOLDEN.md` §33)
/// or a technology's (item 883, §35). `ty` is the original's `TypeIndex`,
/// mapped onto this crate's unit type through the tree the harness built,
/// or onto the tree's technology ([`sim::Sim::action_queue_research`]).
///
/// The command's building group is seated in the pool whole, in the
/// command's order (item 888, `docs/GOLDEN.md` §37).
///
/// SEAM: a building type's arm (its `build_flags & 4` upgrade) is not
/// mapped.
///
/// Returns the entries laid.
pub fn group_queue_up(built: &mut Built, who: i32, buildings: &[i16], ty: i32, num: i32) -> usize {
    let player = who as sim::Player;
    let list: Vec<usize> = buildings
        .iter()
        .filter_map(|&o| built.sim.building_by_o(player, o))
        .collect();
    // `DISBAND`, a craft: the research arm on its own entry (item 3918,
    // `docs/GOLDEN.md` §165).
    if ty == sim::cities::queue_disband::DISBAND {
        if list.is_empty() {
            return 0;
        }
        built.sim.command().push_command_buildings(player, &list);
        return built.sim.command().action_queue_disband(&list);
    }
    let unit = (0..built.unit_tree.len())
        .find(|&t| built.type_index.get(built.unit_tree[t]).copied() == Some(ty));
    let tech = (0..built.type_index.len()).find(|&t| {
        built.type_index[t] == ty
            && built
                .sim
                .tables
                .tech_tree
                .types
                .get(t)
                .is_some_and(|_| built.sim.tables.tech_tree.kind(t).is_tech())
    });
    if list.is_empty() || (unit.is_none() && tech.is_none()) {
        return 0;
    }
    built.sim.command().push_command_buildings(player, &list);
    match (unit, tech) {
        (Some(unit), _) => built.sim.command().action_queue_up(&list, unit, num),
        (None, Some(t)) => built.sim.command().action_queue_research(&list, t),
        (None, None) => 0,
    }
}

/// **`CommandPackage::process_gather_point@00948510`** on a group of the
/// player's own buildings: `process_group`'s group, then
/// `Group::action_gather_point@006ff1b0(x, y, action, add_to_end)`
/// ([`sim::Sim::action_gather_point`]) — the rally point (item 928,
/// `docs/GOLDEN.md` §39). `x` or `y` below 0 is the Clear. The command's
/// building group is seated in the pool whole, as every building command's
/// is (run312's 618, 652 and 702).
///
/// Returns the number of the player's live buildings named.
pub fn group_gather_point(
    built: &mut Built,
    who: i32,
    buildings: &[i16],
    at: Pos,
    action: i32,
    add_to_end: bool,
) -> usize {
    let player = who as sim::Player;
    let list: Vec<usize> = buildings
        .iter()
        .filter_map(|&o| built.sim.building_by_o(player, o))
        .collect();
    if list.is_empty() {
        return 0;
    }
    built.sim.command().push_command_buildings(player, &list);
    built
        .sim
        .command()
        .action_gather_point(player, &list, at, action, add_to_end);
    list.len()
}

/// **`CommandPackage::process_launch_patrol@00949230`** on the player's
/// own buildings: a right-click on the ground with an Airbase selected,
/// `Group::action_launch_patrol(x, y, queue, shift, ctrl, alt)`
/// ([`sim::Sim::group_action_launch_patrol`]), after `process_group`'s push
/// of the building group (item 976, `docs/GOLDEN.md` §42). `all` is the
/// shift-click's `QUEUE_LAST` and shift; plain, `QUEUE_NEW` and none.
/// `keys`' ctrl and alt are the command's own bytes (item 1009,
/// `docs/GOLDEN.md` §43); its shift is `all`'s.
///
/// Returns the number of the player's live buildings named.
pub fn group_launch_patrol(
    built: &mut Built,
    who: i32,
    buildings: &[i16],
    at: Pos,
    all: bool,
    keys: sim::air::airbase::Keys,
) -> usize {
    let queue = if all { QueuePos::Last } else { QueuePos::New };
    let keys = sim::air::airbase::Keys { shift: all, ..keys };
    launch_patrol(built, who, buildings, at, queue, keys)
}

/// [`group_launch_patrol`] with the command's queue and shift each its own
/// byte: the airstrike's pick writes shift 0 whatever its queue
/// (`docs/CLIENT_INPUT.md` §80.9; item 5498).
fn launch_patrol(
    built: &mut Built,
    who: i32,
    buildings: &[i16],
    at: Pos,
    queue: QueuePos,
    keys: sim::air::airbase::Keys,
) -> usize {
    let player = who as sim::Player;
    let list: Vec<usize> = buildings
        .iter()
        .filter_map(|&o| built.sim.building_by_o(player, o))
        .collect();
    if list.is_empty() {
        return 0;
    }
    built.sim.command().push_command_buildings(player, &list);
    built
        .sim
        .command()
        .group_action_launch_patrol(&list, at, queue, keys);
    list.len()
}

/// [`launch_patrol`] on a group of units: a Carrier's planes (item 5515,
/// `docs/CLIENT_INPUT.md` §110.6).
fn launch_patrol_units(
    built: &mut Built,
    who: i32,
    units: &[i16],
    at: Pos,
    queue: QueuePos,
    keys: sim::air::airbase::Keys,
) -> usize {
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    for &o in units {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    built
        .sim
        .command()
        .group_action_launch_patrol_units(&g.list, at, queue, keys);
    g.list.len()
}

/// **`CommandPackage::process_recall@00947bd0`** on the player's own
/// buildings: `OPTION_AIRBASE_RECALL` with an Airbase selected, the
/// selection's `group` and a `recall` (0x23), whose `Group::action_recall`
/// building arm is [`sim::Sim::group_action_recall_buildings`] (item 3912,
/// `docs/GOLDEN.md` §159).
///
/// Returns the number of the player's live buildings named.
pub fn group_recall(built: &mut Built, who: i32, buildings: &[i16]) -> usize {
    let player = who as sim::Player;
    let list: Vec<usize> = buildings
        .iter()
        .filter_map(|&o| built.sim.building_by_o(player, o))
        .collect();
    if list.is_empty() {
        return 0;
    }
    built.sim.command().push_command_buildings(player, &list);
    built
        .sim
        .command()
        .group_action_recall_buildings(player, &list);
    list.len()
}

/// **`CommandPackage::process_scramble@00947ae0`** on the player's own
/// buildings: `OPTION_AIRBASE_SCRAMBLE`, a `scramble` (0x24), whose entry
/// is [`sim::Sim::group_action_scramble`] (item 3912, `docs/GOLDEN.md`
/// §159).
///
/// Returns the number of the player's live buildings named.
pub fn group_scramble(built: &mut Built, who: i32, buildings: &[i16]) -> usize {
    let player = who as sim::Player;
    let list: Vec<usize> = buildings
        .iter()
        .filter_map(|&o| built.sim.building_by_o(player, o))
        .collect();
    if list.is_empty() {
        return 0;
    }
    built.sim.command().push_command_buildings(player, &list);
    built.sim.command().group_action_scramble(&list);
    list.len()
}

/// **`CommandPackage::process_city_gather@00948a10`** on the player's own
/// buildings: a City panel's gather button, `OPTION_VILLAGE_GATHER_ALL`
/// with `kind` −1 (item 3915, `docs/GOLDEN.md` §162). `Options::
/// do_city_gather@0071cdb0` issues it when the selection is of buildings,
/// one of them takes a gather point (`COUNT_GATHER_POINT`) and one is a
/// `VILLAGE` (`COUNT_TYPE` 0x19e); its entry is [`sim::Sim::
/// group_action_city_gather`].
///
/// Returns the number of the player's live buildings named.
pub fn group_city_gather(built: &mut Built, who: i32, buildings: &[i16], kind: i32) -> usize {
    let player = who as sim::Player;
    let list: Vec<usize> = buildings
        .iter()
        .filter_map(|&o| built.sim.building_by_o(player, o))
        .collect();
    if list.is_empty() {
        return 0;
    }
    built.sim.command().push_command_buildings(player, &list);
    built.sim.command().group_action_city_gather(&list, kind);
    list.len()
}

/// **`CommandPackage::process_stop_spell@00947cc0`** on the player's own
/// units: `OPTION_QUEUE` with a caster selected (item 3913,
/// `docs/GOLDEN.md` §160). `Options::exec@007188c0`'s 0xa6 arm walks the
/// selection and, for each member that is a unit with `num_queued`
/// (`+0xa0`) 0, calls `GroupOut::issue_stop_spell@00708a20` on the whole
/// selection: a `group` and a one-byte `stop_spell` (0x1d) apiece, each
/// processed as [`sim::Sim::group_action_stop_spell`].
///
/// SEAM: a unit's own queue (a carrier's `num_queued`), whose member takes
/// `UnitOut::issue_unqueue` instead; no staging presses stop on run1066's carrier.
///
/// Returns the number of commands processed.
pub fn group_stop_spell(built: &mut Built, who: i32, objects: &[i16]) -> usize {
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    for &o in objects {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    let n = g.list.len();
    for _ in 0..n {
        let mut once = g.clone();
        if !built.sim.command().push_group(&mut once, true) {
            return 0;
        }
        built.sim.command().group_action_stop_spell(&once);
    }
    n
}

/// **`CommandPackage::process_disband@00948660`** on the player's own
/// units: `OPTION_DISBAND` with the seat's units selected (item 3914,
/// `docs/GOLDEN.md` §161). `Options::exec@007188c0`'s 0xf arm calls
/// `Options::do_disband@0071df20(0)` once on the selection: after
/// `GroupOut::validate_disband` (0 for a unit group) it issues one `group`
/// and one `disband` (0x15, `all` 0), processed as
/// [`sim::Sim::group_action_disband`].
///
/// Returns the number of members disbanded, or queued a `DISBAND`.
pub fn group_disband(built: &mut Built, who: i32, objects: &[i16], all: bool) -> usize {
    let player = who as sim::Player;
    // A selection of buildings is a building group (`+0x49`): the pump's
    // `process_group` pushes it and `action_disband` takes its building
    // arms (item 3994, `docs/GOLDEN.md` §187). `Options::do_disband`
    // issues nothing when `validate_disband` refuses.
    let buildings: Vec<usize> = objects
        .iter()
        .filter_map(|&o| built.sim.building_by_o(player, o))
        .collect();
    if !buildings.is_empty() {
        if built.sim.disband_refused(&buildings) {
            return 0;
        }
        built
            .sim
            .command()
            .push_command_buildings(player, &buildings);
        return built
            .sim
            .command()
            .group_action_disband_buildings(&buildings, all);
    }
    let mut g = sim::groups::group::Group::stack(player);
    for &o in objects {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    built.sim.command().group_action_disband(&g, all)
}

/// **`CommandPackage::process_unitmask@00947790`** (item 4291,
/// `docs/CLIENT_INPUT.md` §31): `process_group`'s push of the selection's
/// units, then `Group::action_unitmask(mask, set)` on it
/// ([`sim::Sim::group_action_unitmask`]). A group of buildings takes no
/// arm of it, so a selection of buildings acts on nothing.
///
/// Returns the number of members toggled.
pub fn group_unitmask(built: &mut Built, who: i32, objects: &[i16], mask: i32) -> usize {
    let player = who as sim::Player;
    let mut g = sim::groups::group::Group::stack(player);
    for &o in objects {
        let unit = listed_unit(built, who, o);
        if let Some(u) = unit {
            built.sim.group_add(&mut g, u);
        }
    }
    if g.list.is_empty() || !built.sim.command().push_group(&mut g, true) {
        return 0;
    }
    built.sim.command().group_action_unitmask(&g, mask)
}

/// **`CommandPackage::process_flight@00947db0`** on the player's own
/// buildings: an Airbase's right-click on an enemy, or on another base of
/// its own, `issue_flight` on the building group itself, whose
/// `Group::action_flight@006fb260` is `action_launch_flight`
/// ([`sim::Sim::group_action_launch_flight`]), after `process_group`'s push
/// of the building group (item 976, `docs/GOLDEN.md` §42). `orders` is the
/// command's, `ATTACK` (10) on an enemy and `MOVE_TO` (1) on a base (item
/// 1009, §43); `keys` its shift, ctrl and alt bytes.
///
/// Returns the number of the player's live buildings named.
pub fn group_launch_flight(
    built: &mut Built,
    who: i32,
    buildings: &[i16],
    ox: i32,
    whom: i32,
    orders: i32,
    keys: sim::air::airbase::Keys,
) -> usize {
    let player = who as sim::Player;
    let list: Vec<usize> = buildings
        .iter()
        .filter_map(|&o| built.sim.building_by_o(player, o))
        .collect();
    if list.is_empty() {
        return 0;
    }
    built.sim.command().push_command_buildings(player, &list);
    let target = i16::try_from(ox).ok().and_then(|o| {
        if o >= 2000 {
            built
                .sim
                .building_by_o(whom as sim::Player, o)
                .map(sim::combat::Obj::Building)
        } else {
            built
                .sim
                .unit_by_o(whom as sim::Player, o)
                .map(sim::combat::Obj::Unit)
        }
    });
    let kind = match orders {
        1 => Some(sim::groups::group::Flight::Home),
        10 => Some(sim::groups::group::Flight::Strike),
        _ => None,
    };
    if let (Some(t), Some(k)) = (target, kind) {
        built
            .sim
            .command()
            .group_action_launch_flight(player, &list, t, k, keys);
    }
    list.len()
}

/// **`CommandPackage::process_unqueue@009466f0`** on one of the player's
/// own buildings: `Build::action_unqueue@00620280(p)`
/// ([`sim::Sim::action_unqueue`]), the cancel (item 884, `docs/GOLDEN.md`
/// §34). The command carries no `group` — `CommandManager::
/// issue_unqueue@00942c40` writes `[who][o][p][uid]`, 15 bytes under the
/// emulator — so it seats nothing in the pool. `p` is the slot, or the
/// selector's negatives (−1 the last, −5 five, −10 all).
///
/// `process_unqueue`'s unit arm is [`unqueue_unit`] (item 3981).
/// SEAM: the `uid` test.
///
/// Returns the number of the player's live buildings named, 0 or 1: a
/// single cancel on an infinite queue acts and removes nothing.
pub fn unqueue(built: &mut Built, who: i32, o: i32, p: i32) -> usize {
    let Some(b) = i16::try_from(o)
        .ok()
        .and_then(|o| built.sim.building_by_o(who as sim::Player, o))
    else {
        return 0;
    };
    built.sim.command().action_unqueue(b, p);
    1
}

/// **`CommandPackage::process_unqueue@009466f0`'s unit arm** (item 3981,
/// `docs/AI.md` §413): `units[who][o]` active, then `Unit::action_unqueue
/// @005e1f20(1)` ([`sim::Sim::unit_action_unqueue`]) — one plane off a
/// carrier's own queue, its price back. `@unqueueunit`'s entry.
///
/// SEAM: the command's `uid` test; the staging names the unit it means.
///
/// Returns 1 for a live unit of `who`, else 0.
pub fn unqueue_unit(built: &mut Built, who: i32, o: i16) -> usize {
    let Some(u) = built.sim.unit_by_o(who as sim::Player, o) else {
        return 0;
    };
    if !built.sim.units[u].alive() {
        return 0;
    }
    built.sim.command().unit_action_unqueue(u, true);
    1
}

/// Whether the group the package's objects make is one of buildings:
/// `Group::add@00714350`'s first-kind gate, the first object kept.
fn led_by_a_building(built: &Built, who: i32, objects: &[i16]) -> bool {
    objects
        .iter()
        .find_map(|&o| {
            if o >= sim::units::unit::BUILD_BASE {
                built.sim.building_by_o(who as sim::Player, o).map(|_| true)
            } else {
                listed_unit(built, who, o).map(|_| false)
            }
        })
        .unwrap_or(false)
}

/// A command's shift, ctrl and alt as the airbase's entries read them.
fn keys(shift: i32, ctrl: i32, alt: i32) -> sim::air::airbase::Keys {
    sim::air::airbase::Keys {
        shift: shift != 0,
        ctrl: ctrl != 0,
        alt: alt != 0,
    }
}

/// What one frame's commands did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Applied {
    /// Orders actually enqueued on a simulation unit.
    pub orders: usize,
    /// Commands the harness understood but could not act on, by name and
    /// reason — the honest half of the report. A command counted here is a
    /// named gap, not a silent drop.
    pub skipped: BTreeMap<(&'static str, &'static str), usize>,
}

impl Applied {
    fn skip(&mut self, cmd: &Command, why: &'static str) {
        *self.skipped.entry((cmd.name(), why)).or_default() += 1;
    }

    /// Fold another frame's result into this one.
    pub fn merge(&mut self, other: &Applied) {
        self.orders += other.orders;
        for (k, n) in &other.skipped {
            *self.skipped.entry(*k).or_default() += n;
        }
    }

    pub fn skipped_total(&self) -> usize {
        self.skipped.values().sum()
    }
}

/// Rebuild the group that a hot key copies from the selected live objects.
/// The first member fixes the kind. A repeated selection must still name
/// the same object instance even if its original number has been reused.
fn push_hotkey_group(built: &mut Built, player: sim::Player, received: &[(i16, u16)]) -> bool {
    let mut units = sim::groups::group::Group::stack(player);
    let mut buildings = Vec::new();
    for &(o, uid) in received {
        if o >= sim::units::unit::BUILD_BASE {
            if units.list.is_empty()
                && let Some(b) = built.sim.building_by_o(player, o)
                && built.sim.buildings[b].uid == uid
            {
                buildings.push(b);
            }
        } else if buildings.is_empty()
            // `process_group@0094a0c0:144`: the slot's bit beside the uid
            // (item 5431, the ledger's A-12: `unit_by_o` asked hit points
            // first, so the bit item 5401 added here was never read).
            && let Some(u) = built.sim.unit_by_o_open(player, o)
            && built.sim.units[u].uid == uid
        {
            built.sim.group_add(&mut units, u);
        }
    }
    if buildings.is_empty() {
        return !units.list.is_empty() && built.sim.command().push_group(&mut units, true);
    }
    built
        .sim
        .command()
        .push_command_buildings(player, &buildings);
    true
}

/// The stream, with the selection state the commands assume.
///
/// A `group` command sets the issuing player's selection and the
/// unit-targeted commands that follow act on it; `num = 0` — an empty
/// `objects` — means "the same selection as this player's previous group
/// command" (`docs/COMMANDS.md` §3). The selection is therefore *state*, and
/// it has to be carried across frames exactly as the engine carries it.
///
/// Two modes. [`Stream::new`] is the capture replays' stream: `move_to`
/// per selected unit, `queue_up` and `build` skipped, the arms the kept
/// captures' pins were taken under. [`Stream::pump`] is the turn pump's
/// (item 4059, `docs/RECGAME.md` §9): `group` with `move_to`, `queue_up`
/// and `build` go through the command's own entries, the ones the golden
/// chapters issue — [`group_move_to`], [`group_queue_up`], [`group_build`]
/// — and, since item 4179 (a right press on an object), `swarm_around`,
/// `gather`, `garrison` and `attack` through theirs; every other command
/// takes `new`'s arm.
#[derive(Clone)]
pub struct Stream {
    input: Vec<Input>,
    next: usize,
    selection: Vec<Vec<i16>>,
    /// Per player, the objects and uids the last non-empty `group` recorded
    /// (`CommandPackage::last_objects_received`, `last_uids_received`).
    received: Vec<Vec<(i16, u16)>>,
    /// Whether `CommandPackage::group` (`+0xc`) names a group: the last
    /// `group` the receiver took, of whichever slot, had a live object. One
    /// word for the stream, since a solo game and a playback put every
    /// package through the one `local_package` (`docs/CLIENT_INPUT.md` §152).
    grouped: bool,
    pump: bool,
}

impl Stream {
    pub fn new(rec: &RecGame) -> Stream {
        Stream {
            input: input(rec),
            next: 0,
            selection: vec![Vec::new(); 8],
            received: vec![Vec::new(); 8],
            grouped: false,
            pump: false,
        }
    }

    /// The turn pump's stream: `CommandPackage::process_all@0094c500`
    /// walking each package front to back, `process_group` setting the
    /// selection and `process_move_to`, `process_queue_up` and
    /// `process_build` acting on it through the entries this module keeps
    /// for them. A package's `play` is the group's leader, as
    /// `process_group`'s player test requires of a solo game's packages.
    ///
    /// SEAM: each entry pushes its own group, so a package holding one
    /// `group` and two commands behind it pushes two where the original
    /// pushes one; a minted script puts one command behind each `group`.
    pub fn pump(rec: &RecGame) -> Stream {
        Stream {
            pump: true,
            ..Stream::new(rec)
        }
    }

    /// A turn pump's stream with nothing in it yet: the client's, which
    /// [`Stream::push`] feeds as a person issues orders (item 4145).
    pub fn pump_empty() -> Stream {
        Stream {
            input: Vec::new(),
            next: 0,
            selection: vec![Vec::new(); 8],
            received: vec![Vec::new(); 8],
            grouped: false,
            pump: true,
        }
    }

    /// **This stream with the next `n` of its inputs and no more**: its selection
    /// and what it has received kept, so that a copy steps a frame's commands one
    /// at a time and has none of the frame's rest (`walk::arms`).
    pub(crate) fn bounded(&self, n: usize) -> Stream {
        Stream {
            input: self.input[self.next..self.next + n].to_vec(),
            next: 0,
            selection: self.selection.clone(),
            received: self.received.clone(),
            ..*self
        }
    }

    /// One package appended: `order`'s commands encoded as a recording
    /// stores them and decoded back, each an [`Input`] on the order's
    /// frame. The stream is consumed in order, so a package for a frame
    /// already applied is never taken.
    pub fn push(&mut self, order: &crate::recgame::Order) {
        let (frame, play, cmds) = order;
        let bytes = crate::commands::encode(cmds);
        let cmds = crate::commands::decode(&bytes).expect("a package this crate encoded decodes");
        self.input
            .extend(cmds.into_iter().filter(is_input).map(|cmd| Input {
                frame: *frame,
                play: *play,
                who: *play,
                cmd,
            }));
    }

    /// **This stream with the inputs still to come on `frames` left out**
    /// (item 4950, the kinds measure): the inputs already applied, the
    /// selection and the received objects kept, so a walk cloned on a frame
    /// steps on as if those packages had never been sent. Also returns how
    /// many inputs it dropped: none when the stream carries no input on
    /// those frames (a command [`is_input`] refuses, or no package there).
    #[cfg(test)]
    pub(crate) fn without_frames(&self, frames: &[i32]) -> (Stream, usize) {
        let mut s = self.clone();
        let tail = s.input.split_off(s.next);
        let before = tail.len();
        s.input
            .extend(tail.into_iter().filter(|i| !frames.contains(&i.frame)));
        let dropped = before - (s.input.len() - s.next);
        (s, dropped)
    }

    /// What the stream holds, still to come or applied: by frame, player, leader
    /// and command.
    #[cfg(test)]
    pub(crate) fn held(&self) -> Vec<(i32, i32, i32, &Command)> {
        let all = self.input.iter();
        all.map(|i| (i.frame, i.play, i.who, &i.cmd)).collect()
    }

    /// How many input commands the stream holds.
    pub fn len(&self) -> usize {
        self.input.len()
    }

    pub fn is_empty(&self) -> bool {
        self.input.is_empty()
    }

    /// The last frame any command is issued on.
    pub fn last_frame(&self) -> i32 {
        self.input.last().map(|i| i.frame).unwrap_or(0)
    }

    /// Apply every command issued on `frame`, in order.
    ///
    /// Call immediately before the tick that produces the gamelog's
    /// `FRAME frame + 1` (see the module note on the frame convention). The
    /// stream is consumed in order, so `frame` must not go backwards.
    pub fn apply(&mut self, frame: i32, built: &mut Built) -> Applied {
        let mut done = Applied::default();
        while self.next < self.input.len() && self.input[self.next].frame < frame {
            // A frame that was never offered: count it rather than lose it.
            let it = &self.input[self.next];
            let cmd = it.cmd.clone();
            done.skip(&cmd, "frame stepped past");
            self.next += 1;
        }
        while self.next < self.input.len() && self.input[self.next].frame == frame {
            let it = self.input[self.next].clone();
            self.next += 1;
            self.one(&it, built, &mut done);
        }
        done
    }

    fn one(&mut self, it: &Input, built: &mut Built, done: &mut Applied) {
        if self.pump && self.pumped(it, built, done) {
            return;
        }
        match &it.cmd {
            // The selection, which every unit-targeted command below reads.
            Command::Group { who, objects } => {
                let slot = *who as usize;
                if slot >= self.selection.len() {
                    done.skip(&it.cmd, "who out of range");
                    return;
                }
                // `process_group@0094a0c0` :117: a group under another
                // leader than the package's leaves the selection, every
                // table and the package's own `group` word alone (items
                // 5569 and 5660, `docs/CLIENT_INPUT.md` §128.5, §152).
                if i32::from(*who) != it.who {
                    done.skip(&it.cmd, "another slot's group, which the receiver refuses");
                    return;
                }
                if !objects.is_empty() {
                    self.selection[slot] = objects.clone();
                }
                // `process_group@0094a0c0`'s `UnitData::play` write, for
                // the issuing player's own units — a package whose `who` is
                // not its player's does nothing (`docs/ORDERS.md` §8.1).
                // The package's leader is `info.player[play].who` (item
                // 4336), the team test here as in
                // [`Stream::selected_units`].
                if let Ok(play) = i8::try_from(it.play) {
                    let player = *who as sim::Player;
                    if objects.is_empty() {
                        // The short form re-adds only what passes the uid
                        // test; that list is the group the next command reads.
                        let last = self.received[slot].clone();
                        self.selection[slot] = built
                            .sim
                            .command()
                            .process_group_play_repeat(player, play, &last);
                        self.grouped = !self.selection[slot].is_empty();
                    } else {
                        self.received[slot] = built
                            .sim
                            .command()
                            .process_group_play(player, play, objects);
                        self.grouped = !self.received[slot].is_empty();
                    }
                }
            }

            Command::MoveTo {
                to_x, to_y, queued, ..
            } => {
                let to = Pos::new(*to_x, *to_y);
                let pos = queue_pos(i32::from(*queued));
                let mut any = false;
                for u in self.selected_units(it.who, built) {
                    // `process_move_to` → `Group::action_move_to(..., 1, ...)`:
                    // the action bit is set (`docs/ORDERS.md` §14's table).
                    built
                        .sim
                        .command()
                        .add_move_order(u, to, MoveKind::MoveTo, pos, true);
                    done.orders += 1;
                    any = true;
                }
                if !any {
                    done.skip(&it.cmd, "no selected unit is in the simulation");
                }
            }

            // Everything below is a real command the harness has no
            // mechanic for yet. Each is a named seam, counted so the report
            // can say what the stream carried and the diff ignored.
            Command::SwarmAround { .. } | Command::Repair { .. } => {
                done.skip(&it.cmd, "the target site is not in the simulation");
            }
            // No kept stream carries an `unqueue` (item 884: `grep
            // process_unqueue` over every kept dump finds none). run7's
            // three `queue_up`s stay skipped: wiring them moves run7's
            // pins, and `group_queue_up` is the golden harness's entry.
            Command::Unqueue { who, o, unit, .. } => {
                if unqueue(built, *who, *o, *unit) == 0 {
                    done.skip(&it.cmd, "the building is not in the simulation");
                }
            }
            Command::QueueUp { .. } => {
                done.skip(&it.cmd, "production is not wired into the harness");
            }
            // **The market** (item 4259, `docs/CLIENT_INPUT.md` §16):
            // `process_sell` and `process_buy` on the order's own `who`,
            // which is the leader they name, not the package's slot.
            Command::Sell { who, good, flags } | Command::Buy { who, good, flags } => {
                match (sim::Player::try_from(*who), usize::try_from(*good)) {
                    (Ok(who), Ok(good)) => {
                        if matches!(it.cmd, Command::Sell { .. }) {
                            built.sim.command().process_sell(who, good, *flags);
                        } else {
                            built.sim.command().process_buy(who, good, *flags);
                        }
                    }
                    _ => done.skip(&it.cmd, "the leader or the good is out of range"),
                }
            }
            // **The rally point** (item 928): the recorded command is the
            // one the golden harness issues, `process_gather_point` on the
            // selection's buildings — [`group_gather_point`]. Only run7's
            // stream carries one (1184, a point on the ground; `grep
            // process_gather_point` over every kept dump), and neither
            // long capture does.
            Command::GatherPoint {
                x,
                y,
                action,
                add_to_end,
            } => {
                let slot = it.who as usize;
                let objects = self.selection.get(slot).cloned().unwrap_or_default();
                let n = group_gather_point(
                    built,
                    it.who,
                    &objects,
                    Pos::new(*x, *y),
                    *action,
                    *add_to_end != 0,
                );
                if n == 0 {
                    done.skip(&it.cmd, "no selected building is in the simulation");
                }
            }
            // **The city's gather** (item 4261, `docs/CLIENT_INPUT.md`
            // §17): `process_city_gather@00948a10` is
            // `Group::action_city_gather(t, …)` on the package's group, the
            // slot's selection; `queued` is not read by it.
            Command::CityGather { t, .. } => {
                let slot = it.who as usize;
                let objects = self.selection.get(slot).cloned().unwrap_or_default();
                if group_city_gather(built, it.who, &objects, *t) == 0 {
                    done.skip(&it.cmd, "no selected building is in the simulation");
                }
            }
            // **A line's request to its allies** (item 5530,
            // `docs/LEADERS.md` §9.2), and **a typed cheat** ahead of it
            // (item 5707, `docs/RECGAME.md` §282): the original hands a
            // line that opens with the prefix to the console and sends no
            // taunt. Any other line is the window's.
            Command::Chat { bits, text, .. }
                if crate::golden::typed_cheat(*bits, text).is_some() =>
            {
                let line = crate::golden::typed_cheat(*bits, text).unwrap_or("");
                if let Err(why) = crate::golden::type_level_cheat(line, built) {
                    done.skip(&it.cmd, why);
                }
            }
            Command::Chat { bits, taunt, .. } if *taunt > 0 => {
                match sim::Player::try_from(it.who) {
                    Ok(who) => built.sim.command().process_chat(who, *bits, *taunt),
                    Err(_) => done.skip(&it.cmd, "who out of range"),
                }
            }
            Command::Chat { .. } => {
                done.skip(&it.cmd, "a line that asks nothing");
            }
            // Item 5530 (`docs/LEADERS.md` §9.7): the two name no group.
            Command::ChatSet { status } => match sim::Player::try_from(it.who) {
                Ok(who) => built.sim.command().process_chat_set(who, *status),
                Err(_) => done.skip(&it.cmd, "who out of range"),
            },
            Command::Ping { x, y } => match sim::Player::try_from(it.who) {
                Ok(who) => built.sim.command().process_ping(who, Pos::new(*x, *y)),
                Err(_) => done.skip(&it.cmd, "who out of range"),
            },
            // **A garrisoned unit's own order to leave** (item 4280,
            // `docs/CLIENT_INPUT.md` §26): `process_come_out@009465d0` on
            // `units[who][o]` when its `uid` is the order's. No group.
            Command::ComeOut { who, o, uid } => {
                let done_it = match (sim::Player::try_from(*who), i16::try_from(*o)) {
                    (Ok(who), Ok(o)) => built.sim.command().process_come_out(who, o, *uid as u16),
                    _ => false,
                };
                if !done_it {
                    done.skip(&it.cmd, "no live unit of that number and uid");
                }
            }
            // **A city's name** (item 4268, `docs/CLIENT_INPUT.md` §21):
            // `process_rename_city@00944090` on the order's own `who`, the
            // console's, and the building's `o`.
            Command::RenameCity { who, o, name, .. } => {
                let done_it = match (sim::Player::try_from(*who), i16::try_from(*o)) {
                    (Ok(who), Ok(o)) => built.sim.command().process_rename_city(who, o, name),
                    _ => false,
                };
                if !done_it {
                    done.skip(&it.cmd, "the building is in no city of the simulation");
                }
            }
            // **A hot key** (item 4270, `docs/CLIENT_INPUT.md` §22):
            // `process_group`'s push of the package's group, then
            // `process_hotkey@009474d0`'s copy of that pool slot into the
            // hot-key group the command names.
            Command::Hotkey {
                group,
                clear,
                valid,
                x,
                y,
                zoom,
            } => {
                let player = it.who as sim::Player;
                if *clear == 0
                    && !self
                        .received
                        .get(it.who as usize)
                        .is_some_and(|list| push_hotkey_group(built, player, list))
                {
                    done.skip(&it.cmd, "no selected object is in the simulation");
                    return;
                }
                let k = sim::groups::hotkey::HotKey {
                    group: *group,
                    clear: *clear,
                    valid: *valid,
                    loc: (*x, *y),
                    zoom: *zoom,
                };
                if !built.sim.command().process_hotkey(player, k) {
                    done.skip(&it.cmd, "the package's group is not in the simulation");
                }
            }
            // **The AI toggle** (item 4283, `docs/CLIENT_INPUT.md` §28):
            // `process_cheat_ai_toggle@00944d20`, the global flag flipped.
            // The console's word, so no group and no slot's units: it is
            // the one order whose effect is every computer seat's.
            Command::CheatAiToggle => {
                built.sim.command().process_cheat_ai_toggle();
            }
            // **The purse's two cheats** (item 5664, `docs/RECGAME.md`
            // §266): the order names its leader and no group. Neither
            // handler asks `cheat_keys`; the issuer does.
            Command::CheatIncreaseBuckets { who } | Command::CheatZeroBuckets { who } => {
                match sim::Player::try_from(*who) {
                    Ok(who) if usize::from(who) < built.sim.economy.ledgers.len() => {
                        let mut c = built.sim.command();
                        if matches!(it.cmd, Command::CheatIncreaseBuckets { .. }) {
                            c.process_cheat_increase_buckets(who);
                        } else {
                            c.process_cheat_zero_buckets(who);
                        }
                    }
                    _ => done.skip(&it.cmd, "who out of range"),
                }
            }
            // **The resignation** (item 5490, `docs/CLIENT_INPUT.md`
            // §110): `process_resign@009438c0` is `Player::resign(0)` on
            // `info.player[play]`, whose leader is the slot's `who`. The
            // issuer's own is carried; another slot's reads as its leader,
            // as in every lobby this crate mints.
            Command::Resign { play } => {
                let who = if *play == it.play { it.who } else { *play };
                match sim::Player::try_from(who) {
                    Ok(who) if usize::from(who) < built.sim.leaders.defeated.len() => {
                        built.sim.command().resign(who);
                    }
                    _ => done.skip(&it.cmd, "the leader is out of range"),
                }
            }
            Command::Pause { .. } => {
                // The turn control's (`TurnControl::process_pause@00956990`,
                // item 4252): a solo game's pause stops the frame, not the
                // turns, and writes nothing the simulation keeps. The
                // packages a paused game issues share the frame they stood
                // on, and the stream applies them in order before its tick.
                done.skip(&it.cmd, "the turn control's, not the simulation's");
            }
            // **Diplomacy** (item 5326, `docs/CLIENT_INPUT.md` §51): the
            // nine orders the two diplomacy screens mint (§50.1), each the
            // `CommandPackage::process_*` body's one call on the order's
            // own `who`, the leader it names, as the market's.
            Command::Treaty { .. }
            | Command::Declare { .. }
            | Command::ClearTributes { .. }
            | Command::ClearAll { .. }
            | Command::Accept { .. }
            | Command::Reject { .. }
            | Command::Tribute { .. }
            | Command::DemandTribute { .. }
            | Command::ProposeAttack { .. } => {
                if let Err(why) = diplomacy(&it.cmd, built) {
                    done.skip(&it.cmd, why);
                }
            }
            // **The profile's options** (item 5516): the order names its
            // leader. The mask is a `BitMask<8>`, its bits the last four
            // bytes, and `init`'s record reads the first of those alone.
            Command::LeaderOptions {
                who,
                peasants,
                peasants_wait,
                buildings,
                mask,
            } => match sim::Player::try_from(*who) {
                Ok(who) => built.sim.command().process_leader_options(
                    who,
                    sim::units::stance::LeaderOptions {
                        peasants: *peasants,
                        peasants_wait: *peasants_wait,
                        buildings: *buildings,
                        flags: mask[12],
                    },
                ),
                Err(_) => done.skip(&it.cmd, "who out of range"),
            },
            // The window's own clock (`App::input`), as `pause` is the turn
            // control's: nothing the simulation keeps.
            Command::SpeedUp | Command::SpeedDown | Command::SpeedSet { .. } => {
                done.skip(&it.cmd, "the window's clock, not the simulation's");
            }
            _ => done.skip(&it.cmd, "not mapped"),
        }
    }

    /// [`Stream::pump`]'s three commands, through their entries; `false`
    /// for any other, which `one` then takes as [`Stream::new`] does.
    fn pumped(&mut self, it: &Input, built: &mut Built, done: &mut Applied) -> bool {
        let objects = self
            .selection
            .get(it.who as usize)
            .cloned()
            .unwrap_or_default();
        let n = match &it.cmd {
            Command::MoveTo {
                to_x,
                to_y,
                set_angle,
                angle,
                orders,
                queued,
                form,
                width,
                disembark,
            } => group_move_to(
                built,
                it.who,
                &objects,
                Pos::new(*to_x, *to_y),
                i32::from(*queued),
                *set_angle != 0,
                *angle,
                i32::from(*orders),
                i32::from(*form),
                i32::from(*width),
                *disembark != 0,
            ),
            Command::QueueUp { unit, num } => group_queue_up(built, it.who, &objects, *unit, *num),
            Command::Build {
                x,
                y,
                build,
                queued,
                ..
            } => group_build(built, it.who, &objects, Pos::new(*x, *y), *build, *queued),
            // A right press on an object (item 4179, `docs/CLIENT_INPUT.md`
            // §6): the commands `Console::execute_at_cursor` issues on one.
            Command::SwarmAround {
                ox,
                whom,
                queued,
                orders,
            } => group_swarm_around(built, it.who, &objects, *ox, *whom, *queued, *orders),
            Command::Gather { ox, queued } => group_gather(built, it.who, &objects, *ox, *queued),
            Command::Garrison { ox, whom, queued } => {
                group_garrison(built, it.who, &objects, *ox, *whom, *queued)
            }
            // The infinite-queue button (item 4276, `docs/CLIENT_INPUT.md`
            // §24): `process_buildmask@00947680` on the package's group.
            Command::Buildmask { mask, .. } => group_buildmask(built, it.who, &objects, *mask),
            // The stance button (item 4282, `docs/CLIENT_INPUT.md` §27):
            // `process_stance@00949ed0` on the package's group.
            Command::Stance { stance } => group_stance_any(built, it.who, &objects, *stance),
            // The disband button (item 4287, `docs/CLIENT_INPUT.md` §29):
            // `process_disband@00948660`, `Group::action_disband(all)` on
            // the package's group.
            Command::Disband { all } => group_disband(built, it.who, &objects, *all != 0),
            // The AUTO EXPLORE button (item 4291, `docs/CLIENT_INPUT.md`
            // §31): `process_unitmask@00947790`, `Group::action_unitmask`
            // on the package's group; `set` is never read.
            Command::Unitmask { mask, .. } => group_unitmask(built, it.who, &objects, *mask),
            Command::Attack {
                ox,
                whom,
                ignore,
                queued,
            } => group_attack(built, it.who, &objects, *ox, *whom, *ignore, *queued),
            // A right press on a unit by a selection that cannot attack, or
            // on one's own unit (item 4202, `docs/CLIENT_INPUT.md` §10).
            Command::Follow { ox, whom, queued } => {
                group_follow(built, it.who, &objects, *ox, *whom, *queued)
            }
            // `OPTION_TRANSPORT`'s order (item 4375, `docs/CLIENT_INPUT.md`
            // §32.14): `process_set_transport@00948f60`'s one call.
            Command::SetTransport { flag } => group_set_transport(built, it.who, &objects, *flag),
            Command::Spell {
                ox,
                whom,
                spell,
                x,
                y,
            } => group_spell(
                built,
                it.who,
                &objects,
                *spell,
                *ox,
                *whom,
                Pos::new(*x, *y),
            ),
            Command::Guard { ox, whom, queued } => {
                group_guard(built, it.who, &objects, *ox, *whom, *queued)
            }
            Command::Halt => group_halt(built, it.who, &objects),
            // **Item 5530's four** (`docs/RECGAME.md` §214.6). A group of
            // units told to send the Citizens alone back to work, which no
            // button writes (`Options::do_back_to_work@0071c350` asks for
            // buildings), is not carried.
            Command::SiegeAttack { ox, whom, queued } => {
                group_siege_attack(built, it.who, &objects, *ox, *whom, *queued)
            }
            Command::EjectAll {
                back_to_work,
                who,
                eject_who,
                ..
            } if (*who < 0 || (*eject_who < 0 && *who == it.who))
                && led_by_a_building(built, it.who, &objects) =>
            {
                group_eject_all(built, it.who, &objects, *back_to_work)
            }
            Command::EjectAll {
                back_to_work: 0,
                who,
                eject_who,
                ..
            } if *who < 0 || (*eject_who < 0 && *who == it.who) => {
                group_eject_units(built, it.who, &objects)
            }
            // **Another slot's building** (item 5660, `docs/CLIENT_INPUT.md`
            // §152): the order's own words name the units and the building,
            // and the group is asked only to be there.
            Command::EjectAll {
                who,
                eject_o,
                eject_who,
                ..
            } if *who >= 0 && *eject_who >= 0 => {
                usize::from(self.grouped && eject_from(built, *who, *eject_o, *eject_who))
            }
            Command::Scramble => group_scramble(built, it.who, &objects),
            Command::StopSpell => stop_spell(built, it.who, &objects),
            // Item 5499 (`docs/CLIENT_INPUT.md` §110.5).
            Command::Trade {
                ox,
                whom,
                oxx,
                whose,
                queued,
            } => {
                let (near, far) = ((*ox, *whom), (*oxx, *whose));
                group_trade(built, it.who, &objects, near, far, *queued)
            }
            // **The kinds of item 5498** (`docs/CLIENT_INPUT.md` §110.3).
            // `Group::action_*` splits on the group's kind (`+0x49`), which
            // its first object fixes ([`led_by_a_building`]).
            Command::Patrol { to_x, to_y, queued } => group_patrol(
                built,
                it.who,
                &objects,
                Pos::new(*to_x, *to_y),
                i32::from(*queued),
            ),
            Command::Form {
                form,
                rotate,
                queued,
            } => group_form(built, it.who, &objects, *form, *rotate, *queued),
            Command::Alarm if led_by_a_building(built, it.who, &objects) => {
                group_alarm(built, it.who, &objects)
            }
            Command::Alarm => group_alarm_peasant(built, it.who, &objects),
            Command::Recall if led_by_a_building(built, it.who, &objects) => {
                group_recall(built, it.who, &objects)
            }
            Command::Recall => group_recall_units(built, it.who, &objects),
            Command::Flight {
                ox,
                whom,
                shift,
                ctrl,
                alt,
                orders,
            } => {
                if led_by_a_building(built, it.who, &objects) {
                    let keys = keys(*shift, *ctrl, *alt);
                    group_launch_flight(built, it.who, &objects, *ox, *whom, *orders, keys)
                } else {
                    group_flight(built, it.who, &objects, *ox, *whom, *orders)
                }
            }
            Command::LaunchPatrol {
                to_x,
                to_y,
                queued,
                shift,
                ctrl,
                alt,
            } => {
                // `action_launch_patrol@00703580` walks each member's planes
                // inside whatever the member is, so a Carrier's go up as an
                // Airbase's do (item 5515).
                let launch = if led_by_a_building(built, it.who, &objects) {
                    launch_patrol
                } else {
                    launch_patrol_units
                };
                launch(
                    built,
                    it.who,
                    &objects,
                    Pos::new(*to_x, *to_y),
                    queue_pos(*queued),
                    keys(*shift, *ctrl, *alt),
                )
            }
            Command::AttackGround { to_x, to_y, queued } => {
                let to = Pos::new(*to_x, *to_y);
                let queued = i32::from(*queued);
                if led_by_a_building(built, it.who, &objects) {
                    building_attack_ground(built, it.who, &objects, to, queued)
                } else {
                    group_attack_ground(built, it.who, &objects, to, queued)
                }
            }
            _ => return false,
        };
        if n == 0 {
            done.skip(&it.cmd, "the selection acted on nothing in the simulation");
        } else {
            done.orders += 1;
        }
        true
    }

    /// The issuing player's selection, as simulation unit handles.
    ///
    /// Object numbers are per player and units start from 0
    /// (`docs/ORACLE.md`), so a selection entry is only meaningful with the
    /// issuer's `who`. Buildings — 2000 and up — are not units and drop out
    /// here; the commands that target them are counted as skipped above.
    fn selected_units(&self, play: i32, built: &Built) -> Vec<usize> {
        let slot = play as usize;
        let Some(sel) = self.selection.get(slot) else {
            return Vec::new();
        };
        sel.iter()
            .filter_map(|&o| {
                built
                    .units
                    .iter()
                    .find(|l| l.who == i64::from(play) && l.o == i64::from(o))
                    .map(|l| l.unit)
            })
            .collect()
    }
}

/// **A diplomacy order on the simulation** (item 5326,
/// `docs/CLIENT_INPUT.md` §51): each `CommandPackage::process_*` body's
/// one `Leader` call, on `leaders[who]` with `whom` its partner.
///
/// - `treaty` (`process_treaty@009473c0`): `action_treaty(whom, treaty)`.
/// - `declare` (`process_declare@009472b0`): `action_declare(whom, treaty,
///   0, 0)`.
/// - `clear_tributes` (`process_clear_tributes@009471b0`):
///   `action_clear_tributes(whom)`.
/// - `clear_all` (`process_clear_all@009470b0`): `action_clear_all(whom)`.
/// - `accept` (`process_accept@00946fb0`): `action_respond(whom, 1)`.
/// - `reject` (`process_reject@00946e90`): `action_respond(whom, 0)` when
///   `who`'s record of `whom` is committed (`dip[whom].agree == 1`), the
///   commitment withdrawn; `action_respond(whom, 2)` otherwise, the
///   proposal refused.
/// - `tribute` (`process_tribute@00946d70`): `action_offer(whom, good,
///   amount)`.
/// - `demand_tribute` (`process_demand_tribute@00946c50`):
///   `action_offer(whom, good, -amount)`.
/// - `propose_attack` (`process_propose_attack@00946b30`):
///   `action_attack(whom, whose, onoff)`.
///
/// The original indexes `leaders.list` with the order's `who` unchecked; a
/// leader or a good out of range is refused here rather than read.
fn diplomacy(cmd: &Command, built: &mut Built) -> Result<(), &'static str> {
    let pair = |who: i32, whom: i32| -> Result<(sim::Player, sim::Player), &'static str> {
        let n = built.sim.leaders.tribute.len();
        match (usize::try_from(who), usize::try_from(whom)) {
            (Ok(a), Ok(b)) if a < n && b < n => Ok((a as sim::Player, b as sim::Player)),
            _ => Err("the leader is out of range"),
        }
    };
    let good = |g: i32| {
        usize::try_from(g)
            .ok()
            .and_then(|g| sim::economy::Resource::ALL.get(g).copied())
            .ok_or("the good is out of range")
    };
    match *cmd {
        Command::Treaty { who, whom, treaty } => {
            let (me, p) = pair(who, whom)?;
            built.sim.command().action_treaty(me, p, treaty);
        }
        Command::Declare { who, whom, treaty } => {
            let (me, p) = pair(who, whom)?;
            built
                .sim
                .command()
                .action_declare(me, p, treaty, false, false);
        }
        Command::ClearTributes { who, whom } => {
            let (me, p) = pair(who, whom)?;
            built.sim.command().action_clear_tributes(me, p);
        }
        Command::ClearAll { who, whom } => {
            let (me, p) = pair(who, whom)?;
            built.sim.command().action_clear_all(me, p);
        }
        Command::Accept { who, whom } => {
            let (me, p) = pair(who, whom)?;
            built.sim.command().action_respond(me, p, 1);
        }
        Command::Reject { who, whom } => {
            let (me, p) = pair(who, whom)?;
            let committed = built.sim.leaders.tribute[me as usize]
                .dip
                .get(p as usize)
                .is_some_and(|d| d.agree == 1);
            let code = if committed { 0 } else { 2 };
            built.sim.command().action_respond(me, p, code);
        }
        Command::Tribute {
            who,
            whom,
            good: g,
            amount,
        } => {
            let (me, p) = pair(who, whom)?;
            let r = good(g)?;
            built.sim.command().action_offer(me, p, r, amount);
        }
        Command::DemandTribute {
            who,
            whom,
            good: g,
            amount,
        } => {
            let (me, p) = pair(who, whom)?;
            let r = good(g)?;
            built
                .sim
                .command()
                .action_offer(me, p, r, amount.wrapping_neg());
        }
        Command::ProposeAttack {
            who,
            whom,
            whose,
            onoff,
        } => {
            let (me, p) = pair(who, whom)?;
            built.sim.command().action_attack(me, p, whose, onoff);
        }
        _ => return Err("not a diplomacy order"),
    }
    Ok(())
}

/// **The order kinds the recordings on disk carry** (item 4249,
/// `docs/CLIENT_INPUT.md` §11): every [`is_input`] command of every
/// recording `recgame`'s corpus reads (the bottle's 49 and the 2017 sample),
/// counted by [`Command::name`], most first. The client's `INPUT_KINDS` is
/// counted against it. Measured, and checked against the disk by
/// `the_order_kinds_on_disk`.
pub const KINDS_ON_DISK: &[(&str, usize)] = &[
    ("group", 1059),
    ("move_to", 396),
    ("queue_up", 264),
    ("gather_point", 177),
    ("chat", 160),
    ("attack", 80),
    ("leader_options", 50),
    ("build", 31),
    ("sell", 28),
    ("swarm_around", 28),
    ("pause", 24),
    ("city_gather", 20),
    ("buy", 18),
    ("spell", 17),
    ("unqueue", 13),
    ("gather", 11),
    ("guard", 10),
    ("rename_city", 10),
    ("hotkey", 8),
    ("garrison", 6),
    ("buildmask", 5),
    ("cheat_ai_toggle", 4),
    ("come_out", 4),
    ("stance", 4),
    ("disband", 1),
    ("unitmask", 1),
];

/// **The recordings' pauses** (item 4252): `(pairs, packages)` — every
/// `pause(1)` on disk has its `pause(0)` on the same frame, with this many
/// packages issued between them while the game stood paused
/// (`every_recorded_pause_holds_its_frame`).
pub const PAUSES_HELD: (usize, usize) = (12, 70);

/// Every input command of the recordings, by kind, most first (ties by
/// name): the census [`KINDS_ON_DISK`] pins.
pub fn kinds(recs: &[RecGame]) -> Vec<(&'static str, usize)> {
    let mut by: std::collections::BTreeMap<&'static str, usize> = Default::default();
    for rec in recs {
        for it in input(rec) {
            *by.entry(it.cmd.name()).or_default() += 1;
        }
    }
    let mut out: Vec<(&'static str, usize)> = by.into_iter().collect();
    out.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **`chat_set`, a line's request and `ping` through the stream**
    /// (item 5530): the first writes its leader's `chat_status` on the
    /// `leaders` line and no other's, the second reaches the ally's ring,
    /// and the third is mapped. The four on a group are asked for an
    /// object: a group of none is skipped by name, never as unmapped.
    #[test]
    fn the_orders_of_item_5530_have_an_arm() {
        use Command as C;
        let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), 3);
        for (k, n) in sim.cities.nation.iter_mut().enumerate() {
            n.human = k == 0;
        }
        for (a, b) in [(0, 1), (1, 0)] {
            sim.leaders.allied[a][b] = true;
        }
        let mut built = bare_built(sim);
        let mut stream = Stream::pump_empty();
        let send = |frame: i32, cmds: Vec<C>, stream: &mut Stream, built: &mut Built| {
            stream.push(&(frame, 0, cmds));
            stream.apply(frame, built).skipped
        };
        let images = |b: &Built| [0, 1].map(|w| b.sim.leader_image(w));
        let was = images(&built);
        let status = [0, 0, 2, 0, 0, 0, 0, 0];
        let skipped = send(1, vec![C::ChatSet { status }], &mut stream, &mut built);
        assert!(skipped.is_empty(), "{skipped:?}");
        let is = images(&built);
        assert_ne!(was[0], is[0], "the sender's words are on the line");
        assert_eq!(was[1], is[1], "and no other leader's");
        assert_eq!(built.sim.chat_status(0, 2), 2);

        let help = C::Chat {
            bits: -1,
            taunt: 16,
            taunt_num: 11,
            text: String::new(),
        };
        let both = vec![help, C::Ping { x: 100, y: 100 }];
        let skipped = send(2, both, &mut stream, &mut built);
        assert!(skipped.is_empty(), "{skipped:?}");
        assert_eq!(built.sim.leaders.taunts[1].incoming_taunt[0], 16);

        let eject = C::EjectAll {
            back_to_work: 0,
            who: -1,
            eject_o: -1,
            eject_who: -1,
        };
        let siege = C::SiegeAttack {
            ox: 0,
            whom: 1,
            queued: 2,
        };
        for (k, cmd) in [siege, eject, C::Scramble, C::StopSpell]
            .into_iter()
            .enumerate()
        {
            let skipped = send(3 + k as i32, vec![cmd], &mut stream, &mut built);
            let told = format!("{skipped:?}");
            assert!(
                !told.contains("not mapped") && told.contains("the selection acted on nothing"),
                "{told}"
            );
        }
    }

    /// **The purse's two cheats through the stream** (item 5664,
    /// `docs/RECGAME.md` §266), on the purse the original's own handlers were
    /// run on (`tools/recomp/cheat_purse.py`): the increase adds 1,000 to each
    /// of the six, a good the leader has not got with the rest, no floor under
    /// it and no cap over; the zero writes the six to 0. The leader is the one
    /// the order names, not the issuer. Neither raises the ledger's `dirty`,
    /// and `score` and `score_economy` follow at the next score, not before.
    #[test]
    fn the_purse_s_two_cheats_write_the_six_buckets() {
        use Command as C;
        let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), 3);
        for (k, n) in sim.cities.nation.iter_mut().enumerate() {
            n.human = k == 0;
        }
        let poked = [-5, 0, 7, 999, 98_999, 2_000_000];
        for l in &mut sim.economy.ledgers {
            l.bucket = poked;
            l.dirty = false;
        }
        let mut have = [true; 6];
        have[3] = false;
        sim.economy.holdings[1].available = have;
        let mut built = bare_built(sim);
        let mut stream = Stream::pump_empty();
        let mut send = |frame: i32, cmd: C, built: &mut Built| {
            stream.push(&(frame, 0, vec![cmd]));
            let skipped = stream.apply(frame, built).skipped;
            assert!(skipped.is_empty(), "{skipped:?}");
        };
        let words = |b: &Built| {
            let s = &b.sim.leaders.score[1];
            (s.score, s.economy)
        };
        let was = words(&built);
        send(1, C::CheatIncreaseBuckets { who: 1 }, &mut built);
        let up = [995, 1_000, 1_007, 1_999, 99_999, 2_001_000];
        assert_eq!(built.sim.economy.ledgers[1].bucket, up);
        assert_eq!(built.sim.economy.ledgers[0].bucket, poked, "the issuer's");
        assert_eq!(words(&built), was, "the score waits for its frame");
        send(2, C::CheatZeroBuckets { who: 1 }, &mut built);
        assert_eq!(built.sim.economy.ledgers[1].bucket, [0; 6]);
        assert_eq!(built.sim.economy.ledgers[0].bucket, poked, "the issuer's");
        assert!(!built.sim.economy.ledgers[1].dirty);
    }

    /// **A typed level cheat is obeyed** (item 5707, `docs/RECGAME.md`
    /// §282): the original's own cells, `CommandPackage::process_chat
    /// @009454f0` whole on the line (`pass-1241/runner-9/road.py`,
    /// `fix_flags.py`). A level lost writes the loser's stored ally byte
    /// again: its own bit, then each seated ally under Mathematics alone,
    /// a fallen one's too, at any `REVEAL_MAP`; a level nobody stands above
    /// writes nothing.
    #[test]
    fn a_typed_level_cheat_is_obeyed() {
        use Command as C;
        use sim::tech::{Kind, Line, TypeDef, UnitTraits};
        // Slot 0 allied with 1 and 2; `math` says whether it holds the
        // second Science level, the one `ALLY_LOS` asks for.
        let game = |reveal: i32, math: bool, stored: u32| {
            let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), 3);
            let mut tree = sim::tech::TechTree::new();
            for line in [Line::Civic, Line::Science] {
                for level in 0..3 {
                    tree.add(TypeDef::new("level", Kind::Epoch { line, level }));
                }
            }
            tree.add(TypeDef::unit("Scout", UnitTraits::default()));
            let [civic, science] = [Line::Civic, Line::Science].map(|l| tree.epochs[l.index()]);
            tree.roles.ally_los_preq = science[1];
            sim.setup().set_tech_tree(tree);
            let held = if math { 2 } else { 1 };
            let have = civic[..3].iter().chain(&science[..held]).flatten();
            for &t in have {
                sim.tech[0].tech[t] = true;
            }
            sim.tech[0].epoch = [0, 3, 0, held as i32];
            sim.tech[0].epochs = 3 + held as i32;
            for (a, b) in [(0, 1), (1, 0), (0, 2), (2, 0)] {
                sim.leaders.allied[a][b] = true;
            }
            sim.ai.lobby.reveal_map = reveal;
            for w in 0..3 {
                sim.setup().init_leader_ai(w, 0);
                sim.ai.ai[w as usize].census.ally_mask = 1 << w;
            }
            sim.ai.ai[0].census.ally_mask = stored;
            bare_built(sim)
        };
        let line = |text: &str, bits: i32, b: &mut Built| {
            let mut stream = Stream::pump_empty();
            let text = text.to_string();
            let (taunt, taunt_num) = (0, 0);
            let cmd = C::Chat {
                bits,
                taunt,
                taunt_num,
                text,
            };
            stream.push(&(1, 0, vec![cmd]));
            stream.apply(1, b).skipped
        };
        let state = |b: &Built| (b.sim.tech[0].epoch, b.sim.ai.ai[0].census.ally_mask);
        for reveal in [0, 1, 3] {
            // The two allies' bits go with Mathematics; the lobby is not asked.
            for text in [
                "CHEAT science 1 0",
                "CHEAT science 1",
                "cheat Science 1 who=0",
            ] {
                let mut b = game(reveal, true, 0b111);
                let skipped = line(text, 1, &mut b);
                assert!(skipped.is_empty(), "{text}: {skipped:?}");
                assert_eq!(state(&b), ([0, 3, 0, 1], 0b001), "{text} at {reveal}");
            }
            // Mathematics kept: a fallen ally's bit comes back.
            let mut b = game(reveal, true, 0b011);
            assert!(line("CHEAT civic 1 0", 1, &mut b).is_empty());
            assert_eq!(state(&b), ([0, 1, 0, 2], 0b111), "civic at {reveal}");
            // Mathematics never held.
            let mut b = game(reveal, false, 0b111);
            assert!(line("CHEAT science 0 0", 1, &mut b).is_empty());
            assert_eq!(state(&b), ([0, 3, 0, 0], 0b001), "never held, {reveal}");
            // The level already held: nothing is lost, and nothing written.
            let mut b = game(reveal, true, 0b011);
            assert!(line("CHEAT science 2 0", 1, &mut b).is_empty());
            assert_eq!(state(&b), ([0, 3, 0, 2], 0b011), "nothing lost, {reveal}");
        }
        // What is no level's cheat acts on nothing and says which it is.
        for (text, bits, why) in [
            ("good luck", 1, "a line that asks nothing"),
            ("science 1 0", 1, "a line that asks nothing"),
            ("CHEAT science 1 0", -1, "a line that asks nothing"),
            ("CHEAT science", 1, "a level cheat that names no level"),
            ("CHEAT resource 500", 1, "a typed cheat that is no level's"),
        ] {
            let mut b = game(1, true, 0b011);
            let told = format!("{:?}", line(text, bits, &mut b));
            assert!(told.contains(why), "{text}: {told}");
            assert_eq!(state(&b), ([0, 3, 0, 2], 0b011), "{text}");
        }
    }

    /// **The census, against the disk** (item 4249): every recording the
    /// corpus reads decodes whole, and its input commands by kind are
    /// [`KINDS_ON_DISK`]. Install-gated, and loud when the corpus is absent.
    /// **Every recorded pause holds its frame** (item 4252,
    /// `docs/CLIENT_INPUT.md` §13): each `pause(1)` the recordings on disk
    /// carry is followed, on the same frame, by the orders issued while
    /// the game stood paused, one package a turn, and then by its
    /// `pause(0)`; the next package after it is on a later frame. The shape
    /// [`crate::recgame::minted_packages`] admits. Pinned as [`PAUSES_HELD`]:
    /// (pairs, packages issued between them).
    fn bare_built(sim: sim::Sim) -> Built {
        Built::bare(sim)
    }

    /// **The nine diplomacy orders, minted and pumped, move the leaders'
    /// records as the diplomacy take's lines do** (item 5326,
    /// `docs/CLIENT_INPUT.md` §51): each order a window mints (§50.1's
    /// table) is pushed through [`Stream::pump_empty`] on one fixture, and
    /// the same `CommandPackage::process_*` call is made straight on a
    /// twin, as `diff::diplomacy_take` stages the dump's lines (declare,
    /// treaty, accept, propose_attack and tribute) and as the original's
    /// other four bodies read (demand_tribute the offer negated, reject
    /// code 0 on a committed record and 2 otherwise, clear_tributes,
    /// clear_all). After every order the two sides' leaders and purses are
    /// equal and the twin's moved: an arm the stream lacks leaves its side
    /// behind.
    #[test]
    fn minted_diplomacy_moves_the_leaders_as_the_take_does() {
        use crate::commands::Command as C;
        use sim::economy::Resource;
        // who=0 the console's human, who=1 and who=2 computers, all at
        // peace, team style 0, each with 5000 of every good.
        let mut base = sim::Sim::new(sim::Tuning::RON, sim::World::new(2, 2), 3);
        base.cities.nation[0].human = true;
        base.ai.lobby.team_style = 0;
        base.ai.lobby.difficulty = 0;
        base.ai.lobby.rush_rules = 0;
        for (l, h) in base
            .economy
            .ledgers
            .iter_mut()
            .zip(base.economy.holdings.iter_mut())
        {
            l.bucket = [5_000; 6];
            h.available = [true; 6];
        }
        for (a, b) in [(0, 1), (0, 2), (1, 2)] {
            base.set_diplo(a, b, 1);
        }
        base.frame = 5_000;
        let food = Resource::Food.index() as i32;
        let wood = Resource::Timber.index() as i32;
        // The take's mapping (`diplomacy_take::stage`'s match) and the
        // original's bodies for the four the take never met.
        let take = |s: &mut sim::Sim, cmd: &C| {
            let reject = match *cmd {
                C::Reject { who, whom } => {
                    if s.leaders.tribute[who as usize].dip[whom as usize].agree == 1 {
                        0
                    } else {
                        2
                    }
                }
                _ => 0,
            };
            let mut c = s.command();
            match *cmd {
                C::Declare { who, whom, treaty } => {
                    c.action_declare(who as u8, whom as u8, treaty, false, false)
                }
                C::Treaty { who, whom, treaty } => c.action_treaty(who as u8, whom as u8, treaty),
                C::Accept { who, whom } => c.action_respond(who as u8, whom as u8, 1),
                C::ProposeAttack {
                    who,
                    whom,
                    whose,
                    onoff,
                } => c.action_attack(who as u8, whom as u8, whose, onoff),
                C::Tribute {
                    who,
                    whom,
                    good,
                    amount,
                } => c.action_offer(who as u8, whom as u8, Resource::ALL[good as usize], amount),
                C::DemandTribute {
                    who,
                    whom,
                    good,
                    amount,
                } => c.action_offer(who as u8, whom as u8, Resource::ALL[good as usize], -amount),
                C::Reject { who, whom } => c.action_respond(who as u8, whom as u8, reject),
                C::ClearTributes { who, whom } => c.action_clear_tributes(who as u8, whom as u8),
                C::ClearAll { who, whom } => c.action_clear_all(who as u8, whom as u8),
                ref other => panic!("not a diplomacy order: {other:?}"),
            }
        };
        let orders = [
            // run1575's shape: war declared, peace asked and accepted.
            C::Declare {
                who: 0,
                whom: 1,
                treaty: 0,
            },
            C::Treaty {
                who: 0,
                whom: 1,
                treaty: 1,
            },
            C::Accept { who: 0, whom: 1 },
            // The goods and the attack on the third seat.
            C::Tribute {
                who: 0,
                whom: 2,
                good: food,
                amount: 100,
            },
            C::DemandTribute {
                who: 0,
                whom: 2,
                good: wood,
                amount: 50,
            },
            C::ProposeAttack {
                who: 0,
                whom: 2,
                whose: 1,
                onoff: 1,
            },
            C::Accept { who: 0, whom: 2 },
            // A committed record withdrawn (code 0), then refused (code 2).
            C::Reject { who: 0, whom: 2 },
            C::Tribute {
                who: 0,
                whom: 2,
                good: food,
                amount: 100,
            },
            C::Reject { who: 0, whom: 2 },
            C::Tribute {
                who: 0,
                whom: 2,
                good: food,
                amount: 100,
            },
            C::ClearTributes { who: 0, whom: 2 },
            C::Treaty {
                who: 0,
                whom: 2,
                treaty: 2,
            },
            C::ClearAll { who: 0, whom: 2 },
        ];
        let records = |s: &sim::Sim| format!("{:?} {:?}", s.leaders, s.economy.ledgers);
        let mut twin = base.clone();
        let mut built = bare_built(base);
        let mut stream = Stream::pump_empty();
        for (k, cmd) in orders.iter().enumerate() {
            let frame = k as i32 + 1;
            let before = records(&twin);
            take(&mut twin, cmd);
            assert_ne!(records(&twin), before, "{cmd:?} moves the twin");
            stream.push(&(frame, 0, vec![cmd.clone()]));
            let done = stream.apply(frame, &mut built);
            assert!(done.skipped.is_empty(), "{cmd:?}: {:?}", done.skipped);
            assert_eq!(records(&built.sim), records(&twin), "{cmd:?}");
        }
        // The records the orders wrote, read once: war declared on who=1,
        // the peace asked and committed, its answer waiting on who=1's next
        // `Leader::diplomacy` pass (a tick, which no order here runs); and
        // who=2's record cleared by the last order.
        assert!(twin.is_enemy(0, 1));
        let asked = twin.leaders.tribute[0].dip[1];
        assert_eq!((asked.treaty, asked.agree), (1, 1));
        assert_eq!(
            twin.leaders.tribute[0].dip[2],
            sim::leaders::tribute::Diplomacy::default()
        );
    }

    /// `Group::add@00714350`'s first-kind gate (item 4880, the ledger's
    /// A-4): the first object the selection keeps fixes the group's kind.
    /// A move on a selection led by a building pushes that building group
    /// and moves nothing; led by a unit, the building is dropped.
    #[test]
    fn a_move_on_a_selection_led_by_a_building_moves_no_unit() {
        let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(60, 60), 2);
        let mut unit = sim::Unit::new(0, 10, sim::Pos::new(14000, 31200), 50);
        unit.on_map = true;
        let unit = sim.setup().add_unit(unit);
        let b = sim.setup().add_building(0, sim::Pos::new(12000, 31200), 4);
        let (uo, bo) = (sim.units[unit].index, sim.buildings[b].index);
        assert!(bo >= sim::units::unit::BUILD_BASE);
        let to = sim::Pos::new(15360, 31200);
        for (objects, moved) in [([bo, uo], 0), ([uo, bo], 1)] {
            let mut built = bare_built(sim.clone());
            let n = group_move_to(&mut built, 0, &objects, to, 0, false, 0, 1, -1, -1, false);
            assert_eq!(n, moved, "{objects:?}");
            assert_eq!(built.sim.units[unit].orders.is_empty(), moved == 0);
        }
    }

    /// **A follow of a dead unit at the queue's head gives the march again**
    /// (item 5680, `docs/RECGAME.md` §273). Each cell is one of the original's
    /// own on run2993's state 18,272 (`pass-1241/runner-1/cells.py`): a group
    /// of one on its march, `order_num` 1, then the package. The insert stands
    /// ahead of the target's test, so a number nobody holds and a building's
    /// both halt the group and give its move again, `order_num` 2; at
    /// `QUEUE_NEW` the dead target writes `form` -1 and no more; a negative
    /// `ox` or `whom` writes nothing; and a guard, whose package tests the
    /// target first, nothing at either place.
    #[test]
    fn a_follow_of_a_dead_unit_at_the_head_gives_the_march_again() {
        let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(60, 60), 2);
        let mut unit = sim::Unit::new(0, 10, sim::Pos::new(14000, 31200), 50);
        unit.on_map = true;
        let unit = sim.setup().add_unit(unit);
        let b = sim.setup().add_building(0, sim::Pos::new(12000, 31200), 4);
        let (uo, bo) = (sim.units[unit].index, sim.buildings[b].index);
        let dead = 33;
        assert_eq!(sim.unit_by_o(0, dead), None);
        let mut marched = bare_built(sim);
        let to = sim::Pos::new(15360, 31200);
        let n = group_move_to(&mut marched, 0, &[uo], to, 0, false, 2, 1, -1, -1, false);
        assert_eq!(n, 1);
        // The member's group's `order_num` and `form`, and its orders' indices.
        let read = |built: &Built| {
            let s = &built.sim;
            let held = (0..10u8).flat_map(|k| s.pool_records(0, k));
            let mut held = held.filter(|(_, l)| l.contains(&uo));
            let (g, _) = held.next().expect("the member stands in a group");
            assert!(held.next().is_none(), "one group holds the member");
            let orders: Vec<_> = s.units[unit].orders.iter().map(|o| o.index()).collect();
            (g.order_num, g.form, orders)
        };
        let before = read(&marched);
        let march = vec![sim::orders::index::MOVE_TO];
        assert_eq!((before.0, &before.2), (1, &march));
        assert_ne!(before.1, -1, "a form a refused follow can clear");
        let again = (2, before.1, march.clone());
        let cleared = (1, -1, march);
        type Give = fn(&mut Built, i32, &[i16], i32, i32, i32) -> usize;
        let (follow, guard): (Give, Give) = (group_follow, group_guard);
        let (dead, bo) = (i32::from(dead), i32::from(bo));
        for (cell, give, ox, whom, queued, want) in [
            ("the dead at the head", follow, dead, 0, 0, &again),
            ("a building at the head", follow, bo, 0, 0, &again),
            ("the dead, alone", follow, dead, 0, 2, &cleared),
            ("no object", follow, -1, 0, 0, &before),
            ("no player", follow, dead, -1, 0, &before),
            ("no object, alone", follow, -1, 0, 2, &before),
            ("a guard at the head", guard, dead, 0, 0, &before),
            ("a guard, alone", guard, dead, 0, 2, &before),
        ] {
            let mut built = bare_built(marched.sim.clone());
            assert_eq!(give(&mut built, 0, &[uo], ox, whom, queued), 1, "{cell}");
            assert_eq!(&read(&built), want, "{cell}");
        }
    }

    /// **A `move_to` whose last byte is 1 marks every order it gives** (item
    /// 5744, `docs/RECGAME.md` §115): `Group::action_move_near@00704990`
    /// hands `disembark` to each member's order as flag 0x20, a soldier's on
    /// dry land too. The cells are the original's own on three packets
    /// (`pass-1243/runner-2/land.py`), a squad of six, one of two and one of
    /// three at `queued` 2, 1 and 0: 0x25 on what the package gives, 0x5 with
    /// the byte 0, and 0x5 on the orders an insert copies behind it. Each cell
    /// is asked of a group's `GROUP_MOVE` and of a lone unit's `MOVE_TO`.
    ///
    /// Made to fail on the base, where the byte was dropped: 0 of 11.
    #[test]
    fn a_move_to_s_last_byte_marks_every_order() {
        let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(60, 60), 2);
        let ids: Vec<i16> = (0..6)
            .map(|k| {
                let at = sim::Pos::new(14040 + 480 * i32::from(k), 31224);
                let mut unit = sim::Unit::new(0, 10 + k, at, 50);
                unit.on_map = true;
                let u = sim.setup().add_unit(unit);
                sim.units[u].index
            })
            .collect();
        let go = |x: i32, queued: i8, disembark: i8| Command::MoveTo {
            to_x: x,
            to_y: 36024,
            set_angle: 0,
            angle: 0,
            orders: 1,
            queued,
            form: -1,
            width: -1,
            disembark,
        };
        let (mut marked, mut wrong) = (0, Vec::new());
        for (n, queued) in [(6, 2), (2, 1), (3, 0), (1, 2), (1, 1), (1, 0)] {
            for byte in [0, 1] {
                let mut built = bare_built(sim.clone());
                let mut stream = Stream::pump_empty();
                let mut send = |x, queued, byte| {
                    let group = Command::Group {
                        who: 0,
                        objects: ids[..n].to_vec(),
                    };
                    stream.push(&(1, 0, vec![group, go(x, queued, byte)]));
                };
                // The march the second package queues behind or stands ahead of.
                if queued != 2 {
                    send(20040, 2, 0);
                }
                send(26040, queued, byte);
                stream.apply(1, &mut built);
                let new = if byte == 1 { 0x25 } else { 0x5 };
                let want = match queued {
                    2 => vec![new],
                    1 => vec![0x5, new],
                    _ => vec![new, 0x5],
                };
                for u in &built.sim.units[..n] {
                    let got: Vec<u8> = u.orders.iter().map(|o| o.flags).collect();
                    marked += usize::from(n > 1 && byte == 1 && got == want);
                    if got != want {
                        let cell = format!("{n} units, queued {queued}, byte {byte}");
                        wrong.push(format!("{cell}: {got:x?}, theirs {want:x?}"));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{marked} of 11:\n{}", wrong.join("\n"));
        assert_eq!(marked, 11);
    }

    /// **An `eject_all` on another slot's building is carried out by the
    /// `group` of the order before it** (item 5660, `docs/CLIENT_INPUT.md`
    /// §152). Each row is a cell of the original's own run on run1164's
    /// packet (`eject_press.py`, `eject_word.py`): the packages through
    /// `CommandPackage::process_all@0094c500`, then who stands inside slot
    /// 1's 2000 with no frame stepped. The chain is `1/0 0/1 0/2`.
    #[test]
    fn an_eject_from_an_ally_s_building_wants_an_order_before_it() {
        let group = |who: i8, objects: &[i16]| Command::Group {
            who,
            objects: objects.to_vec(),
        };
        let eject = |who, eject_o, eject_who| Command::EjectAll {
            back_to_work: 0,
            who,
            eject_o,
            eject_who,
        };
        let theirs = || (0, vec![group(1, &[2000]), eject(0, 2000, 1)]);
        let own = |o: i16| (0, vec![group(0, &[o]), eject(-1, -1, -1)]);
        let slot_1 = || (1, vec![group(1, &[2001]), eject(-1, -1, -1)]);
        let (all, left) = ("1/0 0/1 0/2", "1/0");
        let rows = [
            ("no order yet", vec![theirs()], all),
            ("the press twice", vec![theirs(), theirs()], all),
            ("an order of its own first", vec![own(2000), theirs()], left),
            ("the own building gone", vec![own(2001), theirs()], all),
            (
                "an order, then one on a building gone",
                vec![own(2000), own(2001), theirs()],
                all,
            ),
            ("slot 1's order first", vec![slot_1(), theirs()], left),
            (
                "an order, their building closed",
                vec![own(2000), (0, vec![group(1, &[2002]), eject(0, 2002, 1)])],
                all,
            ),
        ];
        let mut wrong = Vec::new();
        for (what, packages, want) in rows {
            let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(60, 60), 2);
            let mut put = |who: u8, o: i16| {
                let at = sim::Pos::new(14000 + 400 * i32::from(o), 31200);
                let mut unit = sim::Unit::new(who, o, at, 50);
                unit.on_map = true;
                sim.setup().add_unit(unit)
            };
            let units = [put(1, 0), put(0, 1), put(0, 2)];
            let mut raise = |who, x| {
                let at = sim::Pos::new(x, 20000);
                sim.setup().add_building(who, at, 4)
            };
            let mine = [raise(0, 4000), raise(0, 8000)];
            let ally = [raise(1, 12000), raise(1, 16000), raise(1, 20000)];
            let of = |b: usize| sim.buildings[b].index;
            assert_eq!(mine.map(of), [2000, 2001]);
            assert_eq!(ally.map(of), [2000, 2001, 2002]);
            let host = if what.ends_with("closed") { 2 } else { 0 };
            for u in units {
                sim.go_inside(u, ally[host]);
            }
            sim.buildings[mine[1]].alive = false;
            sim.buildings[ally[2]].alive = false;
            let mut built = bare_built(sim);
            let mut stream = Stream::pump_empty();
            for (play, cmds) in packages {
                stream.push(&(1, play, cmds));
            }
            stream.apply(1, &mut built);
            let sim = &built.sim;
            let inside = |u: &usize| sim.units[*u].inside == Some(ally[host]);
            let name = |u: usize| format!("{}/{}", sim.units[u].owner, sim.units[u].index);
            let held = &sim.buildings[ally[host]].garrison;
            let got: Vec<_> = held.iter().map(|&u| name(u)).collect();
            assert_eq!(units.iter().filter(|u| inside(u)).count(), got.len());
            if got.join(" ") != want {
                wrong.push(format!("{what}: {} inside, {want} wanted", got.join(" ")));
            }
        }
        assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
    }

    /// Row 40 of the nineteenth battery at frame 5137, where run2319's
    /// packet was taken.
    fn row_40_at_5137() -> Option<Built> {
        let dir = std::path::PathBuf::from(std::env::var("HOME").unwrap_or_default())
            .join("ron-golden/recordings");
        let p = crate::testenv::experiment(&dir, "item5126-row040-24000.rcx")?;
        let loaded = crate::load::load(&crate::testenv::install()?).unwrap();
        let rec = crate::recgame::read(&p.to_string_lossy()).expect("row 40's file");
        let mut built = crate::checksum::playback::recording_start(&loaded, &rec);
        let mut stream = Stream::pump(&rec);
        for frame in 0..5137 {
            stream.apply(frame, &mut built);
            built.sim.command().tick();
        }
        assert_eq!(built.sim.frame, 5137);
        Some(built)
    }

    /// Twenty frames of building `b`, a run of like frames once:
    /// `mark:target:reload:the round's target`, as `process_mark.py`
    /// prints the original's `(build_masks & 4, attack_whom/attack_ox,
    /// recharging, Object::fire_ammo's target)`.
    fn aimed(built: &mut Built, b: usize) -> String {
        use sim::combat::Obj;
        let mut runs: Vec<(String, usize)> = Vec::new();
        for _ in 0..20 {
            built.sim.command().tick();
            let s = &built.sim;
            let name = |o: Obj| match o {
                Obj::Unit(u) => format!("{}/{}", s.units[u].owner, s.units[u].index),
                Obj::Building(b) => format!("{}/{}", s.buildings[b].owner, s.buildings[b].index),
            };
            let shot = s
                .combat
                .projectiles
                .iter()
                .find(|p| p.shooter == Obj::Building(b) && p.cur_time <= 1);
            let of = &s.buildings[b];
            let line = format!(
                "{}:{}:{}:{}",
                4 * i32::from(of.ordered),
                of.target.map_or("-1/-1".into(), name),
                if of.recharging > 0 { "r+" } else { "r0" },
                shot.and_then(|p| p.target).map_or("-".into(), name),
            );
            match runs.last_mut() {
                Some((l, n)) if *l == line => *n += 1,
                _ => runs.push((line, 1)),
            }
        }
        let runs: Vec<String> = runs.iter().map(|(l, n)| format!("{l} x{n}")).collect();
        runs.join(" ")
    }

    /// **A Fort is aimed by its `attack`** (item 5653, `docs/GROUPS.md`
    /// §10.1): run2319's Fort 7/2034, 4/62 and 5/69 in its range. Each
    /// line is the original's own, `Build::process@0061edf0` run on the
    /// packet with the treaty with 5 poked (`process_mark.py`), its first
    /// twenty frames.
    #[test]
    fn a_fort_told_one_of_two_enemies_fires_at_it() {
        let Some(base) = row_40_at_5137() else {
            return;
        };
        let fort = base.sim.building_by_o(7, 2034).expect("the Fort");
        // `(at war with 5, told, the original's twenty frames)`.
        let table = [
            (
                true,
                None,
                "0:4/62:r+:- x1 0:4/62:r0:- x1 0:5/69:r+:5/69 x1 0:5/69:r+:- x14 0:5/69:r0:- x1 \
                 0:5/69:r+:5/69 x1 0:5/69:r+:- x1",
            ),
            // Held through the reload, and fired at on frames 2 and 18.
            (
                true,
                Some((4, 62)),
                "4:4/62:r+:- x1 4:4/62:r0:- x1 4:4/62:r+:4/62 x1 4:4/62:r+:- x14 4:4/62:r0:- x1 \
                 4:4/62:r+:4/62 x1 4:4/62:r+:- x1",
            ),
            // Refused by `valid_target`: replaced in the same call.
            (
                false,
                Some((5, 69)),
                "4:5/69:r+:- x1 4:5/69:r0:- x1 0:4/62:r0:- x1 0:4/62:r+:4/62 x1 0:4/62:r+:- x14 \
                 0:4/62:r0:- x1 0:4/62:r+:4/62 x1",
            ),
            // Out of range: nobody for one frame, then the search's.
            (
                false,
                Some((4, 22)),
                "4:4/22:r+:- x1 4:4/22:r0:- x1 0:-1/-1:r0:- x1 0:4/62:r+:4/62 x1 0:4/62:r+:- x14 \
                 0:4/62:r0:- x1 0:4/62:r+:4/62 x1",
            ),
        ];
        let mut parted = Vec::new();
        for (war, told, theirs) in table {
            let mut built = base.clone();
            for v in [4, 5] {
                let level = i32::from(v == 5 && !war);
                built.sim.setup().set_diplo(7, v, level);
                built.sim.setup().set_diplo(v, 7, level);
            }
            if let Some((whom, ox)) = told {
                assert_eq!(group_attack(&mut built, 7, &[2034], ox, whom, 0, 2), 1);
                // A stop leaves the mark (`Group::action_halt@0070d0c0`).
                group_halt(&mut built, 7, &[2034]);
            }
            let ours = aimed(&mut built, fort);
            if ours != theirs {
                parted.push(format!("{told:?}\n  ours   {ours}\n  theirs {theirs}"));
            }
        }
        assert!(parted.is_empty(), "{}", parted.join("\n"));
    }

    /// `WallData::build_masks` (`+0x60`) of `who`'s building `o` as the
    /// `builds` line of the checksum hands it over.
    fn masks_in_the_line(sim: &sim::Sim, who: u8, o: i16) -> u16 {
        let mut owner = None;
        for r in &sim.checksum_builds(&|_| 0).ranges {
            match r.field {
                "who..y_internal" => owner = Some(r.bytes[0]),
                "job_counter..demolition" if r.record == o && owner == Some(who) => {
                    return u16::from_le_bytes([r.bytes[0x18], r.bytes[0x19]]);
                }
                _ => {}
            }
        }
        panic!("{who}/{o} is not in the line");
    }

    /// **The mark is `0x4` of the checksum's word** (item 5661,
    /// `docs/GROUPS.md` §10.1): run2319's University 7/2007, which has no
    /// attack, reads 0x1000, 0x1004 once told 5/69, and 0x1004 still after
    /// a stop and after 70 frames (`capture_mark.py`, `capture_univ.out`).
    #[test]
    fn a_marked_university_prints_its_mark_and_keeps_it() {
        let Some(mut built) = row_40_at_5137() else {
            return;
        };
        let word = |b: &Built| masks_in_the_line(&b.sim, 7, 2007);
        let mut seen = vec![word(&built)];
        assert_eq!(group_attack(&mut built, 7, &[2007], 69, 5, 0, 2), 1);
        seen.push(word(&built));
        group_halt(&mut built, 7, &[2007]);
        seen.push(word(&built));
        for _ in 0..70 {
            built.sim.command().tick();
        }
        seen.push(word(&built));
        assert_eq!(seen, [0x1000, 0x1004, 0x1004, 0x1004], "{seen:#x?}");
    }

    /// **A captured building carries the bit and not the target, and its
    /// first shot comes 32 frames late** (item 5661, `docs/GROUPS.md`
    /// §10.1). Each line is the original's: `Build::swap_team@00628210`
    /// whole on run2319's packet, then `Build::process@0061edf0` a frame
    /// (`capture_mark.py`; `capture_fort.out`, `capture_tower.out`): the
    /// copy's number, its word and its target at the hand-over, the first
    /// frame its word reads without `0x4`, and the frame of its first shot.
    #[test]
    fn a_marked_building_taken_fires_a_phase_later_than_an_unmarked_one() {
        use sim::combat::Obj;
        let Some(base) = row_40_at_5137() else {
            return;
        };
        // `(building, taken by, told, the original's)`.
        let table = [
            (2038, 4, None, "4/2044 0x5000 None +0 +19"),
            (2038, 4, Some((5, 69)), "4/2044 0x5004 None +19 +51"),
            (2034, 5, None, "5/2058 0x5000 None +0 +69"),
            (2034, 5, Some((4, 62)), "5/2058 0x5004 None +69 +101"),
        ];
        let mut parted = Vec::new();
        for (o, to, told, theirs) in table {
            let mut built = base.clone();
            for (a, b) in [(7, 4), (7, 5), (4, 5)] {
                built.sim.setup().set_diplo(a, b, 0);
                built.sim.setup().set_diplo(b, a, 0);
            }
            if let Some((whom, ox)) = told {
                assert_eq!(group_attack(&mut built, 7, &[o], ox, whom, 0, 2), 1);
            }
            let b = built.sim.building_by_o(7, o).expect("the building");
            let n = built.sim.swap_team(b, to).expect("the copy");
            let at = built.sim.buildings[n].index;
            let taken = masks_in_the_line(&built.sim, to, at);
            let target = built.sim.buildings[n].target;
            let (mut clear, mut shot) = (None, None);
            for k in 0..110 {
                built.sim.command().tick();
                if clear.is_none() && masks_in_the_line(&built.sim, to, at) & 0x4 == 0 {
                    clear = Some(k);
                }
                let mut rounds = built.sim.combat.projectiles.iter();
                if rounds.any(|p| p.shooter == Obj::Building(n)) {
                    shot = Some(k);
                    break;
                }
            }
            let frame = |k: Option<i32>| k.map_or("never".into(), |k| format!("+{k}"));
            let ours = format!(
                "{to}/{at} {taken:#x} {target:?} {} {}",
                frame(clear),
                frame(shot)
            );
            if ours != theirs {
                parted.push(format!("7/{o} told {told:?}: ours {ours}, theirs {theirs}"));
            }
        }
        assert!(parted.is_empty(), "{}", parted.join("\n"));
    }

    /// **Nobody of the group is filtered, and a closed target leaves the
    /// group pushed** (item 5653, `docs/GROUPS.md` §10.1): a building with
    /// no attack takes the mark beside one that has it, on every `queued`
    /// and at peace, a unit listed behind them is dropped, and a target
    /// whose slot is closed marks nobody and still seats the group.
    #[test]
    fn every_building_of_the_group_is_marked_and_a_closed_target_marks_none() {
        let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(60, 60), 2);
        let near = sim::Pos::new(14000, 31200);
        let mine = sim.setup().add_unit(sim::Unit::new(0, 10, near, 50));
        let foe = sim.setup().add_unit(sim::Unit::new(1, 10, near, 50));
        let [a, b] =
            [12000, 20000].map(|x| sim.setup().add_building(0, sim::Pos::new(x, 31200), 4));
        sim.setup().set_diplo(0, 1, 1);
        let o = |b: usize| sim.buildings[b].index;
        let list = [o(a), o(b), sim.units[mine].index];
        let ox = i32::from(sim.units[foe].index);
        let base = bare_built(sim);
        for queued in 0..3 {
            let mut built = base.clone();
            assert_eq!(group_attack(&mut built, 0, &list, ox, 1, 0, queued), 2);
            for b in [a, b] {
                let of = &built.sim.buildings[b];
                assert!(of.ordered, "{queued}");
                assert_eq!(of.target, Some(sim::combat::Obj::Unit(foe)));
            }
            assert!(built.sim.units[mine].orders.is_empty());
        }
        let mut built = base.clone();
        let seated = |built: &Built| {
            (0..=u8::MAX).any(|s| {
                let g = built.sim.pool_building_group(0, s);
                g.is_some_and(|(_, l)| l == list[..2])
            })
        };
        assert!(!seated(&built));
        assert_eq!(group_attack(&mut built, 0, &list, ox + 40, 1, 0, 2), 2);
        assert!(!built.sim.buildings[a].ordered && !built.sim.buildings[b].ordered);
        assert!(seated(&built), "the group is not pushed");
    }

    /// `process_group`'s short form re-adds an object only when its uid
    /// passes the listing's test (`94a2f8`–`94a306`, `movswl` against
    /// `movzwl`): a uid of `0x8000` or more never does, and the selection
    /// the next command reads is the re-added list (item 4880, the
    /// ledger's A-4).
    #[test]
    fn the_short_form_drops_a_uid_from_0x8000_up() {
        let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(60, 60), 2);
        let mut handles = Vec::new();
        for (o, uid) in [(10, 0x7fff_u16), (11, 0x8000)] {
            let mut unit = sim::Unit::new(0, o, sim::Pos::new(14000, 31200), 50);
            unit.on_map = true;
            let u = sim.setup().add_unit(unit);
            sim.units[u].uid = uid;
            handles.push(u);
        }
        let objects: Vec<i16> = handles.iter().map(|&u| sim.units[u].index).collect();
        let mut built = bare_built(sim);
        let received = built.sim.command().process_group_play(0, 0, &objects);
        assert_eq!(received.len(), 2);
        let kept = built
            .sim
            .command()
            .process_group_play_repeat(0, 0, &received);
        assert_eq!(kept, vec![objects[0]]);
    }

    #[test]
    fn every_recorded_pause_holds_its_frame() {
        let files = crate::recgame::tests::recordings_on_disk();
        if files.is_empty() {
            eprintln!("skipping: no .rcx on disk (set RON_RECGAME_DIR / RON_INSTALL)");
            return;
        }
        let (mut pairs, mut between) = (0, 0);
        for f in &files {
            let r = crate::recgame::read(f).unwrap();
            let states: Vec<Option<u8>> = r
                .packages
                .iter()
                .map(|p| {
                    crate::commands::decode(&p.data)
                        .unwrap()
                        .iter()
                        .find_map(|c| match c {
                            Command::Pause { state } => Some(*state),
                            _ => None,
                        })
                })
                .collect();
            let mut i = 0;
            while i < states.len() {
                if states[i] != Some(1) {
                    assert_ne!(states[i], Some(0), "{f}: an unpause with no pause");
                    i += 1;
                    continue;
                }
                let frame = r.packages[i].frame;
                let mut j = i + 1;
                while states[j] != Some(0) {
                    assert_eq!(states[j], None, "{f}: a pause inside a pause");
                    assert_eq!(r.packages[j].frame, frame, "{f}: an order while paused");
                    j += 1;
                }
                assert_eq!(r.packages[j].frame, frame, "{f}: the unpause's frame");
                assert!(r.packages[j + 1].frame > frame, "{f}: the frame after");
                pairs += 1;
                between += j - i - 1;
                i = j + 1;
            }
        }
        eprintln!("PAUSES HELD: {pairs} pairs, {between} packages between");
        assert_eq!((pairs, between), PAUSES_HELD);
    }

    #[test]
    fn the_order_kinds_on_disk() {
        let files = crate::recgame::tests::recordings_on_disk();
        if files.is_empty() {
            eprintln!("skipping: no .rcx on disk (set RON_RECGAME_DIR / RON_INSTALL)");
            return;
        }
        let recs: Vec<RecGame> = files
            .iter()
            .map(|f| crate::recgame::read(f).unwrap())
            .collect();
        for (f, r) in files.iter().zip(&recs) {
            for p in &r.packages {
                assert!(crate::commands::decode(&p.data).is_ok(), "{f}");
            }
        }
        let got = kinds(&recs);
        let total: usize = got.iter().map(|k| k.1).sum();
        eprintln!("KINDS: {} kinds, {total} orders: {got:?}", got.len());
        assert_eq!(got, KINDS_ON_DISK);
    }

    /// The `group` commands whose `who` is not their package's player's
    /// leader, and all of them.
    fn groups_naming_another_who(input: &[Input]) -> (usize, usize) {
        input
            .iter()
            .filter_map(|i| match &i.cmd {
                Command::Group { who, .. } => Some(i32::from(*who) != i.who),
                _ => None,
            })
            .fold((0, 0), |(other, all), o| (other + usize::from(o), all + 1))
    }

    /// **The groups audit's wrong-`who` marker, asked of the disk** (the
    /// pass of 2026-11-30, DECISIONS 166 §3; `docs/GROUPS.md` §6.1, parked
    /// 4880b). `process_group@0094a0c0` leaves the selection and every
    /// table alone on a package whose `group` names a leader other than its
    /// player's (listing `94a1f3`–`94a20b`), and [`Stream::one`] returns
    /// there too since item 5569, whose J on another slot's building is the
    /// one press of ours that writes such a `group`. The rule's reach is
    /// every such command on disk, over the recordings the corpus reads and
    /// the files minted and held out under `~/ron-golden/recordings`: none.
    /// The orders of frame `f` make state `f + 1`: one on the parted state
    /// is not before it, a paused frame's packages are all told, and the
    /// camera's are no orders.
    #[test]
    fn the_nearest_orders_before_a_state_are_the_last_frame_s() {
        let pack = |frame, play, cmds: &[Command]| crate::recgame::Package {
            frame,
            play,
            valid: 0,
            stamp: 0,
            data: crate::commands::encode(cmds),
        };
        let group = Command::Group {
            who: 0,
            objects: vec![7, 9],
        };
        let rec = RecGame {
            packages: vec![
                pack(30, 0, &[group, Command::Stance { stance: 2 }]),
                pack(30, 1, &[Command::Halt]),
                pack(60, 0, &[Command::PlayerSpeed { accum: [0; 8] }]),
                pack(90, 0, &[Command::Halt]),
            ],
            ..Default::default()
        };
        let at = |state| -> Vec<String> { nearest_before(&rec, state).iter().map(told).collect() };
        assert_eq!(
            at(90),
            [
                "frame 30, slot 0: group { who: 0, objects: [7, 9] }",
                "frame 30, slot 0: stance { stance: 2 }",
                "frame 30, slot 1: halt",
            ]
        );
        assert_eq!(at(91), ["frame 90, slot 0: halt"]);
        assert!(at(30).is_empty());
    }

    /// The recordings the corpus reads and the files minted and held out
    /// under `~/ron-golden/recordings`.
    fn every_file_on_disk() -> Vec<String> {
        let mut files = crate::recgame::tests::recordings_on_disk();
        let home = std::env::var("HOME").unwrap_or_default();
        if let Ok(dir) = std::fs::read_dir(format!("{home}/ron-golden/recordings")) {
            files.extend(dir.filter_map(|e| {
                let p = e.ok()?.path();
                (p.extension()? == "rcx").then(|| p.display().to_string())
            }));
        }
        files
    }

    /// The `attack`s given a selection led by a building: `(frame, slot)`.
    /// A `group` of none keeps the selection before it.
    fn attacks_of_buildings(rec: &RecGame) -> Vec<(i32, i32)> {
        let mut led = std::collections::BTreeMap::new();
        let mut out = Vec::new();
        for i in input(rec) {
            match &i.cmd {
                Command::Group { objects, .. } if !objects.is_empty() => {
                    led.insert(i.play, objects[0] >= sim::units::unit::BUILD_BASE);
                }
                Command::Attack { .. } if led.get(&i.play) == Some(&true) => {
                    out.push((i.frame, i.play));
                }
                _ => {}
            }
        }
        out
    }

    #[test]
    fn an_attack_is_a_building_s_by_the_group_before_it() {
        let pack = |o: i16| crate::recgame::Package {
            frame: 30,
            play: 0,
            valid: 0,
            stamp: 0,
            data: crate::commands::encode(&[
                Command::Group {
                    who: 0,
                    objects: vec![o],
                },
                Command::Attack {
                    ox: 1,
                    whom: 1,
                    ignore: 0,
                    queued: 2,
                },
            ]),
        };
        let rec = |o| RecGame {
            packages: vec![pack(o)],
            ..Default::default()
        };
        assert_eq!(attacks_of_buildings(&rec(2000)), [(30, 0)]);
        assert!(attacks_of_buildings(&rec(7)).is_empty());
    }

    #[test]
    fn no_group_on_disk_names_another_who() {
        let g = |who: i8, leader: i32| Input {
            frame: 0,
            play: 0,
            who: leader,
            cmd: Command::Group {
                who,
                objects: vec![1],
            },
        };
        assert_eq!(
            groups_naming_another_who(&[g(0, 0), g(1, 0), g(3, 3)]),
            (1, 3),
            "the counter counts a group under another leader"
        );
        let files = every_file_on_disk();
        if files.is_empty() {
            eprintln!("skipping: no .rcx on disk (set RON_RECGAME_DIR / RON_INSTALL)");
            return;
        }
        let (mut other, mut all, mut read) = (0, 0, 0);
        for f in &files {
            let Ok(r) = crate::recgame::read(f) else {
                eprintln!("GROUPS WHO: unread {f}");
                continue;
            };
            // **No file on disk gives a building an `attack`** (item 5653):
            // the closed games score nothing of the mark.
            assert_eq!(attacks_of_buildings(&r), [], "{f}: a building's attack");
            let (o, a) = groups_naming_another_who(&input(&r));
            if o != 0 {
                eprintln!("GROUPS WHO: {f}: {o} of {a} name another leader");
            }
            other += o;
            all += a;
            read += 1;
        }
        eprintln!(
            "GROUPS WHO: {other} of {all} groups name another leader, over {read} of {} files",
            files.len()
        );
        assert!(all > 0, "the corpus holds a group command");
        assert_eq!(
            other, 0,
            "a group on disk names a leader other than its player's"
        );
    }
}
