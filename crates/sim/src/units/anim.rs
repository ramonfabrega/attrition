//! The animation clock — `docs/ANIM.md`.
//!
//! Every figure (`Guy`) of every unit plays an animation: `cur_time` frames
//! into one of `end_time` frames. `Objects::inc_time` steps every clock once
//! a frame (phase 7 of `Game::do_frame`, `docs/SYNC.md` §2), and a clock that
//! runs out restarts its animation through `Guy::set_anim@005da300` — which,
//! for an idle animation, **draws once from the sync stream** to pick the
//! next idle variant. That draw is why the clock is simulation state rather
//! than rendering: on run12's frame 0 forty of the 120 draws are the animals'
//! idle rolls, and on run13's sim-frame 100 twelve of the 18 are fish whose
//! idle animations ran out together.
//!
//! The lengths are art data — the animation packets' frame counts, which
//! `set_anim` reads through `AnimMgr::frames[]` — and the sim takes them as
//! an input ([`Art`]), read out of a `DUMP_ALL` dump's `GUY` blocks by
//! `rondata` until a BHA reader exists. So is the graphic piece each guy
//! plays (`GraphicPieces::get_unit_gpiece@0090c030`, by type, tribe, age,
//! gender and crew for a player's unit, and `(seed + o) % 3` for gaia's).
//!
//! Nothing here is a float: the one float in the original's path — the walk
//! variant's speed ratio — is a comparison of a quotient against `0.6f` and
//! `1.1f`, done here by cross-multiplication (§6 names the boundary).

use std::collections::{BTreeMap, BTreeSet};

use crate::movement::Angle;
use crate::orders::{MoveKind, QueuePos};
use crate::world::{Player, Pos, vector_dist};
use crate::{Sim, Unit};

/// `UnitTypeData +0x304 squad_size` — the figures of a unit that keep their
/// own clock, the rest of the stack mirroring guy 0 (§5).
///
/// It is a **constant of the executable, not a column**:
/// `UnitType::init@0061ab50:723` writes the literal 1 into every type before
/// it reads `UBER_SIZE` and `CREW_SIZE` beside it, and no other writer
/// exists. Every `UNITDATA` block of every capture prints `guy_mark 1`,
/// which is `Unit::init`'s copy of it.
pub const SQUAD_SIZE: usize = 1;

/// The figures `Unit::update_gpiece@005e2920` re-pieces, in its order:
/// the squad `0 .. guy_mark` (`UnitData +0xb5`, a signed byte), then the
/// crew from `squad_size` (`UnitType +0x304`) up to the lesser of
/// `squad_size + crew_size` (`+0x30c`) and the guy count (`UnitData
/// +0xe8`). Each visited figure gets `Guy::update_gpiece` and its
/// renderer word `+0xd0` cleared. The port's [`Sim::update_gpiece`] hands
/// it `guy_mark = squad_size =` [`SQUAD_SIZE`]; the sweep
/// (`sweep::unit_update_gpiece`) holds it to the original on raw bytes.
pub fn gpiece_walk(guy_mark: i8, squad: i32, crew: i32, guys: i32) -> Vec<i32> {
    let mut out: Vec<i32> = (0..i32::from(guy_mark.max(0))).collect();
    let end = squad.wrapping_add(crew).min(guys);
    let mut k = squad;
    while k < end {
        out.push(k);
        k += 1;
    }
    out
}

// The `UnitAnim` enum (`rise.pdb`, type 0x46B1).
pub const DEFAULT: i8 = 0;
pub const IDLE1: i8 = 1;
pub const IDLE2: i8 = 2;
pub const IDLE3: i8 = 3;
pub const GROUP_IDLE1: i8 = 4;
pub const GROUP_IDLE2: i8 = 5;
pub const GROUP_IDLE3: i8 = 6;
pub const SLOG: i8 = 7;
pub const WALK: i8 = 8;
pub const JOG: i8 = 9;
pub const ATTACKWALK: i8 = 10;
pub const ATTACK1: i8 = 11;
pub const ATTACK2: i8 = 12;
pub const ATTACK3: i8 = 13;
pub const ATTACKSPECIAL: i8 = 14;
pub const DEATH_STAB1: i8 = 15;
pub const DEATH_STAB2: i8 = 16;
pub const DEATH_SHOT1: i8 = 17;
pub const DEATH_SHOT2: i8 = 18;
pub const DEATH_SPLODED1: i8 = 19;
pub const DEATH_SPLODED2: i8 = 20;
pub const TURN_LEFT: i8 = 21;
pub const TURN_RIGHT: i8 = 22;
pub const ANIM_PACK: i8 = 23;
pub const ANIM_UNPACK: i8 = 24;
pub const CHOP_WOOD: i8 = 25;
pub const WALK_WITH_WOOD: i8 = 26;
pub const DUMP_WOOD: i8 = 27;
pub const WALK_TO_WOOD: i8 = 28;
pub const MINE_ORE: i8 = 29;
pub const WALK_WITH_ORE: i8 = 30;
pub const DUMP_ORE: i8 = 31;
pub const WALK_TO_ORE: i8 = 32;
pub const BUILD: i8 = 33;
pub const ANIM_REPAIR: i8 = 34;
pub const SOW: i8 = 35;
pub const REAP: i8 = 36;
pub const ANIM_FARM: i8 = 37;
pub const NUM_ANIMS: usize = 38;

/// The idle roll's draw sites, and the creation roll's.
///
/// The roll itself is one address — `Guy::set_anim+0x97a` — so a site alone
/// does not say *which* of the four things asked for it. The trace's `ebp`
/// chain does, and that is what these names carry: the roll under the
/// caller that made it. [`Sim::mark`] writes them into
/// [`Sim::phase_marks`], `rondata::trace` names the same four from the
/// chain, and the two sequences line up draw for draw (`docs/SYNC.md` §5).
///
/// The last two are what item 26 needs: the sim spends
/// [`SITE_STAND_GATHER`] in the unit loop for every gathering citizen,
/// and the original spends [`SITE_WRAP`] in phase 7 for the same figures
/// instead (`docs/SYNC.md` §4.2, §6).
pub const SITE_IDLE_ANIMAL: &str = "Guy::set_anim+0x97a < Animal::do_idle+0x19";
pub const SITE_IDLE_UNIT: &str = "Guy::set_anim+0x97a < Unit::do_idle+0x7d";
pub const SITE_WRAP: &str = "Guy::set_anim+0x97a < Guy::inc_time+0x271";
pub const SITE_STAND_GATHER: &str = "Guy::set_anim+0x97a < Unit::do_non_flat_gather+0x10f";
pub const SITE_STAND_TILE: &str = "Guy::set_anim+0x97a < Unit::do_non_flat_gather+0xfd4";
pub const SITE_STAND_RETURN: &str = "Guy::set_anim+0x97a < Unit::do_non_flat_gather+0xb99";

/// `Unit::move_step@005faf30+0x823` — the stand a blocked unit plays. The
/// call is `Unit::set_anim`'s, so the chain runs through `+0x56`; the
/// disambiguator is the frame above it (`docs/COLLISION.md` §5).
pub const SITE_BLOCKED: &str = "Guy::set_anim+0x97a < Unit::move_step+0x823";

/// `Unit::fight@005fd4d0+0x169` — **the reloading stand**. A melee unit
/// still recharging, handed a fresh attack its guy 0 is not aimed at,
/// asks for `set_anim(CHAR_DEFAULT, 1, 1)` and returns
/// (`docs/ORDERS.md` §22). The call is `Unit::set_anim`'s, so the chain
/// runs through `+0x56` as [`SITE_BLOCKED`]'s does. Golden chapter one's
/// word from item 445 to item 530 was this one draw.
pub const SITE_RELOAD_IDLE: &str = "Guy::set_anim+0x97a < Unit::fight+0x169";

/// The **other** blocked stand: `Unit::move_step`'s *arrival* arm, whose
/// `set_anim(CHAR_DEFAULT, 0, 1)` is the call at `005fb40d` and so the
/// site `+0x4e2`.
///
/// `move_step` splits on `param_2 < local_28` — the frame's step against
/// the Manhattan distance left to the waypoint — and the two arms have
/// **two** collision blocks, not one. [`SITE_BLOCKED`] is the partial
/// step's; this is the snap's, and it does far less: it names no
/// collider, resolves nothing, and just consumes the waypoint where it
/// stands (`docs/COLLISION.md` §5.4).
pub const SITE_SNAP_BLOCKED: &str = "Guy::set_anim+0x97a < Unit::move_step+0x4e2";

/// And the snap arm's **unblocked** stand: `Unit::move_step`'s
/// `set_anim(UVar17, 0, 1)` at `005fb474`, whose return is `+0x549`.
/// `UVar17` is the walk unless the waypoint offsets were both zero at the
/// top of the function and the order list holds fewer than two orders,
/// when it is `CHAR_DEFAULT` — a unit that turned in place on its own
/// waypoint and finishes the turn (`docs/AI.md` §130, `docs/ANIM.md` §4.9).
pub const SITE_SNAP_STAND: &str =
    "Guy::set_anim+0x97a < Unit::set_anim+0x56 < Unit::move_step+0x549";

/// `Guy::move@005d9240+0x19f` — the arrival stand. A guy whose body has
/// caught up with its destination and whose angle is settled, still on a
/// walk it has been told to stop (`field_0x9c == 8 && field_0x9d`), is
/// asked for the idle; the call is `Guy::move`'s own, not `Unit::set_anim`'s,
/// so the chain is one frame shorter than the four above
/// (`docs/ANIM.md` §4, `docs/SYNC.md` §3.10).
pub const SITE_ARRIVE: &str = "Guy::set_anim+0x97a < Guy::move+0x19f";

/// **The attack roll's three sites** — `Guy::set_anim@005da300+0xf2f`, the
/// variant draw the attack category takes when the request carries its
/// third argument (§4.3). The address is not [`SITE_ARRIVE`]'s: the idle
/// roll and the attack roll are two different blocks of one function, so a
/// draw here is named by its own offset and then by its caller.
///
/// None of the three is the swing. `Unit::fight` asks for the attack on
/// the frame it hits, but the guy is still turning to face its target, so
/// the request is **deferred** into `GuyData +0x9e` and paid later (§6.2)
/// — which is why the golden record's every attack roll and all 196 of
/// run53's come from `Guy::move` or `Guy::inc_time` and none from
/// `Unit::fight`.
pub const SITE_ATTACK_STAND: &str = "Guy::set_anim+0xf2f < Guy::move+0x166";
pub const SITE_ATTACK_TURN: &str = "Guy::set_anim+0xf2f < Guy::move+0xe3";
pub const SITE_ATTACK_WRAP: &str = "Guy::set_anim+0xf2f < Guy::inc_time+0x271";
pub const SITE_ATTACK_INC: &str = "Guy::set_anim+0xf2f < Guy::inc_time+0x357";

/// **And the swing itself, when nothing defers it** — the attack roll
/// under `Unit::set_anim@00616f40`'s two loops, both called from
/// `Unit::fight+0x19f6`: `+0x56` for figures `0 .. guy_mark`, `+0xb6` for
/// the crew past them. The note above was true of every unit that turns
/// to shoot, because its figure is still turning when the swing is asked
/// for. A unit whose pivot bears (`docs/COMBAT.md` §52) does not turn, so
/// its request plays and rolls on the frame `fight` makes it. run145's
/// chariot `0/8` on 633 is the first capture of it: one roll per figure,
/// the archer's and the horse's.
pub const SITE_ATTACK_FIGHT: &str = "Guy::set_anim+0xf2f < Unit::set_anim+0x56";
pub const SITE_ATTACK_FIGHT_CREW: &str = "Guy::set_anim+0xf2f < Unit::set_anim+0xb6";

/// The **idle** an attack falls to when the packet does not loop it, and
/// it is not [`SITE_WRAP`]: `Guy::inc_time`'s wrap has two call sites, not
/// one. `+0x271` is the shared tail every looping restart and every queued
/// attack goes through; `+0x1ed` is the `set_anim(CHAR_DEFAULT, 0, 0)`
/// that an attack running out takes on its way to the queue, and its
/// **third argument is zero**, so the variant bands do not apply to it.
pub const SITE_WRAP_ATTACK_END: &str = "Guy::set_anim+0x97a < Guy::inc_time+0x1ed";

/// The **turning stand** — `Guy::set_anim+0x97a` under `Guy::do_turn+0x4a`,
/// which is `do_turn`'s own `set_anim(CHAR_TURN_LEFT/RIGHT, 0, 1)` falling
/// back to the idle because the piece has no turn animation to play
/// (`docs/ANIM.md` §4.8). Three chains, because `do_turn` is reached with
/// its override enabled from three call sites: `Unit::move_step`'s two
/// turn-in-place arms and `Guy::turn_towards`, which `Guy::move`'s
/// standing arm calls — for guy 0 and, in its own right, for a **tracked
/// crew figure** standing on its offset owed a turn ([`Sim::process_follower`]).
pub const SITE_TURN_NEAR: &str = "Guy::set_anim+0x97a < Guy::do_turn+0x4a < Unit::move_step+0x3b6";
pub const SITE_TURN_FAR: &str = "Guy::set_anim+0x97a < Guy::do_turn+0x4a < Unit::move_step+0x389";
pub const SITE_TURN_STAND: &str =
    "Guy::set_anim+0x97a < Guy::do_turn+0x4a < Guy::turn_towards+0x69";
/// And the **crew's** turn, a fourth chain: `Guy::do_turn@005d97a0:33`–`42`
/// recurses into the trackless crew (`+0x304` upward, `+0x54`/`+0x58`
/// clear), so a crew figure's turn draw is reached from `do_turn+0xe5`
/// whichever of the three callers turned guy 0. Golden chapter seven-b's
/// fur trapper `1/10` on 672 is the case (item 628): guy 0 under
/// `move_step+0x389`, its crew under this (`docs/ANIM.md` §4.14).
pub const SITE_TURN_CREW: &str = "Guy::set_anim+0x97a < Guy::do_turn+0x4a < Guy::do_turn+0xe5";
/// And a fifth: an idle unit a pusher shoves aside is turned to the push
/// (`Unit::detect_boat_collision+0x630`, `docs/COLLISION.md` §13.3), with
/// the override set — a figure with a turn animation asks for it.
pub const SITE_TURN_PUSHED: &str =
    "Guy::set_anim+0x97a < Guy::do_turn+0x4a < Unit::detect_boat_collision+0x630";

/// `Guy::set_anim+0x97a` under `Unit::do_cast+0xc89` — the casting unit's
/// `set_anim(CHAR_DEFAULT, 0, 1)` on the first frame of a cast, **one draw
/// a figure** (`docs/TRANSPORT.md` §6).
pub const SITE_CAST: &str = "Guy::set_anim+0x97a < do_cast";

/// `Guy::set_anim+0x97a` under `Unit::do_trade+0x40` — the caravan's own
/// `set_anim(CHAR_DEFAULT, 0, 1)`, the **first instruction of the trade
/// order's step**, ahead of every one of its returns. It is silent while
/// the unit is walking (a walk category whose body has not arrived returns
/// without a roll), so the site only appears on the frames the caravan is
/// standing at one of its two cities — which is what makes it the arrival's
/// own mark (`docs/CARAVAN.md` §7.1).
pub const SITE_TRADE: &str = "Guy::set_anim+0x97a < do_trade";

/// `Guy::set_anim+0x97a` under `Unit::do_move+0x11cf` — **an unarmed
/// attack-move standing out its pause**, `do_move@005f7b30`'s
/// `set_anim(CHAR_DEFAULT, 0, 1)` at `5f8cfa` (pushes 1, 0, 0). One draw a
/// figure, every frame the pause counts down, for an order whose type is
/// `ATTACK_TO` or `GROUP_ATTACK_TO` on a type whose attack is 0. Golden
/// chapter four's Supply Wagon spends three of them a frame while it waits
/// for its escort (`docs/ORDERS.md` §24.9).
pub const SITE_PAUSE_STAND: &str = "Guy::set_anim+0x97a < Unit::do_move+0x11cf";

/// `Guy::set_anim+0x97a` under `Unit::go_inside+0x280` — the **scholar's
/// seating**, the last statement but one of `Unit::go_inside@0061a2e0` and
/// the fourteenth caller of this address (`docs/CITIES.md` §6.5.2). A unit
/// whose `ObjectData::is_scholar` holds is snapped onto its host, turned to
/// angle 0 and given `set_anim(CHAR_DEFAULT, 1, 1)`; the `force` is what
/// makes the roll unconditional, so the draw is spent once a scholar, in
/// the phase the container took it in rather than in `inc_time`.
pub const SITE_GO_INSIDE: &str = "Guy::set_anim+0x97a < Unit::go_inside+0x280";

/// `Guy::set_anim+0x97a` under `Unit::come_out+0xbae` — the **scholar's
/// rising**, the seating's mirror (item 4500). `Unit::come_out@00617c10:548`,
/// after the `o_down` recursion and before the computer's wipe: a unit whose
/// type is `SCHOLARS` (`0x34`) or `SCHOLARSKOREAN` (`0x35`) is given
/// `set_anim(CHAR_DEFAULT, 1, 1)` (`6187a1`..`6187b9`, the call returning to
/// `6187be`), so a scholar leaving a building spends its forced idle roll in
/// the phase it came out in. The 2017 sample's 5255: the person takes
/// computer 1's last Village, the captured University `1/2014` ejects its
/// first Scholar `1/21`, and theirs draws here at game draw 6.
pub const SITE_COME_OUT_SCHOLAR: &str = "Guy::set_anim+0x97a < Unit::come_out+0xbae";

/// `Guy::init_real@005db6b0`'s variant roll, one per guy created.
pub const SITE_INIT_REAL: &str = "Guy::init_real+0x52";

/// `Guy::set_anim+0x104b` — the coin a gaia bird throws for its wing beat
/// every time a walk-category animation is resolved for it: `rnd % 100 >
/// 0x31` takes `CHAR_JOG` (*Bird Flap*), anything else `CHAR_WALK`
/// (*Bird Soar*). It is its own address, not the `+0x97a` the other four
/// share, so the trace names it without a chain (`docs/SYNC.md` §3.9).
pub const SITE_BIRD_COIN: &str = "Guy::set_anim+0x104b";

/// `TypeIndex::BIRD` = `BASE_GAIATYPES`, the wild bird — the one type
/// `set_anim` names by identity twice: in the walk coin's guard and in the
/// same-category early return it is exempt from.
///
/// **The two identities are different sets, and that is not a slip.**
/// `set_anim:221`'s early return names `0x192` alone; the walk arm's coin
/// at `set_anim:620` names `0x192`, `0x193` and `0x194`. So a gull asked
/// to walk while already walking does not take the `0x192` exemption —
/// but it never reaches that test either, because `set_anim:141`'s
/// gaia-walker return (`who >= 8`, `CHAR_WALK`, inside its length) catches
/// it first. Only a **wrap** re-throws its coin.
pub const BIRD_TYPE: i32 = crate::gaia::BIRD_TYPE_INDEX;

/// The last of the three gaia bird types — `GULLBIRD`, which a finished
/// dock spawns (`docs/TRANSPORT.md` §5.2). `FLOCKBIRD` (`0x193`) sits
/// between them and no capture has one.
pub const GULL_TYPE: i32 = crate::ai::transport::ty::GULLBIRD as i32;

/// The three types `Guy::set_anim`'s walk arm throws the wing-beat coin
/// for (`set_anim:620`), which is also the set that flies: a bird is
/// carried by `Unit::do_air_physics` rather than by a ground body, so
/// `Guy::move`'s follow never runs for one.
pub const fn is_air_gaia(type_index: i32) -> bool {
    BIRD_TYPE <= type_index && type_index <= GULL_TYPE
}

/// `UnitAnimCat` — the category of each animation, 38 dwords at
/// `.rdata+0x2f370` of the shipped executable (`docs/ANIM.md` §2). The
/// idle variants and the group idles are category 0 (`CHAR_DEFAULT`), the
/// three walks and the four carrying walks are 8 (`CHAR_WALK`), the three
/// attacks 12 (`CHAR_ATTACK2`), the six deaths 15, and everything else is
/// its own category.
pub const CAT: [i8; NUM_ANIMS] = [
    0, 0, 0, 0, 0, 0, 0, 8, 8, 8, 10, 12, 12, 12, 12, 15, 15, 15, 15, 15, 15, 21, 22, 23, 24, 25,
    8, 27, 8, 29, 8, 31, 8, 33, 34, 35, 36, 37,
];

/// The figures `Unit::set_anim@00616f40` hands to `Guy::set_anim`, in
/// order: `0 .. guy_mark` (`+0xb5`, a signed byte), then `squad_size ..
/// num_guys` (`UnitTypeData +0x304`, `Unit +0xe8`). Two loops, so a crew
/// that starts below `guy_mark` is walked twice and one that starts above
/// it leaves a gap. Swept in `sweep::unit_set_anim`.
pub(crate) fn set_anim_walk(
    guy_mark: i32,
    squad_size: i32,
    num_guys: i32,
) -> impl Iterator<Item = usize> {
    let squad = 0..guy_mark.max(0);
    let crew = squad_size..num_guys.max(squad_size);
    squad.chain(crew).map(|g| g as usize)
}

/// The figures `Animal::process@005d72c0` (and `Unit::process@00610bc0`,
/// whose loops are the same two) run `Guy::process` on, in order: the
/// squad `0 .. guy_mark` (`UnitData +0xb5`, a signed byte), then the crew
/// `squad_size .. num_guys` (`UnitTypeData +0x304`, `UnitData +0xe8`). Two
/// loops, so a crew that starts below `guy_mark` is processed twice and one
/// that starts above it leaves a gap. The port's [`Sim::guys_follow_on`] walks
/// it on [`Sim::guy_walk_counts`]. Swept in `sweep::animal_process` (item
/// 2341).
pub(crate) fn process_walk(
    guy_mark: i8,
    squad_size: i32,
    num_guys: i32,
) -> impl Iterator<Item = usize> {
    set_anim_walk(i32::from(guy_mark), squad_size, num_guys)
}

