//! **The batteries' human, who fights** (item 5266; DECISIONS 172 §4, 187
//! §5, §6). Every battery's human ([`building_orders`]) issues one order of
//! each kind and then, every [`ROUND_EVERY`] frames, one building, one unit
//! and one research, and never marches: no game on disk held a person's
//! army against a computer. The war rule here is beside
//! [`building_rule`](super::held_out::building_rule): from round
//! [`FOUGHT_FROM`] on, each round, the human groups its soldiers and
//! attack-moves them on the nearest enemy city ([`war_order`]).
//!
//! The builds are read off the start; the war cannot be, because its
//! soldiers are the ones the game has trained by the round. **It is
//! computed from our walk** ([`fought_orders`]): the file's packages to
//! the round are applied and ticked exactly as `checksum::playback` scores
//! them, and the round's order is read off the state the package lands on.
//! The file is the same file on both sides by construction; where the two
//! walks part before a round, the original plays our order on its own
//! state, and the take is scored as found.
//!
//! **The first act**: the rule on the twenty-seventh's row 6 (run2457's
//! lobby, whole to its 24,001st state), minted as
//! `item5266-row006-24000.rcx`, played by the original as run2470, and
//! scored as found ([`FOUGHT_SCORE`]). Whether a battery uses the rule is
//! Ramon's (DECISIONS 187 §6). `docs/RECGAME.md` §145.

use super::held_out::{Builds, ROUND_EVERY, Toggle, building_orders, building_orders_with};

/// **The round the war starts on**, one-based as the rounds' frames are
/// (`600 r`): the twentieth, frame 12,000, the half of a 24,000-frame
/// game. Every package before it is the twenty-seventh's own, so the
/// take's first 12,000 frames are run2457's whole game's, and what parts
/// after is the war's.
pub(crate) const FOUGHT_FROM: i32 = 20;

/// **A war's shape**: the round it starts on and how many of a type one
/// levy queues. The rule is one rule; a battery names its shape at its
/// declaration (DECISIONS 188 §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct War {
    /// The first round that musters, levies and marches, one-based.
    pub from: i32,
    /// `queue_up`'s `num` on each levy package.
    pub levy: i32,
}

/// **The first shape** (item 5266's fought game, the twenty-eighth's
/// files): from the half of the game, one soldier a package.
pub(crate) const WAR_AT_HALF: War = War {
    from: FOUGHT_FROM,
    levy: 1,
};

/// **The war from the first round** (the pass of 2026-12-15, DECISIONS 188
/// §3): the same rule from frame 600, so that it is ordered while the
/// computers' AI is on (the kinds' `toggled` has it off from round 17 to
/// round 36) and before a human of the building rule is defeated.
pub(crate) const WAR_FROM_START: War = War { from: 1, levy: 1 };

/// The frames after a round's package that its march is sent on: after
/// the builds' `+ 6`, `+ 8` and `+ 10`
/// ([`BUILD_AFTER`](super::held_out::BUILD_AFTER)) and the levy's
/// [`LEVY_AFTER`], on a frame no other package holds.
pub(crate) const FIGHT_AFTER: i32 = 20;

/// **The most soldiers one order groups**: the lowest-numbered. The wire's
/// `group` counts in a byte, and a package holds `0x200` bytes
/// (`recgame::minted_packages`): fifty objects and the move are 126.
pub(crate) const FOUGHT_GROUP_MAX: usize = 50;

/// **The most soldiers a round queues**: one package each, on its own
/// frame of [`LEVY_AFTER`].
pub(crate) const LEVY_MAX: usize = 4;

/// The frames after a round's package that its levy is sent on, one
/// trainer a frame, after the builds' `+ 10`; the march follows on
/// [`FIGHT_AFTER`].
pub(crate) const LEVY_AFTER: [i32; LEVY_MAX] = [12, 14, 16, 18];

/// `orders` 2, `ATTACK_TO`: the attack-move (`issue_move_to@00941720`, as
/// the golden chapters' `@amove` issues it, `docs/GOLDEN.md` §23).
const ATTACK_TO: i8 = 2;

