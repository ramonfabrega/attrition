use super::*;

/// **The American Information lobby's aircraft and TOWs leave from their
/// rows** (item 3760, `docs/AI.md` §372.4): every round of who=1's Jet
/// Fighters (piece 245), Strategic Bomber (255) and TOW (91) that
/// run1439 prints from its first block over 4220..4292, beside its
/// figure's `GUY` pose on that block — `(piece, x, y, angle, sx, sy,
/// sz − z)` — is reproduced by one of the piece's rows, and each row of
/// the two aircraft reproduces at least one. Made to fail with the
/// rows removed: every one leaves from the figure's own point.
/// **The Attack Helicopter's rockets leave from its two pods** (item
/// 3804, `docs/GOLDEN.md` §152.3): run1469's `2/15` at (13560, 16056),
/// angle 0, releases node 0's round from (13488, 16015) on 627 and
/// node 1's from (13638, 16029) on 633, both 41 over its figure. Made
/// to fail with the rows removed: both leave from the figure's point.
#[test]
fn run1469_s_attack_helicopter_rockets_leave_from_its_pods() {
    let at = Pos::new(13560, 16056);
    for (node, start, want) in [(0, 0, (13488, 16015)), (1, 6, (13638, 16029))] {
        let p = launch_point(at, Angle(0), 261, crate::units::anim::ATTACK2, start, node);
        assert_eq!((p.x, p.y), want, "node {node}");
        assert_eq!(
            release_dz(261, crate::units::anim::ATTACK2, start, node),
            Some(41),
            "node {node}"
        );
    }
}

/// **The Attack Helicopter's pods turn with the figure** (item 4663,
/// `docs/COMBAT.md` §55.6): the original's `get_position` on run1579's
/// packet (`tools/recomp/sweep_keys.py`, `init_position` then every whole
/// degree), at headings item 3804's one-heading rows missed. The first is
/// row 133's: run1797's `1/14` faces 319° on 2546 and its node-0 rocket
/// leaves 82 west of the figure, where the old row gave 81. Made to fail
/// with the old rows, (−72,500, 41,500) and (78,500, 27,500): 201 and
/// 197 of the 361 headings.
#[test]
fn the_attack_helicopter_s_pods_agree_with_the_original_at_every_heading() {
    // `(node, the sweep's degree, x, y)`: the figure's whole degree is
    // the sweep's plus 180, as `Bay::point` turns it.
    for (node, deg, want) in [
        (0, 139, (-82, 16)),
        (0, 1, (71, 43)),
        (0, 200, (-53, -64)),
        (1, 4, (-79, 21)),
        (1, 139, (40, -72)),
        (1, 250, (52, 64)),
    ] {
        let b = bay(261, crate::units::anim::ATTACK2, 0, node).expect("piece 261's row");
        assert_eq!(b.offset((deg + 180) % 360), want, "node {node} at {deg}");
    }
}

/// **The Advanced Machine Gun's pair leaves from its muzzle** (item
/// 3813, `docs/GOLDEN.md` §152.7): run1473's `2/25` at (20520, 18360),
/// angle −449,576,960, looses frames 3 and 4 of `CHAR_ATTACK3` on 712
/// and 713 from (20432, 18244) and (20434, 18245), 98 and 99 over its
/// figure (`AMMO` `sz` 554 and 555 over the ground's 456). Made to fail
/// with the rows removed: both leave from the figure's point.
#[test]
fn run1473_s_advanced_machine_gun_pair_leaves_from_its_muzzle() {
    let (at, facing) = (Pos::new(20520, 18360), Angle(-449_576_960));
    for (start, want, dz) in [(3, (20432, 18244), 98), (4, (20434, 18245), 99)] {
        let p = launch_point(at, facing, 77, crate::units::anim::ATTACK3, start, 0);
        assert_eq!((p.x, p.y), want, "frame {start}");
        assert_eq!(
            release_dz(77, crate::units::anim::ATTACK3, start, 0),
            Some(dz),
            "frame {start}"
        );
    }
}

/// **Piece 77's rows agree with the original at every heading** (item
/// 3813): `get_position.py … sweep 77 0 <anim> <time>` on run1472's
/// packet, one file a row, `deg i x y z` at every whole degree 0..=360.
/// `$RON_BAY_SWEEPS_77` is the directory holding
/// `sweep-77-n0-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-11-03-item-3813/sweeps/`).
#[test]
fn the_original_s_release_agrees_at_every_heading_for_piece_77() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_77") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_77 (item 3813's oracle, run1472)");
        return;
    };
    let (mut rows, mut off) = (0, Vec::new());
    for &(_, a, t, b) in BAYS.iter().filter(|r| r.0 == 77) {
        let path = format!("{dir}/sweep-77-n0-a{a}-t{t}.txt");
        let table = std::fs::read_to_string(&path).expect("RON_BAY_SWEEPS_77");
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 31 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **Piece 384's bays agree with the original at every heading** (item
/// 4277, `docs/CLIENT_INPUT.md` §25): `get_position.py … sweep 384 0
/// <anim> <time>` on run1615b's packet, one file a row, `deg i x y z` at
/// every whole degree 0..=360. `$RON_BAY_SWEEPS_384` is the directory
/// holding `sweep-384-n0-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-11-15-item-4277/sweeps/`).
#[test]
fn the_original_s_release_agrees_at_every_heading_for_piece_384() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_384") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_384 (item 4277's oracle, run1615b)");
        return;
    };
    let (mut rows, mut off) = (0, Vec::new());
    for &(_, a, t, b) in BAYS.iter().filter(|r| r.0 == 384) {
        let path = format!("{dir}/sweep-384-n0-a{a}-t{t}.txt");
        let table = std::fs::read_to_string(&path).expect("RON_BAY_SWEEPS_384");
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 3 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **`MERCHANTDUTCH`'s bays agree with the original at every heading**
/// (item 4820, `docs/RECGAME.md` §14.3): the Armed Merchant's packed piece
/// 6348 (`sweep_keys.py` on run1854's packet, its three stored rows; run1579's
/// `init_position` gives the same sweeps byte for byte) and the family's
/// five others on run1579's packet, 6686 through [`SAME_AS`], one file a key.
/// `$RON_BAY_SWEEPS_6348` is the directory holding
/// `sweep-<piece>-n0-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-11-28-item-4820/sweeps/`).
#[test]
fn the_original_s_release_agrees_at_every_heading_for_merchantdutch() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_6348") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_6348 (item 4820's oracle, run1854)");
        return;
    };
    let keys: Vec<(i32, i8, u32)> = [6348, 6686]
        .iter()
        .flat_map(|&p| [(p, 11, 12), (p, 12, 9), (p, 13, 15)])
        .chain(
            [8460, 8798]
                .iter()
                .flat_map(|&p| [(p, 11, 1), (p, 12, 7), (p, 13, 4)]),
        )
        .chain(
            [10572, 10910]
                .iter()
                .flat_map(|&p| [(p, 11, 12), (p, 12, 14), (p, 13, 12)]),
        )
        .collect();
    let (mut rows, mut off) = (0, Vec::new());
    for &(p, a, t) in &keys {
        let b = bay(p, a, t, 0).unwrap_or_else(|| panic!("{p} a{a} t{t}: no row"));
        let path = format!("{dir}/sweep-{p}-n0-a{a}-t{t}.txt");
        let table = std::fs::read_to_string(&path).expect("RON_BAY_SWEEPS_6348");
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "{p} a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 18 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **The Mortar's bays agree with the original at every heading** (item
/// 4841, `docs/RECGAME.md` §7.1): piece 224's two keys that play,
/// `CHAR_ATTACK1` and `CHAR_ATTACK2` at frame 49 on node 0, swept on
/// run1579's packet after `init_position`. `$RON_BAY_SWEEPS_224` is the
/// directory holding `sweep-224-n0-a<anim>-t49.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-11-29-item-4841/sweeps/`).
#[test]
fn the_original_s_release_agrees_at_every_heading_for_the_mortar() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_224") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_224 (item 4841's oracle, run1579)");
        return;
    };
    let (mut rows, mut off) = (0, Vec::new());
    for a in [11, 12] {
        let b = bay(224, a, 49, 0).unwrap_or_else(|| panic!("224 a{a}: no row"));
        let path = format!("{dir}/sweep-224-n0-a{a}-t49.txt");
        let table = std::fs::read_to_string(&path).expect("RON_BAY_SWEEPS_224");
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 2 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **The 2017 sample's Mortar round of 17280 leaves the original's point**
/// (item 4841): `2/90` (`TypeIndex` 274, `MORTAR`, land) stands at
/// (14376, 39480) facing −216530944 and fires `CHAR_ATTACK2` at frame 49;
/// run1844's ammo record 3 on 17281 has `launch_x/y` (14363, 39450) and
/// `sz` 414 over the figure's 323. Seen red with no row: the round left
/// the figure's square.
#[test]
fn the_sample_s_mortar_round_leaves_piece_224_s_bay() {
    let p = launch_point(
        Pos::new(14376, 39480),
        Angle(-216_530_944),
        224,
        crate::units::anim::ATTACK2,
        49,
        0,
    );
    assert_eq!((p.x, p.y), (14363, 39450));
    assert_eq!(
        release_dz(224, crate::units::anim::ATTACK2, 49, 0),
        Some(91)
    );
}

/// **The Slingers' stones leave from piece 384's bays** (item 4277): the
/// three rounds two packets hold, each beside its unit's point and facing
/// on the frame it was loosed — run1615b's `0/8` (`CHAR_ATTACK2`, born
/// 6866) and `0/9` (`CHAR_ATTACK2`, born 6868) on the buildmasked file,
/// and run1603's `0/8` (`CHAR_ATTACK3`, born 6859) on the rallied one.
/// Seen red on the planar rows that stood in `MEASURED`: the first two
/// left from (3679, 31775) and (3391, 32213).
#[test]
fn the_slingers_stones_leave_from_piece_384_s_bays() {
    use crate::units::anim::{ATTACK2, ATTACK3};
    for (anim, t, at, facing, want) in [
        (ATTACK2, 22, (3720, 31656), -2_140_667_904, (3679, 31773)),
        (ATTACK2, 22, (3384, 32088), 1_889_337_344, (3389, 32212)),
        (ATTACK3, 16, (3720, 31656), -2_140_667_904, (3762, 31769)),
    ] {
        let p = launch_point(Pos::new(at.0, at.1), Angle(facing), 384, anim, t, 0);
        assert_eq!((p.x, p.y), want, "anim {anim} at {at:?} facing {facing}");
    }
}

/// **The two Fighter Bomber lines loose from their wings** (item 3829,
/// `docs/GOLDEN.md` §152.12): run1477's Fighter Bomber `0/15` (piece
/// 258) at (15096, 15672), angle 1,431,655,765, looses its pair of
/// block 822 from (15179, 15597) and (15074, 15782), 26 below its
/// figure; run1468's Jet Fighter Bomber `2/18` (piece 259) at (15864,
/// 16632), the same angle, looses block 801's from (15657, 16725) and
/// (15843, 16406), 71 and 70 below (parked 3816a). Made to fail with
/// the rows removed: every round leaves from the figure's point.
#[test]
fn the_fighter_bombers_rounds_leave_from_their_wings() {
    let facing = Angle(1_431_655_765);
    for (piece, at, node, want, dz) in [
        (258, (15096, 15672), 0, (15179, 15597), -26),
        (258, (15096, 15672), 1, (15074, 15782), -26),
        (259, (15864, 16632), 0, (15657, 16725), -71),
        (259, (15864, 16632), 1, (15843, 16406), -70),
    ] {
        let p = launch_point(
            Pos::new(at.0, at.1),
            facing,
            piece,
            crate::units::anim::ATTACK2,
            1,
            node,
        );
        assert_eq!((p.x, p.y), want, "piece {piece} node {node}");
        assert_eq!(
            release_dz(piece, crate::units::anim::ATTACK2, 1, node),
            Some(dz),
            "piece {piece} node {node}"
        );
    }
}

/// **Pieces 258 and 259 agree with the original at every heading**
/// (item 3829): `get_position.py … sweep <piece> <node> 12 <time>` on
/// run1472's packet, one file a node. `$RON_BAY_SWEEPS_3829` is the
/// directory, outside git
/// (`~/ron-data/lab-experiments/2026-11-04-item-3829/sweeps/`).
#[test]
fn the_original_s_release_agrees_at_every_heading_for_pieces_258_and_259() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_3829") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_3829 (item 3829's oracle, run1472)");
        return;
    };
    let (mut rows, mut off) = (0, Vec::new());
    for (piece, node, time) in [(258, 0, 1), (258, 1, 1), (259, 0, 9), (259, 1, 4)] {
        let b = bay(piece, crate::units::anim::ATTACK2, 1, node).expect("a row");
        let path = format!("{dir}/sweep-{piece}-n{node}-a12-t{time}.txt");
        let table = std::fs::read_to_string(&path).expect("RON_BAY_SWEEPS_3829");
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!("{piece} n{node} deg {}: {x},{y}", f[0]));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 4 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **The MG42's burst leaves from its muzzle** (item 3827,
/// `docs/GOLDEN.md` §152.11): run1477's `0/18` at (17400, 15672),
/// angle 593,756,160, looses frames 1, 3 and 5 of `CHAR_ATTACK2` on
/// the Anti-Tank Missile `1/22` from (17510, 15576), (17508, 15575)
/// and (17505, 15573), 88, 93 and 98 over its figure (`AMMO` `sz` 565,
/// 570 and 575 over the ground's 477; blocks 816, 818 and 820). Made to
/// fail with the rows removed: each leaves from the figure's point.
#[test]
fn run1477_s_mg42_burst_leaves_from_its_muzzle() {
    let (at, facing) = (Pos::new(17400, 15672), Angle(593_756_160));
    for (start, want, dz) in [
        (1, (17510, 15576), 88),
        (3, (17508, 15575), 93),
        (5, (17505, 15573), 98),
    ] {
        let p = launch_point(at, facing, 80, crate::units::anim::ATTACK2, start, 0);
        assert_eq!((p.x, p.y), want, "frame {start}");
        assert_eq!(
            release_dz(80, crate::units::anim::ATTACK2, start, 0),
            Some(dz),
            "frame {start}"
        );
    }
}