/// **`Animal::process@005d72c0`'s steps** (item 2341): the think in vslot
/// `+0x188` (`Animal::work`) first, then `Guy::process` on every figure of
/// [`process_walk`], whose counts are read *after* the think. `figures`
/// answers `(guy_mark, squad_size, num_guys)`; `guys` is handed the walk.
pub(crate) fn animal_process_steps<C>(
    cx: &mut C,
    work: impl FnOnce(&mut C),
    figures: impl FnOnce(&C) -> (i8, i32, i32),
    guys: impl FnOnce(&mut C, &[usize]),
) {
    work(cx);
    let (guy_mark, squad_size, num_guys) = figures(cx);
    let walk: Vec<usize> = process_walk(guy_mark, squad_size, num_guys).collect();
    guys(cx, &walk);
} // twin of Animal::process

/// Whether `Unit::set_anim@00616f40` drops a figure's pending attack
/// (`GuyData +0x9e`) on this pass: unless **guy 0's** current slot
/// (`+0x9c`) is an attack (`UnitAnimCat[..] == CHAR_ATTACK2`).
pub(crate) fn set_anim_clears(lead: i8) -> bool {
    category(lead) != ATTACK2
}

/// The category of an animation index.
pub fn category(anim: i8) -> i8 {
    usize::try_from(anim)
        .ok()
        .and_then(|i| CAT.get(i).copied())
        .unwrap_or(0)
}

/// Whether a running-out animation restarts itself (`AnimMgr::loopings`,
/// `set_anim(same, 0, 1)`) or falls back to the idle (`set_anim(DEFAULT,
/// 0, 1)`). The flag is per animation *file*, listed by name under
/// `<LOOPING>` / `<NONLOOPING>` in the install's `anim_graphics.xml`
/// (`GraphicPieces::init_anims_pool@008fca40`); which file a piece's slot
/// names is packet data this sim does not read, so the rule here is by
/// slot, from the names: the attacks, deaths, pack/unpack and the two
/// dumps are non-looping, every walk, idle, turn and work animation loops.
/// For a category-0 animation the flag changes nothing — both restarts
/// go through the idle roll (§4) — so it matters only for the dumps, the
/// attacks (§6) and the turns.
///
/// **The turns loop** (item 3735, `docs/AI.md` §364.1): every one of the
/// 546 `CHAR_TURN_LEFT`/`CHAR_TURN_RIGHT` rows of the shipped
/// `unit_graphics.xml` names a file under `<LOOPING>` — a packed siege
/// engine's names its wagon's walk — so a turn that runs out restarts
/// itself, `set_anim(same, 0, 1)`, and pays no idle roll
/// (`rondata::artdata`'s `every_turn_slot_names_a_looping_file` holds
/// the install to it). The name rule had them non-looping, and the French
/// Medieval pair's Trebuchet `1/98` paid the roll on frame 3108 that the
/// original does not.
///
/// **This is only the third of `Guy::inc_time`'s three tests.** The
/// original reads `loopings[packet->ids[slot]]` behind `slot <
/// packet->count` and `ids[slot] >= 0`, and those two are
/// [`Sim::packet_has`]: a slot the piece's packet does not name has no
/// animation id and is non-looping whatever this rule says. The caller
/// asks both (§3.6).
pub fn non_looping(anim: i8) -> bool {
    ((ATTACKWALK..=ANIM_UNPACK).contains(&anim) && anim != TURN_LEFT && anim != TURN_RIGHT)
        || anim == DUMP_WOOD
        || anim == DUMP_ORE
}

/// One figure's clock — `GuyData` `+0x74..+0x9d` (`docs/ANIM.md` §1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guy {
    /// `cur_time`: frames into the animation.
    pub cur_time: u32,
    /// `end_time`: the animation's length; 0 right after `init_real`,
    /// [`UNKNOWN`] when the table has no entry for this piece and slot.
    pub end_time: u32,
    /// `last_time`: `cur_time` before the step; −1 after a `set_anim`.
    pub last_time: i32,
    /// `cur_anim`: the `UnitAnim` slot.
    pub anim: i8,
    /// `gpiece`: the graphic piece, −1 when the table could not name one.
    pub gpiece: i32,
    /// **The piece `guy_flags & 8`'s packet half was read off** — the
    /// `gpiece` the guy held when `Guy::init_real@005db6b0` last ran.
    /// `init_real` re-pieces the guy first (`:33`, `update_gpiece`) and
    /// sets the bit from that piece's packet (`:179`); nothing after it
    /// writes the bit, and `Guy::update_gpiece@005d8530` moves the piece
    /// and leaves `+0x9a` alone. So a guy re-pieced **without** an
    /// `init_real` keeps the answer its old piece gave: an age's loop
    /// (`Leader::gain_tech:2372`) is the one such writer a capture has
    /// reached. [`Sim::guy_turns`] reads this, never `gpiece`
    /// (`docs/ANIM.md` §4.8).
    pub flag_piece: i32,
    /// `stopped`: the body stood on its destination at the last follow.
    pub stopped: bool,
    /// `+0x9e` — **the attack this guy owes**, deferred by
    /// [`Sim::guy_set_anim`] because the body was still walking or still
    /// turning when the swing asked for it, and paid by `Guy::move`'s own
    /// two arms on a later frame (§6.2). Zero for none; `1` when the
    /// request carried its third argument and the slot itself otherwise,
    /// which is how the consumption knows whether to roll.
    pub pending_attack: i8,
    /// `+0xa0` — the attack asked for while an attack was **already
    /// playing**, which `Guy::inc_time` pays when that one runs out
    /// (§6.2). Encoded the same way as [`Guy::pending_attack`].
    pub queued_attack: i8,
    /// `ox`/`whom` (`+0x8e`/`+0x9f`) — **what this figure last swung at**.
    /// `Guy::clear` sets `−1`, and `Unit::set_attack@005fce70` writes the
    /// target into every guy on each strike `Unit::fight` makes. Its one
    /// reader here is `fight`'s recharging arm, which does not ask for the
    /// idle again while guy 0 is already aimed at the order's target
    /// (`docs/ORDERS.md` §22).
    ///
    /// `Unit::move_step`'s cavalry-archer write (`+0x2b4 & 0x200000`)
    /// aims them at the fire on the move's target too
    /// ([`crate::Sim::cavarch_step_anim`]).
    pub aim: Option<crate::combat::Obj>,
    /// A **crew** guy's own body, or `None` for one that has none.
    ///
    /// Guy 0's body is the unit's — `Movement::body` and
    /// `Movement::facing`, which the unit step's turn rate reads — so it
    /// is never held here. A crew guy whose piece names a track offset
    /// (`Art::tracks`) has a second body that walks its own destination,
    /// and this is it; one without stands on its leader and is turned by
    /// it, so it has none either (`Guy::do_turn@005d97a0:37` recurses only
    /// into the trackless crew).
    pub follow: Option<Follow>,
    /// **A trackless crew figure's own point while it stands off its
    /// leader** (item 5193, `docs/RECGAME.md` §76). `None` is the rule:
    /// a trackless crew figure stands on guy 0's body. A figure whose
    /// piece loses its track keeps its `x`/`y` and `des` at that moment,
    /// because `Guy::update_gpiece@005d8530:66–68` zeroes the track and
    /// writes no point. It stays until guy 0's crew loop tells it guy 0's
    /// point ([`Sim::crew_des`]) and its own `Guy::move` snaps it there
    /// (`005d9240`, `LAB_005d96cb`: a figure with no track goes straight to
    /// `des`). Row 30's who 7 `4200` (TI 269) on 10203: guy 2 holds
    /// (38220, 25252) through 10231 in theirs.
    pub parked: Option<Parked>,
    /// **A trackless crew figure's own `angle` (`+0x18`) while it is not
    /// guy 0's** (item 5201, `docs/RECGAME.md` §81). `None` is the rule:
    /// `Guy::do_turn@005d97a0:37` turns every trackless crew figure with
    /// guy 0, so it faces guy 0's way. `Unit::swap_team@006118d0` is the
    /// exception: its `set_new_location(…, 1, 1)` snaps guy 0 and, through
    /// `Guy::set_angle@005d9010:64`'s crew loop, every crew figure to the
    /// unit's `angle` (`+0x50`), and its per-guy loop then copies the old
    /// figure's `angle` back onto the squad alone. The crew keep the unit's
    /// angle, with `des_angle` the same, until guy 0's next `do_turn`. Row
    /// 85's who 1 `88` (TI 269), bribed by who 1 on the tick from 9327: guys 1 and 3
    /// print 1927872512 in theirs, guy 0 −2029096344.
    pub own_angle: Option<Angle>,
    /// **A trackless crew figure's own `last_speed` and `avg_speed`
    /// (`+0x80`/`+0x84`) while they are not guy 0's** (items 5469 and 5488,
    /// `docs/RECGAME.md` §206, §212). `None` is the rule: a trackless crew figure on guy 0's point takes guy 0's step as
    /// its own `last_speed` every frame, because `Unit::process@00610bc0:540`
    /// runs guy 0's `Guy::move@005d9240` first and the figure's own then
    /// snaps it over the same remainder (`LAB_005d96cb`), so the two
    /// running quarters (`:235`–`:236`) stay equal once they are. They are
    /// not equal when a figure loses its track:
    /// `Guy::update_gpiece@005d8530:66–68` zeroes the track and keeps the
    /// figure's own `GuyData`, and no placement after writes `+0x80` or
    /// `+0x84` (item 1164). From there the figure folds its own quarter,
    /// and under truncation `(20·3 + 22) / 4` stays 20 while `(22·3 +
    /// 22) / 4` stays 22. Row 1059's who 3 Caravan `119` (TI 61) on 21,876:
    /// guy 1 prints 22 in theirs, guy 0 20.
    ///
    /// **A parked figure holds its own whatever guy 0's are** (item 5488):
    /// its next `Guy::move` steps from its own point, so the step it writes
    /// to `+0x80` and folds into `+0x84` is its own remainder and not guy
    /// 0's. `Guy::set_anim@005da300:616` reads the average too, for the
    /// walk slot (`walk_variant`).
    pub own_speed: Option<OwnSpeed>,
    /// A pivot figure's turret (`docs/COMBAT.md` §55): zero on every
    /// figure whose piece has no `<RESTRICTION>` row.
    pub turret: Turret,
    /// **Where the figure stood, and which way it faced, when its last
    /// `Guy::move` began** — `last_x`/`last_y` (`+0x68`/`+0x6c`) and
    /// `last_angle` (`+0x1c`), which `Guy::move@005d9240:44–50` copies
    /// from `x`/`y` and `angle` at its head, before anything in it moves
    /// or turns the figure (`docs/CHECKSUM.md` §16). Written at the head of
    /// [`Sim::process_movement_on`] for every figure the frame walks, and by
    /// an age's seating ([`Sim::age_snap_units`], `Guy::set_new_location(…,
    /// 1)` writing the point, item 4238) and by a type change's
    /// (`Unit::set_type`'s `Guy::set_new_location(guy i, x, y, 1)`, item
    /// 4263, in its adapter's `seat_guy`); read only by the units and guys
    /// lines. `None` until the first walk, which the line
    /// takes as the figure's own point and facing — `Unit::init`'s seating
    /// (`Guy::set_new_location(…, 1)`, `005d86f0:66`) writes `last` equal
    /// to the point.
    pub last: Option<(Pos, Angle)>,
    /// `z` (`+0x14`) where a terraform left it behind the ground, with the
    /// point the figure stood on: read only while it stands there
    /// ([`crate::units::stored_z`], item 4660). `None`: the ground.
    pub z_held: Option<(Pos, i32)>,
    /// `last_z` (`+0x70`) where a terraform left it behind the ground, until
    /// the next `Guy::move` head copies `z` into it (item 4660).
    pub last_z_held: Option<i32>,
}

/// **A pivot figure's turret** — `GuyData +0x20 turret_angles[4]`, `+0x30
/// des_turret_angles[4]` and `+0x96 node_flags`, all zero from
/// `Guy::clear@005db590`.
///
/// `Guy::set_all_pivots@005d8bc0` writes `des[k]`, the node's bearing on
/// the target less the figure's angle, for every node whose range holds
/// it; `Guy::process@005e0230:30–56` turns each `angles[k]` toward its
/// `des[k]` by 15° (`0xaaa_aaaa`) a frame, snapping inside 15°, and sets
/// node bit `k` once they meet. A release on node `n` of a pivot piece
/// fires only with bit `n & 3` set (`execute_game_events`' gate), and
/// leaves at the turret's angle ([`crate::data::pivot::release_offset`]).
/// `GUYS=4` prints all three.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Turret {
    /// `turret_angles`: where each pivot points, relative to the figure.
    pub angles: [i32; 4],
    /// `des_turret_angles`: where `set_all_pivots` last told it to point.
    pub des: [i32; 4],
    /// `node_flags`: bit `k` once `angles[k]` has reached `des[k]`.
    pub node_flags: u16,
    /// `des_node_flags` (`+0x98`): bit `k` where `set_all_pivots` last
    /// found node `k + 4`'s range holding the bearing (`005d8bc0:129`).
    /// Cleared with `node_flags` in the one 32-bit store; nothing here
    /// reads it.
    pub des_flags: u16,
    /// `turret_inc` (`+0x40`): **the bits of an `f32`**, carried and never
    /// computed on (item 4420, `docs/CHECKSUM.md` §23.9). `Guy::clear`
    /// zeroes it and `Guy::init_real` does not, and its one store of a
    /// value is `Unit::come_out@00617c10:502`'s 90.0 on a missile's guy 0
    /// ([`crate::units::come_out_view::MISSILE_FIGURE_90`]). So it outlives
    /// the missile: the next unit `Unit::init` seats in that object number
    /// keeps guy 0 (`guy_mark` survives `Object::init`, `:68`–`:74`) and
    /// with it the word ([`Sim::init_guys`]). `Unit::swap_team` copies it.
    /// Only the dump and the renderer read it.
    pub inc: u32,
}

impl Turret {
    /// `Guy::clear`'s.
    pub const ZERO: Turret = Turret {
        angles: [0; 4],
        des: [0; 4],
        node_flags: 0,
        des_flags: 0,
        inc: 0,
    };

    /// `Guy::process@005e0230:30–56`, one frame: each turret on its
    /// desired angle sets its bit; one within 15° (`0xaaa_aaaa`, the
    /// difference folded by `~` past a half turn) snaps there and sets it;
    /// any other turns 15° toward it, down while `angle − des` is below a
    /// half turn as unsigned and up otherwise. A bit is never cleared
    /// here — only `set_all_pivots` and `Guy::clear` do.
    pub fn step(&mut self) {
        for k in 0..4 {
            let (a, d) = (self.angles[k], self.des[k]);
            if a == d || crate::combat::fight::turret_near(a, d) {
                self.angles[k] = d;
                self.node_flags |= 1 << k;
            } else if (a.wrapping_sub(d) as u32) < 0x8000_0000 {
                self.angles[k] = a.wrapping_sub(0x0aaa_aaaa);
            } else {
                self.angles[k] = a.wrapping_add(0x0aaa_aaaa);
            }
        }
    }
}

/// A trackless crew figure's own `x`/`y` (`+0xc`/`+0x10`) and `des`
/// (`+0x5c`/`+0x60`) while they are not guy 0's ([`Guy::parked`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Parked {
    /// Where the figure stands.
    pub at: Pos,
    /// Where its leader last told it to be.
    pub des: Pos,
}

impl Guy {
    /// The point this figure stands on, with `lead` guy 0's body point:
    /// a tracked figure's own body, a parked one's point, else the
    /// leader's.
    pub fn point(&self, lead: Pos) -> Pos {
        match (self.follow, self.parked) {
            (Some(f), _) => f.body.pos,
            (None, Some(p)) => p.at,
            (None, None) => lead,
        }
    }

    /// `Guy::move@005d9240`'s trackless arm for a parked figure, after its
    /// head copied the point into `last`: a figure off its `des` goes
    /// straight there (`LAB_005d96cb`), and one that lands on `lead`, guy
    /// 0's point, is the leader's again.
    pub fn parked_move(&mut self, lead: Pos) {
        if let Some(p) = &mut self.parked {
            p.at = p.des;
            if p.at == lead {
                self.parked = None;
            }
        }
    }
}

/// `last_speed` and `avg_speed` (`GuyData +0x80`/`+0x84`) of a crew figure
/// with no track, where they are not guy 0's: [`Guy::own_speed`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct OwnSpeed {
    /// `last_speed`: the figure's own step on its last `Guy::move`.
    pub last: i32,
    /// `avg_speed`: its running quarter.
    pub avg: i32,
}

impl OwnSpeed {
    /// A body's pair.
    pub fn of(body: &crate::movement::Body) -> OwnSpeed {
        OwnSpeed {
            last: body.last_speed,
            avg: body.avg_speed,
        }
    }

    /// `Guy::move@005d9240`'s write and its tail: `+0x80 = step`, then
    /// `:235`–`:236`'s quarter, truncating toward zero.
    pub fn step(self, step: i32) -> OwnSpeed {
        OwnSpeed {
            last: step,
            avg: (self.avg * 3 + step) / 4,
        }
    }
}

/// A crew guy's own body — `GuyData`'s second half, for the guys
/// `Guy::move`'s third branch walks.
///
/// `docs/MOVEMENT.md`, "The follower's destination". Everything here is a
/// field of the same `GuyData` the clock above is; they are split only
/// because guy 0's live on [`crate::Movement`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Follow {
    /// `x` / `y` (`+0xc` / `+0x10`), with `last_speed` and `avg_speed`
    /// (`+0x80` / `+0x84`) — this guy's own [`crate::movement::Body`].
    pub body: crate::movement::Body,
    /// `des_x` / `des_y` (`+0x5c` / `+0x60`): where it is trying to be,
    /// written by its leader's `Guy::set_new_location` on every frame the
    /// leader moves and left alone on every frame it does not.
    pub des: Pos,
    /// `angle` (`+0x18`): its own facing, turned by its own `Guy::move`.
    pub facing: Angle,
    /// `des_angle` (`+0x64`): its leader's facing, as of the last frame
    /// the leader moved.
    pub des_angle: Angle,
    /// `track_dx` / `track_dy` (`+0x54` / `+0x58`), from [`Art::tracks`].
    pub track: (i32, i32),
}

/// The length a guy takes when the table has none for its piece and slot:
/// the clock steps but never wraps, so a missing entry costs no draw
/// (§6). The original's own fallback is [`MISSING`], and it is not taken
/// here because an unobserved length and a missing slot cannot be told
/// apart *from a dump* — only from the install's own tables, which is
/// what [`Art::gaia_lengths`] carries for the types it covers.
pub const UNKNOWN: u32 = u32::MAX;

/// `AnimationPacket::get_game_frames@00918cc0`'s own `return 3`: the
/// length of a slot the packet does not name. It is reachable only where
/// the slot list is known — the gaia types the install describes — and it
/// is what a bird's `CHAR_DEFAULT` is worth, since `WILDBIRD` names two
/// animations and neither is an idle.
pub const MISSING: u32 = 3;

impl Guy {
    /// `Guy::set_new_location(…, 1)`: `z` from the ground at the new point
    /// and `last_z = z` (`005d86f0:58`–`:62`), so neither is held (item 4660).
    pub fn seat_heights(&mut self) {
        self.z_held = None;
        self.last_z_held = None;
    }

    /// `Guy::move@005d9240:47`'s head, `last_z = z`, called once
    /// [`Guy::last`] holds the point the figure stands on: a `z` held on that
    /// point is the `last_z` now, and otherwise the ground under it is
    /// (item 4660).
    pub fn move_head_heights(&mut self) {
        let at = self.last.map(|(p, _)| p);
        self.last_z_held = self.z_held.filter(|(p, _)| Some(*p) == at).map(|(_, v)| v);
    }

    /// `Guy::init_real@005db6b0`'s clock, before its draw: nothing played,
    /// so the first `inc_time` overflows at once.
    pub const fn fresh(gpiece: i32) -> Guy {
        Guy {
            cur_time: 0,
            end_time: 0,
            last_time: -1,
            anim: DEFAULT,
            gpiece,
            flag_piece: gpiece,
            stopped: true,
            pending_attack: 0,
            queued_attack: 0,
            aim: None,
            follow: None,
            parked: None,
            own_angle: None,
            own_speed: None,
            turret: Turret::ZERO,
            last: None,
            z_held: None,
            last_z_held: None,
        }
    }
}

/// One `<RELEASEEVENT>`, as [`Art::releases`] holds it: the game frame it
/// fires on, its node, whether its ammo is harmless (`do_damage="0"`) —
/// item 853, `docs/ORDERS.md` §39.5 — whether it is a missile
/// (`missile="1"`, item 1625, `docs/AI.md` §174), and whether it burns
/// (`flame="1"`, `ammo_flags & 0x10`, item 3580, `docs/AI.md` §313), and
/// whether it punctures (`puncture="1"`, `ammo_flags & 1`, item 3679,
/// [`crate::combat::Projectile::punctures`]), and the round's graphic piece
/// (`init_unit_events@008e2520:284`: [`crate::combat::FIRST_AMMO_PIECE`]
/// plus the `<AMMO>`'s index; [`crate::combat::Projectile::gpiece`], item
/// 4175).
pub type Release = (u32, i8, bool, bool, bool, bool, i32);

