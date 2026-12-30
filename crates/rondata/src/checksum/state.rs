//! State checksums from the uncorrected walk (CHECKSUM §8 and §24).
use crate::TribeDef;
use crate::artdata::BuildLook;
use sim::checksum::Line;

#[cfg(test)]
pub(crate) fn build_pieces_with(
    sim: &sim::Sim,
    look: &crate::artdata::BuildLook,
    tribes: &[crate::TribeDef],
) -> std::collections::BTreeMap<usize, i32> {
    let pieces = build_pieces_vec(sim, look, tribes);
    pieces
        .into_iter()
        .enumerate()
        .filter(|&(_, piece)| piece != i32::MIN)
        .collect()
}

pub(crate) fn build_pieces_vec(
    sim: &sim::Sim,
    look: &crate::artdata::BuildLook,
    tribes: &[crate::TribeDef],
) -> Vec<i32> {
    // The piece [`crate::free::placed_buildings`] would give each live,
    // typed building of `sim.observe(None)`'s scene, read without building
    // the scene: the piece wants only the type, the founder's nation and
    // the age ([`sim::Sim::building_look`], which the scene's own fields
    // are read through). A building takes the first such piece in building
    // order under its `(owner, index)`, as the scene's `find` did. Item
    // 5204: the whole scene was a sixth of a held-out walk.
    let base = crate::load::BASE_BUILDTYPES;
    let mut out = vec![i32::MIN; sim.buildings.len()];
    // Dense per-player index map for non-negative building indices (typically
    // 2000..2300 / 3000..3300), avoiding per-tick HashMap/SipHash overhead.
    let mut slots: [Vec<i32>; 10] = Default::default();
    let mut fallback: Option<std::collections::HashMap<(u8, i16), i32>> = None;
    let mut untyped_alive = false;
    // `BuildLook::piece` by its own four inputs: a pure function of them,
    // asked once a key a state where it was asked once a building (the
    // buildings of one type, nation and age share it).
    let mut pieces: std::collections::BTreeMap<(i32, i32, i32, i32), i32> = Default::default();
    for (i, b) in sim.buildings.iter().enumerate() {
        if !b.alive {
            continue;
        }
        let Some(ty) = b.ty else {
            untyped_alive = true;
            continue;
        };
        let mut compute = || {
            let (tribe, age) = sim.building_look(i);
            let (style, backup) = tribes
                .get(tribe)
                .map_or((0, 0), |t| (t.build_continent, t.backup_build_continent));
            let key = (base + ty as i32, style, backup, age);
            let piece = *pieces
                .entry(key)
                .or_insert_with(|| look.piece(key.0, key.1, key.2, key.3));
            #[cfg(test)]
            assert_eq!(
                piece,
                look.piece(key.0, key.1, key.2, key.3),
                "build_pieces_vec: {key:?}"
            );
            piece
        };
        let piece = if (b.owner as usize) < slots.len() && b.index >= 0 && b.index < 8192 {
            let row = &mut slots[b.owner as usize];
            let oi = b.index as usize;
            if row.len() <= oi {
                row.resize(oi + 1, i32::MIN);
            }
            if row[oi] == i32::MIN {
                row[oi] = compute();
            }
            row[oi]
        } else {
            *fallback
                .get_or_insert_with(std::collections::HashMap::new)
                .entry((b.owner, b.index))
                .or_insert_with(compute)
        };
        out[i] = piece;
    }
    if untyped_alive {
        for (i, b) in sim.buildings.iter().enumerate() {
            if b.alive && b.ty.is_none() {
                let piece = if (b.owner as usize) < slots.len() && b.index >= 0 && b.index < 8192 {
                    slots[b.owner as usize]
                        .get(b.index as usize)
                        .copied()
                        .unwrap_or(i32::MIN)
                } else {
                    fallback
                        .as_ref()
                        .and_then(|m| m.get(&(b.owner, b.index)).copied())
                        .unwrap_or(i32::MIN)
                };
                out[i] = piece;
            }
        }
    }
    out
}

/// **What the three empty lines' walkers would find on our side**
/// (`docs/CHECKSUM.md` §8, item 4355): `[walls, shots in flight, death
/// objects]` at the moment the other lines are taken.
///
/// - Walls: `check_walls@00937360` walks each seated leader's objects
///   from `obj_base[2]` (the 3000 band) to its mark whose data
///   `flags & 1`; ours are the live [`sim::Building`]s at
///   `index >= WALL_BASE`.
/// - Ammo: `check_ammo@009374e0` walks the pool at `Objects +0x12c` whose
///   element's `flags & 3`; ours is [`sim::combat::CombatState`]'s
///   `projectiles`, whose every entry is in flight (a landing removes it).
/// - Deaths: `check_deaths@00936bb0` walks the 100 `DeathObj` slots at
///   `Objects +0x14c` whose first word is not 0; ours are the dead units'
///   [`sim::combat::Death`]s, each culled with its last live record — so
///   an empty list is no live record, and the count is units, not records.
pub(crate) fn held(sim: &sim::Sim) -> [usize; 3] {
    let walls = sim
        .buildings
        .iter()
        .filter(|b| b.alive && b.index >= sim::WALL_BASE)
        .count();
    [walls, sim.combat.projectiles.len(), sim.combat.deaths.len()]
}

