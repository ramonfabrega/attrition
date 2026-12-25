//! `checksum/` — the original's sync checksum as byte images of our state,
//! traced as `ChecksumSync` (`docs/CHECKSUM.md` §11; `docs/ORACLE.md`'s
//! category 31).
//!
//! `CheckSums::check_all@00936560` folds fifteen walks of the original's
//! memory through Adler-32, one line each (`docs/CHECKSUM.md` §1). A line
//! of ours is the same walk over this crate's state: the ranges, in the
//! original's order and at its widths, holding the bytes the original's
//! memory holds there. The image is the unit of comparison, range by range
//! against the instrument's stream (`tools/recomp/checksum.py`); the Adler
//! is read last, and only says whether a whole line agrees.
//!
//! Ported so far: **items** (item 4088), **cities** and **goods** (item
//! 4091), **builds** ([`builds`], items 4094 to 4098, `docs/CHECKSUM.md`
//! §14, §15), **guys** ([`guys`], item 4104, §16), **units** ([`units`],
//! items 4109, 4113, §17, §18) and **groups** ([`groups`], item 4116,
//! §19). Every other line is
//! its own item, cheapest
//! first by `docs/CHECKSUM.md` §4's ledger.

use crate::Sim;

/// The `SyncDefine` category the original files these lines under
/// (`docs/ORACLE.md`, number 31, `Chksm`).
pub const TRACE: &str = "ChecksumSync";

/// The mask a `Coord` is stored under (`docs/FORMATS.md`, "Coordinates are
/// XOR-masked"): `SubObjectData`'s `z_internal`, `x_internal` and
/// `y_internal` hold `value ^ 0x63637`, and the walk folds the masked word.
pub const COORD_MASK: i32 = 0x63637;

/// `BASE_ITEMTYPES`, the goody box's `TypeIndex` (`docs/TECH.md`, "The type
/// space"): the 4-byte local `SubObject::walk_data@006621d0` folds for an
/// item is its type's `TypeIndex` (`ptype +4`), 543 on every item of both
/// frames read (`docs/CHECKSUM.md` §11).
pub const BASE_ITEMTYPES: i32 = 0x21f;

/// `SubObjectData::who` of an object no player owns, as the dump prints an
/// item's (`who 255`).
pub const NO_OWNER: u8 = 0xff;

/// One range of a line, as the fold receives it: the record it belongs to
/// (the object's `o`), the field or local it is, and its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Range {
    pub record: i16,
    pub field: &'static str,
    pub bytes: Vec<u8>,
}

/// One line's byte image, in walk order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Line {
    pub name: &'static str,
    pub ranges: Vec<Range>,
}

impl Line {
    /// The bytes the line hands over.
    pub fn bytes(&self) -> usize {
        self.ranges.iter().map(|r| r.bytes.len()).sum()
    }

    /// The line's sum as `check_all` logs it: Adler-32 seeded with 1 over
    /// every range in order.
    pub fn adler(&self) -> u32 {
        let mut h = Adler::new();
        for r in &self.ranges {
            h.eat(&r.bytes);
        }
        h.finish()
    }
}

/// Streaming Adler-32 accumulator (zlib's `adler32@00a46830`, modulus 65521).
///
/// Batches up to 4,096 bytes between modulo reductions and folds 16-byte
/// blocks without a serial dependency on `b`, producing the exact same `u32`
/// as [`adler32`] with zero heap allocations.
///
/// **The walkers' small ranges are buffered**: a byte, a word or a
/// fifteen-byte record is copied into [`Adler::BUF`] bytes held here, and
/// the buffer is folded whole by the 16-byte blocks, where each small
/// range was folded a byte at a time on the `a`→`b` dependency chain. The
/// sum is a function of the byte stream alone, so where the stream is
/// cut into folds changes nothing. Under `#[cfg(test)]` every byte also
/// enters a byte-at-a-time reference, and [`Adler::finish`] asserts the
/// two agree.
#[derive(Clone, Copy, Debug)]
pub struct Adler {
    sums: Sums,
    buf: [u8; Adler::BUF],
    len: usize,
    #[cfg(test)]
    reference: (u32, u32),
}

/// The running Adler-32 halves and the bytes folded since the last
/// reduction ([`Adler`]'s, before its buffer).
#[derive(Clone, Copy, Debug)]
struct Sums {
    a: u32,
    b: u32,
    pending: usize,
}