/// **Piece 80's rows agree with the original at every heading** (item
/// 3827, `docs/GOLDEN.md` §152.11): `get_position.py … sweep 80 0
/// <anim> <time>` on run1472's packet, as piece 77's.
/// `$RON_BAY_SWEEPS_80` is the directory holding
/// `sweep-80-n0-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-11-04-item-3827/sweeps/`).
#[test]
fn the_original_s_release_agrees_at_every_heading_for_piece_80() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_80") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_80 (item 3827's oracle, run1472)");
        return;
    };
    let (mut rows, mut off) = (0, Vec::new());
    for &(_, a, t, b) in BAYS.iter().filter(|r| r.0 == 80) {
        let path = format!("{dir}/sweep-80-n0-a{a}-t{t}.txt");
        let table = std::fs::read_to_string(&path).expect("RON_BAY_SWEEPS_80");
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 27 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **The Recoilless Guns loose from their muzzles** (item 3834,
/// `docs/GOLDEN.md` §152.13): run1479's `0/20` at (18312, 15672),
/// angle −181,600,256, looses frame 15 of `CHAR_ATTACK3` on 884 from
/// (18319, 15581, 586); `0/21` at (18168, 15528), −101,777,408, frame
/// 22 of `CHAR_ATTACK2` on 891 from (18179, 15450, 574); and `0/19` at
/// (18168, 15672), −87,359,488, the same frame on 892 from (18182,
/// 15594, 583) — 73, 77 and 77 over the ground's 513, 497 and 506
/// (`AMMO` blocks 885, 892 and 893, `GUY` angle and `cur_anim`). Made
/// to fail with the rows removed: each leaves from the figure's point.
#[test]
fn run1479_s_recoilless_rounds_leave_from_their_muzzles() {
    for (at, facing, anim, start, want, dz) in [
        (
            (18312, 15672),
            -181_600_256,
            crate::units::anim::ATTACK3,
            15,
            (18319, 15581),
            73,
        ),
        (
            (18168, 15528),
            -101_777_408,
            crate::units::anim::ATTACK2,
            22,
            (18179, 15450),
            77,
        ),
        (
            (18168, 15672),
            -87_359_488,
            crate::units::anim::ATTACK2,
            22,
            (18182, 15594),
            77,
        ),
    ] {
        let p = launch_point(Pos::new(at.0, at.1), Angle(facing), 94, anim, start, 0);
        assert_eq!((p.x, p.y), want, "{at:?}");
        assert_eq!(release_dz(94, anim, start, 0), Some(dz), "{at:?}");
    }
}

/// **Piece 94's rows agree with the original at every heading** (item
/// 3834, `docs/GOLDEN.md` §152.13): `get_position.py … sweep 94 0
/// <anim> <time>` on run1472's packet, as piece 80's.
/// `$RON_BAY_SWEEPS_94` is the directory holding
/// `sweep-94-n0-a<anim>-t<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-11-04-item-3834/sweeps/`).
#[test]
fn the_original_s_release_agrees_at_every_heading_for_piece_94() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_94") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_94 (item 3834's oracle, run1472)");
        return;
    };
    let (mut rows, mut off) = (0, Vec::new());
    for &(_, a, t, b) in BAYS.iter().filter(|r| r.0 == 94) {
        let path = format!("{dir}/sweep-94-n0-a{a}-t{t}.txt");
        let table = std::fs::read_to_string(&path).expect("RON_BAY_SWEEPS_94");
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 3 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

#[test]
fn run1439_s_aircraft_and_tow_rounds_leave_from_their_rows() {
    type Row = (i32, i32, i32, i32, i32, i32, i32);
    const M: &[Row] = &[
        (245, 4703, 30220, -1_327_890_432, 4889, 30343, -36),
        (245, 4315, 30372, -1_327_300_608, 4363, 30154, -36),
        (245, 4712, 30217, -1_327_759_360, 4898, 30340, -36),
        (245, 4287, 30382, -1_327_693_824, 4335, 30164, -36),
        (245, 1538, 30399, 891_563_984, 1368, 30254, -36),
        (245, 1971, 30487, 1_337_763_188, 1787, 30613, -36),
        (245, 1591, 30380, 891_563_984, 1421, 30235, -36),
        (255, 3717, 30596, -1_335_164_928, 3805, 30661, 0),
        (255, 3717, 30596, -1_335_164_928, 3732, 30489, 0),
        (255, 3642, 30626, -1_335_164_928, 3730, 30691, 0),
        (255, 3567, 30656, -1_335_230_464, 3582, 30549, 0),
        (255, 3492, 30686, -1_335_361_536, 3580, 30751, 0),
        (255, 3417, 30716, -1_335_492_608, 3432, 30609, 0),
        (255, 3267, 30777, -1_332_805_632, 3355, 30842, 0),
        (255, 3192, 30807, -1_331_232_768, 3207, 30700, 0),
        (255, 3117, 30836, -1_320_157_184, 3203, 30903, 0),
        (255, 3042, 30865, -1_320_157_184, 3059, 30758, 0),
        (255, 2967, 30894, -1_320_157_184, 3053, 30961, 0),
        (255, 2817, 30952, -1_320_157_184, 2834, 30845, 0),
        (91, 5832, 31320, -950_730_752, 5742, 31270, 147),
    ];
    let keys = |piece: i32| -> Vec<(i8, u32, i8)> {
        match piece {
            91 => vec![
                (crate::units::anim::ATTACK1, 17, 0),
                (crate::units::anim::ATTACK2, 7, 0),
                (crate::units::anim::ATTACK3, 13, 0),
            ],
            _ => vec![
                (crate::units::anim::ATTACK2, 1, 0),
                (crate::units::anim::ATTACK2, 1, 1),
            ],
        }
    };
    let mut hit = std::collections::BTreeSet::new();
    for &(piece, x, y, angle, sx, sy, dz) in M {
        let at = Pos::new(x, y);
        let fits: Vec<_> = keys(piece)
            .into_iter()
            .filter(|&(a, t, n)| {
                launch_point(at, Angle(angle), piece, a, t, n) == Pos::new(sx, sy)
                    && release_dz(piece, a, t, n) == Some(dz)
            })
            .collect();
        assert!(
            !fits.is_empty(),
            "piece {piece} at ({x}, {y}): no row lands ({sx}, {sy})"
        );
        hit.extend(fits.into_iter().map(|k| (piece, k)));
    }
    for piece in [245, 255] {
        for n in [0, 1] {
            assert!(
                hit.contains(&(piece, (crate::units::anim::ATTACK2, 1, n))),
                "piece {piece} node {n} reproduces none"
            );
        }
    }
}

/// **The Royal Atl-Atls throw from piece 36's bays** (item 3613): all
/// ten rounds run1266 and run1256b print from their first frame, each
/// beside its figure's `GUY` pose on the block before, reproduced at the
/// dump's `sx, sy` and `sz − z` by exactly one of the piece's three
/// attack keys (the dump does not print which the figure played).
/// **The Apedemak Archers loose from piece 126's bays** (item 3759):
/// the three rounds run1438 prints from their first frame, 675, each
/// beside its figure's `GUY` pose on the block before, reproduced at
/// the dump's `sx, sy` and `sz − z` by exactly one of the piece's three
/// attack keys, and the six rounds of block 801 in run1413 by the pose
/// that block prints. Made to fail with the rows out of `BAYS`: each
/// round leaves the figure's own square.
#[test]
fn run1438_s_apedemak_archers_leave_from_piece_126_s_bays() {
    // (x, y, facing, sx, sy, sz − z)
    let rows: [(i32, i32, i32, i32, i32, i32); 6] = [
        (16632, 15672, -205_914_112, 16634, 15605, 101), // 674 0/14
        (16776, 15672, -304_218_112, 16768, 15606, 101), // 674 0/15
        (16680, 15816, -208_207_872, 16682, 15749, 101), // 674 0/16
        (16632, 15672, -451_149_824, 16626, 15601, 153), // run1413 801 0/14
        (16776, 15672, -507_838_464, 16819, 15570, 116), // run1413 801 0/15
        (16680, 15816, -427_360_256, 16735, 15720, 116), // run1413 801 0/16
    ];
    for (x, y, facing, sx, sy, dz) in rows {
        let keys: Vec<i8> = [11, 12, 13]
            .into_iter()
            .filter(|&anim| {
                let at = launch_point(Pos::new(x, y), Angle(facing), 126, anim, 15, 0);
                (at.x, at.y) == (sx, sy) && release_dz(126, anim, 15, 0) == Some(dz)
            })
            .collect();
        assert_eq!(keys.len(), 1, "({x}, {y}) at {facing}: keys {keys:?}");
    }
}

/// **The Kushite Archers loose from piece 124's bays** (item 3785,
/// `docs/GOLDEN.md` §150.1): who=0's six rounds run1457 prints from
/// their first frame over 660..720, each beside its figure's `GUY` pose
/// on the frame before, reproduced at the dump's `sx, sy` and `sz − z`
/// by exactly one of the piece's three attack keys — `0/14`'s of 674
/// among them, which flies 14 frames from there and strikes the Phalanx
/// `1/19` on 687. Made to fail with the rows out of `BAYS`: each round
/// leaves the figure's own square.
#[test]
fn run1457_s_kushite_archers_leave_from_piece_124_s_bays() {
    // (x, y, facing, sx, sy, sz − z)
    let rows: [(i32, i32, i32, i32, i32, i32); 6] = [
        (15096, 15672, -311_230_464, 15167, 15587, 116), // 675 0/14
        (15240, 15672, -375_980_032, 15240, 15600, 153), // 675 0/15
        (15144, 15816, -301_793_280, 15153, 15745, 153), // 675 0/16
        (15096, 15672, -54_198_272, 15193, 15618, 116),  // 705 0/14
        (15240, 15672, -107_347_968, 15333, 15611, 116), // 705 0/15
        (15144, 15816, -66_125_824, 15160, 15751, 101),  // 705 0/16
    ];
    for (x, y, facing, sx, sy, dz) in rows {
        let keys: Vec<i8> = [11, 12, 13]
            .into_iter()
            .filter(|&anim| {
                let at = launch_point(Pos::new(x, y), Angle(facing), 124, anim, 15, 0);
                (at.x, at.y) == (sx, sy) && release_dz(124, anim, 15, 0) == Some(dz)
            })
            .collect();
        assert_eq!(keys.len(), 1, "({x}, {y}) at {facing}: keys {keys:?}");
    }
}

/// **The Royal Balamob Slingers loose from piece 39's bays** (item
/// 3785, `docs/GOLDEN.md` §150.1): who=0's six stones run1457 prints
/// from their first frame over 660..720, beside each figure's `GUY`
/// pose on the frame before, reproduced at the dump's `sx, sy` and `sz
/// − z` by exactly one of the piece's three attack keys. Made to fail
/// with the rows out of `BAYS`: each stone leaves the figure's own
/// square.
#[test]
fn run1457_s_royal_balamob_slingers_leave_from_piece_39_s_bays() {
    // (x, y, facing, sx, sy, sz − z)
    let rows: [(i32, i32, i32, i32, i32, i32); 6] = [
        (16776, 15672, -197_001_216, 16772, 15529, 172), // 682 0/19
        (16680, 15816, -96_468_992, 16698, 15674, 172),  // 682 0/20
        (16632, 15672, -74_973_184, 16652, 15534, 161),  // 683 0/18
        (16776, 15672, -185_794_560, 16772, 15529, 172), // 715 0/19
        (16632, 15672, -26_476_544, 16662, 15535, 161),  // 717 0/18
        (16680, 15816, -49_086_464, 16702, 15670, 148),  // 718 0/20
    ];
    for (x, y, facing, sx, sy, dz) in rows {
        let keys: Vec<(i8, u32)> = [(11, 18), (12, 19), (13, 21)]
            .into_iter()
            .filter(|&(anim, t)| {
                let at = launch_point(Pos::new(x, y), Angle(facing), 39, anim, t, 0);
                (at.x, at.y) == (sx, sy) && release_dz(39, anim, t, 0) == Some(dz)
            })
            .collect();
        assert_eq!(keys.len(), 1, "({x}, {y}) at {facing}: keys {keys:?}");
    }
}

/// **The Arquebusiers loose from piece 752's bays** (item 3781,
/// `docs/GOLDEN.md` §149.8): who=2's four rounds run1451 prints from
/// their first frame over 905..960, each beside its figure's `GUY` pose
/// on the frame before, reproduced at the dump's `sx, sy` and `sz − z`
/// by exactly one of the piece's three attack keys — `2/16`'s of 953
/// among them, which flies 2 frames from there and kills `1/22` on 954.
/// Made to fail with the rows out of `BAYS`: each round leaves the
/// figure's own square.
#[test]
fn run1451_s_arquebusiers_leave_from_piece_752_s_bays() {
    // (x, y, facing, sx, sy, sz − z)
    let rows: [(i32, i32, i32, i32, i32, i32); 4] = [
        (15576, 16776, 208_994_304, 15628, 16654, 164), // 908 2/16
        (15096, 17208, 369_426_432, 15193, 17104, 151), // 911 2/15
        (15096, 17208, 541_917_184, 15226, 17127, 181), // 936 2/15
        (15576, 16776, 523_567_104, 15694, 16697, 151), // 954 2/16
    ];
    for (x, y, facing, sx, sy, dz) in rows {
        let keys: Vec<(i8, u32)> = [(11, 6), (12, 25), (13, 23)]
            .into_iter()
            .filter(|&(anim, t)| {
                let at = launch_point(Pos::new(x, y), Angle(facing), 752, anim, t, 0);
                (at.x, at.y) == (sx, sy) && release_dz(752, anim, t, 0) == Some(dz)
            })
            .collect();
        assert_eq!(keys.len(), 1, "({x}, {y}) at {facing}: keys {keys:?}");
    }
}

/// **The Spanish Riflemen loose from piece 50's bays** (item 3705):
/// two rounds of each attack key run1368b prints from a shooter's
/// first frame, beside its figure's `GUY` pose on the block before,
/// reproduced at the dump's `sx, sy` and `sz − z` by exactly one of the
/// piece's three attack keys. Made to fail with the rows out of
/// `BAYS`: each round leaves the figure's own square.
#[test]
fn run1368b_s_spanish_riflemen_leave_from_piece_50_s_bays() {
    // (x, y, facing, sx, sy, sz − z)
    let rows: [(i32, i32, i32, i32, i32, i32); 6] = [
        (4344, 33768, -249_954_304, 4315, 33650, 168), // 3198 1/54
        (4392, 33912, -361_758_720, 4343, 33801, 168), // 3264 1/53
        (4392, 33912, -361_758_720, 4328, 33795, 122), // 3229 1/53
        (4344, 33768, -377_946_112, 4278, 33652, 122), // 3243 1/54
        (4392, 33912, -361_758_720, 4342, 33802, 167), // 3310 1/53
        (4776, 34200, -428_736_512, 4714, 34096, 167), // 3283 1/55
    ];
    for (x, y, facing, sx, sy, dz) in rows {
        let keys: Vec<(i8, u32)> = [(11, 10), (12, 15), (13, 16)]
            .into_iter()
            .filter(|&(anim, t)| {
                let at = launch_point(Pos::new(x, y), Angle(facing), 50, anim, t, 0);
                (at.x, at.y) == (sx, sy) && release_dz(50, anim, t, 0) == Some(dz)
            })
            .collect();
        assert_eq!(keys.len(), 1, "({x}, {y}) at {facing}: keys {keys:?}");
    }
}

#[test]
fn run1266_s_aztec_javelins_leave_from_the_royal_atl_atls_bays() {
    // (x, y, facing, sx, sy, sz − z)
    let rows: [(i32, i32, i32, i32, i32, i32); 10] = [
        (6312, 10008, -125173760, 6327, 9920, 182),
        (6504, 9864, 29687808, 6540, 9742, 168),
        (6648, 9912, -57475072, 6685, 9802, 186),
        (7512, 9960, -112590848, 7541, 9848, 186),
        (7464, 9768, -101777408, 7476, 9641, 168),
        (7800, 9960, -280952832, 7801, 9844, 186),
        (6312, 10008, 145489920, 6359, 9932, 182),
        (7032, 9288, 70647808, 7072, 9208, 182),
        (7080, 8664, 0, 7129, 8559, 186),
        (6744, 8568, 179109888, 6795, 8495, 182),
    ];
    for (x, y, facing, sx, sy, dz) in rows {
        let keys: Vec<i8> = [11, 12, 13]
            .into_iter()
            .filter(|&anim| {
                let at = launch_point(Pos::new(x, y), Angle(facing), 36, anim, 11, 0);
                (at.x, at.y) == (sx, sy) && release_dz(36, anim, 11, 0) == Some(dz)
            })
            .collect();
        assert_eq!(keys.len(), 1, "({x}, {y}) at {facing}: keys {keys:?}");
    }
}

/// **The Mongol Musketeers loose from piece 1105's bays** (item 3692):
/// the three rounds run1346c prints from a Musketeer's first frame, each
/// beside its figure's `GUY` pose on the block before, reproduced at the
/// dump's `sx, sy` and `sz − z` by exactly one of the piece's three
/// attack keys. Made to fail with the rows out of `BAYS`: each round
/// leaves the figure's own square.
#[test]
fn run1346c_s_mongol_musketeers_leave_from_piece_1105_s_bays() {
    // (x, y, facing, sx, sy, sz − z)
    let rows: [(i32, i32, i32, i32, i32, i32); 3] = [
        (6456, 28584, -1_454_309_376, 6312, 28659, 178), // 4844 1/19
        (6552, 28728, -1_424_556_032, 6415, 28769, 218), // 4854 1/21
        (6312, 28344, -1_432_485_888, 6176, 28387, 218), // 4863 1/28
    ];
    for (x, y, facing, sx, sy, dz) in rows {
        let keys: Vec<(i8, u32)> = [(11, 1), (12, 7), (13, 4)]
            .into_iter()
            .filter(|&(anim, t)| {
                let at = launch_point(Pos::new(x, y), Angle(facing), 1105, anim, t, 0);
                (at.x, at.y) == (sx, sy) && release_dz(1105, anim, t, 0) == Some(dz)
            })
            .collect();
        assert_eq!(keys.len(), 1, "({x}, {y}) at {facing}: keys {keys:?}");
    }
}

/// **The Mongols' Crossbowmen loose from piece 1178's bays** (item
/// 3712): run1386's three bolts at the human's `0/2004` on 3981, 3983
/// and 3989, one of each attack key, each beside its figure's `GUY`
/// pose on the block before, reproduced at the dump's `sx, sy` and `sz −
/// z`. Made to fail with the rows out of `BAYS`: each bolt leaves the
/// figure's own square.
#[test]
fn run1386_s_mongol_crossbowmen_leave_from_their_bays() {
    type Round = (i8, u32, i32, i32, i32, i32, i32, i32, i32);
    const R: &[Round] = &[
        // `1/43`, 3981.
        (
            crate::units::anim::ATTACK2,
            3,
            6120,
            11208,
            19,
            -325_976_064,
            6103,
            11142,
            159,
        ),
        // `1/44`, 3983.
        (
            crate::units::anim::ATTACK1,
            5,
            5976,
            11208,
            15,
            -289_800_192,
            5950,
            11124,
            188,
        ),
        // `1/45`, 3989.
        (
            crate::units::anim::ATTACK3,
            6,
            6264,
            11208,
            23,
            -360_448_000,
            6238,
            11133,
            191,
        ),
    ];
    for &(anim, t, gx, gy, gz, ga, sx, sy, sz) in R {
        let got = launch_point(Pos::new(gx, gy), Angle(ga), 1178, anim, t, 0);
        let z = gz + release_dz(1178, anim, t, 0).unwrap_or(0);
        assert_eq!((got.x, got.y, z), (sx, sy, sz), "anim {anim} t {t}");
    }
}

/// **The Main Battle Tank looses from piece 203's bay** (item 3743):
/// run1421's `1/55` round of 3514, `CHAR_ATTACK2` frame 23, the figure
/// at (5352, 30792) and −371654656 with `z` 515, prints (5166, 30496,
/// 553) on 3515. Made to fail with the rows out of `BAYS`: the round
/// leaves the figure's own square.
#[test]
fn run1421_s_egyptian_main_battle_tank_leaves_from_its_bay() {
    let got = launch_point(
        Pos::new(5352, 30792),
        Angle(-371_654_656),
        203,
        crate::units::anim::ATTACK2,
        23,
        0,
    );
    let z = 515 + release_dz(203, crate::units::anim::ATTACK2, 23, 0).unwrap_or(0);
    assert_eq!((got.x, got.y, z), (5166, 30496, 553));
}

/// **The Japanese Bazooka looses from piece 1145's bay** (item 3745):
/// run1424b's `1/52` round of 3842, `CHAR_ATTACK2` frame 7, the figure
/// at (5400, 30744) and −1433075712 with `z` 514, prints (5299, 30765,
/// 664). Made to fail with the rows out of `BAYS`: the round leaves
/// the figure's own square.
#[test]
fn run1424b_s_japanese_bazooka_leaves_from_its_bay() {
    let got = launch_point(
        Pos::new(5400, 30744),
        Angle(-1_433_075_712),
        1145,
        crate::units::anim::ATTACK2,
        7,
        0,
    );
    let z = 514 + release_dz(1145, crate::units::anim::ATTACK2, 7, 0).unwrap_or(0);
    assert_eq!((got.x, got.y, z), (5299, 30765, 664));
}

/// **The India Bazooka looses from piece 1849's bay** (item 4626,
/// `docs/RECGAME.md` §14.2): row 28's who=2 `2/34` round of 4026 at
/// `0/2000`, `CHAR_ATTACK2` frame 7, the figure at (12264, 12552) and
/// −619315200 with `z` 145, lands in run1820's ammo range on 4027 from
/// (12208, 12465, 296). Piece 89's row is a unit off in height (150) and
/// misses 132 of 361 headings. Made to fail with the rows out of `BAYS`:
/// the round leaves the figure's own square at 145.
#[test]
fn row_28_s_india_bazooka_leaves_from_its_bay() {
    let got = launch_point(
        Pos::new(12264, 12552),
        Angle(-619_315_200),
        1849,
        crate::units::anim::ATTACK2,
        7,
        0,
    );
    let z = 145 + release_dz(1849, crate::units::anim::ATTACK2, 7, 0).unwrap_or(0);
    assert_eq!((got.x, got.y, z), (12208, 12465, 296));
}

/// **The India Infantry looses from piece 1812's bay** (item 4630,
/// `docs/RECGAME.md` §14.2): row 28's who=2 `2/50` round of 4166,
/// `CHAR_ATTACK2` frame 4, the figure at (13032, 9000) and −1456144384
/// with `z` 24, lands in run1821's ammo range on 4167 from (12973, 9025,
/// 144). Made to fail with the rows out of `BAYS`: the round leaves the
/// figure's own square at 24.
#[test]
fn row_28_s_india_infantry_leaves_from_its_bay() {
    let got = launch_point(
        Pos::new(13032, 9000),
        Angle(-1_456_144_384),
        1812,
        crate::units::anim::ATTACK2,
        4,
        0,
    );
    let z = 24 + release_dz(1812, crate::units::anim::ATTACK2, 4, 0).unwrap_or(0);
    assert_eq!((got.x, got.y, z), (12973, 9025, 144));
}

/// **The Egyptian Infantry and Bazooka loose from pieces 52 and 89's
/// bays** (item 3747, `docs/AI.md` §371.1): run1426's `1/19` round of
/// 3723 and `1/54`'s of 3840, each from the figure's `GUY` pose on the
/// block before (3722, 3839) to the dump's `sx, sy, sz − z`, reproduced
/// by exactly one of the piece's attack keys. Made to fail with the
/// rows out of `BAYS`: each round leaves the figure's own square.
#[test]
fn run1426_s_egyptian_infantry_and_bazooka_leave_from_their_bays() {
    // (piece, x, y, facing, sx, sy, sz − z)
    let rows: [(i32, i32, i32, i32, i32, i32, i32); 2] = [
        (52, 6456, 31752, -544_014_336, 6417, 31701, 341 - 221), // 3723 1/19
        (89, 5880, 30648, -360_513_536, 5859, 30547, 612 - 462), // 3840 1/54
    ];
    for (piece, x, y, facing, sx, sy, dz) in rows {
        let attack: &[(i8, u32)] = if piece == 52 {
            &[(11, 12), (11, 13), (12, 4), (12, 14), (12, 24), (13, 12)]
        } else {
            &[(11, 17), (12, 7), (13, 13)]
        };
        let keys: Vec<(i8, u32)> = attack
            .iter()
            .copied()
            .filter(|&(anim, t)| {
                let at = launch_point(Pos::new(x, y), Angle(facing), piece, anim, t, 0);
                (at.x, at.y) == (sx, sy) && release_dz(piece, anim, t, 0) == Some(dz)
            })
            .collect();
        assert_eq!(
            keys.len(),
            1,
            "{piece} ({x}, {y}) at {facing}: keys {keys:?}"
        );
    }
}

/// **The Bantu Bazooka looses from piece 441's bay** (item 3748):
/// run1425's `1/86` round of about 4292, `CHAR_ATTACK1` frame 17, the
/// figure at (6648, 31224) and −1041694720 with `z` 267, prints
/// (6527, 31190, 394). Made to fail with the rows out of `BAYS`: the
/// round leaves the figure's own square.
#[test]
fn run1425_s_bantu_bazooka_leaves_from_its_bay() {
    let got = launch_point(
        Pos::new(6648, 31224),
        Angle(-1_041_694_720),
        441,
        crate::units::anim::ATTACK1,
        17,
        0,
    );
    let z = 267 + release_dz(441, crate::units::anim::ATTACK1, 17, 0).unwrap_or(0);
    assert_eq!((got.x, got.y, z), (6527, 31190, 394));
}

/// **The Japanese Infantry looses from piece 1108's bay** (item 3745):
/// run1403b's `1/18` rounds of 3157, `CHAR_ATTACK2` frame 14, the
/// figure at (4200, 34056) and −231997440 with `z` 489, print (4203,
/// 33991, 607) on 3158. Made to fail with the rows out of `BAYS`: the
/// round leaves the figure's own square.
#[test]
fn run1403b_s_japanese_infantry_leaves_from_its_bay() {
    let got = launch_point(
        Pos::new(4200, 34056),
        Angle(-231_997_440),
        1108,
        crate::units::anim::ATTACK2,
        14,
        0,
    );
    let z = 489 + release_dz(1108, crate::units::anim::ATTACK2, 14, 0).unwrap_or(0);
    assert_eq!((got.x, got.y, z), (4203, 33991, 607));
}

/// **The Egyptian Assault Infantry looses from piece 54's bay** (item
/// 3740): run1399b's `1/34` round of 3204, `CHAR_ATTACK1` frame 12, the
/// figure at (5640, 31800) and −1116995584 with `z` 364 on block 3204,
/// prints (5530, 31784, 533) on 3205. Made to fail with the rows out of
/// `BAYS`: the round leaves the figure's own square.
#[test]
fn run1399b_s_egyptian_assault_infantry_leaves_from_its_bay() {
    let got = launch_point(
        Pos::new(5640, 31800),
        Angle(-1_116_995_584),
        54,
        crate::units::anim::ATTACK1,
        12,
        0,
    );
    let z = 364 + release_dz(54, crate::units::anim::ATTACK1, 12, 0).unwrap_or(0);
    assert_eq!((got.x, got.y, z), (5530, 31784, 533));
}

/// **The Chinese Manchu Musketeers and Fusiliers loose from pieces 66
/// and 1142's bays** (item 3704): one round of each attack key run1350b
/// prints from a shooter's first frame, beside its figure's `GUY` pose
/// on the block before, reproduced at the dump's `sx, sy` and `sz − z`
/// by exactly one of the piece's three attack keys. Made to fail with
/// the rows out of `BAYS`: each round leaves the figure's own square.
#[test]
fn run1350b_s_chinese_musketeers_and_fusiliers_leave_from_their_bays() {
    // (piece, x, y, facing, sx, sy, sz − z)
    let rows: [(i32, i32, i32, i32, i32, i32, i32); 6] = [
        (66, 6216, 30360, -506_855_424, 6147, 30247, 214), // 3198 1/47
        (66, 5784, 31416, -655_032_320, 5661, 31322, 182), // 3244 1/35
        (66, 6216, 30840, -419_037_184, 6137, 30710, 178), // 3205 1/48
        (1142, 4872, 29208, -575_012_864, 4813, 29087, 112), // 3359 1/52
        (1142, 5112, 29112, -1_044_840_448, 4998, 29088, 117), // 3273 1/52
        (1142, 5976, 29784, -627_376_128, 5917, 29680, 111), // 3205 1/51
    ];
    for (piece, x, y, facing, sx, sy, dz) in rows {
        let attack: [(i8, u32); 3] = if piece == 66 {
            [(11, 1), (12, 7), (13, 4)]
        } else {
            [(11, 6), (12, 6), (13, 8)]
        };
        let keys: Vec<(i8, u32)> = attack
            .into_iter()
            .filter(|&(anim, t)| {
                let at = launch_point(Pos::new(x, y), Angle(facing), piece, anim, t, 0);
                (at.x, at.y) == (sx, sy) && release_dz(piece, anim, t, 0) == Some(dz)
            })
            .collect();
        assert_eq!(
            keys.len(),
            1,
            "{piece} ({x}, {y}) at {facing}: keys {keys:?}"
        );
    }
}

/// **The Mongol Archers and Javelineers loose from their bays** (item
/// 3579): run1222's three rounds at `0/8` over 9694..9706, each the
/// figure's `GUY` pose on the block before the round's first print, the
/// key this crate's release event names, and the dump's `sx, sy, sz − z`.
#[test]
fn run1222_s_mongol_rounds_leave_from_their_bays() {
    // (piece, anim, starttime, x, y, facing, sx, sy, sz − z)
    type Row = (i32, i8, u32, i32, i32, i32, i32, i32, i32);
    let rows: [Row; 3] = [
        (1177, 13, 15, 7128, 27240, -1_790_246_912, 7087, 27292, 164),
        (1177, 11, 12, 6840, 27240, -1_755_316_224, 6795, 27316, 163),
        (1089, 12, 6, 7272, 27912, -1_382_547_456, 7227, 27933, 170),
    ];
    for (piece, anim, start, x, y, facing, sx, sy, dz) in rows {
        let at = launch_point(Pos::new(x, y), Angle(facing), piece, anim, start, 0);
        assert_eq!((at.x, at.y), (sx, sy), "{piece} ({anim}, {start})");
        assert_eq!(
            release_dz(piece, anim, start, 0),
            Some(dz),
            "{piece} ({anim}, {start})"
        );
    }
}

/// **The Persian Javelineers throw from piece 1793's bay** (item 3663):
/// run1318b's `1/312` at the Citizen `0/12` on 10931, the figure at
/// (5064, 31368, 499) facing −2023817216 (its `GUY` record on 10930)
/// and the round at (5054, 31417, 669). Made to fail with the rows out of `BAYS`: the javelin
/// leaves the figure's own square, as ours did.
#[test]
fn run1318b_s_persian_javelin_leaves_from_piece_1793_s_bay() {
    let at = launch_point(
        Pos::new(5064, 31368),
        Angle(-2_023_817_216),
        1793,
        crate::units::anim::ATTACK2,
        6,
        0,
    );
    assert_eq!((at.x, at.y), (5054, 31417));
    assert_eq!(
        release_dz(1793, crate::units::anim::ATTACK2, 6, 0),
        Some(170)
    );
}

/// **The Persian Archers loose from piece 1881's bays** (item 3663):
/// run1318b's three arrows at the Citizen `0/11` over 10980..10989, each
/// the figure's `GUY` pose on the block before the round's first print
/// and the dump's `sx, sy, sz − z`. Made to fail with the rows out of
/// `BAYS`: the arrows leave the figure's own square, as ours did.
#[test]
fn run1318b_s_persian_arrows_leave_from_piece_1881_s_bays() {
    // (anim, starttime, x, y, facing, sx, sy, sz − z)
    type Row = (i8, u32, i32, i32, i32, i32, i32, i32);
    let rows: [Row; 3] = [
        (11, 12, 5592, 30984, -534_249_472, 5528, 30923, 163),
        (12, 9, 5544, 31368, -455_737_344, 5490, 31300, 164),
        (12, 9, 6024, 30840, -733_413_376, 5947, 30799, 164),
    ];
    for (anim, start, x, y, facing, sx, sy, dz) in rows {
        let at = launch_point(Pos::new(x, y), Angle(facing), 1881, anim, start, 0);
        assert_eq!((at.x, at.y), (sx, sy), "({x}, {y}) ({anim}, {start})");
        assert_eq!(release_dz(1881, anim, start, 0), Some(dz));
    }
}

/// **The Anusiya and the Persian Catapult loose from their bays** (item
/// 3663): run1327b's rounds at `0/2000`, each the figure's `GUY` pose
/// on the block before the round's first print and the dump's `sx, sy,
/// sz − z`. Made to fail with the rows out of `BAYS`.
#[test]
fn run1327b_s_anusiya_and_catapult_rounds_leave_from_their_bays() {
    // (piece, anim, starttime, x, y, facing, sx, sy, sz − z)
    type Row = (i32, i8, u32, i32, i32, i32, i32, i32, i32);
    let rows: [Row; 3] = [
        (113, 12, 14, 3912, 31080, -839_254_016, 3821, 31024, 178),
        (113, 12, 14, 3384, 31560, -194_248_704, 3378, 31453, 178),
        (1975, 12, 12, 6264, 32904, -667_811_840, 6291, 32922, 245),
    ];
    for (piece, anim, start, x, y, facing, sx, sy, dz) in rows {
        let at = launch_point(Pos::new(x, y), Angle(facing), piece, anim, start, 0);
        assert_eq!((at.x, at.y), (sx, sy), "{piece} ({x}, {y})");
        assert_eq!(release_dz(piece, anim, start, 0), Some(dz), "{piece}");
    }
}

/// **The Greek Archers' arrows leave from piece 121's bays** (item
/// 3574): run1217b's fifteen distinct `AMMO` poses over 7692..7848, each the
/// figure on its unit's own square at the `GUY` record's angle, the
/// key this crate's release event names, and `sx, sy` the dump's own.
#[test]
fn run1217b_s_greek_arrows_leave_from_the_archer_s_bays() {
    let rows: [(i8, u32, i32, i32, i32, i32, i32); 15] = [
        (12, 9, 8232, 8856, -229_310_464, 8203, 8774),
        (12, 9, 8040, 9144, -100_663_296, 8029, 9058),
        (12, 9, 8232, 8856, -243_597_312, 8201, 8775),
        (12, 9, 8040, 9144, 7_995_392, 8040, 9057),
        (12, 9, 7752, 9048, 115_474_432, 7764, 8962),
        (12, 9, 7752, 9048, 107_675_648, 7764, 8962),
        (12, 9, 8232, 8856, -60_686_336, 8224, 8770),
        (11, 12, 8328, 8712, -305_201_152, 8287, 8634),
        (11, 12, 8232, 8856, -68_419_584, 8220, 8769),
        (11, 12, 8040, 9144, 7_995_392, 8039, 9056),
        (13, 15, 8088, 9384, -104_660_992, 8087, 9317),
        (13, 15, 8424, 9240, -250_740_736, 8410, 9175),
        (13, 15, 7752, 9048, 20_709_376, 7762, 8982),
        (13, 15, 7752, 9048, 115_474_432, 7770, 8984),
        (13, 15, 8232, 8856, -68_419_584, 8233, 8789),
    ];
    for (anim, start, x, y, facing, sx, sy) in rows {
        let at = launch_point(Pos::new(x, y), Angle(facing), 121, anim, start, 0);
        assert_eq!((at.x, at.y), (sx, sy), "({anim}, {start}) at {facing}");
    }
    assert_eq!(release_dz(121, 12, 9, 0), Some(164));
    assert_eq!(release_dz(121, 11, 12, 0), Some(163));
}

/// **The Japanese Bowmen loose from piece 1176's bays** (item 3610):
/// every Bowmen round run1264 and run1252b print, the first print beside
/// the figure's `GUY` record on the block before — `x, y`, its angle,
/// and the dump's `sx, sy` and `sz − z` — each reproduced exactly by
/// one of the piece's three keys at the figure's own square.
#[test]
fn run1264_s_japanese_arrows_leave_from_the_bowmen_s_bays() {
    // (x, y, facing, sx, sy, sz − z)
    let rows: [(i32, i32, i32, i32, i32, i32); 17] = [
        (7608, 5784, -768_344_064, 7529, 5749, 160),
        (7080, 5544, -671_481_856, 7008, 5499, 160),
        (6936, 5688, -552_271_872, 6896, 5636, 161),
        (7080, 5544, -802_357_248, 7002, 5511, 160),
        (6936, 5688, -689_635_328, 6886, 5647, 161),
        (7368, 5256, -1_045_495_808, 7303, 5246, 161),
        (6936, 5688, -837_615_616, 6854, 5660, 160),
        (7080, 5544, -913_113_088, 6995, 5527, 160),
        (7080, 5544, -769_720_320, 7025, 5508, 161),
        (6456, 5400, -579_403_776, 6414, 5351, 161),
        (7080, 5544, -801_374_208, 7002, 5511, 160),
        (6456, 5400, -837_484_544, 6376, 5371, 160),
        (7560, 6216, -1_455_685_632, 7488, 6261, 160),
        (7128, 5784, 2_102_591_488, 7133, 5869, 160),
        (6888, 5688, 1_901_068_288, 6920, 5768, 160),
        (7560, 6216, 1_861_091_328, 7595, 6293, 160),
        (6888, 5688, 1_624_899_584, 6948, 5748, 160),
    ];
    let keys = [
        (crate::units::anim::ATTACK1, 12),
        (crate::units::anim::ATTACK2, 9),
        (crate::units::anim::ATTACK3, 15),
    ];
    for (x, y, facing, sx, sy, dz) in rows {
        let hit = keys.iter().find(|&&(a, t)| {
            let at = launch_point(Pos::new(x, y), Angle(facing), 1176, a, t, 0);
            (at.x, at.y) == (sx, sy) && release_dz(1176, a, t, 0) == Some(dz)
        });
        assert!(
            hit.is_some(),
            "({x}, {y}) at {facing}: no key reaches ({sx}, {sy}, {dz})"
        );
    }
}

/// **The Korean stone and the Hwarang's arrow leave from pieces 1088's
/// and 130's bays** (item 3578): run1221's two `AMMO` records on block
/// 4287 — the Slingers `1/29`'s stone at the Citizen `0/13`, thrown on
/// 4286 on `CHAR_ATTACK3` at 16, and the Hwarang `1/44`'s arrow at the
/// same Citizen, loosed on 4279 on `CHAR_ATTACK1` at 22 — each figure on
/// its unit's own square at its facing, `sx, sy` the dump's own; the
/// heights are the packet sweep's `z` (the dump's `sz` 264 and 193).
#[test]
fn run1221_s_korean_stone_and_arrow_leave_from_their_bays() {
    let stone = launch_point(
        Pos::new(6600, 9768),
        Angle(-124_059_648),
        1088,
        crate::units::anim::ATTACK3,
        16,
        0,
    );
    assert_eq!((stone.x, stone.y), (6541, 9663));
    assert_eq!(
        release_dz(1088, crate::units::anim::ATTACK3, 16, 0),
        Some(176)
    );
    let arrow = launch_point(
        Pos::new(6072, 10728),
        Angle(163_053_568),
        130,
        crate::units::anim::ATTACK1,
        22,
        0,
    );
    assert_eq!((arrow.x, arrow.y), (6085, 10656));
    assert_eq!(
        release_dz(130, crate::units::anim::ATTACK1, 22, 0),
        Some(167)
    );
}

/// **The Elite Hwarang's arrows leave from piece 131's bays** (item
/// 3609): run1263's three `AMMO` records on block 8362, each the
/// figure's pose on its release frame (`1/327` on 8354, `1/325` on
/// 8355, `1/135` on 8361), the key this crate's release event names,
/// the dump's `sx, sy`, and the sweep's `z`.
#[test]
fn run1263_s_elite_hwarang_arrows_leave_from_piece_131_s_bays() {
    // (anim, starttime, x, y, facing, sx, sy, dz)
    type Row = (i8, u32, i32, i32, i32, i32, i32, i32);
    let rows: [Row; 3] = [
        (13, 10, 9720, 30600, -665_780_224, 9675, 30558, 182),
        (13, 24, 9384, 31224, -397_213_696, 9356, 31175, 181),
        (12, 4, 9432, 28584, -1_585_250_304, 9389, 28645, 138),
    ];
    for (anim, start, x, y, facing, sx, sy, dz) in rows {
        let at = launch_point(Pos::new(x, y), Angle(facing), 131, anim, start, 0);
        assert_eq!((at.x, at.y), (sx, sy), "131 ({anim}, {start})");
        assert_eq!(
            release_dz(131, anim, start, 0),
            Some(dz),
            "131 ({anim}, {start})"
        );
    }
}

/// **The Gun Mahout's round leaves from piece 213's howdah** (item
/// 3713, `docs/AI.md` §358.4): run1387's `AMMO` record of `1/99`'s
/// round on 4907, fired on the move (`CHAR_ATTACKWALK`, frame 14) from
/// the figure's pose on that block, (6921, 8712) at 197197824 and a
/// guy `z` of 273; theirs' round leaves (6929, 8608, 699).
#[test]
fn run1387_s_gun_mahout_round_leaves_from_piece_213_s_howdah() {
    let at = launch_point(
        Pos::new(6921, 8712),
        Angle(197_197_824),
        213,
        crate::units::anim::ATTACKWALK,
        14,
        0,
    );
    assert_eq!((at.x, at.y), (6929, 8608), "1/99's round on 4907");
    assert_eq!(
        release_dz(213, crate::units::anim::ATTACKWALK, 14, 0),
        Some(699 - 273)
    );
}

/// **The Lakota's Arquebusiers and Bombard leave from pieces 1456's and
/// 1625's bays** (item 3645, `docs/AI.md` §336): run1289b's `AMMO`
/// records beside each shooter's pose on the block before — the
/// Arquebusiers `1/39`'s round on 4217, which one of 1456's three keys
/// reproduces (the dump does not print the figure's anim), and the
/// Bombard `1/58`'s on 4303, `CHAR_ATTACK2` at frame 9. 1456's rows are
/// piece 48's to the digit: the same model.
#[test]
fn run1289b_s_lakota_arquebusiers_and_bombard_leave_from_their_bays() {
    let keys = [(11, 6), (12, 25), (13, 23)];
    let fits: Vec<_> = keys
        .iter()
        .filter(|&&(anim, start)| {
            let at = launch_point(
                Pos::new(8520, 27864),
                Angle(-1_529_217_024),
                1456,
                anim,
                start,
                0,
            );
            (at.x, at.y) == (8395, 27931)
        })
        .collect();
    assert_eq!(fits, [&(11, 6)], "1/39's round on 4217");
    for (anim, start) in keys {
        assert_eq!(bay(1456, anim, start, 0), bay(48, anim, start, 0));
    }
    let ball = launch_point(
        Pos::new(9000, 27144),
        Angle(-1_623_785_472),
        1625,
        crate::units::anim::ATTACK2,
        9,
        0,
    );
    assert_eq!((ball.x, ball.y), (8898, 27250), "1/58's round on 4303");
    assert_eq!(
        release_dz(1625, crate::units::anim::ATTACK2, 9, 0),
        Some(104)
    );
}

/// **The Iroquois Musketeers leave from piece 1457's bays** (item 3655,
/// `docs/AI.md` §337): run1320's `1/75` on block 5067, the figure at
/// (7512, 8664, 298) and angle 426639360 on 5066, its round at
/// (7614, 8539, 476) — `CHAR_ATTACK3`'s row, and no other key's.
/// Made to fail with the rows out of `BAYS`: the round leaves the
/// figure's own point at `z` 298.
#[test]
fn run1320_s_iroquois_musketeer_leaves_from_piece_1457_s_bay() {
    let keys = [(11, 1), (12, 7), (13, 4)];
    let fits: Vec<_> = keys
        .iter()
        .filter(|&&(anim, start)| {
            let at = launch_point(
                Pos::new(7512, 8664),
                Angle(426_639_360),
                1457,
                anim,
                start,
                0,
            );
            (at.x, at.y) == (7614, 8539)
        })
        .collect();
    assert_eq!(fits, [&(13, 4)], "1/75's round on 5067");
    assert_eq!(298 + release_dz(1457, 13, 4, 0).unwrap(), 476);
}

/// **The Inca Musketeers leave from piece 753's bays** (item 3659,
/// `docs/AI.md` §339): run1323's `1/25` on block 3053, the figure at
/// (7752, 30840, 640) and angle 67698688 on 3052, its round at
/// (7795, 30717, 838) — `CHAR_ATTACK1`'s row, and no other key's.
/// Made to fail with the rows out of `BAYS`: the round leaves the
/// figure's own point at `z` 640.
#[test]
fn run1323_s_inca_musketeer_leaves_from_piece_753_s_bay() {
    let keys = [(11, 1), (12, 7), (13, 4)];
    let fits: Vec<_> = keys
        .iter()
        .filter(|&&(anim, start)| {
            let at = launch_point(
                Pos::new(7752, 30840),
                Angle(67_698_688),
                753,
                anim,
                start,
                0,
            );
            (at.x, at.y) == (7795, 30717)
        })
        .collect();
    assert_eq!(fits, [&(11, 1)], "1/25's round on 3053");
    assert_eq!(640 + release_dz(753, 11, 1, 0).unwrap(), 838);
}

/// **The Inca Fusiliers leave from piece 790's bays** (item 3659,
/// `docs/AI.md` §339): run1323c's `1/44` on block 3815, the figure at
/// (8136, 31080, 662) and angle −733020160 on 3814, its round at the
/// capital from (8048, 31009, 772) — `CHAR_ATTACK1`'s row, and no
/// other key's.
#[test]
fn run1323c_s_inca_fusilier_leaves_from_piece_790_s_bay() {
    let keys = [(11, 6), (12, 6), (13, 8)];
    let fits: Vec<_> = keys
        .iter()
        .filter(|&&(anim, start)| {
            let at = launch_point(
                Pos::new(8136, 31080),
                Angle(-733_020_160),
                790,
                anim,
                start,
                0,
            );
            (at.x, at.y) == (8048, 31009)
        })
        .collect();
    assert_eq!(fits, [&(11, 6)], "1/44's round on 3815");
    assert_eq!(662 + release_dz(790, 11, 6, 0).unwrap(), 772);
}

/// **The Persians' Assault Infantry, piece 1814, leaves from its own
/// bays** (item 4159's fourth residue): no packet on disk had built the
/// piece, so `GraphicPieces::init_position@00901820` was run for its
/// eight `RELEASEEVENT`s under unicorn on run1579's packet, which holds
/// every unit piece's `RData` (the same call reproduces piece 54's,
/// 1462's and 1809's stored rows bit for bit), and `get_position`
/// swept each key. These are four of each sweep's 361 headings,
/// `(deg, x, y, z)`; the whole sweeps are
/// [`the_original_s_release_agrees_at_every_heading_for_item_4159r4`]'s.
/// Made to fail with the rows out of `BAYS`: the round leaves the
/// figure's own square.
#[test]
fn the_persian_assault_infantry_leaves_from_piece_1814_s_bays() {
    use crate::units::anim::{ATTACK1, ATTACK2, ATTACK3};
    type Key = (i8, u32, [(i64, i64, i64, i32); 4]);
    let sweeps: [Key; 7] = [
        (
            ATTACK1,
            12,
            [
                (0, -23, 87, 167),
                (97, -83, -34, 167),
                (211, 65, -62, 167),
                (305, 57, 69, 167),
            ],
        ),
        (
            ATTACK1,
            13,
            [
                (0, -20, 82, 170),
                (97, -78, -30, 170),
                (211, 60, -59, 170),
                (305, 55, 64, 170),
            ],
        ),
        (
            ATTACK2,
            4,
            [
                (0, -9, 64, 120),
                (97, -62, -17, 120),
                (211, 41, -50, 120),
                (305, 47, 44, 120),
            ],
        ),
        (
            ATTACK2,
            14,
            [
                (0, -25, 60, 118),
                (97, -56, -33, 118),
                (211, 53, -38, 118),
                (305, 34, 55, 118),
            ],
        ),
        (
            ATTACK2,
            24,
            [
                (0, -21, 62, 121),
                (97, -59, -28, 121),
                (211, 50, -42, 121),
                (305, 39, 53, 121),
            ],
        ),
        (
            ATTACK3,
            12,
            [
                (0, -31, 138, 107),
                (97, -133, -48, 107),
                (211, 98, -102, 107),
                (305, 95, 105, 107),
            ],
        ),
        (
            ATTACK3,
            17,
            [
                (0, -40, 125, 115),
                (97, -119, -55, 115),
                (211, 98, -86, 115),
                (305, 79, 104, 115),
            ],
        ),
    ];
    for (anim, start, points) in sweeps {
        let b = bay(1814, anim, start, 0).unwrap_or_else(|| panic!("piece 1814 a{anim} t{start}"));
        for (deg, x, y, z) in points {
            assert_eq!(
                b.offset((deg + 180) % 360),
                (x, y),
                "a{anim} t{start} at {deg}°"
            );
            assert_eq!(b.dz, z, "a{anim} t{start}");
        }
    }
}

/// **The three other pieces run1075 launched from the figure's square
/// leave from their own bays** (item 4159's fourth residue): the
/// Advanced Machine Gun and the Anti-Tank Missile in the India art
/// style (pieces 1837 and 1851) and the default Flamethrower (81), by
/// piece 1814's way on run1579's packet. Four headings `(deg, x, y, z)`
/// of three keys each; the whole sweeps are
/// [`the_original_s_release_agrees_at_every_heading_for_item_4159r4`]'s.
/// Made to fail with the rows out of `BAYS`.
#[test]
fn the_india_machine_gun_missile_and_the_flamethrower_leave_from_their_bays() {
    use crate::units::anim::{ATTACK1, ATTACK2, ATTACK3};
    type Key = (i32, i8, u32, [(i64, i64, i64, i32); 4]);
    let sweeps: [Key; 9] = [
        (
            1837,
            ATTACK1,
            3,
            [
                (0, 7, 147, 93),
                (97, -147, -10, 93),
                (211, 69, -130, 93),
                (305, 124, 78, 93),
            ],
        ),
        (
            1837,
            ATTACK2,
            8,
            [
                (0, 7, 145, 103),
                (97, -144, -10, 103),
                (211, 68, -128, 103),
                (305, 123, 77, 103),
            ],
        ),
        (
            1837,
            ATTACK3,
            42,
            [
                (0, 0, 145, 88),
                (97, -144, -17, 88),
                (211, 74, -124, 88),
                (305, 119, 83, 88),
            ],
        ),
        (
            1851,
            ATTACK1,
            17,
            [
                (0, -28, 97, 125),
                (97, -93, -39, 125),
                (211, 74, -69, 125),
                (305, 63, 78, 125),
            ],
        ),
        (
            1851,
            ATTACK2,
            7,
            [
                (0, -29, 76, 143),
                (97, -72, -39, 143),
                (211, 65, -50, 143),
                (305, 45, 68, 143),
            ],
        ),
        (
            1851,
            ATTACK3,
            13,
            [
                (0, -40, 87, 140),
                (97, -81, -50, 140),
                (211, 79, -53, 140),
                (305, 47, 83, 140),
            ],
        ),
        (
            81,
            ATTACK2,
            5,
            [
                (0, -14, 82, 126),
                (97, -80, -24, 126),
                (211, 55, -63, 126),
                (305, 59, 59, 126),
            ],
        ),
        (
            81,
            ATTACK2,
            12,
            [
                (0, -19, 79, 129),
                (97, -76, -29, 129),
                (211, 57, -58, 129),
                (305, 54, 61, 129),
            ],
        ),
        (
            81,
            ATTACK2,
            19,
            [
                (0, -16, 80, 126),
                (97, -78, -26, 126),
                (211, 56, -60, 126),
                (305, 56, 60, 126),
            ],
        ),
    ];
    for (piece, anim, start, points) in sweeps {
        let b =
            bay(piece, anim, start, 0).unwrap_or_else(|| panic!("piece {piece} a{anim} t{start}"));
        for (deg, x, y, z) in points {
            assert_eq!(
                b.offset((deg + 180) % 360),
                (x, y),
                "{piece} a{anim} t{start} at {deg}°"
            );
            assert_eq!(b.dz, z, "{piece} a{anim} t{start}");
        }
    }
    // Every `RELEASEEVENT` key of the art has its row: 31 distinct of the
    // Machine Gun's 32, three each of the others.
    for (piece, n) in [(1814, 7), (1837, 31), (1851, 3), (81, 3)] {
        assert_eq!(
            BAYS.iter().filter(|r| r.0 == piece).count(),
            n,
            "piece {piece}"
        );
    }
}

/// **Item 4159r4's rows agree with the original at every heading**:
/// `$RON_BAY_SWEEPS_4159R4` is the directory holding
/// `sweep-<piece>-0-<anim>-<time>.txt` (`deg r x y z …` at every whole
/// degree 0..=360) for pieces 1814, 1837, 1851 and 81, outside git
/// (`~/ron-data/lab-experiments/2026-11-15-item-4159r4/sweeps/`), written
/// by `init_position` and then `get_position` on run1579's packet.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_item_4159r4() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_4159R4") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_4159R4 (item 4159r4's oracle, run1579)");
        return;
    };
    let (mut rows, mut off) = (0, Vec::new());
    let pieces = [1814, 1837, 1851, 81];
    for &(p, a, t, b) in BAYS.iter().filter(|r| pieces.contains(&r.0)) {
        let path = format!("{dir}/sweep-{p}-0-{a}-{t}.txt");
        let table = std::fs::read_to_string(&path).expect("RON_BAY_SWEEPS_4159R4");
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "{p} a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, (7 + 31 + 3 + 3) * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **The Slingers' rows agree with the original at every heading** (item
/// 4507, `docs/RECGAME.md` §11.1): `$RON_BAY_SWEEPS_4507` is the directory
/// holding `sweep-32-0-<anim>-<time>.txt` (`deg r x y z …` at every whole
/// degree 0..=360) for piece 32's three keys, outside git
/// (`~/ron-data/lab-experiments/2026-11-21-item-4507/sweeps/`), written by
/// `init_position` and then `get_position` on run1579's packet. run17's
/// centroids held 205, 324 and 345 of the 361 headings.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_the_slingers() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_4507") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_4507 (item 4507's oracle, run1579)");
        return;
    };
    let (mut rows, mut off) = (0, Vec::new());
    for &(_, a, t, b) in BAYS.iter().filter(|r| r.0 == 32) {
        let path = format!("{dir}/sweep-32-0-{a}-{t}.txt");
        let table = std::fs::read_to_string(&path).expect("RON_BAY_SWEEPS_4507");
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 3 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **Row 5's Slinger stone on 4805 leaves where theirs does** (item 4507):
/// who=1's `1/22` at (5064, 30744), facing −1,097,334,784, `CHAR_ATTACK2`
/// frame 22, from (4945, 30709) in run1753's ammo range; run17's centroid
/// put it at (4944, 30710).
#[test]
fn row_5_s_slinger_stone_on_4805_leaves_from_theirs_point() {
    let p = launch_point(
        Pos::new(5064, 30744),
        Angle(-1_097_334_784),
        32,
        crate::units::anim::ATTACK2,
        22,
        0,
    );
    assert_eq!((p.x, p.y), (4945, 30709));
    assert_eq!(
        release_dz(32, crate::units::anim::ATTACK2, 22, 0),
        Some(151)
    );
}

/// **The Crossbowmen's rows agree with the original at every heading**
/// (item 4517, `docs/RECGAME.md` §12): `$RON_BAY_SWEEPS_4517` is the
/// directory holding `sweep-122-0-<anim>-<time>.txt` (`deg r x y z …` at
/// every whole degree 0..=360) for piece 122's three keys, outside git
/// (`~/ron-data/lab-experiments/2026-11-21-item-4517/sweeps/`), written by
/// `init_position` and then `get_position` on run1579's packet. Until then
/// they were item 3347's planar one-shot rows in [`super::MEASURED`].
#[test]
fn the_original_s_release_agrees_at_every_heading_for_the_crossbowmen() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_4517") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_4517 (item 4517's oracle, run1579)");
        return;
    };
    let (mut rows, mut off) = (0, Vec::new());
    for &(_, a, t, b) in BAYS.iter().filter(|r| r.0 == 122) {
        let path = format!("{dir}/sweep-122-0-{a}-{t}.txt");
        let table = std::fs::read_to_string(&path).expect("RON_BAY_SWEEPS_4517");
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 3 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **The Musketeers' rows agree with the original at every heading** (item
/// 4591, `docs/RECGAME.md` §13): `$RON_BAY_SWEEPS_4591` is the directory
/// holding `sweep-49-0-<anim>-<time>.txt` for piece 49's three keys, outside
/// git (`~/ron-data/lab-experiments/2026-11-23-item-4591/sweeps/`), written
/// by `init_position` and then `get_position` on run1579's packet. Until
/// then they were item 3691's fit to the disk's rounds, which held 357, 361
/// and 329 of the 361 headings.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_the_musketeers() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_4591") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_4591 (item 4591's oracle, run1579)");
        return;
    };
    let (mut rows, mut off) = (0, Vec::new());
    for &(_, a, t, b) in BAYS.iter().filter(|r| r.0 == 49) {
        let path = format!("{dir}/sweep-49-0-{a}-{t}.txt");
        let table = std::fs::read_to_string(&path).expect("RON_BAY_SWEEPS_4591");
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 3 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **Row 33's musket ball on 3386 leaves where theirs does** (item 4591):
/// who=2's Musketeers `2/25` (TI 99, piece 49) at (6840, 33096), facing
/// 244,973,568, `CHAR_ATTACK3` frame 4, from x 6907 in run1801's ammo
/// range; item 3691's row put it at 6906.
#[test]
fn row_33_s_musket_ball_on_3386_leaves_from_theirs_point() {
    let p = launch_point(
        Pos::new(6840, 33096),
        Angle(244_973_568),
        49,
        crate::units::anim::ATTACK3,
        4,
        0,
    );
    assert_eq!((p.x, p.y), (6907, 32948));
}

/// **Row 75's crossbow bolt on 4004 leaves where theirs does** (item 4517):
/// who=1's Crossbowmen `1/163` at (3960, 34440), facing −475,070,464,
/// `CHAR_ATTACK3` frame 6, from (3923, 34374) in run1768's ammo range; item
/// 3347's planar row put it at (3922, 34374).
#[test]
fn row_75_s_crossbow_bolt_on_4004_leaves_from_theirs_point() {
    let p = launch_point(
        Pos::new(3960, 34440),
        Angle(-475_070_464),
        122,
        crate::units::anim::ATTACK3,
        6,
        0,
    );
    assert_eq!((p.x, p.y), (3923, 34374));
    assert_eq!(
        release_dz(122, crate::units::anim::ATTACK3, 6, 0),
        Some(161)
    );
}

/// **Piece 1494's bays agree with the original at every heading** (item
/// 4558): `get_position.py … --init 0,<anim>,<time>,3 sweep 1494 0 <anim>
/// <time>` on run1579's packet, one file a key, `deg i x y z` at every whole
/// degree 0..=360. `$RON_BAY_SWEEPS_4558` is the directory holding
/// `sweep-1494-0-<anim>-<time>.txt`, outside git
/// (`~/ron-data/lab-experiments/2026-11-22-item-4558/sweeps/`).
#[test]
fn the_original_s_release_agrees_at_every_heading_for_the_fusiliers() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_4558") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_4558 (item 4558's oracle, run1579)");
        return;
    };
    let (mut rows, mut off) = (0, Vec::new());
    for &(_, a, t, b) in BAYS.iter().filter(|r| r.0 == 1494) {
        let path = format!("{dir}/sweep-1494-0-{a}-{t}.txt");
        let table = std::fs::read_to_string(&path).expect("RON_BAY_SWEEPS_4558");
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 3 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **Row 63's Fusilier round on 3683 leaves where theirs does** (item
/// 4558): who=1's Fusiliers `1/45` at (8568, 12312), facing 1,608,581,120,
/// `CHAR_ATTACK1` frame 6, from (8633, 12404) and 110 over the figure in
/// run1782's ammo range; with no row it left from its own square.
#[test]
fn row_63_s_fusilier_round_on_3683_leaves_from_theirs_point() {
    let p = launch_point(
        Pos::new(8568, 12312),
        Angle(1_608_581_120),
        1494,
        crate::units::anim::ATTACK1,
        6,
        0,
    );
    assert_eq!((p.x, p.y), (8633, 12404));
    assert_eq!(
        release_dz(1494, crate::units::anim::ATTACK1, 6, 0),
        Some(110)
    );
}

/// **Every key the widened suite fired from the figure's square now has its
/// bay** (item 4159's fifth residue, 4159r4a): a probe on [`launch_point`]'s
/// fallback over `widened_whole walks_back walks_the_gap dates_the_gap
/// old_word_keeps attrition_stamp2` (673 tests, 88 of them firing) listed
/// 1,159 rounds from 53 pieces with no row. These are the 43 plain pieces'
/// keys `(piece, anim, starttime, node)`; the pivot pieces' (148, 158, 173,
/// 207, 232, 234, 520, 844, 1899) need [`crate::data::pivot`] rows and the
/// Armed Supply Wagon's (15) is the figure's own square in the original too
/// (its four `AttachPos` rows on run1579 are zero). Red on the tree before
/// the rows: every key fell back.
#[test]
fn every_plain_piece_the_widened_suite_fired_from_the_figure_s_square_has_its_bay() {
    let keys: [(i32, i8, u32, i8); 95] = [
        (45, 11, 12, 0),
        (45, 12, 6, 0),
        (45, 13, 27, 0),
        (57, 11, 12, 0),
        (57, 12, 14, 0),
        (57, 12, 24, 0),
        (57, 13, 12, 0),
        (57, 13, 17, 0),
        (59, 11, 12, 0),
        (59, 13, 12, 0),
        (63, 11, 6, 0),
        (63, 12, 25, 0),
        (63, 13, 23, 0),
        (68, 11, 12, 0),
        (68, 12, 14, 0),
        (68, 12, 24, 0),
        (68, 13, 12, 0),
        (68, 13, 17, 0),
        (71, 12, 4, 0),
        (111, 11, 25, 1),
        (111, 12, 14, 1),
        (111, 13, 12, 1),
        (114, 12, 14, 0),
        (114, 13, 6, 0),
        (210, 12, 1, 1),
        (210, 12, 7, 1),
        (210, 12, 23, 0),
        (216, 12, 8, 0),
        (217, 12, 9, 0),
        (219, 12, 70, 0),
        (220, 12, 70, 0),
        (221, 12, 26, 0),
        (221, 13, 8, 0),
        (225, 11, 48, 0),
        (225, 12, 48, 0),
        (226, 12, 9, 0),
        (227, 12, 9, 0),
        (229, 12, 53, 0),
        (230, 12, 53, 0),
        (249, 12, 4, 1),
        (249, 12, 9, 0),
        (250, 12, 4, 1),
        (250, 12, 9, 0),
        (251, 12, 1, 0),
        (253, 12, 4, 1),
        (253, 12, 9, 0),
        (256, 12, 1, 1),
        (256, 12, 3, 2),
        (256, 12, 7, 1),
        (256, 12, 11, 2),
        (257, 12, 1, 0),
        (257, 12, 2, 1),
        (257, 12, 4, 0),
        (257, 12, 6, 1),
        (257, 12, 8, 0),
        (257, 12, 11, 1),
        (257, 12, 13, 0),
        (257, 12, 15, 1),
        (257, 12, 17, 0),
        (260, 12, 1, 0),
        (260, 12, 7, 1),
        (371, 12, 23, 0),
        (568, 12, 8, 0),
        (573, 12, 26, 0),
        (919, 12, 12, 0),
        (920, 12, 8, 0),
        (1271, 12, 12, 0),
        (1272, 12, 8, 0),
        (1273, 12, 9, 0),
        (1274, 11, 9, 0),
        (1274, 12, 9, 0),
        (1274, 13, 9, 0),
        (1275, 12, 70, 0),
        (1311, 12, 1, 0),
        (1311, 12, 2, 0),
        (1311, 12, 3, 1),
        (1311, 12, 4, 0),
        (1311, 12, 5, 1),
        (1311, 12, 7, 0),
        (1311, 12, 8, 1),
        (1311, 12, 9, 0),
        (1311, 12, 10, 1),
        (1311, 12, 11, 0),
        (1311, 12, 13, 1),
        (1462, 11, 12, 0),
        (1462, 11, 13, 0),
        (1623, 12, 12, 0),
        (1626, 11, 9, 0),
        (1626, 12, 9, 0),
        (1626, 13, 9, 0),
        (1882, 11, 5, 0),
        (1882, 12, 3, 0),
        (1882, 13, 6, 0),
        (1977, 12, 9, 0),
        (6706, 12, 15, 0),
    ];
    let missing: Vec<_> = keys
        .iter()
        .filter(|&&(p, a, t, n)| bay(p, a, t, n).is_none())
        .collect();
    assert!(
        missing.is_empty(),
        "{} keys fall back: {missing:?}",
        missing.len()
    );
}

/// **Four of the new rows at four headings** `(deg, x, y, z)`, read off
/// item 4159r5's sweeps on run1579's packet: the Trebuchet (216, 108 of
/// the probe's rounds), the India Crossbowmen (1882, 115), the Asian
/// Strategic Bomber's right bay (1311, node 1, a [`GUNS`] row: 206) and
/// the American Catapult (919, 70). The whole sweeps are
/// [`the_original_s_release_agrees_at_every_heading_for_item_4159r5`]'s.
#[test]
fn the_trebuchet_the_india_crossbowmen_the_strategic_bomber_and_the_catapult_leave_from_their_bays()
{
    type Key = (i32, i8, u32, i8, [(i64, i64, i64, i32); 4]);
    let sweeps: [Key; 4] = [
        (
            216,
            crate::units::anim::ATTACK2,
            8,
            0,
            [
                (0, 0, -301, 693),
                (97, 299, 36, 693),
                (211, -155, 258, 693),
                (305, -247, -173, 693),
            ],
        ),
        (
            1882,
            crate::units::anim::ATTACK1,
            5,
            0,
            [
                (0, -11, 87, 173),
                (97, -85, -22, 173),
                (211, 55, -69, 173),
                (305, 65, 60, 173),
            ],
        ),
        (
            1311,
            crate::units::anim::ATTACK2,
            3,
            1,
            [
                (0, -93, -156, 0),
                (97, 166, -74, 0),
                (211, 0, 182, 0),
                (305, -181, -12, 0),
            ],
        ),
        (
            919,
            crate::units::anim::ATTACK2,
            12,
            0,
            [
                (0, 0, -33, 245),
                (97, 32, 4, 245),
                (211, -17, 28, 245),
                (305, -27, -19, 245),
            ],
        ),
    ];
    for (piece, anim, start, node, points) in sweeps {
        let b = bay(piece, anim, start, node)
            .unwrap_or_else(|| panic!("piece {piece} a{anim} t{start} n{node}"));
        for (deg, x, y, z) in points {
            assert_eq!(
                b.offset((deg + 180) % 360),
                (x, y),
                "{piece} a{anim} t{start} at {deg}°"
            );
            assert_eq!(b.dz, z, "{piece} a{anim} t{start}");
        }
    }
}

/// **Item 4159r5's rows agree with the original at every heading**:
/// `$RON_BAY_SWEEPS_4159R5` is the directory holding
/// `sweep-<piece>-<node>-<anim>-<time>.txt` (`deg r x y z …` at every whole
/// degree 0..=360) for the 43 plain pieces, the Armed Supply Wagon and the
/// pivot pieces' events past their restriction count,
/// outside git (`~/ron-data/lab-experiments/2026-11-15-item-4159r5/sweeps/`),
/// written by `init_position` and then `get_position` on run1579's packet.
/// Every file is read and each key is looked up the way [`launch_point`]
/// looks it up, so a [`GUNS`] row and the figure's own square (piece 15,
/// whose rows are zero) are checked as well as [`BAYS`]'.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_item_4159r5() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_4159R5") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_4159R5 (item 4159r5's oracle, run1579)");
        return;
    };
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .expect("RON_BAY_SWEEPS_4159R5")
        .map(|e| e.expect("entry").file_name().into_string().expect("utf-8"))
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    for name in names {
        // `sweep-<piece>-<node>-<anim>-<time>.txt`, the node possibly `-1`.
        let stem = &name["sweep-".len()..name.len() - ".txt".len()];
        let (piece, rest) = stem.split_once('-').expect("piece");
        let (node, rest) = match rest.strip_prefix('-') {
            Some(r) => {
                let (n, r) = r.split_once('-').expect("node");
                (-n.parse::<i8>().expect("node"), r)
            }
            None => {
                let (n, r) = rest.split_once('-').expect("node");
                (n.parse::<i8>().expect("node"), r)
            }
        };
        let (anim, time) = rest.split_once('-').expect("anim");
        let (piece, anim, time): (i32, i8, u32) = (
            piece.parse().expect("piece"),
            anim.parse().expect("anim"),
            time.parse().expect("time"),
        );
        let b = bay(piece, anim, time, node);
        let table = std::fs::read_to_string(format!("{dir}/{name}")).expect("sweep");
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y, z) = b.map_or((0, 0, 0), |b| {
                let (x, y) = b.offset((f[0] + 180) % 360);
                (x, y, i64::from(b.dz))
            });
            if (x, y, z) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "{name} deg {}: {x},{y},{z} against {},{},{}",
                    f[0], f[2], f[3], f[4]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    // 43 pieces' 120 distinct keys, the Armed Supply Wagon's four, and the
    // pivot pieces' nine past their restriction count (207, 232, 234).
    assert_eq!(files, 133, "{dir}");
    assert_eq!(rows, 133 * 361, "{dir}");
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **The pivot pieces' keys the widened suite fired from the figure's
/// square now have their rows** (item 4159r5): the node-0 events of the
/// BMP (173), the Flak Gun (232), the American Carbineer (844), the Rifle
/// Horse (158) and the India Dragoon (1899) in `pivot::RELEASES` (the last
/// two through piece 139's), and the T80DES's node-1 events, past its one
/// restriction, in [`BAYS`]. Red on the tree before the rows. The Royal
/// Mameluke's (148) and the Arab Armored Car's (520) are `CHAR_ATTACKWALK`
/// keys no packet on disk can serve and stay unrowed.
#[test]
fn the_pivot_pieces_the_widened_suite_fired_from_the_figure_s_square_have_their_rows() {
    use crate::units::anim::{ATTACK1, ATTACK2, ATTACK3, ATTACKWALK};
    for (p, a, t) in [
        (158, ATTACK1, 12),
        (158, ATTACK2, 13),
        (158, ATTACK3, 18),
        (1899, ATTACK1, 12),
        (1899, ATTACK2, 13),
        (1899, ATTACK3, 18),
        (173, ATTACKWALK, 4),
        (173, ATTACKWALK, 19),
        (232, ATTACK1, 12),
        (232, ATTACK2, 4),
        (232, ATTACK3, 13),
        (844, ATTACK3, 18),
    ] {
        let r = crate::data::pivot::release_node(p, a, t, 0)
            .unwrap_or_else(|| panic!("piece {p} a{a} t{t}"));
        assert_eq!(r.node, 0, "piece {p} a{a} t{t}");
    }
    for (a, t) in [(ATTACK2, 1), (ATTACK2, 7), (ATTACK3, 1), (ATTACK3, 7)] {
        assert!(
            crate::data::pivot::release_node(207, a, t, 1).is_none(),
            "a{a} t{t}: the non-pivot arm"
        );
        assert!(bay(207, a, t, 1).is_some(), "207 a{a} t{t}");
    }
}