/// Every available state line, in check_all order. Keep an unknown occupied
/// pool distinct from a known empty pool (whose Adler is one).
pub(crate) fn ranges(sim: &sim::Sim, look: &BuildLook, tribes: &[TribeDef]) -> [Option<Line>; 12] {
    let p = build_pieces_vec(sim, look, tribes);
    let piece = |b: usize| p.get(b).copied().filter(|&v| v != i32::MIN).unwrap_or(-1);
    let [walls, _, _] = held(sim);
    [
        Some(sim.checksum_units()),
        Some(sim.checksum_builds(&piece)),
        (walls == 0).then(Line::default),
        sim.checksum_ammo(),
        sim.checksum_deaths(),
        Some(sim.checksum_groups()),
        Some(sim.checksum_guys()),
        Some(sim.checksum_leaders()),
        Some(sim.checksum_cities()),
        Some(sim.checksum_items()),
        Some(sim.checksum_goods()),
        Some(sim.checksum_world()),
    ]
}

/// Every available state line's Adler-32 in `check_all` order, streamed
/// without allocating intermediate [`Line`]s or [`Range`]s.
pub(crate) fn adlers(sim: &sim::Sim, look: &BuildLook, tribes: &[TribeDef]) -> [Option<u32>; 12] {
    adlers_of(sim, look, tribes, 0xfff, |_| {})
}

/// Those of [`adlers`] that `want` holds the bit of, `mark` told each as it is done;
/// `None` for the rest. The units' and the guys' are one pass over the units, made
/// where either is wanted, and both the first's.
pub(crate) fn adlers_of(
    sim: &sim::Sim,
    look: &BuildLook,
    tribes: &[TribeDef],
    want: u16,
    mut mark: impl FnMut(usize),
) -> [Option<u32>; 12] {
    let mut out = [None; 12];
    if want & (1 | 1 << 6) != 0 {
        let (units, guys) = sim.checksum_units_and_guys_adler();
        (out[0], out[6]) = (Some(units), Some(guys));
        mark(0);
    }
    for i in (1..12).filter(|&i| i != 6 && want >> i & 1 != 0) {
        out[i] = match i {
            1 => {
                let p = build_pieces_vec(sim, look, tribes);
                let piece = |b: usize| p.get(b).copied().filter(|&v| v != i32::MIN);
                Some(sim.checksum_builds_adler(&|b| piece(b).unwrap_or(-1)))
            }
            2 => (held(sim)[0] == 0).then_some(1),
            3 => sim.checksum_ammo_adler(),
            4 => sim.checksum_deaths_adler(),
            5 => Some(sim.checksum_groups_adler()),
            7 => Some(sim.checksum_leaders_adler()),
            8 => Some(sim.checksum_cities_adler()),
            9 => Some(sim.checksum_items_adler()),
            10 => Some(sim.checksum_goods_adler()),
            _ => Some(sim.checksum_world_adler()),
        };
        mark(i);
    }
    out
}

/// Materialize one state line by `check_all` index (used only when explaining
/// a first mismatch on a capture).
pub(crate) fn line_at(
    sim: &sim::Sim,
    look: &BuildLook,
    tribes: &[TribeDef],
    index: usize,
) -> Option<Line> {
    match index {
        0 => Some(sim.checksum_units()),
        1 => {
            let p = build_pieces_vec(sim, look, tribes);
            let piece = |b: usize| p.get(b).copied().filter(|&v| v != i32::MIN).unwrap_or(-1);
            Some(sim.checksum_builds(&piece))
        }
        2 => (held(sim)[0] == 0).then(Line::default),
        3 => sim.checksum_ammo(),
        4 => sim.checksum_deaths(),
        5 => Some(sim.checksum_groups()),
        6 => Some(sim.checksum_guys()),
        7 => Some(sim.checksum_leaders()),
        8 => Some(sim.checksum_cities()),
        9 => Some(sim.checksum_items()),
        10 => Some(sim.checksum_goods()),
        11 => Some(sim.checksum_world()),
        _ => None,
    }
}