impl Default for Adler {
    fn default() -> Self {
        Self::new()
    }
}

impl Sums {
    const MOD: u32 = 65521;
    // Even with both halves at 65520 and every byte at 255, after 4096 bytes
    // b <= 2,408,114,175 < u32::MAX, so no overflow occurs under overflow-checks.
    const MAX_PENDING: usize = 4096;

    #[cold]
    #[inline(never)]
    fn reduce(&mut self) {
        self.a %= Self::MOD;
        self.b %= Self::MOD;
        self.pending = 0;
    }

    #[inline(never)]
    fn eat_large(&mut self, mut bytes: &[u8]) {
        const W: [u32; 16] = [16, 15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1];
        while !bytes.is_empty() {
            if self.pending >= Self::MAX_PENDING {
                self.reduce();
            }
            let take = bytes.len().min(Self::MAX_PENDING - self.pending);
            let (head, rest) = bytes.split_at(take);
            bytes = rest;
            self.pending += take;
            let mut a = self.a;
            let mut b = self.b;
            let (chunks, rem) = head.as_chunks::<16>();
            let n_chunks = chunks.len() as u32;
            if n_chunks >= 4 {
                // MAX_PENDING = 4096 => at most 256 chunks of 16 bytes:
                // lane[i] <= 256 * 255 = 65,280 <= u16::MAX, ps[i] <= 8.32e6,
                // and final b <= 2.41e9 < u32::MAX. Keeping 16 independent lanes
                // with zero multiplies inside the loop lets LLVM emit SIMD.
                let mut lane = [0u16; 16];
                let mut ps = [0u32; 16];
                for c in chunks {
                    for i in 0..16 {
                        ps[i] = ps[i].wrapping_add(u32::from(lane[i]));
                        lane[i] = lane[i].wrapping_add(u16::from(c[i]));
                    }
                }
                b = b.wrapping_add(a.wrapping_mul(n_chunks.wrapping_shl(4)));
                let mut sum_lane = 0u32;
                let mut sum_ps = 0u32;
                let mut sum_weighted = 0u32;
                for i in 0..16 {
                    let li = u32::from(lane[i]);
                    sum_lane = sum_lane.wrapping_add(li);
                    sum_ps = sum_ps.wrapping_add(ps[i]);
                    sum_weighted = sum_weighted.wrapping_add(li.wrapping_mul(W[i]));
                }
                a = a.wrapping_add(sum_lane);
                b = b
                    .wrapping_add(sum_ps.wrapping_shl(4))
                    .wrapping_add(sum_weighted);
                for &x in rem {
                    a = a.wrapping_add(u32::from(x));
                    b = b.wrapping_add(a);
                }
            } else {
                for &x in head {
                    a = a.wrapping_add(u32::from(x));
                    b = b.wrapping_add(a);
                }
            }
            self.a = a;
            self.b = b;
        }
    }

    /// Feed `n` zero bytes in O(1) time.
    fn eat_zeros(&mut self, n: usize) {
        self.reduce();
        let add = ((n as u64) % u64::from(Self::MOD)) * u64::from(self.a);
        self.b = ((u64::from(self.b) + add) % u64::from(Self::MOD)) as u32;
    }
}

impl Adler {
    const MOD: u32 = Sums::MOD;
    /// The buffer the small ranges gather in before a fold.
    const BUF: usize = 1024;

    pub const fn new() -> Self {
        Self::from_seed(1)
    }

    pub const fn from_seed(seed: u32) -> Self {
        let (a, b) = ((seed & 0xffff) % Self::MOD, (seed >> 16) % Self::MOD);
        Self {
            sums: Sums { a, b, pending: 0 },
            buf: [0; Self::BUF],
            len: 0,
            #[cfg(test)]
            reference: (a, b),
        }
    }

    /// The byte-at-a-time fold every byte also takes under test: zlib's
    /// definition, reduced at every step.
    #[cfg(test)]
    fn reference_eat(&mut self, bytes: impl IntoIterator<Item = u8>) {
        let (mut a, mut b) = self.reference;
        for x in bytes {
            a = (a + u32::from(x)) % Self::MOD;
            b = (b + a) % Self::MOD;
        }
        self.reference = (a, b);
    }

