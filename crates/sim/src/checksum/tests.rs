use super::*;

/// zlib's own values: the empty sum is the seed, and "Wikipedia" is the
/// textbook 0x11E60398. And the sums of zeros the record prints for an
/// empty array (`docs/CHECKSUM.md` §8): 4 zero bytes are 262145, 8 are
/// 524289.
#[test]
fn adler32_is_zlib_s() {
    assert_eq!(adler32(1, b""), 1);
    assert_eq!(adler32(1, b"Wikipedia"), 0x11E6_0398);
    assert_eq!(adler32(1, &[0; 4]), 262_145);
    assert_eq!(adler32(1, &[0; 8]), 524_289);
    // Carried across ranges: the same bytes in two pieces.
    assert_eq!(adler32(adler32(1, b"Wiki"), b"pedia"), 0x11E6_0398);
}

#[test]
fn adler32_matches_the_byte_fold_across_chunk_and_range_boundaries() {
    let varying: Vec<u8> = (0..8193).map(|i| (i as u8).wrapping_mul(55)).collect();
    for bytes in [vec![255; 8193], varying] {
        for seed in [0, 1, 0xfffe_ffff, u32::MAX] {
            for n in [0, 1, 4095, 4096, 4097, 8192, 8193] {
                let (mut a, mut b) = (seed & 0xffff, seed >> 16);
                for &byte in &bytes[..n] {
                    a = (a + u32::from(byte)) % 65521;
                    b = (b + a) % 65521;
                }
                let expected = b << 16 | a;
                assert_eq!(adler32(seed, &bytes[..n]), expected);
                let split = n.min(4095);
                assert_eq!(
                    adler32(adler32(seed, &bytes[..split]), &bytes[split..n]),
                    expected
                );
            }
        }
    }
}

#[test]
fn world_bytes_preserve_missing_fields_and_collision_block_transitions() {
    use crate::world::{Cell, World};
    let mut sim = crate::Sim::new(crate::Tuning::RON, World::new(4, 6), 2);
    let cell = Cell::new(1, 2);
    let record = (cell.y * sim.world.width() + cell.x) as i16;
    let mut data = sim.world.cell_data(cell);
    data.flags = 0xb21e;
    data.land = -2;
    sim.world.set_cell_data(cell, data);

    for present in [false, true] {
        if present {
            sim.movement
                .coll
                .set(cell.x * 16 + 3, cell.y * 16 + 1, true);
        }
        let line = sim.checksum_world();
        let image = sim.world_image();
        assert_eq!(line.ranges.len(), image.len());
        for (raw, detail) in line.ranges.iter().zip(&image) {
            assert_eq!((raw.record, raw.field), (detail.record, detail.field));
            assert_eq!(
                raw.bytes,
                detail.bytes(),
                "record {} {}",
                raw.record,
                raw.field
            );
        }
        let cell = image
            .iter()
            .find(|r| r.record == record && r.field == "cell")
            .unwrap();
        assert!(
            cell.leaves
                .iter()
                .any(|l| l.name == "was_seen" && l.values.is_none())
        );
        let r = line
            .ranges
            .iter()
            .find(|r| r.record == record && r.field == "cell")
            .unwrap();
        assert_eq!(&r.bytes[..3], &[0x1e, 0xb2, 0xfe]);
        assert_eq!(r.bytes.last(), Some(&0));
        let block = line
            .ranges
            .iter()
            .find(|r| r.record == record && r.field == "block.body");
        assert_eq!(block.is_some(), present);
        if let Some(block) = block {
            assert_eq!(block.bytes[6], 2, "unit-cell bit (3, 1)");
        }
    }
}

/// One box makes five ranges and 22 bytes, its coordinates under the mask;
/// a taken box is not walked.
#[test]
fn an_item_is_five_ranges_and_twenty_two_bytes() {
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    sim.setup()
        .add_goody_item(crate::world::Pos::new(36480, 22656), true, 4);
    sim.setup()
        .add_goody_item(crate::world::Pos::new(1152, 21120), false, 0);
    let line = sim.checksum_items();
    assert_eq!(line.ranges.len(), 5);
    assert_eq!(line.bytes(), 22);
    let f: Vec<_> = line.ranges.iter().map(|r| r.field).collect();
    assert_eq!(
        f,
        ["ever_seen", "flags", "must_walk", "who..y_internal", "type"]
    );
    assert_eq!(line.ranges[0].bytes, [4]);
    let sub = &line.ranges[3].bytes;
    assert_eq!(sub[..3], [0xff, 0, 0]);
    let x = i32::from_le_bytes(sub[7..11].try_into().unwrap()) ^ COORD_MASK;
    assert_eq!(x, 36480);
    assert_eq!(line.ranges[4].bytes, 0x21f_i32.to_le_bytes());
    assert_eq!(Line::default().adler(), 1);
}

/// A good is the items record over the goods array: five ranges, 22
/// bytes, its own type as the local, and `ever_seen` the bits
/// `mark_good_seen` set; a dead good is not walked.
#[test]
fn a_good_is_the_item_record_with_its_own_type_and_seen_bits() {
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    let at = crate::world::Pos::new(40320, 14208);
    sim.world.add_good(crate::world::Good {
        pos: at,
        ty: 17,
        alive: true,
    });
    sim.world.add_good(crate::world::Good {
        pos: crate::world::Pos::new(1152, 1152),
        ty: 5,
        alive: false,
    });
    assert_eq!(sim.checksum_goods().ranges[0].bytes, [0]);
    sim.mark_good_seen(0, 1);
    let line = sim.checksum_goods();
    assert_eq!(line.ranges.len(), 5);
    assert_eq!(line.bytes(), 22);
    assert_eq!(line.ranges[0].bytes, [2]);
    assert_eq!(line.ranges[4].bytes, 17_i32.to_le_bytes());
    let sub = &line.ranges[3].bytes;
    let y = i32::from_le_bytes(sub[11..15].try_into().unwrap()) ^ COORD_MASK;
    assert_eq!(y, 14208);
}

/// The city record's table covers `+0x6..+0x72` exactly, in order, with
/// no gap and no overlap — the 108 bytes `check_cities` walks.
#[test]
fn the_city_table_tiles_the_walked_108_bytes() {
    let mut at = 0x6;
    for &(name, off, width) in CITY_FIELDS {
        assert_eq!(off, at, "{name} starts where the last field ended");
        at += width;
    }
    assert_eq!(at, 0x72);
    assert_eq!(
        crate::Sim::new(crate::Tuning::RON, crate::world::World::new(8, 8), 2)
            .checksum_cities()
            .ranges
            .len(),
        0
    );
}

/// The builds line's four tables tile their walked ranges exactly
/// (`docs/CHECKSUM.md` §14): `ObjectData` +0x20..+0x42, `WallData`
/// +0x48..+0x66, `BuildData` +0x70..+0x86 and 18 of a `QueueItem`'s 20.
#[test]
fn the_build_tables_tile_their_walked_ranges() {
    use builds::{BUILD_FIELDS, OBJECT_FIELDS, QUEUE_ITEM_FIELDS, WALL_FIELDS};
    for (t, from, to) in [
        (OBJECT_FIELDS, 0x20, 0x42),
        (WALL_FIELDS, 0x48, 0x66),
        (BUILD_FIELDS, 0x70, 0x86),
        (QUEUE_ITEM_FIELDS, 0x0, 0x12),
    ] {
        let mut at = from;
        for &(name, off, w) in t {
            assert_eq!(off, at, "{name} starts where the last field ends");
            at += w;
        }
        assert_eq!(at, to);
    }
}

/// A bare building is eighteen ranges and one per queue slot, in
/// `BuildData::walk_data`'s order; `uid` is `Object::init`'s per-player
/// counter, so a player's second building takes 1 and another player's
/// first takes 0; an idle queue's slot 0 carries `type` −1.
#[test]
fn a_bare_building_walks_eighteen_ranges_and_its_queue() {
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    let a = sim.add_building(0, crate::world::Pos::new(1152, 1152), 2);
    let b = sim.add_building(0, crate::world::Pos::new(2304, 1152), 2);
    let c = sim.add_building(1, crate::world::Pos::new(3456, 1152), 2);
    assert_eq!(
        [a, b, c].map(|x| sim.buildings[x].uid),
        [0, 1, 0],
        "Object::init's per-player counter"
    );
    let line = sim.checksum_builds(&|_| 50697);
    assert_eq!(line.ranges.len(), 3 * (18 + 2));
    let f: Vec<_> = line.ranges[..20].iter().map(|r| r.field).collect();
    assert_eq!(
        f,
        [
            "founder",
            "max_age",
            "flags",
            "must_walk",
            "who..y_internal",
            "type",
            "must_walk",
            "myhits..launch_frames",
            "launching",
            "must_walk",
            "job_counter..demolition",
            "must_walk",
            "gather_down..infiltrate2",
            "queue_size",
            "queue[k]",
            "queue[k]",
            "mtn..cliff",
            "gather_from.length",
            "gather.length",
            "orig_type",
        ]
    );
    // The second building's uid (+0x30 of the object range).
    assert_eq!(line.ranges[20 + 7].bytes[0x10..0x12], 1u16.to_le_bytes());
    // The renderer's piece is folded where `WallData::gpiece` sits.
    assert_eq!(line.ranges[10].bytes[0x10..0x14], 50697i32.to_le_bytes());
    // Slot 0 of an idle queue: `type` −1, everything else zero.
    assert_eq!(line.ranges[14].bytes[4..6], (-1i16).to_le_bytes());
    assert!(line.ranges[15].bytes.iter().all(|&x| x == 0));
}