/// **The default Fusiliers' piece 86 leaves from piece 790's bays** (item
/// 4159's third residue): run1185's packet holds its three attack
/// `AttachPos` rows (node 0, frames 6, 6 and 8, `RData +0x88` 1.0), and
/// `fit_bay.py` fits their sweeps to piece 790's three rows exactly (48,
/// 207 and 1679 lattice points, the same centroids). Made to fail with the
/// rows out of `BAYS`: the round leaves the figure's own square.
#[test]
fn the_default_fusiliers_leave_from_piece_790_s_bays() {
    for (anim, start) in [(11, 6), (12, 6), (13, 8)] {
        for d in 0..360 {
            let facing = crate::movement::degrees_to_angle(d);
            let at = Pos::new(6240, 7008);
            let ours = launch_point(at, facing, 86, anim, start, 0);
            assert_ne!(ours, at, "piece 86 anim {anim} at {d}°");
            assert_eq!(ours, launch_point(at, facing, 790, anim, start, 0));
        }
        assert_eq!(
            release_dz(86, anim, start, 0),
            release_dz(790, anim, start, 0)
        );
    }
}

/// **The Man o' War broadsides from piece 294's bays** (item 3660,
/// `docs/AI.md` §340): run1324's `1/97` on block 4082, the hull at
/// (3000, 8472) and angle −354811904 on 4081, its round at the
/// Citizen `0/13` from (2866, 8510, −33) — `CHAR_ATTACK2`'s row, and
/// no other key's. Made to fail with the rows out of `BAYS`: the
/// round leaves the hull's own square at `z` 0.
#[test]
fn run1324_s_man_o_war_broadsides_from_piece_294_s_bay() {
    let keys = [(11, 7), (12, 7)];
    let fits: Vec<_> = keys
        .iter()
        .filter(|&&(anim, start)| {
            let at = launch_point(
                Pos::new(3000, 8472),
                Angle(-354_811_904),
                294,
                anim,
                start,
                0,
            );
            (at.x, at.y) == (2866, 8510)
        })
        .collect();
    assert_eq!(fits, [&(12, 7)], "1/97's round on 4082");
    assert_eq!(release_dz(294, 12, 7, 0).unwrap(), -33);
}