    /// Folds what the buffer holds.
    #[inline]
    fn flush(&mut self) {
        if self.len > 0 {
            self.sums.eat_large(&self.buf[..self.len]);
            self.len = 0;
        }
    }

    #[inline]
    pub fn eat_byte(&mut self, x: u8) {
        #[cfg(test)]
        self.reference_eat([x]);
        if self.len == Self::BUF {
            self.flush();
        }
        self.buf[self.len] = x;
        self.len += 1;
    }

    #[inline]
    pub fn eat(&mut self, bytes: &[u8]) {
        #[cfg(test)]
        self.reference_eat(bytes.iter().copied());
        let n = bytes.len();
        if self.len + n <= Self::BUF {
            self.buf[self.len..self.len + n].copy_from_slice(bytes);
            self.len += n;
            return;
        }
        self.eat_past_buffer(bytes);
    }

    /// [`Adler::eat`] of a range the buffer cannot take whole: the buffer
    /// is folded, and then the range itself if it would fill one.
    #[inline(never)]
    fn eat_past_buffer(&mut self, bytes: &[u8]) {
        self.flush();
        if bytes.len() >= Self::BUF {
            self.sums.eat_large(bytes);
        } else {
            self.buf[..bytes.len()].copy_from_slice(bytes);
            self.len = bytes.len();
        }
    }

    /// Feed `n` zero bytes in O(1) time.
    #[inline]
    pub fn eat_zeros(&mut self, n: usize) {
        if n == 0 {
            return;
        }
        #[cfg(test)]
        self.reference_eat(std::iter::repeat_n(0, n));
        if self.len + n <= Self::BUF {
            self.buf[self.len..self.len + n].fill(0);
            self.len += n;
            return;
        }
        self.flush();
        self.sums.eat_zeros(n);
    }

    #[inline]
    pub fn eat_u16_slice_le(&mut self, slice: &[u16]) {
        let mut buf = [0u8; 512];
        for chunk in slice.chunks(256) {
            for (dst, &v) in buf.as_chunks_mut::<2>().0.iter_mut().zip(chunk) {
                *dst = v.to_le_bytes();
            }
            self.eat(&buf[..chunk.len() * 2]);
        }
    }

    #[inline]
    pub fn eat_i32_slice_le(&mut self, slice: &[i32]) {
        let mut buf = [0u8; 512];
        for chunk in slice.chunks(128) {
            for (dst, &v) in buf.as_chunks_mut::<4>().0.iter_mut().zip(chunk) {
                *dst = v.to_le_bytes();
            }
            self.eat(&buf[..chunk.len() * 4]);
        }
    }

    #[inline]
    pub fn finish(mut self) -> u32 {
        self.flush();
        self.sums.reduce();
        let sum = (self.sums.b << 16) | self.sums.a;
        #[cfg(test)]
        assert_eq!(
            sum,
            (self.reference.1 << 16) | self.reference.0,
            "Adler: the buffered fold against the byte-at-a-time reference"
        );
        sum
    }
}

/// Sink for checksum walkers: collects named [`Range`]s for diagnostics or
/// streams straight into an [`Adler`] with zero heap allocations.
pub(crate) trait ChecksumSink {
    fn range(&mut self, record: i16, field: &'static str, bytes: &[u8]);

    #[inline]
    fn byte(&mut self, record: i16, field: &'static str, v: u8) {
        self.range(record, field, &[v]);
    }

    #[inline]
    fn i16_le(&mut self, record: i16, field: &'static str, v: i16) {
        self.range(record, field, &v.to_le_bytes());
    }

    #[inline]
    fn u16_le(&mut self, record: i16, field: &'static str, v: u16) {
        self.range(record, field, &v.to_le_bytes());
    }

    #[inline]
    fn i32_le(&mut self, record: i16, field: &'static str, v: i32) {
        self.range(record, field, &v.to_le_bytes());
    }

    #[inline]
    fn zeros(&mut self, record: i16, field: &'static str, n: usize) {
        self.range(record, field, &vec![0u8; n]);
    }
}

impl ChecksumSink for Vec<Range> {
    #[inline]
    fn range(&mut self, record: i16, field: &'static str, bytes: &[u8]) {
        self.push(Range {
            record,
            field,
            bytes: bytes.to_vec(),
        });
    }
}

impl ChecksumSink for Adler {
    #[inline]
    fn range(&mut self, _record: i16, _field: &'static str, bytes: &[u8]) {
        self.eat(bytes);
    }