/// **The gather list goes out last point first** (item 4405):
/// `PtrLinkListAbstract<GatherPoint>::walk_data@004708a0` starts at
/// `head_node->prev` and steps by `prev`, while `Build::add_gather_point`'s
/// `QUEUE_LAST` leaves the new point at the list's end. The 2017 sample's
/// `city_gather` on `3/2000` (frame 76) parted on exactly this.
#[test]
fn a_gather_list_walks_from_its_last_point() {
    use crate::cities::rally::GatherPoint;
    use crate::world::Pos;
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    let b = sim.add_building(0, Pos::new(1152, 1152), 2);
    let first = GatherPoint {
        pos: Pos::new(480, 960),
        action: 1,
    };
    let second = GatherPoint {
        pos: Pos::new(1440, 1920),
        action: 1,
    };
    sim.add_gather_point(b, first, true);
    sim.add_gather_point(b, second, false);
    assert_eq!(
        sim.buildings[b].gather,
        [first, second],
        "QUEUE_LAST appends"
    );
    let line = sim.checksum_builds(&|_| 0);
    let points: Vec<(i32, i32)> = line
        .ranges
        .iter()
        .filter(|r| r.field == "gather[k]")
        .map(|r| {
            let x = i32::from_le_bytes(r.bytes[0..4].try_into().unwrap());
            let y = i32::from_le_bytes(r.bytes[4..8].try_into().unwrap());
            (x, y)
        })
        .collect();
    assert_eq!(points, [(1440, 1920), (480, 960)]);
}

/// **A bird is on neither the units nor the guys line** (item 4226,
/// `docs/CHECKSUM.md` §24.3): `check_units@009371d0` and
/// `check_guys@00937430` walk slots 0 to 8, and a bird is slot 9's. A herd
/// animal on slot 8 is walked, so the bound is nine, not eight.
#[test]
fn a_bird_on_slot_nine_is_on_neither_the_units_nor_the_guys_line() {
    use crate::world::Pos;
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    sim.add_unit(crate::Unit::new(0, 0, Pos::new(480, 480), 10));
    let lines = |s: &crate::Sim| (s.checksum_units().ranges, s.checksum_guys().ranges);
    let (units, guys) = lines(&sim);
    sim.add_unit(crate::Unit::new(
        crate::gaia::BIRD_OWNER,
        0,
        Pos::new(960, 960),
        1,
    ));
    assert_eq!(
        lines(&sim),
        (units.clone(), guys.clone()),
        "a bird enters neither line"
    );
    sim.add_unit(crate::Unit::new(
        crate::world::PLAYER_SLOTS,
        0,
        Pos::new(1440, 1440),
        1,
    ));
    let (u8s, g8s) = lines(&sim);
    assert!(
        u8s.len() > units.len(),
        "slot 8's animal is on the units line"
    );
    assert!(g8s.len() > guys.len(), "and on the guys line");
}

/// **A path stack walks the `size` it grew to, not its length** (item 4228,
/// `docs/CHECKSUM.md` §17): `Stack<PathData>::push@0046d820` raises `size`
/// a block of 10 at `size <= length`, and nothing but `Unit::init`'s
/// `Stack<PathData>::init@0046d720` lowers it. run1586 on 189: unit `1/6`,
/// six nodes left of a path that had held more than ten, `path.size` 20.
#[test]
fn a_path_stack_walks_the_size_it_grew_to() {
    use crate::orders::{PathData, PathStack};
    use crate::world::Pos;
    let size_of = |s: &crate::Sim| {
        let r = s
            .checksum_units()
            .ranges
            .into_iter()
            .find(|r| r.field == "path.size..increment")
            .unwrap();
        (
            i32::from_le_bytes(r.bytes[0..4].try_into().unwrap()),
            i32::from_le_bytes(r.bytes[4..8].try_into().unwrap()),
        )
    };
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    let u = sim.add_unit(crate::Unit::new(0, 0, Pos::new(480, 480), 10));
    assert_eq!(size_of(&sim), (10, 0), "Unit::init's stack: size 10, empty");
    let node = |i: i32| PathData {
        to: Pos::new(480 + i, 480),
        tolerance: 0,
        flags: 0,
    };
    for i in 0..11 {
        sim.units[u].path.push(node(i));
    }
    assert_eq!(size_of(&sim), (20, 11), "the eleventh push grows a block");
    for _ in 0..5 {
        sim.units[u].path.pop();
    }
    assert_eq!(
        size_of(&sim),
        (20, 6),
        "a pop keeps the size: run1586's 1/6"
    );
    sim.units[u].path.clear();
    sim.units[u].path.set((0..3).map(node).collect());
    assert_eq!(size_of(&sim), (20, 3), "a fresh path laid keeps it too");
    sim.units[u].path.set((0..31).map(node).collect());
    assert_eq!(size_of(&sim), (40, 31), "and grows by blocks past it");
    let scratch = std::mem::replace(&mut sim.units[u].path, PathStack::from_nodes(vec![node(0)]));
    let _ = std::mem::replace(&mut sim.units[u].path, scratch);
    assert_eq!(
        size_of(&sim),
        (40, 31),
        "a scratch installed and taken back leaves it"
    );
}

/// **A grouped move walks `GroupMoveOrder::walk_data@004855c0`'s three
/// ranges after its move** (item 4243, `docs/CHECKSUM.md` §24.3): the flags
/// byte again, `oxx`..`group_angle` (`+0x54..+0x68`) and `in_group`
/// (`+0x68`). run1593 on 6907: record 24, a Longbowman of army 1/1's
/// `GROUP_ATTACK_TO`, `05`, then 24, 1, 0x697990, 0, the move's angle, then
/// 0. A plain move walks `MoveOrder::walk_data` and stops at the move.
/// **`unit_masks & 4` is walked** (item 4251, `docs/CHECKSUM.md` §24.3):
/// `Unit::set_in_danger@005fcfb0`'s latch moves the unit's own range by
/// that one bit, and nothing else on the line. run1600's records 27..29
/// carried it and the emitter dropped it.
#[test]
fn the_in_danger_latch_is_unit_masks_bit_4() {
    use crate::world::Pos;
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    let u = sim.add_unit(crate::Unit::new(1, 27, Pos::new(480, 480), 10));
    let before = sim.checksum_units().ranges;
    sim.set_in_danger(u);
    assert!(sim.units[u].in_danger, "the latch is up");
    let after = sim.checksum_units().ranges;
    assert_eq!(before.len(), after.len(), "no range is added");
    let parted: Vec<usize> = (0..before.len())
        .filter(|&i| before[i].bytes != after[i].bytes)
        .collect();
    assert_eq!(parted.len(), 1, "one range moves");
    let (b, a) = (&before[parted[0]].bytes, &after[parted[0]].bytes);
    let xor: Vec<(usize, u8)> = b
        .iter()
        .zip(a)
        .enumerate()
        .filter(|(_, (x, y))| x != y)
        .map(|(k, (x, y))| (k, x ^ y))
        .collect();
    assert_eq!(xor.len(), 1, "one byte moves");
    assert_eq!(xor[0].1, 0x4, "by bit 0x4");
    let masks_word = b[xor[0].0 - (xor[0].0 % 4)..][..4].to_vec();
    assert_eq!(u32::from_le_bytes(masks_word.try_into().unwrap()) & 4, 0);
}