/// **The Indian Musketeers leave from piece 1809's bays** (item 3660,
/// `docs/AI.md` §340): run1324b's `1/80` on block 4905, the figure at
/// (11256, 7608, 315) and angle −1409024000 on 4904, its round at the
/// Citizen `0/10` from (11095, 7683, 489) — `CHAR_ATTACK2`'s row, and
/// no other key's.
#[test]
fn run1324b_s_indian_musketeer_leaves_from_piece_1809_s_bay() {
    let keys = [(11, 1), (12, 7), (13, 4)];
    let fits: Vec<_> = keys
        .iter()
        .filter(|&&(anim, start)| {
            let at = launch_point(
                Pos::new(11256, 7608),
                Angle(-1_409_024_000),
                1809,
                anim,
                start,
                0,
            );
            (at.x, at.y) == (11095, 7683)
        })
        .collect();
    assert_eq!(fits, [&(12, 7)], "1/80's round on 4905");
    assert_eq!(315 + release_dz(1809, 12, 7, 0).unwrap(), 489);
}

/// **The British Catapult throws from piece 215's bay** (item 3662,
/// `docs/AI.md` §342): run1326b's `1/119` (TI 265) on block 8855, the
/// figure at (6456, 10488, 39) and angle −38862848, its round from
/// (6458, 10521, 284). Made to fail with the row out of `BAYS`.
#[test]
fn run1326b_s_catapult_throws_from_piece_215_s_bay() {
    let at = launch_point(
        Pos::new(6456, 10488),
        Angle(-38_862_848),
        215,
        crate::units::anim::ATTACK2,
        12,
        0,
    );
    assert_eq!((at.x, at.y), (6458, 10521), "1/119's round on 8855");
    assert_eq!(
        39 + release_dz(215, crate::units::anim::ATTACK2, 12, 0).unwrap(),
        284
    );
}

/// **The Galley looses from piece 291's bays** (item 3662,
/// `docs/AI.md` §342): run1316c's `1/29` on block 4298, the hull at
/// (2472, 4200) and angle −1683357696, its round at the human's
/// `0/2004` from (2690, 3917, 52). Made to fail with the rows out of
/// `BAYS`: the round leaves the hull's own square at `z` 0.
#[test]
fn run1316c_s_galley_looses_from_piece_291_s_bay() {
    let keys = [(11, 9), (11, 12), (11, 17), (12, 9), (12, 12), (12, 17)];
    let fits: Vec<_> = keys
        .iter()
        .filter(|&&(anim, start)| {
            let at = launch_point(
                Pos::new(2472, 4200),
                Angle(-1_683_357_696),
                291,
                anim,
                start,
                0,
            );
            (at.x, at.y) == (2690, 3917) && release_dz(291, anim, start, 0) == Some(52)
        })
        .collect();
    assert_eq!(
        fits,
        [&(11, 9), &(11, 12), &(12, 9)],
        "1/29's round on 4298"
    );
}

/// **The Egyptian Arquebusiers' rounds leave from piece 48's bays**
/// (item 3603, `docs/AI.md` §324): run1254c's three `AMMO` records at
/// the Citizen `0/9` on block 3115, each figure on its unit's own
/// square at its facing, the key the art's release event names, and
/// `sx, sy` the dump's own.
#[test]
fn run1254c_s_egyptian_arquebusiers_fire_from_piece_48_s_bays() {
    for (anim, start, x, y, facing, sx, sy, dz) in [
        (12, 25, 7560, 30840, -1_633_288_192, 7459, 30915, 159),
        (13, 23, 5784, 30552, 1_828_126_720, 5827, 30661, 166),
        (12, 25, 8424, 31320, -1_279_787_008, 8299, 31334, 159),
    ] {
        let at = launch_point(Pos::new(x, y), Angle(facing), 48, anim, start, 0);
        assert_eq!((at.x, at.y), (sx, sy), "({anim}, {start}) at {facing}");
        assert_eq!(release_dz(48, anim, start, 0), Some(dz));
    }
}

/// **The Balamob Slingers' stones leave from piece 38's bays** (item
/// 3599, `docs/AI.md` §320.2): run1247's two `AMMO` records at the
/// Citizen `0/10` on block 4306, each figure on its unit's own square
/// at the `GUY` record's angle, `sx, sy` the dump's own and `sz` less
/// the figure's `z` 194 naming the key.
#[test]
fn run1247_s_balamob_stones_leave_from_piece_38_s_bays() {
    for (anim, start, x, y, facing, sx, sy, dz) in [
        (12, 19, 6072, 8616, -756_678_656, 5950, 8535, 362 - 194),
        (11, 18, 6072, 8856, -643_039_232, 5963, 8757, 371 - 194),
    ] {
        let at = launch_point(Pos::new(x, y), Angle(facing), 38, anim, start, 0);
        assert_eq!((at.x, at.y), (sx, sy), "({anim}, {start}) at {facing}");
        assert_eq!(release_dz(38, anim, start, 0), Some(dz));
    }
}

/// **The Fire Lances' rounds leave from piece 46's bays** (item 3577):
/// run1220's three `AMMO` records at the Citizen `0/10`, each the
/// figure on its unit's own square at the `GUY` record's angle, the key
/// the art's release event names, and `sx, sy` the dump's own, `sz` over
/// the figure's `z`.
#[test]
fn run1220_s_fire_lances_leave_from_piece_46_s_bays() {
    for (anim, start, x, y, facing, sx, sy, dz) in [
        (12, 27, 9768, 30984, -1_127_809_024, 9690, 30990, 662 - 584),
        (13, 19, 9096, 31224, -1_013_448_704, 9038, 31212, 766 - 636),
        (11, 24, 9528, 30840, -1_204_224_000, 9462, 30840, 709 - 614),
    ] {
        let at = launch_point(Pos::new(x, y), Angle(facing), 46, anim, start, 0);
        assert_eq!((at.x, at.y), (sx, sy), "({anim}, {start}) at {facing}");
        assert_eq!(release_dz(46, anim, start, 0), Some(dz));
    }
}

/// **The Lakota Slingers' stones leave from piece 1440's bays** (item
/// 3345): run980b's `AMMO` records, the stone `1/18` threw on 6046 at
/// the citizen `0/2` and `1/20`'s on 6050 at the city centre — each
/// figure on its unit's own square at its facing, `sx, sy` the dump's
/// own.
#[test]
fn run980b_s_lakota_stones_leave_from_the_na_slinger_s_bays() {
    let at = |x, y, facing, key: (i8, u32)| {
        launch_point(Pos::new(x, y), Angle(facing), 1440, key.0, key.1, 0)
    };
    for (x, y, facing, want) in [
        (5016, 30264, -48_431_104, Pos::new(4962, 30153)),
        (5064, 30744, -1_097_334_784, Pos::new(4943, 30718)),
    ] {
        let keys = [
            (crate::units::anim::ATTACK1, 21),
            (crate::units::anim::ATTACK2, 22),
            (crate::units::anim::ATTACK3, 16),
        ];
        let got: Vec<_> = keys.iter().map(|&k| at(x, y, facing, k)).collect();
        assert!(got.contains(&want), "{want:?} from {got:?}");
    }
}

/// **The Persian Slingers' stones leave from piece 1792's bays** (item
/// 3355): run984d's `AMMO` records, the stones `1/22` and `1/24` threw
/// at the citizen `0/3` — each from its unit's own square at block
/// 6317's facing, `sx, sy` the dump's own.
#[test]
fn run984d_s_persian_stones_leave_from_piece_1792_s_bays() {
    for (x, y, facing, want) in [
        (2616, 33000, -1_092_616_192, Pos::new(2504, 33053)),
        (2472, 32424, -1_435_041_792, Pos::new(2398, 32523)),
    ] {
        let got: Vec<_> = [
            (crate::units::anim::ATTACK1, 21),
            (crate::units::anim::ATTACK2, 22),
            (crate::units::anim::ATTACK3, 16),
        ]
        .iter()
        .map(|&(anim, start)| launch_point(Pos::new(x, y), Angle(facing), 1792, anim, start, 0))
        .collect();
        assert!(got.contains(&want), "{want:?} from {got:?}");
    }
}

/// **The Persian Immortals' arrows leave from piece 112's bays** (item
/// 3355): run984's `AMMO` record of the arrow `1/16` threw on 6012 at
/// the Scout `0/0` — `sx, sy` (3766, 32893), `total_time` 10 — from
/// the unit's own square (3768, 33000) at block 6020's facing.
#[test]
fn run984_s_immortal_arrow_leaves_from_piece_112_s_bays() {
    let got: Vec<_> = [
        (crate::units::anim::ATTACK2, 14),
        (crate::units::anim::ATTACK3, 6),
    ]
    .iter()
    .map(|&(anim, start)| {
        launch_point(
            Pos::new(3768, 33000),
            Angle(-173_146_112),
            112,
            anim,
            start,
            0,
        )
    })
    .collect();
    assert!(got.contains(&Pos::new(3766, 32893)), "{got:?}");
}

/// **The German Anti-tank Rifles' rounds leave from piece 88's bays**
/// (item 3677): run1334b's `AMMO=5` records of `1/50`'s `CHAR_ATTACK1`
/// and `1/51`'s `CHAR_ATTACK2` rounds of 4305, each beside its figure's
/// `GUY` pose on 4304, at the dump's `sx, sy` and `sz − z`. Made to
/// fail with the rows out of `BAYS`.
#[test]
fn run1334b_s_german_anti_tank_rifles_leave_from_piece_88_s_bays() {
    for (at, facing, anim, start, want, dz) in [
        (
            Pos::new(4920, 31848),
            -1_094_451_200,
            crate::units::anim::ATTACK1,
            18,
            Pos::new(4740, 31841),
            548 - 488,
        ),
        (
            Pos::new(4392, 31656),
            -1_232_142_336,
            crate::units::anim::ATTACK2,
            4,
            Pos::new(4217, 31694),
            652 - 589,
        ),
    ] {
        assert_eq!(launch_point(at, Angle(facing), 88, anim, start, 0), want);
        assert_eq!(release_dz(88, anim, start, 0), Some(dz));
    }
}

/// **The American Anti-tank Rifle's round leaves from piece 87's bay**
/// (item 3686): run1338b's `AMMO=5` record of `1/18`'s `CHAR_ATTACK3`
/// round of 3105 beside its `GUY` pose on 3104, at the dump's `sx, sy`
/// and `sz − z`. Made to fail with the rows out of `BAYS`.
#[test]
fn run1338b_s_american_anti_tank_rifle_leaves_from_piece_87_s_bay() {
    assert_eq!(
        launch_point(
            Pos::new(9528, 31080),
            Angle(-798_359_552),
            87,
            crate::units::anim::ATTACK3,
            16,
            0
        ),
        Pos::new(9379, 31019)
    );
    assert_eq!(
        release_dz(87, crate::units::anim::ATTACK3, 16, 0),
        Some(695 - 612)
    );
}

/// **The Chinese Anti-tank Rifles' rounds leave from piece 1143's
/// bays** (item 3538): run1155c's packet, `get_position.py … sweep 1143
/// 0 <anim> <time>`, at the four facings whose top byte is a whole
/// degree — 0, `0x40`, `0xa0` and `0xe0`, the sweep's 180°, 270°, 45°
/// and 135° — `(x, y)` off the figure. The muzzle is some 180 units
/// ahead; from the figure's own square `1/41`'s round at `0/4` flew a
/// frame long.
#[test]
fn run1155c_s_rifle_rounds_leave_from_piece_1143_s_bays() {
    for (anim, start, want) in [
        (
            crate::units::anim::ATTACK1,
            18,
            [(17, -180), (180, 17), (-139, 115), (-115, -139)],
        ),
        (
            crate::units::anim::ATTACK2,
            4,
            [(4, -179), (179, 4), (-130, 123), (-123, -130)],
        ),
        (
            crate::units::anim::ATTACK3,
            16,
            [(-2, -161), (161, -2), (-112, 116), (-116, -112)],
        ),
    ] {
        for (byte, (x, y)) in [0u32, 0x40, 0xa0, 0xe0].into_iter().zip(want) {
            let facing = Angle((byte << 24) as i32);
            let got = launch_point(Pos::new(10_000, 20_000), facing, 1143, anim, start, 0);
            assert_eq!(
                got,
                Pos::new(10_000 + x, 20_000 + y),
                "anim {anim} at {start}, byte {byte:#x}"
            );
        }
    }
}

/// **The Highlanders' rounds leave from piece 64's bays** (item 3542):
/// run1185's packet, `get_position.py … sweep 64 0 <anim> <time>`, at
/// the four facings whose top byte is a whole degree, as 1143's.
#[test]
fn run1185_s_highlander_rounds_leave_from_piece_64_s_bays() {
    for (anim, start, want) in [
        (
            crate::units::anim::ATTACK1,
            6,
            [(13, -144), (144, 13), (-111, 92), (-92, -111)],
        ),
        (
            crate::units::anim::ATTACK2,
            10,
            [(13, -145), (145, 13), (-112, 93), (-93, -112)],
        ),
        (
            crate::units::anim::ATTACK3,
            12,
            [(13, -145), (145, 13), (-112, 93), (-93, -112)],
        ),
    ] {
        for (byte, (x, y)) in [0u32, 0x40, 0xa0, 0xe0].into_iter().zip(want) {
            let facing = Angle((byte << 24) as i32);
            let got = launch_point(Pos::new(10_000, 20_000), facing, 64, anim, start, 0);
            assert_eq!(
                got,
                Pos::new(10_000 + x, 20_000 + y),
                "anim {anim} at {start}, byte {byte:#x}"
            );
        }
    }
}

/// **The Sloop's rounds leave from piece 277's bays** (item 3542):
/// run1185's packet, `get_position.py … sweep 277 <node> <anim> 4`, at
/// the four facings whose top byte is a whole degree, as 1143's; and
/// the round `1/61` threw on 4580 from (3336, 6840) at its own facing
/// leaves from (3315, 6861), the live `Ammo`'s `sx, sy` on the packet.
#[test]
fn run1185_s_sloop_rounds_leave_from_piece_277_s_bays() {
    assert_eq!(
        launch_point(
            Pos::new(3336, 6840),
            Angle(1_621_622_784),
            277,
            crate::units::anim::ATTACK1,
            4,
            0
        ),
        Pos::new(3315, 6861)
    );
    for (anim, node, want) in [
        (
            crate::units::anim::ATTACK1,
            0,
            [(29, 0), (0, 29), (-21, -21), (21, -21)],
        ),
        (
            crate::units::anim::ATTACK2,
            1,
            [(-98, 4), (-4, -98), (72, 66), (-66, 72)],
        ),
        (
            crate::units::anim::ATTACKWALK,
            1,
            [(-98, 4), (-4, -98), (72, 66), (-66, 72)],
        ),
    ] {
        for (byte, (x, y)) in [0u32, 0x40, 0xa0, 0xe0].into_iter().zip(want) {
            let facing = Angle((byte << 24) as i32);
            let got = launch_point(Pos::new(10_000, 20_000), facing, 277, anim, 4, node);
            assert_eq!(
                got,
                Pos::new(10_000 + x, 20_000 + y),
                "anim {anim} byte {byte:#x}"
            );
        }
    }
}

/// Every launch point run109 measured, reproduced to the unit.
///
/// `(guy x, guy y, guy angle, anim, starttime, sx, sy)` — the dump's
/// own columns, `docs/COMBAT.md` §22.1. Three units and two facings,
/// and 1/27's two rows are the ones that make this a rotation rather
/// than a stored world vector: same node, different facing, different
/// answer, and the same two numbers.
/// The pinned table is the cosine, to the nearest 2^-30, against the
/// host's doubles — the test oracle `no_float.rs` allows.
#[test]
fn the_whole_degree_table_is_the_cosine() {
    for (d, &c) in COS_DEG.iter().enumerate() {
        let want = ((d as f64).to_radians().cos() * f64::from(1u32 << 30)).round() as i64;
        assert_eq!(c, want, "cos {d}");
    }
    assert_eq!(cos_sin(90), (0, 1 << 30));
    assert_eq!(cos_sin(180), (-(1 << 30), 0));
    assert_eq!(cos_sin(270), (0, -(1 << 30)));
}

/// Every one of run235's 49 Bomber bombs: `(node's frame, figure x, y,
/// angle, sx, sy)`, the dump's own columns. **The degree is the
/// angle's top byte to the nearest degree**: 1003487232 is 84.1° but
/// 59 in the top byte, 83°.
#[test]
fn run235_s_bomb_bays_are_reproduced_to_the_unit() {
    const M: &[(u32, i32, i32, i32, i32, i32)] = &[
        (1, 20573, 16573, 1003487232, 20631, 16495),
        (2, 20632, 16567, 1002831872, 20624, 16636),
        (5, 20809, 16549, 999751680, 20867, 16471),
        (8, 20986, 16530, 990904320, 20978, 16599),
        (10, 21104, 16515, 981793360, 21160, 16436),
        (13, 21281, 16489, 968019104, 21277, 16558),
        (16, 21458, 16462, 968019104, 21512, 16381),
        (18, 21576, 16444, 968019104, 21572, 16513),
        (21, 21753, 16417, 968019104, 21807, 16336),
        (24, 21930, 16390, 968019104, 21926, 16459),
        (1, 20552, 16527, 1057947648, 20618, 16455),
        (2, 20611, 16526, 1057423360, 20596, 16593),
        (5, 20788, 16523, 1054736384, 20851, 16449),
        (8, 20965, 16518, 1050542080, 20953, 16586),
        (10, 21083, 16514, 1047855104, 21146, 16440),
        (13, 21260, 16508, 1039990784, 21249, 16576),
        (16, 21437, 16502, 1039990784, 21499, 16427),
        (18, 21555, 16498, 1039990784, 21544, 16566),
        (21, 21732, 16492, 1039990784, 21794, 16417),
        (24, 21909, 16486, 1039990784, 21898, 16554),
        (1, 21022, 16037, 2014183424, 21104, 16089),
        (2, 21033, 16096, 2012610560, 20964, 16096),
        (5, 21068, 16273, 2006777856, 21152, 16322),
        (8, 21105, 16450, 1995177984, 21036, 16450),
        (10, 21132, 16568, 1981807184, 21217, 16616),
        (13, 21174, 16745, 1981807184, 21105, 16745),
        (16, 21216, 16922, 1981807184, 21301, 16970),
        (18, 21244, 17040, 1981807184, 21175, 17040),
        (21, 21286, 17217, 1981807184, 21371, 17265),
        (24, 21328, 17394, 1981807184, 21259, 17394),
        (1, 21059, 15985, 2073605984, 21137, 16043),
        (2, 21065, 16045, 2073755648, 20996, 16037),
        (5, 21083, 16225, 2068381696, 21161, 16283),
        (8, 21104, 16405, 2059206656, 21035, 16399),
        (10, 21120, 16525, 2045377104, 21201, 16579),
        (13, 21144, 16705, 2045377104, 21075, 16701),
        (16, 21168, 16885, 2045377104, 21249, 16939),
        (18, 21184, 17005, 2045377104, 21115, 17001),
        (21, 21208, 17185, 2045377104, 21289, 17239),
        (24, 21232, 17365, 2045377104, 21163, 17361),
        (1, 21681, 16384, -1228677792, 21633, 16469),
        (2, 21622, 16398, -1223819264, 21622, 16329),
        (5, 21445, 16439, -1222705152, 21396, 16523),
        (8, 21268, 16479, -1223032832, 21268, 16410),
        (10, 21150, 16505, -1221328896, 21101, 16589),
        (13, 20973, 16547, -1227423744, 20973, 16478),
        (16, 20796, 16589, -1227423744, 20748, 16674),
        (18, 20678, 16617, -1227423744, 20678, 16548),
        (21, 20501, 16659, -1227423744, 20453, 16744),
    ];
    for &(t, x, y, a, sx, sy) in M {
        let p = launch_point(
            Pos::new(x, y),
            Angle(a),
            254,
            crate::units::anim::ATTACK2,
            t,
            0,
        );
        assert_eq!((p.x, p.y), (sx, sy), "frame {t} at {a}");
    }
    assert_eq!(M.len(), 49);
    assert_eq!(whole_degrees(Angle(1_003_487_232)), 83);
    assert_eq!(
        release_dz(254, crate::units::anim::ATTACK2, 21, 1),
        Some(-19)
    );
}

/// **run265's 36 Fighter rounds leave from its two guns** (item 853,
/// `docs/ORDERS.md` §39.3): `(block, node, figure x, y, angle, figure
/// z, sx, sy, sz)`, the `GUY` record and the `AMMO` record on the
/// round's first block. Eleven headings, so a stored world vector
/// fails; and two rows on every block, so a table keyed on the frame
/// alone fails. Made to fail with the node dropped from [`bay`].
#[test]
fn run265_s_fighter_rounds_leave_from_its_two_guns() {
    type Row = (i32, i8, i32, i32, i32, i32, i32, i32, i32);
    const M: &[Row] = &[
        (924, 0, 19979, 16045, 1340473344, 872, 20042, 15990, 873),
        (924, 1, 19979, 16045, 1340473344, 872, 19989, 16127, 873),
        (926, 0, 20117, 16103, 1339752448, 850, 20180, 16048, 851),
        (926, 1, 20117, 16103, 1339752448, 850, 20127, 16185, 851),
        (930, 0, 20393, 16219, 1337327616, 788, 20456, 16164, 789),
        (930, 1, 20393, 16219, 1337327616, 788, 20403, 16301, 789),
        (934, 0, 20669, 16333, 1333657600, 754, 20732, 16278, 755),
        (934, 1, 20669, 16333, 1333657600, 754, 20679, 16415, 755),
        (937, 0, 20876, 16417, 1330708480, 752, 20939, 16362, 753),
        (937, 1, 20876, 16417, 1330708480, 752, 20886, 16499, 753),
        (990, 0, 22125, 15956, -1255828824, 1921, 22107, 16037, 1922),
        (990, 1, 22125, 15956, -1255828824, 1921, 22068, 15896, 1922),
        (992, 0, 21988, 16020, -1401597384, 1879, 21988, 16104, 1880),
        (992, 1, 21988, 16020, -1401597384, 1879, 21919, 15974, 1880),
        (996, 0, 21755, 16171, -1466021880, 1765, 21763, 16254, 1766),
        (996, 1, 21755, 16171, -1466021880, 1765, 21682, 16133, 1766),
        (1000, 0, 21568, 16278, -1410491000, 1611, 21570, 16362, 1612),
        (1000, 1, 21568, 16278, -1410491000, 1611, 21498, 16235, 1612),
        (1003, 0, 21459, 16336, -1402404864, 1469, 21459, 16420, 1470),
        (1003, 1, 21459, 16336, -1402404864, 1469, 21390, 16290, 1470),
        (1007, 0, 21327, 16406, -1397555200, 1269, 21327, 16490, 1270),
        (1007, 1, 21327, 16406, -1397555200, 1269, 21258, 16360, 1270),
        (1011, 0, 21162, 16491, -1390804992, 1095, 21161, 16575, 1096),
        (1011, 1, 21162, 16491, -1390804992, 1095, 21094, 16444, 1096),
        (1059, 0, 19852, 16317, 1193875480, 1511, 19903, 16251, 1512),
        (1059, 1, 19852, 16317, 1193875480, 1511, 19878, 16396, 1512),
        (1061, 0, 19997, 16355, 1252877040, 1513, 20053, 16293, 1514),
        (1061, 1, 19997, 16355, 1252877040, 1513, 20017, 16435, 1514),
        (1065, 0, 20289, 16419, 1179233548, 1489, 20338, 16351, 1490),
        (1065, 1, 20289, 16419, 1179233548, 1489, 20317, 16497, 1490),
        (1069, 0, 20585, 16454, 1142554624, 1425, 20632, 16385, 1426),
        (1069, 1, 20585, 16454, 1142554624, 1425, 20616, 16531, 1426),
        (1072, 0, 20802, 16478, 1142685696, 1351, 20849, 16409, 1352),
        (1072, 1, 20802, 16478, 1142685696, 1351, 20833, 16555, 1352),
        (1076, 0, 21040, 16504, 1139998720, 1217, 21084, 16433, 1218),
        (1076, 1, 21040, 16504, 1139998720, 1217, 21074, 16580, 1218),
    ];
    assert_eq!(M.len(), 36);
    for &(n, node, x, y, a, z, sx, sy, sz) in M {
        let p = launch_point(
            Pos::new(x, y),
            Angle(a),
            239,
            crate::units::anim::ATTACK2,
            1,
            node,
        );
        assert_eq!((p.x, p.y), (sx, sy), "block {n} node {node}");
        assert_eq!(
            z + release_dz(239, crate::units::anim::ATTACK2, 1, node).unwrap(),
            sz,
            "block {n} node {node}"
        );
    }
}