    #[inline]
    fn byte(&mut self, _record: i16, _field: &'static str, v: u8) {
        self.eat_byte(v);
    }

    #[inline]
    fn zeros(&mut self, _record: i16, _field: &'static str, n: usize) {
        self.eat_zeros(n);
    }
}

/// Feeds two sinks from one traversal (used to hash the units and guys lines
/// from one pass over the figure arrays).
pub(crate) struct Tee<'a, A, B>(pub &'a mut A, pub &'a mut B);

impl<A: ChecksumSink, B: ChecksumSink> ChecksumSink for Tee<'_, A, B> {
    #[inline]
    fn range(&mut self, record: i16, field: &'static str, bytes: &[u8]) {
        self.0.range(record, field, bytes);
        self.1.range(record, field, bytes);
    }

    #[inline]
    fn byte(&mut self, record: i16, field: &'static str, v: u8) {
        self.0.byte(record, field, v);
        self.1.byte(record, field, v);
    }

    #[inline]
    fn zeros(&mut self, record: i16, field: &'static str, n: usize) {
        self.0.zeros(record, field, n);
        self.1.zeros(record, field, n);
    }
}

/// zlib's Adler-32 (`adler32@00a46830`, the fold's; modulus 65521), the sum
/// carried in `seed`.
pub fn adler32(seed: u32, bytes: &[u8]) -> u32 {
    if bytes.is_empty() {
        return seed;
    }
    let mut h = Adler::from_seed(seed);
    h.eat(bytes);
    h.finish()
}

/// A `Coord` as the walk folds it: the value under [`COORD_MASK`], little
/// endian.
fn coord(v: i32) -> [u8; 4] {
    (v ^ COORD_MASK).to_le_bytes()
}

/// **An item's `z_internal`**: the last writer is
/// `Terrain::refresh_good_z@00850b60`, which runs at the map's close and
/// after each building's terraform and sets every live good's and item's
/// `z` to `TerrainOut::find_data_z@00866560` at its point with the fourth
/// argument **1** (`pushl $0x1` at `00850bfa`): [`crate::World::data_z`],
/// except that a point on an ocean tile answers 0 and a negative height
/// answers 0. `SubObject::init@00662300`'s `find_tcoord_z` is overwritten
/// by it, so [`crate::World::object_z`] — the tile's height — is not the
/// item's (`docs/CHECKSUM.md` §11: it parted on 20 of run 1562's 22).
fn refreshed_z(world: &crate::World, at: crate::world::Pos) -> i32 {
    use crate::world::tile::{SURFACE, SURFACE_OCEAN};
    let t = at.tile();
    if world.tile_in_bounds(t) && world.tile_mask(t) & SURFACE == SURFACE_OCEAN {
        return 0;
    }
    world.data_z(at.x, at.y).0.max(0)
}

impl Sim {
    /// **A good's or an item's `z`** (item 5465, `docs/CLIENT_INPUT.md`
    /// §101): the height `Terrain::refresh_good_z@00850b60` last wrote at
    /// `at` ([`refreshed_z`]), the `z` the checksums' goods and items lines
    /// carry and `GoodOut::around_bounding_volume@0066dba0` places the
    /// good's piece at.
    pub fn good_z(&self, at: crate::world::Pos) -> i32 {
        refreshed_z(&self.world, at)
    }

    /// **The items line** (`CheckSums::check_items@00937790`,
    /// `docs/CHECKSUM.md` §8 and §11): per live goody box, in the items
    /// array's order, five ranges and 22 bytes —
    ///
    /// 1. `ItemData::ever_seen` (`+0x20`), the leaders' bits;
    /// 2. `SubObjectData::flags` (`+0x8`): only a box with `flags & 1` is
    ///    walked, and this crate holds no other bit of it, so `1`;
    /// 3. `SubObject::must_walk@006623a0`'s byte: 1 for a box with a
    ///    `ptype` or `flags & 1`, so 1 for every walked one;
    /// 4. `who`..`y_internal` (`+0x9..+0x18`): [`NO_OWNER`], `o` (the box's
    ///    index), then `z`, `x`, `y` as masked `Coord`s — `z` the ground
    ///    at the box's point as `refresh_good_z` last wrote it
    ///    ([`refreshed_z`]);
    /// 5. the type local, [`BASE_ITEMTYPES`].
    ///
    /// A box the harness took from a dump keeps the dump's order, and the
    /// built start lays them in the original's (`rondata::diff::start`), so
    /// the index is `o`.
    pub fn checksum_items(&self) -> Line {
        let mut ranges = Vec::new();
        self.walk_items(&mut ranges);
        Line {
            name: "items",
            ranges,
        }
    }