/// **`unit_masks & 0x200000` is walked** (item 4907, `docs/CHECKSUM.md`
/// §23.16): `Unit::init@00612100:572`'s `can_carry(AIR)`, which a unit
/// answers as an Aircraft Carrier. The sea melee's carriers `1/18` and
/// `2/18` carried it on run1484 and the emitter dropped it; a Destroyer
/// (328) does not take it.
#[test]
fn a_carrier_is_unit_masks_bit_0x200000() {
    use crate::world::Pos;
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    let t = sim.add_unit_type(crate::UnitType {
        type_index: 0x15f,
        ..crate::UnitType::default()
    });
    let mut unit = crate::Unit::new(1, 18, Pos::new(480, 480), 10);
    unit.ty = Some(t);
    sim.add_unit(unit);
    let carrier = sim.checksum_units().ranges;
    sim.tables.unit_types[t].type_index = 328;
    let destroyer = sim.checksum_units().ranges;
    assert_eq!(carrier.len(), destroyer.len(), "no range is added");
    let parted: Vec<usize> = (0..carrier.len())
        .filter(|&i| carrier[i].bytes != destroyer[i].bytes)
        .collect();
    assert_eq!(parted.len(), 1, "one range moves");
    let (c, d) = (&carrier[parted[0]].bytes, &destroyer[parted[0]].bytes);
    let xor: Vec<(usize, u8)> = c
        .iter()
        .zip(d)
        .enumerate()
        .filter(|(_, (x, y))| x != y)
        .map(|(k, (x, y))| (k, x ^ y))
        .collect();
    assert_eq!(xor.len(), 1, "one byte moves");
    assert_eq!(xor[0].1, 0x20, "by bit 0x20 of the word's third byte");
    assert_eq!(xor[0].0 % 4, 2, "the word's third byte");
    assert_eq!(c[xor[0].0] & 0x20, 0x20, "the carrier holds it");
}

/// **`unit_masks & 0x4000000` is walked** (item 4405): the queued explore
/// `add_move_facing_order@005e55c0:24` sets ([`crate::Unit::explore_queued`],
/// item 4351) moves the unit's range by that one bit. The 2017 sample's
/// scout `3/0` on 92 carried it and the emitter dropped it.
#[test]
fn the_queued_explore_is_unit_masks_bit_0x4000000() {
    use crate::world::Pos;
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    let u = sim.add_unit(crate::Unit::new(1, 27, Pos::new(480, 480), 10));
    let before = sim.checksum_units().ranges;
    sim.units[u].explore_queued = true;
    let after = sim.checksum_units().ranges;
    assert_eq!(before.len(), after.len(), "no range is added");
    let parted: Vec<usize> = (0..before.len())
        .filter(|&i| before[i].bytes != after[i].bytes)
        .collect();
    assert_eq!(parted.len(), 1, "one range moves");
    let (b, a) = (&before[parted[0]].bytes, &after[parted[0]].bytes);
    let xor: Vec<(usize, u8)> = b
        .iter()
        .zip(a)
        .enumerate()
        .filter(|(_, (x, y))| x != y)
        .map(|(k, (x, y))| (k, x ^ y))
        .collect();
    assert_eq!(xor.len(), 1, "one byte moves");
    assert_eq!(xor[0].1, 0x4, "by bit 0x4 of the word's high byte");
    assert_eq!(xor[0].0 % 4, 3, "the word's high byte");
}

#[test]
fn a_grouped_move_walks_its_group_order_after_the_move() {
    use crate::orders::{GroupMove, MoveKind, QueuePos};
    use crate::world::Pos;
    let after_node = |s: &crate::Sim, u: usize| -> Vec<(&'static str, Vec<u8>)> {
        let record = s.units[u].index;
        let ranges = s.checksum_units().ranges;
        let at = ranges
            .iter()
            .position(|r| r.record == record && r.field == "order.type")
            .expect("the order's type");
        ranges[at + 2..]
            .iter()
            .take_while(|r| r.field.starts_with("order."))
            .map(|r| (r.field, r.bytes.clone()))
            .collect()
    };
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    let leader = sim.add_unit(crate::Unit::new(1, 24, Pos::new(480, 480), 10));
    let u = sim.add_unit(crate::Unit::new(1, 25, Pos::new(528, 480), 10));
    let to = Pos::new(1440, 480);
    sim.add_move_order(u, to, MoveKind::AttackTo, QueuePos::New, false);
    let plain: Vec<&str> = after_node(&sim, u).iter().map(|r| r.0).collect();
    assert_eq!(
        plain,
        vec!["order.flags", "order.move"],
        "a plain ATTACK_TO stops at its move"
    );
    let angle = sim.units[u].orders[0].move_mut().expect("a move").angle;
    sim.units[u].orders[0].move_mut().expect("a move").group = Some(GroupMove {
        leader,
        id: 0x0069_7990,
        form_id: 1,
        group_angle: angle,
        in_group: true,
        orig: to,
    });
    let walked = after_node(&sim, u);
    let flags = sim.units[u].orders[0].flags;
    let names: Vec<&str> = walked.iter().map(|r| r.0).collect();
    assert_eq!(
        names,
        vec![
            "order.flags",
            "order.move",
            "order.flags",
            "order.group",
            "order.in_group"
        ],
        "GroupMoveOrder::walk_data's five ranges"
    );
    assert_eq!(walked[2].1, vec![flags], "the virtual base's flags, again");
    let index = i32::from(sim.units[leader].index);
    let mut group = Vec::new();
    for x in [index, 1, 0x0069_7990, 1, angle.0] {
        group.extend_from_slice(&x.to_le_bytes());
    }
    assert_eq!(
        walked[3].1, group,
        "the leader's index and owner, id, form_id, group_angle"
    );
    assert_eq!(walked[4].1, 1i32.to_le_bytes().to_vec(), "in_group");
}

/// **A group's patrol walks `GroupPatrolOrder::walk_data@00482c70`'s fourteen
/// ranges** (item 5546, `docs/RECGAME.md` §215.6): the flags byte, `waypoint`,
/// the two `SimpleArray<Coord>`, the flags byte again and `GroupOrder`'s 20
/// bytes. The values are run2876's on 2,501, a unit of slot 0 the human's
/// first `patrol` orders (`0/22`, led by `0/21`): x 38,808 and 46,968, y 10,680
/// and 10,104, id 2,500,200. `form_id` is 0 there, 3 here, so that it is told
/// from `group_angle`.
#[test]
fn a_group_s_patrol_walks_its_points_and_its_group_order() {
    use crate::orders::{Body, QueuePos};
    use crate::world::Pos;
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    let leader = sim.add_unit(crate::Unit::new(0, 21, Pos::new(480, 480), 10));
    let u = sim.add_unit(crate::Unit::new(0, 22, Pos::new(528, 480), 10));
    let ends = (Pos::new(38_808, 10_680), Pos::new(46_968, 10_104));
    sim.add_patrol_order(u, ends, 2_500_200, 3, leader, QueuePos::New);
    let walked = |s: &crate::Sim| -> Vec<(&'static str, Vec<u8>)> {
        let record = s.units[u].index;
        let ranges = s.checksum_units().ranges;
        let at = ranges
            .iter()
            .position(|r| r.record == record && r.field == "order.type")
            .expect("the order's type");
        assert_eq!(ranges[at].bytes, 0x16i32.to_le_bytes());
        ranges[at + 2..]
            .iter()
            .take_while(|r| r.field.starts_with("order."))
            .map(|r| (r.field, r.bytes.clone()))
            .collect()
    };
    let words = |w: &[i32]| -> Vec<u8> { w.iter().flat_map(|x| x.to_le_bytes()).collect() };
    let want = |waypoint: i32| {
        vec![
            ("order.flags", vec![4]),
            ("order.waypoint", words(&[waypoint])),
            ("order.x_pos", words(&[2])),
            ("order.x_pos", words(&[2])),
            ("order.x_pos", vec![0xff, 0xff]),
            ("order.x_pos", vec![0]),
            ("order.x_pos", words(&[38_808, 46_968])),
            ("order.y_pos", words(&[2])),
            ("order.y_pos", words(&[2])),
            ("order.y_pos", vec![0xff, 0xff]),
            ("order.y_pos", vec![0]),
            ("order.y_pos", words(&[10_680, 10_104])),
            ("order.flags", vec![4]),
            ("order.group", words(&[21, 0, 2_500_200, 3, 0])),
        ]
    };
    assert_eq!(walked(&sim), want(0), "as the order is given");
    let Some(Body::Patrol(p)) = sim.units[u].orders.front_mut().map(|o| &mut o.body) else {
        panic!("a patrol");
    };
    p.waypoint = 1;
    assert_eq!(walked(&sim), want(1), "the leg the patrol walks");
}