/// The art the clock reads — an input, like the map.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Art {
    /// `(gpiece, anim) → frames`: `AnimMgr::frames[action_ids[anim]]`,
    /// what `set_anim` writes into `end_time`.
    pub lengths: BTreeMap<(i32, i8), u32>,
    /// `(owner, unit type, sub, guy_num) → gpiece`, the piece
    /// `get_unit_gpiece` picks. `sub` is the gender bit `o & 1` for a
    /// player's unit and `(seed + o) % 3` for a gaia type (§3).
    pub pieces: BTreeMap<(Player, usize, u8, u8), i32>,
    /// The unit types whose pieces come three to a type by `(seed + o) % 3`
    /// — `TypeIndex` `0x192..0x19e`, the birds and the herd animals.
    pub gaia_types: BTreeSet<usize>,
    /// `gpiece → (slot → frames)` for every graphic piece the install's own
    /// `<UNIT>` entries name — the same table as [`Art::lengths`], read
    /// from the whole of `unit_graphics.xml` rather than from what a dump
    /// happened to play, and **it wins where it speaks**.
    ///
    /// The difference is not cosmetic. A dump shows a length only where
    /// something played it, and the fallback for a length nothing knew was
    /// `CHAR_DEFAULT` — so a scout that rolled `IDLE1` played its default
    /// idle instead, and its clock ran to the wrong number
    /// (`docs/ANIM.md` §3.2). A piece here has its **whole** slot list, so
    /// a slot it omits is the packet's own missing slot: [`MISSING`]
    /// frames, and a variant the roll must fall back from.
    piece_lengths: BTreeMap<i32, BTreeMap<i8, u32>>,
    /// Deterministic FNV-1a content digest of [`Self::piece_lengths`], kept
    /// up to date by every mutator so [`crate::units::slots::PieceCache`]
    /// catches same-length replacements both in and out of `Sim::tick`.
    piece_hash: u64,
    /// `(TypeIndex, variant, slot) → frames` for the gaia types, read from
    /// the install's own `unit_graphics.xml` rather than from a dump
    /// (`rondata::artdata`, §3.1). It is the stronger of the two sources
    /// and takes precedence where it speaks: a `(type, variant)` it
    /// mentions at all is one whose **whole slot list** is known, so a
    /// slot missing from it is the packet's own missing slot and takes
    /// [`MISSING`] rather than [`UNKNOWN`].
    ///
    /// This is what gives gaia's bird a length. No dump prints owner 9,
    /// so its piece is unknown and every `lengths` lookup fails; the
    /// install says `WILDBIRD` plays *Bird Soar* for `CHAR_WALK` and
    /// *Bird Flap* for `CHAR_JOG`, 31 frames and 23 (`docs/SYNC.md` §3.9).
    gaia_lengths: BTreeMap<(i32, u8, i8), u32>,
    /// Deterministic FNV-1a content digest of [`Self::gaia_lengths`].
    gaia_hash: u64,
    /// `(TypeIndex, (seed + o) % 3) → the variant whose piece loads`, for
    /// the gaia types (`rondata::artdata::GaiaVariants`, item 4208):
    /// `GraphicPieces::get_unit_gpiece@0090c030`'s gaia arm walks the
    /// variant down to the first `{GRAPH}-TYPE{v}` the install ships.
    /// Empty when the install was not read, which leaves a gaia figure the
    /// piece [`Art::pieces`] gives it, or none.
    pub gaia_variants: BTreeMap<(i32, u8), u8>,
    /// The graphic pieces whose `<UNIT>` names a `skeleton` — a corpse
    /// (`RData::unit_data +0x20 != -1`), which `DeathObj::init` keeps at
    /// `+0x44`: the death object of such a piece lives
    /// [`Sim::CORPSE_FADE_END`] past its animation, and one without
    /// [`Sim::BODY_FADE_END`] (`docs/GOLDEN.md` §127).
    pub piece_skeletons: BTreeMap<i32, i32>,
    /// **Each unit piece's scorched body** (item 4747, `docs/COMBAT.md`
    /// §42.1): `RData::unit_data +0x24`, `UnitRDataStruct::scorch`. A
    /// burning death (`dtype` 4) hands a figure whose piece has one the
    /// alternate animation, and `DeathObj::init@008d4c60` moves its record
    /// onto this piece, four slots on.
    pub piece_scorches: BTreeMap<i32, i32>,
    /// `gpiece → (track_dx, track_dy)`: the offset a **crew** guy is held
    /// at behind and beside the guy it follows —
    /// `GuyData::track_dx / track_dy` (`+0x54` / `+0x58`), which
    /// `Guy::update_gpiece@005d8530` reads out of the piece's own art
    /// (`rondata::artdata::piece_tracks`).
    ///
    /// A piece absent here has no track, which is the answer for every
    /// guy 0 and for a crew guy that stands on its leader: both branches
    /// of `Guy::move` that read the pair test it against zero. A guy with
    /// a track walks its own body toward its own destination and makes its
    /// own `set_anim` decisions — `docs/MOVEMENT.md`, "The follower's
    /// destination".
    pub tracks: BTreeMap<i32, (i32, i32)>,
    /// `gpiece → (attack slot → the frames its shot leaves on)`, read from
    /// `unit_graphics.xml`'s `<RELEASEEVENT>` rows
    /// (`rondata::artdata::piece_releases`, `docs/COMBAT.md` §9.0).
    ///
    /// **A unit's arrow is not launched by `Unit::fight`.** `fight` sets
    /// the swing and the reload; `GraphicEvents::execute_game_events
    /// @008e48e0` walks the guy's current animation's event list once a
    /// frame and adds one `Ammo` for every event whose frame the clock has
    /// just crossed — `last_time < t <= cur_time`. So the shot's frame,
    /// and with it the two scatter draws, are this table's and not
    /// `fight`'s.
    ///
    /// Empty when the install was not read, and a piece absent from it
    /// does not shoot through this path at all.
    ///
    /// Each entry is `(frame, node, harmless)`, in the file's order (item
    /// 853, `docs/ORDERS.md` §39.5): two events on one frame are two
    /// rounds, the Fighter's two guns; the node is what the launch point
    /// and a strafer's landing are taken from; and `harmless` is the
    /// ammo's `do_damage="0"`, a round that lands without damage.
    pub releases: BTreeMap<i32, BTreeMap<i8, Vec<Release>>>,
    /// `gpiece → (slot → its `<PLANERELEASE>` rows)`: the event kind 5 that
    /// puts a plane out of an Aircraft Carrier ([`crate::air::deck`],
    /// `rondata::artdata::plane_releases`, item 5515).
    pub plane_releases: BTreeMap<i32, BTreeMap<i8, Vec<crate::air::deck::PlaneRelease>>>,
    /// `TypeIndex → (node → (minangle, maxangle))` — the unit types whose
    /// figure carries a **pivot**, read from `unit_graphics.xml`'s
    /// `<RESTRICTION>` rows (`rondata::artdata::pivot_restrictions`,
    /// `docs/COMBAT.md` §52). `Unit::set_attack` asks each restricted
    /// node whether it can bear on the target, and when every one can,
    /// `Unit::fight` shoots without turning the unit.
    ///
    /// Empty when the install was not read, which leaves every type
    /// turning to face its target, as it did before the table existed.
    pub pivots: BTreeMap<i32, BTreeMap<i32, (i32, i32)>>,
    /// `TypeIndex → fire_proj` for the types whose graphic carries an
    /// `<INSTANTHIT ammo>` — the cruise missile, the two nuclear missiles
    /// and the V2 — as `GraphicEvents::init_unit_events@008e2520:447`
    /// writes `UnitType +0x2cc`: [`crate::combat::FIRST_AMMO_PIECE`] plus
    /// the `<AMMO>`'s index (`rondata::artdata::instant_hits`, item 4175).
    /// A type absent here keeps `:188`'s `FIRST_AMMO_PIECE`
    /// ([`Sim::fire_proj`]).
    pub fire_proj: BTreeMap<i32, i32>,
    /// The ammo graphic pieces whose `ammo_flags & 1` is set (`puncture="1"`,
    /// `GraphicPieces::verify_ammo_flags@009072e0`): retained by casualty
    /// sprites, and the pieces a building's round sticks with (item 4515,
    /// [`crate::combat::Projectile::punctures`]).
    pub casualty_attachments: BTreeSet<i32>,
}

impl Art {
    const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

    #[inline]
    fn fnv_u64(mut h: u64, x: u64) -> u64 {
        h ^= x;
        h.wrapping_mul(Self::FNV_PRIME)
    }

    fn hash_piece_lengths(map: &BTreeMap<i32, BTreeMap<i8, u32>>) -> u64 {
        if map.is_empty() {
            return 0;
        }
        let mut h = Self::FNV_OFFSET;
        for (&gpiece, slots) in map {
            h = Self::fnv_u64(h, gpiece as u32 as u64);
            h = Self::fnv_u64(h, slots.len() as u64);
            for (&anim, &frames) in slots {
                h = Self::fnv_u64(h, (anim as u8 as u64) | ((frames as u64) << 8));
            }
        }
        h
    }

    fn hash_gaia_lengths(map: &BTreeMap<(i32, u8, i8), u32>) -> u64 {
        if map.is_empty() {
            return 0;
        }
        let mut h = Self::FNV_OFFSET;
        for (&(ty, variant, anim), &frames) in map {
            h = Self::fnv_u64(h, ty as u32 as u64);
            h = Self::fnv_u64(
                h,
                (variant as u64) | ((anim as u8 as u64) << 8) | ((frames as u64) << 16),
            );
        }
        h
    }

    /// Read-only view of the install's `gpiece → (slot → frames)` map.
    #[inline]
    pub fn piece_lengths(&self) -> &BTreeMap<i32, BTreeMap<i8, u32>> {
        &self.piece_lengths
    }

    /// Replace the install's `piece_lengths` map and recompute its content digest.
    pub fn set_piece_lengths(&mut self, map: BTreeMap<i32, BTreeMap<i8, u32>>) {
        self.piece_hash = Self::hash_piece_lengths(&map);
        self.piece_lengths = map;
    }

    /// Insert or replace one piece's slot table and recompute the digest.
    pub fn insert_piece_lengths(&mut self, gpiece: i32, slots: BTreeMap<i8, u32>) {
        self.piece_lengths.insert(gpiece, slots);
        self.piece_hash = Self::hash_piece_lengths(&self.piece_lengths);
    }

    /// Insert or overwrite one `(gpiece, anim) → frames` slot and recompute the digest.
    pub fn insert_piece_slot(&mut self, gpiece: i32, anim: i8, frames: u32) {
        self.piece_lengths
            .entry(gpiece)
            .or_default()
            .insert(anim, frames);
        self.piece_hash = Self::hash_piece_lengths(&self.piece_lengths);
    }

    /// Read-only view of the install's `(type, variant, slot) → frames` gaia map.
    #[inline]
    pub fn gaia_lengths(&self) -> &BTreeMap<(i32, u8, i8), u32> {
        &self.gaia_lengths
    }

    /// Replace the install's `gaia_lengths` map and recompute its content digest.
    pub fn set_gaia_lengths(&mut self, map: BTreeMap<(i32, u8, i8), u32>) {
        self.gaia_hash = Self::hash_gaia_lengths(&map);
        self.gaia_lengths = map;
    }

    /// Insert or overwrite one `(type, variant, slot) → frames` gaia entry and recompute the digest.
    pub fn insert_gaia_length(&mut self, key: (i32, u8, i8), frames: u32) {
        self.gaia_lengths.insert(key, frames);
        self.gaia_hash = Self::hash_gaia_lengths(&self.gaia_lengths);
    }

    #[inline]
    pub(crate) fn piece_hash(&self) -> u64 {
        self.piece_hash
    }

    #[inline]
    pub(crate) fn gaia_hash(&self) -> u64 {
        self.gaia_hash
    }

    /// The length of `anim` on `gpiece`, if the table has it.
    pub fn length(&self, gpiece: i32, anim: i8) -> Option<u32> {
        self.lengths.get(&(gpiece, anim)).copied()
    }

    /// Whether [`Art::gaia_lengths`] describes this type and variant — a
    /// packet whose slot list is known, so a lookup that misses is a
    /// missing slot rather than an unobserved one.
    pub fn knows_gaia(&self, ty: i32, variant: u8) -> bool {
        self.gaia_lengths
            .range((ty, variant, i8::MIN)..=(ty, variant, i8::MAX))
            .next()
            .is_some()
    }
}

/// `first_bird_piece`, as `GraphicPieces::init_piece_ranges@008f70e0`
/// writes it: `0xea8d`, the first of the twelve gaia types' three pieces
/// each (`rondata::artdata::FIRST_BIRD_PIECE`, `docs/FORMATS.md`).
pub const FIRST_BIRD_PIECE: i32 = 0xea8d;

/// The idle variant `set_anim` picks from `p = rand % 100` when the guy was
/// already idle (`docs/ANIM.md` §4.1): 0 up to 69, `IDLE1` to 82, `IDLE2` to
/// 95, `IDLE3` above — with two collapses: a guy with `guy_flags & 0x20`
/// takes `IDLE1` for anything above 69, and a peasant standing on a tile
/// whose mask has `& 3` takes `IDLE1` for anything above 82.
pub fn idle_variant(p: i32, flag_0x20: bool, peasant_on_masked: bool) -> i8 {
    if p <= 69 {
        DEFAULT
    } else if flag_0x20 || p <= 82 || peasant_on_masked {
        IDLE1
    } else if p <= 95 {
        IDLE2
    } else {
        IDLE3
    }
}

/// `Guy::init_real`'s variant from its own `rand % 100`: 0 up to 69, then
/// `IDLE1`, `IDLE2`, `IDLE3` by tens.
pub fn init_variant(p: i32) -> i8 {
    if p < 70 {
        DEFAULT
    } else if p < 80 {
        IDLE1
    } else if p < 90 {
        IDLE2
    } else {
        IDLE3
    }
}

/// The herd centre a wandering animal measures from — `Animal::do_idle@
/// 005d7460`'s `((wx + 2·cx) · 0x300 + 0x480) / 3` on each axis: a third of
/// the way from the home cell's centre to the wander centre's, in position
/// units.
pub fn herd_centre(cx: i32, cy: i32, wx: i32, wy: i32) -> Pos {
    Pos::new(
        ((wx + 2 * cx) * 0x300 + 0x480) / 3,
        ((wy + 2 * cy) * 0x300 + 0x480) / 3,
    )
}

/// The animals' wander radius around the herd centre.
pub const WANDER_NEAR: i32 = 0x181;

/// `GraphicPieces::init_piece_ranges@008f70e0`'s four nested strides —
/// literals in the executable, and the coordinates
/// `GraphicPieces::get_unit_gpiece` sums (`docs/ANIM.md` §3.2, §3.4).
///
/// `first_unit_piece` is zero, `num_unit_pieces` is one art style's worth
/// of unit records, and `total_num_unit_pieces` is `0xc606` — four crews
/// of [`PIECES_PER_CREW`] plus the six "over time" merchant pieces.
pub const PIECES_PER_STYLE: i32 = 0x160;
/// Six art styles: one step of the **age bracket** coordinate.
pub const PIECES_PER_AGE: i32 = 0x840;
/// Three age brackets: one step of the **gender** coordinate, which is
/// the same slot the `-PACKED` art sits in.
pub const PIECES_PER_GENDER: i32 = 0x18c0;
/// Two genders: one step of the **crew** coordinate, `guy_num`.
pub const PIECES_PER_CREW: i32 = 0x3180;
/// `GraphicPieces::first_unit_piece` — zero, and the answer
/// `get_unit_gpiece` falls back to when its four walks find nothing.
pub const FIRST_UNIT_PIECE: i32 = 0;
/// `GraphicPieces::total_num_unit_pieces`: the four crews and the six
/// "over time" merchant pieces after them.
pub const TOTAL_UNIT_PIECES: i32 = 0xc606;

/// **An unpacked merchant's "over time" piece** —
/// `get_unit_gpiece@0090c030:104`–`:140`, by the nation's build style and
/// the leader's age bracket, for every figure alike:
///
/// ```text
/// if (bracket == 1 or (bracket == 0 and build == 6))
///    and (build == 3 or build == 1 or build >= 6):
///     3 → total − 6   1 → total − 5   6 → total − 4 + bracket
///     7 → total − 2   8 → total − 1   else → total − 6
/// ```
///
/// The six are `MERCHANT-KOREAN-AGE3`, `-NEUROPE-AGE3`, `-IROQUOIS-AGE0`,
/// `-IROQUOIS-AGE3`, `-COLONIAL-AGE3` and `-EINDIAN-AGE3`
/// (`unit_node_from_gpiece@00901c30:174`). The caller keeps it only where
/// the art has the piece — `data_pieces[piece] != 0`. run995d's Dutch
/// (`BUILD_CONTINENT 1`) Armed Merchant `1/51` re-pieces both figures to
/// 50689 on its unpack's last frame, 15717 (item 3369, `docs/AI.md` §285).
pub fn stall_piece(build: i32, bracket: i32) -> Option<i32> {
    let age = bracket == 1 || (bracket == 0 && build == 6);
    let style = build == 3 || build == 1 || build >= 6;
    if !(age && style) {
        return None;
    }
    let back = match build {
        1 => 5,
        6 => 4 - bracket,
        7 => 2,
        8 => 1,
        _ => 6,
    };
    Some(TOTAL_UNIT_PIECES - back)
}

impl Sim {
    /// The two coordinates a **leader** contributes to
    /// `get_unit_gpiece`'s sum: the nation's art style
    /// (`Tribe::unit_continent`) and the age bracket
    /// `age < 5 ? age / 3 : 2` off `LeaderDataEncrypt::ages` (`+0xdc`,
    /// which the function reads through its `^ 0x62766`).
    ///
    /// A `who` this simulation keeps no leader for is the function's own
    /// `param_2 == −1`: style 0 and bracket 0, and no gender walk.
    /// The leader's nation's `BUILD_CONTINENT` (`Tribe +0x64`).
    fn leader_build_continent(&self, who: Player) -> i32 {
        self.tech
            .get(who as usize)
            .and_then(|p| self.tables.tech_tree.tribes.get(p.tribe))
            .map_or(0, |t| t.build_continent)
    }

    fn leader_art(&self, who: Player) -> (i32, i32) {
        let Some(p) = self.tech.get(who as usize) else {
            return (0, 0);
        };
        let style = self
            .tables
            .tech_tree
            .tribes
            .get(p.tribe)
            .map_or(0, |t| t.unit_continent);
        let age = p.ages;
        (style, if age < 5 { age / 3 } else { 2 })
    }

    /// `GraphicPieces::get_unit_gpiece@0090c030`'s **unit** arm: the piece
    /// a guy of `ty` owned by `who` plays, derived rather than looked up
    /// (`docs/ANIM.md` §3.4).
    ///
    /// The sum is `(TypeIndex − 0x32)` plus the four strides above times
    /// the four coordinates — style, age bracket, gender and crew — and
    /// the function then *walks down* from it: for each of four
    /// combinations, the age bracket down to 0, taking the first piece the
    /// art actually has. The four are (style, gender), (no style, gender),
    /// (style, no gender) and (no style, no gender), and the first two are
    /// skipped unless the gender coordinate applies at all. Nothing found
    /// is [`FIRST_UNIT_PIECE`].
    ///
    /// The gender coordinate is the `-FEMALE` art, and the `-PACKED` art
    /// is the **same slot**: `packed` takes it whatever the object number
    /// says, and a type that packs (`unit_flags2 & 4`) is refused it
    /// otherwise — which is why a fishing boat's `CHAR_UNPACK` is on one
    /// piece and its `CHAR_PACK` on the other.
    ///
    /// The existence test is [`Art::piece_lengths`], the install's own
    /// `<UNIT>` entries: the original asks `data_pieces[piece] != 0` after
    /// a `verify_load`, and a piece the graphics file names at all is one
    /// that loads.
    ///
    /// ~~SEAM: the merchant family's "over time" pieces~~ — built, item
    /// 3369: `TypeIndex` `0x3d`, `0x3e` and `0x190`, unpacked, reach
    /// `total_num_unit_pieces − 6 … − 1` by the nation's `build_continent`
    /// before any of this ([`stall_piece`]), the six `-KOREAN-`/
    /// `-NEUROPE-`/`-IROQUOIS-`/`-COLONIAL-`/`-EINDIAN-` entries the art
    /// loader matches by name. run490's two deployed merchants on 50689
    /// (`total − 5`, `docs/ANIM.md` §3.4) were the first sight of it;
    /// run995d's `1/51` on 15717 is the draw it parts.
    pub fn unit_gpiece(
        &self,
        who: Player,
        ty: usize,
        o: i16,
        guy_num: u8,
        packed: bool,
    ) -> Option<i32> {
        let t = self.tables.unit_types.get(ty)?.type_index;
        if t < 0x32 {
            return None;
        }
        let (mut style, bracket) = self.leader_art(who);
        // `:104`–`:140`: an **unpacked merchant** (`TypeIndex` 0x3d, 0x3e,
        // 0x190) is drawn by the nation's `BUILD_CONTINENT` — every figure
        // on one "over time" piece where [`stall_piece`] names one the art
        // has, and otherwise the walks below, with the unit style forced
        // to 1 for a build style of 5 (item 3369).
        if !packed && matches!(t, 0x3d | 0x3e | 0x190) {
            let build = self.leader_build_continent(who);
            if build == 5 {
                style = 1;
            }
            if let Some(p) = stall_piece(build, bracket)
                && self.roster.art.piece_lengths.contains_key(&p)
            {
                return Some(p);
            }
        }
        let base = t - 0x32 + FIRST_UNIT_PIECE + PIECES_PER_CREW * i32::from(guy_num);
        // `LAB_0090c2ff`: the gender bit is the object number's low bit,
        // and a type the packet exempts (`unit_flags2 & 4`) or an object
        // number of −1 never takes it. `packed` overrides all three.
        let gender = packed || (!self.tables.unit_types[ty].combat.packs && o >= 0 && o & 1 == 1);
        let walk = |style: i32, gender: bool| {
            (0..=bracket)
                .rev()
                .map(|age| {
                    base + PIECES_PER_AGE * age
                        + PIECES_PER_STYLE * style
                        + if gender { PIECES_PER_GENDER } else { 0 }
                })
                .find(|p| self.roster.art.piece_lengths.contains_key(p))
        };
        let found = gender
            .then(|| walk(style, true).or_else(|| walk(0, true)))
            .flatten()
            .or_else(|| walk(style, false))
            .or_else(|| walk(0, false));
        Some(found.unwrap_or(FIRST_UNIT_PIECE))
    }