    pub fn checksum_items_adler(&self) -> u32 {
        let mut h = Adler::new();
        self.walk_items(&mut h);
        h.finish()
    }

    fn walk_items(&self, sink: &mut impl ChecksumSink) {
        for (o, it) in self.gaia.goody_items.iter().enumerate() {
            if !it.alive {
                continue;
            }
            self.sub_object_record(sink, o as i16, it.ever_seen, it.pos, BASE_ITEMTYPES);
        }
    }

    /// One live goody box's or good's five ranges (`docs/CHECKSUM.md` §11):
    /// the record's `ever_seen` (`+0x20`), `SubObjectData::flags` (1),
    /// `must_walk`'s byte (1), `who`..`y_internal` and the type local.
    fn sub_object_record(
        &self,
        sink: &mut impl ChecksumSink,
        o: i16,
        ever_seen: u8,
        at: crate::world::Pos,
        ty: i32,
    ) {
        let mut sub = [0u8; 15];
        sub[0] = NO_OWNER;
        sub[1..3].copy_from_slice(&o.to_le_bytes());
        sub[3..7].copy_from_slice(&coord(refreshed_z(&self.world, at)));
        sub[7..11].copy_from_slice(&coord(at.x));
        sub[11..15].copy_from_slice(&coord(at.y));
        sink.byte(o, "ever_seen", ever_seen);
        sink.byte(o, "flags", 1);
        sink.byte(o, "must_walk", 1);
        sink.range(o, "who..y_internal", &sub);
        sink.i32_le(o, "type", ty);
    }

    /// `GoodData::ever_seen` (`+0x20`) of good `gi` as this crate holds
    /// it: the bits [`Sim::mark_good_seen`] has set — `World::reveal_fog`'s
    /// rare arm (`:87`) and `World::compute_reg_territory`'s goods scan
    /// (`:651`), each right beside its `Leader::new_rare`, and
    /// `Animal::work@005d7330:53`'s herd arm ([`Sim::herd_sighting`], item
    /// 4229), the bit of every slot that `is_seen` a herd animal, on its
    /// herd's good (`HerdData::good_o`). `Good::init` zeroes it. Its last
    /// writer, the census's step 9 (`Leader::plan_strategy@006b9620:337`),
    /// sets a leader's bit on a good already on that leader's `new_rares` —
    /// which, outside an alliance, only the footprint arms put there, each
    /// with the same bit — and is **not modelled** (`docs/CHECKSUM.md` §13).
    pub fn good_ever_seen_byte(&self, gi: usize) -> u8 {
        self.territory.good_seen_bits.get(gi).copied().unwrap_or(0)
    }

    /// **The goods line** (`CheckSums::check_goods@00937710`,
    /// `docs/CHECKSUM.md` §8 and §13): the items line's record over the
    /// goods array — per live good, in [`crate::World::goods`]' order (the
    /// original's goods list, `o` its index), `ever_seen`
    /// ([`Sim::good_ever_seen_byte`]), `flags`, `must_walk`, `who`..`y_internal`
    /// with `z` as `refresh_good_z` last wrote it, and the type local — the
    /// good's own `TypeIndex`.
    pub fn checksum_goods(&self) -> Line {
        let mut ranges = Vec::new();
        self.walk_goods(&mut ranges);
        Line {
            name: "goods",
            ranges,
        }
    }

    pub fn checksum_goods_adler(&self) -> u32 {
        let mut h = Adler::new();
        self.walk_goods(&mut h);
        h.finish()
    }

    fn walk_goods(&self, sink: &mut impl ChecksumSink) {
        for (o, g) in self.world.goods().iter().enumerate() {
            if !g.alive {
                continue;
            }
            self.sub_object_record(
                sink,
                o as i16,
                self.good_ever_seen_byte(o),
                g.pos,
                g.ty as i32,
            );
        }
    }
}