/// **A cast walks `CastOrder::walk_data@004860a0`'s three ranges** (item
/// 4234, `docs/CHECKSUM.md` §24.3): the flags byte, `TargetOrder`'s `ox`,
/// `whom`, `uid` (`+0x8..+0x12`) and its own `x`, `y`, `paid`, `spell`
/// (`+0x14..+0x24`). run1590 on 3596: record 16's untargeted
/// `UNPACK_MERCHANT`, `ff` ×10 then −1, −1, 0, 0x290.
#[test]
fn a_cast_walks_its_target_and_its_own_sixteen_bytes() {
    use crate::combat::Obj;
    use crate::orders::{Body, CastOrder, Order, spell};
    use crate::world::Pos;
    let after_node = |s: &crate::Sim, u: usize| -> Vec<(&'static str, Vec<u8>)> {
        let record = s.units[u].index;
        let ranges = s.checksum_units().ranges;
        let at = ranges
            .iter()
            .position(|r| r.record == record && r.field == "order.type")
            .expect("the order's type");
        ranges[at + 2..]
            .iter()
            .take_while(|r| r.field.starts_with("order."))
            .map(|r| (r.field, r.bytes.clone()))
            .collect()
    };
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    let u = sim.add_unit(crate::Unit::new(1, 16, Pos::new(480, 480), 10));
    let v = sim.add_unit(crate::Unit::new(0, 3, Pos::new(960, 480), 10));
    let cast = |target, at, paid| Order {
        flags: 0,
        body: Body::Cast(CastOrder {
            spell: spell::UNPACK_MERCHANT,
            paid,
            target,
            at,
        }),
    };
    sim.units[u]
        .orders
        .push_back(cast(None, Pos::new(-1, -1), false));
    let mut own = Vec::new();
    for x in [-1i32, -1, 0, 0x290] {
        own.extend_from_slice(&x.to_le_bytes());
    }
    assert_eq!(
        after_node(&sim, u),
        vec![
            ("order.flags", vec![0]),
            ("order.target", vec![0xff; 10]),
            ("order.cast", own),
        ],
        "run1590's record 16"
    );
    sim.units[u].orders[0] = cast(Some(Obj::Unit(v)), Pos::new(960, 480), true);
    let uid = sim.units[v].uid;
    let mut target = Vec::new();
    target.extend_from_slice(&3i32.to_le_bytes());
    target.extend_from_slice(&0i32.to_le_bytes());
    target.extend_from_slice(&uid.to_le_bytes());
    let walked = after_node(&sim, u);
    assert_eq!(
        walked[1],
        ("order.target", target),
        "a unit target's index, owner, uid"
    );
    assert_eq!(
        &walked[2].1[..12],
        &[960i32, 480, 1].map(i32::to_le_bytes).concat()[..]
    );
}

/// **A guard walks `GuardOrder::walk_data@00486550`'s three ranges** (item
/// 4266, `docs/CHECKSUM.md` §24.3): the flags byte, `TargetOrder`'s `ox`,
/// `whom`, `uid` (`+0x8..+0x12`, the escorted unit) and its own `dx`, `dy`,
/// `guard_x`, `guard_y`, `idle`, `retry` (`+0x14..+0x2c`), the post
/// unmasked. run1597 on 12537: record 62's guard of 1/61, `04`, then
/// `3d 00 00 00 01 00 00 00 54 00`, then 0, 264, 42840, 18408, 0, 0.
#[test]
fn a_guard_walks_its_target_and_its_own_twenty_four_bytes() {
    use crate::orders::{Body, GuardOrder, Order, flag};
    use crate::world::Pos;
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    let v = sim.add_unit(crate::Unit::new(1, 3, Pos::new(960, 480), 10));
    let u = sim.add_unit(crate::Unit::new(1, 16, Pos::new(480, 480), 10));
    sim.units[u].orders.push_back(Order {
        flags: flag::ACTION,
        body: Body::Guard(GuardOrder {
            target: v,
            dx: 0,
            dy: 264,
            guard: Pos::new(42840, 18408),
            idle: 3,
            retry: 7,
        }),
    });
    let record = sim.units[u].index;
    let ranges = sim.checksum_units().ranges;
    let at = ranges
        .iter()
        .position(|r| r.record == record && r.field == "order.type")
        .expect("the order's type");
    assert_eq!(ranges[at].bytes, 12i32.to_le_bytes(), "GUARD");
    let walked: Vec<(&str, Vec<u8>)> = ranges[at + 2..]
        .iter()
        .take_while(|r| r.field.starts_with("order."))
        .map(|r| (r.field, r.bytes.clone()))
        .collect();
    let mut target = Vec::new();
    target.extend_from_slice(&i32::from(sim.units[v].index).to_le_bytes());
    target.extend_from_slice(&1i32.to_le_bytes());
    target.extend_from_slice(&sim.units[v].uid.to_le_bytes());
    let own = [0i32, 264, 42840, 18408, 3, 7]
        .map(i32::to_le_bytes)
        .concat();
    assert_eq!(
        walked,
        vec![
            ("order.flags", vec![4]),
            ("order.target", target),
            ("order.guard", own),
        ],
        "run1597's record 62"
    );
}

/// **A follow walks `FollowOrder::walk_data@00486b50`'s three ranges,
/// its own first** (item 4884, `docs/CHECKSUM.md` §24.3): `oxx`, `whose`,
/// `uid2` (`+0x14..+0x1e`), the flags byte, then `TargetOrder`'s `ox`,
/// `whom`, `uid` (`+0x8..+0x12`). run1861 on 6705: record 0's follow of
/// `1/0`, `00 00 00 00 01 00 00 00 06 00`, `04`, then the same ten.
#[test]
fn a_follow_walks_its_own_ten_bytes_then_its_flags_then_its_target() {
    use crate::orders::{Body, FollowOrder, Order, flag};
    use crate::world::Pos;
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    let v = sim.add_unit(crate::Unit::new(1, 3, Pos::new(960, 480), 10));
    let u = sim.add_unit(crate::Unit::new(0, 16, Pos::new(480, 480), 10));
    sim.units[u].orders.push_back(Order {
        flags: flag::ACTION,
        body: Body::Follow(FollowOrder::new(v)),
    });
    let record = sim.units[u].index;
    let ranges = sim.checksum_units().ranges;
    let at = ranges
        .iter()
        .position(|r| r.record == record && r.field == "order.type")
        .expect("the order's type");
    let walked: Vec<(&str, Vec<u8>)> = ranges[at + 2..]
        .iter()
        .take_while(|r| r.field.starts_with("order."))
        .map(|r| (r.field, r.bytes.clone()))
        .collect();
    let mut target = Vec::new();
    target.extend_from_slice(&i32::from(sim.units[v].index).to_le_bytes());
    target.extend_from_slice(&1i32.to_le_bytes());
    target.extend_from_slice(&sim.units[v].uid.to_le_bytes());
    assert_eq!(
        walked,
        vec![
            ("order.follow", target.clone()),
            ("order.flags", vec![4]),
            ("order.target", target),
        ],
        "run1861's record 0"
    );
}

/// **A garrison walks `GarrisonOrder::walk_data@00484690`'s three ranges**
/// (item 4440, `docs/RECGAME.md` §7): the flags byte, `TargetOrder`'s
/// `ox`, `whom`, `uid` (the building) and its own `search` (`+0x14`, four
/// bytes). The 2017 sample's 2888: computer 4's Citizen `4/2` under the
/// bell, `1a 00 00 00`, `00`, then `04`, `d0 07 00 00 04 00 00 00 00 00`,
/// `01 00 00 00`.
#[test]
fn a_garrison_walks_its_target_and_its_search() {
    use crate::orders::{Body, Order, flag};
    use crate::world::Pos;
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    let u = sim.add_unit(crate::Unit::new(1, 16, Pos::new(480, 480), 10));
    let b = sim.add_building(1, Pos::new(960, 960), 0);
    sim.buildings[b].index = 2000;
    sim.buildings[b].uid = 7;
    for search in [true, false] {
        sim.units[u].orders.clear();
        sim.units[u].orders.push_back(Order {
            flags: flag::ACTION,
            body: Body::Garrison {
                building: b,
                search,
            },
        });
        let record = sim.units[u].index;
        let ranges = sim.checksum_units().ranges;
        let at = ranges
            .iter()
            .position(|r| r.record == record && r.field == "order.type")
            .expect("the order's type");
        assert_eq!(ranges[at].bytes, 0x1ai32.to_le_bytes(), "GARRISON");
        let walked: Vec<(&str, Vec<u8>)> = ranges[at + 2..]
            .iter()
            .take_while(|r| r.field.starts_with("order."))
            .map(|r| (r.field, r.bytes.clone()))
            .collect();
        let mut target = Vec::new();
        target.extend_from_slice(&2000i32.to_le_bytes());
        target.extend_from_slice(&1i32.to_le_bytes());
        target.extend_from_slice(&7u16.to_le_bytes());
        assert_eq!(
            walked,
            vec![
                ("order.flags", vec![4]),
                ("order.target", target),
                ("order.search", i32::from(search).to_le_bytes().to_vec()),
            ],
            "the sample's 4/2 on 2888, search {search}"
        );
    }
}