/// **Whether a unit type is a soldier**: a land type with a base attack,
/// no worker, and none of attrition's exempt, supply or trader kinds (a
/// Scout, a Caravan, a Merchant, a General or a Spy is none).
pub(crate) fn is_soldier(t: &sim::UnitType) -> bool {
    use sim::territory::attrition::Domain;
    t.kind.domain == Domain::Land
        && t.combat.attack > 0
        && t.worker == sim::orders::Worker::None
        && !t.kind.exempt_kind
        && !t.kind.supply_unit
        && !t.kind.trader
}

/// **Slot 0's soldiers on a state**, by object number, at most
/// [`FOUGHT_GROUP_MAX`]: alive, of a [`is_soldier`] type, and in neither a
/// building nor a unit.
pub(crate) fn soldiers(s: &sim::Sim) -> Vec<(i16, sim::Pos)> {
    let mut v: Vec<(i16, sim::Pos)> = s
        .units
        .iter()
        .filter(|u| u.owner == 0 && u.alive() && u.inside.is_none() && u.inside_unit.is_none())
        .filter(|u| u.ty.is_some_and(|t| is_soldier(&s.tables.unit_types[t])))
        .map(|u| (u.index, u.pos))
        .collect();
    v.sort_unstable_by_key(|&(o, _)| o);
    v.truncate(FOUGHT_GROUP_MAX);
    v
}

/// **Slot 0's trainers on a state, and what each levies in round `r`**: of
/// its live, finished (`active`) buildings by object number, each that
/// queues (`queue_here`) a soldier type ([`is_soldier`]) available to slot
/// 0 (`type_avail` 4), one entry for every such type, by `TypeIndex`
/// starting at the `r`-th and wrapping, as the building human's train
/// rotates; at most [`LEVY_MAX`] in all.
pub(crate) fn trainers(s: &sim::Sim, r: usize) -> Vec<(i16, i32)> {
    let tree = &s.tables.tech_tree;
    let types: Vec<(i32, sim::tech::TypeId)> = {
        let mut v: Vec<(i32, sim::tech::TypeId)> = s
            .tables
            .unit_types
            .iter()
            .filter(|t| is_soldier(t))
            .filter_map(|t| t.tree.map(|id| (t.type_index, id)))
            .filter(|&(_, id)| s.type_avail(0, id) == sim::tech::AVAILABLE)
            .collect();
        v.sort_unstable();
        v
    };
    let mut halls: Vec<(i16, sim::tech::TypeId)> = s
        .buildings
        .iter()
        .filter(|b| b.owner == 0 && b.alive && b.active)
        .filter_map(|b| {
            b.ty.and_then(|t| s.tables.build_types[t].tree)
                .map(|t| (b.index, t))
        })
        .collect();
    halls.sort_unstable();
    halls
        .into_iter()
        .flat_map(|(o, here)| {
            let can: Vec<i32> = types
                .iter()
                .filter(|&&(_, id)| tree.queue_here(here, id))
                .map(|&(ti, _)| ti)
                .collect();
            let n = can.len();
            (0..n).map(move |k| (o, can[(r + k) % n]))
        })
        .take(LEVY_MAX)
        .collect()
}

/// **One round's levy**: each entry of [`trainers`], its building grouped
/// and `num` soldiers queued (`queue_up`; 1 is the building human's train), each its own
/// package on [`LEVY_AFTER`].
pub(crate) fn levy_orders(s: &sim::Sim, f: i32, r: usize, num: i32) -> Vec<crate::recgame::Order> {
    use crate::commands::Command;
    trainers(s, r)
        .into_iter()
        .zip(LEVY_AFTER)
        .map(|((o, ti), after)| {
            (
                f + after,
                0,
                vec![
                    Command::Group {
                        who: 0,
                        objects: vec![o],
                    },
                    Command::QueueUp { unit: ti, num },
                ],
            )
        })
        .collect()
}

/// **The building types that train a soldier**, by `TypeIndex`: available
/// to slot 0 and queueing (`queue_here`) an available [`is_soldier`] type.
pub(crate) fn trainer_types(s: &sim::Sim) -> Vec<i32> {
    use crate::load::BASE_BUILDTYPES;
    let tree = &s.tables.tech_tree;
    let soldiers: Vec<sim::tech::TypeId> = s
        .tables
        .unit_types
        .iter()
        .filter(|t| is_soldier(t))
        .filter_map(|t| t.tree)
        .filter(|&id| s.type_avail(0, id) == sim::tech::AVAILABLE)
        .collect();
    let mut v: Vec<i32> = s
        .tables
        .build_types
        .iter()
        .enumerate()
        .filter_map(|(t, b)| b.tree.map(|id| (t, id)))
        .filter(|&(_, id)| s.type_avail(0, id) == sim::tech::AVAILABLE)
        .filter(|&(_, id)| soldiers.iter().any(|&u| tree.queue_here(id, u)))
        .map(|(t, _)| t as i32 + BASE_BUILDTYPES)
        .collect();
    v.sort_unstable();
    v
}