/// **`CityData`'s walked 108 bytes** (`+0x6..+0x72`, `city`..`ter`), as
/// the type record names them (`types.txt`, `CityData`, size 0xb8): `(name,
/// offset in the record, width)`. `docs/CHECKSUM.md` §12 has the table with
/// what ours holds for each.
pub const CITY_FIELDS: &[(&str, usize, usize)] = &[
    ("city", 0x6, 2),
    ("o", 0x8, 2),
    ("reg", 0xa, 2),
    ("x", 0xc, 4),
    ("y", 0x10, 4),
    ("attack_stamp", 0x14, 4),
    ("raid_stamp", 0x18, 4),
    ("reduce_stamp", 0x1c, 4),
    ("capture_stamp", 0x20, 4),
    ("assimilation_timer", 0x24, 4),
    ("capture_strength", 0x28, 4),
    ("traded_with[0]", 0x2c, 4),
    ("traded_with[1]", 0x30, 4),
    ("traded_with[2]", 0x34, 4),
    ("traded_with[3]", 0x38, 4),
    ("traded_with[4]", 0x3c, 4),
    ("traded_with[5]", 0x40, 4),
    ("traded_with[6]", 0x44, 4),
    ("traded_with[7]", 0x48, 4),
    ("scouted", 0x4c, 2),
    ("in_port", 0x4e, 2),
    ("peasant_dist", 0x50, 2),
    ("trade_val", 0x52, 2),
    ("conquest_node", 0x54, 2),
    ("granary", 0x56, 1),
    ("lumber_mill", 0x57, 1),
    ("smelter", 0x58, 1),
    ("refinery", 0x59, 1),
    ("free", 0x5a, 1),
    ("busy", 0x5b, 1),
    ("gatherers", 0x5c, 1),
    ("pop", 0x5d, 1),
    ("who", 0x5e, 1),
    ("race", 0x5f, 1),
    ("founder", 0x60, 1),
    ("plundered", 0x61, 1),
    ("ocean", 0x62, 1),
    ("land", 0x63, 1),
    ("filled", 0x64, 1),
    ("bordering", 0x65, 1),
    ("ocean_filled", 0x66, 1),
    ("dock_tile", 0x67, 1),
    ("was_capital_flags", 0x68, 1),
    ("space[0]", 0x69, 1),
    ("space[1]", 0x6a, 1),
    ("space[2]", 0x6b, 1),
    ("ter[0]", 0x6c, 1),
    ("ter[1]", 0x6d, 1),
    ("ter[2]", 0x6e, 1),
    ("ter[3]", 0x6f, 1),
    ("ter[4]", 0x70, 1),
    ("ter[5]", 0x71, 1),
];

/// Where `check_cities`' second range starts in the record: `city` (+0x6).
const CITY_BASE: usize = 0x6;

/// `CityData::conquest_node` (+0x54) as `City::init@00737050` writes it
/// (`0xffff`): the Conquer the World node, which v1 cuts.
const NO_CONQUEST_NODE: i16 = -1;

/// The `size` an `Array<CaravanLink>` reports with links in it: 10 on every
/// non-empty link array of run1100's frame 5408 and in every `CITY` record
/// of run 1562's dump. **A reading of two frames, not a rule**: the
/// array's growth is not read (`docs/CHECKSUM.md` §12).
const VANS_SIZE: i32 = 10;

impl Sim {
    /// `City::flags`' word (`CityData::city_flags`, +0x4) from the state this
    /// crate keeps for it (`docs/CITIES.md` §1.4): the city's own bits, the
    /// building marks `0x80`/`0x200`/`0x400`/`0x800` (an active Temple,
    /// Granary, Lumbermill, Market in the city — `Build::add_to_city`'s, read
    /// here by the building chain), and the owner's `near_border` mark
    /// (`0x1000`). Bit `0x20` is not held (none of the frames read sets it).
    fn city_flags_word(&self, c: usize) -> u16 {
        use crate::cities::build::Ident;
        let city = &self.cities.cities[c];
        let near_border = self
            .ai
            .ai
            .get(city.owner as usize)
            .and_then(|a| a.city_ai.get(c))
            .is_some_and(|a| a.near_border);
        let bits = [
            (0x1, city.alive),
            (0x2, city.no_heal),
            (0x4, city.attacking),
            (0x8, city.ever_attacked),
            (0x10, city.capital),
            (0x40, city.alarm),
            (0x80, self.city_has(c, Ident::Temple)),
            (0x100, city.unassimilated),
            (0x200, self.city_has(c, Ident::Granary)),
            (0x400, self.city_has(c, Ident::Lumbermill)),
            (0x800, self.city_has(c, Ident::Market)),
            (0x1000, near_border),
            (0x2000, city.no_muster),
            (0x4000, city.founding_capital),
            (0x8000, city.was_founding_capital),
        ];
        bits.iter()
            .filter(|(_, on)| *on)
            .fold(0u16, |w, (b, _)| w | b)
    }