/// **A repair walks `TargetOrder::walk_data@0047f220`'s two ranges** (item
/// 4479, `docs/RECGAME.md` §7): `RepairOrder` has no walker of its own,
/// so the flags byte and `ox`, `whom`, `uid` (the building), then the
/// guys. The 2017 sample's 3921: player 3's unit `3/11` (TI 50), its second
/// order `0d 00 00 00`, `00`, then `04`, `da 07 00 00 03 00 00 00 31 00`.
#[test]
fn a_repair_walks_its_flags_and_its_target() {
    use crate::orders::{Body, Order, flag};
    use crate::world::Pos;
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 4);
    let u = sim.add_unit(crate::Unit::new(3, 50, Pos::new(480, 480), 10));
    let b = sim.add_building(3, Pos::new(960, 960), 0);
    sim.buildings[b].index = 2010;
    sim.buildings[b].uid = 0x31;
    sim.units[u].orders.push_back(Order {
        flags: flag::ACTION,
        body: Body::Repair(b),
    });
    let record = sim.units[u].index;
    let ranges = sim.checksum_units().ranges;
    let at = ranges
        .iter()
        .position(|r| r.record == record && r.field == "order.type")
        .expect("the order's type");
    assert_eq!(ranges[at].bytes, 13i32.to_le_bytes(), "REPAIR");
    let walked: Vec<(&str, Vec<u8>)> = ranges[at + 2..]
        .iter()
        .take_while(|r| r.field.starts_with("order."))
        .map(|r| (r.field, r.bytes.clone()))
        .collect();
    assert_eq!(
        walked,
        vec![
            ("order.flags", vec![4]),
            ("order.target", vec![0xda, 0x07, 0, 0, 3, 0, 0, 0, 0x31, 0]),
        ],
        "the sample's 3/11 on 3921"
    );
}

/// **A missile's strike walks `AirAttackGroundOrder::walk_data@004875a0`'s
/// five ranges** (item 4459, `docs/CHECKSUM.md` §18): the flags byte, the
/// `AttackGroundOrder` point with `accuracy` and `attack_unit`
/// (`+0x4..+0x14`), the flags byte again, the `AirOrder` row (`oxx`..
/// `returning`) and the class's own `total_time`, `sx`, `sy`. run1721 on
/// 2587: the missile `1/84` (TI 316) laid in its silo, `18 00 00 00`, `00`,
/// `04`, (3168, 30816, 0, 0), `04`, (−1, −1, 1600, 0, 0, 0), (0, 0, 0); with
/// a home, the silo's object and owner.
#[test]
fn a_missile_s_strike_walks_its_point_its_air_row_and_its_own_three() {
    use crate::orders::{AirAttackGroundOrder, Body, CRUISING_ALT, Order, flag};
    use crate::world::Pos;
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    let u = sim.add_unit(crate::Unit::new(1, 16, Pos::new(480, 480), 10));
    let b = sim.add_building(1, Pos::new(960, 960), 0);
    sim.buildings[b].index = 2003;
    for (home, oxx, whose, alt, turn, returning) in [
        (None, -1i32, -1i32, CRUISING_ALT, 0, false),
        (Some(b), 2003, 1, CRUISING_ALT + 200, -1, true),
    ] {
        sim.units[u].orders.clear();
        sim.units[u].orders.push_back(Order {
            flags: flag::ACTION,
            body: Body::AirAttackGround(AirAttackGroundOrder {
                at: Pos::new(3168, 30816),
                home: home.map(crate::combat::Obj::Building),
                cruising_alt: alt,
                sharp_turn: turn,
                returning,
            }),
        });
        let record = sim.units[u].index;
        let ranges = sim.checksum_units().ranges;
        let at = ranges
            .iter()
            .position(|r| r.record == record && r.field == "order.type")
            .expect("the order's type");
        assert_eq!(ranges[at].bytes, 0x18i32.to_le_bytes(), "AIR_ATTACK_GROUND");
        let walked: Vec<(&str, Vec<u8>)> = ranges[at + 2..]
            .iter()
            .take_while(|r| r.field.starts_with("order."))
            .map(|r| (r.field, r.bytes.clone()))
            .collect();
        assert_eq!(
            walked,
            vec![
                ("order.flags", vec![4]),
                (
                    "order.attack_ground",
                    [3168i32, 30816, 0, 0].map(i32::to_le_bytes).concat()
                ),
                ("order.flags", vec![4]),
                (
                    "order.air",
                    [oxx, whose, alt, turn, 0, i32::from(returning)]
                        .map(i32::to_le_bytes)
                        .concat()
                ),
                ("order.air_attack_ground", vec![0; 12]),
            ],
            "run1721's 1/84 on 2587, home {home:?}"
        );
    }
}

/// **A siege unit's ground order walks `AttackGroundOrder::walk_data@
/// 00487a60`'s two ranges** (item 4606, `docs/RECGAME.md` §13.3): the
/// flags byte through the virtual base, then `att_x`, `att_y`, `accuracy`
/// (our `sea`) and `attack_unit` (`+0x4..+0x14`). run1799 on 2962: who=2's
/// Howitzer `2/77` holds `17 00 00 00`, `00`, `80` (fired), (12984, 22872, 0, 1)
/// ahead of its attack. Without the arm the walk went from the node byte
/// straight to the next order's type.
#[test]
fn a_ground_order_walks_its_flags_and_its_point() {
    use crate::orders::{AttackGroundOrder, Body, Order, flag};
    use crate::world::Pos;
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    let u = sim.add_unit(crate::Unit::new(1, 16, Pos::new(480, 480), 10));
    for (flags, sea, shots) in [(flag::FIRED, false, 1u8), (0, true, 2)] {
        sim.units[u].orders.clear();
        sim.units[u].orders.push_back(Order {
            flags,
            body: Body::AttackGround(AttackGroundOrder {
                at: Pos::new(12984, 22872),
                sea,
                attack_unit: shots,
            }),
        });
        let record = sim.units[u].index;
        let ranges = sim.checksum_units().ranges;
        let at = ranges
            .iter()
            .position(|r| r.record == record && r.field == "order.type")
            .expect("the order's type");
        assert_eq!(ranges[at].bytes, 0x17i32.to_le_bytes(), "ATTACK_GROUND");
        let walked: Vec<(&str, Vec<u8>)> = ranges[at + 2..]
            .iter()
            .take_while(|r| r.field.starts_with("order."))
            .map(|r| (r.field, r.bytes.clone()))
            .collect();
        assert_eq!(
            walked,
            vec![
                ("order.flags", vec![flags]),
                (
                    "order.attack_ground",
                    [12984i32, 22872, i32::from(sea), i32::from(shots)]
                        .map(i32::to_le_bytes)
                        .concat()
                ),
            ],
            "run1799's 2/77 on 2962, flags {flags:#x}"
        );
    }
}

/// **A think walks the base's `UnitOrder::walk_data@0047f2b0`** (item
/// 4414, `docs/RECGAME.md` §7): `ThinkOrder::vftable@00b48d88`'s `+0x8`
/// is the base's walker, the flags byte alone. run1697 on 532: the
/// person's Citizen `3/6`, a move then a think, `1b 00 00 00`, `00`, `04`.
/// **A hangar's `launching` walks its pointer from the first launch on,
/// and the array behind it** (item 4465, [`crate::cities::building::Launching`]):
/// never launched, the byte 0 and nothing more; holding a missile, the
/// byte 1, length 1, size 4, `increment` −1, flags 0 and the unit's `o`
/// (run1721's silo `1/2022` on 2588); emptied, the byte 1 and length 0
/// (on 2618); the fifth entry doubles the size to 8.
#[test]
fn a_hangar_s_launching_walks_its_pointer_from_the_first_launch_and_its_array() {
    use crate::world::Pos;
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    let b = sim.add_building(1, Pos::new(960, 960), 0);
    sim.buildings[b].index = 2022;
    let units: Vec<usize> = (0..5)
        .map(|_| sim.add_unit(crate::Unit::new(1, 16, Pos::new(480, 480), 10)))
        .collect();
    let os: Vec<i16> = units.iter().map(|&u| sim.units[u].index).collect();
    let walked = |sim: &crate::Sim| -> Vec<(&'static str, Vec<u8>)> {
        let ranges = sim.checksum_builds(&|_| -1).ranges;
        let at = ranges
            .iter()
            .position(|r| r.record == 2022 && r.field == "launching")
            .expect("the pointer's byte");
        ranges[at..]
            .iter()
            .take_while(|r| r.field.starts_with("launching"))
            .map(|r| (r.field, r.bytes.clone()))
            .collect()
    };
    assert_eq!(walked(&sim), [("launching", vec![0])], "never launched");
    sim.buildings[b].launching.push(units[0]);
    let o = i32::from(os[0]).to_le_bytes().to_vec();
    assert_eq!(
        walked(&sim),
        [
            ("launching", vec![1]),
            ("launching.length", vec![1, 0, 0, 0]),
            ("launching.size", vec![4, 0, 0, 0]),
            ("launching.increment", vec![0xff, 0xff]),
            ("launching.flags", vec![0]),
            ("launching[k]", o),
        ],
        "one missile in the silo"
    );
    sim.buildings[b].launching.remove(0);
    assert_eq!(
        walked(&sim),
        [("launching", vec![1]), ("launching.length", vec![0; 4])],
        "emptied, the block kept"
    );
    for &u in &units {
        sim.buildings[b].launching.push(u);
    }
    let w = walked(&sim);
    assert_eq!(w[1].1, vec![5, 0, 0, 0]);
    assert_eq!(w[2].1, vec![8, 0, 0, 0], "4, then doubled");
    let list: Vec<u8> = os
        .iter()
        .flat_map(|&o| i32::from(o).to_le_bytes())
        .collect();
    assert_eq!(w[5].1, list, "in the order they joined, by o");
}