    /// The piece a guy of `ty` owned by `who` plays.
    ///
    /// A gaia type's comes off `first_bird_piece`, a runtime pointer no
    /// file states, so it stays [`Art::pieces`]' — the start dump's own
    /// answer, keyed by the variant `(seed + o) % 3`. A player's unit is
    /// **derived** by [`Sim::unit_gpiece`] wherever the install's piece
    /// table was read, and only falls back to the dump's where it was not
    /// (a fixture with no install behind it). That is the difference
    /// between a unit the opening dump happened to hold and one trained
    /// mid-game: the table knows only the first.
    pub fn piece_of(
        &self,
        who: Player,
        ty: usize,
        o: i16,
        guy_num: u8,
        packed: bool,
    ) -> Option<i32> {
        if self.roster.art.gaia_types.contains(&ty) {
            let sub = (self.info_seed().wrapping_add(i32::from(o))).rem_euclid(3) as u8;
            // The dump's piece where it printed one, and otherwise the
            // gaia arm's own (item 4208): a built start has no dump, and a
            // figure with no piece keeps an idle variant its packet lacks
            // — every East Indies whale, whose one slot is `CHAR_DEFAULT`.
            return self
                .roster
                .art
                .pieces
                .get(&(who, ty, sub, guy_num))
                .copied()
                .or_else(|| self.gaia_piece(self.tables.unit_types.get(ty)?.type_index, o));
        }
        if !self.roster.art.piece_lengths.is_empty() {
            return self.unit_gpiece(who, ty, o, guy_num, packed);
        }
        self.roster
            .art
            .pieces
            .get(&(who, ty, (o & 1) as u8, guy_num))
            .copied()
    }

    /// `Unit::update_gpiece@005e2920` — every guy's piece recomputed from
    /// the unit's *current* state, which is what a pack or an unpack is
    /// for: `SpellType::cast_unpack` clears `unit_masks & 0x80000` and
    /// then calls this, and the `-PACKED` art is swapped for the plain
    /// piece (`docs/ORDERS.md` §6.9).
    ///
    /// The clock is not touched. `Guy::update_gpiece` writes `gpiece` and
    /// nothing else about the animation, so a guy mid-`CHAR_UNPACK` keeps
    /// its `cur_time` and its `end_time` — the length it was given when
    /// the animation was set — and the next `set_anim` picks up the new
    /// piece's lengths.
    ///
    /// **The track is the piece's, and it is re-read** (`Guy::update_gpiece
    /// @005d8530:52`–`:68`): a crew guy (`guy_num != 0`) takes the new
    /// piece's `track_dx/dy`, and a piece with none writes **zero** — the
    /// figure stands on its leader. So a crew figure whose packed piece
    /// tracked loses its [`Follow`] when the unpacked one does not, and
    /// gains one, seated on guy 0's point, the other way round; the
    /// caller's `set_new_location(…, 1)` then puts it on its offset. The
    /// coverage pair's Advanced Machine Gun `1/74` unpacks on 2893 and its
    /// second figure stands on guy 0's point on block 2894 (`docs/AI.md`
    /// §170). Until item 1608 the track was read once, by
    /// [`Sim::seat_guys`].
    pub fn update_gpiece(&mut self, u: usize) {
        let (who, o, ty) = {
            let unit = &self.units[u];
            (unit.owner, unit.index, unit.ty)
        };
        // `Guy::update_gpiece@005d8530`: for the three merchant ids
        // (`TypeData +4` exactly `0x3d`, `0x3e`, `400`) the piece is the
        // packed one while `unit_masks & 0x80000` **or** the current order
        // is a pack (`UnitData::is_packing`); for everything else, the bit
        // alone (item 3369).
        let packed = self.units[u].combat.packed || (self.is_merchant(u) && self.is_packing(u));
        let Some(ty) = ty else { return };
        let (at, facing) = (
            self.units[u].movement.body.pos,
            self.units[u].movement.facing,
        );
        let lead_speed = OwnSpeed::of(&self.units[u].movement.body);
        let len = self.units[u].guys.len();
        let walk = gpiece_walk(
            SQUAD_SIZE as i8,
            SQUAD_SIZE as i32,
            self.tables.unit_types[ty].combat.crew_size,
            i32::try_from(len).unwrap_or(i32::MAX),
        );
        for n in walk {
            let Some(n) = usize::try_from(n).ok().filter(|&n| n < len) else {
                continue;
            };
            let piece = self.piece_of(who, ty, o, n as u8, packed).unwrap_or(-1);
            self.units[u].guys[n].gpiece = piece;
            if n == 0 {
                continue;
            }
            let track = self.roster.art.tracks.get(&piece).copied();
            let guy = &mut self.units[u].guys[n];
            // `:66–68` write the track and no point: a figure that loses
            // its track stands where it stood ([`Guy::parked`], item 5193),
            // and one that gains a track starts its body from that point.
            let own = guy.parked.map_or((at, at), |p| (p.at, p.des));
            let own_facing = guy.own_angle.unwrap_or(facing);
            guy.follow = match (guy.follow, track) {
                (Some(f), Some(track)) => Some(Follow { track, ..f }),
                (None, Some(track)) => {
                    guy.parked = None;
                    guy.own_angle = None;
                    // SEAM: the body's two speeds (`+0x80`/`+0x84`) start
                    // at 0 here, where the original writes neither and the
                    // figure keeps its own (its own quarter, else guy 0's);
                    // not built (parked 5469a).
                    guy.own_speed = None;
                    Some(Follow {
                        body: crate::movement::Body::at(own.0),
                        des: own.1,
                        facing: own_facing,
                        des_angle: own_facing,
                        track,
                    })
                }
                (Some(f), None) => {
                    guy.parked = (f.body.pos != at || f.des != at).then_some(Parked {
                        at: f.body.pos,
                        des: f.des,
                    });
                    // Its own two speeds, kept ([`Guy::own_speed`]); a
                    // parked figure's even where they are guy 0's now, for
                    // its next step is not guy 0's (item 5488).
                    let own = OwnSpeed::of(&f.body);
                    guy.own_speed = (guy.parked.is_some() || own != lead_speed).then_some(own);
                    None
                }
                (None, None) => None,
            };
        }
    }

    /// **A gaia figure's piece** (item 4208), as
    /// `GraphicPieces::get_unit_gpiece@0090c030`'s gaia arm (`TypeIndex −
    /// 0x192 < 0xc`) hands it out: `first_bird_piece − 0x4b6 + 3·type + v`,
    /// `v` starting at `(seed + o) % 3` and walked down while
    /// `data_pieces[piece]` is null — [`Art::gaia_variants`]. `None` for a
    /// type that is not gaia's, or when the install was not read.
    pub fn gaia_piece(&self, type_index: i32, o: i16) -> Option<i32> {
        if !(0x192..0x19e).contains(&type_index) {
            return None;
        }
        let v = (self.info_seed().wrapping_add(i32::from(o))).rem_euclid(3) as u8;
        let shipped = *self.roster.art.gaia_variants.get(&(type_index, v))?;
        Some(FIRST_BIRD_PIECE + 3 * (type_index - 0x192) + i32::from(shipped))
    }

    /// The gaia variant of a unit — `(seed + o) % 3`, the index into the
    /// three `<UNIT name="X-TYPE<v>">` entries the install names for a
    /// gaia type and the `sub` [`Sim::piece_of`] keys by.
    pub(crate) fn gaia_variant(&self, u: usize) -> u8 {
        let o = self.units[u].index;
        (self.info_seed().wrapping_add(i32::from(o))).rem_euclid(3) as u8
    }

    /// **`GameInfo.seed`, the lobby's seed** — `(GameAccessConst::gamec->
    /// info).seed`, which `GraphicPieces::get_unit_gpiece@0090c030:37`
    /// adds to `o` for a gaia figure's variant and `Leader::diplomacy@
    /// 006bc950:188` reads for the war plan's span. It is not
    /// `world->seed` ([`Sim::game_seed`]), which this crate read for the
    /// variant until item 4347 and for the war plan until item 4387
    /// (`docs/LEADERS.md` §8.2): the two agree mod 3 on every lobby at seed 12345
    /// (12345 and 7236), and the 2017 sample's do not (340513920 and
    /// 48607), so its peacocks wore their neighbours' pieces and the
    /// wrong one's idle ran out on frame 98. A lobby that printed no
    /// `(int)seed` keeps the world seed, as before.
    pub fn info_seed(&self) -> i32 {
        self.ai.lobby.seed.unwrap_or(self.game_seed)
    }

    /// `end_time` for one guy's slot: the install's own table for a gaia
    /// type it describes, and the dump-derived `(gpiece, slot)` one for
    /// everybody else.
    ///
    /// The two are the same table read from two ends, and the install's
    /// is the complete one — which is the whole difference for a bird,
    /// whose piece no dump has ever named. Where the install describes a
    /// `(type, variant)`, a slot it omits is the packet's missing slot and
    /// gets [`MISSING`]; where it does not, an omission is only an
    /// unobserved length and gets [`UNKNOWN`].
    pub(crate) fn slot_length(&self, u: usize, gpiece: i32, anim: i8) -> Option<u32> {
        let ty = self.units[u].type_index;
        let cache = &self.roster.piece_cache;
        let synced = cache.is_synced(&self.roster.art);
        if !synced || cache.maybe_gaia(ty) {
            let v = self.gaia_variant(u);
            if self.roster.art.knows_gaia(ty, v) {
                return Some(
                    self.roster
                        .art
                        .gaia_lengths
                        .get(&(ty, v, anim))
                        .copied()
                        .unwrap_or(MISSING),
                );
            }
        }
        if synced {
            match cache.lookup(gpiece, anim) {
                crate::units::slots::PieceLookup::Hit(len) => {
                    return Some(len.unwrap_or(MISSING));
                }
                crate::units::slots::PieceLookup::NotInMap => {
                    return self.roster.art.length(gpiece, anim);
                }
                crate::units::slots::PieceLookup::Fallback => {}
            }
        }
        if let Some(slots) = self.roster.art.piece_lengths.get(&gpiece) {
            return Some(slots.get(&anim).copied().unwrap_or(MISSING));
        }
        self.roster.art.length(gpiece, anim)
    }

    /// Whether the guy's **packet** names this slot at all —
    /// `AnimationPacket::get_animobj(packet, slot) != NULL`, which is the
    /// test `set_anim` makes before falling a variant back to
    /// `CHAR_DEFAULT` (`:546`) and a walk back to `CHAR_WALK` (`:596`).
    ///
    /// It is not the same question as [`Sim::slot_length`]: a slot the
    /// packet lacks still gets a length, the three frames
    /// `AnimationPacket::get_game_frames` returns. Where neither the
    /// install nor a dump describes the piece the answer is the dump's —
    /// a length nothing has seen reads as a slot nothing has, which is
    /// what this crate did everywhere before the install was read.
    pub(crate) fn packet_has(&self, u: usize, gpiece: i32, anim: i8) -> bool {
        let ty = self.units[u].type_index;
        let cache = &self.roster.piece_cache;
        let synced = cache.is_synced(&self.roster.art);
        if !synced || cache.maybe_gaia(ty) {
            let v = self.gaia_variant(u);
            if self.roster.art.knows_gaia(ty, v) {
                return self.roster.art.gaia_lengths.contains_key(&(ty, v, anim));
            }
        }
        if synced {
            match cache.lookup(gpiece, anim) {
                crate::units::slots::PieceLookup::Hit(len) => return len.is_some(),
                crate::units::slots::PieceLookup::NotInMap => {
                    return self.roster.art.length(gpiece, anim).is_some();
                }
                crate::units::slots::PieceLookup::Fallback => {}
            }
        }
        match self.roster.art.piece_lengths.get(&gpiece) {
            Some(slots) => slots.contains_key(&anim),
            None => self.roster.art.length(gpiece, anim).is_some(),
        }
    }

    /// `Unit::init`'s guys: one [`Guy::fresh`] per member, each with
    /// `Guy::init_real`'s one draw (`% 100`, [`init_variant`]).
    ///
    /// The count is `crew_size + squad_size` (SQUAD_SIZE, §3.5):
    /// `Unit::init@00612100:471`-`508` grows the stack to that sum, fills
    /// every slot from a `Recycler<Guy>::pop`, then walks `0..len` giving
    /// each one `Guy::init_real`. `squad_size` is the literal 1 for every
    /// type, so the count is the `CREW_SIZE` column plus one: 1 for a
    /// Citizen, 3 for a Caravan, 4 for a Trebuchet.
    pub fn init_guys(&mut self, u: usize, ty: Option<usize>) {
        let unit = &self.units[u];
        let (who, o) = (unit.owner, unit.index);
        // `Unit::init` sets `unit_masks |= 0x80000` for a type that packs
        // at `:376` and only makes its guys at `:540`, so a boat born
        // packed asks for the `-PACKED` art on its very first frame.
        let packed = unit.combat.packed;
        let ty = ty.or(unit.ty);
        let count = ty.map_or(SQUAD_SIZE, |t| {
            usize::try_from(self.tables.unit_types[t].combat.crew_size + SQUAD_SIZE as i32)
                .unwrap_or(0)
        });
        let mut guys = Vec::with_capacity(count);
        // **A turret is born at its rest, not at zero** (item 4159's third
        // residue): `init_real` zeroes `+0x20..+0x3c` and then calls
        // `Guy::reset_pivots(this, 1)` (`005db6b0:148`), whose `param_1`
        // writes the rest into `turret_angles` as well as `des`. A wrapped
        // arc rests half a turn round: run1165's packet reads every Cruiser
        // and its Battleship at `[0, 0, 180°]` both ways before a shot.
        let rests = ty.map(|t| self.pivot_rests(t)).unwrap_or_default();
        for n in 0..count {
            let piece = ty
                .and_then(|t| self.piece_of(who, t, o, n as u8, packed))
                .unwrap_or(-1);
            let mut g = Guy::fresh(piece);
            for &(k, a) in &rests {
                g.turret.angles[k] = a;
                g.turret.des[k] = a;
            }
            self.mark(SITE_INIT_REAL);
            let p = self.rng.roll() % 100;
            g.anim = init_variant(p);
            // A variant the packet lacks falls back to the default: the
            // table stands in for the packet here.
            if g.anim != DEFAULT && piece >= 0 && !self.packet_has(u, piece, g.anim) {
                g.anim = DEFAULT;
            }
            guys.push(g);
        }
        // **Figure 0 keeps the dead occupant's aim and turret flags**
        // (twenty-fourth pass, group 16; A3 rows 16 and 17): `Unit::init:486`
        // starts popping at the old `guy_mark`, so `Guy::clear` — the only
        // reset of `+0x8e/+0x9f` and `+0x96/+0x98` — never runs on figure 0,
        // and `init_real` writes none of them. Dump-observable
        // (`GuyData::log_data`); nothing simulated reads them before the
        // newborn's own `set_attack` or `set_all_pivots`.
        if let Some(old) = self
            .units
            .iter()
            .enumerate()
            .rev()
            .find(|(i, old)| *i != u && old.owner == who && old.index == o && !old.alive())
            .and_then(|(_, old)| old.guys.first())
            && let Some(first) = guys.first_mut()
        {
            first.aim = old.aim;
            first.turret.node_flags = old.turret.node_flags;
            first.turret.des_flags = old.turret.des_flags;
            // `turret_inc` (`+0x40`) too: `init_real` zeroes `+0x20..+0x3c`
            // and stops short of it (item 4420). A dead missile's 90.0 is
            // what run882b's Strategic Bomber `1/50` carries on 6808.
            first.turret.inc = old.turret.inc;
        }
        // **And an aircraft's figure keeps the dead occupant's `z`** (item
        // 4428, `docs/CHECKSUM.md` §23.9). `Unit::init@00612100:549`'s
        // `set_new_location(x, y, 1, 1)` reaches `Guy::set_new_location
        // @005d86f0`, whose domain-2 arm (`:40`) writes `z` (`+0x14`) only
        // for a helicopter, and then as a climb from the `z` already there
        // (`:41`–`:54`); `init_real` zeroes `+0x20..+0x3c` and `:540`'s pops
        // never reach figure 0 of a reused number. So a fixed-wing plane or
        // a missile born inside its airport or silo holds the last `z` the
        // number's dead occupant wrote, and `param_3`'s copy (`:66`–`:69`)
        // puts it in `last_z` too. run1359's Biplane `1/36` (TI 287) reads
        // 637 on 5619, the ground under its dead Citizen predecessor's last
        // point. A helicopter's climb ([`Sim::add_unit`]) starts from it.
        // **It is the stored `z`, not the ground under it** (item 4730,
        // `docs/RECGAME.md` §13.3): a figure a terraform left standing at
        // the old height ([`Sim::guy_stored_z`]) hands that height on.
        // Row 93's Citizen `2/112` died holding 528 where the ground reads
        // 539, and its Fighter successor on 4235 reads 528 in run1799.
        let air = ty.is_some_and(|t| {
            self.tables.unit_types[t].combat.domain == crate::territory::attrition::Domain::Air
        });
        if air
            && let Some((i, _)) = self
                .units
                .iter()
                .enumerate()
                .rev()
                .find(|(i, old)| *i != u && old.owner == who && old.index == o && !old.alive())
        {
            let z = self.guy_stored_z(i, 0).0;
            let af = &mut self.units[u].airframe;
            af.z = z;
            af.last_z = z;
        }
        // A reused slot keeps its first figure. The new crew is appended
        // at the old length before init writes the final count (CHECKSUM
        // §23.10). The temporary length can grow the retained allocation.
        let dead = self
            .units
            .iter()
            .enumerate()
            .rev()
            .find(|(i, old)| *i != u && old.owner == who && old.index == o && !old.alive())
            .map(|(i, _)| i);
        let capacity = dead.map_or(0, |i| {
            let old = &self.units[i];
            let peak_len = old.guys.len() + count.saturating_sub(SQUAD_SIZE);
            old.guys_alloc.max(peak_len as i32)
        });
        self.units[u].guys_alloc = capacity.max(count as i32);
        // **And the trench's facing** (item 4907, `docs/CHECKSUM.md`
        // §23.16): `UnitData +0x5c` is zeroed by the constructor alone
        // (`UnitData::UnitData@00606670:41`) and written by
        // `check_idle@006032c0:42` and `cast_entrench@00672820:160`;
        // neither `Unit::init`, `Objects::init_unit` nor `Unit::set_type`
        // touches it, and breaking a trench leaves it. So a reused number
        // holds the last angle any occupant dug in at. run1325c's Transport
        // Galleon `1/48` (TI 321) reads `0x6f770000` on 5578, the angle the
        // Marines `1/48` (TI 119) held from 3178 on.
        if let Some(i) = dead {
            self.units[u].combat.trench_angle = self.units[i].combat.trench_angle;
        }
        self.units[u].guys = guys;
        // `Unit::init@00612100:548`-`549`, which follow the guy loop:
        // `update_gpiece`, then `set_new_location(x, y, 1, 1)`. The
        // `param_3 = 1` is what reaches `Guy::set_new_location(crew, des,
        // 1)` and puts a **tracked** crew figure straight onto its offset
        // instead of leaving it to walk there from the leader's own
        // point. This crate seated only the guys a dump handed it and the
        // ones a transport put ashore, so every unit it *trained* kept a
        // trackless crew — and a trackless crew is one `Guy::do_turn`
        // recurses into (§4.8), so East Indies' Merchant turned twice a
        // frame where the original turns once.
        self.seat_guys(u);
    }

    /// `Unit::set_type@00612fa0`'s guy loops (`6133ac`, `613441`) — the
    /// figures a **converted** unit keeps, and the draw each one pays.
    ///
    /// `set_type` does not rebuild the squad the way `Unit::init` does. It
    /// clamps `guy_mark` to the new type's `squad_size` — written 1 for
    /// every type (§3.5) — and then **kills every crew slot and pops a
    /// fresh one**: `6131bf`–`61325e` runs `Objects::kill_guy`,
    /// `Guy::clear` and the recycler from the *old* type's `+0x304` (the
    /// squad size) to `+0xe8`, the whole old crew, and `613306`–`61334a`
    /// pops and `Guy::clear`s every slot from the new type's `+0x304` to
    /// its `crew_size + squad_size`. Then it walks the stack giving each
    /// guy the new type and a fresh `Guy::init_real(guy, 1)`. So only the
    /// squad — guy 0 — is **kept**, holding its body and its place and
    /// losing only its clock; every crew figure is new; and every guy
    /// costs one [`SITE_INIT_REAL`] draw either way.
    ///
    /// That reset is what the frame after a conversion shows: `init_real`
    /// leaves `end_time` at zero, so the guy wraps on its very next
    /// `Unit::inc_time` and rolls again (§4.9). Run53's frame 6736 is
    /// three of each — three archer objects re-typed, three `init_real`
    /// and three extra `Guy::inc_time` rolls.
    ///
    /// **A kept guy also stands still.** Past the clock, `init_real`
    /// writes `+0x9d`/`+0x9e` as the short 1 — `stopped` 1 and the owed
    /// attack cleared — `+0xa0` (the queued attack) 0, and `+0x80`/`+0x84`
    /// (`last_speed`, `avg_speed`) 0, and `set_type`'s `SET_TYPE_NORMAL`
    /// tail (`Guy::set_new_location(guy, x, y, 1)`) writes only position
    /// and height after it. So a figure converted while it walks reads
    /// `stopped 1` and speed 0 for one block and walks on from the next,
    /// its average restarting from zero: Great Lakes' nine type-82 figures
    /// on block 11922, when who=1's barracks research lands (item 571,
    /// `docs/ANIM.md` §11). A fresh guy ([`Guy::fresh`]) already carries
    /// all of it; the kept arm did not.
    ///
    /// **A new crew figure takes the new piece's track, or none.**
    /// `init_real` zeroes `+0x54`/`+0x58` after its own `update_gpiece`,
    /// and `set_type`'s tail (`Unit::update_gpiece@005e2920`, squad and
    /// crew) writes them again from the new piece — zero where it names
    /// none. The crew is then seated by the tail's `Guy::set_new_location
    /// (guy 0, x, y, 1)` ([`Sim::unit_set_type`], [`Sim::seat_guys`]). A
    /// Catapult's crew walks on tracks (−120, 0) and (72, 216) and a
    /// Trebuchet's has none: Great Sahara at Toughest's `1/84` is upgraded
    /// on 9710 and stands trackless on run529's block 9759, where this
    /// crate kept the Catapult's two tracks and walked them (item 1338).
    ///
    /// **A kept guy forgets the in-danger mark.** `init_real:161` writes
    /// `guy_flags` (`+0x9a`) as 0 before it rebuilds the type's bits, so
    /// `0x20` — [`crate::Unit::guy_flag_0x20`], which collapses the idle
    /// roll to two variants — is gone the frame a figure is re-typed.
    /// Great Lakes (Iroquois)' `1/25`, Javelineers upgraded to Peltasts on
    /// 10852 mid-attack, reads `guy_flags` 48 → 16 on run943's block 10853
    /// and wraps into `IDLE2` there, where this crate kept the mark and
    /// played `IDLE1` (item 3287, `docs/AI.md` §260).
    ///
    /// `init_real`'s `+0x20..+0x3c` turret zeroing and its
    /// `reset_pivots(1)` are [`Sim::reinit_guy`]'s (item 4899).
    ///
    /// The first half of the re-init (the in-danger mark goes, the stack is cut
    /// to the new type's count); returns the count. `Unit::set_type`'s view
    /// calls it from its type swap, then [`Sim::reinit_guy`] a guy at a time
    /// (`unit_set_type_view`, `set_type_adapter`).
    pub(crate) fn reinit_guys_begin(&mut self, u: usize, ty: usize) -> usize {
        self.units[u].guy_flag_0x20 = false;
        // **And the push's turn goes with it** (item 5167, `docs/RECGAME.md`
        // §54): the same zero takes `guy_flags & 2`, and `init_real`
        // rebuilds `0x100`, `8`, `0x10`, `0x40` and `0x80`, never `2`.
        // `Unit::set_type@00612fa0` re-inits every figure (the squad from
        // 0, the crew from the type's `+0x304`), so a figure pushed in
        // `Objects::process_all` and re-typed by its leader's `gain_tech`
        // later in the frame ends it with the bit clear.
        //
        // The bit is two fields here, and both go: `Guy::move`'s gate also
        // reads the facing against [`crate::Movement::frame_facing`], so
        // with that one left the figure stood out its own turn on the next
        // frame (item 5725, `docs/RECGAME.md` §288: row 2079's `1/100`).
        let m = &mut self.units[u].movement;
        m.turned = false;
        m.frame_facing = m.facing;
        let count =
            usize::try_from(self.tables.unit_types[ty].combat.crew_size + SQUAD_SIZE as i32)
                .unwrap_or(0);
        self.units[u].guys.truncate(count);
        // `Unit::set_type@00612fa0:140`–`152` grows the allocation to the
        // new crew and never shrinks it ([`Unit::guys_alloc`]).
        let alloc = &mut self.units[u].guys_alloc;
        *alloc = (*alloc).max(count as i32);
        count
    }

