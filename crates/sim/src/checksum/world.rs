//! **The world line** (`World::walk_data@006b5cf0` with part −1,
//! `docs/CHECKSUM.md` §8 and §21): the walker reads `WorldData` (the
//! world at the global `0x00c06188`) section by section, and the record
//! prints each section's own sum, sections 0 to 14, before the line's.
//! Sections 0 and 14 walk nothing. In walk order:
//!
//! | section | ranges |
//! |---|---|
//! | 1 | `xs`, `ys` |
//! | 2 | `start_x`, `start_y`, `start_city_x`, `start_city_y`, each a `SimpleArray<WCoord>` |
//! | 3 | `oil_x`, `oil_y`, the same |
//! | 4 | `size`..`seed`, 30 ints |
//! | 5 | each `WData` cell, `[+0x0, +0x15)`, 16 fields ([`CELL_FIELDS`]) |
//! | 6 | `tdata`'s masks, then `seen`, `seen2`, `seen3` |
//! | 7 | `wcoord_seen` |
//! | 8 | `danger[0..8]` |
//! | 9 | per cell its collision block's presence local; for a cell with a block its `[+0x0, +0x8)` and `[+0xc, +0x6c)` |
//! | 10 | the terrain's `halfland_locs` (`Array<WCoordData>`) |
//! | 11–13 | `halfland_types`, `halfland_subtypes`, `nuke_hits` (`SimpleArray<int>`) |
//!
//! Each range is emitted as leaves ([`super::leaders::Leaf`]), a `None`
//! leaf being one this crate holds no value for, so a test can name the
//! field that holds the line out.

use super::leaders::Leaf;
use super::{Adler, Line, Range};
use crate::Sim;
use crate::world::Owner;

/// One range of the world line: its section (the record's index), its
/// record (a cell's index, a leader's slot, else −1), its name and its
/// leaves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldRange {
    pub section: u8,
    pub record: i16,
    pub field: &'static str,
    pub leaves: Vec<Leaf>,
}

impl WorldRange {
    /// The range's bytes; an unheld leaf's are zero.
    pub fn bytes(&self) -> Vec<u8> {
        self.leaves.iter().flat_map(Leaf::bytes).collect()
    }

    /// Whether the crate holds every leaf.
    pub fn held(&self) -> bool {
        self.leaves.iter().all(|l| l.values.is_some())
    }
}

/// `WData`'s 21 walked bytes as fields, `(name, width)` (`types.txt`,
/// `WData`, size 0x1c; the walk stops before `block` at +0x18).
pub const CELL_FIELDS: &[(&str, usize)] = &[
    ("flags", 2),
    ("land", 1),
    ("land_sub", 1),
    ("region", 2),
    ("region2", 2),
    ("down", 2),
    ("down_who", 2),
    ("val", 1),
    ("goods", 1),
    ("light", 1),
    ("who", 1),
    ("who2", 1),
    ("blocked", 1),
    ("bad", 1),
    ("solid", 1),
    ("was_seen", 1),
];

/// `WorldData` `+0x8..+0x80`, `size`..`seed` (`types.txt`, `WorldData`).
pub const HEADER_FIELDS: [&str; 30] = [
    "size",
    "fog_xs",
    "fog_ys",
    "fog_size",
    "tile_xs",
    "tile_ys",
    "tile_size",
    "reg_xs",
    "reg_ys",
    "reg_size",
    "map",
    "sea_map",
    "player_territory_limit",
    "player_territory_limit_civic",
    "player_territory_limit_city",
    "colonized_territory_limit",
    "colonized_territory_limit_civic",
    "colonized_territory_limit_city",
    "player_reg",
    "resource_reg",
    "forest_size",
    "mountain_size",
    "rock_size",
    "total_metal",
    "total_oil",
    "goodies",
    "land_resources",
    "sea_resources",
    "land_size",
    "seed",
];