/// **A round's muster, when slot 0 has no trainer** (the attacked script's
/// chain, `docs/CLIENT_INPUT.md` §8: the Barracks' `PREQ0` is The Art of
/// War). While no type trains a soldier ([`trainer_types`] empty), The Art
/// of War ([`ART_OF_WAR`](crate::script::ART_OF_WAR), tree id `art_of_war`)
/// is queued (`queue_up`, num 1) at slot 0's lowest-numbered live building
/// that queues it, when it may be queued (`type_avail` 4, which for a
/// technology is not ownership), is not held and is not being researched,
/// as the building human's research is chosen. Once one does, the lowest of [`trainer_types`] is placed (`build`, the site's two corners the one
/// point, `queued` 2, as the building human's) by slot 0's
/// highest-numbered live Citizen in no building, on the tile centre
/// nearest the capital within [`PLACE_REACH`] tiles that our placement
/// check calls clear and that stands [`PLACE_SPACING`] tiles from every
/// building of slot 0's; sent on `f +` [`LEVY_AFTER`]`[0]`. `None` when a
/// building of a trainer type stands (built or building), or no research,
/// type, Citizen or site is found.
///
/// [`PLACE_REACH`]: super::held_out::PLACE_REACH
/// [`PLACE_SPACING`]: super::held_out::PLACE_SPACING
pub(crate) fn muster_order(
    s: &sim::Sim,
    f: i32,
    capital: sim::Pos,
    art_of_war: sim::tech::TypeId,
) -> Option<crate::recgame::Order> {
    use crate::commands::Command;
    use crate::load::BASE_BUILDTYPES;
    let types = trainer_types(s);
    let mine: Vec<&sim::cities::building::Building> = s
        .buildings
        .iter()
        .filter(|b| b.owner == 0 && b.alive)
        .collect();
    if mine.iter().any(|b| {
        b.ty.is_some_and(|t| types.contains(&(t as i32 + BASE_BUILDTYPES)))
    }) {
        return None;
    }
    if types.is_empty() {
        let tree = &s.tables.tech_tree;
        if s.type_avail(0, art_of_war) != sim::tech::AVAILABLE
            || tree.has_tech(&s.tables.setup, &s.tech[0], art_of_war)
            || s.researching(0, art_of_war)
        {
            return None;
        }
        let hall = mine
            .iter()
            .filter(|b| {
                b.ty.and_then(|t| s.tables.build_types[t].tree)
                    .is_some_and(|here| tree.queue_here(here, art_of_war))
            })
            .map(|b| b.index)
            .min()?;
        return Some((
            f + LEVY_AFTER[0],
            0,
            vec![
                Command::Group {
                    who: 0,
                    objects: vec![hall],
                },
                Command::QueueUp {
                    unit: crate::script::ART_OF_WAR,
                    num: 1,
                },
            ],
        ));
    }
    site_order(s, f + LEVY_AFTER[0], capital, *types.first()?)
}