    /// One figure of the re-init: `0 .. count`, in order.
    pub(crate) fn reinit_guy(&mut self, u: usize, ty: usize, n: usize) {
        let unit = &self.units[u];
        let (who, o) = (unit.owner, unit.index);
        let packed = unit.combat.packed;
        // **A kept figure's turret goes back to the new type's rest**
        // (item 4899, `docs/RECGAME.md` §7.1): `init_real(g, 1)` zeroes
        // `+0x20..+0x3c` (`005db6b0:140`–`147`) and `reset_pivots(this, 1)`
        // (`:148`) writes each restricted node's rest into both arrays, as
        // [`Sim::init_guys`] does for a newborn. The sample's person's unit
        // `3/131`, TypeIndex 190 → 216 on 20267, kept its old turret.
        let rests = self.pivot_rests(ty);
        {
            let piece = self.piece_of(who, ty, o, n as u8, packed).unwrap_or(-1);
            self.mark(SITE_INIT_REAL);
            let p = self.rng.roll() % 100;
            let mut anim = init_variant(p);
            if anim != DEFAULT && piece >= 0 && !self.packet_has(u, piece, anim) {
                anim = DEFAULT;
            }
            match self.units[u].guys.get_mut(n).filter(|_| n < SQUAD_SIZE) {
                Some(g) => {
                    // `init_real` opens with its own `update_gpiece`
                    // (`:33`), so the bit is the new piece's.
                    g.flag_piece = piece;
                    g.gpiece = piece;
                    g.anim = anim;
                    g.cur_time = 0;
                    g.end_time = 0;
                    g.last_time = -1;
                    g.stopped = true;
                    g.pending_attack = 0;
                    g.queued_attack = 0;
                    g.turret.angles = [0; 4];
                    g.turret.des = [0; 4];
                    for &(k, a) in &rests {
                        g.turret.angles[k] = a;
                        g.turret.des[k] = a;
                    }
                    if let Some(f) = g.follow.as_mut() {
                        f.body.last_speed = 0;
                        f.body.avg_speed = 0;
                    }
                    if n == 0 {
                        // Guy 0's body is the unit's own
                        // (`Movement::body`).
                        let body = &mut self.units[u].movement.body;
                        body.last_speed = 0;
                        body.avg_speed = 0;
                    }
                }
                None => {
                    let mut g = Guy::fresh(piece);
                    g.anim = anim;
                    match self.units[u].guys.get_mut(n) {
                        Some(slot) => *slot = g,
                        None => self.units[u].guys.push(g),
                    }
                }
            }
        }
    }

    /// `guy_flags & 8` — whether `Guy::do_turn` asks this guy for a turn
    /// animation at all.
    ///
    /// `Guy::init_real@005db6b0` has **two** writers of the bit and they
    /// are independent:
    ///
    /// - `:179`, the piece's own packet naming `CHAR_TURN_RIGHT` — slot
    ///   22, `action_ids[0x16]`, and only that one — with a file that
    ///   loads;
    /// - `:215`, the `else` of `(type+0x2b8 & 4) == 0`, which sets the bit
    ///   for **every type that packs** whatever its art says.
    ///
    /// So the bit does not mean "has a turn animation", and the second
    /// writer is what makes it visible in a game with no siege in it: a
    /// fishing boat packs, so it asks for a turn it cannot play and pays
    /// the idle roll instead (`docs/ANIM.md` §4.8). Run26's dump is the
    /// evidence for both halves — `FISHERMEN` and `MERCHANT`, which pack
    /// and name no turn, carry `guy_flags 8`; `PIKEMEN`, which names the
    /// turn and does not pack, carries `24`; `TRIREME`, neither, carries
    /// `0`.
    ///
    /// The type half is derived — a type does not change under a guy
    /// without `init_real` — and the packet half is read off
    /// [`Guy::flag_piece`], the piece `init_real` saw, because a piece
    /// **does** change under a guy without one: an age re-pieces every
    /// unit and leaves the flags (`docs/ANIM.md` §4.8).
    pub(crate) fn guy_turns(&self, u: usize, g: usize) -> bool {
        let unit = &self.units[u];
        if unit
            .ty
            .is_some_and(|t| self.tables.unit_types[t].combat.packs)
        {
            return true;
        }
        let Some(guy) = unit.guys.get(g).copied() else {
            return false;
        };
        self.packet_has(u, guy.flag_piece, TURN_RIGHT)
    }

    /// `Guy::do_turn@005d97a0`'s animation half — the override a caller
    /// asks for with a non-zero fifth argument.
    ///
    /// `to` is the angle the turn lands on this frame and `heading` the
    /// bearing it is turning towards; the guard is `to != angle`, read
    /// **before** the turn is applied, and the direction is the sign of
    /// `heading − angle` as an unsigned wrap: at or below half a turn it
    /// is `CHAR_TURN_RIGHT`, above it `CHAR_TURN_LEFT` (`005d97cd`–
    /// `005d97e5`).
    ///
    /// The set is guy 0 and the trackless crew — `do_turn` recurses into
    /// exactly the guys that share guy 0's body, the same set
    /// [`Sim::guys_follow_on`] walks.
    ///
    /// Guy 0's draw carries its caller's site; each crew figure's is
    /// [`SITE_TURN_CREW`], the recursion's own chain, and the caller's
    /// label is restored after it so nothing past the turn is relabelled.
    pub(crate) fn do_turn_anim(&mut self, u: usize, was: Angle, to: Angle, heading: Angle) {
        // `do_turn:31`–`37`: the trackless crew take `angle == des_angle`,
        // guy 0's, whatever they faced before (item 5201).
        self.units[u].movement.crew_des = None;
        for guy in self.units[u].guys.iter_mut().skip(SQUAD_SIZE) {
            if guy.follow.is_none() {
                guy.own_angle = None;
            }
        }
        for g in 0..self.units[u].guys.len() {
            if self.units[u].guys[g].follow.is_some() {
                continue;
            }
            if g == 0 {
                self.guy_do_turn_anim(u, g, was, to, heading);
                continue;
            }
            let outer = self
                .trace
                .phase_marks
                .last()
                .map(|(label, _)| label.clone());
            self.mark(SITE_TURN_CREW);
            self.guy_do_turn_anim(u, g, was, to, heading);
            if let Some(outer) = outer {
                self.mark(&outer);
            }
        }
    }

    /// The same override for **one** guy, which is what a tracked crew
    /// figure needs: `Guy::do_turn` recurses into the trackless crew only
    /// (`+0x304` upward), but every guy runs its own `Guy::process ->
    /// Guy::move`, and a tracked crew figure standing on its offset with
    /// `des_angle != angle` reaches `Guy::move:109`'s own `turn_towards ->
    /// do_turn(..., 1)` exactly as guy 0 does ([`Sim::process_follower`]).
    /// Its `guy_flags & 8` is the type's, so a merchant's driver asks for a
    /// turn animation the art has not got and pays the idle roll for it.
    pub(crate) fn guy_do_turn_anim(
        &mut self,
        u: usize,
        g: usize,
        was: Angle,
        to: Angle,
        heading: Angle,
    ) {
        if to == was || !self.guy_turns(u, g) {
            return;
        }
        let anim = if heading.0.wrapping_sub(was.0) as u32 <= 0x8000_0000 {
            TURN_RIGHT
        } else {
            TURN_LEFT
        };
        self.guy_set_anim(u, g, anim, false, true);
    }

    /// `Unit::set_anim(anim, force, p3)`: every guy's `Guy::set_anim`.
    /// `force` is the original's second argument (a non-zero one skips the
    /// "already playing" early returns), `p3` the third (an idle request
    /// with it set re-rolls the variant).
    pub(crate) fn set_anim(&mut self, u: usize, anim: i8, force: bool, p3: bool) {
        // **`Unit::set_anim@00616f40` clears the pending attack first**, and
        // it reads **guy 0's** current slot to decide — once per guy, but
        // always the same test: `UnitAnimCat[guys[0]->cur_anim] !=
        // CHAR_ATTACK2` drops every guy's `+0x9e`. So any unit-level
        // request made while the unit is not already swinging cancels an
        // attack it owed, whatever the request is for (§6.2).
        // The port's figures are the squad (`guy_mark`, which is
        // `SQUAD_SIZE`) and then the crew from `squad_size` up, so the
        // original's two loops are `0 .. len` here.
        let len = self.units[u].guys.len();
        for g in set_anim_walk(SQUAD_SIZE.min(len) as i32, SQUAD_SIZE as i32, len as i32) {
            // **Guy 0's slot is re-read on every pass**, not once before
            // the loop: the original's test is inside the body, so a call
            // that puts guy 0 on an attack spares the guys after it.
            let lead = self.units[u].guys.first().map_or(DEFAULT, |g| g.anim);
            if set_anim_clears(lead) {
                self.units[u].guys[g].pending_attack = 0;
            }
            // The roll this pass may take is named by the loop it is in:
            // `0 .. guy_mark` and then the crew ([`SITE_ATTACK_FIGHT`]).
            // Only an attack asked with `p3` rolls, and the one caller
            // that asks for one is `Unit::fight`'s swing.
            if category(anim) == 12 && p3 {
                self.mark(if g < SQUAD_SIZE {
                    SITE_ATTACK_FIGHT
                } else {
                    SITE_ATTACK_FIGHT_CREW
                });
            }
            self.guy_set_anim(u, g, anim, force, p3);
        }
    }

    /// `set_anim(CHAR_DEFAULT, 0, 1)` — the call `do_idle`, the gather
    /// stands and the arrival make.
    pub(crate) fn set_default_anim(&mut self, u: usize) {
        self.set_anim(u, DEFAULT, false, true);
    }

    /// Whether **this guy's** body stands on its destination —
    /// `Guy::set_anim@005da300:111` and `:163`, which is what turns an idle
    /// request on a walking guy into the arrival draw.
    ///
    /// The test the original writes is `des_x != x - off_x || des_y != y -
    /// off_y`, and `GuyData::off_x / off_y` (`+0x92` / `+0x94`) are
    /// **always zero**: `Guy::clear@005db590:49` writes the pair once at
    /// construction and nothing in the executable writes them again — the
    /// only other mentions are the two readers, here and in `Guy::move`.
    /// So it is `des == pos`, and the subtraction is dropped.
    ///
    /// Guy 0's destination is the unit's own position; a crew guy with a
    /// track offset has its own ([`Follow::des`]).
    ///
    /// **A trackless crew guy's destination is guy 0's position, not guy
    /// 0's destination** (`docs/MOVEMENT.md`, "And the crew that has no
    /// track"; `docs/COLLISION.md` §16). The crew loop writes it from
    /// the leader's point, and the guy shares that point, so it stands on
    /// its destination whenever it is asked. The two answers part only
    /// between a push and the pushed unit's next `Guy::process`:
    /// `Unit::set_new_location` has rewritten guy 0's `des_x/des_y` and
    /// nothing has rewritten the crew's. Golden chapter eleven's chariot,
    /// pushed by its wagon on tick 733 and blocked on tick 734, rolls its
    /// crew's idle there and not its guy 0's: one `move_step+0x823` draw
    /// where two would be the unit's arrival test for both.
    fn body_at_des(&self, u: usize, g: usize) -> bool {
        let unit = &self.units[u];
        match unit.guys.get(g).and_then(|g| g.follow) {
            Some(f) => f.body.pos == f.des,
            None if g >= SQUAD_SIZE => true,
            None => unit.movement.body.pos == unit.pos,
        }
    }

    /// Whether **this guy's** angle has reached the one it was told —
    /// `des_angle == angle` (`+0x64` against `+0x18`), the third disjunct
    /// of `set_anim`'s attack deferral and the same pair `Guy::move:55`
    /// splits on.
    ///
    /// Guy 0's is the unit's heading against its facing. A guy past the
    /// squad's size that is **not** tracked is never owed a turn —
    /// `Guy::do_turn` recurses into it with guy 0's new angle as both
    /// members of the pair ([`Sim::guys_follow_on`]) — and a tracked crew
    /// figure keeps its own.
    /// **A trackless crew figure an order has just turned** (item 3762,
    /// `docs/GOLDEN.md` §149.3): `Unit::set_angle` with the snap flag clear
    /// writes every crew figure's `des_angle` and leaves its `angle`, so
    /// until guy 0's next `Guy::do_turn` the figure's own pair reads apart
    /// whenever the heading is not the facing ([`crate::Movement::crew_des`]).
    /// run1413's Bombard `2/23` on 759: `do_attack_ground` turns it and
    /// asks for the swing, and its two trackless crew defer it to
    /// `Guy::move+0x166`.
    pub(crate) fn crew_unturned(&self, u: usize, g: usize) -> bool {
        let m = self.units[u].movement;
        g >= SQUAD_SIZE
            && self.units[u]
                .guys
                .get(g)
                .is_some_and(|x| x.follow.is_none())
            && m.crew_des == Some(self.frame)
            && m.facing != m.heading
    }

    /// **A trackless crew figure is settled unless an order has just turned
    /// it** ([`Sim::crew_unturned`]; item 5206). `Guy::set_anim@005da300`'s
    /// turn arm (`:184`) reads the figure's own `+0x64` against `+0x18`, and
    /// a non-snap `Unit::set_angle` writes the crew's `des_angle` and leaves
    /// its `angle`. run2370's who 7 `o 315` (TI 123) on tick 9440: its guard
    /// turns it back to its post and asks the stand's idle while the crew
    /// figure still plays its turn, and the original rolls nothing for it.
    fn guy_settled(&self, u: usize, g: usize) -> bool {
        match self.units[u].guys.get(g).and_then(|x| x.follow) {
            Some(f) => f.facing == f.des_angle,
            None if g >= SQUAD_SIZE => !self.crew_unturned(u, g),
            None => {
                let m = self.units[u].movement;
                m.facing == m.heading
            }
        }
    }

    /// `Guy::set_anim@005da300`, the paths a unit on open ground reaches
    /// (`docs/ANIM.md` §4). Returns whether the stream was drawn from.
    pub(crate) fn guy_set_anim(&mut self, u: usize, g: usize, anim: i8, force: bool, p3: bool) {
        let frame = self.frame;
        let guy = self.units[u].guys[g];
        // **`Guy::set_anim@005da300`'s head** (`docs/GOLDEN.md` §65): a
        // request for `CHAR_ATTACKWALK` from any other animation asks the
        // unit's reload (`UnitData +0xae`) first — under six frames it is
        // **cleared** and the walk-and-shoot starts; six and over turns the
        // request into `CHAR_WALK`.
        let anim = if anim == ATTACKWALK && guy.anim != ATTACKWALK {
            if self.units[u].combat.recharging < 6 {
                self.units[u].combat.recharging = 0;
                anim
            } else {
                WALK
            }
        } else {
            anim
        };
        let cur_cat = category(guy.anim);
        let end_at_entry = guy.end_time;
        let who = self.units[u].owner;
        let at_des = self.body_at_des(u, g);

        // The early returns (`set_anim:155–224`).
        if anim == DEFAULT && !force {
            if cur_cat == 0 {
                if guy.cur_time < guy.end_time {
                    return;
                }
            } else if cur_cat == 8 && !at_des {
                // A walking guy asked to idle before its body has arrived:
                // nothing, or a rewind once the walk cycle has run out.
                if guy.cur_time >= guy.end_time {
                    self.units[u].guys[g].cur_time = 0;
                }
                return;
            } else if (guy.anim == TURN_LEFT || guy.anim == TURN_RIGHT) && !self.guy_settled(u, g) {
                // **A turn still turning is not idled** — the same
                // nothing-or-rewind, on the *slot* `0x15`/`0x16` rather
                // than a category, while `des_angle != angle` (`+0x64`
                // against `+0x18`). A packing type's guy 0 plays its turn
                // until it faces its heading and rolls no idle on the
                // way; its trackless crew, whose pair `Guy::do_turn`
                // writes equal, is not spared (item 1338) — unless a
                // non-snap `set_angle` has just written it apart (item
                // 5206, [`Sim::guy_settled`]).
                if guy.cur_time >= guy.end_time {
                    self.units[u].guys[g].cur_time = 0;
                }
                return;
            }
        } else if who >= 8 && anim == WALK && cur_cat == 8 && guy.cur_time < guy.end_time {
            // Gaia's walkers: a walk already playing is left alone.
            return;
        }
        // **`set_anim:005da38a`-`005da3ba` — an attack is deferred, not
        // played, while the body is still moving or still turning** (§6.2).
        // The test is the guy's own `des != pos || des_angle != angle`, and
        // `Unit::fight` writes every guy's `des_angle` to the attack angle
        // two statements before it asks, so the swing frame itself always
        // defers. The stored byte is `1` when the request carried `param_3`
        // and the slot otherwise, which is what tells the consumption
        // whether to roll. `guy_flags & 0x40` — a **plane**
        // (`UnitData::is_plane`, `domain == 2 && !(unit_flags & 0x20)`) —
        // is the one exemption, and it plays its attack where it is asked.
        if category(anim) == 12 && !self.is_plane(u) {
            let v = if p3 { 1 } else { anim };
            if !self.body_at_des(u, g) || !self.guy_settled(u, g) {
                self.units[u].guys[g].pending_attack = v;
                return;
            }
            // And an attack asked for while an attack is **already
            // playing** is queued instead (`+0xa0`), for `Guy::inc_time`
            // to pay when the animation running now runs out.
            if category(self.units[u].guys[g].anim) == 12 {
                self.units[u].guys[g].queued_attack = v;
                return;
            }
        }
        // `set_anim:225–252` — **a turn the packet cannot play becomes the
        // idle.** `Guy::do_turn` asks for `CHAR_TURN_LEFT`/`CHAR_TURN_RIGHT`
        // on the strength of `guy_flags & 8` alone, and that bit is set for
        // a type that *packs* as well as for a piece that names the turn
        // ([`Sim::guy_turns`]), so a fishing boat asks for an animation it
        // does not have. The request is rewritten to `CHAR_DEFAULT` here —
        // past the `param_1 == CHAR_DEFAULT` early returns above, which is
        // why a boat on the walk category then rolls (`docs/ANIM.md` §4.8).
        let anim =
            if (anim == TURN_LEFT || anim == TURN_RIGHT) && !self.packet_has(u, guy.gpiece, anim) {
                DEFAULT
            } else {
                anim
            };
        // From `0x5da5ef` on, a scholar's categories are the remapped
        // ones ([`Sim::scholar_cat`]) — the current slot's always, the
        // request's on an unforced call. The early returns above are
        // `0x5da36f..0x5da5ef`, which read `UnitAnimCat` raw.
        let cur_cat = self.scholar_cat(u, guy.anim);
        let target_cat = if force {
            category(anim)
        } else {
            self.scholar_cat(u, anim)
        };
        // `set_anim:219` — the same category, already inside its length,
        // is left alone. The walk category is the exception, because a
        // walk re-resolves its slot from the body's speed every time it is
        // asked — **unless the type is `BIRD`**, whose slot is a coin and
        // is not re-thrown while the wing beat is still running.
        if !force
            && cur_cat == target_cat
            && (cur_cat != 8 || self.units[u].type_index == BIRD_TYPE)
            && guy.cur_time < guy.end_time
        {
            return;
        }

        let target: i8 = if target_cat == 0 {
            // The idle roll. A captain whose piece has a group idle skips it
            // one frame in sixteen, phased by `o` (§4.2).
            let unit = &self.units[u];
            let gate = (frame + 0x2e + i64::from(unit.index)) & 15 == 0
                && unit.captain
                && !(GROUP_IDLE1..=GROUP_IDLE3).contains(&guy.anim)
                && g == 0
                && self.packet_has(u, guy.gpiece, GROUP_IDLE2);
            let mut v = DEFAULT;
            if !gate {
                // `openlist == 0` (`UnitData +0x104`, `5dac5f`): a unit
                // holding a suspended search takes `CHAR_DEFAULT` for its
                // roll and spends no draw — `p` reads as 0 through the
                // variant ladder below, the scholar's offset included. The
                // suspend is [`Sim::units`]' `search` (`path.rs`); this
                // arm read it as always empty until item 837, the stash
                // having been wired after it was written (`docs/ANIM.md`
                // §14).
                let p = if self.units[u].search.is_some() {
                    0
                } else {
                    self.rng.roll() % 100
                };
                if cur_cat == 0 && p3 {
                    let peasant_on_masked = self.is_peasant(u) && self.on_masked_tile(u);
                    // `guy_flags & 0x20` is **the guy's**, and only
                    // `Unit::set_in_danger@005fcfb0` sets it, on figures
                    // `0 .. guy_mark` (`5fd01e`, the image's one writer).
                    // A crew figure past the squad never carries it, so
                    // it keeps all four variants (`docs/ANIM.md` §13).
                    let two = self.units[u].guy_flag_0x20 && g < SQUAD_SIZE;
                    v = idle_variant(p, two, peasant_on_masked);
                }
                // `5da7a2` — and it sits **outside** the variant
                // selection's `(cur_cat == 0) && p3` gate, so a scholar
                // asked to idle from any other category takes slot 0x19
                // rather than 0. [`Sim::scholar_slot`].
                v = self.scholar_slot(u, v);
            }
            // `005daba0`: a slot the packet does not name, **or a unit in a
            // trench** (`unit_masks & 0x2000000`, the raw bit), plays
            // `CHAR_DEFAULT` — the roll spent and its variant dropped
            // (item 3661, `docs/AI.md` §341).
            if v != DEFAULT
                && (self.units[u].combat.entrenched
                    || (guy.gpiece >= 0 && !self.packet_has(u, guy.gpiece, v)))
            {
                v = DEFAULT;
            }
            v
        } else if target_cat == 12 {
            // An attack: `ATTACK1` / `ATTACK2` / `ATTACK3` by one draw when
            // asked with `p3` (30 / 40 / 30 percent); §6.
            let v = if p3 {
                let p = self.rng.roll() % 100;
                if p < 30 {
                    ATTACK1
                } else if p > 70 {
                    ATTACK3
                } else {
                    ATTACK2
                }
            } else {
                anim
            };
            // `0x5db25f`–`0x5db279`: whatever the roll gave, a slot the
            // packet does not name becomes `CHAR_ATTACK2` (`cmove` of
            // `0xc` on `get_animobj` returning null). A Trireme names
            // `ATTACK1` and `ATTACK2` only, so its `ATTACK3` roll plays
            // the forty-frame swing rather than the three a missing slot
            // would get (`docs/ANIM.md` §4.13).
            if guy.gpiece >= 0 && !self.packet_has(u, guy.gpiece, v) {
                ATTACK2
            } else {
                v
            }
        } else if target_cat == 8 {
            self.walk_variant(u, g)
        } else {
            anim
        };

        // The apply (`set_anim:559–573`, `707–717`): a new animation starts
        // at 0; the same one keeps what ran past its end.
        let guy = &mut self.units[u].guys[g];
        if target_cat == 8 && cur_cat == 8 && guy.anim != target {
            // A walk-to-walk slot change keeps `cur_time` as it is: the
            // original's rescale (`set_anim:691`, `cur_time · len_new /
            // len_old`) passes the *old* slot to both `get_anim_time` calls
            // — the listing at `0x5db43c`/`0x5db450`, the second reading's
            // finding (`docs/audit/2026-08-24-anim.md`) — so it is
            // `cur_time · t / t`, and the time may stand past the new
            // slot's end until the next step wraps it.
            guy.anim = target;
        } else if guy.anim != target {
            guy.anim = target;
            guy.cur_time = 0;
        } else if target_cat == 8 {
            // **The walk category's same-slot arm is not the others'.**
            // `set_anim:667` is `if (cur_time < len) goto <past the
            // write>` — a walk still inside its animation keeps the clock
            // it has, and only one that has run past takes the length off.
            // Everything else takes `cur − min(cur, len)`, which is the
            // same thing for an overrun and **zero** for a clock still
            // running; applying that to a walk froze every walking guy at
            // `cur_time == 1`, because `Guy::move` asks for the walk again
            // on every frame and `Guy::inc_time` stepped it straight back.
            // No guy walking for longer than its cycle could then wrap,
            // and a wrap is a draw: run54's frame 6169 is two of them,
            // the caravan's crew figures (`docs/CARAVAN.md` §4.1).
            if guy.cur_time >= end_at_entry {
                guy.cur_time -= end_at_entry;
            }
        } else {
            guy.cur_time -= guy.cur_time.min(end_at_entry);
        }
        guy.last_time = -1;
        let (piece, slot) = (guy.gpiece, guy.anim);
        self.units[u].guys[g].end_time = self.slot_length(u, piece, slot).unwrap_or(UNKNOWN);
    }