/// A walked array's five range names: its count, size, increment and flags
/// locals, and its elements.
type ArrayNames = [&'static str; 5];

/// Sections 2 and 3's arrays, in walk order.
pub const START_ARRAYS: [ArrayNames; 4] = [
    [
        "start_x.num",
        "start_x.size",
        "start_x.increment",
        "start_x.flags",
        "start_x",
    ],
    [
        "start_y.num",
        "start_y.size",
        "start_y.increment",
        "start_y.flags",
        "start_y",
    ],
    [
        "start_city_x.num",
        "start_city_x.size",
        "start_city_x.increment",
        "start_city_x.flags",
        "start_city_x",
    ],
    [
        "start_city_y.num",
        "start_city_y.size",
        "start_city_y.increment",
        "start_city_y.flags",
        "start_city_y",
    ],
];
pub const OIL_ARRAYS: [ArrayNames; 2] = [
    [
        "oil_x.num",
        "oil_x.size",
        "oil_x.increment",
        "oil_x.flags",
        "oil_x",
    ],
    [
        "oil_y.num",
        "oil_y.size",
        "oil_y.increment",
        "oil_y.flags",
        "oil_y",
    ],
];
/// Sections 10 to 13's lists.
pub const TERRAIN_ARRAYS: [ArrayNames; 4] = [
    [
        "halfland_locs.num",
        "halfland_locs.size",
        "halfland_locs.increment",
        "halfland_locs.flags",
        "halfland_locs",
    ],
    [
        "halfland_types.num",
        "halfland_types.size",
        "halfland_types.increment",
        "halfland_types.flags",
        "halfland_types",
    ],
    [
        "halfland_subtypes.num",
        "halfland_subtypes.size",
        "halfland_subtypes.increment",
        "halfland_subtypes.flags",
        "halfland_subtypes",
    ],
    [
        "nuke_hits.num",
        "nuke_hits.size",
        "nuke_hits.increment",
        "nuke_hits.flags",
        "nuke_hits",
    ],
];

/// The fifteen sections the record prints a sum for (0..=14).
pub const WORLD_SECTIONS: usize = 15;

/// A walked list as the crate holds it: its elements (`width` bytes each,
/// `per` leaves an element) and its allocation, or `None` where it holds
/// no image of the list at all.
pub struct ListImage {
    pub elements: Vec<i64>,
    pub size: i64,
    pub increment: i64,
    pub flags: i64,
}

impl ListImage {
    /// An empty list: its count alone.
    pub const EMPTY: ListImage = ListImage {
        elements: Vec::new(),
        size: 0,
        increment: -1,
        flags: 0,
    };

    /// A list `TerrainData::TerrainData@0049bdd0` built with grow −1 and
    /// flags 0, holding `num` entries: `increase_size` at grow −1 takes 4,
    /// then the current size again, so `size` is the first `4·2^k ≥ num`
    /// (`crate::mapgen::terrain_init::HalfLand`).
    pub fn grown(elements: Vec<i64>, num: usize) -> ListImage {
        let mut size = 4;
        while size < num {
            size *= 2;
        }
        ListImage {
            elements,
            size: size as i64,
            increment: -1,
            flags: 0,
        }
    }
}

fn one(name: &'static str, width: usize, v: Option<i64>) -> Leaf {
    Leaf::new(name, width, 1, v.map(|v| vec![v]))
}

/// The world has one traversal. Diagnostics retain named leaves and their
/// availability. The checksum packs frequently repeated scalar records
/// straight into the range or streaming Adler-32 accumulator without
/// intermediate `Leaf` or `Vec` allocations.
trait WorldOutput {
    fn range(&mut self, range: WorldRange);

    fn scalars(
        &mut self,
        section: u8,
        record: i16,
        field: &'static str,
        layout: &[(&'static str, usize)],
        values: &[Option<i64>],
    ) {
        assert_eq!(layout.len(), values.len());
        self.range(WorldRange {
            section,
            record,
            field,
            leaves: layout
                .iter()
                .zip(values)
                .map(|(&(name, width), &value)| one(name, width, value))
                .collect(),
        });
    }

    fn bytes(
        &mut self,
        section: u8,
        record: i16,
        field: &'static str,
        leaf: &'static str,
        data: &[u8],
    ) {
        self.range(WorldRange {
            section,
            record,
            field,
            leaves: vec![Leaf::new(
                leaf,
                1,
                data.len(),
                Some(data.iter().map(|&b| i64::from(b)).collect()),
            )],
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn zeros(
        &mut self,
        section: u8,
        record: i16,
        field: &'static str,
        leaf: &'static str,
        width: usize,
        count: usize,
        held: bool,
    ) {
        self.range(WorldRange {
            section,
            record,
            field,
            leaves: vec![Leaf::new(leaf, width, count, held.then(|| vec![0; count]))],
        });
    }

    fn u16s(
        &mut self,
        section: u8,
        record: i16,
        field: &'static str,
        leaf: &'static str,
        data: &[u16],
    ) {
        self.range(WorldRange {
            section,
            record,
            field,
            leaves: vec![Leaf::new(
                leaf,
                2,
                data.len(),
                Some(data.iter().map(|&v| i64::from(v)).collect()),
            )],
        });
    }

    fn i32s(
        &mut self,
        section: u8,
        record: i16,
        field: &'static str,
        leaf: &'static str,
        data: &[i32],
    ) {
        self.range(WorldRange {
            section,
            record,
            field,
            leaves: vec![Leaf::new(
                leaf,
                4,
                data.len(),
                Some(data.iter().map(|&v| i64::from(v)).collect()),
            )],
        });
    }

    fn i32_pairs(
        &mut self,
        section: u8,
        field: &'static str,
        names: [&'static str; 2],
        data: &[(i32, i32)],
    ) {
        for (k, &(a, b)) in data.iter().enumerate() {
            self.scalars(
                section,
                k as i16,
                field,
                &[(names[0], 4), (names[1], 4)],
                &[Some(i64::from(a)), Some(i64::from(b))],
            );
        }
    }

    /// Section 5: `WData` cells. Default emits one `scalars` range per cell;
    /// `Adler` packs 64 cells at a time directly into a stack buffer.
    fn cells_section(&mut self, sim: &Sim) {
        let w = &sim.world;
        let (xs, ys) = (w.width(), w.height());
        let cell_count = (xs * ys) as usize;
        let cells = w.cells_slice();
        let who = w.who_slice();
        let who2 = w.who2_slice();
        let region = w.region_slice();
        let was_seen = w.was_seen_slice();
        let heads = &sim.terrain.object_heads;
        for s in 0..cell_count {
            let d = cells[s];
            let (down, down_who) = match heads[s] {
                Some(h) => {
                    let (o, owner, _) = sim.chain_ident(h);
                    (o, i16::from(owner))
                }
                None => (d.down, d.down_who),
            };
            let num = |r: Option<u16>| r.map_or(-1, |r| i64::from(w.region_number(r)));
            let vals = [
                Some(i64::from(d.flags)),
                Some(i64::from(d.land)),
                Some(i64::from(d.land_sub)),
                Some(num(region[s])),
                Some(num(d.region2)),
                Some(i64::from(down)),
                Some(i64::from(down_who)),
                Some(i64::from(d.val)),
                Some(i64::from(d.goods)),
                // `light`: `WData::WData` and `World::wipe` write 0, and no
                // other store reaches `+0xe` of a cell (`docs/CHECKSUM.md` §21).
                Some(0),
                Some(owner_byte(who[s])),
                Some(owner_byte(who2[s])),
                Some(i64::from(d.blocked)),
                Some(i64::from(d.bad)),
                Some(i64::from(d.solid)),
                // `was_seen`: every `seen2` write's cell half (`docs/VISION.md`
                // §12), `None` on a world with no fog grid.
                was_seen.get(s).copied().map(i64::from),
            ];
            self.scalars(5, s as i16, "cell", CELL_FIELDS, &vals);
        }
    }

    /// Section 9: collision blocks. Default emits per-cell `scalars`/`bytes`;
    /// `Adler` skips empty runs in O(1) via `eat_zeros`.
    fn blocks_section(&mut self, sim: &Sim) {
        let w = &sim.world;
        let (xs, ys) = (w.width(), w.height());
        let coll = &sim.movement.coll;
        let blocks = coll.blocks_slice();
        let (bits, size) = crate::movement::collide::BLOCK_HEAD;
        let mut s = 0usize;
        for cy in 0..ys {
            for cx in 0..xs {
                let present = blocks.get(s).copied().unwrap_or(false);
                self.scalars(
                    9,
                    s as i16,
                    "block.present",
                    &[("present", 4)],
                    &[Some(i64::from(present))],
                );
                if present {
                    self.scalars(
                        9,
                        s as i16,
                        "block.head",
                        &[("bits", 4), ("size", 4)],
                        &[Some(i64::from(bits)), Some(i64::from(size))],
                    );
                    let body = coll.block_body(cx, cy);
                    self.bytes(9, s as i16, "block.body", "bits", &body);
                }
                s += 1;
            }
        }
    }
}

impl WorldOutput for Vec<WorldRange> {
    fn range(&mut self, range: WorldRange) {
        self.push(range);
    }
}

impl WorldOutput for Vec<Range> {
    fn range(&mut self, range: WorldRange) {
        self.push(Range {
            record: range.record,
            field: range.field,
            bytes: range.bytes(),
        });
    }

    fn scalars(
        &mut self,
        _section: u8,
        record: i16,
        field: &'static str,
        layout: &[(&'static str, usize)],
        values: &[Option<i64>],
    ) {
        assert_eq!(layout.len(), values.len());
        let mut bytes = Vec::with_capacity(layout.iter().map(|&(_, width)| width).sum());
        for (&(_, width), value) in layout.iter().zip(values) {
            bytes.extend_from_slice(&value.unwrap_or_default().to_le_bytes()[..width]);
        }
        self.push(Range {
            record,
            field,
            bytes,
        });
    }

    fn bytes(
        &mut self,
        _section: u8,
        record: i16,
        field: &'static str,
        _leaf: &'static str,
        data: &[u8],
    ) {
        self.push(Range {
            record,
            field,
            bytes: data.to_vec(),
        });
    }

    #[allow(clippy::too_many_arguments)]
    fn zeros(
        &mut self,
        _section: u8,
        record: i16,
        field: &'static str,
        _leaf: &'static str,
        width: usize,
        count: usize,
        _held: bool,
    ) {
        self.push(Range {
            record,
            field,
            bytes: vec![0u8; width * count],
        });
    }

    fn u16s(
        &mut self,
        _section: u8,
        record: i16,
        field: &'static str,
        _leaf: &'static str,
        data: &[u16],
    ) {
        let mut bytes = Vec::with_capacity(data.len() * 2);
        for &v in data {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        self.push(Range {
            record,
            field,
            bytes,
        });
    }

    fn i32s(
        &mut self,
        _section: u8,
        record: i16,
        field: &'static str,
        _leaf: &'static str,
        data: &[i32],
    ) {
        let mut bytes = Vec::with_capacity(data.len() * 4);
        for &v in data {
            bytes.extend_from_slice(&v.to_le_bytes());
        }
        self.push(Range {
            record,
            field,
            bytes,
        });
    }
}

impl WorldOutput for Adler {
    fn range(&mut self, range: WorldRange) {
        for leaf in &range.leaves {
            match &leaf.values {
                Some(vals) => {
                    for &v in vals.iter().take(leaf.count) {
                        self.eat(&v.to_le_bytes()[..leaf.width]);
                    }
                }
                None => self.eat_zeros(leaf.width * leaf.count),
            }
        }
    }

    #[inline]
    fn scalars(
        &mut self,
        _section: u8,
        _record: i16,
        _field: &'static str,
        layout: &[(&'static str, usize)],
        values: &[Option<i64>],
    ) {
        debug_assert_eq!(layout.len(), values.len());
        let mut buf = [0u8; 128];
        let mut n = 0;
        for (&(_, width), value) in layout.iter().zip(values) {
            buf[n..n + width].copy_from_slice(&value.unwrap_or_default().to_le_bytes()[..width]);
            n += width;
        }
        self.eat(&buf[..n]);
    }

    #[inline]
    fn bytes(
        &mut self,
        _section: u8,
        _record: i16,
        _field: &'static str,
        _leaf: &'static str,
        data: &[u8],
    ) {
        self.eat(data);
    }

    #[inline]
    #[allow(clippy::too_many_arguments)]
    fn zeros(
        &mut self,
        _section: u8,
        _record: i16,
        _field: &'static str,
        _leaf: &'static str,
        width: usize,
        count: usize,
        _held: bool,
    ) {
        self.eat_zeros(width * count);
    }

    #[inline]
    fn u16s(
        &mut self,
        _section: u8,
        _record: i16,
        _field: &'static str,
        _leaf: &'static str,
        data: &[u16],
    ) {
        self.eat_u16_slice_le(data);
    }

    #[inline]
    fn i32s(
        &mut self,
        _section: u8,
        _record: i16,
        _field: &'static str,
        _leaf: &'static str,
        data: &[i32],
    ) {
        self.eat_i32_slice_le(data);
    }

    #[inline]
    fn i32_pairs(
        &mut self,
        _section: u8,
        _field: &'static str,
        _names: [&'static str; 2],
        data: &[(i32, i32)],
    ) {
        let mut buf = [0u8; 512];
        for chunk in data.chunks(64) {
            for (i, &(a, b)) in chunk.iter().enumerate() {
                buf[i * 8..i * 8 + 4].copy_from_slice(&a.to_le_bytes());
                buf[i * 8 + 4..i * 8 + 8].copy_from_slice(&b.to_le_bytes());
            }
            self.eat(&buf[..chunk.len() * 8]);
        }
    }

    fn cells_section(&mut self, sim: &Sim) {
        let w = &sim.world;
        let cell_count = (w.width() * w.height()) as usize;
        // Each grid cut to the cell count once, and walked in step: the
        // per-cell record is the largest single cost of a score walk
        // (4 % of the corpus' score tests), and it was six indexed reads
        // and twenty-one indexed stores a cell.
        let cells = &w.cells_slice()[..cell_count];
        let who = &w.who_slice()[..cell_count];
        let who2 = &w.who2_slice()[..cell_count];
        let region = &w.region_slice()[..cell_count];
        let was_seen = w.was_seen_slice();
        let heads = &sim.terrain.object_heads[..cell_count];
        let mut buf = [0u8; 21 * 64];
        let mut n = 0usize;
        let walk = cells.iter().zip(who).zip(who2).zip(region).zip(heads);
        for (s, ((((d, &who), &who2), &region), &head)) in walk.enumerate() {
            let (down, down_who) = match head {
                Some(h) => {
                    let (o, owner, _) = sim.chain_ident(h);
                    (o, i16::from(owner))
                }
                None => (d.down, d.down_who),
            };
            let r1: i16 = region.map_or(-1, |r| w.region_number(r) as i16);
            let r2: i16 = d.region2.map_or(-1, |r| w.region_number(r) as i16);
            let fl = d.flags.to_le_bytes();
            let r1b = r1.to_le_bytes();
            let r2b = r2.to_le_bytes();
            let db = down.to_le_bytes();
            let dwb = down_who.to_le_bytes();
            let record: [u8; 21] = [
                fl[0],
                fl[1],
                d.land as u8,
                d.land_sub,
                r1b[0],
                r1b[1],
                r2b[0],
                r2b[1],
                db[0],
                db[1],
                dwb[0],
                dwb[1],
                d.val,
                d.goods,
                0, // light
                owner_byte(who) as u8,
                owner_byte(who2) as u8,
                d.blocked,
                d.bad,
                d.solid as u8,
                was_seen.get(s).copied().unwrap_or(0),
            ];
            buf[n..n + 21].copy_from_slice(&record);
            n += 21;
            if n == buf.len() {
                self.eat(&buf);
                n = 0;
            }
        }
        if n > 0 {
            self.eat(&buf[..n]);
        }
    }

    fn blocks_section(&mut self, sim: &Sim) {
        let w = &sim.world;
        let (xs, ys) = (w.width(), w.height());
        let coll = &sim.movement.coll;
        let blocks = coll.blocks_slice();
        let (bits, size) = crate::movement::collide::BLOCK_HEAD;
        let mut head_bytes = [0u8; 108];
        head_bytes[..4].copy_from_slice(&1i32.to_le_bytes());
        head_bytes[4..8].copy_from_slice(&bits.to_le_bytes());
        head_bytes[8..12].copy_from_slice(&size.to_le_bytes());
        let mut zero_run = 0usize;
        let mut s = 0usize;
        for cy in 0..ys {
            for cx in 0..xs {
                let present = blocks.get(s).copied().unwrap_or(false);
                if present {
                    if zero_run > 0 {
                        self.eat_zeros(zero_run * 4);
                        zero_run = 0;
                    }
                    let body = coll.block_body(cx, cy);
                    head_bytes[12..108].copy_from_slice(&body);
                    self.eat(&head_bytes);
                } else {
                    zero_run += 1;
                }
                s += 1;
            }
        }
        if zero_run > 0 {
            self.eat_zeros(zero_run * 4);
        }
    }
}

fn grown_size(num: usize) -> i64 {
    let mut size = 4;
    while size < num {
        size *= 2;
    }
    size as i64
}

fn list_head(
    out: &mut impl WorldOutput,
    section: u8,
    names: ArrayNames,
    num: Option<usize>,
    size: i64,
    increment: i64,
    flags: i64,
) -> bool {
    let Some(num) = num else {
        out.scalars(section, -1, names[0], &[("num", 4)], &[None]);
        return false;
    };
    out.scalars(section, -1, names[0], &[("num", 4)], &[Some(num as i64)]);
    if num == 0 {
        return false;
    }
    out.scalars(section, -1, names[1], &[("size", 4)], &[Some(size)]);
    out.scalars(
        section,
        -1,
        names[2],
        &[("increment", 2)],
        &[Some(increment)],
    );
    out.scalars(
        section,
        -1,
        names[3],
        &[("flags", 1)],
        &[Some(flags & 0xbf)],
    );
    true
}

fn list_i32(
    out: &mut impl WorldOutput,
    section: u8,
    names: ArrayNames,
    data: Option<(&[i32], i64, i64, i64)>,
) {
    let Some((elems, size, increment, flags)) = data else {
        list_head(out, section, names, None, 0, -1, 0);
        return;
    };
    if list_head(
        out,
        section,
        names,
        Some(elems.len()),
        size,
        increment,
        flags,
    ) {
        out.i32s(section, -1, names[4], names[4], elems);
    }
}

fn list_pairs(
    out: &mut impl WorldOutput,
    section: u8,
    names: ArrayNames,
    pair_names: [&'static str; 2],
    data: Option<&[(i32, i32)]>,
) {
    let Some(elems) = data else {
        list_head(out, section, names, None, 0, -1, 0);
        return;
    };
    if list_head(
        out,
        section,
        names,
        Some(elems.len()),
        grown_size(elems.len()),
        -1,
        0,
    ) {
        out.i32_pairs(section, names[4], pair_names, elems);
    }
}

fn owner_byte(o: Owner) -> i64 {
    match o {
        Owner::None => -1,
        Owner::Ambiguous => -2,
        Owner::Player(p) => i64::from(p),
    }
}

impl Sim {
    /// **The world line**, as bytes (`docs/CHECKSUM.md` §21): every range
    /// of [`Sim::world_image`] in order, an unheld leaf's bytes zero.
    pub fn checksum_world(&self) -> Line {
        let mut ranges = Vec::new();
        self.walk_world(&mut ranges);
        Line {
            name: "world",
            ranges,
        }
    }

    /// **The world line's Adler-32**, streamed without allocating ranges.
    pub fn checksum_world_adler(&self) -> u32 {
        let mut h = Adler::new();
        self.walk_world(&mut h);
        h.finish()
    }

    /// **The world line as leaves**, in walk order (module docs).
    pub fn world_image(&self) -> Vec<WorldRange> {
        let mut ranges = Vec::new();
        self.walk_world(&mut ranges);
        ranges
    }

    fn walk_world(&self, out: &mut impl WorldOutput) {
        let w = &self.world;
        let (xs, ys) = (w.width(), w.height());
        // 1: `xs`, `ys`.
        out.scalars(
            1,
            -1,
            "xs..ys",
            &[("xs", 4), ("ys", 4)],
            &[Some(i64::from(xs)), Some(i64::from(ys))],
        );
        // 2: the start arrays, as the generator left them.
        let starts = w.record().starts.as_ref();
        for (k, names) in START_ARRAYS.into_iter().enumerate() {
            let data = starts.map(|a| {
                (
                    a[k].list.as_slice(),
                    i64::from(a[k].size),
                    i64::from(a[k].increment),
                    i64::from(a[k].flags),
                )
            });
            list_i32(out, 2, names, data);
        }
        // 3: `oil_x`, `oil_y` — `World::init` and `World::close` empty
        // them and nothing appends (the export and the listing both), so
        // each is its zero count.
        for names in OIL_ARRAYS {
            list_i32(out, 3, names, Some((&[], 0, -1, 0)));
        }
        // 4: `size`..`seed`.
        let header = self.world_header();
        const HEADER_LAYOUT: [(&str, usize); 30] = [
            (HEADER_FIELDS[0], 4),
            (HEADER_FIELDS[1], 4),
            (HEADER_FIELDS[2], 4),
            (HEADER_FIELDS[3], 4),
            (HEADER_FIELDS[4], 4),
            (HEADER_FIELDS[5], 4),
            (HEADER_FIELDS[6], 4),
            (HEADER_FIELDS[7], 4),
            (HEADER_FIELDS[8], 4),
            (HEADER_FIELDS[9], 4),
            (HEADER_FIELDS[10], 4),
            (HEADER_FIELDS[11], 4),
            (HEADER_FIELDS[12], 4),
            (HEADER_FIELDS[13], 4),
            (HEADER_FIELDS[14], 4),
            (HEADER_FIELDS[15], 4),
            (HEADER_FIELDS[16], 4),
            (HEADER_FIELDS[17], 4),
            (HEADER_FIELDS[18], 4),
            (HEADER_FIELDS[19], 4),
            (HEADER_FIELDS[20], 4),
            (HEADER_FIELDS[21], 4),
            (HEADER_FIELDS[22], 4),
            (HEADER_FIELDS[23], 4),
            (HEADER_FIELDS[24], 4),
            (HEADER_FIELDS[25], 4),
            (HEADER_FIELDS[26], 4),
            (HEADER_FIELDS[27], 4),
            (HEADER_FIELDS[28], 4),
            (HEADER_FIELDS[29], 4),
        ];
        out.scalars(4, -1, "size..seed", &HEADER_LAYOUT, &header);
        // 5: the cells.
        let cell_count = (xs * ys) as usize;
        out.cells_section(self);
        // 6: the tile masks, then the three fog planes.
        let tile_count = (16 * xs * ys) as usize;
        let tiles = w.tiles_slice();
        if tiles.len() == tile_count {
            out.u16s(6, -1, "mask", "mask", tiles);
        } else {
            out.zeros(6, -1, "mask", "mask", 2, tile_count, true);
        }
        let fog_count = (4 * xs * ys) as usize;
        if w.has_fog() {
            out.bytes(6, -1, "seen", "seen", w.fog_now_slice());
            out.bytes(6, -1, "seen2", "seen2", w.fog_slice());
            let det = w.fog_detect_slice();
            if det.len() == fog_count {
                out.bytes(6, -1, "seen3", "seen3", det);
            } else {
                out.zeros(6, -1, "seen3", "seen3", 1, fog_count, true);
            }
        } else {
            out.zeros(6, -1, "seen", "seen", 1, fog_count, false);
            out.zeros(6, -1, "seen2", "seen2", 1, fog_count, false);
            out.zeros(6, -1, "seen3", "seen3", 1, fog_count, true);
        }
        // 7: `wcoord_seen`, every `seen` write's cell half
        // (`docs/VISION.md` §12).
        let wcs = w.wcoord_seen_slice();
        if wcs.len() == cell_count {
            out.bytes(7, -1, "wcoord_seen", "wcoord_seen", wcs);
        } else {
            out.zeros(7, -1, "wcoord_seen", "wcoord_seen", 1, cell_count, false);
        }
        // 8: the danger maps.
        let reg = ((xs / 2) * (ys / 2)) as usize;
        for who in 0..8u8 {
            let row = w.danger_row(who);
            // An unseated slot's row is `World::init`'s zeros:
            // `GameDaemon::calc_danger` clears and fills a row only for a
            // leader with `leader_flags & 2`, which an unseated slot never
            // holds (`docs/CHECKSUM.md` §20, `Leader::init`).
            let seated = usize::from(who) < self.territory.players.len();
            if row.len() == reg {
                out.i32s(8, i16::from(who), "danger", "danger", row);
            } else if !seated {
                out.zeros(8, i16::from(who), "danger", "danger", 4, reg, true);
            } else {
                out.zeros(8, i16::from(who), "danger", "danger", 4, reg, false);
            }
        }
        // 9: the collision blocks (`docs/COLLISION.md` §26): each cell's
        // presence local, `WData.block != 0`, and for a cell with a block
        // its head (`BitMask<768>`'s `bits`, `size`) and its 96-byte body,
        // the grid's bits for the cell.
        out.blocks_section(self);
        // 10–12: `Terrain::init`'s half-land lists. 13: `nuke_hits`, the
        // crater tiles `TerrainOut::terraform_for_nuke` appends (item 5063;
        // it reaches the list as `Terrain +0x4bd4`, which is why a grep for
        // `TerrainData`'s `+0x4b94` found no appender).
        let half = w.record().halfland.as_ref();
        list_pairs(
            out,
            10,
            TERRAIN_ARRAYS[0],
            ["x", "y"],
            half.map(|h| h.locs.as_slice()),
        );
        fn ints(v: &[i32]) -> (&[i32], i64, i64, i64) {
            (v, grown_size(v.len()), -1, 0)
        }
        list_i32(out, 11, TERRAIN_ARRAYS[1], half.map(|h| ints(&h.types)));
        list_i32(out, 12, TERRAIN_ARRAYS[2], half.map(|h| ints(&h.subtypes)));
        list_i32(out, 13, TERRAIN_ARRAYS[3], Some(ints(w.nuke_hits())));
    }

    /// `WorldData` `size`..`seed` as this crate holds it, `None` where it
    /// holds nothing.
    fn world_header(&self) -> [Option<i64>; 30] {
        let w = &self.world;
        let (xs, ys) = (i64::from(w.width()), i64::from(w.height()));
        let lim = w.territory_limits();
        let mut h = [None; 30];
        h[0] = Some(xs * ys);
        h[1] = Some(2 * xs);
        h[2] = Some(2 * ys);
        h[3] = Some(4 * xs * ys);
        h[4] = Some(4 * xs);
        h[5] = Some(4 * ys);
        h[6] = Some(16 * xs * ys);
        h[7] = Some(xs / 2);
        h[8] = Some(ys / 2);
        h[9] = Some((xs / 2) * (ys / 2));
        h[10] = w.record().map.map(i64::from);
        h[11] = Some(i64::from(w.sea_map()));
        if let Some(l) = lim {
            for k in 0..3 {
                h[12 + k] = Some(i64::from(l.player[k]));
                h[15 + k] = Some(i64::from(l.colonized[k]));
            }
        }
        // `World::analyze_map`'s ten, where the setup ran it (§21).
        if let Some(t) = w.record().tallies {
            for (k, v) in t.words().into_iter().enumerate() {
                h[18 + k] = Some(i64::from(v));
            }
        }
        h[28] = Some(i64::from(self.land_size()));
        h[29] = w.record().seed.map(i64::from);
        h
    }
}