/// **Every distinct launch point of run256's twelve Bowman arrows**,
/// piece 120, reproduced exactly (item 813): `(anim, starttime, figure
/// x, y, angle, figure z, sx, sy, sz)`, the dump's own columns — the
/// `GUY` record on the block before the arrow's first and the `AMMO`
/// record's launch. Three facings, so a row that were a stored world
/// vector would fail on at least one.
#[test]
fn run256_s_bowman_arrows_leave_from_the_measured_bays() {
    type Row = (i8, u32, i32, i32, i32, i32, i32, i32, i32);
    const M: &[Row] = &[
        (
            crate::units::anim::ATTACK2,
            9,
            6792,
            32760,
            -999_686_144,
            92,
            6706,
            32751,
            256,
        ),
        (
            crate::units::anim::ATTACK2,
            9,
            6648,
            32760,
            -987_168_768,
            119,
            6562,
            32750,
            283,
        ),
        (
            crate::units::anim::ATTACK2,
            9,
            6696,
            32904,
            -885_391_360,
            107,
            6612,
            32882,
            271,
        ),
        (
            crate::units::anim::ATTACK1,
            12,
            6696,
            32904,
            -885_391_360,
            107,
            6610,
            32883,
            270,
        ),
        (
            crate::units::anim::ATTACK1,
            12,
            6792,
            32760,
            -999_686_144,
            92,
            6704,
            32753,
            255,
        ),
        // Chapter 103's bowman `1/9` on block 933 (run945b, item
        // 3271, `docs/GOLDEN.md` §139): facing 319°, offset (−59,
        // −65), where the two rows above alone gave (−59, −66) and
        // flew the arrow one frame short.
        (
            crate::units::anim::ATTACK1,
            12,
            15912,
            16200,
            -483_196_928,
            82,
            15853,
            16135,
            245,
        ),
        (
            crate::units::anim::ATTACK3,
            15,
            6648,
            32760,
            -987_168_768,
            119,
            6584,
            32743,
            283,
        ),
        (
            crate::units::anim::ATTACK3,
            15,
            6792,
            32760,
            -999_686_144,
            92,
            6727,
            32744,
            256,
        ),
    ];
    for &(anim, t, gx, gy, ga, gz, sx, sy, sz) in M {
        let got = launch_point(Pos::new(gx, gy), Angle(ga), 120, anim, t, 0);
        assert_eq!(
            (got.x, got.y),
            (sx, sy),
            "piece 120 anim {anim} t {t} facing {ga}"
        );
        assert_eq!(
            gz + release_dz(120, anim, t, 0).unwrap(),
            sz,
            "piece 120 anim {anim} dz"
        );
    }
}

/// **Every distinct launch point of run17's 27 Slinger stones**, piece
/// 32, reproduced exactly (item 1040): `(anim, starttime, figure x, y,
/// angle, figure z, sx, sy, sz)`, the dump's own columns — the `GUY`
/// record and the `AMMO` record on the stone's first block (the
/// Slingers stand while they throw). The key is the release event the
/// stone's launch frame names against the unit's `recharging` jump.
/// Twenty headings, so a stored world vector would fail on most.
#[test]
fn run17_s_slinger_stones_leave_from_the_measured_bays() {
    type Row = (i8, u32, i32, i32, i32, i32, i32, i32, i32);
    #[rustfmt::skip]
    const M: &[Row] = &[
        (crate::units::anim::ATTACK2, 22, 37176, 20760, -2116288512, -1, 37133, 20877, 150),
        (crate::units::anim::ATTACK2, 22, 37512, 20136, -1443561472, -12, 37391, 20163, 139),
        (crate::units::anim::ATTACK2, 22, 37656, 19992, -1478754304, -7, 37536, 20025, 144),
        (crate::units::anim::ATTACK2, 22, 37512, 19752, -1628569600, -23, 37403, 19812, 128),
        (crate::units::anim::ATTACK2, 22, 37656, 19992, -508821504, -7, 37604, 19879, 144),
        (crate::units::anim::ATTACK2, 22, 37656, 19992, 69140480, -7, 37709, 19879, 144),
        (crate::units::anim::ATTACK2, 22, 37512, 19752, 318177280, -23, 37599, 19663, 128),
        (crate::units::anim::ATTACK2, 22, 37512, 20136, 934674432, -12, 37636, 20149, 139),
        (crate::units::anim::ATTACK2, 22, 37656, 19992, 965083136, -7, 37779, 20012, 144),
        (crate::units::anim::ATTACK2, 22, 37512, 19752, 1141964800, -23, 37625, 19805, 128),
        (crate::units::anim::ATTACK2, 22, 38040, 17256, 654901248, 28, 38160, 17223, 179),
        (crate::units::anim::ATTACK2, 22, 38184, 17448, 530382848, 31, 38295, 17392, 182),
        (crate::units::anim::ATTACK2, 22, 38040, 17400, 593100800, 27, 38156, 17354, 178),
        (crate::units::anim::ATTACK2, 22, 38040, 17256, 936706048, 28, 38164, 17269, 179),
        (crate::units::anim::ATTACK2, 22, 38184, 17448, 723517440, 31, 38306, 17425, 182),
        (crate::units::anim::ATTACK2, 22, 38184, 17448, 438894592, 31, 38287, 17379, 182),
        (crate::units::anim::ATTACK2, 22, 38040, 17400, 507314176, 27, 38149, 17340, 178),
        (crate::units::anim::ATTACK2, 22, 39192, 17928, 1329725440, 55, 39287, 18008, 206),
        (crate::units::anim::ATTACK3, 16, 37512, 20136, -256573440, -12, 37431, 20047, 165),
        (crate::units::anim::ATTACK3, 16, 37512, 19752, 587202560, -23, 37569, 19646, 154),
        (crate::units::anim::ATTACK3, 16, 38040, 17400, 800587776, 27, 38126, 17316, 204),
        (crate::units::anim::ATTACK3, 16, 38040, 17256, 621740032, 28, 38103, 17154, 205),
        (crate::units::anim::ATTACK1, 21, 37512, 20136, 131006464, -12, 37592, 20082, 166),
        (crate::units::anim::ATTACK1, 21, 38040, 17400, 593100800, 27, 38136, 17408, 205),
    ];
    for &(anim, t, gx, gy, ga, gz, sx, sy, sz) in M {
        let got = launch_point(Pos::new(gx, gy), Angle(ga), 32, anim, t, 0);
        assert_eq!(
            (got.x, got.y),
            (sx, sy),
            "piece 32 anim {anim} t {t} facing {ga}"
        );
        assert_eq!(
            gz + release_dz(32, anim, t, 0).unwrap(),
            sz,
            "piece 32 anim {anim} dz"
        );
    }
}

/// run448's two javelins, from the `GUY` and `AMMO` records on each
/// round's first block (`docs/COMBAT.md` §70.2): the figure's point,
/// facing and `z`, then the round's `sx, sy, sz`. The rows themselves
/// are the packet's sweep of `get_position`; these are the dump's own
/// check on them.
#[test]
fn run448_s_javelins_leave_from_the_measured_bays() {
    type Row = (i8, u32, i32, i32, i32, i32, i32, i32, i32);
    #[rustfmt::skip]
    const M: &[Row] = &[
        (crate::units::anim::ATTACK1, 12, 6120, 28248, -1661468672, 578, 6028, 28300, 741),
        (crate::units::anim::ATTACK3, 27, 6360, 28488, -1532166144, 626, 6289, 28517, 782),
    ];
    for &(anim, t, gx, gy, ga, gz, sx, sy, sz) in M {
        let got = launch_point(Pos::new(gx, gy), Angle(ga), 33, anim, t, 0);
        assert_eq!((got.x, got.y), (sx, sy), "piece 33 anim {anim} t {t}");
        assert_eq!(gz + release_dz(33, anim, t, 0).unwrap(), sz, "piece 33 dz");
    }
    assert!(
        bay(33, crate::units::anim::ATTACK2, 6, 0).is_some(),
        "all three of the piece's events have a row"
    );
}

/// **Every distinct launch point of chapter sixty-four's Barks and
/// chapter sixty-five's Catapult** (item 2304, `docs/GOLDEN.md` §83):
/// run835's three Barks (`0/6`, `0/7` and the computer's `1/8`, piece
/// 273) at five headings, and run843's Catapult `0/9` (piece 567),
/// `(anim, starttime, figure x, y, angle, figure z, sx, sy, sz)` — the
/// `GUY` record and the `AMMO` record on the round's first block. The
/// rows were read off two packets (run839, run842), and so were the
/// Trireme's that fire beside them; these are the dump,
/// so the two are independent. Made to fail first: with the rows taken
/// out every round leaves the figure's square at its own `z`.
#[test]
fn run835_s_barks_and_run843_s_catapult_leave_from_their_release_nodes() {
    type Row = (i8, u32, i32, i32, i32, i32, i32, i32, i32);
    #[rustfmt::skip]
    const BARK: &[Row] = &[
        (crate::units::anim::ATTACK2, 2, 11640, 34680, 982056960, 0, 11707, 34671, 52), // 638 0/6
        (crate::units::anim::ATTACK2, 2, 12312, 34872, 1344339968, 0, 12374, 34898, 52), // 638 0/7
        (crate::units::anim::ATTACK2, 10, 11640, 34680, 982056960, 0, 11531, 34696, 52), // 646 0/6
        (crate::units::anim::ATTACK2, 10, 12312, 34872, 1344339968, 0, 12211, 34830, 52), // 646 0/7
        (crate::units::anim::ATTACK2, 17, 11640, 34680, 982056960, 0, 11614, 34681, 52), // 653 0/6
        (crate::units::anim::ATTACK2, 17, 12312, 34872, 1344339968, 0, 12289, 34861, 52), // 653 0/7
        (crate::units::anim::ATTACK2, 2, 13464, 35880, 494338048, 0, 13508, 35829, 52), // 658 1/8
        (crate::units::anim::ATTACK2, 2, 11640, 34680, 531824640, 0, 11687, 34631, 52), // 663 0/6
        (crate::units::anim::ATTACK2, 2, 12312, 34872, 787349504, 0, 12373, 34844, 52), // 663 0/7
        (crate::units::anim::ATTACK2, 10, 13464, 35880, 494338048, 0, 13393, 35963, 52), // 666 1/8
        (crate::units::anim::ATTACK2, 10, 11640, 34680, 531824640, 0, 11565, 34760, 52), // 671 0/6
        (crate::units::anim::ATTACK2, 10, 12312, 34872, 787349504, 0, 12213, 34919, 52), // 671 0/7
        (crate::units::anim::ATTACK2, 17, 13464, 35880, 494338048, 0, 13446, 35898, 52), // 673 1/8
        (crate::units::anim::ATTACK2, 17, 11640, 34680, 531824640, 0, 11621, 34697, 52), // 678 0/6
        (crate::units::anim::ATTACK2, 17, 12312, 34872, 787349504, 0, 12288, 34881, 52), // 678 0/7
        (crate::units::anim::ATTACK1, 2, 11640, 34680, 531824640, 0, 11687, 34631, 52), // 688 0/6
        (crate::units::anim::ATTACK2, 2, 12312, 34872, 494338048, 0, 12356, 34821, 52), // 688 0/7
        (crate::units::anim::ATTACK1, 10, 11640, 34680, 531824640, 0, 11565, 34760, 52), // 696 0/6
        (crate::units::anim::ATTACK2, 10, 12312, 34872, 494338048, 0, 12241, 34955, 52), // 696 0/7
        (crate::units::anim::ATTACK1, 17, 11640, 34680, 531824640, 0, 11621, 34697, 52), // 703 0/6
        (crate::units::anim::ATTACK2, 17, 12312, 34872, 494338048, 0, 12294, 34890, 52), // 703 0/7
        (crate::units::anim::ATTACK1, 2, 13464, 35880, 494338048, 0, 13508, 35829, 52), // 708 1/8
        (crate::units::anim::ATTACK1, 10, 13464, 35880, 494338048, 0, 13393, 35963, 52), // 716 1/8
        (crate::units::anim::ATTACK1, 17, 13464, 35880, 494338048, 0, 13446, 35898, 52), // 723 1/8
    ];
    for &(anim, t, gx, gy, ga, gz, sx, sy, sz) in BARK {
        let got = launch_point(Pos::new(gx, gy), Angle(ga), 273, anim, t, 0);
        assert_eq!(
            (got.x, got.y),
            (sx, sy),
            "piece 273 anim {anim} t {t} facing {ga}"
        );
        assert_eq!(
            gz + release_dz(273, anim, t, 0).unwrap_or(0),
            sz,
            "piece 273 dz"
        );
    }
    // run835's computer Trireme `1/6` (piece 290), whose rows are the
    // packet's since this item: 634's third key was a unit out.
    #[rustfmt::skip]
    const TRIREME: &[Row] = &[
        (crate::units::anim::ATTACK2, 5, 12408, 36216, 756678656, 0, 12448, 36196, 88), // 622
        (crate::units::anim::ATTACK2, 9, 12408, 36216, 756678656, 0, 12395, 36221, 88), // 626
        (crate::units::anim::ATTACK2, 17, 12408, 36216, 756678656, 0, 12349, 36244, 87), // 634
        (crate::units::anim::ATTACK1, 17, 12408, 36216, 756678656, 0, 12349, 36244, 87), // 713
    ];
    for &(anim, t, gx, gy, ga, gz, sx, sy, sz) in TRIREME {
        let got = launch_point(Pos::new(gx, gy), Angle(ga), 290, anim, t, 0);
        assert_eq!((got.x, got.y), (sx, sy), "piece 290 anim {anim} t {t}");
        assert_eq!(
            gz + release_dz(290, anim, t, 0).unwrap_or(0),
            sz,
            "piece 290 dz"
        );
    }
    // run843 block 818: `0/9`'s first round on the Barracks `1/2008`.
    let got = launch_point(
        Pos::new(34680, 24696),
        Angle(605_028_352),
        567,
        crate::units::anim::ATTACK2,
        12,
        0,
    );
    assert_eq!((got.x, got.y), (34655, 24716), "piece 567");
    assert_eq!(
        50 + release_dz(567, crate::units::anim::ATTACK2, 12, 0).unwrap_or(0),
        295,
        "piece 567 dz"
    );
}

/// run587's two arrows from 1/135, independent of the packet sweep
/// used to fit the bays (COMBAT §87). Both launch at the same facing.
#[test]
fn run587_s_yeoman_arrows_leave_the_bow_hand() {
    let pos = Pos::new(6408, 9960);
    let facing = Angle(-240_975_872);
    for (time, x, y, z) in [(4, 6364, 9890, 198), (22, 6376, 9885, 230)] {
        let at = launch_point(pos, facing, 129, crate::units::anim::ATTACK2, time, 0);
        assert_eq!((at.x, at.y), (x, y));
        assert_eq!(
            61 + release_dz(129, crate::units::anim::ATTACK2, time, 0).unwrap(),
            z
        );
    }
    for (anim, time) in [(11, 6), (11, 22), (12, 4), (12, 22), (13, 10), (13, 24)] {
        assert!(
            bay(129, anim, time, 0).is_some(),
            "every measured release event"
        );
    }
}

/// run912d's javelin from who=1's Elite Javelineers `1/42` on 12754
/// (item 2997), independent of run912e's packet sweep the bays were
/// fitted to: the figure at (6504, 8904), angle −600637440, `ATTACK2`
/// at frame 6; the dump's `AMMO` leaves from (6466, 8872).
#[test]
fn run912d_s_javelin_leaves_the_throwing_hand() {
    let at = launch_point(
        Pos::new(6504, 8904),
        Angle(-600_637_440),
        34,
        crate::units::anim::ATTACK2,
        6,
        0,
    );
    assert_eq!((at.x, at.y), (6466, 8872));
    for (anim, time) in [(11, 12), (12, 6), (13, 27)] {
        assert!(bay(34, anim, time, 0).is_some(), "every AttachPos row");
    }
}

/// run943c's arrow from who=1's Archers `1/32` on 10674 (item 3255),
/// independent of the packet sweep the bays were fitted to: the
/// figure at (5400, 31416), angle −1239220224, `ATTACK2` at frame 9;
/// the dump's `AMMO` leaves from (5316, 31436), `total_time` 18.
#[test]
fn run943c_s_arrow_leaves_the_bow_hand() {
    let at = launch_point(
        Pos::new(5400, 31416),
        Angle(-1_239_220_224),
        1529,
        crate::units::anim::ATTACK2,
        9,
        0,
    );
    assert_eq!((at.x, at.y), (5316, 31436));
    for (anim, time) in [(11, 12), (12, 9), (13, 15)] {
        assert!(
            bay(1529, anim, time, 0).is_some(),
            "every attack AttachPos row"
        );
    }
}

/// run991c's three Hwarang rounds (item 3365), independent of the
/// packet sweep the bays were fitted to: `1/74`'s `ATTACK1` at frame 6
/// from (9336, 30840) at −916717568, `1/76`'s from (9288, 30648) at
/// −979763200, and `1/75`'s `ATTACK3` at frame 10 from (9240, 30936)
/// at −872480768; the dump's `AMMO` leave from (9264, 30827), (9215,
/// 30643) and (9183, 30911). No planar [`Node`] fits the two `ATTACK1`
/// rounds at once.
#[test]
fn run991c_s_hwarang_arrows_leave_the_bow_hand() {
    for (x, y, facing, anim, time, want) in [
        (
            9336,
            30840,
            -916_717_568,
            crate::units::anim::ATTACK1,
            6,
            (9264, 30827),
        ),
        (
            9288,
            30648,
            -979_763_200,
            crate::units::anim::ATTACK1,
            6,
            (9215, 30643),
        ),
        (
            9240,
            30936,
            -872_480_768,
            crate::units::anim::ATTACK3,
            10,
            (9183, 30911),
        ),
    ] {
        let at = launch_point(Pos::new(x, y), Angle(facing), 132, anim, time, 0);
        assert_eq!((at.x, at.y), want);
    }
    for (anim, time) in [(11, 6), (11, 22), (12, 4), (12, 22), (13, 10), (13, 24)] {
        assert!(
            bay(132, anim, time, 0).is_some(),
            "every attack AttachPos row"
        );
    }
}

/// run943b's javelin from who=1's Javelineers `1/27` (item 3255),
/// independent of the packet sweep: the figure at (4872, 31272),
/// angle −895811584, `ATTACK1` at frame 12; the dump's `AMMO` leaves
/// from (4820, 31215) on block 10727, `total_time` 18.
#[test]
fn run943b_s_javelin_leaves_the_throwing_hand() {
    let at = launch_point(
        Pos::new(4872, 31272),
        Angle(-895_811_584),
        1441,
        crate::units::anim::ATTACK1,
        12,
        0,
    );
    assert_eq!((at.x, at.y), (4820, 31215));
    for (anim, time) in [(11, 12), (12, 6), (13, 27)] {
        assert!(
            bay(1441, anim, time, 0).is_some(),
            "every attack AttachPos row"
        );
    }
}

/// **The French Musketeers leave from piece 49's bays** (item 3691,
/// `docs/AI.md` §351): run1344b's rounds at seven, six and six facings
/// of each of the three heights, each the figure's `GUY` pose on the
/// block before the round's first print, reproduced at the dump's `sx,
/// sy` and `sz − z` by exactly one of the piece's three attack keys.
/// The first row is the word's: `1/37` on 4499, which this crate
/// launched from the figure's own square.
#[test]
fn run1344b_s_french_musketeers_leave_from_piece_49_s_bays() {
    // (x, y, facing, sx, sy, sz − z)
    #[rustfmt::skip]
    const ROWS: &[(i32, i32, i32, i32, i32, i32)] = &[
        (6072, 9480, 315_359_232, 6152, 9334, 176), // 1/37 on 4499
        (7464, 8760, -417_398_784, 7378, 8617, 176), // 1/34 on 4733
        (7272, 9672, -253_689_856, 7221, 9514, 176), // 1/36 on 4556
        (6840, 9192, -183_042_048, 6808, 9029, 176), // 1/22 on 4642
        (6648, 9048, -130_482_176, 6628, 8883, 176), // 1/31 on 4628
        (6504, 9192, -77_070_336, 6496, 9026, 176), // 1/38 on 4636
        (6264, 8712, -8_650_752, 6272, 8546, 176), // 1/47 on 4681
        (5832, 9384, 111_149_056, 5866, 9221, 176), // 1/32 on 4570
        (7464, 8760, -417_398_784, 7382, 8621, 178), // 1/34 on 4642
        (7032, 9480, -213_778_432, 6994, 9323, 178), // 1/36 on 4641
        (6552, 8520, -134_873_088, 6528, 8360, 178), // 1/46 on 4679
        (6552, 9048, -98_435_072, 6542, 8886, 178), // 1/26 on 4674
        (6072, 9480, 42_663_936, 6092, 9319, 178), // 1/37 on 4585
        (6552, 9720, 127_467_520, 6592, 9563, 178), // 1/22 on 4495
        (7464, 8760, -417_398_784, 7411, 8627, 218), // 1/34 on 4683
        (6840, 8904, -211_353_600, 6829, 8761, 218), // 1/46 on 4588
        (6840, 9624, -150_863_872, 6840, 9481, 218), // 1/24 on 4539
        (6408, 9672, -39_518_208, 6431, 9531, 218), // 1/22 on 4548
        (6024, 8760, 78_643_200, 6071, 8625, 218), // 1/37 on 4675
        (5640, 9336, 170_917_888, 5705, 9209, 218), // 1/30 on 4654
    ];
    for &(x, y, facing, sx, sy, dz) in ROWS {
        let keys: Vec<(i8, u32)> = [
            (crate::units::anim::ATTACK1, 1),
            (crate::units::anim::ATTACK2, 7),
            (crate::units::anim::ATTACK3, 4),
        ]
        .into_iter()
        .filter(|&(anim, t)| {
            let at = launch_point(Pos::new(x, y), Angle(facing), 49, anim, t, 0);
            (at.x, at.y) == (sx, sy) && release_dz(49, anim, t, 0) == Some(dz)
        })
        .collect();
        assert_eq!(keys.len(), 1, "({x}, {y}) at {facing}: keys {keys:?}");
    }
}

/// run971's two Musketeer rounds (piece 49, item 3336), the rows
/// [`MEASURED`] was once fitted to and [`BAYS`] keeps (item 3691):
/// `1/136`'s `ATTACK3` at frame 4 on 20374 and `1/54`'s `ATTACK1` at
/// frame 1 on 20378, `(anim, t, gx, gy, ga, gz, sx, sy, sz)` as the
/// dump prints them.
#[test]
fn run971_s_musketeer_rounds_leave_from_their_release_nodes() {
    type Row = (i8, u32, i32, i32, i32, i32, i32, i32, i32);
    #[rustfmt::skip]
    const ROWS: &[Row] = &[
        (crate::units::anim::ATTACK3, 4, 5448, 26856, -1_656_487_936, 504, 5333, 26970, 682),
        (crate::units::anim::ATTACK1, 1, 5544, 26808, -1_641_873_408, 495, 5426, 26889, 713),
    ];
    for &(anim, t, gx, gy, ga, gz, sx, sy, sz) in ROWS {
        let got = launch_point(Pos::new(gx, gy), Angle(ga), 49, anim, t, 0);
        assert_eq!((got.x, got.y), (sx, sy), "piece 49 anim {anim} t {t}");
        assert_eq!(
            gz + release_dz(49, anim, t, 0).unwrap_or(0),
            sz,
            "piece 49 dz"
        );
    }
}

/// **Piece 1531, `HEAVYARCHERS-NA`** (item 3375): run1001b's round of
/// `1/35`, `CHAR_ATTACK2` at frame 9 — the dump's own columns,
/// independent of run1001d's packet sweep the bays were fitted to.
#[test]
fn run1001b_s_heavy_archer_round_leaves_its_release_node() {
    let got = launch_point(
        Pos::new(9048, 31128),
        Angle(-1_464_008_704),
        1531,
        crate::units::anim::ATTACK2,
        9,
        0,
    );
    assert_eq!((got.x, got.y), (8976, 31176));
    assert_eq!(
        635 + release_dz(1531, crate::units::anim::ATTACK2, 9, 0).unwrap_or(0),
        799
    );
    for (anim, time) in [(11, 12), (12, 9), (13, 15)] {
        assert!(
            bay(1531, anim, time, 0).is_some(),
            "every attack AttachPos row"
        );
    }
}

/// **Piece 1531's bays against run1001c's rounds** (item 3375): `1/36`
/// and `1/37`, the Heavy Archers, at three facings — all three attack
/// keys, the figure's `x, y` and `angle` on the release block against
/// the round's `sx, sy`. Independent of run1001d's packet sweep the bays
/// were fitted to; the walk reaches only `CHAR_ATTACK2`'s.
#[test]
fn run1001c_s_heavy_archer_rounds_leave_piece_1531_s_bays() {
    for (anim, time, (gx, gy), facing, (sx, sy)) in [
        (11, 12, (9096, 30984), -1_696_006_144, (9045, 31055)),
        (11, 12, (9096, 30984), -673_775_616, (9020, 30939)),
        (11, 12, (9000, 31320), -565_313_536, (8933, 31262)),
        (12, 9, (9096, 30984), -673_775_616, (9023, 30938)),
        (12, 9, (9000, 31320), -565_313_536, (8936, 31262)),
        (13, 15, (9000, 31320), -1_610_022_912, (8947, 31360)),
        (13, 15, (9096, 30984), -673_775_616, (9045, 30941)),
        (13, 15, (9000, 31320), -565_313_536, (8958, 31269)),
    ] {
        let got = launch_point(Pos::new(gx, gy), Angle(facing), 1531, anim, time, 0);
        assert_eq!(
            (got.x, got.y),
            (sx, sy),
            "piece 1531 anim {anim} at {facing}"
        );
    }
}

/// **Piece 123's bays against run1011's rounds** (item 3385, `docs/AI.md`
/// §293): the Inca Heavy Archers `1/49`, `1/50` and `1/51` loosing at
/// the Nubians' `0/2002`, the figure's `x, y, z` and `angle` on the
/// round's first-printed block against its `sx, sy, sz`. Independent of
/// run1011c's packet sweep the rows were read from. Made to fail with
/// the rows keyed off: the rounds leave the figure's own point.
#[test]
fn run1011_s_inca_heavy_archer_rounds_leave_piece_123_s_bays() {
    for (anim, time, (gx, gy, gz), facing, (sx, sy, sz)) in [
        (13, 15, (6600, 31800, 626), -614_596_608, (6554, 31752, 790)),
        (12, 9, (6792, 31704, 609), -677_904_384, (6719, 31658, 773)),
        (12, 9, (5256, 31992, 603), -116_981_760, (5242, 31906, 767)),
    ] {
        let got = launch_point(Pos::new(gx, gy), Angle(facing), 123, anim, time, 0);
        assert_eq!(
            (got.x, got.y),
            (sx, sy),
            "piece 123 anim {anim} at {facing}"
        );
        assert_eq!(gz + release_dz(123, anim, time, 0).unwrap_or(0), sz);
    }
}