/// **One building placed as [`muster_order`] places its trainer**: `ti` by
/// slot 0's highest-numbered live Citizen in no building, on the clear tile
/// centre nearest the capital, sent on `frame`.
pub(crate) fn site_order(
    s: &sim::Sim,
    frame: i32,
    capital: sim::Pos,
    ti: i32,
) -> Option<crate::recgame::Order> {
    use super::held_out::{PLACE_REACH, PLACE_SPACING};
    use crate::commands::Command;
    use crate::load::BASE_BUILDTYPES;
    use sim::ids::scale::{HALF_TILE, UNITS_PER_TILE};
    let mine: Vec<&sim::cities::building::Building> = s
        .buildings
        .iter()
        .filter(|b| b.owner == 0 && b.alive)
        .collect();
    let citizen = s
        .units
        .iter()
        .filter(|u| u.owner == 0 && u.alive() && u.inside.is_none() && u.inside_unit.is_none())
        .filter(|u| {
            u.ty.is_some_and(|t| s.tables.unit_types[t].type_index == crate::script::CITIZEN)
        })
        .map(|u| u.index)
        .max()?;
    let centre = |v: i32| v.div_euclid(UNITS_PER_TILE) * UNITS_PER_TILE + HALF_TILE;
    let (cx, cy) = (centre(capital.x), centre(capital.y));
    let mut sites: Vec<(i64, i32, i32)> = Vec::new();
    for j in -PLACE_REACH..=PLACE_REACH {
        for i in -PLACE_REACH..=PLACE_REACH {
            let (x, y) = (cx + i * UNITS_PER_TILE, cy + j * UNITS_PER_TILE);
            let d = i64::from(x - capital.x).pow(2) + i64::from(y - capital.y).pow(2);
            sites.push((d, y, x));
        }
    }
    sites.sort_unstable();
    let ty = (ti - BASE_BUILDTYPES) as usize;
    let at = sites
        .iter()
        .map(|&(_, y, x)| sim::Pos { x, y })
        .find(|&p| {
            mine.iter().all(|b| {
                (p.x - b.pos.x).abs().max((p.y - b.pos.y).abs()) >= PLACE_SPACING * UNITS_PER_TILE
            }) && s.blocked_site(Some(0), ty, p, None) == sim::cities::place::Blocked::Clear
        })?;
    Some((
        frame,
        0,
        vec![
            Command::Group {
                who: 0,
                objects: vec![citizen],
            },
            Command::Build {
                x: at.x,
                y: at.y,
                x2: at.x,
                y2: at.y,
                build: ti,
                queued: 2,
            },
        ],
    ))
}

/// **The nearest enemy city** to `from`: of the live cities whose owner
/// slot 0 is at war with (`LeaderData::is_enemy`), the least squared
/// distance from `from` to the city's position, the lower record on a tie.
pub(crate) fn nearest_enemy_city(s: &sim::Sim, from: sim::Pos) -> Option<sim::Pos> {
    s.cities
        .cities
        .iter()
        .enumerate()
        .filter(|(_, c)| c.alive && s.is_enemy(0, c.owner))
        .map(|(k, c)| {
            let d = i64::from(c.pos.x - from.x).pow(2) + i64::from(c.pos.y - from.y).pow(2);
            (d, k, c.pos)
        })
        .min()
        .map(|(_, _, p)| p)
}

/// **One round's war order** on the state its frame's packages land on:
/// [`soldiers`] grouped and attack-moved (`move_to`, `orders`
/// [`ATTACK_TO`], `queued` 2, `form` and `width` −1, as §9.1's move) on
/// the [`nearest_enemy_city`] to the soldiers' centre (the integer mean of
/// their positions). `None` when slot 0 has no soldier or no enemy city
/// stands: that round sends nothing.
pub(crate) fn war_order(s: &sim::Sim, frame: i32) -> Option<crate::recgame::Order> {
    use crate::commands::Command;
    let army = soldiers(s);
    if army.is_empty() {
        return None;
    }
    let n = army.len() as i64;
    let (sx, sy) = army.iter().fold((0i64, 0i64), |(x, y), &(_, p)| {
        (x + i64::from(p.x), y + i64::from(p.y))
    });
    let centre = sim::Pos {
        x: (sx / n) as i32,
        y: (sy / n) as i32,
    };
    let to = nearest_enemy_city(s, centre)?;
    Some((
        frame,
        0,
        vec![
            Command::Group {
                who: 0,
                objects: army.iter().map(|&(o, _)| o).collect(),
            },
            Command::MoveTo {
                to_x: to.x,
                to_y: to.y,
                set_angle: 0,
                angle: 0,
                orders: ATTACK_TO,
                queued: 2,
                form: -1,
                width: -1,
                disembark: 0,
            },
        ],
    ))
}

/// The war's rounds: `war.from` to `round_last / 600`.
pub(crate) fn war_rounds(war: War, round_last: i32) -> std::ops::RangeInclusive<i32> {
    war.from..=round_last / ROUND_EVERY
}