    /// The walk slot for a walk-category request (`set_anim:613–657`).
    ///
    /// **The slot asked for does not enter it.** `set_anim` dispatches on
    /// `UnitAnimCat[anim]`, and the walk arm opens with that category —
    /// `CHAR_WALK` — as the answer, so every walk request is re-resolved
    /// from scratch: gaia's bird by a coin, everyone else by the body's
    /// average speed against the type's base (below six tenths slogs,
    /// above eleven tenths jogs, §4.3), and then the carrying walks by the
    /// **gather mask** rather than by what the caller named. A wrap's
    /// `set_anim(CHAR_JOG)` therefore re-throws the bird's coin and can
    /// hand it back `CHAR_WALK`, which is what makes run14's bird alternate
    /// its two wing beats (`docs/SYNC.md` §3.9).
    fn walk_variant(&mut self, u: usize, g: usize) -> i8 {
        let unit = &self.units[u];
        let mut v = WALK;
        if unit.owner == 9 {
            if (BIRD_TYPE..=0x194).contains(&unit.type_index) {
                self.mark(SITE_BIRD_COIN);
                if self.rng.roll() % 100 > 0x31 {
                    v = JOG;
                }
            }
        } else {
            let base = unit.ty.map_or(0, |t| self.tables.unit_types[t].moves);
            // **The asked guy's own average**, `this->field_0x84` at
            // `005db438` — not guy 0's. A tracked crew figure keeps its
            // own `avg_speed`, and `Guy::move`'s tracked branch pays it
            // `(get_speed · 11) / 8`, so a figure that keeps station
            // behind a leader travelling at its base speed averages
            // eleven eighths of it and **jogs where its leader walks**.
            // run67's merchant crew is `cur_anim 9` on every frame of the
            // window against its driver's 8, and the slot is what
            // `Guy::move`'s arrival arm tests for (`== CHAR_WALK`, the
            // slot and not the category), so reading guy 0's cost a draw
            // on every arrival a crew figure made.
            //
            // A figure with no track reads its own too, while it is not
            // guy 0's ([`Guy::own_speed`], item 5488).
            let guy = &unit.guys[g];
            let avg = match (guy.follow, guy.own_speed) {
                (Some(f), _) => f.body.avg_speed,
                (None, Some(own)) => own.avg,
                (None, None) => unit.movement.body.avg_speed,
            };
            if base > 0 {
                if avg * 10 < base * 6 {
                    v = SLOG;
                } else if avg * 10 > base * 11 {
                    v = JOG;
                }
            }
        }
        // The gather mask's override — `unit_masks & 0x78000000`, the same
        // read `Guy::move` makes, and it wins over the speed.
        if let Some(w) = self.gather_walk(u) {
            v = w;
        }
        // `set_anim:596` — a slot the packet lacks falls back to
        // `CHAR_WALK`, the category's own. **It is the asked guy's own
        // packet**, not guy 0's: a crew figure whose `<UNIT>` entry names
        // no animation at all has neither `CHAR_SLOG` nor `CHAR_JOG`, so a
        // caravan whose driver slogs has two crew figures walking beside
        // it (run64's frames 6168 and 6170, `docs/ANIM.md` §3.6). Reading
        // guy 0's was invisible while every crew figure shared its piece.
        let guy = self.units[u].guys.get(g).copied();
        if let Some(guy) = guy
            && guy.gpiece >= 0
            && v != WALK
            && !self.packet_has(u, guy.gpiece, v)
        {
            v = WALK;
        }
        v
    }

    /// `ObjectData::is_peasant@0046d310`: `UnitTypeData +0x4` is `0x32`
    /// or `0x33` and nothing else — the two **Citizen** types, which is
    /// this crate's [`Worker::Citizen`](crate::orders::Worker::Citizen)
    /// exactly (`rondata::load` assigns the enum by the same two ids).
    ///
    /// It is **not** "a worker type": a Scholar is `0x34`/`0x35` and
    /// answers this `0`, and reading it as any worker put the seated
    /// scholar's idle roll on `IDLE1` where the original takes `IDLE2`
    /// — Great Lakes 8374 (`docs/ANIM.md` §4.1).
    pub(crate) fn is_peasant(&self, u: usize) -> bool {
        self.worker_of(u) == crate::orders::Worker::Citizen
    }

    /// **A scholar inside its host plays a teach slot, not an idle**
    /// (`Guy::set_anim@005da300:5da7a2`-`5da7e0`, `docs/ANIM.md` §4.11).
    ///
    /// `Guy::init_real@005db6b0`'s last statement sets `guy_flags & 0x80`
    /// when and only when `UnitTypeData +0x4` is `0x34` or `0x35` — the
    /// Scholar, the same test `ObjectData::is_scholar@0046d330` makes — so
    /// the arm is scholar-only by construction. Gated on that bit together
    /// with `UnitData::inside_up != -1`, it treats the variant the idle
    /// roll just chose as an **offset** rather than as a slot:
    ///
    /// ```text
    /// host = get_inside(unit)            # walks inside_up to the container
    /// host->inside_down == unit->o       # the head of the host's chain
    ///     → slot = variant + 0x19        # 25..28, the four Scholar Teach files
    /// else
    ///     → slot = variant + 0x1d        # 29..32
    ///       and when that is 0x20, a scholar already on 0x20 in the
    ///       chain takes it back to 0x1d
    /// ```
    ///
    /// The chain is appended at the bottom (`Object::insert_inside@
    /// 00647e90` writes the new object into `inside_bottom`'s
    /// `inside_down`), so the head is the **first** unit to have entered:
    /// the teacher, and everyone after it a student. On Great Lakes that
    /// is `1/44`, the game's first scholar, seated on 8272 — and
    /// `SCHOLAR-DEFAULT-AGE0`'s slot 27 is 103 frames, which is why the
    /// word stood at 8374 (`docs/CITIES.md` §6.5.2).
    fn scholar_slot(&self, u: usize, variant: i8) -> i8 {
        if self.worker_of(u) != crate::orders::Worker::Scholar {
            return variant;
        }
        let unit = &self.units[u];
        // `inside_up != -1` is one field, and it points at a boat as
        // readily as at a building (`docs/TRANSPORT.md` §6).
        let Some(b) = unit.inside else {
            // Inside a *unit* — the chain is that unit's passengers, which
            // this crate keeps as a filter rather than in entry order, so
            // the head cannot be told. No capture has a scholar aboard
            // anything.
            return if unit.inside_unit.is_some() {
                self.scholar_student_slot(u, variant)
            } else {
                variant
            };
        };
        if self.buildings[b].garrison.first() == Some(&self.captain_of(u)) {
            return variant + 0x19;
        }
        self.scholar_student_slot(u, variant)
    }

    /// The not-the-head arm: `variant + 0x1d`, and the one tie-break the
    /// listing carries — a slot 0x20 that a scholar in the same chain is
    /// already playing falls back to 0x1d. **The requester counts.**
    ///
    /// `set_anim:332`'s walk starts at the host's own `inside_down` and
    /// steps down `inside_down` to the tail, so the objects it examines
    /// are every member of the chain — and the guy asking is one of them,
    /// because the arm is only reached when it is *not* the head. Its
    /// `guys[0].cur_anim` is still the slot it is leaving when the walk
    /// reads it, `set_anim` writing the new one a hundred lines later, so
    /// **a student re-rolling variant 3 while already on `0x20` always
    /// bounces to `0x1d`** and the fourth student slot can only ever be
    /// entered from one of the other three. This crate read the walk as
    /// "some *other* scholar", which is the one reading under which the
    /// tie-break never fires on a chain with a single student
    /// (`docs/ANIM.md` §4.12).
    fn scholar_student_slot(&self, u: usize, variant: i8) -> i8 {
        let slot = variant + 0x1d;
        if slot != 0x20 {
            return slot;
        }
        let taken = self.units[u].inside.is_some_and(|b| {
            self.buildings[b].garrison.iter().any(|&c| {
                self.worker_of(c) == crate::orders::Worker::Scholar
                    && self.units[c].guys.first().is_some_and(|g| g.anim == 0x20)
            })
        });
        if taken { 0x1d } else { slot }
    }

    /// The tile under the unit has `mask & 3` — the two low mask bits.
    fn on_masked_tile(&self, u: usize) -> bool {
        let t = self.units[u].pos.tile();
        self.world.tile_mask(t) & 3 != 0
    }

    /// The tail of `Objects::inc_time@0065db70` that steps the guys: every
    /// leader 0–9 in order, no rotation, each of its live units in object
    /// order — `Unit::inc_time@00610b40` → `Guy::inc_time@005d9e10` for
    /// every guy, then the buildings (no clock here). A garrisoned unit's
    /// clock stops (`inside_up ≥ 0`) unless it is a scholar (`TypeIndex`
    /// 52/53 — a scholar inside a university plays its teach/student
    /// slots).
    ///
    /// **A unit created this frame is *not* skipped**, whoever owns it. A
    /// bird is created on open ground in the middle of
    /// `Objects::process_all`, so the same frame's `inc_time` reaches it,
    /// and with `end_time` still `Guy::init_real`'s zero it wraps at once
    /// — run14's frame 96, the sampling frame, carries that wrap
    /// (`docs/SYNC.md` §3.9). So is a **trained** unit, for the same
    /// reason and by the same clock: `Build::do_queue` runs in
    /// `Objects::process_all`'s *second* loop, after every unit and before
    /// `Objects::inc_time`. Run33's frame 99 is the record — the citizen's
    /// two draws are `Guy::init_real+0x52` and
    /// `Guy::set_anim+0x97a < Guy::inc_time+0x271`, not the
    /// `Unit::do_idle+0x7d` this crate rolled until 2026-08-30 — and
    /// run13's `1/6` ends that frame at `0/232, last −1`, which is the
    /// state the wrap's `set_anim` leaves and not the state
    /// `Guy::init_real` does (`docs/SYNC.md` §3.16).
    pub(crate) fn guys_inc_time(&mut self) {
        // `Objects::inc_time@0065db70` walks the leaders in order, and each
        // leader's units and then **its buildings** (`Wall::inc_time`,
        // vslot `+0xa0` of a `Build`) before the next leader's: an
        // anti-air building's round lands between its owner's units and
        // the next player's (`crate::air`'s `walls_inc_time`,
        // `docs/COMBAT.md` §84).
        let trace_phases = self.trace.trace_phases;
        let mut mine: Vec<usize> = Vec::new();
        // Each leader's units, in the vector's order, sorted out in one
        // pass where each leader's turn walked every unit ever born (ten
        // walks a frame, 2.8 % of a held-out walk). A unit's owner never
        // changes, and one born while the phase runs is filed before the
        // next leader's turn (`filed`), so a turn reads the units it read
        // before: its own, as they stand when it begins.
        let mut of: [Vec<usize>; 10] = Default::default();
        let mut filed = 0;
        for who in 0..10u8 {
            for (i, u) in self.units.iter().enumerate().skip(filed) {
                if let Some(mine) = of.get_mut(u.owner as usize) {
                    mine.push(i);
                }
            }
            filed = self.units.len();
            mine.clear();
            let mut prev_idx = i16::MIN;
            let mut sorted = true;
            for &i in &of[who as usize] {
                let u = &self.units[i];
                if trace_phases || (u.open() && !u.guys.is_empty()) {
                    if u.index < prev_idx {
                        sorted = false;
                    }
                    prev_idx = u.index;
                    mine.push(i);
                }
            }
            #[cfg(test)]
            assert_eq!(
                mine,
                self.units
                    .iter()
                    .enumerate()
                    .filter(|(_, u)| u.owner == who
                        && (trace_phases || (u.open() && !u.guys.is_empty())))
                    .map(|(i, _)| i)
                    .collect::<Vec<_>>(),
                "guys_inc_time: leader {who}'s units against the walk over every unit"
            );
            if !mine.is_empty() {
                // Stable, as the walk was before the filter (the pass of
                // 2026-12-15): two open units of one leader can hold one
                // number (a copy born dead is open and not `alive()`, and
                // `find_free` hands its number on), and their draws keep
                // the vector's order.
                if !sorted {
                    mine.sort_by_key(|&i| self.units[i].index);
                }
                self.units_inc_time(&mine);
            }
            self.walls_inc_time(who);
        }
    }

    /// One leader's share of [`Sim::guys_inc_time`]: its units, in index
    /// order.
    fn units_inc_time(&mut self, visit: &[usize]) {
        for &u in visit {
            // The site fold's unit attribution (`rondata::diff`'s
            // `attributed_sites`) is the unit loop's mark, and this phase
            // runs past it — so a wrap's draw was nobody's until the mark
            // was made here too. It costs nothing: the mark is taken
            // before any draw of this unit's, so the label carries zero
            // draws of its own.
            if self.trace.trace_phases {
                self.mark_unit(self.units[u].owner, self.units[u].index);
            }
            let unit = &self.units[u];
            // `inside_up >= 0` is one field, and it points at a boat as
            // readily as at a building (`docs/TRANSPORT.md` §6): a
            // passenger's clock stops the same way a garrison's does.
            let inside_and_not_scholar = (unit.inside.is_some() || unit.inside_unit.is_some())
                && self.worker_of(u) != crate::orders::Worker::Scholar;
            // **The walk asks the slot's bit** (item 5247, `docs/RECGAME.md`
            // §126): `Objects::inc_time@0065db70` tests `flags & 1` (`+8`)
            // and nothing about hit points, so a swap's copy born open past
            // its hits ([`crate::Unit::open`]) runs its clocks. Row 98's
            // 9154: the copy `5/39`'s figure spends its `set_anim` draw
            // there, ahead of the round that kills it.
            if !unit.open() || inside_and_not_scholar || unit.guys.is_empty() {
                continue;
            }
            for g in 0..self.units[u].guys.len() {
                self.guy_inc_time(u, g);
            }
            // `Objects::inc_time@0065db70`'s own pairing: per object, the
            // vtable's `+0xa0` (`Unit::inc_time`, every guy's clock above)
            // and then `+0x154` (`Unit::execute_events@0060edc0`, every
            // guy's event list). So the shot is added inside this loop,
            // after this unit's clocks and before the next unit's —
            // which is where run53 puts its two `Ammo::init` draws on
            // frame 9425, between the wraps and `Farms::inc_time`.
            self.guy_release_events(u);
            self.deck_events(u);
        }
    }