/// **Piece 275, the Caravel** (item 3633): four headings of each of its
/// nine rows' `get_position.py` sweeps on run1293's packet, `(anim,
/// starttime, degree, x, y)`, read the way
/// [`the_peltasts_bays_are_the_packet_s_sweep`] reads 1442's.
#[test]
fn the_caravel_s_bays_are_the_packet_s_sweep() {
    const S: &[(i8, u32, i64, i32, i32)] = &[
        (10, 5, 0, -66, -135),
        (10, 5, 97, 142, -49),
        (10, 5, 233, -68, 133),
        (10, 5, 300, -149, -10),
        (10, 8, 0, -66, -135),
        (10, 8, 97, 142, -49),
        (10, 8, 233, -68, 133),
        (10, 8, 300, -149, -10),
        (10, 13, 0, -65, -135),
        (10, 13, 97, 141, -48),
        (10, 13, 233, -68, 133),
        (10, 13, 300, -149, -11),
        (11, 5, 0, -66, -135),
        (11, 5, 97, 142, -49),
        (11, 5, 233, -68, 133),
        (11, 5, 300, -149, -10),
        (11, 8, 0, -66, -135),
        (11, 8, 97, 142, -49),
        (11, 8, 233, -68, 133),
        (11, 8, 300, -149, -10),
        (11, 13, 0, -65, -135),
        (11, 13, 97, 141, -48),
        (11, 13, 233, -68, 133),
        (11, 13, 300, -149, -11),
        (12, 5, 0, -66, -135),
        (12, 5, 97, 142, -49),
        (12, 5, 233, -68, 133),
        (12, 5, 300, -149, -10),
        (12, 8, 0, -66, -135),
        (12, 8, 97, 142, -49),
        (12, 8, 233, -68, 133),
        (12, 8, 300, -149, -10),
        (12, 13, 0, -65, -135),
        (12, 13, 97, 141, -48),
        (12, 13, 233, -68, 133),
        (12, 13, 300, -149, -11),
    ];
    for &(anim, time, deg, x, y) in S {
        let want = (deg + 180) % 360;
        let facing = (0..1u32 << 12)
            .map(|i| Angle((i << 20) as i32))
            .find(|&a| whole_degrees(a) == want)
            .expect("a facing at the degree");
        let b = bay(275, anim, time, 0).expect("every attack AttachPos row");
        let at = b.point(Pos::new(10_000, 10_000), facing);
        assert_eq!(
            (at.x - 10_000, at.y - 10_000),
            (x, y),
            "{anim} {time} {deg}"
        );
    }
}

/// **The Frigate's piece 293** (item 3643): four headings of each row's
/// `get_position.py` sweep on run1304's packet, `(anim, starttime,
/// degree, x, y)`, the degree the sweep's own column (180 off
/// [`whole_degrees`]); and the round run1301b prints, `1/29` at
/// (1896, 5352) facing 104464384 on `CHAR_ATTACK2`, leaving (1809, 5233).
#[test]
fn the_frigate_s_bays_are_the_packet_s_sweep() {
    const S: &[(i8, u32, i64, i32, i32)] = &[
        (11, 7, 0, 117, -11),
        (11, 7, 97, -3, 117),
        (11, 7, 233, -79, -87),
        (11, 7, 300, 49, -107),
        (12, 7, 0, 103, 106),
        (12, 7, 97, -118, 89),
        (12, 7, 188, -87, -119),
        (12, 7, 233, 22, -146),
        (12, 7, 300, 143, -36),
    ];
    for &(anim, time, deg, x, y) in S {
        let want = (deg + 180) % 360;
        let facing = (0..1u32 << 12)
            .map(|i| Angle((i << 20) as i32))
            .find(|&a| whole_degrees(a) == want)
            .expect("a facing at the degree");
        let b = bay(293, anim, time, 0).expect("every attack AttachPos row");
        let at = b.point(Pos::new(10_000, 10_000), facing);
        assert_eq!(
            (at.x - 10_000, at.y - 10_000),
            (x, y),
            "{anim} {time} {deg}"
        );
    }
    let at = launch_point(
        Pos::new(1896, 5352),
        Angle(104_464_384),
        293,
        crate::units::anim::ATTACK2,
        7,
        0,
    );
    assert_eq!((at.x, at.y), (1809, 5233));
    assert_eq!(release_dz(293, crate::units::anim::ATTACK2, 7, 0), Some(20));
}

/// **Piece 1442, the Native American Peltasts** (item 3287): four
/// headings of each row's `get_position.py` sweep on run943c's packet,
/// `(anim, starttime, degree, x, y)`, the degree `fast_angle_to_degrees`'
/// (the sweep's own column, 180 off [`whole_degrees`]).
#[test]
fn the_peltasts_bays_are_the_packet_s_sweep() {
    const S: &[(i8, u32, i64, i32, i32)] = &[
        (11, 12, 0, -43, 64),
        (11, 12, 97, -58, -50),
        (11, 12, 233, 77, -4),
        (11, 12, 300, 34, 69),
        (12, 6, 0, 0, 57),
        (12, 6, 97, -56, -6),
        (12, 6, 233, 45, -34),
        (12, 6, 300, 49, 28),
        (13, 27, 0, -20, 36),
        (13, 27, 97, -33, -24),
        (13, 27, 233, 41, -5),
        (13, 27, 300, 21, 35),
    ];
    for &(anim, time, deg, x, y) in S {
        let want = (deg + 180) % 360;
        let facing = (0..1u32 << 12)
            .map(|i| Angle((i << 20) as i32))
            .find(|&a| whole_degrees(a) == want)
            .expect("a facing at the degree");
        let b = bay(1442, anim, time, 0).expect("every attack AttachPos row");
        let at = b.point(Pos::new(10_000, 10_000), facing);
        assert_eq!(
            (at.x - 10_000, at.y - 10_000),
            (x, y),
            "{anim} {time} {deg}"
        );
    }
}

/// **The Maya Bowmen's piece 824** (item 3600): four headings of each
/// attack row's sweep off run1247's packet, the way
/// [`the_peltasts_bays_are_the_packet_s_sweep`] reads 1442's — and the
/// rows are piece 473's, the Archers', key for key and row for row.
#[test]
fn the_maya_bowmen_s_bays_are_the_packet_s_sweep_and_piece_473_s() {
    const S: &[(i8, u32, i64, i32, i32)] = &[
        (11, 12, 0, 1, 88),
        (11, 12, 97, -88, -9),
        (11, 12, 233, 69, -54),
        (11, 12, 300, 77, 42),
        (12, 9, 0, 0, 87),
        (12, 9, 97, -86, -10),
        (12, 9, 233, 70, -52),
        (12, 9, 300, 75, 43),
        (13, 15, 0, -9, 66),
        (13, 15, 97, -64, -17),
        (13, 15, 233, 58, -32),
        (13, 15, 300, 52, 41),
    ];
    for &(anim, time, deg, x, y) in S {
        let want = (deg + 180) % 360;
        let facing = (0..1u32 << 12)
            .map(|i| Angle((i << 20) as i32))
            .find(|&a| whole_degrees(a) == want)
            .expect("a facing at the degree");
        let b = bay(824, anim, time, 0).expect("every attack AttachPos row");
        let at = b.point(Pos::new(10_000, 10_000), facing);
        assert_eq!(
            (at.x - 10_000, at.y - 10_000),
            (x, y),
            "{anim} {time} {deg}"
        );
        assert_eq!(Some(b), bay(473, anim, time, 0), "{anim} {time}");
    }
}