/// **What [`fought_walk`] read**: the file's orders, the march frames that
/// sent nothing, and the first frame our walk holds `Sim::game_over` on.
pub(crate) struct Fought {
    /// The building human's orders and the war's, by frame.
    pub orders: Vec<crate::recgame::Order>,
    /// The rounds' march frames on which no soldier or no enemy city stood.
    pub idle: Vec<i32>,
    /// The first frame the game is over on in our walk, if it ends.
    pub over: Option<i32>,
}

/// **The packages a fighting human issues** (item 5266): `b`'s
/// [`building_orders`] to `round_last`, and in each of [`war_rounds`] the
/// [`levy_orders`] our walk reads on `600 r + 12` and the [`war_order`] it
/// reads on `600 r +` [`FIGHT_AFTER`]. The walk is `checksum::playback`'s:
/// `rec`'s start, its frame-0 package, then each package pushed on its
/// frame and applied before the tick, so the state an order is read on is
/// the state the scored file's walk holds on that frame. Also returns the
/// rounds' marches' frames that sent nothing. `toggle` is the kinds'
/// ([`Toggle`], item 5272): [`Toggle::Once`] for item 5266's game and the
/// twenty-eighth's files, [`Toggle::Pair`] for the twenty-ninth's.
pub(crate) fn fought_orders(
    loaded: &crate::load::Loaded,
    rec: &crate::recgame::RecGame,
    b: &Builds,
    round_last: i32,
    war: War,
    toggle: Toggle,
) -> (Vec<crate::recgame::Order>, Vec<i32>) {
    let w = fought_walk(loaded, rec, b, round_last, war, toggle);
    (w.orders, w.idle)
}

/// [`fought_orders`]' walk, with where our game ends.
pub(crate) fn fought_walk(
    loaded: &crate::load::Loaded,
    rec: &crate::recgame::RecGame,
    b: &Builds,
    round_last: i32,
    war: War,
    toggle: Toggle,
) -> Fought {
    fought_walk_with(loaded, rec, b, round_last, war, toggle, |_, _| true)
}

/// [`fought_walk`], showing `each` the frame and the state ahead of that
/// frame's packages; the walk stops on the first `false`, and its orders
/// then end there, so a mint never stops one (item 5487).
pub(crate) fn fought_walk_with(
    loaded: &crate::load::Loaded,
    rec: &crate::recgame::RecGame,
    b: &Builds,
    round_last: i32,
    war: War,
    toggle: Toggle,
    each: impl FnMut(i32, &sim::Sim) -> bool,
) -> Fought {
    fought_walk_also(loaded, rec, b, round_last, war, toggle, each, |_, _| {
        Vec::new()
    })
}

/// [`fought_walk_with`], and `also`: the orders another rule reads on the
/// state ahead of a frame's packages, sent on that frame after the war's
/// (item 5522, [`super::held_orders`]).
#[allow(clippy::too_many_arguments)]
pub(crate) fn fought_walk_also(
    loaded: &crate::load::Loaded,
    rec: &crate::recgame::RecGame,
    b: &Builds,
    round_last: i32,
    war: War,
    toggle: Toggle,
    mut each: impl FnMut(i32, &sim::Sim) -> bool,
    mut also: impl FnMut(i32, &sim::Sim) -> Vec<crate::recgame::Order>,
) -> Fought {
    let base = building_orders_with(b, round_last, toggle);
    let rounds = war_rounds(war, round_last);
    let mut built = crate::checksum::playback::recording_start(loaded, rec);
    built.sim.trace.trace_phases = false;
    let mut head = rec.clone();
    head.packages.truncate(1);
    let mut stream = crate::input::Stream::pump(&head);
    let capital = built
        .sim
        .building_by_o(0, b.kinded.ordering.first.capital)
        .map(|k| built.sim.buildings[k].pos)
        .expect("slot 0's capital on the start");
    let art_of_war = built
        .type_index
        .iter()
        .position(|&ti| ti == crate::script::ART_OF_WAR)
        .expect("The Art of War's tree id");
    let last = ROUND_EVERY * rounds.end() + FIGHT_AFTER;
    let (mut out, mut idle) = (Vec::new(), Vec::new());
    let mut over = None;
    let mut next = 0;
    for frame in 0..=last {
        if over.is_none() && built.sim.game_over() {
            over = Some(frame);
        }
        if !each(frame, &built.sim) {
            return Fought {
                orders: out,
                idle,
                over,
            };
        }
        while next < base.len() && base[next].0 == frame {
            stream.push(&base[next]);
            out.push(base[next].clone());
            next += 1;
        }
        let (r, at) = (frame / ROUND_EVERY, frame % ROUND_EVERY);
        if rounds.contains(&r) && at == LEVY_AFTER[0] {
            let f = ROUND_EVERY * r;
            let levy = levy_orders(&built.sim, f, (r - 1) as usize, war.levy);
            let muster = levy
                .is_empty()
                .then(|| muster_order(&built.sim, f, capital, art_of_war))
                .flatten();
            for o in levy.into_iter().chain(muster) {
                stream.push(&o);
                out.push(o);
            }
        }
        if rounds.contains(&r) && at == FIGHT_AFTER {
            match war_order(&built.sim, frame) {
                Some(o) => {
                    stream.push(&o);
                    out.push(o);
                }
                None => idle.push(frame),
            }
        }
        for o in also(frame, &built.sim) {
            stream.push(&o);
            out.push(o);
        }
        stream.apply(frame, &mut built);
        built.sim.command().tick();
    }
    out.extend(base[next..].iter().cloned());
    Fought {
        orders: out,
        idle,
        over,
    }
}