    /// The 108 bytes `+0x6..+0x72` of one city's record, from this crate's
    /// state: the city record ([`crate::cities::city::City`]), the owner's
    /// copy of the AI's half ([`crate::ai::CityAi`]), the economy's enhancer
    /// bytes (`City::calc_gather`'s, [`Sim::city_holdings`]) and the
    /// world's region numbering. `index` is the city's place in its owner's
    /// list (`CityData::city`, `City::init`'s first argument).
    fn city_record_bytes(&self, c: usize, index: usize) -> [u8; 0x72 - CITY_BASE] {
        let city = &self.cities.cities[c];
        let ai = self
            .ai
            .ai
            .get(city.owner as usize)
            .and_then(|a| a.city_ai.get(c))
            .copied()
            .unwrap_or_default();
        let mut b = [0u8; 0x72 - CITY_BASE];
        let mut put = |at: usize, v: &[u8]| {
            b[at - CITY_BASE..at - CITY_BASE + v.len()].copy_from_slice(v);
        };
        let i16b = |v: i64| (v as i16).to_le_bytes();
        let i32b = |v: i64| (v as i32).to_le_bytes();
        put(0x6, &i16b(index as i64));
        put(0x8, &self.buildings[city.building].index.to_le_bytes());
        // `reg` in the original's numbering, which a loaded map keeps beside
        // ours (`World::region_number`); `-1` off the map.
        let reg = city
            .reg
            .map_or(-1, |r| i64::from(self.world.region_number(r)));
        put(0xa, &i16b(reg));
        // A city's `Coord`s are stored plain: `City::init` unmasks the
        // building's (`^ 0x63637`) before it writes them.
        put(0xc, &city.pos.x.to_le_bytes());
        put(0x10, &city.pos.y.to_le_bytes());
        put(0x14, &i32b(city.attack_stamp));
        put(0x18, &i32b(city.raid_stamp));
        put(0x1c, &i32b(city.reduce_stamp));
        put(0x20, &i32b(city.capture_stamp));
        put(0x24, &i32b(city.assimilation_timer));
        put(0x28, &city.capture_strength.to_le_bytes());
        for (k, w) in city.traded_with.iter().enumerate() {
            put(0x2c + 4 * k, &w.to_le_bytes());
        }
        put(0x4c, &city.scouted.to_le_bytes());
        put(0x4e, &i16b(i64::from(ai.in_port)));
        put(0x50, &i16b(i64::from(ai.peasant_dist)));
        put(0x52, &i16b(i64::from(city.trade_val)));
        put(0x54, &NO_CONQUEST_NODE.to_le_bytes());
        // `City::calc_gather@00737c60`'s four bytes as its last run wrote
        // them (item 4450, [`crate::cities::CitiesState::enhancers`]); the
        // fourth (oil) it writes as zero.
        let [granary, lumber_mill, smelter] = self.city_enhancer_bytes(c);
        put(0x56, &[granary, lumber_mill, smelter, 0]);
        put(
            0x5a,
            &[ai.free, ai.busy as u8, ai.gatherers, city.pop as u8],
        );
        put(
            0x5e,
            &[
                city.owner,
                city.race.unwrap_or(0xff),
                city.founder,
                // `plundered` (+0x61): `City::init` zeroes it; no writer here.
                0,
                ai.ocean as u8,
                ai.land as u8,
                ai.filled as u8,
                ai.bordering as u8,
                ai.ocean_filled as u8,
                ai.dock_tile as u8,
                city.was_capital as u8,
            ],
        );
        let space = [ai.space[0] as u8, ai.space[1] as u8, ai.space[2] as u8];
        put(0x69, &space);
        let ter = [
            ai.ter[0] as u8,
            ai.ter[1] as u8,
            ai.ter[2] as u8,
            ai.ter[3] as u8,
            ai.ter[4] as u8,
            ai.ter[5] as u8,
        ];
        put(0x6c, &ter);
        b
    }