    /// `Unit::execute_events@0060edc0` → `Guy::execute_events@005d99c0` →
    /// `GraphicEvents::execute_game_events@008e48e0`, for the one event
    /// kind that changes the simulation: **a shot coming into existence**
    /// (`docs/COMBAT.md` §9.0).
    ///
    /// The event list is the guy's *current animation's*, so the walk is
    /// per guy and per slot. `execute_game_events`' own gate is
    /// `event.anim == cur_anim && last_time < event.time <= cur_time` —
    /// a **crossing** test, which is why a clock that steps by two, or one
    /// that wraps past an event, fires it once or not at all rather than
    /// on an equality. `Guy::execute_events` fills the package's
    /// `last_time` with the guy's own, and forces it to `-1` on the frame
    /// `cur_time` is zero, so an event at frame 0 fires on the animation's
    /// first frame rather than never.
    ///
    /// The target is the **order's**, not the guy's:
    /// `Guy::execute_events`' `+0xdc` arm reads the current `UnitOrder`'s
    /// `(o, who, uid)` and `execute_game_events` refuses the event unless
    /// both are non-negative. A unit with no attack order in front does
    /// not shoot, however far into an attack animation it is.
    ///
    /// SEAM: the launch point is the unit's own position here, where the
    /// original adds the event node's offset through
    /// `GraphicPieces::get_position` — a float, and a graphic one. SEAM:
    /// the original also refuses the event when the target's `uid` has
    /// changed under it; this crate tests that the target's slot is live.
    fn guy_release_events(&mut self, u: usize) {
        if self.roster.art.releases.is_empty() {
            return;
        }
        // **The target is the current order's** (§9.0's gate): an attack's
        // object, or — the gate's second arm — no object at all under an
        // `ATTACK_GROUND` order, whose point `Ammo::init` reads off the
        // order itself (`Guy::execute_events@005d99c0`'s `0x17` arm sets
        // `ox = whom = −1`; `docs/COMBAT.md` §57.4).
        //
        // **A strafe is an attack here** (`docs/ORDERS.md` §35.1). The
        // `+0xdc` arm asks the order's vslot `+0x18` and then `+0x2c`;
        // `StrafeOrder`'s `UnitOrder` vtable (`0xb47b08` in the PE) answers
        // 1 and 0 (`0x41e0e0`, `0x41bff0`), so its `+0x3c`
        // (`get_strafe_order`, `this − 0x4c`) hands over the `AttackOrder`
        // part's own `ox/whom/uid` — the target `add_strafe_order` writes
        // at `+0x8/+0xc/+0x10`. A strafe home has none, and is refused.
        let (ground, ordered) = match self.current_order(u).map(|o| o.body.clone()) {
            Some(crate::orders::Body::AttackGround(g)) => (Some(g), None),
            // **And an air attack on the ground** (kind `0x18`, the same
            // arm as `0x17`: `005d9b0e`), its `ATTACKGROUNDORDER` base's
            // point — `+0xc` and `attack_unit` written 0 by
            // `add_air_attack_ground_order`. run1505b's Bomber `0/7`'s
            // `CHAR_ATTACK2` from 846 bombs the Barracks' point from 863
            // (item 3911).
            Some(crate::orders::Body::AirAttackGround(a)) => (
                Some(crate::orders::AttackGroundOrder {
                    at: a.at,
                    sea: false,
                    attack_unit: 0,
                }),
                None,
            ),
            // **An attack's pair is the head order's own** (item 4804,
            // `docs/COMBAT.md` §93): the `+0xdc` arm loads the order
            // list's head into `UnitData +0xcc` and reads vslot `+0x3c`'s
            // `+8`/`+0xc`/`+0x10` — never the unit's copy, which a
            // `QUEUE_LAST` append behind the head rewrites. Row 93's
            // `1/107` (TI 219, `ARMOREDSCOUTCAR2`) on 4838: head `ATTACK
            // 2/96`, copy the gone `2/88`; theirs fires at `2/96`.
            Some(crate::orders::Body::Attack(a)) => (
                None,
                a.target
                    .and_then(|(ox, whom, _)| self.object_holding(whom, ox)),
            ),
            Some(crate::orders::Body::Strafe(s)) => (None, s.target),
            // **No attack in front: the fire on the move's own pair.**
            // `Guy::execute_events@005d99c0`'s `LAB_005d9c14` — no order
            // list, no current order, or one that is neither attack-like
            // nor kind 0x17..0x19 — reads `UnitData +0xa2/+0xa8/+0xa6`,
            // `cavarch_o`/`cavarch_who`/`cavarch_uid`, when `cavarch_o` is
            // not negative (`docs/GOLDEN.md` §65). A Dragoon walking a move
            // order releases its `CHAR_ATTACKWALK` round at that target.
            _ => (None, self.units[u].cast_target),
        };
        let target = match ground {
            Some(_) => None,
            None => {
                let Some(target) = ordered else {
                    return;
                };
                // `execute_game_events` tests only that the order names
                // an object (`whom`/`ox` not −1), never its hit points: a
                // building at its ceiling (`health` 0) is still fired on
                // (item 1648, 3439).
                Some(target)
            }
        };
        // **A gone target still takes a `graph_index`** (item 4595,
        // `docs/COMBAT.md` §24.4). `Guy::execute_events@005d99c0` refuses
        // a gone or changed target (`ObjectData +0x8 & 1`, `uid`) only on
        // a figure whose animation is `CHAR_ATTACK2` (`:184`–`:197`); any
        // other passes the package to `execute_game_events@008e48e0`,
        // whose gate asks `whom`/`ox` not −1 and nothing else, and every
        // due event calls `Objects::add_ammo@00658b10`. `Ammo::init`
        // returns at `:181` on the target's clear `flags & 1`, the round's
        // own `flags & 3` never set and no draw, and `add_ammo` counts
        // `+0x1f8` all the same. run1798 on 3278: theirs' `graph_index`
        // 1008 is in no state, and `2/37`'s pair is 1009 and 1010.
        //
        // **A unit off the map is fired at** (item 4683, `docs/RECGAME.md`
        // §14.4): neither gate asks for the map. `Guy::execute_events`'
        // `CHAR_ATTACK2` arm (`:184`–`:197`) tests the target's
        // `ObjectData +0x8 & 1` and its `uid`, and `Ammo::init@0067bbf0:178`
        // its `flags & 1` alone; a boarded unit keeps both (item 4680). So
        // a unit target is refused when its slot is gone, and nothing else.
        // run1842's Caravel `2/111` (TI 325, sea), moving, fires on 3440 at
        // the Explorer `1/0` (TI 71) that boards `1/141` that tick.
        let refused = target.is_some_and(|t| match t {
            crate::combat::Obj::Unit(_) => !self.slot_live(t),
            crate::combat::Obj::Building(_) => !self.struck(t),
        });
        let gone = target.is_some_and(|t| !self.slot_live(t));
        let frame = self.frame;
        for g in 0..self.units[u].guys.len() {
            let guy = self.units[u].guys[g];
            // SEAM: a building alive but with no combat record is refused
            // whole here, where the original's non-`CHAR_ATTACK2` figure
            // reaches `Ammo::init` past `:181` and makes the round.
            if refused && (category(guy.anim) == ATTACK2 || !gone) {
                continue;
            }
            let Some(times) = self
                .roster
                .art
                .releases
                .get(&guy.gpiece)
                .and_then(|m| m.get(&guy.anim))
                .cloned()
            else {
                continue;
            };
            // `Guy::execute_events@005d99c0:30` — the package's `last_time`
            // is the guy's, forced to `-1` while the clock reads zero.
            let last = if guy.cur_time == 0 { -1 } else { guy.last_time };
            let cur = i64::from(guy.cur_time);
            for (t, node, harmless, missile, flame, punctures, piece) in times {
                let start = t;
                let t = i64::from(t);
                if i64::from(last) < t && t <= cur {
                    // **A pivot piece releases through its turret**
                    // (`docs/COMBAT.md` §55): the event fires only once
                    // the pivot's node bit is set (`execute_game_events`'
                    // gate: `has_restrictions(gpiece) == 0`, or `node & 3`
                    // past the count, or the bit), and the round leaves
                    // from `get_position`'s pivot branch — the pivot node
                    // at the figure's facing plus the release node at the
                    // facing **and the turret's angle**.
                    //
                    // **The gate is the event's, not the vectors'** (item
                    // 1117, §85): `008e4c28`–`008e4c4c` read the event's
                    // own node (`movsbl +0x23`, `& 3`) against the piece's
                    // restriction count, then the package's `node_flags`,
                    // so it holds a round on every pivot piece — the
                    // Battery's among them, whose `get_position` entries
                    // `pivot::RELEASES` has not measured.
                    let pivot = crate::data::pivot::release_node(guy.gpiece, guy.anim, start, node);
                    let pivots = self.units[u]
                        .ty
                        .and_then(|ty| {
                            self.roster
                                .art
                                .pivots
                                .get(&self.tables.unit_types[ty].type_index)
                        })
                        .map_or(0, |n| n.len());
                    let k = (i32::from(node) & 3) as usize;
                    if k < pivots && guy.turret.node_flags & (1 << k) == 0 {
                        continue;
                    }
                    if gone {
                        self.add_ammo_refused();
                        continue;
                    }
                    let facing = guy
                        .follow
                        .map_or(self.units[u].movement.facing, |f| f.facing);
                    // **The shot leaves the bow hand, not the unit's own
                    // square** (§22): `execute_game_events` adds
                    // `GraphicPieces::get_position`'s per-(piece, node,
                    // anim, starttime) vector to the guy's position first,
                    // and the aim is then taken from *that* point —
                    // `find_angle(T − launch)`, which is what run108's
                    // `ex, ey` reproduce. A node past the piece's restriction
                    // count is its own entry alone ([`crate::data::pivot::release_point`]).
                    // **From the figure's own point, not the unit's**
                    // (item 4753, `docs/COMBAT.md` §22.7):
                    // `Guy::execute_events@005d99c0` fills the package's
                    // `x, y` from the guy's `+0xc, +0x10` (`GuyData` `x`,
                    // `y`, the body the guys line prints) and
                    // `execute_game_events+0x40d` adds the node to them.
                    // A figure still catching up with its unit's point —
                    // row 53's drifting Dromon `2/28` on 4757 — releases
                    // from where it stands.
                    let at = guy
                        .follow
                        .map_or(self.units[u].movement.body.pos, |f| f.body.pos);
                    let (from, dz) = match pivot {
                        Some(r) => {
                            let (x, y, z) = crate::data::pivot::release_point(
                                &r,
                                facing,
                                &guy.turret.angles,
                                pivots,
                            );
                            (Pos::new(at.x + x, at.y + y), z)
                        }
                        None => (
                            crate::data::launch::launch_point(
                                at,
                                self.units[u].movement.facing,
                                guy.gpiece,
                                guy.anim,
                                start,
                                node,
                            ),
                            // And it leaves from the node's height over
                            // the figure's own `z` (`docs/COMBAT.md`
                            // §46.1). That is `Guy::update_z@005d9950`'s:
                            // `find_data_z` for a figure of any domain but
                            // sea, and **0** for a sea one, the water's
                            // surface rather than the lake bed under it
                            // (§50.3, run127's trireme rounds at `sz` 88
                            // over a bed at −273).
                            crate::data::launch::release_dz(guy.gpiece, guy.anim, start, node)
                                .unwrap_or(0),
                        ),
                    };
                    // A plane's figure flies at its own `z` (`GuyData +0x14`,
                    // the `GUY` record's), and that is the height the
                    // package carries (`Guy::execute_events@005d99c0:29`):
                    // a bomb leaves from the Bomber's altitude, not the
                    // ground under it (`docs/ORDERS.md` §35.2). A
                    // helicopter's too, now that its figure climbs
                    // ([`Sim::helicopter_climb`]; item 3804,
                    // `docs/GOLDEN.md` §152.3): run1469's Attack
                    // Helicopter `2/15` at `z` 330 releases at 371.
                    // **Any other figure's `z` is the ground under its own
                    // point** (item 4993, `docs/RECGAME.md` §17.4):
                    // `Guy::set_new_location@005d86f0` writes `+0x14` beside
                    // the `x, y` the package's point is read from, so a unit
                    // pushed ahead of its figure on the frame — row 98's
                    // Infantry `2/5` on 11786 — leaves from under `at`.
                    let domain = self.unit_domain_of(u);
                    let z = if domain == crate::territory::attrition::Domain::Sea {
                        0
                    } else if domain == crate::territory::attrition::Domain::Air {
                        self.units[u].airframe.z
                    } else {
                        self.ground_z(at)
                    };
                    let sz = z + dz;
                    let to = match (target, ground) {
                        (Some(t), _) => self.pos_of(t),
                        (None, Some(g)) => g.at,
                        (None, None) => unreachable!(),
                    };
                    let angle = crate::movement::find_angle(to.x - from.x, to.y - from.y);
                    // The event's node rides in the package's `angle`
                    // (`execute_game_events`' `param_1->angle = node`
                    // before `add_ammo`), where `Ammo::init` reads a
                    // strafer's side from it (`docs/ORDERS.md` §39.3).
                    let me = crate::combat::Obj::Unit(u);
                    match (target, ground) {
                        (Some(t), _) => self.fire_ammo_release(
                            me, t, angle, frame, from, sz, node, harmless, missile, flame,
                            punctures, piece,
                        ),
                        (None, Some(g)) => self.fire_ammo_ground(
                            me, g, angle, frame, from, sz, node, harmless, missile, flame,
                            punctures, piece,
                        ),
                        (None, None) => unreachable!(),
                    }
                }
            }
        }
    } // twin of Unit::execute_events

    /// `Guy::inc_time`: the step, and the restart when the animation runs
    /// out — a looping one restarts itself, any other falls back to the
    /// idle (a run to a walk). A member past the squad's size that is not
    /// walking mirrors guy 0 instead of stepping (§5).
    fn guy_inc_time(&mut self, u: usize, g: usize) {
        let guy = self.units[u].guys[g];
        if g >= SQUAD_SIZE && category(guy.anim) != 8 {
            let lead = self.units[u].guys[0];
            let mine = &mut self.units[u].guys[g];
            mine.anim = lead.anim;
            mine.cur_time = lead.cur_time;
            return;
        }
        // **The step has three values, not two** (§5, item 502).
        // `Guy::inc_time@005d9e10` opens with
        //
        //     step = 1
        //     if (guy_flags & 4 && cat[cur_anim] == CHAR_ATTACK2) step = 2
        //     if (unit->unit_masks2 & 0x10)                       step = 0
        //
        // and the zero arm is the one that matters here. A unit whose
        // order step ended in `Unit::fight`'s "still ordered to attack,
        // reload open, not firing this frame" carries
        // [`crate::combat::umask2::NOT_FIRING`] into phase 7, and every
        // figure of it stands its clock still for the frame: no step, so
        // no wrap, so no draw. `docs/COMBAT.md` §43.
        //
        // run118 prints the step itself. At `GUYS=4` a `GUY` block
        // carries `last_time`, which is `cur_time` before the step, so
        // their difference **is** the step the original took. Block 696 —
        // the state after chapter two's word — has `0/6` at
        // `cur_time 29 end_time 30 last_time 29`, where every other block
        // of the window has `last = cur − 1` on all three bowmen.
        //
        // SEAM: the `guy_flags & 4` arm's step of two. The bit is
        // unobserved on this disk — run44's six values are 16/48/8/56/40/24
        // and run118's bowmen are all 48 — so nothing here has ever needed
        // it (§43.5).
        let step = if self.units[u].unit_masks2 & crate::combat::umask2::NOT_FIRING != 0 {
            0u32
        } else {
            1u32
        };
        {
            let guy = &mut self.units[u].guys[g];
            guy.last_time = i32::try_from(guy.cur_time).unwrap_or(i32::MAX);
            guy.cur_time = guy.cur_time.saturating_add(step);
        }
        // The original loops until the clock is inside its animation, and
        // the loop is real: a bird's coin can hand a walk-to-walk change
        // an old `cur_time` that overruns the new slot too, and run14's
        // frame 243 spends **nine** coins in one wrap before the slot
        // repeats itself. A table with a zero length would spin, so the
        // loop is bounded well above what any capture has needed.
        for _ in 0..64 {
            let guy = self.units[u].guys[g];
            if guy.cur_time < guy.end_time {
                break;
            }
            let cat = category(guy.anim);
            // `Guy::inc_time`'s own test is `slot < packet->count &&
            // packet->ids[slot] >= 0 && loopings[id]`: a slot the packet
            // does not name has **no animation id**, so the flag is false
            // whatever the slot's name would say. That is what makes a
            // crew figure's walk fall to the idle and roll (§3.6); for a
            // category-0 slot both arms make the same call, which is why
            // it was invisible until a piece with an empty packet walked.
            if self.packet_has(u, guy.gpiece, guy.anim) && !non_looping(guy.anim) {
                self.mark(SITE_WRAP);
                self.guy_set_anim(u, g, guy.anim, false, true);
            } else if cat != 12 {
                self.mark(SITE_WRAP);
                let next = if guy.anim == ATTACKWALK {
                    WALK
                } else {
                    DEFAULT
                };
                self.guy_set_anim(u, g, next, false, true);
            } else {
                // **An attack running out is the one arm with two calls**
                // (§6.2): the idle at `+0x1ed`, and then — for a unit that
                // is no hero — the attack it had queued while this one
                // played, at the shared `+0x271` with `CHAR_ATTACK2` as
                // the slot it names.
                self.mark(SITE_WRAP_ATTACK_END);
                self.guy_set_anim(u, g, DEFAULT, false, false);
                let owed = self.units[u].guys[g].queued_attack;
                if owed != 0 && !self.is_hero(u) {
                    self.units[u].guys[g].queued_attack = 0;
                    if owed > 1 {
                        self.guy_set_anim(u, g, owed, false, false);
                    } else {
                        self.mark(SITE_ATTACK_WRAP);
                        self.guy_set_anim(u, g, ATTACK2, false, true);
                    }
                }
            }
        }
        // `Guy::inc_time+0x357`, past the loop: a guy no longer playing an
        // attack and not walking plays the one it had queued —
        // `CHAR_ATTACK1` here, where the in-loop site names `CHAR_ATTACK2`.
        let guy = self.units[u].guys[g];
        if category(guy.anim) != 12 && guy.queued_attack != 0 && guy.anim != WALK {
            let owed = guy.queued_attack;
            self.units[u].guys[g].queued_attack = 0;
            if owed > 1 {
                self.guy_set_anim(u, g, owed, false, false);
            } else {
                self.mark(SITE_ATTACK_INC);
                self.guy_set_anim(u, g, ATTACK1, false, true);
            }
        }
        // **The crew swings with its leader** — `Guy::inc_time`'s foot
        // (`docs/ANIM.md` §5.2, item 602). Figure
        // 0 (`guy_num == 0`) that its own step leaves in the attack
        // category puts every crew figure, `squad_size` up to the unit's
        // guy count, on its own destination
        // (`Guy::set_new_location(des, 1)`: the body, and not the facing)
        // and on figure 0's slot and clock. The crew's own mirror (the
        // `else` arm above) copies only a crew figure that is not
        // walking, so without this a crew that fell to the walk category
        // while figure 0's swing was deferred stayed there, stepped its
        // own clock and rolled a fresh attack on the next swing — golden
        // chapter three's restage, 664.
        //
        // **The seat writes `last` with the body** (item 4782, `docs/ANIM.md`
        // §5.2): the call's `1` is `last_x/last_y/last_z = x/y/z`
        // (`005d86f0:58`–`:62`) and no angle, so a tracked crew figure
        // whose destination the leader's turn moved ends the frame with
        // `last` on its new point and its `last_angle` kept. run1784's
        // Artillery `1/103` on 5657: guy 1 seated (12006, 27716) → (12004,
        // 27715), `last` ours (12006, 27716) before, theirs (12004, 27715).
        //
        // **And a trackless crew figure the same** (item 4958, `docs/ANIM.md`
        // §5.2): its `des` is guy 0's body point (`docs/CHECKSUM.md` §23.12),
        // which it already stands on, so the seat moves no body and writes
        // `last` there. This arm runs in `Objects::inc_time`, after every
        // figure's `Guy::move` head copied the point the frame began from, so
        // a leader that stepped and swung in one frame leaves its crew's
        // `last` on the new point. Row 66's Culverin Mahout `2/46` (TI 264)
        // on 4723: guy 1's `last` ours (9108, 10156) before, theirs (9123,
        // 10133).
        if g == 0 && category(self.units[u].guys[0].anim) == 12 {
            let lead = self.units[u].guys[0];
            let (seat, facing) = {
                let m = &self.units[u].movement;
                (m.body.pos, m.facing)
            };
            for crew in self.units[u].guys.iter_mut().skip(SQUAD_SIZE) {
                if let Some(f) = &mut crew.follow {
                    f.body.pos = f.des;
                    let angle = crew.last.map_or(f.facing, |(_, a)| a);
                    crew.last = Some((f.des, angle));
                    crew.seat_heights();
                } else {
                    crew.parked = None;
                    let angle = crew.last.map_or(facing, |(_, a)| a);
                    crew.last = Some((seat, angle));
                    crew.seat_heights();
                }
                crew.anim = lead.anim;
                crew.cur_time = lead.cur_time;
            }
        }
    }

    /// `UnitData::is_hero@0046ce?0` as `Guy::inc_time` inlines it —
    /// `unit_flags2 & 0x20`, the government hero and the general
    /// ([`uflags2::FLAG2_GENERAL`]). It gates the queued attack's in-loop
    /// payment and nothing else here.
    fn is_hero(&self, u: usize) -> bool {
        self.units[u].ty.is_some_and(|t| {
            self.tables.unit_types[t]
                .cols
                .flag2(crate::ai::ai_load::uflags2::FLAG2_GENERAL)
        })
    }

    /// **A scholar's every slot from `0x19` up is the idle category** —
    /// `Guy::set_anim@005da300`'s own remap, and the whole of item 346.
    ///
    /// The listing at `0x5da5ef`, which the decompiler renders as two
    /// unrelated `param_2`s:
    ///
    /// ```text
    /// 5da602  local_20 = UnitAnimCat[cur_anim]
    /// 5da613  cx = guy_flags & 0x80              ; the scholar bit
    /// 5da617  je   ..                            ; not a scholar: keep it
    /// 5da619  cmp  cur_anim, 0x19
    /// 5da624  cmovge local_20, 0                 ; a slot 25+ IS CHAR_DEFAULT
    /// 5da62b  edx = UnitAnimCat[param_1]         ; the request's category
    /// 5da632  test edi, edi                      ; edi is param_2, loaded at 5da329
    /// 5da63a  jne  ..                            ; a forced call keeps it
    /// 5da643  cmp  param_1, 0x19
    /// 5da646  cmovge edx, 0                      ; so does the REQUEST
    /// 5da64c  cmp  local_20, edx  ; the same-category early return
    /// 5da709  test edx, edx      ; and the idle arm is entered on edx
    /// ```
    ///
    /// Two consequences, and each was a word:
    ///
    /// - **`Guy::inc_time`'s looping restart of a teach slot is an idle
    ///   request.** The wrap calls `set_anim(cur_anim, 0, 1)` — `param_2`
    ///   is the zero, so the remap fires — and `0x5da709` then enters the
    ///   `CHAR_DEFAULT` arm, which **draws** and re-rolls the variant.
    ///   `loopings[Scholar Teach1]` really is 1 (the `<LOOPING>` section,
    ///   and `force_load`'s own last-key rule gives slot 27 the 103
    ///   frames the dump shows, which it could not under a 0), so the
    ///   restart branch is taken and produces a fresh slot anyway. That
    ///   is Great Lakes **8404** and East Indies **8495**, both the
    ///   seated scholar's first wrap.
    /// - **The variant bands apply to it**, because `local_20` is
    ///   `CHAR_DEFAULT` too: `set_anim:281`'s gate is
    ///   `local_20 == CHAR_DEFAULT && param_3 != 0`. Great Lakes
    ///   **8434** is `1/44`'s next wrap and the original takes variant 3
    ///   — slot 28, 105 frames — where a crate reading the raw category
    ///   25 discards the roll and lands on 0x19 every time.
    ///
    /// run97 is what made it visible: `1/44`'s slot over the window's
    /// 1,320 blocks goes 27→25→25→28→27→25→25→25→27→25→…→26, and a
    /// plain `set_anim(same, 0, 1)` restart cannot change a slot at all.
    ///
    /// The bit itself is [`Sim::scholar_slot`]'s: `Guy::init_real`'s
    /// `guy_flags |= 0x80` for `UnitTypeData +0x4` in `{0x34, 0x35}`,
    /// which this crate reads as the unit's current [`Worker::Scholar`]
    /// (`docs/ANIM.md` §4.11's third seam).
    fn scholar_cat(&self, u: usize, anim: i8) -> i8 {
        if anim >= 0x19 && self.worker_of(u) == crate::orders::Worker::Scholar {
            return DEFAULT;
        }
        category(anim)
    }

    /// [`Sim::guys_follow_on`] on the unit's own [`process_walk`], for
    /// the tests that drive a unit's figures directly.
    #[cfg(test)]
    pub(crate) fn guys_follow(
        &mut self,
        u: usize,
        was_at_des: bool,
        turn: &mut Option<(Angle, Angle, Angle)>,
    ) {
        let (guy_mark, squad, len) = self.guy_walk_counts(u);
        let walk: Vec<usize> = process_walk(guy_mark, squad, len).collect();
        self.guys_follow_on(u, &walk, was_at_des, turn);
    }

    /// `(guy_mark, squad_size, num_guys)` for [`process_walk`]: the port's
    /// `guy_mark` and `squad_size` are both [`SQUAD_SIZE`] (clamped to the
    /// figures there are, as [`Sim::set_anim`] does), so the walk is `0 ..
    /// len` in slot order.
    pub(crate) fn guy_walk_counts(&self, u: usize) -> (i8, i32, i32) {
        let len = self.units[u].guys.len();
        (SQUAD_SIZE.min(len) as i8, SQUAD_SIZE as i32, len as i32)
    }