#[test]
fn a_think_walks_its_flags_byte() {
    use crate::orders::{Body, Order, flag};
    use crate::world::Pos;
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    let u = sim.add_unit(crate::Unit::new(1, 16, Pos::new(480, 480), 10));
    sim.units[u].orders.push_back(Order {
        flags: flag::ACTION,
        body: Body::Think,
    });
    let record = sim.units[u].index;
    let ranges = sim.checksum_units().ranges;
    let at = ranges
        .iter()
        .position(|r| r.record == record && r.field == "order.type")
        .expect("the order's type");
    assert_eq!(ranges[at].bytes, 27i32.to_le_bytes(), "THINK");
    let walked: Vec<(&str, Vec<u8>)> = ranges[at + 2..]
        .iter()
        .take_while(|r| r.field.starts_with("order."))
        .map(|r| (r.field, r.bytes.clone()))
        .collect();
    assert_eq!(walked, vec![("order.flags", vec![4])], "run1697's 3/6");
}

#[test]
fn queued_attacks_keep_their_own_target_generation_and_fields() {
    use crate::combat::Obj;
    use crate::orders::{Body, QueuePos};
    use crate::world::Pos;

    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    let u = sim.add_unit(crate::Unit::new(1, 16, Pos::new(480, 480), 10));
    let v = sim.add_unit(crate::Unit::new(0, 3, Pos::new(960, 480), 10));
    let w = sim.add_unit(crate::Unit::new(0, 4, Pos::new(960, 960), 10));
    sim.units[v].uid = 17;
    sim.units[w].uid = 29;
    sim.add_attack_order(u, Obj::Unit(v), QueuePos::New, true, true);
    sim.add_attack_order(u, Obj::Unit(w), QueuePos::Last, false, false);
    // A reused object number must leave a queued order's old UID intact.
    sim.units[w].uid = 30;
    let Body::Attack(a) = &mut sim.units[u].orders[0].body else {
        unreachable!()
    };
    a.def = Some(Pos::new(480, 960));
    a.defensive = true;
    a.ever_in_range = true;
    a.new_ord = false;
    let fields = |s: &crate::Sim, field| {
        s.checksum_units()
            .ranges
            .into_iter()
            .filter(|r| r.field == field)
            .map(|r| r.bytes)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        fields(&sim, "order.target"),
        [
            [3, 0, 0, 0, 0, 0, 0, 0, 17, 0],
            [4, 0, 0, 0, 0, 0, 0, 0, 29, 0]
        ]
    );
    assert_eq!(
        fields(&sim, "order.attack"),
        [
            [224, 1, 0, 0, 192, 3, 0, 0, 1, 1, 0, 1, 0],
            [255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 1]
        ]
    );
    sim.set_attack_target(u, Some(Obj::Unit(w)));
    sim.set_attack_mandatory(u, false);
    assert_eq!(
        fields(&sim, "order.target"),
        [
            [4, 0, 0, 0, 0, 0, 0, 0, 30, 0],
            [4, 0, 0, 0, 0, 0, 0, 0, 29, 0]
        ]
    );
    assert_eq!(fields(&sim, "order.attack")[0][8], 0);
}

/// **A detector building's flags carry `0x40`** (item 4412, run1697's
/// Lookout `3/2008` on 525: ours 1, theirs 0x41): `Object::init@00647750:39`
/// ORs `0x40` into `SubObjectData::flags` when vslot `+0x148` answers the
/// type's `DETECT` objmask (`0x2000000`), for a building as for a unit.
#[test]
fn a_detector_building_s_flags_carry_0x40() {
    use crate::cities::build::{BuildType, Ident};
    use crate::world::Pos;
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(60, 60), 2);
    for masks in [0, crate::combat::mask::DETECT] {
        sim.tables.build_types.push(BuildType {
            ident: Ident::Other,
            combat: Some(crate::combat::Profile {
                obj_masks: masks,
                ..Default::default()
            }),
            ..BuildType::default()
        });
    }
    let plain = sim.add_building(0, Pos::new(1152, 1152), 2);
    let lookout = sim.add_building(0, Pos::new(2304, 2304), 2);
    sim.buildings[plain].ty = Some(0);
    sim.buildings[lookout].ty = Some(1);
    let line = sim.checksum_builds(&|_| 0);
    let flags: Vec<u8> = line
        .ranges
        .iter()
        .filter(|r| r.field == "flags")
        .map(|r| r.bytes[0])
        .collect();
    assert_eq!(flags.len(), 2);
    assert_eq!(flags[0] & 0x40, 0, "no DETECT: no 0x40");
    assert_eq!(flags[1] & 0x40, 0x40, "DETECT: 0x40");
}

#[test]
fn streaming_adler_methods_match_naive_byte_fold() {
    let naive = |seed: u32, data: &[u8]| -> u32 {
        let mut a = (seed & 0xffff) % 65521;
        let mut b = (seed >> 16) % 65521;
        for &x in data {
            a = (a + u32::from(x)) % 65521;
            b = (b + a) % 65521;
        }
        (b << 16) | a
    };

    let mut expected = Vec::new();
    let mut h = Adler::new();
    // Mix eat, eat_byte, eat_zeros, eat_u16_slice_le, eat_i32_slice_le across 16 and 4096 bounds.
    let prefix: Vec<u8> = (0..37).map(|i| (i * 13 + 7) as u8).collect();
    h.eat(&prefix);
    expected.extend_from_slice(&prefix);

    for &b in &[0u8, 1, 255, 128, 42] {
        h.eat_byte(b);
        expected.push(b);
    }

    for &zeros in &[0usize, 1, 17, 4096, 65521, 70000] {
        h.eat_zeros(zeros);
        expected.extend(std::iter::repeat_n(0u8, zeros));
    }

    let u16s: Vec<u16> = (0..520)
        .map(|i| (i as u16).wrapping_mul(317).wrapping_add(5))
        .collect();
    h.eat_u16_slice_le(&u16s);
    for &v in &u16s {
        expected.extend_from_slice(&v.to_le_bytes());
    }

    let i32s: Vec<i32> = (-200..200).map(|i| i * 100_003 - 17).collect();
    h.eat_i32_slice_le(&i32s);
    for &v in &i32s {
        expected.extend_from_slice(&v.to_le_bytes());
    }

    let tail = vec![255u8; 5000];
    h.eat(&tail);
    expected.extend_from_slice(&tail);

    assert_eq!(h.finish(), naive(1, &expected));
}