/// **The Umpakati's pieces 43 and 44** (item 3591): four headings of each
/// attack row's sweep off run1238c's packet, the way
/// [`the_peltasts_bays_are_the_packet_s_sweep`] reads 1442's, and the
/// four rounds run1238b prints (`AMMO=5`, `sx, sy, sz` against the
/// figure's pose on the block before the round's first print).
#[test]
fn the_umpakati_s_bays_are_the_packet_s_sweep_and_run1238b_s_rounds() {
    const S: &[(i8, u32, i64, i32, i32)] = &[
        (11, 12, 0, -33, 65),
        (11, 12, 97, -61, -41),
        (11, 12, 233, 72, -12),
        (11, 12, 300, 39, 61),
        (12, 6, 0, 13, 50),
        (12, 6, 97, -51, 6),
        (12, 6, 233, 32, -40),
        (12, 6, 300, 49, 13),
        (13, 27, 0, -14, 40),
        (13, 27, 97, -38, -19),
        (13, 27, 233, 41, -12),
        (13, 27, 300, 27, 32),
    ];
    for &(anim, time, deg, x, y) in S {
        let want = (deg + 180) % 360;
        let facing = (0..1u32 << 12)
            .map(|i| Angle((i << 20) as i32))
            .find(|&a| whole_degrees(a) == want)
            .expect("a facing at the degree");
        // Piece 44, the Yangombi Umpakati, sweeps identically.
        for piece in [43, 44] {
            let b = bay(piece, anim, time, 0).expect("every attack AttachPos row");
            let at = b.point(Pos::new(10_000, 10_000), facing);
            assert_eq!(
                (at.x - 10_000, at.y - 10_000),
                (x, y),
                "{piece} {anim} {time} {deg}"
            );
        }
    }
    // `(shooter, anim, time, figure, z, facing, the round's sx sy sz)`.
    type Round = (&'static str, i8, u32, (i32, i32), i32, i32, (i32, i32, i32));
    const R: &[Round] = &[
        (
            "1/86",
            12,
            6,
            (6792, 8520),
            288,
            283_836_416,
            (6799, 8469, 475),
        ),
        (
            "1/87",
            11,
            12,
            (6936, 8232),
            311,
            273_154_048,
            (6992, 8185, 496),
        ),
        (
            "1/90",
            11,
            12,
            (6024, 8808),
            185,
            -649_068_544,
            (5990, 8743, 370),
        ),
        (
            "1/91",
            11,
            12,
            (5496, 9144),
            85,
            -292_028_416,
            (5498, 9071, 270),
        ),
    ];
    for &(who, anim, time, (x, y), z, facing, want) in R {
        let at = launch_point(Pos::new(x, y), Angle(facing), 43, anim, time, 0);
        let dz = release_dz(43, anim, time, 0).expect("a bay");
        assert_eq!((at.x, at.y, z + dz), want, "{who}");
    }
}

/// **The Archers' piece 473** (item 3592): four headings of each attack
/// row's sweep off run1238c's packet (`get_position.py … sweep 473 0
/// <anim> <time>`), and the sweep's `z` as the release height. Piece
/// 120's `Bay`s, at the same keys, miss 28, 124 and 60 of the 361
/// headings (`tools/recomp/fit_bay.py --check`), so the rows are the
/// piece's own.
#[test]
fn the_archers_bays_are_the_packet_s_sweep() {
    const S: &[(i8, u32, i64, i32, i32)] = &[
        (11, 12, 0, 1, 88),
        (11, 12, 97, -88, -9),
        (11, 12, 233, 69, -54),
        (11, 12, 300, 77, 42),
        (12, 9, 0, 0, 87),
        (12, 9, 97, -86, -10),
        (12, 9, 233, 70, -52),
        (12, 9, 300, 75, 43),
        (13, 15, 0, -9, 66),
        (13, 15, 97, -64, -17),
        (13, 15, 233, 58, -32),
        (13, 15, 300, 52, 41),
    ];
    for &(anim, time, deg, x, y) in S {
        let want = (deg + 180) % 360;
        let facing = (0..1u32 << 12)
            .map(|i| Angle((i << 20) as i32))
            .find(|&a| whole_degrees(a) == want)
            .expect("a facing at the degree");
        let b = bay(473, anim, time, 0).expect("every attack AttachPos row");
        let at = b.point(Pos::new(10_000, 10_000), facing);
        assert_eq!(
            (at.x - 10_000, at.y - 10_000),
            (x, y),
            "{anim} {time} {deg}"
        );
    }
    for (anim, time, dz) in [(11, 12, 163), (12, 9, 164), (13, 15, 164)] {
        assert_eq!(release_dz(473, anim, time, 0), Some(dz), "{anim} {time}");
    }
}

/// **The Persian Peltasts' piece 1794 and the Mahout's piece 212**
/// (item 3555): four headings of each attack row's sweep off run1007b's
/// packet (`get_position.py … sweep <piece> <node> <anim> <time>`), the
/// way [`the_peltasts_bays_are_the_packet_s_sweep`] reads 1442's.
#[test]
fn the_persian_peltasts_and_the_mahouts_bays_are_the_packet_s_sweep() {
    const S: &[(i32, i8, u32, i64, i32, i32)] = &[
        (1794, 11, 12, 0, -38, 60),
        (1794, 11, 12, 97, -55, -45),
        (1794, 11, 12, 233, 71, -5),
        (1794, 11, 12, 300, 32, 63),
        (1794, 12, 6, 0, -1, 50),
        (1794, 12, 6, 97, -50, -7),
        (1794, 12, 6, 233, 41, -29),
        (1794, 12, 6, 300, 43, 26),
        (1794, 13, 27, 0, -21, 35),
        (1794, 13, 27, 97, -32, -25),
        (1794, 13, 27, 233, 41, -3),
        (1794, 13, 27, 300, 19, 36),
        (212, 10, 16, 0, 29, 87),
        (212, 10, 16, 97, -90, 19),
        (212, 10, 16, 233, 51, -76),
        (212, 10, 16, 300, 90, 17),
        (212, 11, 16, 0, 0, 71),
        (212, 11, 16, 97, -71, -8),
        (212, 11, 16, 233, 56, -43),
        (212, 11, 16, 300, 62, 35),
        (212, 12, 16, 0, 17, -7),
        (212, 12, 16, 97, 5, 18),
        (212, 12, 16, 233, -16, -9),
        (212, 12, 16, 300, 2, -19),
        (212, 13, 16, 0, 18, 60),
        (212, 13, 16, 97, -62, 10),
        (212, 13, 16, 233, 37, -51),
        (212, 13, 16, 300, 61, 14),
        (212, 14, 16, 0, 18, 79),
        (212, 14, 16, 97, -81, 8),
        (212, 14, 16, 233, 52, -62),
        (212, 14, 16, 300, 77, 23),
    ];
    for &(piece, anim, time, deg, x, y) in S {
        let want = (deg + 180) % 360;
        let facing = (0..1u32 << 12)
            .map(|i| Angle((i << 20) as i32))
            .find(|&a| whole_degrees(a) == want)
            .expect("a facing at the degree");
        let node = if piece == 212 { 1 } else { 0 };
        let b = bay(piece, anim, time, node).expect("every attack AttachPos row");
        let at = b.point(Pos::new(10_000, 10_000), facing);
        assert_eq!(
            (at.x - 10_000, at.y - 10_000),
            (x, y),
            "{piece} {anim} {time} {deg}"
        );
    }
}

#[test]
fn run109_launch_points_are_reproduced_to_the_unit() {
    const M: &[(i32, i32, i32, i8, u32, i32, i32)] = &[
        (
            4680,
            29928,
            -1_408_303_104,
            crate::units::anim::ATTACK3,
            10,
            4613,
            29951,
        ),
        (
            4776,
            30168,
            -1_348_206_592,
            crate::units::anim::ATTACK2,
            4,
            4708,
            30215,
        ),
        (
            4680,
            29928,
            -1_408_303_104,
            crate::units::anim::ATTACK3,
            24,
            4620,
            29954,
        ),
        (
            4776,
            30168,
            -1_348_206_592,
            crate::units::anim::ATTACK2,
            22,
            4703,
            30204,
        ),
        (
            4680,
            29928,
            -1_408_303_104,
            crate::units::anim::ATTACK1,
            6,
            4609,
            29969,
        ),
        (
            4584,
            29784,
            -1_449_000_960,
            crate::units::anim::ATTACK2,
            4,
            4523,
            29840,
        ),
        (
            4680,
            29928,
            -1_408_303_104,
            crate::units::anim::ATTACK1,
            22,
            4609,
            29969,
        ),
    ];
    for &(gx, gy, ga, anim, t, sx, sy) in M {
        let got = launch_point(Pos::new(gx, gy), Angle(ga), 127, anim, t, 0);
        assert_eq!(
            (got.x, got.y),
            (sx, sy),
            "anim {anim} t {t} from ({gx},{gy}) facing {ga}"
        );
    }
}

/// run982's rounds (item 3347): `(piece, anim, starttime, guy x, y, z,
/// angle, sx, sy, sz)`, the dump's own columns, reproduced to the unit —
/// the Crossbowman's three. The Cavalry Archer's three are
/// `pivot::tests::run982_s_cavalry_archer_rounds_fit_piece_138_s_pivot_rows`
/// since item 3633.
#[test]
fn run982_s_crossbow_and_cavalry_archer_launches_are_reproduced_to_the_unit() {
    type Round = (i32, i8, u32, i32, i32, i32, i32, i32, i32, i32);
    const M: &[Round] = &[
        (
            122,
            crate::units::anim::ATTACK2,
            3,
            10008,
            30984,
            573,
            -1_120_927_744,
            9943,
            30974,
            707,
        ),
        (
            122,
            crate::units::anim::ATTACK1,
            5,
            9624,
            31176,
            603,
            -1_057_882_112,
            9540,
            31165,
            769,
        ),
        (
            122,
            crate::units::anim::ATTACK3,
            6,
            9672,
            30984,
            597,
            -1_130_299_392,
            9596,
            30977,
            758,
        ),
    ];
    for &(piece, anim, t, gx, gy, gz, ga, sx, sy, sz) in M {
        let got = launch_point(Pos::new(gx, gy), Angle(ga), piece, anim, t, 0);
        let z = gz + release_dz(piece, anim, t, 0).unwrap_or(0);
        assert_eq!(
            (got.x, got.y, z),
            (sx, sy, sz),
            "piece {piece} anim {anim} t {t}"
        );
    }
}

/// A piece nothing has measured keeps the old behaviour exactly.
#[test]
fn an_unmeasured_piece_launches_from_the_unit() {
    let p = Pos::new(1234, 5678);
    assert_eq!(
        launch_point(p, Angle(0x1234_5678), 32, crate::units::anim::ATTACK1, 6, 0),
        p
    );
    assert_eq!(
        launch_point(p, Angle(0), 127, crate::units::anim::ATTACK1, 7, 0),
        p
    );
}

/// The table is the install's own release events and no others — the
/// key is `rondata::artdata::release_frame`'s frame, so a row this
/// crate cannot reach is a row that will never fire.
///
/// Piece **127** moved to [`BAYS`] after a whole-degree sweep (item 4365); **472**,
/// chapter two's bowmen, three keys from run112's own `AMMO` records
/// (item 485, §41.3), after run1579's (item 5007). The slingers', **384**, were two keys from the same
/// records and a third from run1603's packet round (item 4256,
/// `docs/CLIENT_INPUT.md` §15.1); they are [`BAYS`] rows since run1615b's
/// sweep (item 4277, §25). The Trireme's
/// three, **290**, were rows here from run127's (item 542, §50.2) and
/// are [`BAYS`] rows since run437 turned them (item 1200); their keys
/// are 5, 9 and 17 because the frame is `starttime / 67` (§50.1):
/// under the old `× 3 / 200` the first and third would be 6 and 18,
/// keys the event walk never reaches. **49**, the Musketeer's two from
/// run971 (item 3336), are [`BAYS`] rows since run1344b's 92 rounds
/// turned them (item 3691). **122**, the
/// Crossbowman's three, were run982's (item 3347): keys 5, 3 and 6; they
/// are [`BAYS`] rows since run1579's sweep (item 4517). The
/// Dragoon's, **139**, left for `pivot::RELEASES` (item 3359), the
/// Cavalry Archer's, **138**, too (item 3633), and the Horse Archer's,
/// **842** (item 3338), for `pivot::SAME_AS` (item 3658).
#[test]
fn the_table_is_every_release_event_a_capture_has_measured() {
    let mut keys: Vec<(i32, i8, u32)> = MEASURED.iter().map(|(p, a, t, _)| (*p, *a, *t)).collect();
    keys.sort_unstable();
    assert_eq!(keys, vec![], "item 5007 moved 472's three to BAYS");
}

/// **Every launch point run112 recorded**, and the error in each
/// (`docs/COMBAT.md` §41.3).
///
/// Chapter two's capture asks for `AMMO=5`, so `AmmoData::log_data`
/// prints each arrow's `sx, sy, sz` on the block it is created; the
/// nine below are every arrow of the golden window. The columns are
/// the dump's own — the shooter's guy position and angle from the
/// `UNITDATA`/`GUY` blocks of the same block, `sx, sy` from the
/// `AMMO` record beside them.
///
/// **Unlike run109's nine, three of these are a unit or two out.**
/// A single `(bearing, radius)` turned by the yaw cannot hit all
/// three of `(472, ATTACK1, 12)`'s rows at once — the original
/// rotates a float vector with a height in it — so the error is
/// pinned per row rather than asserted away. It may only shrink: a
/// table that drifts, or a model that improves, fails here. Nothing
/// integral depends on the residue, because the flight time is a
/// truncated `dist / proj_speed` and a unit of distance moves it
/// only across a boundary; the consequence the fix is measured on is
/// the impact *frame*, which `rondata::diff`'s chapter-two widening
/// puts on the dump's own for every arrow whose node is here.
#[test]
fn run112_launch_points_are_reproduced_to_within_a_unit() {
    /// `(gpiece, anim, starttime, guy x, guy y, guy angle, sx, sy,
    /// Manhattan error)` — the dump's own columns.
    type Row = (i32, i8, u32, i32, i32, i32, i32, i32, i32);
    const M: &[Row] = &[
        (
            472,
            crate::units::anim::ATTACK2,
            9,
            888,
            7800,
            1_131_216_896,
            975,
            7806,
            0,
        ),
        (
            472,
            crate::units::anim::ATTACK2,
            9,
            888,
            7800,
            1_466_499_072,
            961,
            7846,
            0,
        ),
        (
            472,
            crate::units::anim::ATTACK1,
            12,
            1032,
            7800,
            1_137_115_136,
            1120,
            7804,
            0,
        ),
        (
            472,
            crate::units::anim::ATTACK1,
            12,
            1032,
            7800,
            1_530_593_280,
            1103,
            7853,
            0,
        ),
        (
            472,
            crate::units::anim::ATTACK1,
            12,
            936,
            7944,
            1_390_804_992,
            1017,
            7979,
            0,
        ),
        (
            472,
            crate::units::anim::ATTACK3,
            15,
            936,
            7944,
            1_073_741_824,
            1002,
            7953,
            0,
        ),
        (
            384,
            crate::units::anim::ATTACK2,
            22,
            1224,
            8184,
            948_568_064,
            1347,
            8201,
            0,
        ),
        (
            384,
            crate::units::anim::ATTACK2,
            22,
            936,
            8088,
            983_498_752,
            1058,
            8112,
            0,
        ),
        (
            384,
            crate::units::anim::ATTACK1,
            21,
            1320,
            8328,
            862_191_616,
            1406,
            8373,
            0,
        ),
    ];
    let mut exact = 0;
    for &(gp, anim, t, gx, gy, ga, sx, sy, err) in M {
        let got = launch_point(Pos::new(gx, gy), Angle(ga), gp, anim, t, 0);
        assert_eq!(
            (got.x - sx).abs() + (got.y - sy).abs(),
            err,
            "piece {gp} anim {anim} t {t} from ({gx},{gy}) facing {ga}:                  want ({sx},{sy}), got ({},{})",
            got.x,
            got.y
        );
        exact += i32::from(err == 0);
    }
    // Six of the nine are exact, and none of the rest is more than
    // two units of Manhattan distance out. A model that fits all
    // nine exactly may re-pin every `err` to zero; nothing may
    // raise one.
    assert_eq!(exact, 9, "the number of exactly reproduced rows fell");
}

/// **The Dromon's rounds leave from piece 274's bays** (item 3616,
/// `docs/AI.md` §327): every round run1260b prints from its first
/// block, the Dromon `1/24` sailing north at facing 0 on an
/// `EXPLORETOORDER` and firing at the Farm `0/2004` on
/// `CHAR_ATTACKWALK` — the hull's `GUY` point on that block, the key
/// the swing's frame names, and the dump's own `sx, sy, sz`. The same
/// three offsets come round every 25-frame swing.
#[test]
fn run1260b_s_dromon_rounds_leave_from_piece_274_s_bays() {
    // (block, swing frame, hull x, hull y, sx, sy, sz)
    const M: &[(i32, u32, i32, i32, i32, i32, i32)] = &[
        (4499, 10, 2808, 6088, 2809, 6079, 52),
        (4506, 17, 2808, 5668, 2807, 5575, 52),
        (4516, 2, 2808, 5068, 2808, 4881, 52),
        (4524, 10, 2808, 4588, 2809, 4579, 52),
        (4531, 17, 2808, 4168, 2807, 4075, 52),
    ];
    for &(block, t, x, y, sx, sy, sz) in M {
        let got = launch_point(
            Pos::new(x, y),
            Angle(0),
            274,
            crate::units::anim::ATTACKWALK,
            t,
            0,
        );
        assert_eq!((got.x, got.y), (sx, sy), "block {block} t {t}");
        assert_eq!(
            release_dz(274, crate::units::anim::ATTACKWALK, t, 0),
            Some(sz),
            "block {block}"
        );
    }
}

/// **run1270's Inca Archers loose from piece 825's bays** (item 3617):
/// who=1's three rounds at the Scout `0/0` over 5327..5342, `(shooter,
/// first block, anim, guy x, guy y, guy z, angle, sx, sy, sz)` off the
/// `GUY` and `AMMO` records on the round's first block.
#[test]
fn run1270_s_inca_archers_loose_from_piece_825_s_bays() {
    type Round = (&'static str, i32, i8, i32, i32, i32, i32, i32, i32, i32);
    const M: &[Round] = &[
        (
            "1/58",
            5328,
            crate::units::anim::ATTACK1,
            7224,
            8952,
            251,
            477_233_152,
            7278,
            8882,
            414,
        ),
        (
            "1/73",
            5332,
            crate::units::anim::ATTACK1,
            7080,
            9000,
            240,
            505_610_240,
            7138,
            8933,
            403,
        ),
        (
            "1/74",
            5343,
            crate::units::anim::ATTACK3,
            7080,
            8376,
            308,
            683_016_192,
            7140,
            8347,
            472,
        ),
    ];
    for &(who, block, anim, x, y, z, angle, sx, sy, sz) in M {
        let time = [
            (crate::units::anim::ATTACK1, 12),
            (crate::units::anim::ATTACK2, 9),
            (crate::units::anim::ATTACK3, 15),
        ]
        .iter()
        .find(|k| k.0 == anim)
        .expect("an attack key")
        .1;
        let got = launch_point(Pos::new(x, y), Angle(angle), 825, anim, time, 0);
        let dz = release_dz(825, anim, time, 0).expect("a bay");
        assert_eq!((got.x, got.y, z + dz), (sx, sy, sz), "{who} block {block}");
    }
}

/// **Every trireme launch point run127 recorded on its first two
/// volleys**, both ships (`docs/COMBAT.md` §50.2). The columns are the
/// dump's own: the hull's position and angle from its `UNITDATA`, and
/// `sx, sy, sz` from the `AMMO` record on the block each round first
/// prints. Both ships hold the same broadside facing, so this pins the
/// three nodes at one facing, exactly; run437's rows below turn them
/// (item 1200).
#[test]
fn run127_trireme_rounds_leave_from_the_keel() {
    /// `(block, hull x, hull y, starttime, sx, sy, sz)`.
    const M: &[(i32, i32, i32, u32, i32, i32, i32)] = &[
        (622, 12408, 35832, 5, 12445, 35807, 88),
        (626, 12408, 35832, 9, 12396, 35839, 88),
        (634, 12408, 35832, 17, 12352, 35867, 87),
        (640, 11640, 34680, 5, 11677, 34655, 88),
        (644, 11640, 34680, 9, 11628, 34687, 88),
        (652, 11640, 34680, 17, 11584, 34715, 87),
    ];
    for &(block, x, y, t, sx, sy, sz) in M {
        for anim in [crate::units::anim::ATTACK1, crate::units::anim::ATTACK2] {
            let got = launch_point(Pos::new(x, y), Angle(671_481_856), 290, anim, t, 0);
            assert_eq!((got.x, got.y), (sx, sy), "block {block} t {t}");
            assert_eq!(release_dz(290, anim, t, 0), Some(sz), "block {block}");
        }
    }
}

/// **run437's trireme `0/6` at 176°** (item 1200, `docs/GOLDEN.md`
/// §50): the same three nodes on another whole degree, `(block, guy x,
/// guy y, starttime, sx, sy)` off the `GUY` record and the `AMMO`
/// record on the round's first block — every one of its 87 rounds is
/// one of these three offsets. The planar rows put the third a unit or
/// two off here (`(−1, +2)` on block 1449), and one of its flights on
/// 1448 a frame long. Made to fail with the rows back in `MEASURED`.
#[test]
fn run437_trireme_rounds_turn_with_the_hull() {
    const M: &[(i32, i32, i32, u32, i32, i32)] = &[
        (1437, 34872, 15864, 5, 34875, 15909),
        (1441, 34872, 15864, 9, 34872, 15850),
        (1449, 34872, 15864, 17, 34870, 15798),
    ];
    for &(block, x, y, t, sx, sy) in M {
        let got = launch_point(
            Pos::new(x, y),
            Angle(2_100_559_872),
            290,
            crate::units::anim::ATTACK2,
            t,
            0,
        );
        assert_eq!((got.x, got.y), (sx, sy), "block {block} t {t}");
    }
}

/// **The Biplane's two guns, piece 237** (item 1200, `docs/GOLDEN.md`
/// §50): run437's rounds at four of the eleven whole degrees,
/// `(block, guy x, guy y, guy angle, node, sx, sy)` — the `GUY` record
/// and the `AMMO` record on the round's first block. Made to fail with
/// the rows out of `GUNS`: the rounds leave from the figure.
#[test]
fn run875_biplane_rounds_leave_from_the_589_guns() {
    for &(x, y, a, node, sx, sy) in &[
        (37463, 16578, -590_544_896, 0, 37377, 16525),
        (37463, 16578, -590_544_896, 1, 37392, 16506),
        (37379, 16508, -590_020_608, 0, 37293, 16455),
        (37379, 16508, -590_020_608, 1, 37308, 16436),
    ] {
        let got = launch_point(
            Pos::new(x, y),
            Angle(a),
            589,
            crate::units::anim::ATTACK2,
            1,
            node,
        );
        assert_eq!((got.x, got.y), (sx, sy), "node {node} at {x}");
        assert_eq!(
            release_dz(589, crate::units::anim::ATTACK2, 1, node),
            Some(39)
        );
    }
}

#[test]
fn run437_biplane_rounds_leave_from_its_nose_guns() {
    const M: &[(i32, i32, i32, i32, i8, i32, i32)] = &[
        (965, 42715, 17577, -816_583_618, 0, 42616, 17553),
        (965, 42715, 17577, -816_583_618, 1, 42625, 17531),
        (1055, 40013, 17031, 1_393_562_276, 0, 40109, 17065),
        (1055, 40013, 17031, 1_393_562_276, 1, 40098, 17087),
        (1608, 42763, 17091, -1_234_463_660, 0, 42668, 17128),
        (1608, 42763, 17091, -1_234_463_660, 1, 42663, 17104),
        (1614, 42500, 17145, -1_224_702_464, 0, 42405, 17180),
        (1614, 42500, 17145, -1_224_702_464, 1, 42399, 17156),
    ];
    for &(block, x, y, a, node, sx, sy) in M {
        let got = launch_point(
            Pos::new(x, y),
            Angle(a),
            237,
            crate::units::anim::ATTACK2,
            1,
            node,
        );
        assert_eq!((got.x, got.y), (sx, sy), "block {block} node {node}");
        assert_eq!(
            release_dz(237, crate::units::anim::ATTACK2, 1, node),
            Some(39)
        );
    }
}

/// **Row 83's Biplane and row 48's Javelineers leave from the swept
/// rows** (item 4759, `docs/RECGAME.md` §12.3, §14.3): run1784's `2/117`
/// (Biplane, `TI` 287, air) on 4007, its figure at (11503, 27403) facing
/// 982,157,039 (82°), node 0 to (11601, 27376); run1848's `1/41`
/// (Javelineers on the Mongol piece, `TI` 83, land) on 5607 at (16008, 10200) facing
/// −1,601,896,448, `CHAR_ATTACK2` frame 6, to (15971, 10234), 170 over;
/// and `1/47` at (16248, 10920) facing −597,032,960, `CHAR_ATTACK3`
/// frame 27, to (16235, 10881), 156 over — theirs' ammo ranges on those
/// states. Made to fail with the rows before the sweep: the Biplane's
/// y 27377, `1/41`'s x 15972 and `1/47`'s height 159.
#[test]
fn row_83_s_biplane_and_row_48_s_javelins_leave_from_the_swept_rows() {
    use crate::units::anim::{ATTACK2, ATTACK3};
    // (piece, anim, starttime, node, x, y, facing, sx, sy, dz)
    type Row = (i32, i8, u32, i8, i32, i32, i32, i32, i32, i32);
    let rows: [Row; 3] = [
        (
            237,
            ATTACK2,
            1,
            0,
            11503,
            27403,
            982_157_039,
            11601,
            27376,
            39,
        ),
        (
            1089,
            ATTACK2,
            6,
            0,
            16008,
            10200,
            -1_601_896_448,
            15971,
            10234,
            170,
        ),
        (
            1089,
            ATTACK3,
            27,
            0,
            16248,
            10920,
            -597_032_960,
            16235,
            10881,
            156,
        ),
    ];
    for (piece, anim, start, node, x, y, facing, sx, sy, dz) in rows {
        let at = launch_point(Pos::new(x, y), Angle(facing), piece, anim, start, node);
        assert_eq!((at.x, at.y), (sx, sy), "{piece} ({anim}, {start})");
        assert_eq!(
            release_dz(piece, anim, start, node),
            Some(dz),
            "{piece} ({anim}, {start})"
        );
    }
}

/// **Row 43's Slinger stones on 3191 and 3192 leave where theirs do**
/// (item 4547, `docs/RECGAME.md` §12.3): who=2's Slingers `2/30` at
/// (8472, 23832), facing 570,228,736, and `2/29` at (8616, 24024), facing
/// 448,200,704, both on piece 736 (`32 + 2 × 0x160`) and `CHAR_ATTACK1`
/// frame 21, from (8571, 23834) and (8714, 24012), 174 over the figure, in
/// run1787's ammo ranges. With no row they left the figure's own square.
#[test]
fn row_43_s_slinger_stones_leave_from_theirs_point() {
    for (x, y, facing, want) in [
        (8472, 23832, 570_228_736, (8571, 23834)),
        (8616, 24024, 448_200_704, (8714, 24012)),
    ] {
        let p = launch_point(
            Pos::new(x, y),
            Angle(facing),
            736,
            crate::units::anim::ATTACK1,
            21,
            0,
        );
        assert_eq!((p.x, p.y), want);
    }
    assert_eq!(
        release_dz(736, crate::units::anim::ATTACK1, 21, 0),
        Some(174)
    );
}

/// **Piece 736's rows agree with the original at every heading** (item
/// 4547): `$RON_BAY_SWEEPS_4547` is the directory holding
/// `sweep-736-0-<anim>-<time>.txt` for the piece's three keys, outside git
/// (`~/ron-data/lab-experiments/2026-11-22-item-4547/sweeps/`), written by
/// `init_position` and then `get_position` on run1579's packet. `fit_bay.py`
/// finds piece 1440's regions to the point (534, 319 and 28 lattice
/// points), so the rows are 1440's centroids.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_piece_736() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_4547") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_4547 (item 4547's oracle, run1579)");
        return;
    };
    let (mut rows, mut off) = (0, Vec::new());
    for (a, t) in [
        (crate::units::anim::ATTACK1, 21),
        (crate::units::anim::ATTACK2, 22),
        (crate::units::anim::ATTACK3, 16),
    ] {
        let b = bay(736, a, t, 0).expect("piece 736's bay");
        let path = format!("{dir}/sweep-736-0-{a}-{t}.txt");
        let table = std::fs::read_to_string(&path).expect("RON_BAY_SWEEPS_4547");
        for line in table.lines() {
            let f: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((f[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (f[2], f[3], f[4]) {
                off.push(format!(
                    "a{a} t{t} deg {}: {x},{y} against {},{}",
                    f[0], f[2], f[3]
                ));
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 3 * 361, "{dir}");
    assert!(off.is_empty(), "{} headings disagree: {off:?}", off.len());
}

/// **Every key the held-out games fired from the figure's square now has its
/// row** (item 4559, `docs/RECGAME.md` §12.3; `docs/DECISIONS.md` entry 152
/// §3): the pass's probe on [`launch_point`]'s fallback, over the five
/// batteries' walks and the 2017 sample's, listed 1,234 rounds from eight
/// pieces and these 55 keys `(piece, anim, starttime, node)` (the list is
/// `~/ron-data/lab-experiments/2026-11-22-pass-second/fallback-keys.txt`,
/// outside git): the Armored Scout Car of the Asian set (1224, row 103's
/// first ammo parting on 2860), the Tank (198), the Native American Bowmen
/// (1528, row 43), the Anti-Aircraft Gun (231) and the Machine Gun (73, row
/// 83), the American Bombard (921), the Asian Horse Archer (1193) and the
/// Royal Mameluke (148, the sample). Five are pivot pieces, whose node-0
/// rounds take [`crate::data::pivot::release_node`]'s row; the other three
/// take a [`BAYS`] row. Red on the tree before the rows: every key fell back.
/// **Two keys stay unrowed, named**: the Royal Mameluke's `CHAR_ATTACKWALK`
/// frames 7 and 21, which no packet on disk serves (none of the 145 stores
/// the piece, and `init_position` stops on every one for want of the
/// animation; parked 4559a).
#[test]
fn every_key_the_held_out_games_fired_from_the_figure_s_square_has_its_row() {
    let keys: [(i32, i8, u32, i8); 55] = [
        (73, 11, 3, 0),
        (73, 11, 9, 0),
        (73, 11, 12, 0),
        (73, 11, 17, 0),
        (73, 11, 20, 0),
        (73, 11, 24, 0),
        (73, 11, 29, 0),
        (73, 11, 32, 0),
        (73, 12, 1, 0),
        (73, 12, 2, 0),
        (73, 12, 3, 0),
        (73, 12, 5, 0),
        (73, 12, 8, 0),
        (73, 12, 9, 0),
        (73, 12, 10, 0),
        (73, 12, 12, 0),
        (73, 13, 3, 0),
        (73, 13, 4, 0),
        (73, 13, 12, 0),
        (73, 13, 19, 0),
        (73, 13, 20, 0),
        (73, 13, 27, 0),
        (73, 13, 29, 0),
        (73, 13, 34, 0),
        (73, 13, 37, 0),
        (73, 13, 42, 0),
        (73, 13, 46, 0),
        (148, 10, 7, 0),
        (148, 10, 21, 0),
        (148, 11, 8, 0),
        (148, 11, 21, 0),
        (148, 12, 5, 0),
        (148, 12, 18, 0),
        (148, 13, 12, 0),
        (148, 13, 16, 0),
        (198, 11, 4, 0),
        (198, 12, 21, 0),
        (231, 10, 5, 0),
        (231, 12, 5, 0),
        (921, 12, 9, 0),
        (1193, 10, 18, 0),
        (1193, 11, 18, 0),
        (1193, 12, 16, 0),
        (1193, 13, 18, 0),
        (1224, 12, 3, 0),
        (1224, 12, 9, 0),
        (1224, 12, 12, 0),
        (1224, 12, 17, 0),
        (1224, 12, 20, 0),
        (1224, 12, 22, 0),
        (1224, 12, 24, 0),
        (1224, 12, 29, 0),
        (1528, 11, 12, 0),
        (1528, 12, 9, 0),
        (1528, 13, 15, 0),
    ];
    let missing: Vec<_> = keys
        .iter()
        .filter(|&&(p, a, t, n)| {
            bay(p, a, t, n).is_none() && crate::data::pivot::release_node(p, a, t, n).is_none()
        })
        .copied()
        .collect();
    let unread = [
        (148, crate::units::anim::ATTACKWALK, 7, 0),
        (148, crate::units::anim::ATTACKWALK, 21, 0),
    ];
    assert_eq!(missing, unread, "{} keys fall back", missing.len());
}

/// **Every key the sixth held-out battery fired from the figure's square has
/// its row** (item 4574, `docs/COMBAT.md` §55; `docs/DECISIONS.md` entry 153
/// §5): the pass's probe on [`launch_point`]'s fallback over the sixth's walks
/// listed 3,673 rounds from eleven pieces and these 102 keys `(piece, anim,
/// starttime, node)` (`~/ron-data/lab-experiments/2026-11-22-pass-third/
/// fallback-keys.txt`, outside git), each after its row's first parting: the
/// Manchu Riflemen (67, row 73); the Carabineer (140, rows 33 and 113); the
/// Howitzer (222), the Anti-Aircraft Battery (233), the German and Asian
/// Fighters (242, 243) and the Asian Heavy Machine Gun (1131, row 93); the
/// Main Battle Tank (206), the Anti-Aircraft Missile (234), and the Asian and
/// Native American Advanced Machine Guns (1133, 1485, row 133). A pivot
/// piece's node-0 round takes [`crate::data::pivot::release_node`]'s row; every
/// other key a [`bay`]. Red on the tree before the rows: 102 keys fell back.
#[test]
fn every_key_the_sixth_held_out_games_fired_from_the_figure_s_square_has_its_row() {
    let keys: [(i32, i8, u32, i8); 102] = [
        (67, 11, 10, 0),
        (67, 12, 15, 0),
        (67, 13, 16, 0),
        (140, 10, 12, 0),
        (140, 11, 12, 0),
        (140, 12, 13, 0),
        (140, 13, 18, 0),
        (206, 11, 11, 0),
        (206, 12, 1, 1),
        (206, 12, 7, 1),
        (206, 12, 23, 0),
        (222, 11, 1, 0),
        (222, 12, 26, 0),
        (222, 13, 8, 0),
        (233, 10, 12, 0),
        (233, 10, 14, 1),
        (233, 12, 4, 0),
        (233, 12, 7, 1),
        (234, 10, 4, 0),
        (234, 11, 4, 0),
        (234, 13, 4, 0),
        (242, 12, 1, 0),
        (242, 12, 1, 1),
        (242, 12, 3, 0),
        (242, 12, 3, 1),
        (242, 12, 7, 0),
        (242, 12, 7, 1),
        (242, 12, 11, 0),
        (242, 12, 11, 1),
        (242, 12, 14, 0),
        (242, 12, 14, 1),
        (242, 12, 18, 0),
        (242, 12, 18, 1),
        (242, 12, 22, 0),
        (242, 12, 22, 1),
        (242, 12, 26, 0),
        (242, 12, 26, 1),
        (243, 12, 1, 0),
        (243, 12, 1, 1),
        (243, 12, 3, 0),
        (243, 12, 3, 1),
        (243, 12, 7, 0),
        (243, 12, 7, 1),
        (243, 12, 11, 0),
        (243, 12, 11, 1),
        (243, 12, 14, 0),
        (243, 12, 14, 1),
        (243, 12, 18, 0),
        (243, 12, 18, 1),
        (243, 12, 22, 0),
        (243, 12, 22, 1),
        (243, 12, 26, 0),
        (243, 12, 26, 1),
        (1131, 11, 3, 0),
        (1131, 11, 9, 0),
        (1131, 11, 12, 0),
        (1131, 11, 20, 0),
        (1131, 11, 24, 0),
        (1131, 11, 29, 0),
        (1131, 11, 32, 0),
        (1131, 11, 37, 0),
        (1131, 11, 39, 0),
        (1131, 11, 46, 0),
        (1131, 11, 47, 0),
        (1131, 12, 1, 0),
        (1131, 12, 2, 0),
        (1131, 12, 3, 0),
        (1131, 12, 5, 0),
        (1131, 12, 8, 0),
        (1131, 12, 9, 0),
        (1131, 12, 10, 0),
        (1131, 12, 12, 0),
        (1131, 13, 3, 0),
        (1131, 13, 4, 0),
        (1131, 13, 12, 0),
        (1131, 13, 19, 0),
        (1131, 13, 20, 0),
        (1131, 13, 29, 0),
        (1131, 13, 34, 0),
        (1131, 13, 37, 0),
        (1131, 13, 42, 0),
        (1131, 13, 46, 0),
        (1133, 11, 3, 0),
        (1485, 12, 1, 0),
        (1485, 12, 2, 0),
        (1485, 12, 3, 0),
        (1485, 12, 5, 0),
        (1485, 12, 8, 0),
        (1485, 12, 9, 0),
        (1485, 12, 10, 0),
        (1485, 12, 12, 0),
        (1485, 13, 3, 0),
        (1485, 13, 4, 0),
        (1485, 13, 12, 0),
        (1485, 13, 19, 0),
        (1485, 13, 20, 0),
        (1485, 13, 27, 0),
        (1485, 13, 29, 0),
        (1485, 13, 34, 0),
        (1485, 13, 37, 0),
        (1485, 13, 42, 0),
        (1485, 13, 46, 0),
    ];
    let missing: Vec<_> = keys
        .iter()
        .filter(|&&(p, a, t, n)| {
            bay(p, a, t, n).is_none() && crate::data::pivot::release_node(p, a, t, n).is_none()
        })
        .copied()
        .collect();
    let unread: [(i32, i8, u32, i8); 0] = [];
    assert_eq!(missing, unread, "{} keys fall back", missing.len());
}

/// **Every key the settlement's bay probe fired from the figure's square has
/// its row** (item 4618, `docs/COMBAT.md` §55; `docs/DECISIONS.md` entry 156
/// §2): the probe on [`launch_point`]'s fallback over the fifth's, sixth's and
/// seventh's walks on `05ba34976` listed 2,169 rounds on five rows from eight
/// pieces and these 67 keys `(piece, anim, starttime, node)`
/// (`~/ron-data/lab-experiments/2026-11-24-settlement/bay-probe-{fifth,sixth,
/// seventh}.out`, outside git): the Albatross (238, row 83); the Main Battle
/// Tank's node-1 tracers (206), the Asian and Native American Advanced Machine
/// Guns (1133, 1485) and the Native American TOW (1499, row 133); the Armed
/// Caravan (10, row 48); the Xopilli Atlatl (37, row 148); and the Elite
/// Longbowman (128, row 88). The Armed Caravan's node 0 is under its one
/// `<RESTRICTION>`, so its round takes [`crate::data::pivot::release_node`]'s
/// row; every other key a [`bay`]. Red on the tree before the rows: 67 keys
/// fell back.
#[test]
fn every_key_the_settlement_s_bay_probe_fired_from_the_figure_s_square_has_its_row() {
    let keys: [(i32, i8, u32, i8); 67] = [
        (10, 10, 22, 0),
        (37, 11, 12, 0),
        (37, 12, 11, 0),
        (37, 13, 12, 0),
        (128, 11, 6, 0),
        (128, 11, 22, 0),
        (128, 12, 4, 0),
        (128, 12, 22, 0),
        (128, 13, 10, 0),
        (128, 13, 24, 0),
        (206, 13, 1, 1),
        (206, 13, 7, 1),
        (238, 12, 1, 0),
        (238, 12, 1, 1),
        (238, 12, 3, 0),
        (238, 12, 3, 1),
        (238, 12, 7, 0),
        (238, 12, 7, 1),
        (238, 12, 11, 0),
        (238, 12, 11, 1),
        (238, 12, 14, 0),
        (238, 12, 14, 1),
        (238, 12, 18, 0),
        (238, 12, 18, 1),
        (1133, 11, 9, 0),
        (1133, 11, 12, 0),
        (1133, 11, 17, 0),
        (1133, 11, 20, 0),
        (1133, 11, 24, 0),
        (1133, 11, 29, 0),
        (1133, 11, 32, 0),
        (1133, 11, 37, 0),
        (1133, 11, 39, 0),
        (1133, 11, 46, 0),
        (1133, 11, 47, 0),
        (1133, 12, 1, 0),
        (1133, 12, 2, 0),
        (1133, 12, 3, 0),
        (1133, 12, 5, 0),
        (1133, 12, 8, 0),
        (1133, 12, 9, 0),
        (1133, 12, 10, 0),
        (1133, 12, 12, 0),
        (1133, 13, 3, 0),
        (1133, 13, 4, 0),
        (1133, 13, 12, 0),
        (1133, 13, 19, 0),
        (1133, 13, 20, 0),
        (1133, 13, 27, 0),
        (1133, 13, 29, 0),
        (1133, 13, 34, 0),
        (1133, 13, 37, 0),
        (1133, 13, 42, 0),
        (1133, 13, 46, 0),
        (1485, 11, 3, 0),
        (1485, 11, 9, 0),
        (1485, 11, 12, 0),
        (1485, 11, 17, 0),
        (1485, 11, 20, 0),
        (1485, 11, 24, 0),
        (1485, 11, 29, 0),
        (1485, 11, 32, 0),
        (1485, 11, 37, 0),
        (1485, 11, 39, 0),
        (1499, 11, 17, 0),
        (1499, 12, 7, 0),
        (1499, 13, 13, 0),
    ];
    let missing: Vec<_> = keys
        .iter()
        .filter(|&&(p, a, t, n)| {
            bay(p, a, t, n).is_none() && crate::data::pivot::release_node(p, a, t, n).is_none()
        })
        .copied()
        .collect();
    let unread: [(i32, i8, u32, i8); 0] = [];
    assert_eq!(missing, unread, "{} keys fall back", missing.len());
}

/// **Item 4559's plain rows agree with the original at every heading**
/// (`docs/RECGAME.md` §12.3): `$RON_BAY_SWEEPS_4559` is the directory
/// holding `sweep-<piece>-0-<anim>-<time>.txt` (`deg i x y z` at every whole
/// degree 0..=360) for the American Bombard (921), the Native American
/// Bowmen (1528) and the Machine Gun (73), 35 keys, outside git
/// (`~/ron-data/lab-experiments/2026-11-22-item-4559/sweeps/`), written by
/// `init_position` and then `get_position` on run1579's packet. Every file is
/// read and each key looked up as [`launch_point`] looks it up.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_item_4559() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_4559") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_4559 (item 4559's oracle, run1579)");
        return;
    };
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .expect("RON_BAY_SWEEPS_4559")
        .map(|e| e.expect("entry").file_name().into_string().expect("utf-8"))
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        // `sweep-<piece>-<node>-<anim>-<time>.txt`
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let table = std::fs::read_to_string(format!("{dir}/{name}")).expect("sweep");
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!(
                    "{name} deg {}: {x},{y},{} against {},{},{}",
                    c[0], b.dz, c[2], c[3], c[4]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    assert_eq!(files, 35, "{dir}");
    assert_eq!(rows, 35 * 361, "{dir}");
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **Item 4618's rows agree with the original at every heading**
/// (`docs/COMBAT.md` §55): `$RON_BAY_SWEEPS_4618` is the directory holding
/// `sweep-<piece>-<node>-<anim>-<time>.txt` (`deg i x y z` at every whole
/// degree 0..=360), outside git
/// (`~/ron-data/lab-experiments/2026-11-24-item-4618/sweeps/`): 75 keys,
/// written by `init_position` and then `get_position` on run1579's packet for
/// the Elite Longbowman (128, six), the Xopilli Atlatl (37, three), the Main
/// Battle Tank's node-1 tracers (206, four, two of them 4574's rows) and the
/// Albatross (238, sixteen, two [`GUNS`] rows), and on run1819's for the Asian
/// and Native American Advanced Machine Guns (1133 after `init_position`, 31;
/// 1485's stored rows, twelve) and the Native American TOW (1499, three).
/// Every file is read and each key looked up as [`launch_point`] looks it up.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_item_4618() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_4618") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_4618 (item 4618's oracle, run1579 and run1819)");
        return;
    };
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .expect("RON_BAY_SWEEPS_4618")
        .map(|e| e.expect("entry").file_name().into_string().expect("utf-8"))
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        // `sweep-<piece>-<node>-<anim>-<time>.txt`
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let table = std::fs::read_to_string(format!("{dir}/{name}")).expect("sweep");
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!(
                    "{name} deg {}: {x},{y},{} against {},{},{}",
                    c[0], b.dz, c[2], c[3], c[4]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    assert_eq!(files, 75, "{dir}");
    assert_eq!(rows, 75 * 361, "{dir}");
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **Item 4574's rows agree with the original at every heading**
/// (`docs/COMBAT.md` §55): `$RON_BAY_SWEEPS_4574` is the directory holding
/// `sweep-<piece>-<node>-<anim>-<time>.txt` (`deg i x y z` at every whole
/// degree 0..=360), outside git
/// (`~/ron-data/lab-experiments/2026-11-22-item-4574/sweeps/`): 87 written by
/// `init_position` and then `get_position` on run1579's packet for the seven
/// plain pieces (67, 222, 1131, 1133 and 1485 by frame; the Fighters 242 and
/// 243, sixteen a piece, by node), and four of the pivot pieces' node-1
/// events off the packets that store them (206 on run785, 233 on run1416).
/// Every file is read and each key looked up as [`launch_point`] looks it up.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_item_4574() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_4574") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_4574 (item 4574's oracle)");
        return;
    };
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .expect("RON_BAY_SWEEPS_4574")
        .map(|e| e.expect("entry").file_name().into_string().expect("utf-8"))
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        // `sweep-<piece>-<node>-<anim>-<time>.txt`
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let table = std::fs::read_to_string(format!("{dir}/{name}")).expect("sweep");
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!(
                    "{name} deg {}: {x},{y},{} against {},{},{}",
                    c[0], b.dz, c[2], c[3], c[4]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    assert_eq!(files, 91, "{dir}");
    assert_eq!(rows, 91 * 361, "{dir}");
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **The Carrack fires from its starboard battery** (item 4625,
/// `docs/RECGAME.md` §14.4): row 88's who=1 `1/82` (piece 292, unit type
/// 342) at (16824, 11640), facing `0x3337_0000` (whole degree 72), fires
/// `CHAR_ATTACK2`'s node-1 event at frame 14 on 2790, and run1818's ammo
/// record 0 on 2791 prints the round's `sx, sy, sz` as (16866, 11729, 35):
/// the water's 0 and the node's 35. Red without the rows: the round leaves
/// the figure's own point at 0.
#[test]
fn the_carrack_s_round_leaves_its_starboard_battery() {
    let at = Pos::new(16824, 11640);
    let facing = Angle(859_242_496);
    assert_eq!(
        launch_point(at, facing, 292, crate::units::anim::ATTACK2, 14, 1),
        Pos::new(16866, 11729)
    );
    assert_eq!(
        release_dz(292, crate::units::anim::ATTACK2, 14, 1),
        Some(35)
    );
}

/// **The Carrack's nine release keys agree with the original at every
/// heading** (item 4625): `get_position.py … --init <node>,<anim>,<time>,3
/// sweep 292 <node> <anim> <time>` on run1579's packet, one file a key,
/// under `$RON_BAY_SWEEPS_4625`
/// (`~/ron-data/lab-experiments/2026-11-23-item-4625/sweeps/`, outside
/// git). Every heading agrees: node 2's `CHAR_ATTACK2` frame 24 at heading
/// 283, which no lattice point reproduces with the other 360, is
/// [`BAY_FLOAT_LANDS`]' row since item 5136.
#[test]
fn the_carrack_s_release_agrees_at_every_heading() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_4625") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_4625 (item 4625's oracle)");
        return;
    };
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .expect("RON_BAY_SWEEPS_4625")
        .map(|e| e.expect("entry").file_name().into_string().expect("utf-8"))
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        // `sweep-<piece>-<node>-<anim>-<time>.txt`
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let table = std::fs::read_to_string(format!("{dir}/{name}")).expect("sweep");
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = bay_offset(piece, anim, time, node, c[0] as i32).expect("the bay");
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!("{name} deg {}", c[0]));
            }
            rows += 1;
        }
        files += 1;
    }
    assert_eq!(files, 9, "{dir}");
    assert_eq!(rows, 9 * 361, "{dir}");
    assert_eq!(off, Vec::<String>::new());
}

/// **The Carrack's float landing at heading 283** (item 5136): row 40 of
/// the nineteenth held-out battery, who=7's Carrack `7/107` (TI 342, piece
/// 292) at (44952, 17640), angle 1,232,994,304 (release heading 283), fires
/// node 2's `CHAR_ATTACK2` event at frame 24 on 4134, and run2278's ammo
/// record 27 prints `launch_x, launch_y` (44825, 17710): the original's
/// `(-127.17808, 70.99998)` truncated. Red without [`BAY_FLOAT_LANDS`]: the
/// exact rotation reaches 71, and the round leaves from 17711.
#[test]
fn the_carrack_s_float_landing_holds_at_heading_283() {
    let at = Pos::new(44952, 17640);
    let facing = Angle(1_232_994_304);
    assert_eq!(crate::data::pivot::release_rotation(facing), 283);
    assert_eq!(
        launch_point(at, facing, 292, crate::units::anim::ATTACK2, 24, 2),
        Pos::new(44825, 17710)
    );
    // The bay's own rotation, the centroid's unit, is the one it replaces.
    let b = bay(292, crate::units::anim::ATTACK2, 24, 2).expect("the bay");
    assert_eq!(b.offset(103), (-127, 71));
    // One heading either side is the centroid's.
    for r in [282, 284] {
        assert_eq!(
            bay_offset(292, crate::units::anim::ATTACK2, 24, 2, r),
            Some(b.offset(i64::from((r + 180) % 360)))
        );
    }
}