/// **FNV-1a over the war orders' wire bytes**, frame by frame: the pin a
/// rule's output is held to without pasting its packages (item 5266; the
/// twenty-eighth's files, item 5256).
pub(crate) fn war_digest(orders: &[crate::recgame::Order]) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325;
    for (f, p, cmds) in orders {
        let mut bytes = f.to_le_bytes().to_vec();
        bytes.extend(p.to_le_bytes());
        bytes.extend(crate::commands::encode(cmds));
        for b in bytes {
            h = (h ^ u64::from(b)).wrapping_mul(0x100000001b3);
        }
    }
    h
}

/// **The fought game's take** (item 5266): run2470, row 6's file with the
/// war, to the original's 24,000th frame.
pub(crate) const FOUGHT_RUN: u32 = 2470;

/// **The fought game's score**, pinned as found on [`FOUGHT_RUN`] (item
/// 5266, 2026-12-15): **whole**, all twelve lines on all 24,001 states, the
/// game not over. Scored against row 6's twenty-seventh file (no war) the
/// same take parts builds and leaders on 12,013, units, guys and world on
/// 12,064, groups on 12,150, cities on 12,201, ammo on 13,258 and deaths on
/// 14,933: the agreement is the war's.
pub(crate) const FOUGHT_SCORE: Option<super::held_out::FirstScore> =
    Some(super::held_out::FirstScore {
        last: None,
        found: super::held_out::Score {
            states: 24001,
            agreed: [24001; 12],
            first: &[],
            over: None,
        },
        moved: None,
    });