    /// The caravan links ending at city `c`, `(cara, who)`, in the order the
    /// city's `vans` holds them: the order they were made
    /// ([`crate::economy::caravan::Caravan::linked_at`]; item 4592, run1802's
    /// cities ranges on 3995, `docs/CHECKSUM.md` §12). `cara` is the
    /// caravan's slot in its owner's list and `who` that owner. **A van is
    /// listed once an end** (`do_trade:363`, `:371`, two `add`s that ask
    /// nothing): a city joined to itself holds it twice (item 5646).
    pub(crate) fn city_links(&self, c: usize) -> Vec<(i32, i32)> {
        let mut out = Vec::new();
        for (who, list) in self.economy.caravans.iter().enumerate() {
            for (k, v) in list.slots[..list.mark].iter().enumerate() {
                if !(v.alive && v.linked) {
                    continue;
                }
                for _ in [v.city_a, v.city_b].iter().filter(|&&e| e == Some(c)) {
                    out.push((v.linked_at, k as i32, who as i32));
                }
            }
        }
        out.sort_by_key(|&(at, _, _)| at);
        out.into_iter().map(|(_, k, w)| (k, w)).collect()
    }

    /// **The cities line** (`CheckSums::check_cities@00937600`,
    /// `docs/CHECKSUM.md` §8 and §12): per leader in slot order, per live
    /// city in that leader's list —
    ///
    /// 1. `CityData::city_flags` (`+0x4`), 2 bytes ([`Sim::city_flags_word`]);
    /// 2. `city`..`ter` (`+0x6..+0x72`), 108 bytes ([`CITY_FIELDS`]);
    /// 3. the `vans` `Array<CaravanLink>` (`+0x74`) through
    ///    `Array<CaravanLink>::walk_data@00489040`: its length as a 4-byte
    ///    local, and with links its size (4, a local), `increment` (2),
    ///    the flags byte `& 0xbf` (1, a local) and 8 bytes a link.
    ///
    /// The two `String` names are walked only by an input walk, never here.
    pub fn checksum_cities(&self) -> Line {
        let mut ranges = Vec::new();
        self.walk_cities(&mut ranges);
        Line {
            name: "cities",
            ranges,
        }
    }

    pub fn checksum_cities_adler(&self) -> u32 {
        let mut h = Adler::new();
        self.walk_cities(&mut h);
        h.finish()
    }

    fn walk_cities(&self, sink: &mut impl ChecksumSink) {
        let owners = self
            .cities
            .cities
            .iter()
            .filter(|c| c.alive)
            .map(|c| c.owner)
            .max();
        for who in 0..=owners.unwrap_or(0) {
            if owners.is_none() {
                break;
            }
            for c in self.cities_of(who) {
                // `CityData::city` (`+0x6`), the slot, not the live rank
                // (item 4463; [`Sim::city_index_in_owner`]).
                let index = self.city_index_in_owner(c);
                let record = c as i16;
                sink.u16_le(record, "city_flags", self.city_flags_word(c));
                let body = self.city_record_bytes(c, index);
                sink.range(record, "city..ter", &body);
                let links = self.city_links(c);
                sink.i32_le(record, "vans.length", links.len() as i32);
                if !links.is_empty() {
                    sink.i32_le(record, "vans.size", VANS_SIZE.max(links.len() as i32));
                    sink.i16_le(record, "vans.increment", -1);
                    sink.byte(record, "vans.flags", 0);
                    for (cara, w) in links {
                        let mut l = [0u8; 8];
                        l[..4].copy_from_slice(&cara.to_le_bytes());
                        l[4..].copy_from_slice(&w.to_le_bytes());
                        sink.range(record, "vans[k]", &l);
                    }
                }
            }
        }
    }
}

mod ammo;
pub use ammo::AMMO_WORDS;
pub mod builds;
mod deaths;
pub mod groups;
pub mod guys;
pub mod leaders;
pub mod units;
pub mod world;

#[cfg(test)]
mod tests;