/// **A piece that reads another's bays holds none of its own** (item 4651):
/// every [`SAME_AS`] piece has no [`BAYS`] or [`GUNS`] row, and its source is
/// a piece that does, so a lookup never lands on a second alias.
#[test]
fn a_piece_that_reads_another_s_bays_holds_none() {
    let held = bay_pieces();
    for &(p, q) in SAME_AS {
        assert!(!held.contains(&p), "{p} holds rows and reads {q}'s");
        assert!(held.contains(&q), "{p} reads {q}, which holds no row");
    }
    // The Arab Flak Gun's node-1 walk round leaves from the default set's
    // bay, and the India Heavy Machine Gun's from the Machine Gun's.
    assert_eq!(
        bay(584, crate::units::anim::ATTACKWALK, 14, 1),
        bay(232, crate::units::anim::ATTACKWALK, 14, 1)
    );
    assert!(bay(584, crate::units::anim::ATTACKWALK, 14, 1).is_some());
    assert_eq!(
        bay(1835, crate::units::anim::ATTACK3, 27, 0),
        bay(73, crate::units::anim::ATTACK3, 27, 0)
    );
}

/// **Item 4651's keys agree with the original at every heading**
/// (`docs/COMBAT.md` §55): `$RON_BAY_SWEEPS_4651` is the directory holding
/// `sweep-<piece>-<node>-<anim>-<time>.txt` (`deg ret x y z …` at every
/// whole degree 0..=360), outside git
/// (`~/ron-data/lab-experiments/2026-11-25-item-4651/sweeps/`): 659 keys the
/// bays' lister named, written by `tools/recomp/sweep_keys.py`
/// (`init_position`, then `get_position`) on run1579's packet, and
/// `sweep-584-1-10-14.txt` on run1816's (run1579 lacks the walk). Each key
/// is looked up as [`launch_point`] looks it up: 561 through [`SAME_AS`],
/// 66 by their own [`BAYS`] rows and 32 by four [`GUNS`] rows.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_item_4651() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_4651") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_4651 (item 4651's oracle, run1579 and run1816)");
        return;
    };
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .expect("RON_BAY_SWEEPS_4651")
        .map(|e| e.expect("entry").file_name().into_string().expect("utf-8"))
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let table = std::fs::read_to_string(format!("{dir}/{name}")).expect("sweep");
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            assert_eq!(c[1], 0, "{name}: get_position answered {}", c[1]);
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!(
                    "{name} deg {}: {x},{y},{} against {},{},{}",
                    c[0], b.dz, c[2], c[3], c[4]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    assert_eq!(files, 659, "{dir}");
    assert_eq!(rows, 659 * 361, "{dir}");
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **Item 5007's keys agree with the original at every heading**
/// (`docs/RECGAME.md` §21): `$RON_BAY_SWEEPS_5007` is the directory of the
/// 434 bay-arm keys of the pieces outside every held family that the bays'
/// lister named at `6055e4533`
/// (`~/ron-data/lab-experiments/2026-12-03-item-5007/sweeps/`, outside
/// git), written by `tools/recomp/sweep_keys.py` on run1579's packet, and
/// fifteen on the first other packet on disk whose `init_position` answers
/// (run1164, run1224b, run1324c, run1001d, run1603, run985b, run1608): the
/// walks and the Spy's dart run1579 does not hold. Each key is looked up as
/// [`launch_point`] looks it up.
#[test]
fn the_original_s_release_agrees_at_every_heading_for_item_5007() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_5007") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_5007 (item 5007's oracle)");
        return;
    };
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .expect("RON_BAY_SWEEPS_5007")
        .map(|e| e.expect("entry").file_name().into_string().expect("utf-8"))
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut rows, mut off) = (0, 0, Vec::new());
    for name in names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let table = std::fs::read_to_string(format!("{dir}/{name}")).expect("sweep");
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            assert_eq!(c[1], 0, "{name}: get_position answered {}", c[1]);
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!(
                    "{name} deg {}: {x},{y},{} against {},{},{}",
                    c[0], b.dz, c[2], c[3], c[4]
                ));
            }
            rows += 1;
        }
        files += 1;
    }
    assert_eq!((files, rows), (434, 434 * 361), "{dir}");
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **Every held bay-arm key of the install, against the original at every
/// heading** (item 5007, parked 4663a; `docs/RECGAME.md` §21):
/// `$RON_BAY_SWEEPS_HELD` is the directory of `sweep_keys.py`'s sweeps of
/// every `<RELEASEEVENT>` key the bays' lister (`RON_LISTER_KEYS=all`)
/// finds held on the bay arm — by a [`BAYS`] or [`GUNS`] row, a planar
/// [`MEASURED`] row, or a `pivot::RELEASES` row of a node past the piece's
/// restrictions, which leaves from its own entry alone
/// (`pivot::release_point`) — outside git
/// (`~/ron-data/lab-experiments/2026-12-03-item-5007/held-sweeps/`). Each
/// key is looked up the way `Sim::guy_release_events` looks it up, and the
/// keys whose 361 headings do not all agree are named.
#[test]
fn every_held_bay_arm_key_agrees_at_every_heading() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_HELD") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_HELD (item 5007's oracle)");
        return;
    };
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .expect("RON_BAY_SWEEPS_HELD")
        .map(|e| e.expect("entry").file_name().into_string().expect("utf-8"))
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut files, mut off) = (0, Vec::new());
    for name in names {
        // `sweep-15--1-10-1.txt`: a node of `-1` splits to an empty field.
        let stem = &name["sweep-".len()..name.len() - ".txt".len()];
        let f: Vec<String> = stem.split('-').fold(Vec::new(), |mut v, x| {
            match v.last_mut() {
                Some(last) if last.is_empty() => *last = format!("-{x}"),
                _ => v.push(x.to_string()),
            }
            v
        });
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[0].parse().expect("piece"),
            f[1].parse().expect("node"),
            f[2].parse().expect("anim"),
            f[3].parse().expect("time"),
        );
        let pivot = crate::data::pivot::release_node(piece, anim, time, node);
        let table = std::fs::read_to_string(format!("{dir}/{name}")).expect("sweep");
        let mut bad = 0;
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            assert_eq!(c[1], 0, "{name}: get_position answered {}", c[1]);
            let ours = if let Some(r) = pivot {
                let alone = crate::data::pivot::Release { pivot: [0; 3], ..r };
                let (x, y, z) = crate::data::pivot::release_offset_at(&alone, c[0] as i32, 0);
                (i64::from(x), i64::from(y), i64::from(z))
            } else if let Some(b) = bay(piece, anim, time, node) {
                let (x, y) = bay_offset(piece, anim, time, node, c[0] as i32).expect("the bay");
                (x, y, i64::from(b.dz))
            } else {
                let n = self::node(piece, anim, time)
                    .unwrap_or_else(|| panic!("{name}: no row holds it"));
                // The planar row at the whole degree's own angle.
                let facing = Angle((((c[0] + 180) % 360) * (1i64 << 32) / 360) as u32 as i32);
                let p = point(Pos::new(0, 0), facing, n);
                (i64::from(p.x), i64::from(p.y), i64::from(n.dz))
            };
            if ours != (c[2], c[3], c[4]) {
                bad += 1;
            }
        }
        if bad > 0 {
            off.push(format!("{name}: {bad}"));
        }
        files += 1;
    }
    eprintln!("held keys: {files} swept, {} off: {off:?}", off.len());
    assert_eq!(files, HELD_KEYS_SWEPT, "{dir}");
    assert_eq!(off, HELD_KEYS_OFF, "the held keys a heading parts");
}

/// The keys [`every_held_bay_arm_key_agrees_at_every_heading`] sweeps: 2,046
/// on run1579's packet and 33 on the first other packet whose
/// `init_position` answers (the walks run1579 does not hold, the Spy's dart,
/// and the Armed Supply Wagon's four node-`-1` keys, run1591's).
const HELD_KEYS_SWEPT: usize = 2079;
/// The held keys whose sweep parts somewhere, with the headings it parts:
/// none since item 5136 pinned the Carrack's one float landing (item 4625:
/// heading 283, the original's `70.99998` truncated to 70, which no lattice
/// point holds with the other 360) in [`BAY_FLOAT_LANDS`]. 2,079 of 2,079
/// agree at 361 of 361.
const HELD_KEYS_OFF: &[&str] = &[];

/// **The Explorer throws its dagger from its hand** (item 4878,
/// `docs/RECGAME.md` §14.4): row 88's who=1 Explorer `1/106` (unit type
/// 71, piece 1077, the Asian set) at (23697, 11733), facing 867,827,712
/// (whole degree 72), fires `CHAR_ATTACK2`'s node-0 event at frame 23 on
/// 9392 at the Spy `2/114`, and run1846's ammo record 3 on 9393 prints
/// the round's `sx, sy, sz` as (23776, 11719, 187): the ground's 27 and
/// the node's 160. Red without the rows: the round leaves the figure's
/// own point at 27, and ours' `total_time` was 19 where theirs is 18.
#[test]
fn the_explorer_s_dagger_leaves_its_hand() {
    let at = Pos::new(23697, 11733);
    let facing = Angle(867_827_712);
    assert_eq!(
        launch_point(at, facing, 1077, crate::units::anim::ATTACK2, 23, 0),
        Pos::new(23776, 11719)
    );
    assert_eq!(
        release_dz(1077, crate::units::anim::ATTACK2, 23, 0),
        Some(160)
    );
}

/// **Every Explorer art set's dagger agrees with the original at every
/// heading** (item 4878): `sweep_keys.py` on run1579's packet, type 71's
/// six sets (21, 373, 725, 1077, 1429, 1781) at the one key `(0,
/// CHAR_ATTACK2, 23)`, under `$RON_BAY_SWEEPS_4878`
/// (`~/ron-data/lab-experiments/2026-11-30-item-4878/sweeps/`, outside
/// git): 6 × 361 headings, none off.
#[test]
fn every_explorer_s_dagger_agrees_at_every_heading() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_4878") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_4878 (item 4878's oracle)");
        return;
    };
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .expect("RON_BAY_SWEEPS_4878")
        .map(|e| e.expect("entry").file_name().into_string().expect("utf-8"))
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut rows, mut off) = (0, Vec::new());
    for name in &names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let table = std::fs::read_to_string(format!("{dir}/{name}")).expect("sweep");
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!("{name} deg {}", c[0]));
            }
            rows += 1;
        }
    }
    assert_eq!(names.len(), 6, "the six sets' sweeps");
    assert_eq!(rows, 6 * 361);
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **The desert Fighter's and the Culverin Mahout's releases agree with the
/// original at every heading** (item 4925, `docs/RECGAME.md` §17.4): the
/// sixteen `(node, CHAR_ATTACK2, frame)` keys of piece 241 (run1579's packet,
/// `init_position`) and the five node-2 keys of piece 214 (run1324c's packet,
/// its stored entries), under `$RON_BAY_SWEEPS_4925`
/// (`~/ron-data/lab-experiments/2026-12-01-item-4925/oracle/`, outside git):
/// 21 × 361 headings, none off.
#[test]
fn the_desert_fighter_and_the_culverin_mahout_agree_at_every_heading() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_4925") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_4925 (item 4925's oracle)");
        return;
    };
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .expect("RON_BAY_SWEEPS_4925")
        .map(|e| e.expect("entry").file_name().into_string().expect("utf-8"))
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut rows, mut off) = (0, Vec::new());
    for name in &names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let table = std::fs::read_to_string(format!("{dir}/{name}")).expect("sweep");
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!("{name} deg {}", c[0]));
            }
            rows += 1;
        }
    }
    assert_eq!(names.len(), 21, "sixteen of 241's and five of 214's");
    assert_eq!(rows, 21 * 361);
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **Row 98's first parting: the desert Fighter's volley leaves its two
/// guns** (item 4925, `docs/RECGAME.md` §17.4): run1921's ammo records 0
/// and 4 on 3052 are one `CHAR_ATTACK2` volley of piece 241 from the
/// figure's point (21647, 16870) at `sz` 1548, and theirs leave
/// (21713, 16919) and (21574, 16838) at 1519. The sweeps put both at the
/// whole degree 30 of the figure (`Bay::offset`'s 210). Seen red with no
/// row: both left the figure's square.
#[test]
fn row_98_s_fighter_volley_on_3052_leaves_its_two_guns() {
    let at = Pos::new(21647, 16870);
    let facing = Angle(-1_789_569_707);
    assert_eq!(whole_degrees(facing), 210);
    for start in [1, 3, 7, 11, 14, 18, 22, 26] {
        let p0 = launch_point(at, facing, 241, crate::units::anim::ATTACK2, start, 0);
        let p1 = launch_point(at, facing, 241, crate::units::anim::ATTACK2, start, 1);
        assert_eq!(p0, Pos::new(21713, 16919), "node 0 at {start}");
        assert_eq!(p1, Pos::new(21574, 16838), "node 1 at {start}");
        for node in [0, 1] {
            assert_eq!(
                release_dz(241, crate::units::anim::ATTACK2, start, node),
                Some(1519 - 1548)
            );
        }
    }
}

/// **Row 98's first parting on 3170: the Fighter's left gun, one unit
/// short of the old row** (item 4930, `docs/RECGAME.md` §17.4): run1921's
/// ammo record 2 is `2/103`'s node-0 round of piece 239 (`CHAR_ATTACK2` at
/// frame 1, fired on 3169) from the figure's point (20669, 16156) at the
/// whole degree 134, and theirs leaves (20748, 16131). Item 853's row,
/// fitted on eleven headings, put it at (20749, 16131): its `x` sum is
/// 80.006 against the original's 79.9985 (`get_position`'s sweep at 314).
#[test]
fn row_98_s_fighter_round_on_3170_leaves_its_left_gun() {
    let at = Pos::new(20669, 16156);
    let facing = Angle(1_606_839_764);
    assert_eq!(whole_degrees(facing), 134);
    let p = launch_point(at, facing, 239, crate::units::anim::ATTACK2, 1, 0);
    assert_eq!(p, Pos::new(20748, 16131));
    // The sweep's first heading each old row missed, `(sweep degree, x, y)`
    // as `get_position` prints them: node 0 at 44 (old `y` 80), node 1 at
    // 20 (old `y` 11).
    for (node, deg, x, y) in [(0, 44, 25, 79), (1, 20, -82, 12)] {
        let b = bay(239, crate::units::anim::ATTACK2, 1, node).expect("a row");
        assert_eq!(b.offset((deg + 180) % 360), (x, y), "node {node} at {deg}");
    }
}

/// **The Fighter's two guns agree with the original at every heading**
/// (item 4930, `docs/RECGAME.md` §17.4): piece 239's node-0 and node-1
/// `CHAR_ATTACK2` keys at frames 1 and 11, swept on run1579's packet
/// (`init_position`), under `$RON_BAY_SWEEPS_4930`
/// (`~/ron-data/lab-experiments/2026-12-01-item-4930/oracle/`, outside
/// git): 4 × 361 headings, none off. Item 853's rows held 349 and 337.
#[test]
fn the_fighter_s_two_guns_agree_at_every_heading() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_4930") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_4930 (item 4930's oracle)");
        return;
    };
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .expect("RON_BAY_SWEEPS_4930")
        .map(|e| e.expect("entry").file_name().into_string().expect("utf-8"))
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut rows, mut off) = (0, Vec::new());
    for name in &names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let table = std::fs::read_to_string(format!("{dir}/{name}")).expect("sweep");
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!("{name} deg {}", c[0]));
            }
            rows += 1;
        }
    }
    assert_eq!(names.len(), 4, "piece 239's two nodes at frames 1 and 11");
    assert_eq!(rows, 4 * 361);
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **An event with no node leaves the figure's own point at its own
/// height** (item 4925, `NO_NODE`): the Armed Supply Wagon's family's
/// node-`-1` keys (row 58's 128 rounds from 3806) read
/// `init_position`'s zero entry, which run1579's packet stores for piece
/// 15 to the bit, and resolve without the `fallback` seam.
#[test]
fn a_nodeless_release_leaves_the_figure_s_own_point() {
    let at = Pos::new(5000, 7000);
    for piece in [15, 2127, 4239] {
        for anim in 10..=13 {
            for facing in [0, 0x4000_0000, -0x6000_0000] {
                assert_eq!(launch_point(at, Angle(facing), piece, anim, 1, -1), at);
            }
            assert_eq!(release_dz(piece, anim, 1, -1), Some(0));
            assert!(bay(piece, anim, 1, -1).is_some());
        }
    }
}

/// **The ninth's launch keys** (item 4946, `docs/RECGAME.md` §18.1): the
/// seam walk's `launch::fallback` keys of rows 26 and 86, and the Leopard's
/// two siblings. Seven degrees of each of the original's sweeps
/// (`get_position.py … sweep`): the Jet Fighter (piece 247, `TypeIndex`
/// 297, air) and the Leopard Tank (209, 259, land) on run1579's packet
/// after `init_position`, the Submarine (288, 338, sea) on run1816's,
/// which stores its two rows. Seen red with no rows: each key left the
/// figure's square at height 0.
#[test]
fn the_ninth_s_jet_fighter_leopard_and_submarine_leave_their_nodes() {
    /// `(degree, x, y, z)`, a row of the original's sweep.
    type Cell = (i64, i64, i64, i64);
    use crate::units::anim::{ATTACK1, ATTACK2, ATTACK3};
    #[rustfmt::skip]
    let keys: [(i32, i8, i8, u32, [Cell; 7]); 7] = [
        (209, 0, ATTACK1, 11, [(0, 0, 326, 33), (45, -230, 231, 33), (90, -326, 0, 33), (137, -223, -238, 33), (200, 111, -306, 33), (271, 326, 5, 33), (359, 6, 326, 33)]),
        (209, 0, ATTACK2, 23, [(0, 0, 328, 33), (45, -232, 232, 33), (90, -328, 0, 33), (137, -224, -240, 33), (200, 111, -309, 33), (271, 328, 5, 33), (359, 6, 328, 33)]),
        (209, 0, ATTACK3, 27, [(0, 0, 289, 32), (45, -204, 205, 32), (90, -289, 0, 32), (137, -197, -211, 32), (200, 98, -272, 32), (271, 289, 4, 32), (359, 5, 289, 32)]),
        (247, 0, ATTACK2, 9, [(0, -110, -66, -48), (45, -31, -124, -48), (90, 66, -110, -48), (137, 125, -26, -48), (200, 80, 99, -48), (271, -67, 108, -48), (359, -111, -64, -48)]),
        (247, 1, ATTACK2, 4, [(0, 110, -66, -48), (45, 125, 31, -48), (90, 66, 110, -48), (137, -36, 123, -48), (200, -126, 24, -48), (271, -64, -112, -48), (359, 109, -67, -48)]),
        (288, 1, ATTACK2, 1, [(0, -21, 327, -178), (45, -247, 216, -178), (90, -327, -21, -178), (137, -207, -254, -178), (200, 132, -300, -178), (271, 327, 27, -178), (359, -16, 327, -178)]),
        (288, 2, ATTACK2, 4, [(0, 21, 327, -178), (45, -216, 247, -178), (90, -327, 21, -178), (137, -239, -224, -178), (200, 91, -315, -178), (271, 327, -16, -178), (359, 27, 327, -178)]),
    ];
    for (piece, node, anim, time, cells) in keys {
        let b = bay(piece, anim, time, node)
            .unwrap_or_else(|| panic!("piece {piece} node {node} anim {anim} at {time}"));
        for (deg, x, y, z) in cells {
            assert_eq!(
                (b.offset((deg + 180) % 360), i64::from(b.dz)),
                ((x, y), z),
                "piece {piece} node {node} anim {anim} at {time}, deg {deg}"
            );
        }
    }
}

/// **The ninth's launch keys agree with the original at every heading**
/// (item 4946): `$RON_BAY_SWEEPS_4946` is the directory of the seven
/// sweeps above (`~/ron-data/lab-experiments/2026-12-01-item-4946/oracle/`,
/// outside git): 7 × 361 headings, none off.
#[test]
fn the_ninth_s_launch_keys_agree_at_every_heading() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_4946") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_4946 (item 4946's oracle)");
        return;
    };
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .expect("RON_BAY_SWEEPS_4946")
        .map(|e| e.expect("entry").file_name().into_string().expect("utf-8"))
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut rows, mut off) = (0, Vec::new());
    for name in &names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let table = std::fs::read_to_string(format!("{dir}/{name}")).expect("sweep");
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!("{name} deg {}", c[0]));
            }
            rows += 1;
        }
    }
    assert_eq!(names.len(), 7, "three of 209's, two of 247's, two of 288's");
    assert_eq!(rows, 7 * 361);
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **The tenth's row 56: the Brig's three launch keys** (item 4995,
/// `docs/RECGAME.md` §19.4): piece 281 (`BRIG-DEFAULT-AGE0`, `TypeIndex`
/// 331, sea) looses its `InvisibleAmmo` at 333 ms, frame 4, from node 0 of
/// `CHAR_ATTACK1` and node 1 of `CHAR_ATTACK2` and `CHAR_ATTACKWALK`.
/// Seven degrees of each of the original's sweeps (`sweep_keys.py` on
/// run1579's packet after `init_position`). Seen red with no rows: each key
/// left the figure's square at height 0, as row 56's ammo record 10 did on
/// 4368 ((12024, 23544) at `sz` 0 against theirs' (12034, 23521) at −2).
#[test]
fn the_tenth_s_brig_leaves_its_two_nodes() {
    /// `(degree, x, y, z)`, a row of the original's sweep.
    type Cell = (i64, i64, i64, i64);
    use crate::units::anim::{ATTACK1, ATTACK2, ATTACKWALK};
    #[rustfmt::skip]
    let keys: [(i32, i8, i8, u32, [Cell; 7]); 3] = [
        (281, 0, ATTACK1, 4, [(0, -25, 0, -2), (45, -18, -18, -2), (90, 0, -25, -2), (137, 18, -17, -2), (200, 24, 8, -2), (271, 0, 25, -2), (359, -25, 0, -2)]),
        (281, 1, ATTACK2, 4, [(0, 85, 23, 69), (45, 43, 77, 69), (90, -23, 85, 69), (137, -78, 40, 69), (200, -72, -51, 69), (271, 25, -85, 69), (359, 86, 22, 69)]),
        (281, 1, ATTACKWALK, 4, [(0, 85, 23, 69), (45, 43, 77, 69), (90, -23, 85, 69), (137, -78, 40, 69), (200, -72, -51, 69), (271, 25, -85, 69), (359, 86, 22, 69)]),
    ];
    for (piece, node, anim, time, cells) in keys {
        let b = bay(piece, anim, time, node)
            .unwrap_or_else(|| panic!("piece {piece} node {node} anim {anim} at {time}"));
        for (deg, x, y, z) in cells {
            assert_eq!(
                (b.offset((deg + 180) % 360), i64::from(b.dz)),
                ((x, y), z),
                "piece {piece} node {node} anim {anim} at {time}, deg {deg}"
            );
        }
    }
}

/// **The Brig's keys agree with the original at every heading** (item
/// 4995): `$RON_BAY_SWEEPS_4995` is the directory of the three sweeps above
/// (`~/ron-data/lab-experiments/2026-12-02-item-4995/sweeps-run1579/`,
/// outside git): 3 × 361 headings, none off.
#[test]
fn the_tenth_s_brig_keys_agree_at_every_heading() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_4995") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_4995 (item 4995's oracle)");
        return;
    };
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .expect("RON_BAY_SWEEPS_4995")
        .map(|e| e.expect("entry").file_name().into_string().expect("utf-8"))
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut rows, mut off) = (0, Vec::new());
    for name in &names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let table = std::fs::read_to_string(format!("{dir}/{name}")).expect("sweep");
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!("{name} deg {}", c[0]));
            }
            rows += 1;
        }
    }
    assert_eq!(names.len(), 3, "the Brig's three keys");
    assert_eq!(rows, 3 * 361);
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}

/// **The tenth's row 96: the Bomber's two nodes, at every heading** (item
/// 5001, `docs/RECGAME.md` §19.6): piece 254's `CHAR_ATTACK2` drops from
/// node 0 on frames 1, 5, 10, 16 and 21 and node 1 on 2, 8, 13, 18 and 24
/// (`docs/ORDERS.md` §35.2). run235's 49 bombs had fixed each row inside a
/// region; `sweep_keys.py` on run1968's packet gives all 361 headings of
/// each key, and the run235 centroids missed 53 (node 0) and 20 (node 1) of
/// them. Row 96's Japanese Bomber `1/105` (`TypeIndex` 304, air) releases
/// at 35° on 3604: node 0 leaves `(19, 96)` from the figure against theirs'
/// `(19, 95)` (the ammo record's `launch_y` 28724 against 28723), and its
/// node-1 bomb on 3605 `(-45, -52)` against `(-46, -52)`.
#[test]
fn the_tenth_s_bomber_leaves_its_two_nodes() {
    /// `(degree, x, y)`, a row of the original's sweep.
    type Cell = (i64, i64, i64);
    use crate::units::anim::ATTACK2;
    #[rustfmt::skip]
    let keys: [(i8, &[u32], [Cell; 6]); 2] = [
        (0, &[1, 5, 10, 16, 21], [(0, 70, 67), (35, 19, 95), (90, -67, 70), (180, -70, -67), (215, -19, -95), (320, 97, 6)]),
        (1, &[2, 8, 13, 18, 24], [(2, -67, -18), (35, -46, -52), (92, 18, -67), (182, 67, 18), (215, 46, 52), (348, -69, -1)]),
    ];
    for (node, times, cells) in keys {
        for &time in times {
            let b = bay(254, ATTACK2, time, node)
                .unwrap_or_else(|| panic!("piece 254 node {node} at {time}"));
            for (deg, x, y) in cells {
                assert_eq!(
                    (b.offset((deg + 180) % 360), b.dz),
                    ((x, y), -19),
                    "piece 254 node {node} at {time}, deg {deg}"
                );
            }
        }
    }
}

/// **The Bomber's keys agree with the original at every heading** (item
/// 5001): `$RON_BAY_SWEEPS_5001` is the directory of the ten sweeps
/// (`~/ron-data/lab-experiments/2026-12-02-item-5001/sweeps-run1968/`,
/// outside git): 10 × 361 headings, none off.
#[test]
fn the_tenth_s_bomber_keys_agree_at_every_heading() {
    let Ok(dir) = std::env::var("RON_BAY_SWEEPS_5001") else {
        eprintln!("skipping: set RON_BAY_SWEEPS_5001 (item 5001's oracle)");
        return;
    };
    let mut names: Vec<_> = std::fs::read_dir(&dir)
        .expect("RON_BAY_SWEEPS_5001")
        .map(|e| e.expect("entry").file_name().into_string().expect("utf-8"))
        .filter(|n| n.starts_with("sweep-") && n.ends_with(".txt"))
        .collect();
    names.sort();
    let (mut rows, mut off) = (0, Vec::new());
    for name in &names {
        let f: Vec<&str> = name[..name.len() - ".txt".len()].split('-').collect();
        let (piece, node, anim, time): (i32, i8, i8, u32) = (
            f[1].parse().expect("piece"),
            f[2].parse().expect("node"),
            f[3].parse().expect("anim"),
            f[4].parse().expect("time"),
        );
        let b = bay(piece, anim, time, node).unwrap_or_else(|| panic!("no bay for {name}"));
        let table = std::fs::read_to_string(format!("{dir}/{name}")).expect("sweep");
        for line in table.lines() {
            let c: Vec<i64> = line
                .split_whitespace()
                .take(5)
                .map(|x| x.parse().unwrap_or_else(|_| panic!("{line}")))
                .collect();
            let (x, y) = b.offset((c[0] + 180) % 360);
            if (x, y, i64::from(b.dz)) != (c[2], c[3], c[4]) {
                off.push(format!("{name} deg {}", c[0]));
            }
            rows += 1;
        }
    }
    assert_eq!(names.len(), 10, "the Bomber's ten keys");
    assert_eq!(rows, 10 * 361);
    assert!(
        off.is_empty(),
        "{} headings disagree: {:?}",
        off.len(),
        &off[..off.len().min(20)]
    );
}