/// The file's name under `~/ron-golden/recordings`.
pub(crate) const FOUGHT_FILE: &str = "item5266-row006-24000.rcx";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::diff::held_twenty_seventh::{
        TWENTY_SEVENTH_FRAMES, TWENTY_SEVENTH_HUMANS, TWENTY_SEVENTH_ROUND_LAST,
    };
    use std::path::PathBuf;

    fn home() -> PathBuf {
        PathBuf::from(std::env::var("HOME").unwrap_or_default())
    }

    /// Row 6's twenty-seventh file, whose header and frame-0 package the
    /// fought file keeps.
    fn row_6() -> Option<crate::recgame::RecGame> {
        let p = crate::testenv::experiment(
            &home().join("ron-golden/recordings"),
            "item5245-row006-24000.rcx",
        )?;
        Some(crate::recgame::read(&p.to_string_lossy()).expect("row 6's file"))
    }

    use super::war_digest as digest;

    /// **The rule's war on row 6, as our walk reads it** (item 5266):
    /// twenty rounds, [`war_rounds`] from the twentieth (12,000) to the
    /// thirty-ninth (23,400), each a levy and a march. Pinned by
    /// count, the rounds that sent nothing, and the orders' digest; the
    /// orders print with `RON_FOUGHT_PRINT=1`. The builds are row 6's
    /// twenty-seventh human, unchanged.
    const FOUGHT_WAR: (usize, &[i32], u64) = (
        65,
        &[
            12020, 12620, 13220, 13820, 14420, 20420, 21020, 21620, 22220, 22820, 23420,
        ],
        0x14fa4f4e7d8476d2,
    );

    /// The orders the war adds: those not the building human's.
    fn war_of(orders: &[crate::recgame::Order]) -> Vec<crate::recgame::Order> {
        let base = building_orders(&TWENTY_SEVENTH_HUMANS[0], TWENTY_SEVENTH_ROUND_LAST);
        orders
            .iter()
            .filter(|o| !base.contains(o))
            .cloned()
            .collect()
    }

    /// **A soldier is a land type with an attack, no worker and no exempt
    /// kind**: of row 6's start, the Citizens and the Scout are none.
    #[test]
    fn a_soldier_is_armed_on_land_and_no_worker() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let Some(rec) = row_6() else {
            eprintln!("skipping: no row 6 file");
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let built = crate::checksum::playback::recording_start(&loaded, &rec);
        let s = &built.sim;
        let start: Vec<(i32, bool)> = s
            .units
            .iter()
            .filter(|u| u.owner == 0 && u.alive())
            .filter_map(|u| u.ty)
            .map(|t| {
                let ty = &s.tables.unit_types[t];
                (ty.type_index, is_soldier(ty))
            })
            .collect();
        assert!(!start.is_empty(), "slot 0 holds units");
        for (ti, soldier) in &start {
            if *ti == crate::script::CITIZEN {
                assert!(!soldier, "a Citizen is no soldier");
            }
        }
        eprintln!("row 6's slot 0 on the start, (TypeIndex, soldier): {start:?}");
    }

    /// **The rule, walked, is pinned** ([`FOUGHT_WAR`]), and **the minted
    /// file carries it**: when `item5266-row006-24000.rcx` is on disk, its
    /// packages are row 6's frame-0 order, the fought orders and the
    /// closing package on 24,000. `RON_FOUGHT_OUT=<dir>` mints the file
    /// there, never over one.
    #[test]
    fn the_fought_human_s_war_on_row_6_is_the_walk_s() {
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let Some(mut rec) = row_6() else {
            eprintln!("skipping: no row 6 file");
            return;
        };
        let loaded = crate::load::load(&inst).unwrap();
        let built = crate::checksum::playback::recording_start(&loaded, &rec);
        assert_eq!(
            super::super::held_out::building_rule(&built, TWENTY_SEVENTH_ROUND_LAST),
            Ok(TWENTY_SEVENTH_HUMANS[0]),
            "row 6's human"
        );
        let (orders, idle) = fought_orders(
            &loaded,
            &rec,
            &TWENTY_SEVENTH_HUMANS[0],
            TWENTY_SEVENTH_ROUND_LAST,
            WAR_AT_HALF,
            Toggle::Once,
        );
        let war = war_of(&orders);
        let print = std::env::var("RON_FOUGHT_PRINT").is_ok_and(|v| v == "1");
        for (f, _, cmds) in &war {
            if print {
                eprintln!("WAR {f}: {cmds:?}");
                continue;
            }
            match cmds.as_slice() {
                [
                    crate::commands::Command::Group { objects, .. },
                    crate::commands::Command::MoveTo { to_x, to_y, .. },
                ] => eprintln!("MARCH {f}: {} soldiers to ({to_x}, {to_y})", objects.len()),
                [
                    crate::commands::Command::Group { objects, .. },
                    crate::commands::Command::QueueUp { unit, .. },
                ] => eprintln!("LEVY {f}: {objects:?} queues {unit}"),
                [
                    crate::commands::Command::Group { objects, .. },
                    crate::commands::Command::Build { x, y, build, .. },
                ] => eprintln!("MUSTER {f}: {objects:?} places {build} at ({x}, {y})"),
                other => eprintln!("WAR {f}: {other:?}"),
            }
        }
        eprintln!(
            "FOUGHT_WAR: ({}, &{idle:?}, {:#018x})",
            war.len(),
            digest(&war)
        );
        assert_eq!(
            (war.len(), idle.as_slice(), digest(&war)),
            FOUGHT_WAR,
            "the war our walk reads"
        );
        let mut built_only = orders.clone();
        built_only.retain(|o| !war.contains(o));
        assert_eq!(
            built_only,
            building_orders(&TWENTY_SEVENTH_HUMANS[0], TWENTY_SEVENTH_ROUND_LAST),
            "every other package is the twenty-seventh's"
        );
        let leader = crate::commands::decode(&rec.packages[0].data).expect("frame 0")[0].clone();
        let packages = crate::recgame::minted_packages(leader, &orders, TWENTY_SEVENTH_FRAMES)
            .expect("the orders mint");
        if let Some(out) = std::env::var_os("RON_FOUGHT_OUT") {
            rec.packages = packages.clone();
            let path = std::path::Path::new(&out).join(FOUGHT_FILE);
            let mut f = std::fs::File::create_new(&path).expect("an unused path");
            std::io::Write::write_all(&mut f, &crate::recgame::write_gz(&rec)).unwrap();
            eprintln!("wrote {}", path.display());
        }
        let Some(file) =
            crate::testenv::experiment(&home().join("ron-golden/recordings"), FOUGHT_FILE)
        else {
            eprintln!("skipping the file: no {FOUGHT_FILE}");
            return;
        };
        let minted = crate::recgame::read(&file.to_string_lossy()).expect("the fought file");
        let got: Vec<_> = minted
            .packages
            .iter()
            .map(|p| (p.frame, p.play, crate::commands::decode(&p.data).unwrap()))
            .collect();
        let want: Vec<_> = packages
            .iter()
            .map(|p| (p.frame, p.play, crate::commands::decode(&p.data).unwrap()))
            .collect();
        assert_eq!(got, want, "the fought file's packages");
        assert_eq!(
            (minted.options, minted.slots.len()),
            (rec.options, rec.slots.len()),
            "row 6's lobby"
        );
    }

    /// **The fought game scores as pinned**: the file against
    /// [`FOUGHT_RUN`]'s take, every state to its last, held by
    /// [`held_verdict`](super::super::held_out::held_verdict) against
    /// [`FOUGHT_SCORE`]. Untaken, it skips; taken with no pin, it is red
    /// and prints the score.
    #[test]
    fn the_fought_game_scores_as_pinned() {
        use super::super::held_out::{First, Score, held_verdict};
        let Some(inst) = crate::testenv::install() else {
            return;
        };
        let dir = home().join(format!("ron-golden/run{FOUGHT_RUN}"));
        let map = std::fs::read_dir(&dir).ok().and_then(|d| {
            d.filter_map(Result::ok).map(|e| e.path()).find(|p| {
                p.file_name()
                    .is_some_and(|n| n.to_string_lossy().starts_with("map-"))
            })
        });
        let take = map
            .as_ref()
            .and_then(|m| crate::testenv::experiment(m, "rontrace.log"));
        let rcx = crate::testenv::experiment(&home().join("ron-golden/recordings"), FOUGHT_FILE);
        let (Some(rcx), Some(take)) = (rcx, take) else {
            assert!(
                FOUGHT_SCORE.is_none(),
                "pinned, and the file or take is gone"
            );
            eprintln!("skipping: run{FOUGHT_RUN} or {FOUGHT_FILE} is not on disk");
            return;
        };
        let score = crate::checksum::playback::compare(inst.root(), &rcx, &take)
            .unwrap_or_else(|e| panic!("run{FOUGHT_RUN}: not scored: {e}"));
        let first: Vec<First> = crate::checksum::CHECKSUM_LINES
            .iter()
            .zip(&score.first)
            .filter_map(|(l, f)| f.map(|f| (l.0, f)))
            .collect();
        eprintln!(
            "FOUGHT run{FOUGHT_RUN}: states {} agreed {:?} first {first:?} over {:?}",
            score.states, score.agreed, score.over
        );
        for (line, d) in crate::checksum::CHECKSUM_LINES.iter().zip(&score.details) {
            if let Some(d) = d {
                eprintln!("  {}: {d}", line.0);
            }
        }
        let pin = FOUGHT_SCORE.expect("taken: pin FOUGHT_SCORE as found");
        let want: Score = pin.moved.unwrap_or(pin.found);
        let got = (score.states, score.agreed, first, score.over);
        let (fails, drift) = held_verdict(&want, &got);
        for d in &drift {
            eprintln!("FOUGHT DRIFT: {d} (printed, not held)");
        }
        assert!(fails.is_empty(), "{}; got {got:?}", fails.join("; "));
    }
}