#[test]
fn streaming_checksum_walkers_match_materialised_lines() {
    use crate::cities::build::{BuildType, Ident};
    use crate::world::{Cell, Pos, World};

    let mut sim = crate::Sim::new(crate::Tuning::RON, World::new(8, 8), 3);
    sim.tables.build_types.push(BuildType {
        ident: Ident::Other,
        ..BuildType::default()
    });
    sim.tables.build_types.push(BuildType {
        ident: Ident::Farm,
        ..BuildType::default()
    });
    sim.tables.unit_types.push(crate::UnitType::default());

    sim.setup().add_goody_item(Pos::new(1000, 1200), true, 3);
    let c0 = sim.add_building(0, Pos::new(1152, 1152), 2);
    sim.buildings[c0].ty = Some(0);
    let f0 = sim.add_building(0, Pos::new(1536, 1152), 2);
    sim.buildings[f0].ty = Some(1);
    let c1 = sim.add_building(1, Pos::new(2304, 2304), 2);
    sim.buildings[c1].ty = Some(0);
    let u0 = sim.add_unit(crate::Unit::new(0, 0, Pos::new(1200, 1200), 100));
    let u1 = sim.add_unit(crate::Unit::new(1, 0, Pos::new(2400, 2400), 100));
    sim.units[u0].ty = Some(0);
    sim.units[u1].ty = Some(0);
    sim.movement.coll.set(19, 35, true);
    sim.movement.coll.set(31, 32, true);
    sim.world.set_cell_data(
        Cell::new(1, 2),
        crate::world::CellData {
            flags: 0x1234,
            land: -1,
            ..Default::default()
        },
    );

    let gpiece = |b: usize| (b as i32) * 7 + 11;
    assert_eq!(sim.checksum_items_adler(), sim.checksum_items().adler());
    assert_eq!(sim.checksum_goods_adler(), sim.checksum_goods().adler());
    assert_eq!(sim.checksum_cities_adler(), sim.checksum_cities().adler());
    assert_eq!(
        sim.checksum_builds_adler(&gpiece),
        sim.checksum_builds(&gpiece).adler()
    );
    assert_eq!(sim.checksum_units_adler(), sim.checksum_units().adler());
    assert_eq!(sim.checksum_guys_adler(), sim.checksum_guys().adler());
    assert_eq!(
        sim.checksum_units_and_guys_adler(),
        (sim.checksum_units().adler(), sim.checksum_guys().adler())
    );
    assert_eq!(sim.checksum_groups_adler(), sim.checksum_groups().adler());
    assert_eq!(sim.checksum_leaders_adler(), sim.checksum_leaders().adler());
    assert_eq!(sim.checksum_world_adler(), sim.checksum_world().adler());
    assert_eq!(
        sim.checksum_ammo_adler(),
        sim.checksum_ammo().map(|l| l.adler())
    );
    assert_eq!(
        sim.checksum_deaths_adler(),
        sim.checksum_deaths().map(|l| l.adler())
    );
}

#[test]
fn coll_grid_block_body_and_any_in_cell_match_bit_reference() {
    use crate::movement::collide::CollGrid;

    let mut grid = CollGrid::new(5, 4);
    for (x, y) in [
        (0, 0),
        (15, 0),
        (0, 15),
        (15, 15),
        (16, 16),
        (19, 17),
        (31, 31),
        (64, 48),
        (79, 63),
    ] {
        grid.set(x, y, true);
    }
    for cy in -1..=4 {
        for cx in -1..=5 {
            let mut expected = [0u8; 96];
            let mut any = false;
            for x in 0..16 {
                let mut col = 0u16;
                for y in 0..16 {
                    if grid.get(cx * 16 + x, cy * 16 + y) {
                        col |= 1u16 << y;
                        any = true;
                    }
                }
                expected[(x as usize) * 2..(x as usize) * 2 + 2]
                    .copy_from_slice(&col.to_le_bytes());
            }
            assert_eq!(grid.any_in_cell(cx, cy), any, "any_in_cell ({cx},{cy})");
            assert_eq!(grid.block_body(cx, cy), expected, "block_body ({cx},{cy})");
        }
    }
}

#[test]
fn incremental_indices_match_full_scans_across_tick_spawns_and_deaths() {
    use crate::ai::ai_load::uflags2;
    use crate::cities::build::{BuildType, Ident};
    use crate::world::{Pos, World};

    let mut sim = crate::Sim::new(crate::Tuning::RON, World::new(8, 8), 2);
    let mut hero_ty = crate::UnitType {
        type_index: 0x162, // THEMONARCH
        ..Default::default()
    };
    hero_ty.cols.unit_flags2 = uflags2::FLAG2_GENERAL;
    sim.tables.unit_types.push(hero_ty);

    let foot_ty = crate::UnitType {
        type_index: 50,
        ..Default::default()
    };
    sim.tables.unit_types.push(foot_ty);

    sim.tables.build_types.push(BuildType {
        ident: Ident::Other,
        ..BuildType::default()
    });

    // Spawn a regular unit and a hero, then tick to activate incremental indices.
    let mut foot = crate::Unit::new(0, 0, Pos::new(1200, 1200), 100);
    foot.ty = Some(1);
    foot.type_index = 50;
    let u_foot = sim.add_unit(foot);

    let mut hero = crate::Unit::new(0, 1, Pos::new(1250, 1250), 100);
    hero.ty = Some(0);
    hero.type_index = 0x162;
    let u_hero = sim.add_unit(hero);

    let b0 = sim.add_building(0, Pos::new(1300, 1300), 2);
    sim.buildings[b0].ty = Some(0);

    sim.tick();

    assert!(sim.has_general(u_foot, 0x162));
    assert!(!sim.has_general(u_foot, 0x165));
    assert!(!sim.fouche_stands(0));
    assert_eq!(
        sim.object_holding(0, 0),
        Some(crate::combat::Obj::Unit(u_foot))
    );
    assert_eq!(sim.unit_holding(0, 1), Some(u_hero));
    assert_eq!(sim.building_holding(0, sim.buildings[b0].index), Some(b0));
    assert_eq!(sim.captain_of(u_foot), u_foot);
    assert!(sim.has_at_least_units(2));
    assert!(!sim.has_at_least_units(3));

    // Re-enter the tick's entry state (what `tick` does at its head) so the
    // spawn and the close below run the incremental paths: since the tick's
    // exit clears `ready`, a read between ticks takes the plain scan, and this
    // test had gone vacuous (Neon's A5 on DECISIONS 193 §2; item 5344).
    sim.sync_hero_index();
    sim.sync_wonder_index();
    sim.sync_object_slots();
    assert!(
        sim.roster.hero_index.ready
            && sim.roster.object_slots.ready
            && sim.cities.wonder_index.ready
    );

    // Add a Fouché mid-run and verify fouche_stands flips to true.
    let mut fouche = crate::Unit::new(0, 2, Pos::new(1300, 1300), 100);
    fouche.ty = Some(0);
    fouche.type_index = crate::ai::ai_sites::FOUCHE;
    let u_fouche = sim.add_unit(fouche);
    assert!(sim.fouche_stands(0));
    assert_eq!(sim.unit_holding(0, 2), Some(u_fouche));
    assert!(sim.has_at_least_units(3));

    // Close the hero and verify hero_index drops it cleanly.
    sim.units[u_hero].health = 0;
    sim.close_caster_slot(u_hero);
    assert!(!sim.has_general(u_foot, 0x162));
    assert!(!sim.has_at_least_units(3));
    // Still on the incremental paths, then the tick's exit state.
    assert!(sim.roster.hero_index.ready && sim.roster.object_slots.ready);
    sim.roster.object_slots.in_tick = false;
    sim.roster.object_slots.ready = false;
    sim.roster.hero_index.ready = false;
    sim.cities.wonder_index.ready = false;
    // And the plain scans agree with what the indices answered.
    assert!(sim.fouche_stands(0));
    assert_eq!(sim.unit_holding(0, 2), Some(u_fouche));
    assert!(!sim.has_general(u_foot, 0x162));

    // In-place harness mutation of a building's slot index followed by
    // `Sim::setup()` must invalidate derived caches so lookups match the scan,
    // including while `object_slots.in_tick` is active.
    let old_b_index = sim.buildings[b0].index;
    let new_b_index = old_b_index + 5;
    sim.buildings[b0].index = new_b_index;
    let _ = sim.setup();
    assert_eq!(sim.building_holding(0, old_b_index), None);
    assert_eq!(sim.building_holding(0, new_b_index), Some(b0));
    assert_eq!(
        sim.object_holding(0, new_b_index),
        Some(crate::combat::Obj::Building(b0))
    );
    sim.tick();
    sim.roster.object_slots.in_tick = true;
    assert_eq!(sim.building_holding(0, old_b_index), None);
    assert_eq!(sim.building_holding(0, new_b_index), Some(b0));
    assert_eq!(sim.unit_by_o(0, 0), Some(u_foot));
    sim.roster.object_slots.in_tick = false;
    // Out-of-tick direct owner mutation without `Sim::setup()` still reads the
    // live vector via the linear fallback.
    sim.units[u_foot].owner = 1;
    assert_eq!(sim.unit_by_o(0, 0), None);
    assert_eq!(sim.unit_by_o(1, 0), Some(u_foot));

    // Verify PieceCache matches BTreeMap lookups for present, absent, and unmapped pieces.
    sim.roster.art.insert_piece_slot(77, 3, 19);
    sim.roster.art.insert_gaia_length((0x192, 0, 1), 11);
    sim.tick();
    assert!(sim.packet_has(u_foot, 77, 3));
    assert!(!sim.packet_has(u_foot, 77, 4));
    assert_eq!(sim.slot_length(u_foot, 77, 3), Some(19));
    assert_eq!(
        sim.slot_length(u_foot, 77, 4),
        Some(crate::units::anim::MISSING)
    );
    assert!(!sim.packet_has(u_foot, 999, 3));

    // Verify flat-triangle fast path in World::data_z matches edge values and non-flat slopes.
    let mut w = crate::World::new(4, 4);
    let n_corners = (w.corner_stride() * (4 * 4 + 1)) as usize;
    for bits in [
        0x0000_0000u32,
        0x8000_0000,
        0x4248_0000,
        0xc248_0000,
        0x3f80_0000,
    ] {
        let s = crate::num::single::Single(bits);
        assert!(w.set_corner_singles(vec![s; n_corners]));
        for &(x, y) in &[(0, 0), (96, 96), (191, 191), (10, 180), (180, 10)] {
            assert_eq!(w.data_z(x, y), (s.to_i32(), true));
        }
    }
}