    /// The walk's start and the arrival, as the body follow sees them —
    /// `Guy::move@005d9240:52–90`, for every guy whose body **is** guy 0's.
    /// Called with the body as it stood before this frame's follow.
    ///
    /// A crew guy with a track offset has a body of its own and is left
    /// out here: [`Sim::process_follower`] runs the same arm on its own
    /// `des` and its own angles.
    ///
    /// **`turn` is guy 0's standing turn, run in its place** (item 1429,
    /// `docs/AI.md` §118): `Guy::process` runs `Guy::move` per figure in
    /// slot order, and guy 0's standing arm ends in `turn_towards`, whose
    /// `do_turn` recurses into the trackless crew and re-slots each — so a
    /// crew figure's own `Guy::move` after it finds its animation no longer
    /// the walk and pays no arrival stand. The caller hands the turn's
    /// angles in; it is taken after guy 0's follow, and left in place when
    /// the unit has no figures to walk.
    ///
    /// `walk` is the figures `Guy::process` runs on, in [`process_walk`]'s
    /// order (item 2341).
    pub(crate) fn guys_follow_on(
        &mut self,
        u: usize,
        walk: &[usize],
        was_at_des: bool,
        turn: &mut Option<(Angle, Angle, Angle)>,
    ) {
        if self.units[u].guys.is_empty() {
            return;
        }
        // **A bird's figure follows its unit like anybody else's**, and
        // `Guy::move` runs for it: `Animal::process` is the `+0x188`
        // think and then `Guy::process` per figure, and nothing in
        // `Guy::move` excludes owner 9. What makes a bird look exempt is
        // `Unit::do_air_physics`'s own call — `set_new_location(x, y, 0,
        // 1)`, whose **`param_3` is zero** (`005e86d0:237`): the figure's
        // `des` is written to the unit's new point and the figure is
        // *not* put there, so a bird that moved takes the moving arm
        // every frame and never the arrival one. The frames it does not
        // move — an edge-clamped step, `WorldData::restrict` handing back
        // the point it already stands on — are the ones that pay the
        // stand (`docs/SYNC.md` §3.9, "The arrival stand").
        //
        // The **gull** is still skipped, and it is a seam rather than a
        // rule. ~~This crate gives it no flight.~~ It flies since item
        // 1453 (`orders.rs`, `do_air_physics` toward its dock), but its
        // figure's arm here is unmeasured: lifting the skip moved no draw
        // and no word on French East Indies (item 1453), and nothing dumps
        // owner 9's figures.
        if is_air_gaia(self.units[u].type_index) && self.units[u].type_index != BIRD_TYPE {
            for &g in walk {
                if self.units[u].guys[g].follow.is_some() {
                    self.process_follower(u, g);
                }
            }
            return;
        }
        let unit = &self.units[u];
        let settled = unit.movement.facing == unit.movement.heading;
        for &g in walk {
            // **A tracked crew figure runs in its own slot** (item 1510):
            // `Guy::process` runs `Guy::move` per figure in array order,
            // and a tracked figure is not always the last — the Bombard
            // `1/141` has guy 2 tracked between untracked 1 and 3, and its
            // frame 14512 draws arrival, arrival, **turn**, arrival, the
            // turn being guy 2's. Run after the untracked ones, as it was,
            // it drew the turn last.
            if self.units[u].guys[g].follow.is_some() {
                self.process_follower(u, g);
                continue;
            }
            // **A carried crew figure is never owed a turn.**
            // `Guy::do_turn@005d97a0` writes the frame's new angle into
            // guy 0's `angle`, calls `Guy::set_angle` with it — which
            // hands *that* angle to every crew figure as its `des_angle`
            // — and then puts guy 0's own `des_angle` back from the local
            // it saved. Only guy 0 keeps the heading; an untracked crew
            // figure is recursed into with the same pair and ends every
            // turn with `angle == des_angle`. So it takes `Guy::move`'s
            // standing arm while guy 0 takes the turning one, which is
            // the frame a caravan starts moving: the driver is put back
            // on the walk and the crew is left alone to be mirrored
            // (run64's frame 6167, `docs/ANIM.md` §4.7).
            //
            // **Except a crew figure an order turned after guy 0's turn**
            // (item 4929, `docs/RECGAME.md` §17.2): `Unit::set_angle`'s
            // `Guy::set_angle@005d9010` crew loop writes each figure's
            // `+0x64` and leaves its `+0x18`, and when guy 0's own
            // `Guy::move` reaches no `do_turn` to close the pair
            // ([`Sim::crew_unturned`]) the figure's `Guy::move:55` splits
            // on it: the unsettled arm, the walk and `stopped` 0. Row 58's
            // Trebuchet `1/250` on 7026.
            let settled = settled || (g >= SQUAD_SIZE && !self.crew_unturned(u, g));
            self.guy_follow_anim(u, g, was_at_des, settled);
            if !was_at_des {
                self.units[u].guys[g].stopped = false;
            }
            if g == 0
                && let Some((was, to, heading)) = turn.take()
            {
                self.mark(SITE_TURN_STAND);
                self.do_turn_anim(u, was, to, heading);
            }
        }
    }

    /// `Guy::move`'s animation half for **one** guy, on that guy's own
    /// `des` and its own pair of angles.
    ///
    /// `at_des` is `des == pos` for this guy and `settled` is
    /// `des_angle == angle` for it; for every guy but a tracked crew one
    /// both are guy 0's, because every other guy shares guy 0's body.
    ///
    /// The moving arm does **not** write `stopped`: `Guy::move` writes it
    /// at the foot of the function, past the tracked branch's turn-gate
    /// `return`, so a crew guy that spends its frame turning keeps the
    /// flag it had. The caller writes it where the original reaches it.
    pub(crate) fn guy_follow_anim(&mut self, u: usize, g: usize, at_des: bool, settled: bool) {
        let anim = self.units[u].guys[g].anim;
        if at_des {
            if settled {
                // **The attack this guy owes is paid here, before the
                // arrival stand** — `Guy::move:005d9381`, and the
                // `set_anim` at `+0x166` is the rules track's word at
                // golden 617 (§6.2). `> 1` is a slot the swing named with
                // no third argument and costs no draw; `1` is the
                // ordinary request and rolls.
                let owed = self.units[u].guys[g].pending_attack;
                if owed != 0 {
                    if owed > 1 {
                        self.guy_set_anim(u, g, owed, false, false);
                    } else {
                        self.mark(SITE_ATTACK_STAND);
                        self.guy_set_anim(u, g, ATTACK1, false, true);
                    }
                    // `Guy::move:71`: the swing re-aims its turret on the
                    // figure's own aim (`docs/COMBAT.md` §55.3).
                    let aim = self.units[u].guys[g].aim;
                    self.set_all_pivots(u, g, aim);
                    self.units[u].guys[g].pending_attack = 0;
                    self.units[u].guys[g].stopped = true;
                    return;
                }
                if anim == WALK && self.units[u].guys[g].stopped {
                    self.mark(SITE_ARRIVE);
                    self.guy_set_anim(u, g, DEFAULT, false, true);
                }
                self.units[u].guys[g].stopped = true;
                return;
            }
            // **Standing but still owed a turn**: `Guy::move:73–89` puts the
            // body back on `CHAR_WALK` and marks it unstopped, so the next
            // frame's `do_idle` sees the walk category again and rolls
            // again. That second roll is the arrival's second draw
            // (`docs/SYNC.md` §3.11, the pair) and it is the plain walk,
            // not [`Sim::walk_for`]'s carrying one — the carry nibble is
            // read in the *moving* half of `Guy::move` and not here.
            //
            // The arm's guard is a **sea** unit (`type+0x218 == 1`) or a
            // `SPECIAL_ANIM` order, either of which only marks the body
            // stopped. `SPECIAL_ANIM` is not modelled in this crate at all
            // (`docs/ORDERS.md` §3), so only the first is tested.
            if self.units[u].kind.domain == crate::territory::attrition::Domain::Sea {
                self.units[u].guys[g].stopped = true;
                return;
            }
            // The same debt, on the arm that is still turning
            // (`Guy::move:005d92db`). Two differences from the settled arm
            // above, and the second is the whole of why the debt survives
            // to be paid: the guard here is the **two turn slots only**
            // (`ATTACKWALK` is not in it, unlike the walk below), and
            // **`+0x9e` is not cleared** — only `005d93ad`, in the settled
            // arm, clears it. So the call re-enters `set_anim`, finds the
            // angle still unsettled, stores the same byte back and returns
            // without drawing; the guy keeps owing the swing until the
            // frame its turn finishes. Clearing it here spends the debt on
            // a call that cannot pay it, which is exactly one draw lost at
            // golden 617.
            let owed = self.units[u].guys[g].pending_attack;
            if owed != 0 {
                if anim != TURN_LEFT && anim != TURN_RIGHT {
                    if owed > 1 {
                        self.guy_set_anim(u, g, owed, false, false);
                    } else {
                        self.mark(SITE_ATTACK_TURN);
                        self.guy_set_anim(u, g, ATTACK1, false, true);
                    }
                }
                // `Guy::move:95` and `:102`: re-aimed on both arms, a turn
                // slot or not.
                let aim = self.units[u].guys[g].aim;
                self.set_all_pivots(u, g, aim);
                self.units[u].guys[g].stopped = false;
                return;
            }
            if anim != TURN_LEFT && anim != TURN_RIGHT && anim != ATTACKWALK {
                self.guy_set_anim(u, g, WALK, false, true);
            }
            self.units[u].guys[g].stopped = false;
            return;
        }
        // **An unpacked packer's figure that moves asks for no walk**
        // (`Guy::move:176–181`, the listing `5d9565`–`5d9581`): the
        // request is made only for a figure that is no plane (`guy_flags
        // & 0x40`) and whose type does not pack (`unit_flags2 & 4`) or is
        // packed (`unit_masks & 0x80000`). An unpacked engine cannot
        // move; what moves is its crew, pulled round by figure 0's turn
        // in place, and they keep their slot for `Sim::guy_inc_time`'s
        // mirror to copy figure 0's turn into. Golden chapter three's
        // restage, 781–782 (`docs/COMBAT.md` §58).
        // The carrying walk's bump comes first in the moving arm, ahead of
        // the plane and pack test below (`Guy::move:113–172`).
        self.carrying_walk_bump(u);
        if self.is_plane(u) || (self.packs(u) && !self.units[u].combat.packed) {
            return;
        }
        // **No turn slot is spared here** (the listing `5d9565`–`5d958a`
        // reads the plane bit and the pack pair and nothing of `cur_anim`):
        // a moving figure holding `CHAR_TURN_*` is put back on the walk,
        // so a push turn (`detect_boat_collision` → `do_turn`) asked for
        // earlier in the frame never survives a frame the body moves. Only
        // the standing arms above spare slots 21 and 22.
        //
        // **The moving walk is `CHAR_ATTACKWALK` while the unit is aimed**
        // (item 4589, `docs/ANIM.md` §16): `Guy::move@005d9240` starts
        // from `CHAR_WALK` and takes `CHAR_ATTACKWALK` when `cavarch_o >=
        // 0` and the type's `+0x2b4 & 0x200000`, then lets the gather mask
        // override both, and asks `set_anim(walk, 0, 1)` whatever the
        // figure holds. A figure already on `CHAR_ATTACKWALK` is left
        // alone by `set_anim`'s same-category return (the Inca word at
        // 16516, item 3360); one a stand put on the idle earlier in the
        // frame is put back on it, where reading "skip if already on it"
        // walked it under the speed's `CHAR_SLOG` (row 73's ARMOREDCAR
        // `2/70` on 2779, its guard stand after a one-step return).
        let walk = self.moving_walk(u);
        self.guy_set_anim(u, g, walk, false, true);
    }

    /// **`Guy::move@005d9240`'s moving walk** (the type test at `5d93fd`,
    /// the gather mask from `5d9412`, the request at `5d958a`): `CHAR_ATTACKWALK` for a fire-on-the-move type holding
    /// a target (`cavarch_o >= 0`, [`crate::Sim::fires_on_move`]),
    /// `CHAR_WALK` otherwise, and the gather mask's carrying walk over
    /// either ([`Sim::walk_for`]).
    pub(crate) fn moving_walk(&self, u: usize) -> i8 {
        match self.walk_for(u) {
            WALK if self.units[u].cast_target.is_some() && self.fires_on_move(u) => ATTACKWALK,
            walk => walk,
        }
    }

    /// **`Guy::move@005d9240`'s carrying-walk arm** (item 4097,
    /// `docs/ORDERS.md` §6.11): a figure that moves this frame, of a unit
    /// carrying one of the four gather bits (`unit_masks & 0x78000000`, the
    /// same test that picks the carrying walk), whose action
    /// (`UnitData::get_action@00608450`) is a `GATHER` (`get_type` 7),
    /// takes `Unit::update_action@0060a870`'s gather order (vslot `+0x6c`)
    /// and, when its building (`ox`, `whom` both set) is alive (the
    /// building's vslot `+0x10`, `SubObjectData::is_active@0046cda0`,
    /// `flags & 1`), of a gather type (type vslot `+0x90`) and the order
    /// has `been_there` (`GatherOrder +0x27`), bumps the building's
    /// `recharging` (`BuildData +0x7a`) by one under the frame's
    /// `build_masks & 0x800`: the same once-a-frame latch
    /// `Unit::do_gather@005ef2a0`, `Unit::do_non_flat_gather@005f0170` and
    /// `Wall::do_construct@006434d0` take, which `Build::process` clears.
    ///
    /// It is per figure, as `Guy::move` is; the latch makes every figure
    /// after the first write nothing. `update_action` rewrites `orders_pos`
    /// and `des_angle` from the order list, as the original's call does.
    pub(crate) fn carrying_walk_bump(&mut self, u: usize) {
        if self.gather_walk(u).is_none() {
            return;
        }
        let Some(a) = self.action_of(u) else {
            return;
        };
        if self.units[u].orders[a].index() != crate::ids::order::GATHER {
            return;
        }
        let Some(a) = self.update_action(u) else {
            return;
        };
        let crate::orders::Body::Gather(g) = self.units[u].orders[a].body else {
            return;
        };
        let b = g.building;
        let Some(bd) = self.buildings.get(b) else {
            return;
        };
        if !bd.alive || !self.is_gather_type(b) || !g.been_there {
            return;
        }
        let bd = &mut self.buildings[b];
        if !bd.gather_bumped {
            bd.recharging += 1;
            bd.gather_bumped = true;
        }
    }

    /// `unit_flags2 & 4` on the unit's type: it packs to move.
    fn packs(&self, u: usize) -> bool {
        self.units[u]
            .ty
            .is_some_and(|t| self.tables.unit_types[t].combat.packs)
    }

    /// The walk a unit plays — `CHAR_WALK`, or a carrying walk when the
    /// gather machine has it heading to or from a tile (`unit_masks &
    /// 0x78000000`, `Guy::move:118–137`).
    pub(crate) fn walk_for(&self, u: usize) -> i8 {
        match self.gather_walk(u) {
            Some(w) => w,
            None => WALK,
        }
    }

    /// `Animal::do_idle@005d7460`: the idle request every frame, then a
    /// herd member whose idle animation is on its last frame rolls to
    /// wander — three in ten — near the herd centre by three more draws,
    /// or by a spot search further out (§7).
    pub(crate) fn animal_idle(&mut self, u: usize) {
        self.mark(SITE_IDLE_ANIMAL);
        self.set_default_anim(u);
        let unit = &self.units[u];
        if unit.kind.domain != crate::territory::attrition::Domain::Land {
            return;
        }
        let Some(herd) = unit.herd else {
            // A herdless animal is a pasture's (`UnitData+0x86 < 0`), and
            // `do_idle` hands it straight to `think_farm_animal` with no
            // clock gate of its own — `docs/SYNC.md` §3.6.
            self.think_farm_animal(u);
            return;
        };
        let Some(g) = unit.guys.first().copied() else {
            return;
        };
        if g.end_time == 0 || g.cur_time != g.end_time - 1 {
            return;
        }
        self.mark(crate::gaia::SITE_WANDER_ROLL);
        if self.rng.roll() % 10 >= 3 {
            return;
        }
        let Some(h) = self.gaia.gaia.herds.get(herd) else {
            return;
        };
        let centre = herd_centre(h.cx, h.cy, h.wx, h.wy);
        let here = self.units[u].pos;
        if vector_dist(centre.x - here.x, centre.y - here.y) < WANDER_NEAR {
            self.mark(crate::gaia::SITE_WANDER_DIR);
            let d = (self.rng.roll() & 7) as usize;
            self.mark(crate::gaia::SITE_WANDER_X);
            let kx = self.rng.roll() & 3;
            let x = (kx + 1) * crate::ai::ai_place::MOVE_X[d + 1] * 0x30 + here.x;
            self.mark(crate::gaia::SITE_WANDER_Y);
            let ky = self.rng.roll() & 3;
            let y = (ky + 1) * crate::ai::ai_place::MOVE_Y[d + 1] * 0x30 + here.y;
            let dest = Pos::new(x, y);
            // `WorldData::is_valid`, then **`detect_unit_collision(dest,
            // quick 1, boats 1, 0, 0, 0)`** — a wander onto an occupied
            // cell is not ordered at all. The sheep of this lobby's one
            // herd stand shoulder to shoulder, so this is the gate that
            // keeps them still: without it `8/1` walks off on frame 108
            // where the original's has not moved a unit in 120 frames.
            // `boats` is asked for, but a herd animal is neither
            // sea-domain nor a hero nor supply, so the arm never fires.
            if self.world.accepts(dest) && !self.detect_quick(u, dest, false) {
                self.add_move_order(u, dest, MoveKind::MoveTo, QueuePos::New, false);
            }
        } else {
            // **The bearing the sweep starts from is a literal, not the
            // animal's facing.** `Animal::do_idle@005d7460` passes
            // `0x55555555` — [`crate::movement::Angle::INITIAL`], the same
            // 120° `Unit::init` writes into a unit that has never turned —
            // as `find_nearby_spot`'s ninth argument, where every other
            // call site passes a real bearing. So a herd's far wanderers
            // all sweep from the same direction whatever way they happen
            // to be looking (`docs/SYNC.md` §3.19, `docs/ANIM.md` §7).
            let spot = self.find_nearby_spot(u, centre, 0xc0, -1, 0, Angle::INITIAL, None);
            if let Some(spot) = spot {
                self.add_move_order(u, spot, MoveKind::MoveTo, QueuePos::New, false);
            }
        }
    }

    /// Installs a guy's **clock** from outside — the harness, from a dump.
    ///
    /// Only the clock: a crew guy's own body ([`Guy::follow`]) is derived
    /// rather than read, so it survives a reinstall. The harness re-seats
    /// clocks on every traced frame, and a body cleared there would put
    /// the crew back on its leader every time the dump spoke.
    pub fn set_guy(&mut self, u: usize, g: usize, guy: Guy) {
        let guys = &mut self.units[u].guys;
        while guys.len() <= g {
            guys.push(Guy::fresh(-1));
        }
        // The body a crew figure walks and the point and facing its last
        // `Guy::move` began from (`Guy::last`) are the walk's, not the
        // clock's: a dumped clock carries neither.
        let (follow, last, parked, own_angle) = (
            guys[g].follow,
            guys[g].last,
            guys[g].parked,
            guys[g].own_angle,
        );
        // `turret_inc` is the walk's as well: no reader parses the dump's
        // `*((dword*) &turret_inc)` (item 4420).
        let inc = guys[g].turret.inc;
        guys[g] = Guy {
            follow,
            last,
            parked,
            own_angle,
            turret: Turret { inc, ..guy.turret },
            ..guy
        };
    }

    /// Seats every crew guy on its offset — `Unit::set_new_location`'s
    /// placement path, whose `param_3` reaches `Guy::set_new_location(guy
    /// 0, pos, 1)` and puts the crew *on* its destination rather than
    /// letting it walk there.
    ///
    /// This is also where a crew guy's track offset is read: it is a
    /// property of the graphic piece `get_unit_gpiece` handed it, which
    /// `Guy::update_gpiece@005d8530` turns into `track_dx / track_dy`
    /// ([`Art::tracks`]). Guy 0 never has one — the function's first test
    /// is `guy_num != 0` — and a crew guy whose piece names none keeps
    /// [`Guy::follow`] `None` and goes on sharing guy 0's body, which is
    /// exactly what the original's trackless crew does.
    ///
    /// Idempotent, and the harness calls it once the dump's guys and their
    /// pieces are in.
    pub fn seat_guys(&mut self, u: usize) {
        let unit = &self.units[u];
        let (pos, facing) = (unit.pos, unit.movement.facing);
        let bound = Pos::new(
            self.world.width() * crate::world::UNITS_PER_CELL,
            self.world.height() * crate::world::UNITS_PER_CELL,
        );
        for g in 1..self.units[u].guys.len() {
            let piece = self.units[u].guys[g].gpiece;
            let track = self.roster.art.tracks.get(&piece).copied();
            // `Guy::set_new_location@005d86f0` writes the guy's `x`/`y` and
            // `last_*`, never its `last_speed`/`avg_speed` (`+0x80`/`+0x84`):
            // a guy seated again keeps what it had (item 1164).
            let had = self.units[u].guys[g].follow.map(|f| f.body);
            let follow = track.map(|track| {
                let des = crate::movement::follower_des(pos, facing, track, bound);
                Follow {
                    body: crate::movement::Body {
                        pos: des,
                        ..had.unwrap_or(crate::movement::Body::at(des))
                    },
                    des,
                    facing,
                    des_angle: facing,
                    track,
                }
            });
            self.units[u].guys[g].follow = follow;
            self.units[u].guys[g].parked = None;
            self.units[u].guys[g].own_angle = None;
        }
    }
}

impl Unit {
    /// Whether this unit is gaia's — an animal or a bird (owner 8 or 9).
    ///
    /// Which is also the bound every object search and every valid-target
    /// test stops at; see [`crate::world::PLAYER_SLOTS`].
    pub fn is_gaia(&self) -> bool {
        self.owner >= crate::world::PLAYER_SLOTS
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod survivor_tests;