/// **`World::data_z`'s slope memo agrees with the arithmetic** on a rough
/// grid: every corner a different single (fractions, negatives, a `-0`),
/// every point asked twice, so the second ask is the memo's. The memo's
/// own `#[cfg(test)]` check compares each answer with
/// `World::slope_z`; this test is what reaches the sloped arm on a grid
/// whose triangles are all different.
#[test]
fn data_z_slope_memo_agrees_on_a_rough_grid() {
    use crate::num::single::Single;
    let mut w = crate::World::new(3, 3);
    let n = (w.corner_stride() * (4 * 3 + 1)) as usize;
    let third = Single::from_i32(1).divss(Single::from_i32(3));
    let grid: Vec<Single> = (0..n as i32)
        .map(|i| match i % 7 {
            0 => Single::from_bits(0x8000_0000),
            1 => Single::from_i32(-(i % 23)),
            _ => Single::from_i32((i * 7919) % 311).mulss(third),
        })
        .collect();
    assert!(w.set_corner_singles(grid));
    let mut seen = Vec::new();
    for pass in 0..2 {
        let mut k = 0;
        for y in (0..12 * 192).step_by(53) {
            for x in (0..12 * 192).step_by(47) {
                let z = w.data_z(x, y);
                if pass == 0 {
                    seen.push(z);
                } else {
                    assert_eq!(z, seen[k], "data_z({x}, {y}) on the second ask");
                }
                k += 1;
            }
        }
    }
}

/// **The groups line's slot holders agree with the scans** when a slot is
/// crowded: two pushed entries on one slot (the first is the record), an
/// unlinked army a newer push overrides, two unlinked armies of which the
/// second took a record (`names`), and a linked army behind an unlinked
/// one. `group_slot_image_with`'s own `#[cfg(test)]` check compares every
/// slot's holders with `Sim::pool_army` and `Sim::pool_pushed`.
#[test]
fn group_slot_holders_agree_with_the_scans_on_crowded_slots() {
    use crate::groups::group::{GroupState, Pushed};
    let mut sim = crate::Sim::new(crate::Tuning::RON, crate::world::World::new(8, 8), 2);
    let push = |sim: &mut crate::Sim, pool: u8, stamp: i64| {
        sim.orders.pushed.push(Pushed {
            who: 1,
            list: Vec::new(),
            state: GroupState {
                pool: Some(pool),
                stamp,
                ..GroupState::default()
            },
            builds: Vec::new(),
        });
    };
    let army = |sim: &mut crate::Sim,
                k: usize,
                pool: u8,
                stamp: i64,
                unlinked: bool,
                names: Option<i16>| {
        let a = &mut sim.ai.armies[1].list[k];
        a.valid = true;
        a.group.pool = Some(pool);
        a.group.stamp = stamp;
        a.group.unlinked = unlinked;
        a.group.names = names;
    };
    // Slot 5: two pushed entries, no army.
    push(&mut sim, 5, 3);
    push(&mut sim, 5, 7);
    // Slot 6: an unlinked army, and a push newer than it.
    army(&mut sim, 0, 6, 10, true, None);
    push(&mut sim, 6, 20);
    // Slot 7: two unlinked armies, the second named, and an older push.
    army(&mut sim, 1, 7, 30, true, None);
    army(&mut sim, 2, 7, 40, true, Some(12));
    push(&mut sim, 7, 35);
    // Slot 8: an unlinked army before a linked one.
    army(&mut sim, 3, 8, 50, true, None);
    army(&mut sim, 4, 8, 60, false, None);
    let line = sim.checksum_groups();
    assert!(!line.ranges.is_empty());
    for s in 5..=8u8 {
        let id = 64 + usize::from(s);
        let _ = sim.group_slot_image(id);
    }
    assert_eq!(sim.pool_army(1, 6), None, "the newer push holds slot 6");
    assert_eq!(
        sim.pool_army(1, 7),
        Some(2),
        "the named army, newer than the push, holds slot 7"
    );
    assert_eq!(sim.pool_army(1, 8), Some(4), "the linked army holds slot 8");
}

/// **The leaders walk's arms answer the fields they name**: every arm of
/// `Sim::walk_leader_long` matches an index in `LEADER_FIELDS`, found at
/// compile time from the name it once matched as a string; each index
/// must be in the table and hold that name, and no two arms share one.
#[test]
fn leader_arms_answer_the_fields_they_name() {
    use super::leaders::{LEADER_FIELDS, arm::NAMES};
    let mut seen = std::collections::BTreeSet::new();
    for &(k, name) in NAMES {
        assert!(k < LEADER_FIELDS.len(), "arm {name} is in the table");
        assert_eq!(LEADER_FIELDS[k].0, name, "arm {name}'s index");
        assert!(seen.insert(k), "arm {name}'s index is its own");
    }
}

/// **The streamed world sum is the named ranges' sum on a world whose cells
/// all differ**: every field of every cell's record takes a value its
/// neighbours do not (flags, land, both regions and their numbers, the
/// chain's pair on an empty cell and under a unit, value, goods, both
/// claimants, the three counts, `was_seen`), so a byte the streamed walk
/// ([`crate::checksum::world`]'s `cells_section` for the sum) misplaces,
/// drops or reads off a neighbouring cell parts the two. Seen red with the
/// value and goods bytes swapped, and with `was_seen` read one cell on.
#[test]
fn the_streamed_world_sum_is_the_ranges_sum_on_cells_that_all_differ() {
    use crate::world::{Cell, CellData, Owner, Pos, Terrain, World};

    let (xs, ys) = (6, 5);
    let mut sim = crate::Sim::new(crate::Tuning::RON, World::new(xs, ys), 3);
    sim.tables.unit_types.push(crate::UnitType::default());
    let land = sim.world.add_region(Terrain::Land);
    let other = sim.world.add_region(Terrain::Land);
    sim.world.set_region_number(land, 7);
    sim.world.set_region_number(other, 300);
    assert!(sim.world.set_fog(vec![0; (xs * ys * 4) as usize]));
    for y in 0..ys {
        for x in 0..xs {
            let c = Cell::new(x, y);
            let k = (y * xs + x) as u8;
            sim.world.set_cell_data(
                c,
                CellData {
                    flags: 0x0100 + u16::from(k) * 3,
                    land: -(k as i8) - 1,
                    land_sub: 40 + k,
                    region2: (!k.is_multiple_of(3)).then_some(if k.is_multiple_of(2) {
                        land
                    } else {
                        other
                    }),
                    val: 80 + k,
                    goods: 120 + k,
                    blocked: 160 + k,
                    solid: (k as i8) - 20,
                    bad: 200 + k,
                    down: -2 - i16::from(k),
                    down_who: 500 + i16::from(k),
                },
            );
            if k % 4 != 1 {
                sim.world
                    .set_region(c, if k.is_multiple_of(2) { other } else { land });
            }
            let claim = |n: u8| match n % 4 {
                0 => Owner::None,
                1 => Owner::Ambiguous,
                n => Owner::Player(n - 2),
            };
            sim.world.set_owner(c, claim(k), claim(k / 2 + 1));
            // Two of the cell's four fog cells, by two leaders' bits.
            sim.world.set_seen(2 * x, 2 * y, 1 << (k % 3));
            sim.world.set_seen(2 * x + 1, 2 * y + 1, 1 << ((k + 1) % 3));
        }
    }
    // A unit heads one cell's chain: its number and owner print there.
    let u = sim.add_unit(crate::Unit::new(1, 0, Pos::new(1200, 1500), 100));
    sim.units[u].ty = Some(0);
    sim.movement.coll.set(19, 35, true);

    let ranges = sim.checksum_world();
    assert_eq!(sim.checksum_world_adler(), ranges.adler());
    // And the cells are what makes the line differ: the same world with one
    // cell's value moved prints another sum.
    let before = sim.checksum_world_adler();
    let mut d = sim.world.cell_data(Cell::new(4, 3));
    d.val ^= 0x55;
    sim.world.set_cell_data(Cell::new(4, 3), d);
    assert_ne!(sim.checksum_world_adler(), before);
    assert_eq!(sim.checksum_world_adler(), sim.checksum_world().adler());
}
