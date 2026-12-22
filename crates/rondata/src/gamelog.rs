//! Reads the original's own per-frame state dump, `Logs\gamelog.txt`.
//!
//! With `AllowLogs=1` in `rise.ini` the 2003 engine's `Log` system writes a
//! nested text dump of whichever subsystems `gamelog.ini` enables — once at
//! start (`[Start Game]`, plus the `InitialDump=1` state) and then **every
//! frame** (`[End Frame]`). Each object writes itself through its own
//! `log_data` virtual. `docs/ORACLE.md` has how it is switched on and what it
//! costs; this module is what reads the result back.
//!
//! # The grammar, as observed
//!
//! There is no schema. The file is a flat sequence of lines, each indented by
//! one space per nesting level:
//!
//! ```text
//! BEGIN GAME
//!  BEGIN WORLD
//!   seed 7236
//!   xs 60
//!  BEGIN UNITDATA
//!   BEGIN OBJECT
//!    BEGIN SUBOBJECT
//!     flags 65
//!     o 0
//!   BEGIN GUY
//!    type 69
//! ```
//!
//! A `BEGIN <name>` line opens a block; there is no `END`. A block closes
//! when a later `BEGIN` appears at the same or a shallower indent. Any other
//! line is a field: the first token is the key, the rest is the value, and it
//! belongs to the **innermost open block regardless of its own indent** —
//! because the writers are not consistent about it. The leaders writer emits
//! each leader's `leader_flags`/`leader_flags2` one level shallower than the
//! `who`/`tribe` lines and **before** the `BEGIN LEADERDATA` they describe
//! (the first pair in a dump precedes the first block; the last block has
//! none after it), so indentation alone hands each block its *successor's*
//! flags — `records` re-zips them by position from the parent's ordered run
//! (2026-08-23, found when `leader_flags & 4` = `is_human` started to
//! matter). Keys repeat: an array constant is written as one
//! line per element, all under the same key (`fort_upgrade_terr[scan] 2`,
//! `… 4`, `… 6`, `… 9`), in index order. Lines before the first `BEGIN` — the
//! `init_teams:` chatter and the splash-screen timing — are preamble and are
//! kept as fields with no block.
//!
//! Everything borrows from the input text: a 114 MB initial dump parses into
//! a tree of slices rather than a tree of copies.
//!
//! # What the dump contains, at detail level 0
//!
//! Established by reading two runs of this install (`docs/ORACLE.md`, last
//! section). Per unit: the `Object` base — `flags`, the object number `o`,
//! the owner `who`, `x_internal`/`y_internal`/`z_internal` in position units
//! — and, **only in the start-of-game dump**, one `GUY` per member with its
//! `type` (the unit type id), position and `angle`; per frame the `GUY`
//! blocks are written empty. Per leader: `who`, `tribe`, `defeated_by`,
//! `gov`, `score`, `leader_flags`, `leader_flags2` — no goods. The richer
//! fields (`UnitData::log_data` goes on to fifty more) wait on a detail-level
//! argument that `DUMP_ALL=1` presumably raises; untried.
//!
//! The `CONSTANTS` block is the loaded `Constants` struct, field by field, in
//! memory representation, under the **lowercased `rules.xml` tag** — 718 of
//! the 753 keys written match a tag that way; the rest are the struct's
//! non-XML members (camera, editor and scenario state). That is what makes it
//! a direct oracle for every representation claim `sim::core::tuning::Slot` makes.

use std::cell::RefCell;
use std::fmt;

/// A growable array in **fixed-size chunks**, which is what keeps one
/// capture's parse from making the next one bigger.
///
/// A plain `Vec` doubles: the field arena of a 793 MB capture passes
/// through 300 MB, 600 MB and 1.2 GB blocks, and the two it abandons stay
/// abandoned — macOS's allocator caches a freed block of that size rather
/// than returning it, and a *differently* sized block from the next
/// capture cannot use it. The diff suite parses forty captures of forty
/// sizes one after another, so the process ratchets: before item 235 it
/// reached 15.3 GB serialized where its largest single test held 5.4 GB.
/// Chunks of one fixed size are the fix — every chunk any log frees fits
/// every chunk the next log wants, and nothing is ever copied on growth.
///
/// Item 260 briefly made each chunk an anonymous mapping, so that dropping
/// one returned it to the kernel rather than to an allocator that keeps
/// it; item 280 took that back with the rest of the `unsafe` (see
/// `crate::capture`). It costs nothing measurable, because 260's other
/// half — the lazy parse — took the arena of a 1.3 GB capture from 2,221
/// MiB to 17, and a ratchet over a chunk list that small is noise.
#[derive(Clone, Debug)]
struct Chunks<T: Copy + Default> {
    chunks: Vec<Box<[T]>>,
    len: usize,
}

/// 65,536 entries a chunk: 1 MiB of [`Field`], 1.8 MiB of [`Node`], 256 KiB
/// of child index. Small enough that the tail of the last chunk is not
/// worth counting, large enough that the chunk list is not.
const CHUNK: usize = 1 << 16;

impl<T: Copy + Default> Default for Chunks<T> {
    fn default() -> Self {
        Chunks {
            chunks: Vec::new(),
            len: 0,
        }
    }
}

impl<T: Copy + Default + PartialEq> PartialEq for Chunks<T> {
    fn eq(&self, other: &Self) -> bool {
        self.len == other.len && (0..self.len).all(|i| self.get(i) == other.get(i))
    }
}
impl<T: Copy + Default + PartialEq> Eq for Chunks<T> {}

impl<T: Copy + Default> Chunks<T> {
    fn len(&self) -> usize {
        self.len
    }

    fn get(&self, i: usize) -> T {
        self.chunks[i / CHUNK][i % CHUNK]
    }

    fn set(&mut self, i: usize, v: T) {
        self.chunks[i / CHUNK][i % CHUNK] = v;
    }

    /// Forgets the entries without giving the chunks back — what a
    /// scratch arena reused frame after frame is for (item 260).
    fn clear(&mut self) {
        self.len = 0;
    }

    #[cold]
    fn add_chunk(&mut self) {
        self.chunks
            .push(vec![T::default(); CHUNK].into_boxed_slice());
    }

    #[inline]
    fn push(&mut self, v: T) {
        if self.len / CHUNK == self.chunks.len() {
            self.add_chunk();
        }
        self.chunks[self.len / CHUNK][self.len % CHUNK] = v;
        self.len += 1;
    }

    fn extend(&mut self, mut values: &[T]) {
        while !values.is_empty() {
            let chunk = self.len / CHUNK;
            if chunk == self.chunks.len() {
                self.add_chunk();
            }
            let at = self.len % CHUNK;
            let count = values.len().min(CHUNK - at);
            self.chunks[chunk][at..at + count].copy_from_slice(&values[..count]);
            self.len += count;
            values = &values[count..];
        }
    }
}

/// One field, as byte ranges into the log's own text.
///
/// **Why ranges and not `(&str, &str)`.** A 793 MB capture parses to 76.6 M
/// of these, and a pair of fat pointers is 32 bytes where a pair of
/// offsets is 16 — 2.3 GB against 1.2 GB, for text that can never exceed
/// the 4 GiB [`Log::parse`] asserts (the largest capture on disk is 1.4 GB).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Field {
    key_at: u32,
    key_len: u32,
    val_at: u32,
    val_len: u32,
}

/// One `BEGIN` block as it sits in the arena: its name and the ranges of
/// its fields and its children, all three into [`Log`]'s own flat vectors.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Node {
    name_at: u32,
    name_len: u32,
    indent: u32,
    fields_at: u32,
    fields_len: u32,
    kids_at: u32,
    kids_len: u32,
}

impl Node {
    /// `fields_len` for a block the first pass **indexed rather than
    /// read**: it has no fields and no children yet, so those four words
    /// carry the byte range of its own text instead — `fields_at` is where
    /// it starts and `kids_at` how long it is (item 260). Committing the
    /// block writes the real counts over both, which is what un-marks it.
    /// The alternative was two more words on every node, and item 235's
    /// guard is right that a node's width is worth 76.6 MB a byte.
    const LAZY: u32 = u32::MAX;

    /// The byte range of an indexed block's own text, if it still has one.
    fn body(&self) -> Option<(u32, u32)> {
        (self.fields_len == Node::LAZY).then_some((self.fields_at, self.kids_at))
    }
}

/// One `BEGIN` block: its name, its fields in file order, and its children.
///
/// A cursor into the [`Log`]'s arena rather than a node of its own, so it
/// is `Copy` and costs twelve bytes to pass around. Everything it hands
/// back — a name, a key, a value — is a slice of the original text.
#[derive(Clone, Copy)]
pub struct Block<'a> {
    log: &'a Log<'a>,
    node: u32,
}

impl fmt::Debug for Block<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Block")
            .field("name", &self.name())
            .field("indent", &self.indent())
            .field("fields", &self.fields().len())
            .field("children", &self.children().len())
            .finish()
    }
}

/// Two blocks are the same block: the same arena, the same node.
impl PartialEq for Block<'_> {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self.log, other.log) && self.node == other.node
    }
}
impl Eq for Block<'_> {}

impl<'a> Block<'a> {
    fn node(&self) -> Node {
        self.log.node(self.node)
    }

    /// Reads this block's own text into the arena if the first pass only
    /// indexed it. Everything that hands back a field or a child goes
    /// through here; a name and an indent come from the index and do not.
    fn ensure(&self) {
        if let Some(body) = self.node().body() {
            self.log.materialise(self.node, body);
        }
    }

    /// The key the read recorder files this block under: its arena and
    /// its node, which is what tells one `OBJECT` block from another.
    #[cfg(test)]
    pub(crate) fn read_key(&self) -> (usize, u32) {
        (self.log as *const Log<'_> as usize, self.node)
    }

    /// The text after `BEGIN `, e.g. `UNITDATA`, `FRAME 100`, `GAME INFO`.
    pub fn name(&self) -> &'a str {
        let n = self.node();
        self.log.slice(n.name_at, n.name_len)
    }

    /// Leading spaces on the `BEGIN` line.
    pub fn indent(&self) -> usize {
        self.node().indent as usize
    }

    /// `(key, value)` in file order. The value may be empty and keys repeat.
    ///
    /// Iterating the fields directly reads every key, and the read
    /// recorder ([`reads`]) notes it as `*`.
    pub fn fields(&self) -> Fields<'a> {
        #[cfg(test)]
        reads::note(self.log, self.node, "*");
        self.fields_raw()
    }

    fn fields_raw(&self) -> Fields<'a> {
        self.ensure();
        let n = self.node();
        Fields {
            log: self.log,
            at: n.fields_at as usize,
            end: (n.fields_at + n.fields_len) as usize,
        }
    }

    /// `(key, value)` in file order for the named keys only, repeats
    /// included — the shape a paired list (`tx`/`ty`) wants.
    ///
    /// Unlike [`fields`](Self::fields), this reads **only** the keys it
    /// names, and the recorder notes those: a reader that iterated every
    /// field to find two of them read the whole record as far as the
    /// coverage pin could tell, and `BUILDDATA`'s `city` and `city_down`
    /// went unparsed for weeks without the pin failing (parked 670, the
    /// thirteenth pass).
    pub fn fields_of<'k>(
        &self,
        keys: &'k [&'k str],
    ) -> impl Iterator<Item = (&'a str, &'a str)> + 'k
    where
        'a: 'k,
    {
        #[cfg(test)]
        for k in keys {
            reads::note(self.log, self.node, k);
        }
        self.fields_raw().filter(move |(k, _)| keys.contains(k))
    }

    /// Index one record for a reader that requests many of its field names.
    /// Building the index does not count as reading every field.
    #[cfg(test)]
    pub(crate) fn indexed_fields(&self) -> IndexedFields<'a> {
        self.ensure();
        let n = self.node();
        let arena = self.log.arena.borrow();
        let start = n.fields_at as usize;
        let end = (n.fields_at + n.fields_len) as usize;
        let mut values: std::collections::HashMap<&'a str, FieldVals<'a>, FieldBuildHasher> =
            std::collections::HashMap::with_capacity_and_hasher(
                (end - start).min(256),
                FieldBuildHasher::default(),
            );
        let mut idx = start;
        while idx < end {
            let chunk = &arena.fields.chunks[idx / CHUNK];
            let lo = idx % CHUNK;
            let hi = (end - idx).min(CHUNK - lo) + lo;
            for &f in &chunk[lo..hi] {
                let key = self.log.slice(f.key_at, f.key_len);
                let val = self.log.slice(f.val_at, f.val_len);
                match values.entry(key) {
                    std::collections::hash_map::Entry::Vacant(e) => {
                        e.insert(FieldVals::One(val));
                    }
                    std::collections::hash_map::Entry::Occupied(mut e) => match e.get_mut() {
                        FieldVals::One(first) => {
                            let first = *first;
                            *e.get_mut() = FieldVals::Many(vec![first, val]);
                        }
                        FieldVals::Many(vs) => vs.push(val),
                    },
                }
            }
            idx += hi - lo;
        }
        IndexedFields {
            block: *self,
            values,
        }
    }

    /// The child blocks, in file order.
    pub fn children(&self) -> Children<'a> {
        self.ensure();
        let n = self.node();
        Children {
            log: self.log,
            at: n.kids_at as usize,
            end: (n.kids_at + n.kids_len) as usize,
        }
    }

    /// The block's fields under `key`, in file order, as the arena holds
    /// them: found by the key's bytes, with no slice cut for a field that
    /// is not the one asked for.
    ///
    /// **Why not `fields_raw().find(..)`** (parked 1138, the twentieth
    /// pass). That cut two `&str` out of the text for every field it
    /// passed — four boundary checks and a borrow of the arena each — to
    /// compare one of them and drop both: a fifth of the diff suite's
    /// processor time was `Log::field` and the `memcmp` under it, on
    /// records of fifty fields read a key at a time. A key's length parts
    /// most fields before a byte is compared.
    ///
    /// `f` answers whether to carry on. The arena is borrowed once for the
    /// walk and `f` is handed a copy, so it may not ask this log for a
    /// block — and the two callers cut a slice of the text and nothing
    /// else.
    fn named(&self, key: &str, mut f: impl FnMut(Field) -> bool) {
        self.ensure();
        let n = self.node();
        let want = key.as_bytes();
        let wlen = want.len();
        let text = self.log.text.as_bytes();
        let arena = self.log.arena.borrow();
        let mut idx = n.fields_at as usize;
        let end = (n.fields_at + n.fields_len) as usize;
        while idx < end {
            let chunk = &arena.fields.chunks[idx / CHUNK];
            let lo = idx % CHUNK;
            let hi = (end - idx).min(CHUNK - lo) + lo;
            for &field in &chunk[lo..hi] {
                if field.key_len as usize == wlen {
                    let at = field.key_at as usize;
                    let matches = wlen == 0
                        || (text[at] == want[0]
                            && text[at + wlen - 1] == want[wlen - 1]
                            && text[at..at + wlen] == *want);
                    if matches && !f(field) {
                        return;
                    }
                }
            }
            idx += hi - lo;
        }
    }

    /// The first value under `key`.
    pub fn get(&self, key: &str) -> Option<&'a str> {
        #[cfg(test)]
        reads::note(self.log, self.node, key);
        let mut found = None;
        self.named(key, |f| {
            found = Some(f);
            false
        });
        found.map(|f| self.log.slice(f.val_at, f.val_len))
    }

    /// The first value under `key`, parsed as an integer.
    pub fn int(&self, key: &str) -> Option<i64> {
        parse_i64_fast(self.get(key)?)
    }

    /// Every value under `key`, in order — the array-constant shape.
    pub fn all(&self, key: &str) -> Vec<&'a str> {
        #[cfg(test)]
        reads::note(self.log, self.node, key);
        let mut found = Vec::new();
        self.named(key, |f| {
            found.push(f);
            true
        });
        found
            .into_iter()
            .map(|f| self.log.slice(f.val_at, f.val_len))
            .collect()
    }

    /// The child blocks whose name is exactly `name`.
    pub fn kids<'n>(&self, name: &'n str) -> impl Iterator<Item = Block<'a>> + use<'a, 'n> {
        self.children().filter(move |b| b.name() == name)
    }

    /// The first child block named `name`.
    pub fn kid(&self, name: &str) -> Option<Block<'a>> {
        self.children().find(|b| b.name() == name)
    }

    /// The first child named `name`, searching depth-first through the
    /// whole subtree.
    pub fn find(&self, name: &str) -> Option<Block<'a>> {
        for c in self.children() {
            if c.name() == name {
                return Some(c);
            }
            if let Some(f) = c.find(name) {
                return Some(f);
            }
        }
        None
    }
}

#[cfg(test)]
#[derive(Default)]
struct FieldHasher(u64);

#[cfg(test)]
impl std::hash::Hasher for FieldHasher {
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        let mut h = self.0;
        let (chunks, rem) = bytes.as_chunks::<8>();
        for &chunk in chunks {
            let word = u64::from_ne_bytes(chunk);
            h = (h.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
        if !rem.is_empty() {
            let mut tail = 0u64;
            for (i, &b) in rem.iter().enumerate() {
                tail |= u64::from(b) << (i * 8);
            }
            h = (h.rotate_left(5) ^ tail).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
        self.0 = h;
    }

    #[inline]
    fn finish(&self) -> u64 {
        self.0
    }
}

#[cfg(test)]
type FieldBuildHasher = std::hash::BuildHasherDefault<FieldHasher>;

#[cfg(test)]
enum FieldVals<'a> {
    One(&'a str),
    Many(Vec<&'a str>),
}

#[cfg(test)]
pub(crate) struct IndexedFields<'a> {
    block: Block<'a>,
    values: std::collections::HashMap<&'a str, FieldVals<'a>, FieldBuildHasher>,
}

#[cfg(test)]
impl<'a> IndexedFields<'a> {
    pub(crate) fn all(&self, key: &str) -> &[&'a str] {
        reads::note(self.block.log, self.block.node, key);
        match self.values.get(key) {
            Some(FieldVals::One(v)) => std::slice::from_ref(v),
            Some(FieldVals::Many(vs)) => vs.as_slice(),
            None => &[],
        }
    }

    pub(crate) fn get(&self, key: &str) -> Option<&'a str> {
        self.all(key).first().copied()
    }
}

/// Fast ASCII whitespace-trimming `i64` parser; falls back to `str::trim().parse()`
/// for non-ASCII whitespace, leading `+`, or large-width edge cases.
#[inline]
pub(crate) fn parse_i64_fast(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    let mut i = 0;
    let mut j = b.len();
    while i < j && matches!(b[i], b' ' | b'\t' | b'\r' | b'\n') {
        i += 1;
    }
    while j > i && matches!(b[j - 1], b' ' | b'\t' | b'\r' | b'\n') {
        j -= 1;
    }
    if i == j {
        return None;
    }
    if b[i] >= 0x80 || b[j - 1] >= 0x80 || b[i] == b'+' {
        return s.trim().parse().ok();
    }
    let neg = b[i] == b'-';
    if neg {
        i += 1;
        if i == j {
            return None;
        }
    }
    if j - i > 18 {
        return s.trim().parse().ok();
    }
    let mut acc = 0i64;
    while i < j {
        let d = b[i].wrapping_sub(b'0');
        if d > 9 {
            return None;
        }
        acc = acc * 10 + i64::from(d);
        i += 1;
    }
    Some(if neg { -acc } else { acc })
}

/// **The read recorder** — which keys of which blocks a parse actually
/// asked for, so `crate::diff::coverage` can hold the dump's own field
/// list against the parser's (parked 488, the tenth pass). Ten instrument
/// defects in twenty-one landings were fields the original printed on
/// every frame and nothing read — `damage_frac` off the wrong record,
/// `build_masks` off the wrong block, a whole `AMMO` family for the life
/// of a capture — and each looked like agreement, because a field that is
/// not read cannot part. Test-only: the hooks in [`Block::get`],
/// [`Block::all`] and [`Block::fields`] compile to nothing outside
/// `cfg(test)`, and cost one thread-local look when the recorder is off.
///
/// A read is keyed on the arena and the node, never on a name: the same
/// `OBJECT` block sits under `UNITDATA` and under `WALLDATA`, and 484's
/// defect was exactly a key read on one of them and not the other. The
/// walk that turns nodes into paths is the guard's, after the parse.
#[cfg(test)]
pub(crate) mod reads {
    use std::cell::RefCell;
    use std::collections::{BTreeMap, BTreeSet};

    /// `(arena address, node) → keys asked for`; `*` is a whole-fields
    /// iteration, which reads every key the block has.
    pub(crate) type Reads = BTreeMap<(usize, u32), BTreeSet<String>>;

    thread_local! {
        static ON: RefCell<Option<Reads>> = const { RefCell::new(None) };
    }

    /// Starts recording on this thread; a recording already open is
    /// dropped.
    pub(crate) fn active() -> bool {
        ON.with(|r| r.borrow().is_some())
    }

    pub(crate) fn start() {
        ON.with(|r| *r.borrow_mut() = Some(Reads::new()));
    }

    /// Stops recording and hands back everything noted since [`start`].
    pub(crate) fn stop() -> Reads {
        ON.with(|r| r.borrow_mut().take().unwrap_or_default())
    }

    pub(crate) fn note(log: &super::Log<'_>, node: u32, key: &str) {
        ON.with(|r| {
            if let Some(m) = r.borrow_mut().as_mut() {
                m.entry((log as *const super::Log<'_> as usize, node))
                    .or_default()
                    .insert(key.to_string());
            }
        });
    }
}

/// One block's fields, as a random-access range over the arena.
#[derive(Clone, Copy)]
pub struct Fields<'a> {
    log: &'a Log<'a>,
    at: usize,
    end: usize,
}

impl<'a> Fields<'a> {
    /// How many fields the block has.
    pub fn len(&self) -> usize {
        self.end - self.at
    }

    pub fn is_empty(&self) -> bool {
        self.at == self.end
    }

    /// The `i`th field.
    pub fn get(&self, i: usize) -> Option<(&'a str, &'a str)> {
        (self.at + i < self.end).then(|| self.log.field(self.at + i))
    }

    /// The fields from `i` on — the slicing a `[i..]` used to do.
    pub fn from(&self, i: usize) -> Fields<'a> {
        Fields {
            log: self.log,
            at: (self.at + i).min(self.end),
            end: self.end,
        }
    }

    /// The first `n`, for a caller that stops partway.
    pub fn head(&self, n: usize) -> Fields<'a> {
        Fields {
            log: self.log,
            at: self.at,
            end: (self.at + n).min(self.end),
        }
    }

    /// Materialised, for the readers that want a slice.
    pub fn to_vec(&self) -> Vec<(&'a str, &'a str)> {
        self.collect()
    }
}

impl<'a> Iterator for Fields<'a> {
    type Item = (&'a str, &'a str);
    fn next(&mut self) -> Option<Self::Item> {
        (self.at < self.end).then(|| {
            let f = self.log.field(self.at);
            self.at += 1;
            f
        })
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len(), Some(self.len()))
    }
}
impl ExactSizeIterator for Fields<'_> {}
impl DoubleEndedIterator for Fields<'_> {
    fn next_back(&mut self) -> Option<Self::Item> {
        (self.at < self.end).then(|| {
            self.end -= 1;
            self.log.field(self.end)
        })
    }
}

impl fmt::Debug for Fields<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(*self).finish()
    }
}

/// One block's children, as a random-access range over the arena.
#[derive(Clone, Copy)]
pub struct Children<'a> {
    log: &'a Log<'a>,
    at: usize,
    end: usize,
}

impl<'a> Children<'a> {
    pub fn len(&self) -> usize {
        self.end - self.at
    }

    pub fn is_empty(&self) -> bool {
        self.at == self.end
    }

    pub fn get(&self, i: usize) -> Option<Block<'a>> {
        (self.at + i < self.end).then(|| Block {
            log: self.log,
            node: self.log.kid(self.at + i),
        })
    }

    /// The first `n` children — the slicing a `[..n]` used to do.
    pub fn head(&self, n: usize) -> Children<'a> {
        Children {
            log: self.log,
            at: self.at,
            end: (self.at + n).min(self.end),
        }
    }

    /// Every child but the first `n` — the `[n..]` half of [`Self::head`].
    pub fn tail(&self, n: usize) -> Children<'a> {
        Children {
            log: self.log,
            at: (self.at + n).min(self.end),
            end: self.end,
        }
    }
}

impl<'a> Iterator for Children<'a> {
    type Item = Block<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        (self.at < self.end).then(|| {
            let b = Block {
                log: self.log,
                node: self.log.kid(self.at),
            };
            self.at += 1;
            b
        })
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len(), Some(self.len()))
    }
}
impl ExactSizeIterator for Children<'_> {}

impl fmt::Debug for Children<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(*self).finish()
    }
}

/// A block being built: its scratch fields and children, which move into
/// the arena in one piece when it closes.
#[derive(Default)]
struct Open {
    indent: usize,
    node: u32,
    fields: Vec<Field>,
    kids: Vec<u32>,
}

/// A parsed log: the preamble fields and the top-level blocks.
///
/// **The tree is an arena.** Every block's fields and children live in
/// three flat vectors — `nodes`, `fields`, `kids` — with each block holding
/// index ranges into them. A tree of `Vec`s costs two allocations per
/// block, which on a 793 MB capture is 4.0 M live allocations and 1.3 GB of
/// doubling slack, and the slack is not the worst of it: freeing that many
/// small blocks leaves the allocator holding the pages, so a test suite
/// that parses one capture after another **ratchets** rather than returning
/// to its floor. Three big vectors are three `munmap`s (item 235).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Log<'a> {
    /// The text every slice in the arena points into.
    text: &'a str,
    /// Lines before the first `BEGIN`, as `(first token, rest)`.
    pub preamble: Vec<(&'a str, &'a str)>,
    /// Behind a cell because a block is read **when it is asked for**: a
    /// capture's frames are indexed by the first pass and parsed one at a
    /// time thereafter, so an accessor taking `&self` has to be able to
    /// grow the arena (item 260). Nothing borrows out of it — every read
    /// copies the fixed-size record out — so the cell is never held across
    /// a call.
    arena: RefCell<Arena>,
}

/// The three flat vectors every block's ranges point into, and the roots.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Arena {
    nodes: Chunks<Node>,
    fields: Chunks<Field>,
    kids: Chunks<u32>,
    roots: Vec<u32>,
}

/// Bounded per-thread pool of chunk slabs for [`Arena`]. Reusing up to 2 chunks
/// per slab avoids allocating and unmapping ~3.1 MiB of zeroed pages on every
/// per-frame `Log::parse_eager` call under `MallocLargeCache=0`.
struct ChunkPool {
    nodes: Vec<Box<[Node]>>,
    fields: Vec<Box<[Field]>>,
    kids: Vec<Box<[u32]>>,
}

impl ChunkPool {
    const fn new() -> Self {
        Self {
            nodes: Vec::new(),
            fields: Vec::new(),
            kids: Vec::new(),
        }
    }
}

thread_local! {
    static ARENA_POOL: RefCell<ChunkPool> = const { RefCell::new(ChunkPool::new()) };
}

impl Arena {
    fn from_pool() -> Self {
        ARENA_POOL.with(|pool| {
            let mut p = pool.borrow_mut();
            let mut arena = Arena::default();
            arena.nodes.chunks.append(&mut p.nodes);
            arena.fields.chunks.append(&mut p.fields);
            arena.kids.chunks.append(&mut p.kids);
            arena
        })
    }
}

impl Drop for Arena {
    fn drop(&mut self) {
        let _ = ARENA_POOL.try_with(|pool| {
            let mut p = pool.borrow_mut();
            for c in self.nodes.chunks.drain(..) {
                if p.nodes.len() < 2 {
                    p.nodes.push(c);
                }
            }
            for c in self.fields.chunks.drain(..) {
                if p.fields.len() < 4 {
                    p.fields.push(c);
                }
            }
            for c in self.kids.chunks.drain(..) {
                if p.kids.len() < 2 {
                    p.kids.push(c);
                }
            }
        });
    }
}

impl<'a> Log<'a> {
    fn slice(&self, at: u32, len: u32) -> &'a str {
        &self.text[at as usize..(at + len) as usize]
    }

    fn field(&self, i: usize) -> (&'a str, &'a str) {
        let f = self.arena.borrow().fields.get(i);
        (
            self.slice(f.key_at, f.key_len),
            self.slice(f.val_at, f.val_len),
        )
    }

    fn node(&self, i: u32) -> Node {
        self.arena.borrow().nodes.get(i as usize)
    }

    fn kid(&self, i: usize) -> u32 {
        self.arena.borrow().kids.get(i)
    }

    /// The top-level blocks, in file order.
    pub fn roots(&'a self) -> Roots<'a> {
        Roots {
            log: self,
            at: 0,
            end: self.arena.borrow().roots.len(),
        }
    }

    /// [`Self::roots`] for a borrow that is **shorter** than the text's.
    ///
    /// `Log<'a>` is covariant in `'a`, so a scratch parse living on the
    /// stack — which is what a streaming scan of the frames is — can still
    /// be walked; `roots` cannot do it, because its `&'a self` pins the
    /// borrow to the text's own lifetime.
    fn roots_here(&self) -> Roots<'_> {
        Roots {
            log: self,
            at: 0,
            end: self.arena.borrow().roots.len(),
        }
    }

    /// Parses the whole text. Never fails: there is nothing in the grammar
    /// that can be malformed, only unexpected.
    ///
    /// # Panics
    ///
    /// On a text of 4 GiB or more, which no capture is and the arena's
    /// `u32` offsets could not address.
    pub fn parse(text: &'a str) -> Log<'a> {
        assert!(
            text.len() < u32::MAX as usize,
            "a gamelog of {} bytes is past the arena's 4 GiB reach",
            text.len()
        );
        let mut log = Log {
            text,
            preamble: Vec::new(),
            arena: RefCell::new(Arena::from_pool()),
        };
        fill(
            &mut log.arena.borrow_mut(),
            Some(&mut log.preamble),
            text,
            0,
            None,
            true,
        );
        log
    }

    /// [`Self::parse`] with the laziness off — the whole text read in one
    /// pass, which is what `the_lazy_tree_is_the_eager_tree` compares
    /// against. Also used for bounded indexed chunks that are immediately
    /// traversed in full; whole captures should keep the lazy entry point.
    pub(crate) fn parse_eager(text: &'a str) -> Log<'a> {
        assert!(
            text.len() < u32::MAX as usize,
            "a gamelog of {} bytes is past the arena's 4 GiB reach",
            text.len()
        );
        let mut log = Log {
            text,
            preamble: Vec::new(),
            arena: RefCell::new(Arena::from_pool()),
        };
        fill(
            &mut log.arena.borrow_mut(),
            Some(&mut log.preamble),
            text,
            0,
            None,
            false,
        );
        log
    }

    /// How many blocks the first pass indexed and has not yet read — what
    /// says a lazy/eager comparison is comparing anything at all.
    #[cfg(test)]
    pub(crate) fn indexed(&self) -> usize {
        let a = self.arena.borrow();
        (0..a.nodes.len())
            .filter(|&i| a.nodes.get(i).body().is_some())
            .count()
    }

    /// The root named `GAME`, as a node id, without pinning the borrow to
    /// the text's lifetime the way [`Self::game`] does.
    fn game_node(&self) -> Option<u32> {
        let a = self.arena.borrow();
        a.roots.iter().copied().find(|&id| {
            let n = a.nodes.get(id as usize);
            self.slice(n.name_at, n.name_len) == "GAME"
        })
    }

    /// Forgets everything read so far, keeping the chunks — a scratch
    /// arena between two frames.
    fn reset(&self) {
        let mut a = self.arena.borrow_mut();
        a.nodes.clear();
        a.fields.clear();
        a.kids.clear();
        a.roots.clear();
    }

    /// **Walks `GAME`'s children one at a time, on an arena thrown away
    /// between them** — the whole-file scan of item 260.
    ///
    /// A capture's frames are all children of `GAME`, and every whole-log
    /// product this module has (`frame_states`, `frame_seeds`,
    /// `anim_lengths`, the height grid, and the four walks `initial` used
    /// to do separately) wants each of them once and keeps something
    /// **owned**. Reading them into the log's own arena is what made a
    /// 1.3 GB capture cost 2.2 GB of nodes and fields; reading them into a
    /// scratch arena that is cleared before the next one costs one frame.
    ///
    /// A child the first pass read eagerly — everything before the first
    /// `FRAME` — is handed over from the log's own arena instead, so the
    /// walk is the complete list either way. `f` answers whether to carry
    /// on.
    fn scan_children(&self, mut f: impl FnMut(Block<'_>) -> bool) {
        let Some(game) = self.game_node() else {
            return;
        };
        let ids: Vec<u32> = {
            let a = self.arena.borrow();
            let n = a.nodes.get(game as usize);
            (0..n.kids_len)
                .map(|i| a.kids.get((n.kids_at + i) as usize))
                .collect()
        };
        let scratch = Log {
            text: self.text,
            ..Log::default()
        };
        for id in ids {
            match self.node(id).body() {
                Some((at, len)) => {
                    scratch.reset();
                    fill(
                        &mut scratch.arena.borrow_mut(),
                        None,
                        self.slice(at, len),
                        at,
                        None,
                        false,
                    );
                    let Some(b) = scratch.roots_here().next() else {
                        continue;
                    };
                    if !f(b) {
                        return;
                    }
                }
                None => {
                    let b = Block {
                        log: self,
                        node: id,
                    };
                    if !f(b) {
                        return;
                    }
                }
            }
        }
    }

    /// Reads an indexed block's own text into the arena — what
    /// [`Block::ensure`] calls the first time anyone asks a lazily indexed
    /// block for a field or a child.
    fn materialise(&self, id: u32, (at, len): (u32, u32)) {
        let region = self.slice(at, len);
        let mut arena = self.arena.borrow_mut();
        let roots_before = arena.roots.len();
        // The region begins on the block's own `BEGIN` line, so the pass
        // hands it back the node it already has rather than making one —
        // and committing it writes the real field and child counts over
        // the range that marked it lazy.
        fill(&mut arena, None, region, at, Some(id), false);
        // Its own block closed with nothing under it on the stack, so the
        // pass called it a root of the region; it is not one of the log's.
        arena.roots.truncate(roots_before);
        // A region always opens on the block's own `BEGIN`, so committing
        // it has written the counts over the marker. If it somehow has
        // not, clear the marker anyway: a block that stays lazy after
        // being read is one that is read again on every access, for ever.
        let mut n = arena.nodes.get(id as usize);
        if n.body().is_some() {
            n.fields_len = 0;
            n.kids_len = 0;
            arena.nodes.set(id as usize, n);
        }
    }
}

/// The whitespace `str::trim_end` and `str::trim_start` strip that is one
/// byte long: `char::is_whitespace` over ASCII is the space and U+0009 to
/// U+000D — the tab, the two line ends, and the vertical tab and form feed
/// `u8::is_ascii_whitespace` leaves out of its own list.
#[inline]
fn is_space(b: u8) -> bool {
    matches!(b, b' ' | b'\t'..=b'\r')
}

/// One line of a dump, cut the way both passes want it.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Line<'a> {
    /// The line as `str::lines` yields it — what a span's offset is taken
    /// from.
    line: &'a str,
    /// Its leading spaces.
    indent: usize,
    /// The line less its leading spaces and its trailing whitespace. It
    /// is empty for a line that was whitespace past its spaces.
    text: &'a str,
    /// Whether every byte of the line is ASCII, which is what lets a value
    /// be trimmed by the byte.
    ascii: bool,
}

#[cfg(test)]
impl<'a> Line<'a> {
    /// `(key, value)`: the first token and the rest, the rest less its
    /// leading whitespace. The empty value is cut from the text's own tail
    /// rather than written as `""`: every span in the arena is an offset
    /// into the text, and a literal is not in it.
    #[inline]
    fn key_value(&self) -> (&'a str, &'a str) {
        let text = self.text;
        let bytes = text.as_bytes();
        let Some(p) = bytes.iter().position(|&b| b == b' ') else {
            return (text, &text[text.len()..]);
        };
        let rest = &text[p + 1..];
        let value = if self.ascii {
            let skip = rest.bytes().take_while(|&b| is_space(b)).count();
            &rest[skip..]
        } else {
            rest.trim_start()
        };
        (&text[..p], value)
    }
}

/// A region's lines that are not blank, each cut once.
///
/// **This is `str::lines` and four trims, read by the byte** (parked 1138,
/// the twentieth pass). The diff suite reads some hundreds of gigabytes of
/// dump a run, in lines of twenty bytes, and half its processor time was
/// this module cutting them: a `memchr` for the line's end, a decoding
/// trim either side, a searcher for the first space and a trim after it,
/// each a call and each starting over. One walk of the line finds its
/// indent, its end and whether it is ASCII; an ASCII line is trimmed by
/// the byte and any other goes to the trims it always had, so a line
/// reads exactly as it did — `reference_line` is the old cut, kept for the
/// test that holds this one to it on every line of a capture.
#[cfg(test)]
struct Lines<'a> {
    rest: &'a str,
}

#[cfg(test)]
impl<'a> Iterator for Lines<'a> {
    type Item = Line<'a>;

    #[inline]
    fn next(&mut self) -> Option<Line<'a>> {
        loop {
            let rest = self.rest;
            let bytes = rest.as_bytes();
            if bytes.is_empty() {
                return None;
            }
            let mut indent = 0;
            while indent < bytes.len() && bytes[indent] == b' ' {
                indent += 1;
            }
            let mut end = indent;
            let mut high = 0u8;
            // Eight bytes at a time while eight are left: a byte of the
            // word is `\n` where the word less a `\n` in every byte has a
            // zero, and the lowest such byte is exact (the borrow that
            // makes a false one runs upward from a true one).
            const ONES: u64 = 0x0101_0101_0101_0101;
            const TOPS: u64 = 0x8080_8080_8080_8080;
            while let Some(chunk) = bytes.get(end..end + 8) {
                let word = u64::from_le_bytes(chunk.try_into().expect("eight bytes"));
                let x = word ^ (ONES * u64::from(b'\n'));
                let hit = x.wrapping_sub(ONES) & !x & TOPS;
                if hit != 0 {
                    let n = (hit.trailing_zeros() / 8) as usize;
                    let before = word & ((1u64 << (8 * n)) - 1);
                    high |= u8::from(before & TOPS != 0) << 7;
                    end += n;
                    break;
                }
                high |= u8::from(word & TOPS != 0) << 7;
                end += 8;
            }
            while end < bytes.len() && bytes[end] != b'\n' {
                high |= bytes[end];
                end += 1;
            }
            let ended = end < bytes.len();
            self.rest = &rest[if ended { end + 1 } else { end }..];
            // `str::lines` drops the `\n`, and one `\r` before it — and
            // leaves a `\r` that ends the text with no `\n` after it.
            let mut stop = end;
            if ended && stop > 0 && bytes[stop - 1] == b'\r' {
                stop -= 1;
            }
            // A line of `\r\n` alone has its one byte before the indent's
            // end; it is blank either way.
            if stop <= indent {
                continue;
            }
            let ascii = high < 0x80;
            let line = &rest[..stop];
            let text = if ascii {
                let mut last = stop;
                while last > indent && is_space(bytes[last - 1]) {
                    last -= 1;
                }
                &rest[indent..last]
            } else {
                rest[indent..stop].trim_end()
            };
            return Some(Line {
                line,
                indent,
                text,
                ascii,
            });
        }
    }
}

/// The cut [`Lines`] replaced, line for line as `fill` and `index_tail`
/// made it until the twentieth pass: what the new one is held to.
#[cfg(test)]
fn reference_lines(region: &str) -> Vec<(Line<'_>, (&str, &str))> {
    let mut out = Vec::new();
    for line in region.lines() {
        let trimmed = line.trim_start_matches(' ');
        if trimmed.is_empty() {
            continue;
        }
        let indent = line.len() - trimmed.len();
        let trimmed = trimmed.trim_end();
        let (key, value) = match trimmed.find(' ') {
            Some(p) => (&trimmed[..p], trimmed[p + 1..].trim_start()),
            None => (trimmed, &trimmed[trimmed.len()..]),
        };
        out.push((
            Line {
                line,
                indent,
                text: trimmed,
                ascii: line.is_ascii(),
            },
            (key, value),
        ));
    }
    out
}

/// Reads `region` — a whole text, or one indexed block's own — into
/// `arena`.
///
/// `base` is `region`'s offset in the log's text, so that every span
/// recorded is an offset into *that* however deep the region sits.
/// `root` names a node already in the arena for the region's first block,
/// which is what makes a second pass over one block's text fill in the
/// node the first pass indexed rather than duplicate it. With `lazy`, the
/// pass stops reading at the first `FRAME` child of the top-level block
/// and **indexes** the rest; it answers whether it did.
/// Byte-offset view of one non-blank line in `region`: identical to [`Line`]
/// without cutting UTF-8 `&str` slices on the hot ASCII path.
#[derive(Clone, Copy)]
struct ByteLine {
    line_start: usize,
    indent: usize,
    text_start: usize,
    text_end: usize,
    ascii: bool,
}

#[inline]
fn next_byte_line(region: &str, bytes: &[u8], pos: &mut usize) -> Option<ByteLine> {
    let len = bytes.len();
    loop {
        let line_start = *pos;
        if line_start >= len {
            return None;
        }
        let mut p = line_start;
        while p < len && bytes[p] == b' ' {
            p += 1;
        }
        let indent = p - line_start;
        let mut end = p;
        let mut high = 0u8;
        const ONES: u64 = 0x0101_0101_0101_0101;
        const TOPS: u64 = 0x8080_8080_8080_8080;
        while end + 8 <= len {
            let word = u64::from_le_bytes([
                bytes[end],
                bytes[end + 1],
                bytes[end + 2],
                bytes[end + 3],
                bytes[end + 4],
                bytes[end + 5],
                bytes[end + 6],
                bytes[end + 7],
            ]);
            let x = word ^ (ONES * u64::from(b'\n'));
            let hit = x.wrapping_sub(ONES) & !x & TOPS;
            if hit != 0 {
                let n = (hit.trailing_zeros() / 8) as usize;
                let before = word & ((1u64 << (8 * n)) - 1);
                high |= u8::from(before & TOPS != 0) << 7;
                end += n;
                break;
            }
            high |= u8::from(word & TOPS != 0) << 7;
            end += 8;
        }
        while end < len && bytes[end] != b'\n' {
            high |= bytes[end];
            end += 1;
        }
        let ended = end < len;
        *pos = if ended { end + 1 } else { end };
        let mut stop = end;
        if ended && stop > line_start && bytes[stop - 1] == b'\r' {
            stop -= 1;
        }
        if stop <= p {
            continue;
        }
        let ascii = high < 0x80;
        let text_end = if ascii {
            let mut last = stop;
            while last > p && is_space(bytes[last - 1]) {
                last -= 1;
            }
            last
        } else {
            p + region[p..stop].trim_end().len()
        };
        return Some(ByteLine {
            line_start,
            indent,
            text_start: p,
            text_end,
            ascii,
        });
    }
}

#[inline]
fn field_spans(
    region: &str,
    bytes: &[u8],
    base: u32,
    text_start: usize,
    text_end: usize,
    ascii: bool,
) -> (Field, usize, usize, usize, usize) {
    let text_bytes = &bytes[text_start..text_end];
    let (key_len, val_start, val_len) = match text_bytes.iter().position(|&b| b == b' ') {
        None => (text_bytes.len(), text_end, 0),
        Some(sp) => {
            let after = text_start + sp + 1;
            let vs = if ascii {
                let mut q = after;
                while q < text_end && is_space(bytes[q]) {
                    q += 1;
                }
                q
            } else {
                text_end - region[after..text_end].trim_start().len()
            };
            (sp, vs, text_end - vs)
        }
    };
    (
        Field {
            key_at: base + text_start as u32,
            key_len: key_len as u32,
            val_at: base + val_start as u32,
            val_len: val_len as u32,
        },
        text_start,
        text_start + key_len,
        val_start,
        val_start + val_len,
    )
}

fn fill<'a>(
    arena: &mut Arena,
    mut preamble: Option<&mut Vec<(&'a str, &'a str)>>,
    region: &'a str,
    base: u32,
    root: Option<u32>,
    lazy: bool,
) -> bool {
    {
        let log = &mut *arena;
        let bytes = region.as_bytes();

        // The open-block stack, innermost last, indents strictly
        // increasing. A block leaves it when something at its own indent or
        // shallower arrives, and *then* it goes into the arena.
        let mut stack: Vec<Open> = Vec::new();
        // The block most recently closed by a field at its own indent: a
        // *run* of such fields (`leader_flags`, `leader_flags2`) all belong
        // to it, so it stays open — off the stack, but not yet committed —
        // until the run ends. Committing it is what attaches it to its
        // parent, so the parent must still be on the stack when it happens:
        // every path that could pop the parent flushes this first.
        let mut trailing: Option<Open> = None;
        // Closed blocks' scratch vectors, kept for the next block to use.
        let mut pool: Vec<Open> = Vec::new();
        // The node the region's first block is to be written back into,
        // when the region is one already-indexed block's own text.
        let mut first = root;

        // Whether the tail was indexed rather than read, and whether it is
        // still worth offering.
        let mut split = false;
        let mut try_lazy = lazy;
        let mut pos = 0usize;
        while let Some(cut) = next_byte_line(region, bytes, &mut pos) {
            let ByteLine {
                line_start,
                indent,
                text_start,
                text_end,
                ascii,
            } = cut;
            let text_bytes = &bytes[text_start..text_end];
            if text_bytes.starts_with(b"BEGIN ") {
                if let Some(t) = trailing.take() {
                    commit(log, &mut stack, &mut pool, t);
                }
                while stack.last().is_some_and(|o| o.indent >= indent) {
                    let o = stack.pop().expect("just checked");
                    commit(log, &mut stack, &mut pool, o);
                }
                let name_raw_start = text_start + 6;
                // **The lazy split** (item 260).
                if try_lazy && stack.len() == 1 && indent > 0 {
                    let ns = if ascii {
                        let mut q = name_raw_start;
                        while q < text_end && is_space(bytes[q]) {
                            q += 1;
                        }
                        q
                    } else {
                        text_end - region[name_raw_start..text_end].trim_start().len()
                    };
                    if bytes[ns..text_end].starts_with(b"FRAME ") {
                        if let Some(stop) =
                            index_tail(log, &mut stack, base, region, line_start, indent)
                        {
                            split = true;
                            pos = (stop - base) as usize;
                            continue;
                        }
                        try_lazy = false;
                    }
                }
                let (name_start, name_end) = if ascii {
                    let mut ns = name_raw_start;
                    while ns < text_end && is_space(bytes[ns]) {
                        ns += 1;
                    }
                    let mut ne = text_end;
                    while ne > ns && is_space(bytes[ne - 1]) {
                        ne -= 1;
                    }
                    (ns, ne)
                } else {
                    let trimmed = region[name_raw_start..text_end].trim();
                    let ns = trimmed.as_ptr() as usize - region.as_ptr() as usize;
                    (ns, ns + trimmed.len())
                };
                let node = match first.take() {
                    Some(id) => id,
                    None => {
                        let id = log.nodes.len() as u32;
                        log.nodes.push(Node {
                            name_at: base + name_start as u32,
                            name_len: (name_end - name_start) as u32,
                            indent: indent as u32,
                            ..Node::default()
                        });
                        id
                    }
                };
                let mut o = pool.pop().unwrap_or_default();
                o.indent = indent;
                o.node = node;
                stack.push(o);
            } else {
                let (field, ks, ke, vs, ve) =
                    field_spans(region, bytes, base, text_start, text_end, ascii);
                if trailing.as_ref().is_some_and(|t| t.indent != indent) {
                    let t = trailing.take().expect("just checked");
                    commit(log, &mut stack, &mut pool, t);
                }
                while stack.last().is_some_and(|o| o.indent >= indent) {
                    let o = stack.pop().expect("just checked");
                    if o.indent == indent && trailing.is_none() {
                        trailing = Some(o);
                    } else {
                        commit(log, &mut stack, &mut pool, o);
                    }
                }
                if let Some(t) = trailing.as_mut()
                    && t.indent == indent
                {
                    t.fields.push(field);
                }
                match stack.last_mut() {
                    Some(top) => top.fields.push(field),
                    None => {
                        if let Some(p) = preamble.as_deref_mut() {
                            p.push((&region[ks..ke], &region[vs..ve]));
                        }
                    }
                }
            }
        }
        if let Some(t) = trailing.take() {
            commit(log, &mut stack, &mut pool, t);
        }
        while let Some(o) = stack.pop() {
            commit(log, &mut stack, &mut pool, o);
        }
        split
    }
}

/// Indexes the rest of a capture rather than reading it: every remaining
/// child of the open block becomes a node holding its name, its indent and
/// the byte range of its own text — and nothing else, so a 1.3 GB capture
/// whose frames nobody opens costs a few thousand nodes instead of
/// seventy-six million fields (item 260).
fn index_tail(
    log: &mut Arena,
    stack: &mut [Open],
    base: u32,
    region: &str,
    rest_start: usize,
    child_indent: usize,
) -> Option<u32> {
    let bytes = region.as_bytes();
    let len = bytes.len();
    let end_of_rest = base + len as u32;
    let mut spans: Vec<(u32, u32, u32)> = Vec::new();
    let mut fields: Vec<Field> = Vec::new();
    let mut ends: Vec<u32> = Vec::new();
    let mut span_open = false;
    let mut stop = end_of_rest;
    let mut pos = rest_start;
    while pos < len {
        // Fast path: 99.9% of lines inside an indexed capture sit deeper than
        // `child_indent` while a span is open. Count up to `child_indent + 1`
        // leading spaces; if deeper and `span_open`, skip straight to `\n` via
        // `memchr` without trimming or checking ASCII/BEGIN.
        if span_open && pos + child_indent < len {
            let mut deeper = true;
            for k in 0..=child_indent {
                if bytes[pos + k] != b' ' {
                    deeper = false;
                    break;
                }
            }
            if deeper {
                match region[pos + child_indent + 1..].find('\n') {
                    Some(rel) => {
                        pos = pos + child_indent + 1 + rel + 1;
                        continue;
                    }
                    None => break,
                }
            }
        }
        let Some(cut) = next_byte_line(region, bytes, &mut pos) else {
            break;
        };
        let ByteLine {
            line_start,
            indent,
            text_start,
            text_end,
            ascii,
        } = cut;
        let text_bytes = &bytes[text_start..text_end];
        let begins = text_bytes.starts_with(b"BEGIN ");
        if indent < child_indent {
            stop = base + line_start as u32;
            break;
        }
        if indent > child_indent {
            if begins && !span_open {
                return None;
            }
            continue;
        }
        if begins {
            let name_raw_start = text_start + 6;
            let (ns, ne) = if ascii {
                let mut a = name_raw_start;
                while a < text_end && is_space(bytes[a]) {
                    a += 1;
                }
                let mut b = text_end;
                while b > a && is_space(bytes[b - 1]) {
                    b -= 1;
                }
                (a, b)
            } else {
                let trimmed = region[name_raw_start..text_end].trim();
                let a = trimmed.as_ptr() as usize - region.as_ptr() as usize;
                (a, a + trimmed.len())
            };
            if !spans.is_empty() {
                ends.push(base + line_start as u32);
            }
            spans.push((base + ns as u32, (ne - ns) as u32, base + line_start as u32));
            span_open = true;
        } else {
            let (field, _, _, _, _) = field_spans(region, bytes, base, text_start, text_end, ascii);
            fields.push(field);
            span_open = false;
        }
    }
    if spans.is_empty() {
        return None;
    }
    ends.push(stop);
    let parent = stack.last_mut()?;
    for ((name_at, name_len, start), end) in spans.into_iter().zip(ends) {
        let id = log.nodes.len() as u32;
        log.nodes.push(Node {
            name_at,
            name_len,
            indent: child_indent as u32,
            fields_at: start,
            fields_len: Node::LAZY,
            kids_at: end - start,
            kids_len: 0,
        });
        parent.kids.push(id);
    }
    parent.fields.extend(fields);
    Some(stop)
}

/// Moves a closed block's scratch into the arena, records its ranges, and
/// hands it to its parent — the block below it on the stack, or the roots.
fn commit(log: &mut Arena, stack: &mut [Open], pool: &mut Vec<Open>, mut o: Open) {
    let fields_at = log.fields.len() as u32;
    log.fields.extend(&o.fields);
    let kids_at = log.kids.len() as u32;
    log.kids.extend(&o.kids);
    let mut n = log.nodes.get(o.node as usize);
    n.fields_at = fields_at;
    n.fields_len = o.fields.len() as u32;
    n.kids_at = kids_at;
    n.kids_len = o.kids.len() as u32;
    log.nodes.set(o.node as usize, n);
    match stack.last_mut() {
        Some(parent) => parent.kids.push(o.node),
        None => log.roots.push(o.node),
    }
    o.fields.clear();
    o.kids.clear();
    // Two scratch vectors per open depth is all this ever needs, and the
    // pool is what keeps the block count from being an allocation count.
    if pool.len() < 64 {
        pool.push(o);
    }
}

/// The log's top-level blocks, as a range over the arena.
#[derive(Clone, Copy)]
pub struct Roots<'a> {
    log: &'a Log<'a>,
    at: usize,
    end: usize,
}

impl<'a> Roots<'a> {
    pub fn len(&self) -> usize {
        self.end - self.at
    }

    pub fn is_empty(&self) -> bool {
        self.at == self.end
    }
}

impl<'a> Iterator for Roots<'a> {
    type Item = Block<'a>;
    fn next(&mut self) -> Option<Self::Item> {
        (self.at < self.end).then(|| {
            let b = Block {
                log: self.log,
                node: self.log.arena.borrow().roots[self.at],
            };
            self.at += 1;
            b
        })
    }
    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len(), Some(self.len()))
    }
}
impl ExactSizeIterator for Roots<'_> {}

impl<'a> Log<'a> {
    /// The first root named `name`.
    pub fn root(&'a self, name: &str) -> Option<Block<'a>> {
        self.roots().find(|b| b.name() == name)
    }

    /// The `BEGIN GAME` block, which holds the initial state and the frames.
    pub fn game(&'a self) -> Option<Block<'a>> {
        self.root("GAME")
    }

    /// The `BEGIN FRAME n` blocks in order, with their frame numbers.
    pub fn frames(&'a self) -> Vec<(i64, Block<'a>)> {
        let Some(game) = self.game() else {
            return Vec::new();
        };
        game.children()
            .filter_map(|b| {
                let n = b.name().strip_prefix("FRAME ")?.trim().parse().ok()?;
                Some((n, b))
            })
            .collect()
    }

    /// Every frame's `FULL DUMP` body, by frame number.
    ///
    /// A `DUMP_ALL` run writes the dump **twice** per frame — `full_dump`
    /// runs at `begin_frame` and at `end_frame` (`docs/SYNC.md` §1) — and
    /// the two carry the *same* state: the trailing one differs from the
    /// `FRAME` block's own by the checksum index, `turn_control`, the two
    /// command stamps and the timing counters, and by nothing else (run29,
    /// 2,583,636 lines compared line for line). So the second is a
    /// duplicate, and [`Self::frames`] is right to take the first.
    ///
    /// Where it is *not* a duplicate is the **end of a run**: `!quit`
    /// leaves a `FRAME n` block with no dump under it and the final
    /// `full_dump` lands after it, at `FRAME`'s own indent, which makes it
    /// a sibling the frame walk cannot reach. run29's free 15105 state was
    /// invisible for that reason alone. This walk takes a frame's nested
    /// dump when it has one and the sibling that follows it when it does
    /// not.
    pub fn dumps(&'a self) -> Vec<(i64, Block<'a>)> {
        let Some(game) = self.game() else {
            return Vec::new();
        };
        let mut out: Vec<(i64, Block<'a>)> = Vec::new();
        let mut open: Option<i64> = None;
        for b in game.children() {
            if let Some(n) = b
                .name()
                .strip_prefix("FRAME ")
                .and_then(|s| s.trim().parse().ok())
            {
                match b.kid("FULL DUMP") {
                    Some(d) => {
                        out.push((n, d));
                        open = None;
                    }
                    None => open = Some(n),
                }
            } else if b.name() == "FULL DUMP"
                && let Some(n) = open.take()
            {
                out.push((n, b));
            }
        }
        out
    }

    /// The setup path's checksum trace ([`Checksum`]), in call order. The
    /// records are written before `GameLog::begin_game`, at indent 0 with
    /// their `FILE`/`LINE` indented under nothing, so they land in the
    /// preamble as flat fields: `CHECKSUM n`, `FILE f`, `LINE l`, the
    /// subsystem checksums, then `game_random seed s`. A record without the
    /// seed line (`check_all_level < 14`) is dropped — it pins nothing.
    pub fn checksums(&'a self) -> Vec<Checksum<'a>> {
        checksums_in(self.preamble.iter().copied())
    }

    /// The setup trace's records with their sixteen `World` lines
    /// ([`WorldChecksum`]), in call order.
    pub fn world_checksums(&'a self) -> Vec<WorldChecksum<'a>> {
        world_checksums_in(self.preamble.iter().copied())
    }

    /// The sync stream's word at the **end of each frame**, from a
    /// `DUMP_ALL` dump whose `full_dump` runs at `begin_frame` and
    /// `end_frame` (`docs/SYNC.md` §1): `(engine frame, seed)`. The log's
    /// `FRAME n` block opens just before the `end_frame` dump of its frame
    /// — a `FULL DUMP` child whose first fields are the `say_checksum`
    /// record — so that record is the frame's last word: engine frame
    /// `n − 1`'s, the state frame `n` begins on. Empty for any other dump.
    pub fn frame_seeds(&'a self) -> Vec<(i64, u32)> {
        let mut out = Vec::new();
        self.scan_children(|b| {
            if let Some(n) = frame_number(b)
                && let Some(dump) = b.kid("FULL DUMP")
                && let Some(c) = checksums_in(dump.fields()).first()
            {
                out.push((n - 1, c.seed));
            }
            true
        });
        out
    }
}

/// Every `(gpiece, cur_anim, end_time)` under one block, the block itself
/// included — the walk behind [`Log::anim_lengths`], out here so that
/// [`Log::initial`] can fold it into its own single pass over the frames.
fn anims_in(b: Block<'_>, out: &mut Vec<(i64, i64, i64)>) {
    if b.name() == "GUY" {
        if let (Some(p), Some(a), Some(e)) = (b.int("gpiece"), b.int("cur_anim"), b.int("end_time"))
            && e > 0
        {
            out.push((p, a, e));
        }
        return;
    }
    for c in b.children() {
        anims_in(c, out);
    }
}

/// A block named `name`, taking the block itself as a candidate — which is
/// what a search over a *list* of blocks wants and [`Block::find`], which
/// only looks below, does not do.
fn find_here<'a>(b: Block<'a>, name: &str) -> Option<Block<'a>> {
    if b.name() == name {
        return Some(b);
    }
    b.find(name)
}

/// The number of a `FRAME n` block, or `None` for any other child.
fn frame_number(b: Block<'_>) -> Option<i64> {
    b.name().strip_prefix("FRAME ")?.trim().parse().ok()
}

/// The `CHECKSUM n / FILE / LINE / … / game_random seed` records among a
/// run of fields, in order.
fn checksums_in<'a>(fields: impl IntoIterator<Item = (&'a str, &'a str)>) -> Vec<Checksum<'a>> {
    {
        let mut out = Vec::new();
        let mut cur: Option<Checksum<'a>> = None;
        for (key, value) in fields {
            match key {
                "CHECKSUM" => {
                    cur = value.trim().parse().ok().map(|n| Checksum {
                        n,
                        file: "",
                        line: 0,
                        seed: 0,
                    });
                }
                "FILE" => {
                    if let Some(c) = &mut cur {
                        c.file = value.trim();
                    }
                }
                "LINE" => {
                    if let Some(c) = &mut cur {
                        c.line = value.trim().parse().unwrap_or(0);
                    }
                }
                "game_random" => {
                    if let (Some(mut c), Some(s)) = (cur.take(), value.trim().strip_prefix("seed "))
                        && let Ok(seed) = s.trim().parse::<i64>()
                    {
                        c.seed = seed as u32;
                        out.push(c);
                    }
                }
                _ => {}
            }
        }
        out
    }
}

/// The `master_land_heights` carried by one block or any block under it.
///
/// `GameLog::dump_all@0092f2d0` prints `SimpleArray<float>::log_data` with
/// no block of its own, right after `UnbuiltForts::log_data`, so the
/// `length N` and the `list[scan]` values land on the `UnbuiltForts` block
/// at the same indent — the one whose `length` is over 1,000 (the forts
/// list itself is `length 0`). The waterline arrays that follow land there
/// too, so the values are taken in field order rather than by key.
fn heights_in(b: Block<'_>) -> Option<Vec<i64>> {
    if b.name() == "UnbuiltForts"
        && let Some(at) = b
            .fields()
            .position(|(k, v)| k == "length" && v.trim().parse::<usize>().is_ok_and(|n| n > 1000))
    {
        let n: usize = b
            .fields()
            .get(at)
            .map_or(0, |(_, v)| v.trim().parse().unwrap_or(0));
        let values: Vec<i64> = b
            .fields()
            .from(at + 1)
            .filter(|(k, _)| *k == "list[scan]")
            .take(n)
            .filter_map(|(_, v)| micro(v.trim()))
            .collect();
        if values.len() == n {
            return Some(values);
        }
    }
    b.children().find_map(heights_in)
}

impl<'a> Log<'a> {
    /// The `BUILDDATA` records of one frame's block — every building the
    /// original had standing at the end of sim-frame `n − 1`, with the
    /// `orig_type` and `build_masks` a `DUMP_ALL` block always carries.
    /// A capture that writes `BUILDS` per frame without `DUMP_ALL` — run80
    /// is one — nests nothing under a `FULL DUMP`, so the records are the
    /// `FRAME` block's own children and [`Log::dumps`] never sees them. The
    /// fallback only fires where this used to answer empty.
    pub fn frame_builds(&'a self, n: i64) -> Vec<BuildDump> {
        self.dumps()
            .into_iter()
            .find(|(f, _)| *f == n)
            .or_else(|| self.frames().into_iter().find(|(f, _)| *f == n))
            .map(|(_, b)| records(b, false).1)
            .unwrap_or_default()
    }

    /// The terrain's height grid from a `DUMP_ALL` dump, in millionths
    /// (see [`Initial::heights`]). `GameLog::dump_all@0092f2d0` prints
    /// `SimpleArray<float>::log_data(terrain->master_land_heights)` with no
    /// block of its own, right after `UnbuiltForts::log_data`, so the
    /// `length N` and the `list[scan]` values land on the `UnbuiltForts`
    /// block at the same indent — the one whose `length` is over 1,000
    /// (the forts list itself is `length 0`). Empty when no dump has it.
    pub fn terrain_heights(&'a self) -> Vec<i64> {
        for r in self.roots() {
            if Some(r.node) == self.game_node() {
                continue;
            }
            if let Some(h) = heights_in(r) {
                return h;
            }
        }
        let mut found = None;
        self.scan_children(|b| {
            found = heights_in(b);
            found.is_none()
        });
        found.unwrap_or_default()
    }

    /// The height grid **of one frame's block** — the same table, as it
    /// stood at the end of sim-frame `n − 1`. A whole-log
    /// [`Log::terrain_heights`] answers with the *first* it finds, which on
    /// a windowed capture is the start dump's; a building placed during the
    /// game re-terraforms the grid (`TerrainOut::terraform_for_building`,
    /// `docs/QUEUE.md` item 57), so anything comparing a mid-game search
    /// has to ask the frame rather than the game.
    pub fn frame_heights(&'a self, n: i64) -> Vec<i64> {
        self.frames()
            .into_iter()
            .find(|(f, _)| *f == n)
            .and_then(|(_, b)| heights_in(b))
            .unwrap_or_default()
    }

    /// Every dump's height grid, by the frame [`Log::dumps`] keys it on —
    /// a frame's nested dump and the run's closing one alike, which
    /// [`Log::frame_heights`] does not reach (item 4036: run1428's 36 and
    /// 37).
    pub fn dump_heights(&'a self) -> Vec<(i64, Vec<i64>)> {
        self.dumps()
            .into_iter()
            .filter_map(|(n, b)| Some((n, heights_in(b)?)))
            .collect()
    }

    /// One leader's whole `LEADERDATA` block at one frame — every field a
    /// `LEADERS=9` run prints (`docs/ORACLE.md`, "`LEADERS=9` is the census
    /// oracle"): the census counts by name, the `[scan]` arrays under their
    /// key (`Block::all("reg_land[scan]")`), and the `SITES`/`MAKELIST`
    /// children. The block's own `who` field identifies it; the
    /// `leader_flags` pair that precedes it in the file is not in it.
    pub fn leader_block(&'a self, frame: i64, who: i64) -> Option<Block<'a>> {
        let (_, b) = self.frames().into_iter().find(|(n, _)| *n == frame)?;
        // A `DUMP_ALL` frame nests its state under `FULL DUMP` (see
        // `records`); run20 is the first such capture whose leader record
        // is read this way.
        let b = b.kid("FULL DUMP").unwrap_or(b);
        b.kids("LEADERDATA").find(|l| l.int("who") == Some(who))
    }

    /// One past the highest `who` a frame's `LEADERDATA` blocks print, 0
    /// for a frame that prints none (item 3791). The engine prints its
    /// reserved leaders 8 and 9 beside the seats, so this bounds the slots
    /// a reader keeps; the seats a comparison walks are the lobby's.
    /// One seat's `LEADERDATA` in the game's closing dump — the records
    /// after the last `BEGIN FRAME`, outside it, which
    /// [`Self::leader_block`] does not reach (item 3791).
    pub fn closing_leader_block(&'a self, who: i64) -> Option<Block<'a>> {
        let game = self.game()?;
        let last = game
            .children()
            .enumerate()
            .filter(|(_, c)| c.name().starts_with("FRAME "))
            .last()?
            .0;
        // A start dump nests it under `FULL DUMP` (run1449's 37); a
        // long's close prints it bare (run1413's 2601).
        game.children()
            .tail(last + 1)
            .flat_map(|c| {
                if c.name() == "FULL DUMP" {
                    c.kids("LEADERDATA").collect::<Vec<_>>()
                } else {
                    vec![c]
                        .into_iter()
                        .filter(|c| c.name() == "LEADERDATA")
                        .collect()
                }
            })
            .find(|l| l.int("who") == Some(who))
    }

    pub fn leader_seats(&'a self, frame: i64) -> usize {
        let Some((_, b)) = self.frames().into_iter().find(|(n, _)| *n == frame) else {
            return 0;
        };
        let b = b.kid("FULL DUMP").unwrap_or(b);
        b.kids("LEADERDATA")
            .filter_map(|l| l.int("who"))
            .map(|w| w as usize + 1)
            .max()
            .unwrap_or(0)
    }
}

/// A position in the engine's internal units, as the log writes it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Pos {
    pub x: i64,
    pub y: i64,
    pub z: i64,
}

/// One member of a unit, from a `GUY` block.
///
/// Below `DUMP_ALL` the per-frame `GUY` blocks are empty and the start dump
/// writes only `type`, the position and `angle`. A `DUMP_ALL` dump writes
/// `GuyData::log_data@005de6c0` whole — and the four fields after the
/// position are the animation clock (`docs/ANIM.md`): `cur_time`,
/// `end_time`, `cur_anim`, `gpiece`, with `last_time`, `guy_flags` and
/// `stopped` beside them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Guy {
    /// The unit type id. Written only in the start-of-game dump.
    pub kind: Option<i64>,
    pub pos: Option<Pos>,
    pub angle: Option<i64>,
    /// `GuyData::cur_time`: frames into the current animation.
    pub cur_time: Option<i64>,
    /// `GuyData::end_time`: the current animation's length in frames.
    pub end_time: Option<i64>,
    /// `GuyData::last_time`: `cur_time` before this frame's step, `−1`
    /// right after a `set_anim`.
    pub last_time: Option<i64>,
    /// `GuyData::cur_anim`: the `UnitAnim` index.
    pub cur_anim: Option<i64>,
    /// `GuyData::gpiece`: the graphic piece — the model whose animation
    /// packet the lengths come from.
    pub gpiece: Option<i64>,
    pub guy_flags: Option<i64>,
    pub stopped: Option<i64>,
    /// `GuyData::guy_num`: the member's index in its unit.
    pub guy_num: Option<i64>,
    /// `GuyData::hold_attack` (`+0x9e`) — **the attack this figure owes
    /// because it was still walking or still turning when the swing asked
    /// for it**, which `Guy::move` pays on a later frame
    /// (`docs/ANIM.md` §6.2).
    ///
    /// Parsed by item 510, which is the frame it decides: an attack that
    /// lands here costs the wrap **one** draw, and one that lands in
    /// [`Guy::queued_attack`] costs it **two**.
    pub hold_attack: Option<i64>,
    /// `GuyData::queued_attack` (`+0xa0`) — the attack asked for while an
    /// attack was **already playing**, which `Guy::inc_time` pays inside
    /// its own wrap loop at the shared `+0x271`. Same encoding: `1` when
    /// the request carried its third argument, the slot itself otherwise.
    pub queued_attack: Option<i64>,
    /// `GuyData::ox` / `whom` (`+0x8e` / `+0x9f`) — **what the figure last
    /// swung at**, `−1` until its first strike. `Unit::set_attack` writes
    /// it on every strike, and `Unit::fight`'s recharging arm reads guy
    /// 0's against the order's target (item 530, `docs/ORDERS.md` §22).
    pub ox: Option<i64>,
    pub whom: Option<i64>,
    /// `GuyData::des_x` / `des_y` (`+0x5c` / `+0x60`) — **where this
    /// figure is told to be**, which for a tracked crew figure is its
    /// leader's point rotated by its track offset and rewritten several
    /// times a frame (`docs/MOVEMENT.md`, "Who writes it, and when").
    /// `Guy::set_anim`'s walking-guy early return is `des != pos`, so
    /// this is the field that decides whether an idle request on a
    /// walking figure costs a draw.
    pub des: Option<Pos>,
    /// `GuyData::des_angle` (`+0x64`) — the angle the same writers hand
    /// it, and what `Guy::move`'s arrival arm tests the facing against.
    pub des_angle: Option<i64>,
    /// `GuyData::track_dx` / `track_dy` (`+0x54` / `+0x58`), the art's
    /// ground-track offset: non-zero is exactly what gives a crew figure
    /// a body of its own (`docs/MOVEMENT.md`, "Where the track offset
    /// comes from").
    pub track: Option<(i64, i64)>,
    /// `GuyData::last_x` / `last_y` (`+0x68` / `+0x6c`) — where the figure
    /// was before this frame's step, which `Guy::move` writes from `x`/`y`
    /// at its very first statement.
    ///
    /// **The one place it is not the previous position is a write**:
    /// `Guy::set_new_location(…, 1)` sets it from the point it is putting
    /// the figure on, so `last_pos == pos` on a block is the signature of
    /// a figure that was *placed* rather than one that walked. That is how
    /// an age is read off a dump — `Leader::gain_tech`'s `is_age_type` arm
    /// places every one of the leader's units where it already stands
    /// (`docs/TECH.md`, "An age snaps every figure").
    pub last_pos: Option<Pos>,
    /// `GuyData::last_speed` (`+0x80`) — the distance this figure moved
    /// on its last step, zeroed at the head of `Guy::move`'s standing
    /// arm.
    pub last_speed: Option<i64>,
    /// `GuyData::avg_speed` (`+0x84`) — `(avg · 3 + last_speed) / 4`,
    /// rewritten at the foot of every `Guy::move`. It is the **walk
    /// slot's own input**: `Guy::set_anim`'s walk arm slogs below six
    /// tenths of the type's base and jogs above eleven, so this pair
    /// decides whether an arriving figure stands on `CHAR_WALK` — and
    /// the arrival draw tests that slot (`docs/ANIM.md` §4, §4.3).
    pub avg_speed: Option<i64>,
    /// `GuyData::bank`/`last_bank`/`pitch`/`last_pitch` (`+0x44`/`+0x48`/
    /// `+0x4c`/`+0x50`) — **a plane's attitude**, singles the log prints
    /// by their bits as `*((dword*) &bank)` and so on, which is why they
    /// arrive under one key, `*((dword*)`, the record splitting a line at
    /// its first space (`docs/ORDERS.md` §33.3). Zero on every figure
    /// that does not fly. Parsed by item 759.
    pub bank: Option<i64>,
    pub last_bank: Option<i64>,
    pub pitch: Option<i64>,
    pub last_pitch: Option<i64>,
    /// `GuyData::turret_angles[4]` / `des_turret_angles[4]` (`+0x20` /
    /// `+0x30`) — **a pivot figure's turret**, where each of its four
    /// pivots points relative to the figure and where `set_all_pivots`
    /// last told it to (`docs/COMBAT.md` §55.3). Zero on a figure whose
    /// piece has no `<RESTRICTION>` row. Parsed by item 1117.
    pub turret_angles: Option<[i64; 4]>,
    pub des_turret_angles: Option<[i64; 4]>,
    /// `GuyData::node_flags` / `des_node_flags` (`+0x96` / `+0x98`) — bit
    /// `k` once turret `k` has reached its aim, and bit `k` where
    /// `set_all_pivots` found node `k + 4`'s range holding the bearing. A
    /// pivot piece's release on node `n` waits on `node_flags` bit `n & 3`
    /// (`execute_game_events`' gate). Parsed by item 1117.
    pub node_flags: Option<i64>,
    pub des_node_flags: Option<i64>,
}

/// One of `GuyData::log_data`'s `*((dword*) &name)` lines, by `name`:
/// every such line shares the key `*((dword*)` and carries `&name)` at the
/// head of its value.
fn dword_of(values: &[&str], tag: &str) -> Option<i64> {
    values
        .iter()
        .find_map(|v| v.trim().strip_prefix(tag)?.trim().parse().ok())
}

/// A four-slot array, whole or absent. Stop at the first unreadable slot.
fn four_of(g: &Block<'_>, keys: [&str; 4]) -> Option<[i64; 4]> {
    Some([
        g.int(keys[0])?,
        g.int(keys[1])?,
        g.int(keys[2])?,
        g.int(keys[3])?,
    ])
}

impl Guy {
    /// Whether this record carries the clock — a `DUMP_ALL` block.
    pub fn has_clock(&self) -> bool {
        self.cur_time.is_some() && self.end_time.is_some() && self.cur_anim.is_some()
    }
}

/// One entry of a unit's `OrderList`, as `UNITS=3` writes it
/// (`docs/ORDERS.md` §11.1).
///
/// The list is logged **newest first**, so the last block in a unit's dump is
/// the order being executed. The `type`/`metric` lines sit on the enclosing
/// `UNITDATA` block rather than inside the order's own block, so they are
/// paired with the order bodies by position.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OrderDump {
    /// `type` — the `OrderIndex` value (`sim::orders::index`).
    pub index: i64,
    /// The list node's `metric` byte: written 0, logged, never read.
    pub metric: i64,
    /// The block's own name, e.g. `GATHERORDER`, `EXPLORETOORDER`.
    pub kind: String,
    /// `UnitOrder::flags` — bit `4` is the action bit.
    pub flags: i64,
    /// `TargetOrder`'s three, for the kinds that have them.
    pub ox: Option<i64>,
    pub whom: Option<i64>,
    pub uid: Option<i64>,
    /// `GATHERORDER`, the whole row (`docs/ORDERS.md` §6.4): the chosen
    /// resource tile, the camp/tile phase, the countdown, the distance
    /// weight the tile choice scores with, and whether the worker has been
    /// out yet. The first pass carried three of these and compared none of
    /// them, and the tile it did not carry is what pinned player 1's score
    /// at frame 4 for three days.
    pub tx: Option<i64>,
    pub ty: Option<i64>,
    pub build_type: Option<i64>,
    pub been_there: Option<i64>,
    pub goto_build: Option<i64>,
    pub non_flat_gather: Option<i64>,
    pub dist_mod: Option<i64>,
    pub wait: Option<i64>,
    /// `MOVEORDER` and its subclasses.
    pub x: Option<i64>,
    pub y: Option<i64>,
    pub dest: Option<i64>,
    /// The rest of the `MOVEORDER` row, in the order the block writes it
    /// (`docs/ORDERS.md` §11.1's table): the whole record, so a widening
    /// has something to compare rather than the three fields the first
    /// pass happened to need.
    pub angle: Option<i64>,
    pub tolerance: Option<i64>,
    pub pause: Option<i64>,
    pub retry: Option<i64>,
    pub attempts: Option<i64>,
    pub timer: Option<i64>,
    pub facing: Option<i64>,
    pub dest_x: Option<i64>,
    pub dest_y: Option<i64>,
    pub last_x: Option<i64>,
    pub last_y: Option<i64>,
    pub coll_x: Option<i64>,
    pub coll_y: Option<i64>,
    pub orig_x: Option<i64>,
    pub orig_y: Option<i64>,
    /// `MoveOrder::off_x`/`off_y` — the destination's offset **inside its
    /// world cell**, `x mod 0x300` (§11.2's table), not a formation slot.
    pub off_x: Option<i64>,
    pub off_y: Option<i64>,
    /// `GroupOrder::log_data@00485640`'s row, on the `GROUPORDER` base of a
    /// `GroupMoveOrder` — the order `Group::action_move_near` gives a member
    /// (`docs/GROUPS.md` §6.6 step 6), first seen in run31.
    ///
    /// `oxx` is the **leader's object**, so the record names outright what
    /// `GroupData::find_leader` chose; `form_id` is the member's own index
    /// into the group's parallel arrays, which is what pairs an order with a
    /// `GROUPDATA` slot.
    pub oxx: Option<i64>,
    pub whose: Option<i64>,
    pub group_angle: Option<i64>,
    pub group_id: Option<i64>,
    pub form_id: Option<i64>,
    /// `GroupMoveOrder`'s own last field, past both bases.
    pub in_group: Option<i64>,
    /// `AirOrder::log_data@0047fa40`'s row, on the `AIRORDER` base of a
    /// `STRAFEORDER` or an `AIRPATROLORDER` (`docs/ORDERS.md` §32): the
    /// home base `oxx/whose`, `cruising_alt`, `sharp_turn`, `old` and
    /// `returning`. Kept apart from the `GROUPORDER` row's `oxx/whose`,
    /// which name a leader. First printed by run223 (item 746).
    pub air_oxx: Option<i64>,
    pub air_whose: Option<i64>,
    pub cruising_alt: Option<i64>,
    pub sharp_turn: Option<i64>,
    pub air_old: Option<i64>,
    pub returning: Option<i64>,
    /// `STRAFEORDER`'s own `xx yy`, past both bases: the target's point,
    /// −1 without one.
    pub strafe_xx: Option<i64>,
    pub strafe_yy: Option<i64>,
    /// `ATTACKORDER`'s own fields, past the `TARGETORDER` base.
    pub mandatory: Option<i64>,
    pub defensive: Option<i64>,
    pub in_range: Option<i64>,
    pub ever_in_range: Option<i64>,
    pub new_ord: Option<i64>,
    pub def_x: Option<i64>,
    pub def_y: Option<i64>,
    /// `GUARDORDER`'s own row past the `TARGETORDER` base,
    /// `GuardOrder::log_data@004865a0`: `dx dy guard_x guard_y idle retry`
    /// (`docs/ORDERS.md` §7.5, §24). Named with a `guard_` prefix because
    /// `retry` is also a `MOVEORDER` field and `idle` a `UNITDATA` one.
    pub guard_dx: Option<i64>,
    pub guard_dy: Option<i64>,
    pub guard_x: Option<i64>,
    pub guard_y: Option<i64>,
    pub guard_idle: Option<i64>,
    pub guard_retry: Option<i64>,
    /// `GARRISONORDER`'s own field past the `TARGETORDER` base,
    /// `GarrisonOrder::log_data@004846f0`: `search`, whether a full
    /// building sends the unit on to a sibling (`docs/ORDERS.md` §5.7,
    /// §29).
    pub garrison_search: Option<i64>,
    /// `CASTORDER`'s own row past the `TARGETORDER` base: `x y paid
    /// spell` — the spell's `TypeIndex` (`+0x20`) and the "cost taken"
    /// flag (`+0x1c`). Printed on every cast since the first capture that
    /// dumped one and read by nothing until item 590, when chapter three's
    /// catapult put an unpack (`spell 652`) on the word's frame. `x`/`y`
    /// are the cast's aim, which this crate's untargeted casts carry as
    /// −1 and do not model.
    pub cast_spell: Option<i64>,
    pub cast_paid: Option<i64>,
    /// `ATTACKGROUNDORDER`'s own row past the `UNITORDER` base,
    /// `AttackGroundOrder` `+0x4 att_x, +0x8 att_y, +0xc accuracy, +0x10
    /// attack_unit` (`docs/ORDERS.md` §1.2, §7.3): the point fired at, the
    /// "target is at sea" flag, and the shot count a siege insert carries
    /// (2 on the push, 1 once fired). Printed on every frame of run44's
    /// and run146's siege fire and read by nothing until item 621, when
    /// the restage's catapult put one on the word's frame. Named with an
    /// `ag_` prefix: `accuracy` is also a type field.
    pub ag_att_x: Option<i64>,
    pub ag_att_y: Option<i64>,
    pub ag_accuracy: Option<i64>,
    pub ag_attack_unit: Option<i64>,
    /// `PATROLORDER`'s row, `PatrolOrder::log_data@004841f0` (item 693,
    /// `docs/ORDERS.md` §27): `x_pos` and `y_pos` as two flat
    /// `SimpleArray<Coord>` runs — `length size increment flags`, then one
    /// `list[scan]` line an entry, no `BEGIN` of their own — and
    /// `waypoint`. Empty for every other kind.
    pub patrol_x: Vec<i64>,
    pub patrol_y: Vec<i64>,
    pub waypoint: Option<i64>,
}

impl OrderDump {
    /// The `OrderIndex` this record's **block name** implies
    /// (`docs/ORDERS.md` §1.2's table), or `None` for a name the table
    /// does not list.
    ///
    /// The name and the `type` line are two independent statements of the
    /// same quantity: `type` is written by `OrderList::log_data` on the
    /// enclosing `UNITDATA` and paired **positionally**, the name by the
    /// order's own `log_data`. So they disagree exactly when the pairing
    /// has slid — which is what a block name the walk drops does, and has
    /// done once already (`GroupMoveOrder`, the one lower-case name in
    /// the family). Nothing compared them until item 237.
    pub fn named_index(&self) -> Option<i64> {
        Some(match self.kind.to_ascii_uppercase().as_str() {
            "MOVEORDER" => 1,
            "ATTACKTOORDER" => 2,
            "EXPLORETOORDER" => 3,
            "FLEETOORDER" => 4,
            "BUILDORDER" => 6,
            "GATHERORDER" => 7,
            "BOARDORDER" => 8,
            "AWAITBOARDORDER" => 9,
            "ATTACKORDER" => 10,
            "FOLLOWORDER" => 11,
            "GUARDORDER" => 12,
            "REPAIRORDER" => 13,
            "CASTORDER" => 14,
            "TRADEORDER" => 15,
            "STRAFEORDER" => 16,
            "AIRPATROLORDER" => 17,
            "FORMORDER" => 18,
            "GROUPMOVEORDER" => 19,
            "GROUPATTACKORDER" => 20,
            "GROUPATTACKTOORDER" => 21,
            "GROUPPATROLORDER" => 22,
            "ATTACKGROUNDORDER" => 23,
            "AIRATTACKGROUNDORDER" => 24,
            "SPECIALANIMORDER" => 25,
            "GARRISONORDER" => 26,
            "THINKORDER" => 27,
            _ => return None,
        })
    }

    /// The action bit (`UnitOrder::flags & 4`, §1.3): this order is an intent
    /// rather than a transit leg.
    pub const fn is_action(&self) -> bool {
        self.flags & 4 != 0
    }
}

/// One entry of a unit's path stack — `Stack<PathData>::log_data` (§11.1).
///
/// The stack is written **bottom first**, and the bottom is the goal:
/// `find_path` pushes the destination with the final flag and then the
/// waypoints on top of it, so the *last* block logged is the waypoint the
/// unit is walking to now. `sim::orders::PathData` is held in a `Vec` used
/// the same way — pushed and popped at the end — so the two are in the same
/// order without reversing either.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PathDump {
    pub to: (i64, i64),
    pub tolerance: i64,
    /// Bit `1` is the final segment (the goal).
    pub flags: i64,
}

/// One unit: the `Object` base plus its members.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UnitDump {
    pub flags: i64,
    /// The object number within its owner's unit array.
    pub o: i64,
    pub who: i64,
    pub pos: Pos,
    /// `UnitData::angle` (`+0x50`), the unit's heading — the `UNITDATA`
    /// level's own `angle` line, not a guy's. It is the angle
    /// `Group::update_positions@00713810` rotates the slot table by when
    /// this unit executes a group move (`docs/GROUPS.md` §6.6).
    pub angle: Option<i64>,
    pub guys: Vec<Guy>,
    /// The order list, **newest first** as the log writes it — empty below
    /// `UNITS=3`. [`UnitDump::current_order`] is the one being executed.
    pub orders: Vec<OrderDump>,
    /// The path stack, bottom (the goal) first — the `STACK<TYPE>` block that
    /// precedes the order list, empty below `UNITS=3` and for a unit that is
    /// not walking a path.
    pub path: Vec<PathDump>,
    /// The order layer's own `UNITDATA` fields — the ones `docs/ORDERS.md`
    /// and `docs/GROUPS.md` cite by name, so a scene built from a block can
    /// stand a group up as the original had it.
    ///
    /// `UnitData::group` (`+0x80`): the group slot this unit belongs to, −1
    /// none. It is the back-pointer `Group::normalize` culls on.
    pub group: Option<i64>,
    /// `UnitData +0xaa` / `+0xab`: the formation index and width the last
    /// group move wrote (`docs/GROUPS.md` §4.4, §6.6 step 1). `get_form`
    /// and `get_form_mod_option` read them back off the members, which is
    /// why a halted group can carry `form −1` while every member still
    /// carries the formation it was last laid out in.
    pub form: Option<i64>,
    pub form_mod: Option<i64>,
    /// `UnitData::stance` (§8): the worker or combat stance option.
    pub stance: Option<i64>,
    /// `UnitData::orders_x`/`orders_y`: the final destination of the
    /// leading run of transit moves (`docs/ORDERS.md` §2).
    pub orders_x: Option<i64>,
    pub orders_y: Option<i64>,
    /// `UnitData::dest_angle` and `UnitData::tolerance`.
    pub dest_angle: Option<i64>,
    pub tolerance: Option<i64>,
    /// `UnitData::path_recursion` and `UnitData::idle` (§2.4, §4.5).
    pub path_recursion: Option<i64>,
    /// `UnitData::gather_down` (`+0x92`): the next unit down the gatherer
    /// chain the unit was last linked into, by object number; −1 at the
    /// tail and off every chain (`docs/ORDERS.md` §6.1, item 4505).
    pub gather_down: Option<i64>,
    pub idle: Option<i64>,
    /// `UnitData::unit_masks` / `unit_masks2` — the bit fields §6.6's
    /// predicates read.
    pub unit_masks: Option<i64>,
    pub unit_masks2: Option<i64>,
    /// `UnitData::attrition` (`+158`), the pending tick period in frames
    /// that `Unit::process_attrition` writes on each 32-frame refresh
    /// (`docs/ATTRITION.md`, "The cadence"). Printed on every `UNITDATA`
    /// since the first capture and parsed from item 552, when chapter four
    /// put a squad on hostile ground.
    pub attrition: Option<i64>,
    /// `UnitData::myspeed`, the output of `get_speed`'s pipeline
    /// (`docs/MOVEMENT.md`).
    pub myspeed: Option<i64>,
    /// `UnitData::o_up`: the captain this unit reports to, −1 when it is
    /// one itself — `is_captain`, which `find_leader` and `get_num_cap`
    /// both open on.
    pub o_up: Option<i64>,
    /// `UnitData::o_down`: the next figure down the squad chain, −1 at its
    /// tail. A dead figure's slot stays in the chain, re-appended at the
    /// tail by `Unit::close` (`docs/COMBAT.md` §47.2).
    pub o_down: Option<i64>,
    /// `UnitData::inside_up`: the building this unit is garrisoned in.
    pub inside_up: Option<i64>,
    /// **The hit-point record**, all three of it, written inside the
    /// `OBJECT` block at every detail level — `ObjectData::myhits`, the
    /// **squad's** whole hit points (`docs/COMBAT.md` §7.3: `update_hits`
    /// writes one number onto every figure and `take_damage` divides it on
    /// the way in); `ObjectData::damage`, the whole points this **figure**
    /// has taken; and `ObjectData::damage_frac`, the sixteenths under them
    /// (§7.2 step 4).
    ///
    /// `damage_frac` was parsed on `BUILDDATA` from item 394 and not here
    /// until item 484, which is the pair one record over: a field the dump
    /// prints on every block of every capture, and the one that decides
    /// *which frame* the next whole point lands on.
    pub myhits: Option<i64>,
    pub damage: Option<i64>,
    pub damage_frac: Option<i64>,
    /// `ObjectData::mylos` — the line of sight `Unit::update_los` last
    /// computed for this object, in tiles (`docs/VISION.md` §2). On the
    /// `OBJECT` level, beside `myhits`.
    pub mylos: Option<i64>,
    /// `ObjectData::infiltrated` and `ObjectData::visible` — the two masks
    /// `Object::update_seen` reveals *with* rather than *for*. Zero in
    /// every capture on disk; kept so the record is compared whole.
    pub infiltrated: Option<i64>,
    pub visible: Option<i64>,
    /// `ObjectData::hold_frames` (`+0x32`) — how long a slot is held past
    /// the death of the figure in it (`docs/COMBAT.md` §11, §42.3),
    /// printed on the `OBJECT` level at every detail and read by nothing
    /// until item 491.
    ///
    /// Its three writers are all on a **dead** object (`Object::die`,
    /// `Ammo::inc_time`'s bump of the *shooter*, `DeathObj::inc_time`), so
    /// what the comparison asserts is that it is **zero on every living
    /// unit-frame** — and that is the check §9.2's backwards sentence
    /// never had. `coverage`'s pin had carried it since the guard was
    /// built.
    pub hold_frames: Option<i64>,
    /// The collision block, written at every detail level
    /// (`docs/COLLISION.md`): the counter, the frame of the last one, and
    /// what was in the way.
    pub collide: Option<i64>,
    pub collide_frame: Option<i64>,
    pub collide_o: Option<i64>,
    pub collide_who: Option<i64>,
    pub collide_guy: Option<i64>,
    /// `UnitData::recharging` (`+0xae`) — the reload clock, and the gate
    /// `Unit::fight@005fd4d0:102` returns on before it ever asks whether
    /// the target is still a target. The whole record is compared on the
    /// AI headline's own block and this field was not in it until item
    /// 463, which is how a squad that keeps a dead target's order for the
    /// length of its reload read as a pathing divergence.
    pub recharging: Option<i64>,
    /// **`cavarch_o`/`cavarch_who`** (`UnitData +0xa2`/`+0xa8`) — a
    /// fire-on-the-move type's target beside its walk, −1 for none and
    /// −2 while its search waits for the thirty-two-frame phase
    /// (`sim::combat::cavarch`, `docs/AI.md` §134); a caster's target too
    /// (`docs/GOLDEN.md` §27). Printed on every `UNITDATA`.
    pub cavarch_o: Option<i64>,
    pub cavarch_who: Option<i64>,
    /// **The overkill window** (`docs/COMBAT.md` §7.1 step 2, §41) —
    /// `UnitData::damage_frame`, the sim frame of the first hit inside the
    /// current window, and `damage_o`/`damage_who`, the captain and owner
    /// of whoever struck it. All three are written at `UNITDATA`'s own
    /// indent on every unit of every block of every capture; nothing
    /// parsed them until item 485, which is why item 484's wound ladder
    /// had to read the frame of each hit off the accumulator that moved
    /// rather than off the dump's own stamp of it.
    ///
    /// A never-hit unit carries `damage_frame 0`, `damage_o -1`,
    /// `damage_who 0`.
    pub damage_frame: Option<i64>,
    pub damage_o: Option<i64>,
    pub damage_who: Option<i64>,
    /// `UnitData::safe` — the cooldown a failed 48-grid search buys.
    pub safe: Option<i64>,
    /// **`UnitData::start_dist` (`+0x130`) — the one dumped witness that a
    /// 48-grid search suspended.** `PathFinder::astar_path@00683770`'s
    /// suspend block is its **only** writer in the whole executable
    /// (grepped, item 301), so a non-zero value says the unit stopped a
    /// search short of its goal and handed it the containers, and the value
    /// is that search's start-to-goal Manhattan
    /// (`docs/PATHFINDER.md` §4.3 step 3, §18). Nothing clears it: like
    /// `collide_frame` it is a permanent stamp, so a **change** dates a
    /// suspend and a value does not.
    pub start_dist: Option<i64>,
    /// `UnitData::spell_time` — the cast clock `Unit::do_cast@005ebfe0`
    /// steps and compares against `get_job_time`, zeroed when the craft
    /// casts. Read since item 1608: an MLRS's unpack counts to 19 and casts
    /// on its twentieth frame (`docs/AI.md` §170).
    pub spell_time: Option<i64>,
    /// `UnitData +0x5c trench_angle` — the trench's facing, the unit's angle
    /// when it dug in (`cast_entrench`, `check_idle`'s marines). Read since
    /// item 3919, compared while a side holds `unit_masks & 0x2000000`.
    pub trench_angle: Option<i64>,
    /// `UnitData::mana_burn` — the craft spent and not yet recovered, which
    /// `think_hero` reads "with the mana". Read since item 3306 (Loop 3310):
    /// it stood unread while The Despot's parted on every block of run943.
    pub mana_burn: Option<i64>,
    /// `UnitData::full` (`+0xac`) — the "nobody can reach it" counter the
    /// target search divides by. Read since item 3385.
    pub full: Option<i64>,
    /// `UnitData::waiting` (`+0xad`) — `Unit::fight`'s search budget, 2
    /// added when a leader's invalid targets pass ten in a frame, one taken
    /// off a frame. Read since item 3598.
    pub waiting: Option<i64>,
    /// `UnitData::rare` (`+0x54`) — the good `calc_gather` last found, `-1`
    /// when it looked and found none (item 3306).
    pub rare: Option<i64>,
    /// `UnitData::good_obj` (`+0x94`) — the spiral index `calc_gather` found
    /// that good at, `-1` from `Unit::init` (item 3306).
    pub good_obj: Option<i64>,
    /// `UnitData::play` (`+0xb6`) — the seat whose console last sent this
    /// unit a `group`, written by `CommandPackage::process_group@0094a0c0`
    /// on each listed unit and down its `o_down` chain; `-1` from
    /// `Unit::init`. Read since item 4909 (`docs/ORDERS.md` §8.1).
    pub play: Option<i64>,
    /// `UnitData::num_queued` (`+0xa0`) — the craft a unit's own queue
    /// holds: an Aircraft Carrier's planes, ordered by `Group::action_spell`'s
    /// carrier arm and cancelled by `Unit::action_unqueue(1)`. Read since
    /// item 3960 (`docs/AI.md` §404); 0 on every unit of every dump but
    /// run1066's carrier `0/14`.
    pub num_queued: Option<i64>,
    /// `UnitData::queue_time` — that queue's clock, 100 a frame while it
    /// holds a craft and not reset by a cancel (item 3960).
    pub queue_time: Option<i64>,
    /// `ObjectData::healing` (`+0x38`) as `UnitData::log_data` prints it on
    /// the record's own level — the heal's display clock, `max(rate, ·)` on
    /// each heal and one off a frame (item 3961, `docs/AI.md` §405). The
    /// `OBJECT` level prints the same short again.
    pub healing: Option<i64>,
    /// `ObjectData::uid` — the **identity** behind the per-player `o`,
    /// written on the `OBJECT` level beside the cell chain. `o` is a slot
    /// and is handed back out: a unit that dies frees its number, and the
    /// next unit that player trains is born into it with every field of
    /// the record reset. `uid` is what tells the two apart, which is what
    /// a claim about a *permanent* stamp needs — run16's `1/9` reads
    /// `start_dist` 768 under `uid 17` and 0 under `uid 25`
    /// (`docs/PATHFINDER.md` §18.6).
    pub uid: Option<i64>,
    /// `ObjectData::down`/`down_who` and `up`/`up_who`: this object's place
    /// in its world cell's chain, on the `OBJECT` level
    /// (`docs/COLLISION.md` §3).
    pub down: Option<i64>,
    pub down_who: Option<i64>,
    pub up: Option<i64>,
    pub up_who: Option<i64>,
    /// `ObjectData::launch_frames` (`+0x41`), on the `OBJECT` level: a
    /// launcher's clock, 0 on every unit but an Aircraft Carrier holding a
    /// plane (item 5515, `docs/CLIENT_INPUT.md` §110.6).
    pub launch_frames: Option<i64>,
    /// `ObjectData::launching` (`+0x44`), printed as `SimpleArray<int>`'s
    /// `length` and `list[scan]` when the pointer is set: how many planes it
    /// holds, −1 for no array, and the first one's `o`, −1 for none.
    pub launching: Option<i64>,
    pub launching_first: Option<i64>,
}

impl UnitDump {
    /// The order the unit is executing: the **last** block logged, because
    /// `OrderList::log_data` walks the ring from the tail (§11.1).
    pub fn current_order(&self) -> Option<&OrderDump> {
        self.orders.last()
    }

    /// The order list front-first — current order first, the way
    /// `sim::Sim`'s `VecDeque` holds it. The log writes it the other way.
    pub fn orders_front_first(&self) -> impl Iterator<Item = &OrderDump> {
        self.orders.iter().rev()
    }
}

/// One building: the `Object` base as written under `BUILDDATA`/`WALLDATA`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BuildDump {
    pub flags: i64,
    pub o: i64,
    pub who: i64,
    pub pos: Pos,
    /// **The damage pair**, one block in from `BUILDDATA` under `OBJECT`,
    /// and unparsed until item 394 — `damage` is the whole hit points
    /// lost and `damage_frac` the sixteenths under them
    /// (`docs/COMBAT.md` §7.2 step 4).
    ///
    /// The pair is what dates a landing to a frame: Great Lakes' farm
    /// `0/2004` goes `0/0` → `1/10` in one block because **two** arrows
    /// land on sim-frame 9451, thirteen sixteenths apiece, and the first
    /// of them moves only the fraction (§20).
    ///
    /// The rest of the `ObjectData` half — `hold_frames`,
    /// `infiltrated`, `visible`, `launch_frames`, `inside_down`,
    /// `inside_down_who`, `near_o`, `near_who` — is written on every
    /// `BUILDDATA` record and is still unparsed, deliberately: this
    /// crate's `Building` models none of them, and `ledger.rs`'s rule is
    /// that a parsed field is a compared field. That is the next
    /// widening, and it is a modelling item rather than a parsing one.
    pub damage: Option<i64>,
    pub damage_frac: Option<i64>,
    /// `orig_type` — the `TypeIndex` the building was created as. Written at
    /// **`BUILDS=6`** and above, and the only type the dump ever carries.
    pub orig_type: Option<i64>,
    /// `max_age` — the age byte `Leader::gain_tech` step 6 rewrites on
    /// **every** building of the player the moment an age is gained, which
    /// makes it the one field of the dump that dates an age to a block
    /// (`docs/TECH.md`, "An age snaps every figure").
    pub max_age: Option<i64>,
    /// `WallData::gpiece`, the building's graphic piece, printed at
    /// `WALLDATA`'s own indent after its `OBJECT` (item 4028): the piece
    /// `GraphicPieces::get_build_gpiece@0090bce0` chose, which names the
    /// `<BUILD>` it draws (`rondata::artdata::build_piece_name`). Read by
    /// the renderer's K of M; nothing in `sim` carries it.
    pub gpiece: Option<i64>,
    /// `ObjectData::healing` (`+0x38`) as `BuildData::log_data` prints it on
    /// the record's own level (item 3961, `docs/AI.md` §405): written only
    /// by `Build::process`'s patriot repair and counted down there; 0 on
    /// every building of every dump on disk until run1545's two Barracks
    /// (item 3987, `docs/GOLDEN.md` §180).
    pub healing: Option<i64>,
    /// `ObjectData::mylos` (`+0x3c`) as the `OBJECT` level under `WALLDATA`
    /// prints it (item 3965, `docs/AI.md` §409): the byte
    /// `Wall::update_los@0063eeb0` last left there, a cache.
    pub mylos: Option<i64>,
    /// `WallData::build_masks`, whose `0x100` is "my roads want replanning"
    /// — the schedule's own field (`docs/ROADS.md` §1), written from
    /// **`BUILDS=1`**. `None` where the level did not print it.
    pub build_masks: Option<i64>,
    /// `BuildData::gather_from`, the `MiningList` — a woodcutter's or mine's
    /// resource tiles, in tiles, in the order the original keeps them.
    /// **`BUILDS=7`**, and written *flat*: `MiningList::log_data` opens no
    /// `BEGIN` of its own, so after `mtn`/`cliff` come the array's
    /// `length size increment flags` and then one `tx`/`ty` pair per entry,
    /// all at `BUILDDATA`'s own field indent. Nothing else at that level
    /// writes `tx`, so the pairs are unambiguous.
    pub gather_from: Vec<(i64, i64)>,
    /// The `MiningList`'s own header, as `ArrayBase<TCoordData>::log_data`
    /// writes it just before the pairs: `length` is the live entry count and
    /// `size` the allocation. The length is carried separately from
    /// [`BuildDump::gather_from`]`.len()` on purpose — they are the same
    /// number on a well-formed record, and a capture where they are not is a
    /// parse that has drifted rather than a game that has.
    pub mining_len: Option<i64>,
    pub mining_size: Option<i64>,
    /// `BuildData::gather`, the gather point list (item 928,
    /// `docs/GOLDEN.md` §39): `PtrLinkListAbstract<GatherPoint>::log_data`
    /// writes it last, flat at `BUILDDATA`'s indent — a second `length`
    /// after the mining list's, then per point `type` and `metric` (the
    /// node's key, 0) and a `GATHERPOINT` block of `x`, `y` and `action`.
    /// `None` below `BUILDS=7`, as the mining list is.
    pub gather_len: Option<i64>,
    /// The `GATHERPOINT` blocks in list order: `(x, y, action)`.
    pub gather: Vec<(i64, i64, i64)>,
    /// `MiningList::mtn` and `::cliff` — which mountain range or cliff the
    /// list was taken from, `−1` on a timber list. `find_gather_tcoords`
    /// writes one of them the first time it fills a metal building's list,
    /// and reads them back to know the list has been filled before.
    pub mtn: Option<i64>,
    pub cliff: Option<i64>,
    /// `BuildData::gather_down` — the head of the chain of units registered
    /// as gathering here, by object number, `−1` for none
    /// (`docs/ORDERS.md` §6.1). Written at **`BUILDS=1`**.
    pub gather_down: Option<i64>,
    /// **The construction clock**, `WallData`'s own three — the block one
    /// level in from `BUILDDATA`, beside `gpiece` and `frame_started`.
    /// `job_counter` climbs in hundredths of a frame towards
    /// `constr_time`, which `Wall::update_construct_time@0063d560` bakes
    /// from the type's `job_time × 100` and the owner's nation, wonder,
    /// rare and tech modifiers (`docs/CITIES.md` §3.2). Written from
    /// **`BUILDS=1`**, parsed and compared nowhere until item 261 — where
    /// the original's Tower read **90909** against this crate's 100000
    /// for four hundred frames.
    pub job_counter: Option<i64>,
    pub constr_time: Option<i64>,
    /// `WallData::construct_hits` — the hit points the site has been
    /// raised to, logged as `(int)construct_hits`.
    pub construct_hits: Option<i64>,
    /// `ObjectData::myhits` of a building — `BuildData::hits(1)`, the full
    /// figure `Wall::update_hits` bakes, `BUILDING_HP_UPGRADE` included
    /// (item 1497, parked 1476's hp arm).
    pub myhits: Option<i64>,
    /// `WallData::ever_seen` (`Wall +0x62`) and `ever_seen_completed`
    /// (`+0x63`) — one bit per player: who has ever had this building's
    /// footprint in **current** line of sight, and who has had it there
    /// while it was finished. `Wall::check_ever_seen@0063ce70` grows them
    /// every eighth frame, and a newly arrived foreign bit is what makes
    /// the building light its own footprint into that player's fog
    /// (`docs/VISION.md` §6.1). They sit on the `WALLDATA` block. Written
    /// from **`BUILDS=1`**; unparsed until item 322, which is how Great
    /// Lakes' 8031 stood for a day on a reveal nobody could name.
    pub ever_seen: Option<i64>,
    pub ever_seen_completed: Option<i64>,
    /// `BuildData::queued` (`+0x82`) — how many entries of the queue are
    /// live. Written from **`BUILDS=1`**; `None` below it.
    pub queued: Option<i64>,
    /// `BuildData::city` and `city_down` — the slot, **in the owner's own
    /// city array**, of the city this building belongs to (`−1` for none),
    /// and the next building down that city's member chain by object
    /// number. A city centre carries its own slot and the chain's head.
    /// Printed at every detail level at `BUILDDATA`'s own indent, and read
    /// by nothing until item 661 — where the original's Barracks and
    /// Stable joined Norwich on block 8734 and this crate's never did.
    pub city: Option<i64>,
    pub city_down: Option<i64>,
    /// `BuildData::stance` (`Build +0x7e`, `log_data:126`): the stance
    /// option a building's trainees inherit — `Build::init`'s, rewritten
    /// by `Group::action_stance`'s building arm. Unparsed until item 3962.
    pub stance: Option<i64>,
    /// The production queue, capacity slots and all —
    /// `BuildQueue::log_data`'s `queue[scan]` run under `BEGIN BUILDQUEUE`,
    /// one nine-line group per slot, `queue_size` of them. Only the first
    /// [`BuildDump::queued`] are live; the rest hold whatever the array was
    /// last left with, which is `type −1` on a queue that has never been
    /// used and `type 0` on the tail of one that has.
    pub queue: Vec<QueueItemDump>,
}

/// One `QueueItem` as the dump writes it (`docs/PRODUCTION.md`, "The queue
/// record"): the counter, the type, and the three `(good, cost)` pairs the
/// entry remembers of the six a price can have.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QueueItemDump {
    /// `type` — a `TypeIndex`, over units and techs alike.
    pub ty: i64,
    /// `job_counter`, in hundredths of a frame.
    pub job_counter: i64,
    pub cost: [i64; 3],
    pub good: [i64; 3],
}

/// One leader's level-0 fields.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LeaderDump {
    pub who: i64,
    pub tribe: i64,
    pub defeated_by: i64,
    pub gov: i64,
    pub score: i64,
    pub leader_flags: i64,
    pub leader_flags2: i64,
    /// `LeaderData::diplos` (`+0x74`, `int[8]`) — 0 war, 1 peace, 2
    /// alliance, and the diagonal is 2 (`docs/ARMY.md` §1). Every capture
    /// so far opens with the whole off-diagonal at **0**, which is what a
    /// Quick Battle is; the harness read none of it until `crate::danger`
    /// needed `do_danger`'s three arms told apart.
    pub diplos: Vec<i64>,
}

/// One slot of a leader's make list — the `MAKEOBJECT` block
/// `MakeObject::log_data@006d8aa0` prints under a `LEADERS=9` `LEADERDATA`
/// record, all ten fields in the struct's own order (`docs/AI.md` §2.6).
/// Eleven per leader; `t −1` is an empty slot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MakeObjectDump {
    pub t: i64,
    pub val: i64,
    pub escrow: i64,
    pub city: i64,
    pub up: i64,
    pub o: i64,
    pub num: i64,
    pub cat: i64,
    pub wx: i64,
    pub wy: i64,
}

impl<'a> Block<'a> {
    /// The `MAKEOBJECT` children of a `LEADERDATA` block, in slot order —
    /// eleven at `LEADERS=9`, none below it. A field the block lacks reads
    /// as zero, so a caller that needs the record whole checks the count.
    pub fn make_list(&self) -> Vec<MakeObjectDump> {
        self.kids("MAKEOBJECT")
            .map(|m| {
                let i = |k| m.int(k).unwrap_or(0);
                MakeObjectDump {
                    t: i("t"),
                    val: i("val"),
                    escrow: i("escrow"),
                    city: i("city"),
                    up: i("up"),
                    o: i("o"),
                    num: i("num"),
                    cat: i("cat"),
                    wx: i("wx"),
                    wy: i("wy"),
                }
            })
            .collect()
    }
}

/// One `CITY` record, whole — every field `CityData::log_data@004895c0`
/// writes, in the order it writes them.
///
/// The record is unconditional past its own gate: a slot is printed only
/// when `city_flags & 1` is set, and then **every** field below is written,
/// with no detail level and no per-field test. So a missing key here is a
/// hand-written sample, not a capture — which is why each parses
/// `unwrap_or(0)` rather than carrying an `Option`.
///
/// The two strings are not carried. `name` and `id` are written bare, with
/// no key, and `id` is written only when it is non-empty; a bare line is
/// not a field the block parser can address, and the name is drawn from
/// `City::generate_name`'s table rather than being sim state this crate
/// holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CityDump {
    /// `(this->x).value` / `(this->y).value` — the city point in internal
    /// units, the same scale a `SUBOBJECT`'s `x_internal` is written in.
    pub x: i64,
    pub y: i64,
    pub pop: i64,
    pub who: i64,
    /// The nation the city is assimilated to; `-1` on a slot never founded.
    pub race: i64,
    /// `docs/CITIES.md` §1.4 — the bit table.
    pub city_flags: i64,
    /// The slot number **within the owner's own city array**, which is what
    /// an `ARMYDATA`'s `city` indexes (`docs/ARMY.md` §13).
    pub city: i64,
    pub attack_stamp: i64,
    pub raid_stamp: i64,
    pub reduce_stamp: i64,
    pub capture_stamp: i64,
    pub assimilation_timer: i64,
    pub capture_strength: i64,
    /// `Array<CaravanLink>::log_data(&this->vans)`: the array header —
    /// `length`, `size`, `increment`, `flags` — and then one nested block
    /// per link, each carrying `cara` and `who`. Only the links are
    /// carried; the header's capacity is the container's, not the city's.
    pub vans: Vec<(i64, i64)>,
    /// The city building's object number, and its region.
    pub o: i64,
    pub reg: i64,
    pub scouted: i64,
    pub in_port: i64,
    pub peasant_dist: i64,
    pub trade_val: i64,
    pub free: i64,
    pub busy: i64,
    pub gatherers: i64,
    pub ocean: i64,
    pub land: i64,
    pub filled: i64,
    pub bordering: i64,
    pub ocean_filled: i64,
    pub dock_tile: i64,
    pub was_capital_flags: i64,
    pub space: [i64; 3],
    pub ter: [i64; 6],
}

/// One `CITY` block, typed.
///
/// The four container fields between `capture_strength` and `o` —
/// `length`, `size`, `increment`, `flags` — belong to the **caravan
/// array**, not to the city, which is why nothing here reads them; the
/// enclosing `CITIES` array writes its own three a level up, and a `Block`
/// keeps only the first value under a key anyway.
pub(crate) fn city_of(b: Block<'_>) -> CityDump {
    let i = |k: &str| b.int(k).unwrap_or(0);
    let arr = |k: &str| -> Vec<i64> {
        b.all(k)
            .iter()
            .map(|v| v.trim().parse().unwrap_or(0))
            .collect()
    };
    let at = |v: &[i64], n: usize| v.get(n).copied().unwrap_or(0);
    let space = arr("space[scan]");
    let ter = arr("ter[scan]");
    CityDump {
        x: i("x"),
        y: i("y"),
        pop: i("pop"),
        who: i("who"),
        race: b.int("race").unwrap_or(-1),
        city_flags: i("city_flags"),
        city: i("city"),
        attack_stamp: i("attack_stamp"),
        raid_stamp: i("raid_stamp"),
        reduce_stamp: i("reduce_stamp"),
        capture_stamp: i("capture_stamp"),
        assimilation_timer: i("assimilation_timer"),
        capture_strength: i("capture_strength"),
        vans: b
            .children()
            .filter(|c| c.get("cara").is_some())
            .map(|c| (c.int("cara").unwrap_or(-1), c.int("who").unwrap_or(-1)))
            .collect(),
        o: b.int("o").unwrap_or(-1),
        reg: b.int("reg").unwrap_or(-1),
        scouted: i("scouted"),
        in_port: i("in_port"),
        peasant_dist: i("peasant_dist"),
        trade_val: i("trade_val"),
        free: i("free"),
        busy: i("busy"),
        gatherers: i("gatherers"),
        ocean: i("ocean"),
        land: i("land"),
        filled: i("filled"),
        bordering: i("bordering"),
        ocean_filled: i("ocean_filled"),
        dock_tile: i("dock_tile"),
        was_capital_flags: i("was_capital_flags"),
        space: [at(&space, 0), at(&space, 1), at(&space, 2)],
        ter: [
            at(&ter, 0),
            at(&ter, 1),
            at(&ter, 2),
            at(&ter, 3),
            at(&ter, 4),
            at(&ter, 5),
        ],
    }
}

/// One member's row of a `GROUPDATA` record — the six parallel arrays
/// `GroupData::log_data` writes per member, in the order it writes them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GroupMemberDump {
    /// `list[i]`, the member object's number.
    pub o: i64,
    /// `off_x[i]`/`off_y[i]` — `Form::compute_dests`' slot offset,
    /// **before** the leader's heading is applied.
    pub off_x: i64,
    pub off_y: i64,
    /// `curr_x[i]`/`curr_y[i]` — the same offset after
    /// `Group::update_positions` rotates it (`docs/GROUPS.md` §6.6).
    pub curr_x: i64,
    pub curr_y: i64,
    /// `angles[i]`, the per-slot facing byte a move order packs into its
    /// top byte. Written as a **signed** char.
    pub angle: i64,
}

/// One `GROUPDATA` record, whole — the twenty scalars
/// `GroupData::log_data@0045e1d0` writes in the order it writes them, and
/// the six parallel per-member arrays after them (`docs/GROUPS.md` §1).
///
/// **`march` (`+0x4b`) is the only field of the struct the engine never
/// logs**, which is why there is no field for it here.
///
/// The pool is dumped as 512 of these — 8 leaders × 64 slots, in `id`
/// order — directly under `FULL DUMP`, and the hotkey groups separately
/// under `HOTKEYGROUPS`, where each `HOTKEYGROUPDATA` wrapper **nests** its
/// own `GROUPDATA`. [`groups`] returns the pool only.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GroupDump {
    pub id: i64,
    pub who: i64,
    pub num: i64,
    pub army: i64,
    pub ox: i64,
    pub oy: i64,
    pub o_dist: i64,
    pub o_angle: i64,
    pub buildings: i64,
    pub disband: i64,
    pub order_num: i64,
    pub priority: i64,
    pub stamp: i64,
    pub role: i64,
    pub form: i64,
    pub think_frame: i64,
    pub facing: i64,
    pub new_speed: i64,
    pub speed: i64,
    pub form_num: i64,
    pub members: Vec<GroupMemberDump>,
}

/// The twenty scalars in the order `GroupData::log_data` writes them. The
/// order is an assertion, not a convenience: a dump whose prefix differs
/// means the writer changed.
pub const GROUP_FIELDS: [&str; 20] = [
    "id",
    "who",
    "num",
    "army",
    "ox",
    "oy",
    "o_dist",
    "o_angle",
    "buildings",
    "disband",
    "order_num",
    "priority",
    "stamp",
    "role",
    "form",
    "think_frame",
    "facing",
    "new_speed",
    "speed",
    "form_num",
];

/// One cell of the `WORLD` block at `WORLD ≥ 3` — the `WData` record
/// `WData::log_data@006af7e0` prints (`docs/ORACLE.md`, "The map is a dump
/// too"). Absent fields (a lower threshold) stay at their defaults.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CellDump<'a> {
    /// The level-2 line: the terrain kind's `land_key[]` name.
    pub land: &'a str,
    pub flags: i64,
    pub goods: i64,
    /// The level-4 line: the flag words, or the "none" string.
    pub flag_words: &'a str,
    pub who: i64,
    pub who2: i64,
    pub region: i64,
    pub region2: i64,
    pub val: i64,
    pub land_sub: i64,
    pub light: i64,
    pub blocked: i64,
    pub bad: i64,
    pub solid: i64,
    pub down: i64,
    pub down_who: i64,
    pub was_seen: i64,
}

/// The cells of a `WORLD` block's field run, in the writer's order
/// (`wdata[0..size]`, row-major). The record has no `BEGIN` of its own —
/// `WData::log_data` writes flat lines — so a cell starts at each `flags`
/// key, the bare line before it is the terrain name, and the bare line
/// between `goods` and `who` is the flag words. The block's own scalars
/// (`xs`, `seed`, …) precede the first cell and are skipped; the per-tile
/// and per-fog runs after the last cell are not read here.
pub fn world_cells<'a>(fields: &[(&'a str, &'a str)]) -> Vec<CellDump<'a>> {
    let mut cells: Vec<CellDump<'a>> = Vec::new();
    let mut pending_land: &'a str = "";
    let mut after_goods = false;
    let int = |v: &str| v.trim().parse::<i64>().unwrap_or(0);
    for &(k, v) in fields {
        // A cell's `flags` follows its bare land line; the `flags` of the
        // `SimpleArray` blocks after the cells follow `increment -1`.
        if k == "flags" && !pending_land.is_empty() {
            cells.push(CellDump {
                land: pending_land,
                flags: int(v),
                ..CellDump::default()
            });
            pending_land = "";
            after_goods = false;
            continue;
        }
        let Some(cell) = cells.last_mut() else {
            // The block's scalars, before the first cell.
            if v.trim().is_empty() {
                pending_land = k;
            }
            continue;
        };
        if v.trim().is_empty() {
            if after_goods && cell.who == 0 && cell.flag_words.is_empty() && cell.region == 0 {
                cell.flag_words = k;
            } else {
                pending_land = k;
            }
            continue;
        }
        match k {
            "goods" => {
                cell.goods = int(v);
                after_goods = true;
            }
            // The level-4 line is `NO FEATURE` on a plain cell — two tokens,
            // so it parses as a key with a value.
            "NO" if after_goods && cell.flag_words.is_empty() => cell.flag_words = k,
            "who" => cell.who = int(v),
            "who2" => cell.who2 = int(v),
            "region" => cell.region = int(v),
            "region2" => cell.region2 = int(v),
            "val" => cell.val = int(v),
            "land_sub" => cell.land_sub = int(v),
            "light" => cell.light = int(v),
            "blocked" => cell.blocked = int(v),
            "bad" => cell.bad = int(v),
            "solid" => cell.solid = int(v),
            "down" => cell.down = int(v),
            "down_who" => cell.down_who = int(v),
            "was_seen" => cell.was_seen = int(v),
            _ => {}
        }
    }
    cells
}

/// The per-tile masks of a `WORLD` block — the `tdata[scan].mask` run after
/// the cells (`TData.mask`, one `ushort` a tile, `tile_xs × tile_ys` of
/// them row-major; `docs/CITIES.md` §2.3 for the bits). Empty below
/// `WORLD=5`.
pub fn world_tiles(fields: &[(&str, &str)]) -> Vec<u16> {
    fields
        .iter()
        .filter(|(k, _)| *k == "tdata[scan].mask")
        .map(|(_, v)| v.trim().parse::<u32>().unwrap_or(0) as u16)
        .collect()
}

/// The fog grid's `seen2` bytes — `WorldData +0x160`, `fog_xs × fog_ys`
/// (two per cell each way), one bit per player — which
/// `WorldData::was_seen@006b53f0` answers from (`seen2[fy × fog_xs + fx] &
/// ally_mask`). The WORLD block prints them after the tile masks as
/// `seen[scan]`/`seen2[scan]`/`seen3[scan]` triplets, one per fog cell
/// (run20, 2026-08-25: 14,400 each on a 60×60 map, 357 with each player's
/// bit at the start of the game — the initial vision).
pub fn world_fog(fields: &[(&str, &str)]) -> Vec<u8> {
    fields
        .iter()
        .filter(|(k, _)| *k == "seen2[scan]")
        .map(|(_, v)| v.trim().parse::<u32>().unwrap_or(0) as u8)
        .collect()
}

/// The fog grid's `seen3` bytes — `WorldData +0x164`, the inner disc of every
/// `DETECT` object (`World::set_seen`'s `param_4`), which
/// `UnitData::is_detected@0060a630` reads for a stealth unit. Printed as the
/// third of each cell's `seen[scan]`/`seen2[scan]`/`seen3[scan]` triplet;
/// empty below the block that prints it.
pub fn world_fog3(fields: &[(&str, &str)]) -> Vec<u8> {
    fields
        .iter()
        .filter(|(k, _)| *k == "seen3[scan]")
        .map(|(_, v)| v.trim().parse::<u32>().unwrap_or(0) as u8)
        .collect()
}

/// The danger map — `WorldData::danger[8]` (`world+0x13c`), printed by
/// `WorldData::log_data@006b6080:628` as `danger[who][scan]`, eight rows of
/// `reg_size` `int`s back to back in leader order.
///
/// `reg_size` is `reg_xs × reg_ys` and the block does not say what it is, so
/// the caller divides by eight: the whole run is `8 × reg_size` long, and a
/// 60×60 map's is 7,200. It is the one AI-visible grid a `WORLD` dump
/// carries, and nothing compared it until `crate::danger` had a writer.
pub fn world_danger(fields: &[(&str, &str)]) -> Vec<i64> {
    fields
        .iter()
        .filter(|(k, _)| *k == "danger[who][scan]")
        .filter_map(|(_, v)| v.trim().parse::<i64>().ok())
        .collect()
}

/// A named constant from the `CONSTANTS` block: scalar or array.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstantDump<'a> {
    /// The key as written, with any `[scan]`/`[scan2]` suffix removed.
    pub name: &'a str,
    /// The values in order; one for a scalar, several for an array.
    pub values: Vec<i64>,
    /// Whether the key carried an array suffix.
    pub array: bool,
}

/// One `GameLog::say_checksum@00930b30` record — the setup path's own sync
/// trace (`docs/ORACLE.md`, "The setup path's checksum trace is the RNG
/// state"). Every call site in `Game::init`, `init_rules_and_teams`,
/// `Setup::build_game`, `Map::make`, `Terrain::init` and `Leader::init`
/// prints `CHECKSUM n`, the source `FILE` and `LINE`, one checksum per
/// walked subsystem and, at `check_all_level ≥ 14` in `rise.ini`,
/// **`game_random seed`** — the sync stream's state at that point. `seed`
/// is the raw 32-bit word (the log prints it signed).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Checksum<'a> {
    pub n: i64,
    pub file: &'a str,
    pub line: i64,
    pub seed: u32,
}

/// One setup-trace record's `World` lines — `World::walk_data@006b5cf0`'s
/// parts 0..14 and then −1 (all), in the order `say_checksum` prints them
/// (`docs/MAPGEN.md` §3): `parts[5]` is the cells, `parts[2]` the start
/// arrays. Each is an Adler-32, printed signed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldChecksum<'a> {
    pub file: &'a str,
    pub line: i64,
    pub seed: u32,
    pub parts: [u32; 16],
}

/// The records among a run of fields that carry all sixteen `World` lines
/// and a seed, in order; a record with any other count is dropped.
pub fn world_checksums_in<'a>(
    fields: impl IntoIterator<Item = (&'a str, &'a str)>,
) -> Vec<WorldChecksum<'a>> {
    let mut out = Vec::new();
    let mut cur: Option<(WorldChecksum<'a>, usize)> = None;
    for (key, value) in fields {
        match key {
            "CHECKSUM" => {
                cur = Some((
                    WorldChecksum {
                        file: "",
                        line: 0,
                        seed: 0,
                        parts: [0; 16],
                    },
                    0,
                ));
            }
            "FILE" => {
                if let Some((c, _)) = &mut cur {
                    c.file = value.trim();
                }
            }
            "LINE" => {
                if let Some((c, _)) = &mut cur {
                    c.line = value.trim().parse().unwrap_or(0);
                }
            }
            "World" => {
                if let Some((c, n)) = &mut cur
                    && let Ok(v) = value.trim().parse::<i64>()
                {
                    if *n < 16 {
                        c.parts[*n] = v as u32;
                    }
                    *n += 1;
                }
            }
            "game_random" => {
                if let Some((mut c, 16)) = cur.take()
                    && let Some(s) = value.trim().strip_prefix("seed ")
                    && let Ok(seed) = s.trim().parse::<i64>()
                {
                    c.seed = seed as u32;
                    out.push(c);
                }
            }
            _ => {}
        }
    }
    out
}

/// A `%f`-printed number as exact millionths: `369.375000` → `369375000`,
/// `-2.5` → `-2500000`. Decimals beyond the sixth are dropped; anything
/// that is not a decimal number is `None`.
pub fn micro(s: &str) -> Option<i64> {
    let (neg, s) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s),
    };
    let (whole, frac) = s.split_once('.').unwrap_or((s, ""));
    if whole.is_empty() && frac.is_empty() {
        return None;
    }
    let whole: i64 = if whole.is_empty() {
        0
    } else {
        whole.parse().ok()?
    };
    let mut f: i64 = 0;
    for (i, c) in frac.chars().take(6).enumerate() {
        let d = c.to_digit(10)? as i64;
        f += d * 10i64.pow(5 - i as u32);
    }
    if frac.chars().any(|c| !c.is_ascii_digit()) {
        return None;
    }
    let v = whole * 1_000_000 + f;
    Some(if neg { -v } else { v })
}

/// The state written once, before frame 1.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Initial<'a> {
    /// `GAME INFO` → `GAMEINFO` fields, e.g. `MAP_SIZE`, `(int)seed`.
    pub game_info: Vec<(&'a str, &'a str)>,
    pub players: Vec<Vec<(&'a str, &'a str)>>,
    pub world: Vec<(&'a str, &'a str)>,
    pub cities: Vec<CityDump>,
    pub constants: Vec<ConstantDump<'a>>,
    pub units: Vec<UnitDump>,
    pub builds: Vec<BuildDump>,
    pub leaders: Vec<LeaderDump>,
    /// The setup path's checksum trace, in call order, when the run had
    /// `[Misc Logging] CHECKSUM ≥ 1` and `check_all_level ≥ 14`; otherwise
    /// the initial FULL DUMP's seed checkpoint, if present. That fallback
    /// has no personality bracket.
    pub checksums: Vec<Checksum<'a>>,
    /// The terrain's `master_land_heights` — `(4·xs + 1) × (4·ys + 1)`
    /// corner heights, row-major, each in **millionths** — the log prints
    /// the floats with six decimals, which is finer than an `f32`'s
    /// spacing at these magnitudes, so the text names the float exactly;
    /// but the floats are **not** on a ⅛ grid (run12 has 39,746 of 58,081
    /// off it, because `terraform_for_building` has averaged every
    /// footprint by the time the dump is written), so a consumer that
    /// wants the original's arithmetic must do it in `f32`, not in
    /// millionths (`docs/ROADS.md` §7, `docs/QUEUE.md`). Only a `DUMP_ALL`
    /// dump carries it (`docs/ORACLE.md`); empty otherwise.
    pub heights: Vec<i64>,
    /// The `HERDS` block's `HERD` records — only a `DUMP_ALL` dump prints
    /// them (`docs/SYNC.md` §3.2); empty otherwise.
    pub herds: Vec<HerdDump>,
    /// The `FULL DUMP` block's `GOOD` records, in the original's own
    /// `goods` order — the fish, whales, oil and rares the map generator
    /// laid down. Only an initial `FULL DUMP` prints them; empty
    /// otherwise, and a world stood up without them has no goods, so
    /// `find_good_at` answers nothing everywhere.
    pub goods: Vec<GoodDump<'a>>,
    /// The `FULL DUMP` block's `ITEM` records — the goody boxes the map
    /// generator laid down (`Item::log_data@00677190`), in the `items`
    /// order. Only an initial `FULL DUMP` prints them; empty otherwise.
    pub items: Vec<ItemDump>,
    /// The `REGIONS` block's `REGION` records, in the original's own region
    /// order. Only an `InitialDump` prints them; empty otherwise, and a
    /// world stood up without them has every region's `flags` at 0.
    pub regions: Vec<RegionDump>,
    /// `Farms::log_data`'s list, in the order `Farms::inc_time` walks it —
    /// the order the sprout draw is spent in (`docs/SYNC.md` §4.1). Only a
    /// `DUMP_ALL` dump prints it; empty otherwise.
    pub farms: Vec<FarmDump>,
    /// `GameLog::dump_mountains@0092fca0`: the map generator's placed
    /// mountains, in its own order ([`mountains_of`]). Only a `DUMP_ALL`
    /// dump prints them; empty otherwise.
    pub mountains: Vec<MountainDump>,
    /// The sync stream's word at the end of each engine frame, from the
    /// per-frame `say_checksum` records of a `DUMP_ALL` dump
    /// ([`Log::frame_seeds`]); empty otherwise.
    pub frame_seeds: Vec<(i64, u32)>,
    /// Every `(gpiece, cur_anim) → end_time` a `DUMP_ALL` dump's `GUY`
    /// blocks show, over every state it printed ([`Log::anim_lengths`]) —
    /// the animation lengths, which are art data the sim takes as an input
    /// (`docs/ANIM.md`). Empty for any other dump.
    pub anim_lengths: Vec<(i64, i64, i64)>,
    /// Per engine frame a `DUMP_ALL` dump traced, every unit's `(who, o,
    /// guys)` at the end of that frame — the clocks the harness installs
    /// beside the frame's word. Empty for any other dump.
    pub frame_guys: FrameGuys,
    /// Per engine frame, every unit whose `GUY` blocks carry a **position**
    /// — the figures' own `x`, `y` and `angle`, which a dump writes at a
    /// lower detail than the clock and which [`Initial::frame_guys`]
    /// therefore filters out.
    ///
    /// This is the oracle for the body: guy 0's is the unit's own, and a
    /// crew guy's is a second body walking its own destination
    /// (`docs/MOVEMENT.md`, "The follower's destination"). Nothing is
    /// installed from it — it is compared.
    pub frame_bodies: FrameGuys,
    /// **The one field no dump fills.** Each pasture's five animals as
    /// `Farms::add_animals` created them, borrowed from the run's own
    /// *trace* ([`crate::trace::Trace::add_animals`]) because owner 9 is in
    /// no dump block at all and the draws are spent inside
    /// `Setup::build_empire` (`docs/SYNC.md` §3.11). One `Vec` a pasture,
    /// in creation order; empty leaves the simulation's stand-in.
    pub pasture: Vec<Vec<sim::cities::farms::AnimalSeed>>,
}

/// Every unit's clocks at the end of each traced engine frame.
pub type FrameGuys = Vec<(i64, Vec<FrameUnit>)>;

/// One unit as a traced frame's dump left it: who it is, its figures'
/// clocks, and whether its order list was **empty** at that moment.
///
/// The last is what separates a unit the original had mid-walk from one that
/// has just arrived — an arrival keeps the walk animation for the frame that
/// notices it, and the difference decides whether the clock is a correction
/// or a corruption ([`crate::diff::Built::tick`]).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FrameUnit {
    pub who: i64,
    pub o: i64,
    pub guys: Vec<Guy>,
    /// `orders.is_empty()` — only meaningful at `UNITS=3`, where the list is
    /// written at all.
    pub orderless: bool,
    /// The unit's position, and the goal of a leading `MOVEORDER` if it has
    /// one — what [`crate::diff::Built::tick`] re-seats gaia's animals from.
    pub pos: Pos,
    pub goal: Option<Pos>,
}

/// One `REGION` record of the `REGIONS` block — `Regions::log_data@
/// 00681280` walks every slot, so the list is index-aligned with the
/// original's own region numbering and includes the empty ones.
///
/// Only the three fields a consumer has needed so far. `flags` is the one
/// that matters: **bit `8` is the resource-region flag**, which is
/// `Region::go_here@006810f0`'s whole first arm and so the gate on the AI
/// ever sending anyone to another island (`docs/TRANSPORT.md` §7, §9.4).
/// Nothing in the world's own cells carries it — it is the map generator's
/// (`Map::region_flags`), and this record is where it can be read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RegionDump {
    pub region: i64,
    pub flags: i64,
    pub size: i64,
}

/// One `GOOD` record of a `FULL DUMP`: the good type's **name** (the
/// record's one valueless field, `Type::get_name`), its object number and
/// its position in the original's own units.
///
/// The list is in `goods` order, which is what `WData.down_who` indexes
/// when `down` is `−2` (`Objects::init_good@00653f30`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GoodDump<'a> {
    pub name: &'a str,
    pub o: i64,
    pub x: i64,
    pub y: i64,
    /// `SubObjectData::flags` — bit 0 is "live".
    pub flags: i64,
}

/// One `ITEM` record of a `FULL DUMP` (`Item::log_data@00677190`): the
/// item's `ever_seen` (`+0x20`, a bit per leader, written by `Item::init`
/// and `World::reveal_fog` alone) and its `SubObject` base (item 3335).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemDump {
    pub o: i64,
    pub x: i64,
    pub y: i64,
    /// `SubObjectData::flags` — bit 0 is "live".
    pub flags: i64,
    pub ever_seen: i64,
}

/// One `HERD` record: the home cell, the wander centre, the animal type
/// and the flags.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HerdDump {
    pub cx: i64,
    pub cy: i64,
    pub wx: i64,
    pub wy: i64,
    pub t: i64,
    pub herd_flags: i64,
    /// `good_o` (`HerdData::log_data@0045f020:99`): the herd's good, as
    /// the goods list's slot; −1 where the record does not print it.
    pub good_o: i64,
}

/// One `FarmStruct` of `Farms`' list: the building it belongs to, whether
/// the slot is live, and the crop — `farm_type == 1` is the pasture, which
/// grows nothing and keeps five animals of owner 9 (`docs/SYNC.md` §3.6).
///
/// The list has no block of its own: `Farms::log_data` writes `who`, `o`,
/// the sixteen cells, the twenty-five corner heights and then `valid` and
/// `farm_type` as **flat fields of the enclosing dump**, so a record is
/// read as "the `who`/`o` pair that most recently preceded a `farm_type`".
/// The sixteen cells are printed **in memory order** — `FarmStruct` holds
/// `float[4][4] percent` at `+0x8` and `uchar[4][4] status` at `+0xac`, and
/// `Farms::log_data` walks them as one flat run of `percent`/`status`
/// pairs. The farmer's cell is `status[dx][dy]` (`docs/ORDERS.md` §6.5), so
/// the index here is `dx * 4 + dy`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FarmDump {
    pub who: i64,
    pub o: i64,
    pub valid: i64,
    pub farm_type: i64,
    /// `status[dx][dy]` — 0 empty, 1 growing, 2 ripe, 3 cut.
    pub status: Vec<i64>,
    /// `percent[dx][dy]`, as the count of `0.005f` adds the simulation
    /// keeps ([`sim::cities::farms::Farm::adds`]): the printed float divided by
    /// `0.005` and rounded. Six decimals over a `0.005` step leaves no
    /// ambiguity, and [`farms_of`] refuses a value that is not within a
    /// tenth of an add of an integer.
    pub adds: Vec<i64>,
    /// `float terrain_height[5][5]` at `+0x48`, in memory order — the
    /// `x` index major (`[col][row]`), so the field's corner is `[0]`. Each
    /// is a `TerrainOut::find_data_z@00866560` answer, an integer stored as
    /// a float (`Farms::add@008d8a40`, `Farms::recalc_heights@008d88a0`);
    /// [`farms_of`] refuses one that is not whole. A pasture's stay zero.
    /// `FarmsOut::draw@008d75f0` stands each stalk on them (item 4048).
    pub heights: Vec<i64>,
}

/// One frame's worth of state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Frame {
    pub n: i64,
    pub units: Vec<UnitDump>,
    pub builds: Vec<BuildDump>,
    pub leaders: Vec<LeaderDump>,
    /// The frame's `CITIES` list, whole. `CityData::log_data` is called
    /// from `Cities::log_data` at every detail level a frame block is
    /// written at, so this is populated on every capture that dumps
    /// anything per frame — which nothing compared until item 154.
    pub cities: Vec<CityDump>,
    /// The frame's `DEATH_OBJS` list — one record per death object still
    /// playing its animation (`docs/COMBAT.md` §42.1).
    ///
    /// A whole record family nobody had opened: item 485 read a
    /// `first_frame` out of the raw text by hand, and `coverage`'s pin
    /// carried all six of its keys as unread until item 491.
    pub deaths: Vec<DeathDump>,
}

/// One `DEATH_OBJS` record — `DeathObjData::log_data@008d55e0`, written at
/// `DEATHS=1` and above (`docs/COMBAT.md` §42.1).
///
/// The six keys detail 1 prints, in the order the logger writes them.
/// `cur_anim` is the whole of the record for this crate: it is
/// `dtype * 2 + 0xd + roll % 2`, so it carries both the death class
/// `do_damage` decided and the parity of the draw `Unit::close+0xcb6`
/// spent — which is how `dtype 2` stopped being a reading.
///
/// `gpiece` is the dead guy's own piece (`DeathObj::init`'s vslot
/// `+0x178`, `UnitData::get_gpiece`), compared since item 4175 against
/// `sim::combat::Figures::gpiece`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeathDump {
    pub valid: Option<i64>,
    pub first_frame: Option<i64>,
    pub cur_anim: Option<i64>,
    pub who: Option<i64>,
    pub o: Option<i64>,
    pub gpiece: Option<i64>,
}

/// One `DEATH_OBJS` block's six keys.
pub(crate) fn death_of(d: Block<'_>) -> DeathDump {
    DeathDump {
        valid: d.int("valid"),
        first_frame: d.int("first_frame"),
        cur_anim: d.int("cur_anim"),
        who: d.int("who"),
        o: d.int("o"),
        gpiece: d.int("gpiece"),
    }
}

/// Every `DEATH_OBJS` record of a frame block, in the order the original
/// walks its list.
pub(crate) fn deaths_of(b: Block<'_>) -> Vec<DeathDump> {
    b.kids("DEATH_OBJS").map(death_of).collect()
}

fn pos_of(b: Block<'_>) -> Pos {
    Pos {
        x: b.int("x_internal").unwrap_or(0),
        y: b.int("y_internal").unwrap_or(0),
        z: b.int("z_internal").unwrap_or(0),
    }
}

/// The `OBJECT` → `SUBOBJECT` base of a unit or building block.
fn object_base(b: Block<'_>) -> Option<(i64, i64, i64, Pos)> {
    let sub = b.find("SUBOBJECT")?;
    Some((
        sub.int("flags")?,
        sub.int("o")?,
        sub.int("who")?,
        pos_of(sub),
    ))
}

/// The order list of a `UNITDATA` block (§11.1).
///
/// `OrderList::log_data` writes, on the *enclosing* block, one `type` and one
/// `metric` line per order, each followed by the order's own `BEGIN <KIND>`
/// child. `Block` keeps fields and children in separate vectors, so the
/// pairing is by position: the k-th `type` belongs to the k-th `*ORDER`
/// child. Nothing else writes a bare `type` at this level — a `GUY`'s is
/// inside its own block.
fn orders_of(b: Block<'_>) -> Vec<OrderDump> {
    let ints = |k: &str| -> Vec<i64> {
        b.all(k)
            .iter()
            .filter_map(|v| v.trim().parse::<i64>().ok())
            .collect()
    };
    let types = ints("type");
    let metrics = ints("metric");
    // Every order block's name ends in "order" — but **not always in caps**:
    // `GroupMoveOrder::log_data@00485910` opens `"GroupMoveOrder"` where its
    // two bases open `"MOVEORDER"` and `"GROUPORDER"`. A case-sensitive test
    // dropped it silently, which also slid every later `type`/`metric` onto
    // the wrong body, since the pairing is positional (§11.1).
    b.children()
        .filter(|c| c.name().to_ascii_uppercase().ends_with("ORDER"))
        .enumerate()
        .map(|(i, o)| {
            // `ox/whom/uid` live on the `TARGETORDER` sub-block and `flags` on
            // `UNITORDER`, both reached depth-first; the kind's own fields are
            // on the outer block. A field shallower than the open block's
            // indent closes it, which is what puts `ox` on `TARGETORDER`
            // rather than on `UNITORDER` (§11.1's third trap).
            let target = o.find("TARGETORDER");
            let unit_order = o.find("UNITORDER");
            // The class chain is the block nesting, exactly as
            // `BUILDDATA` → `OBJECT` → `SUBOBJECT` is: an
            // `ATTACKTOORDER` writes its `MOVEORDER` base as a child, and
            // a plain `MOVEORDER` *is* the block. `find` looks at
            // children only, so the block itself has to be offered first.
            let base = |name: &str| {
                if o.name() == name {
                    Some(o)
                } else {
                    o.find(name)
                }
            };
            let mv = base("MOVEORDER");
            let atk = base("ATTACKORDER");
            let grp = base("GROUPORDER");
            let grd = base("GUARDORDER");
            let grd_int = |k: &str| grd.and_then(|g| g.int(k));
            let cst = base("CASTORDER");
            let cst_int = |k: &str| cst.and_then(|c| c.int(k));
            let agr = base("ATTACKGROUNDORDER");
            let agr_int = |k: &str| agr.and_then(|a| a.int(k));
            // The two arrays share one block, so the flat `list[scan]`
            // lines are split by the two `length`s in the order printed.
            let (patrol_x, patrol_y, waypoint) = base("PATROLORDER").map_or_else(
                || (Vec::new(), Vec::new(), None),
                |pt| {
                    let num = |k: &str| -> Vec<i64> {
                        pt.all(k)
                            .iter()
                            .filter_map(|v| v.trim().parse::<i64>().ok())
                            .collect()
                    };
                    let lens = num("length");
                    let list = num("list[scan]");
                    let nx = lens
                        .first()
                        .map_or(0, |&n| n.max(0) as usize)
                        .min(list.len());
                    (list[..nx].to_vec(), list[nx..].to_vec(), pt.int("waypoint"))
                },
            );
            let air = base("AIRORDER");
            let air_int = |k: &str| air.and_then(|a| a.int(k));
            let strafe = base("STRAFEORDER");
            let strafe_int = |k: &str| strafe.and_then(|a| a.int(k));
            let mv_int = |k: &str| mv.and_then(|m| m.int(k));
            let atk_int = |k: &str| atk.and_then(|a| a.int(k));
            let grp_int = |k: &str| grp.and_then(|g| g.int(k));
            OrderDump {
                index: types.get(i).copied().unwrap_or(-1),
                metric: metrics.get(i).copied().unwrap_or(0),
                kind: o.name().to_string(),
                flags: unit_order.and_then(|u| u.int("flags")).unwrap_or(0),
                ox: target.and_then(|t| t.int("ox")),
                whom: target.and_then(|t| t.int("whom")),
                uid: target.and_then(|t| t.int("uid")),
                tx: o.int("tx"),
                ty: o.int("ty"),
                build_type: o.int("build_type"),
                been_there: o.int("been_there"),
                goto_build: o.int("goto_build"),
                non_flat_gather: o.int("non_flat_gather"),
                dist_mod: o.int("dist_mod"),
                wait: o.int("wait"),
                x: o.find("MOVEORDER")
                    .map_or_else(|| o.int("x"), |m| m.int("x")),
                y: o.find("MOVEORDER")
                    .map_or_else(|| o.int("y"), |m| m.int("y")),
                dest: o
                    .find("MOVEORDER")
                    .map_or_else(|| o.int("dest"), |m| m.int("dest")),
                angle: mv_int("angle"),
                tolerance: mv_int("tolerance"),
                pause: mv_int("pause"),
                retry: mv_int("retry"),
                attempts: mv_int("attempts"),
                timer: mv_int("timer"),
                facing: mv_int("facing"),
                dest_x: mv_int("dest_x"),
                dest_y: mv_int("dest_y"),
                last_x: mv_int("last_x"),
                last_y: mv_int("last_y"),
                coll_x: mv_int("coll_x"),
                coll_y: mv_int("coll_y"),
                orig_x: mv_int("orig_x"),
                orig_y: mv_int("orig_y"),
                off_x: mv_int("off_x"),
                off_y: mv_int("off_y"),
                oxx: grp_int("oxx"),
                whose: grp_int("whose"),
                group_angle: grp_int("group_angle"),
                group_id: grp_int("id"),
                form_id: grp_int("form_id"),
                // `in_group` is `GroupMoveOrder`'s **own** field, past
                // both bases — so on a `GROUPATTACKTOORDER` it sits one
                // block in, on the `GroupMoveOrder` the outer block
                // wraps, and reading it off `o` returned `None` for
                // every grouped attack-move ever captured (item 237).
                in_group: base("GroupMoveOrder").and_then(|g| g.int("in_group")),
                air_oxx: air_int("oxx"),
                air_whose: air_int("whose"),
                cruising_alt: air_int("cruising_alt"),
                sharp_turn: air_int("sharp_turn"),
                air_old: air_int("old"),
                returning: air_int("returning"),
                strafe_xx: strafe_int("xx"),
                strafe_yy: strafe_int("yy"),
                mandatory: atk_int("mandatory"),
                defensive: atk_int("defensive"),
                in_range: atk_int("in_range"),
                ever_in_range: atk_int("ever_in_range"),
                new_ord: atk_int("new_ord"),
                def_x: atk_int("def_x"),
                def_y: atk_int("def_y"),
                guard_dx: grd_int("dx"),
                guard_dy: grd_int("dy"),
                guard_x: grd_int("guard_x"),
                guard_y: grd_int("guard_y"),
                guard_idle: grd_int("idle"),
                guard_retry: grd_int("retry"),
                garrison_search: base("GARRISONORDER").and_then(|g| g.int("search")),
                cast_spell: cst_int("spell"),
                cast_paid: cst_int("paid"),
                ag_att_x: agr_int("att_x"),
                ag_att_y: agr_int("att_y"),
                ag_accuracy: agr_int("accuracy"),
                ag_attack_unit: agr_int("attack_unit"),
                patrol_x,
                patrol_y,
                waypoint,
            }
        })
        .collect()
}

/// The path stack of a `UNITDATA` block: its one `STACK<TYPE>` direct child
/// (§11.1).
///
/// `STACK<TYPE>` is the template's own name, shared by every `Stack<T>`, but
/// a unit writes exactly one of them — the guys are a `PtrArray<Guy>`, whose
/// `length/size/increment` are flat lines on `UNITDATA` itself. An empty
/// stack writes its `BEGIN` and nothing under it, which reads back as no
/// `PATHDATA` children.
pub fn path_of(b: Block<'_>) -> Vec<PathDump> {
    let Some(stack) = b.kid("STACK<TYPE>") else {
        return Vec::new();
    };
    stack
        .kids("PATHDATA")
        .map(|p| PathDump {
            to: (p.int("to_x").unwrap_or(0), p.int("to_y").unwrap_or(0)),
            tolerance: p.int("tolerance").unwrap_or(0),
            flags: p.int("flags").unwrap_or(0),
        })
        .collect()
}

/// Read a record's requested scalar integers in one pass. Visiting backwards
/// leaves the first occurrence, including a malformed value, as `Block::int` does.
macro_rules! read_scalar_ints {
    ($block:ident, $out:ident, $($field:ident),+ $(,)?) => {{
        #[cfg(test)]
        if reads::active() {
            $(reads::note($block.log, $block.node, stringify!($field));)+
        }
        for (key, value) in $block.fields_raw().rev() {
            match key {
                $(stringify!($field) => $out.$field = value.trim().parse().ok(),)+
                _ => {}
            }
        }
    }};
}

fn guy_of(g: Block<'_>) -> Guy {
    let dwords = g.all("*((dword*)");
    let mut guy = Guy {
        kind: g.int("type"),
        pos: match (g.int("x"), g.int("y"), g.int("z")) {
            (Some(x), Some(y), Some(z)) => Some(Pos { x, y, z }),
            _ => None,
        },
        // `des_x`/`des_y` carry no `z`, so the third slot is the
        // figure's own — a `Pos` here is a point, not a placement.
        des: match (g.int("des_x"), g.int("des_y")) {
            (Some(x), Some(y)) => Some(Pos { x, y, z: 0 }),
            _ => None,
        },
        track: match (g.int("track_dx"), g.int("track_dy")) {
            (Some(x), Some(y)) => Some((x, y)),
            _ => None,
        },
        // `last_x`/`last_y` carry a `last_z` of their own, and it is
        // the figure's, so the third slot is filled where the record
        // has it and left at zero where it does not.
        last_pos: match (g.int("last_x"), g.int("last_y")) {
            (Some(x), Some(y)) => Some(Pos {
                x,
                y,
                z: g.int("last_z").unwrap_or(0),
            }),
            _ => None,
        },
        bank: dword_of(&dwords, "&bank)"),
        last_bank: dword_of(&dwords, "&last_bank)"),
        pitch: dword_of(&dwords, "&pitch)"),
        last_pitch: dword_of(&dwords, "&last_pitch)"),
        turret_angles: four_of(
            &g,
            [
                "turret_angles[0]",
                "turret_angles[1]",
                "turret_angles[2]",
                "turret_angles[3]",
            ],
        ),
        des_turret_angles: four_of(
            &g,
            [
                "des_turret_angles[0]",
                "des_turret_angles[1]",
                "des_turret_angles[2]",
                "des_turret_angles[3]",
            ],
        ),
        ..Guy::default()
    };
    read_scalar_ints!(
        g,
        guy,
        angle,
        cur_time,
        end_time,
        last_time,
        cur_anim,
        gpiece,
        guy_flags,
        stopped,
        guy_num,
        hold_attack,
        queued_attack,
        ox,
        whom,
        des_angle,
        last_speed,
        avg_speed,
        node_flags,
        des_node_flags
    );
    guy
}

fn unit_of(b: Block<'_>) -> Option<UnitDump> {
    let (flags, o, who, pos) = object_base(b)?;
    let orders = orders_of(b);
    let path = path_of(b);
    let guys = b.kids("GUY").map(guy_of).collect();
    // `myhits`, `damage` and `damage_frac` sit on the `OBJECT` level, one
    // in from `UNITDATA`'s own fields and one out from `SUBOBJECT`'s —
    // `the_unit_s_hit_points_are_the_object_block_s` pins that against a
    // decoy on either side, which is item 478's lesson one record over.
    let mut unit = UnitDump {
        flags,
        o,
        who,
        pos,
        guys,
        orders,
        path,
        ..UnitDump::default()
    };
    // The damage frame and attacker belong to UNITDATA, including the
    // one nested in ANIMALDATA. The OBJECT child has the hit points.
    read_scalar_ints!(
        b,
        unit,
        angle,
        group,
        form,
        form_mod,
        stance,
        orders_x,
        orders_y,
        dest_angle,
        tolerance,
        path_recursion,
        gather_down,
        idle,
        unit_masks,
        unit_masks2,
        attrition,
        myspeed,
        o_up,
        o_down,
        inside_up,
        collide,
        collide_frame,
        collide_o,
        collide_who,
        collide_guy,
        recharging,
        cavarch_o,
        cavarch_who,
        damage_frame,
        damage_o,
        damage_who,
        safe,
        start_dist,
        spell_time,
        trench_angle,
        mana_burn,
        full,
        waiting,
        rare,
        good_obj,
        num_queued,
        queue_time,
        healing,
        play
    );
    if let Some(object) = b.find("OBJECT") {
        read_scalar_ints!(
            object,
            unit,
            myhits,
            damage,
            damage_frac,
            mylos,
            infiltrated,
            visible,
            hold_frames,
            uid,
            down,
            down_who,
            up,
            up_who,
            launch_frames
        );
        unit.launching = Some(object.int("length").unwrap_or(-1));
        unit.launching_first = Some(object.int("list[scan]").unwrap_or(-1));
    }
    Some(unit)
}

fn build_of(b: Block<'_>) -> Option<BuildDump> {
    let (flags, o, who, pos) = object_base(b)?;
    let wall = b.kid("WALLDATA");
    // The mining list, pair by pair in file order. `Block` keeps fields in
    // the order they were written, so a `ty` is the partner of the `tx`
    // before it; anything else between them would mean the shape changed.
    let mut gather_from = Vec::new();
    let mut tx: Option<i64> = None;
    for (k, v) in b.fields_of(&["tx", "ty"]) {
        match k {
            "tx" => tx = v.trim().parse().ok(),
            "ty" => {
                if let (Some(x), Ok(y)) = (tx.take(), v.trim().parse()) {
                    gather_from.push((x, y));
                }
            }
            _ => {}
        }
    }
    // The `ObjectData` level, one block in from `BUILDDATA` — the same
    // place `unit_of` reads a unit's, and under `WALLDATA` here.
    let obj = b.find("OBJECT");
    Some(BuildDump {
        flags,
        o,
        who,
        pos,
        damage: obj.and_then(|o| o.int("damage")),
        damage_frac: obj.and_then(|o| o.int("damage_frac")),
        orig_type: b.int("orig_type"),
        max_age: b.int("max_age"),
        gpiece: wall.and_then(|w| w.int("gpiece")),
        healing: b.int("healing"),
        mylos: obj.and_then(|o| o.int("mylos")),
        // **`WALLDATA`'s, not `BUILDDATA`'s** (item 478). The name says
        // `WallData::build_masks` and the record writes it at the wall's
        // own indent, between `ever_seen_completed` and `helpers`; read
        // off the outer block it was `None` on every capture ever taken,
        // so the flag Great Lakes' word turned on was not merely
        // uncompared — it was never parsed. `build_masks_is_the_wall_s_field`.
        build_masks: wall.and_then(|w| w.int("build_masks")),
        gather_from,
        // `length` and `size` sit at `BUILDDATA`'s own indent, between
        // `cliff` and the first `tx`, and nothing else at that level writes
        // either name — the build queue's own count is `queue_size` and is
        // one block down.
        mining_len: b.int("length"),
        // The second `length` at this indent is the gather point list's
        // (`BuildData::log_data`'s last call); nothing else here writes one.
        gather_len: b.all("length").get(1).and_then(|v| v.trim().parse().ok()),
        gather: b
            .kids("GATHERPOINT")
            .map(|g| {
                (
                    g.int("x").unwrap_or(0),
                    g.int("y").unwrap_or(0),
                    g.int("action").unwrap_or(0),
                )
            })
            .collect(),
        mining_size: b.int("size"),
        mtn: b.int("mtn"),
        cliff: b.int("cliff"),
        gather_down: b.int("gather_down"),
        // The clock lives on the `WALLDATA` block, one level in from
        // `BUILDDATA` — `kid`, not `find`, because only the direct child
        // is the building's own.
        job_counter: wall.and_then(|w| w.int("job_counter")),
        constr_time: wall.and_then(|w| w.int("constr_time")),
        construct_hits: wall.and_then(|w| w.int("(int)construct_hits")),
        myhits: obj.and_then(|o| o.int("myhits")),
        ever_seen: wall.and_then(|w| w.int("ever_seen")),
        ever_seen_completed: wall.and_then(|w| w.int("ever_seen_completed")),
        queued: b.int("queued"),
        city: b.int("city"),
        city_down: b.int("city_down"),
        stance: b.int("stance"),
        queue: b.kid("BUILDQUEUE").map(queue_of).unwrap_or_default(),
    })
}

/// The slots of a `BUILDQUEUE` block, in file order.
///
/// `BuildQueue::log_data` writes every field of every capacity slot under
/// one key each — `queue[scan].type`, `.job_counter`, `.cost[0..2]`,
/// `.good[0..2]` — so the k-th value of each key is the k-th slot, and the
/// run length is `queue_size`. A slot the log did not reach reads as zero,
/// which is why the count is taken from the shortest run rather than
/// assumed.
fn queue_of(b: Block<'_>) -> Vec<QueueItemDump> {
    let ints = |k: &str| -> Vec<i64> {
        b.all(k)
            .iter()
            .filter_map(|v| v.trim().parse::<i64>().ok())
            .collect()
    };
    let ty = ints("queue[scan].type");
    let jc = ints("queue[scan].job_counter");
    let cost: Vec<Vec<i64>> = (0..3)
        .map(|i| ints(&format!("queue[scan].cost[{i}]")))
        .collect();
    let good: Vec<Vec<i64>> = (0..3)
        .map(|i| ints(&format!("queue[scan].good[{i}]")))
        .collect();
    let n = [ty.len(), jc.len()]
        .into_iter()
        .chain(cost.iter().map(Vec::len))
        .chain(good.iter().map(Vec::len))
        .min()
        .unwrap_or(0);
    (0..n)
        .map(|k| QueueItemDump {
            ty: ty[k],
            job_counter: jc[k],
            cost: [cost[0][k], cost[1][k], cost[2][k]],
            good: [good[0][k], good[1][k], good[2][k]],
        })
        .collect()
}

/// The group pool of one `GAME` or `FRAME` block: the 512 `GROUPDATA`
/// records **directly under `FULL DUMP`**, in file order.
///
/// The hotkey groups are deliberately excluded. They live under
/// `HOTKEYGROUPS`, one `HOTKEYGROUPDATA` wrapper each with a `GROUPDATA`
/// nested inside it, and mixing them in is what makes `priority` look like
/// it takes both values in the same array.
pub fn groups(block: Block<'_>) -> Vec<GroupDump> {
    let body = block.kid("FULL DUMP").unwrap_or(block);
    body.kids("GROUPDATA").map(group_of).collect()
}

/// `GroupsData::last_group[8]` — the one slot per player `get_open_slot`
/// never returns, and the slot `push_group` last installed into.
///
/// It is written **after** the 512 records, at `FULL DUMP`'s own field
/// indent and with no `BEGIN` of its own, so the parser's "a field belongs
/// to the innermost open block" rule hands it to the **last** `GROUPDATA`.
/// Same shape as the leaders' `leader_flags` (see this module's header);
/// re-attached here by position rather than by indentation.
pub fn last_group(block: Block<'_>) -> Vec<i64> {
    let body = block.kid("FULL DUMP").unwrap_or(block);
    let Some(last) = body.kids("GROUPDATA").last() else {
        return Vec::new();
    };
    last.all("last_group")
        .iter()
        .filter_map(|v| v.trim().parse().ok())
        .collect()
}

fn group_of(b: Block<'_>) -> GroupDump {
    let i = |k| b.int(k).unwrap_or(0);
    let col = |k: &str| -> Vec<i64> {
        b.all(k)
            .iter()
            .filter_map(|v| v.trim().parse().ok())
            .collect()
    };
    let (o, off_x, off_y) = (col("list[scan]"), col("off_x[scan]"), col("off_y[scan]"));
    let (cx, cy, ang) = (
        col("curr_x[scan]"),
        col("curr_y[scan]"),
        col("angles[scan]"),
    );
    let members = (0..o.len())
        .map(|k| GroupMemberDump {
            o: o[k],
            off_x: off_x.get(k).copied().unwrap_or_default(),
            off_y: off_y.get(k).copied().unwrap_or_default(),
            curr_x: cx.get(k).copied().unwrap_or_default(),
            curr_y: cy.get(k).copied().unwrap_or_default(),
            angle: ang.get(k).copied().unwrap_or_default(),
        })
        .collect();
    GroupDump {
        id: i("id"),
        who: i("who"),
        num: i("num"),
        army: i("army"),
        ox: i("ox"),
        oy: i("oy"),
        o_dist: i("o_dist"),
        o_angle: i("o_angle"),
        buildings: i("buildings"),
        disband: i("disband"),
        order_num: i("order_num"),
        priority: i("priority"),
        stamp: i("stamp"),
        role: i("role"),
        form: i("form"),
        think_frame: i("think_frame"),
        facing: i("facing"),
        new_speed: i("new_speed"),
        speed: i("speed"),
        form_num: i("form_num"),
        members,
    }
}

fn leader_of(b: Block<'_>) -> LeaderDump {
    let i = |k| b.int(k).unwrap_or(0);
    LeaderDump {
        who: i("who"),
        tribe: i("tribe"),
        defeated_by: i("defeated_by"),
        gov: i("gov"),
        score: i("score"),
        leader_flags: i("leader_flags"),
        leader_flags2: i("leader_flags2"),
        diplos: b
            .all("diplos[scan]")
            .iter()
            .filter_map(|v| v.trim().parse().ok())
            .collect(),
    }
}

fn constants_of<'a>(b: Block<'a>) -> Vec<ConstantDump<'a>> {
    let mut out: Vec<ConstantDump<'a>> = Vec::new();
    for (key, value) in b.fields() {
        let (name, array) = match key.find('[') {
            Some(p) => (&key[..p], true),
            None => (key, false),
        };
        let Ok(v) = value.trim().parse::<i64>() else {
            continue;
        };
        match out.last_mut() {
            Some(last) if last.name == name && array => last.values.push(v),
            _ => out.push(ConstantDump {
                name,
                values: vec![v],
                array,
            }),
        }
    }
    out
}

/// Gathers the per-subsystem records under one block — a `GAME` or a `FRAME`.
/// The object records among a block's **direct** children.
///
/// `before_frames` stops at the first `FRAME` child, which is what the
/// start-of-game state wants: every `FRAME n` is a *child* of `GAME`, and so
/// is the end-of-game `full_dump` that `GameLog::end_game` writes after the
/// last one. Reading all of `GAME`'s children therefore mixes the state at
/// frame 0 with the state at the end — 27 buildings where the game began
/// with 13, and on a long fulldump 400 "citizens" where there were 5. That
/// mis-read is invisible in a position diff (the extra units are never
/// matched to a logged one) and showed up only in the order diff, as ten
/// starting citizens whose derived order was `None` because the duplicate
/// links took the assignment.
pub(crate) fn records(
    b: Block<'_>,
    before_frames: bool,
) -> (Vec<UnitDump>, Vec<BuildDump>, Vec<LeaderDump>) {
    let stop = if before_frames {
        b.children()
            .position(|c| c.name().starts_with("FRAME"))
            .unwrap_or(b.children().len())
    } else {
        b.children().len()
    };
    records_range(b, 0, stop)
}

/// [`records`] over a chosen slice of a block's children, which is what the
/// end-of-game state needs: `GameLog::end_game`'s dump is written at
/// `FRAME`'s own indent *after* the last frame, so it is a run of `GAME`'s
/// trailing children rather than a block of its own ([`Log::final_state`]).
pub(crate) fn records_range(
    b: Block<'_>,
    start: usize,
    stop: usize,
) -> (Vec<UnitDump>, Vec<BuildDump>, Vec<LeaderDump>) {
    // A `DUMP_ALL` dump nests each state under a `FULL DUMP` block — the
    // start-of-game state under the first of `GAME`'s two (the second is
    // `begin_frame(0)`'s, the same state), and engine frame `n − 1`'s end
    // under `FRAME n`'s one (`docs/SYNC.md` §1; `frame_seeds` reads the
    // same block) — so the object lists are that block's children and the
    // `leader_flags` run is on its fields. Any other dump writes them on
    // `GAME` and `FRAME` directly.
    let slice = || b.children().head(stop).tail(start);
    // The `leader_flags` pairs are the *parent's* flat fields, in document
    // order over the whole block, so a slice that starts past some
    // `LEADERDATA` children has to index the run from there — otherwise the
    // end-of-game leaders take the start dump's flags. A `FULL DUMP` body
    // carries its own run and starts at nought.
    let mut flag_skip = b
        .children()
        .head(start)
        .filter(|c| c.name() == "LEADERDATA")
        .count();
    // `find` consumes the iterator it is called on, so the `None` arm takes
    // a **fresh** slice — reusing the exhausted one hands every caller an
    // empty dump, which is what the first draft of this did.
    let (b, kids): (Block<'_>, Children<'_>) = match slice().find(|c| c.name() == "FULL DUMP") {
        Some(dump) => {
            flag_skip = 0;
            (dump, dump.children())
        }
        None => (b, slice()),
    };
    // Gaia's animals are written as `ANIMALDATA` → `UNITDATA` (the
    // `AnimalData::log_data` wrapper adds `ox`, `whom`, `aid` after the
    // unit), in the leader-8 run after every player's units.
    let units = unit_blocks(kids).filter_map(unit_of).collect();
    let builds = kids
        .filter(|c| c.name() == "BUILDDATA")
        .filter_map(build_of)
        .collect();
    let mut leaders: Vec<LeaderDump> = kids
        .filter(|c| c.name() == "LEADERDATA")
        .map(leader_of)
        .collect();
    // `Leaders::log_data` writes each leader's `leader_flags` pair **before**
    // its `BEGIN LEADERDATA` — the first pair in a dump precedes the first
    // block, and the last block has none after it. The trailing-run rule
    // therefore hands each block the *next* leader's flags (off by one), and
    // the parse comment's LEADERDATA example had the direction backwards.
    // The parent block accumulates every pair in document order (the
    // both-candidates rule), so the correct assignment is a zip by index.
    let run = |key: &str| -> Vec<i64> {
        b.fields()
            .filter(|(k, _)| *k == key)
            .filter_map(|(_, v)| v.trim().parse().ok())
            .collect()
    };
    let (flags, flags2) = (run("leader_flags"), run("leader_flags2"));
    for (i, l) in leaders.iter_mut().enumerate() {
        if let Some(&f) = flags.get(i + flag_skip) {
            l.leader_flags = f;
        }
        if let Some(&f) = flags2.get(i + flag_skip) {
            l.leader_flags2 = f;
        }
    }
    (units, builds, leaders)
}

// Keep the record ordering shared: direct units first, then animal wrappers.
fn unit_blocks(kids: Children<'_>) -> impl Iterator<Item = Block<'_>> {
    kids.filter(|c| c.name() == "UNITDATA").chain(
        kids.filter(|c| c.name() == "ANIMALDATA")
            .filter_map(|a| a.kid("UNITDATA")),
    )
}

pub(crate) fn observation_rows(b: Block<'_>, collect_bodies: bool) -> Vec<FrameUnit> {
    let body = b.kid("FULL DUMP").unwrap_or(b);
    unit_blocks(body.children())
        .filter(|u| {
            // Match Guy::has_clock using the same integer field accessor as
            // unit_of. Retain the whole unit (including unclocked figures)
            // when any figure carries a clock.
            collect_bodies
                || u.kids("GUY").any(|g| {
                    g.int("cur_time").is_some()
                        && g.int("end_time").is_some()
                        && g.int("cur_anim").is_some()
                })
        })
        .filter_map(unit_of)
        .map(|u| {
            let goal = u.orders_front_first().next().and_then(|o| {
                Some(Pos {
                    x: o.x?,
                    y: o.y?,
                    z: 0,
                })
            });
            FrameUnit {
                who: u.who,
                o: u.o,
                orderless: u.orders.is_empty(),
                pos: u.pos,
                goal,
                guys: u.guys,
            }
        })
        .collect()
}

/// One placed mountain: `MountainsData::mountain_loc_wcoords_x`/`_y[i]`,
/// which despite the name are **cells**, and `mountain_types[i]`, the
/// template index (`docs/FORMATS.md`, "The mountain templates").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MountainDump {
    pub x: i64,
    pub y: i64,
    pub t: i64,
}

/// `GameLog::dump_mountains@0092fca0`'s four arrays off the enclosing
/// block's flat fields: `SimpleArray<WCoord>::log_data` twice (the cells'
/// x and y), `Array<Vector<float>>::log_data` (the same locations in
/// world units, `x`/`y`/`z` per entry) and `SimpleArray<int>::log_data`
/// (the template indices). Each opens `length`, `size`, `increment`,
/// `flags`, and the plain arrays print their entries as `list[scan]`.
///
/// Nothing names the block, so the four are found by their shape and
/// taken only when they cross-check: the same length throughout, and the
/// float locations exactly `768 ×` the cells. `dump_all` writes them
/// after the tribes and before the constants.
pub(crate) fn mountains_of(b: Block<'_>) -> Vec<MountainDump> {
    let f = b.fields();
    let int = |i: usize, key: &str| -> Option<i64> {
        let (k, v) = f.get(i)?;
        (k == key).then(|| v.trim().parse().ok())?
    };
    let float = |i: usize, key: &str| -> Option<i64> {
        let (k, v) = f.get(i)?;
        let (whole, frac) = v.trim().split_once('.').unwrap_or((v.trim(), "0"));
        (k == key && frac.bytes().all(|c| c == b'0')).then(|| whole.parse().ok())?
    };
    // One array's header at `i`: its length, and where its entries start.
    let header = |i: usize| -> Option<(usize, usize)> {
        let n = usize::try_from(int(i, "length")?).ok()?;
        int(i + 1, "size")?;
        int(i + 2, "increment")?;
        int(i + 3, "flags")?;
        Some((n, i + 4))
    };
    let list = |i: usize| -> Option<(Vec<i64>, usize)> {
        let (n, at) = header(i)?;
        let v = (0..n)
            .map(|k| int(at + k, "list[scan]"))
            .collect::<Option<Vec<_>>>()?;
        Some((v, at + n))
    };
    for i in 0..f.len() {
        if f.get(i).map(|(k, _)| k) != Some("length") {
            continue;
        }
        let found = (|| {
            let (xs, j) = list(i)?;
            let (ys, j) = list(j)?;
            let (n, at) = header(j)?;
            let (ts, _) = list(at + 3 * n)?;
            if xs.is_empty() || [ys.len(), n, ts.len()].iter().any(|&m| m != xs.len()) {
                return None;
            }
            for k in 0..n {
                let (wx, wy) = (float(at + 3 * k, "x")?, float(at + 3 * k + 1, "y")?);
                if wx != xs[k] * 768 || wy != ys[k] * 768 {
                    return None;
                }
            }
            Some(
                (0..n)
                    .map(|k| MountainDump {
                        x: xs[k],
                        y: ys[k],
                        t: ts[k],
                    })
                    .collect(),
            )
        })();
        if let Some(m) = found {
            return m;
        }
    }
    Vec::new()
}

/// `Farms::log_data`'s list off the enclosing block's flat fields: one
/// record per `farm_type`, taking the `valid` immediately before it and the
/// nearest `who`/`o` pair before that. Every other `who`/`o` on the block
/// (the leaders' run, the ambience) is left alone because none of them is
/// followed by a `farm_type` without an intervening pair.
pub(crate) fn farms_of(b: Block<'_>) -> Vec<FarmDump> {
    let int = |v: &str| v.trim().parse::<i64>().ok();
    let mut out = Vec::new();
    let (mut who, mut o, mut valid) = (None, None, None);
    let (mut status, mut adds): (Vec<i64>, Vec<i64>) = (Vec::new(), Vec::new());
    let mut heights: Vec<i64> = Vec::new();
    for (k, v) in b.fields() {
        match k {
            "who" => who = int(v),
            "o" => o = int(v),
            "valid" => valid = int(v),
            "status[scan][scan2]" => status.push(int(v).unwrap_or(0)),
            "percent[scan][scan2]" => {
                // The float is a count of `0.005f` adds; six decimals over
                // a five-thousandth step names the count exactly.
                let p: f64 = v.trim().parse().unwrap_or(0.0);
                let n = (p / 0.005).round();
                assert!(
                    (p / 0.005 - n).abs() < 0.1,
                    "a farm cell's percent is not a whole number of 0.005f adds: {v}"
                );
                adds.push(n as i64);
            }
            "terrain_height[scan][scan2]" => {
                // A `find_data_z` answer: an integer the float holds exactly.
                let h: f64 = v.trim().parse().unwrap_or(0.0);
                assert!(h.fract() == 0.0, "a farm's corner height is not whole: {v}");
                heights.push(h as i64);
            }
            "farm_type" => {
                if let (Some(w), Some(oo)) = (who, o) {
                    out.push(FarmDump {
                        who: w,
                        o: oo,
                        valid: valid.unwrap_or(0),
                        farm_type: int(v).unwrap_or(0),
                        status: std::mem::take(&mut status),
                        adds: std::mem::take(&mut adds),
                        heights: std::mem::take(&mut heights),
                    });
                }
                // Each record carries its own pair; a `farm_type` with no
                // fresh one is the list's trailing slot, not a farm.
                who = None;
                o = None;
                valid = None;
                status.clear();
                adds.clear();
                heights.clear();
            }
            _ => {}
        }
    }
    out
}

impl<'a> Log<'a> {
    /// The start-of-game state, from `GAME INFO` and the body of `GAME`
    /// before the first frame.
    pub fn initial(&'a self) -> Option<Initial<'a>> {
        self.initial_with_bodies(true)
    }

    /// Replay setup keeps all seeding and animation inputs, but not the
    /// figure-position audit series. `build_sim` does not consume that series;
    /// audits must continue to use `initial`.
    pub(crate) fn replay_initial(&'a self) -> Option<Initial<'a>> {
        self.initial_with_bodies(false)
    }

    fn initial_with_bodies(&'a self, collect_bodies: bool) -> Option<Initial<'a>> {
        let game = self.game()?;
        let mut init = Initial::default();
        if let Some(gi) = self.root("GAME INFO").and_then(|g| g.kid("GAMEINFO")) {
            init.game_info = gi.fields().to_vec();
            init.players = gi.kids("PLAYER").map(|p| p.fields().to_vec()).collect();
        }
        // A `DUMP_ALL` dump writes the start-of-game state under `GAME`'s
        // first `FULL DUMP` rather than on `GAME` itself (`records` takes the
        // object lists from the same place). Its `WorldData::log_data` runs
        // at the override detail, so the cells and tiles are there whatever
        // `[Start Game] WORLD` said — run20 is read this way.
        //
        // **Only a `FULL DUMP` ahead of the first frame is the start's**
        // (item 3901). An `@dumpall` line writes the next frame's opening
        // dump as a `FULL DUMP` at `FRAME`'s own indent, a child of `GAME`
        // after the frames begin; run1504's first was frame 620's, and its
        // `WORLD` — the Fort's claim, every cell's fog — stood in for the
        // start's until frame 0's scouts and farms drew from it. A dump whose
        // `GAME` carries its own start `WORLD` before the frames reads that;
        // one with neither keeps the old reach.
        let pre: Vec<_> = game
            .children()
            .take_while(|b| !b.name().starts_with("FRAME"))
            .collect();
        let body = pre
            .iter()
            .find(|b| b.name() == "FULL DUMP")
            .copied()
            .or_else(|| pre.iter().any(|b| b.name() == "WORLD").then_some(game))
            .or_else(|| game.kid("FULL DUMP"))
            .unwrap_or(game);
        if let Some(w) = body.kid("WORLD") {
            init.world = w.fields().to_vec();
        }
        if let Some(c) = body.kid("CITIES") {
            init.cities = c.kids("CITY").map(city_of).collect();
        }
        if let Some(k) = body.kid("CONSTANTS") {
            init.constants = constants_of(k);
        }
        let (units, builds, leaders) = records(game, true);
        init.units = units;
        init.builds = builds;
        init.leaders = leaders;
        init.checksums = self.checksums();
        // A full initial dump carries its own sync seed even when Misc
        // Logging CHECKSUM was off (run595/597). It is the same setup
        // checkpoint, sufficient for matching a sibling's clocks, but it
        // supplies no earlier personality-roll bracket. Never substitute a
        // later frame's dump, or replace an available setup-path trace.
        if init.checksums.is_empty()
            && let Some(start) = game
                .children()
                .take_while(|b| !b.name().starts_with("FRAME"))
                .find(|b| b.name() == "FULL DUMP")
        {
            init.checksums = checksums_in(start.fields()).into_iter().take(1).collect();
        }
        // **The start-of-game state is read from the start of the game.**
        // These four used to be whole-log searches, which on a capture with
        // no `DUMP_ALL` head walked every frame to answer `None` — and
        // where one *did* answer, it answered with a mid-game block's
        // regions or heights as though they were the opening state. The
        // head is `GAME`'s children before its first `FRAME`, which is what
        // `records(game, true)` already takes.
        let kids = game.children();
        let head = kids.head(
            kids.clone()
                .position(|c| c.name().starts_with("FRAME"))
                .unwrap_or(kids.len()),
        );
        let at_head = |name: &str| head.into_iter().find_map(|c| find_here(c, name));
        init.heights = head.into_iter().find_map(heights_in).unwrap_or_default();
        if let Some(r) = at_head("REGIONS") {
            init.regions = r
                .kids("REGION")
                .map(|b| RegionDump {
                    region: b.int("region").unwrap_or(-1),
                    flags: b.int("flags").unwrap_or(0),
                    size: b.int("size").unwrap_or(0),
                })
                .collect();
        }
        if let Some(h) = at_head("HERDS") {
            init.herds = h
                .kids("HERD")
                .map(|b| HerdDump {
                    cx: b.int("cx").unwrap_or(0),
                    cy: b.int("cy").unwrap_or(0),
                    wx: b.int("wx").unwrap_or(0),
                    wy: b.int("wy").unwrap_or(0),
                    t: b.int("t").unwrap_or(0),
                    herd_flags: b.int("herd_flags").unwrap_or(0),
                    good_o: b.int("good_o").unwrap_or(-1),
                })
                .collect();
        }
        // `Good::log_data@0066e610` writes the type's name as a bare line
        // and then the `SubObject` base, so the name is the record's one
        // field with no value.
        if let Some(d) = at_head("FULL DUMP") {
            init.goods = d
                .kids("GOOD")
                .map(|b| {
                    let sub = b.kid("SUBOBJECT");
                    GoodDump {
                        name: b
                            .fields()
                            .find(|(_, v)| v.is_empty())
                            .map_or("", |(k, _)| k),
                        o: sub.and_then(|s| s.int("o")).unwrap_or(-1),
                        x: sub.and_then(|s| s.int("x_internal")).unwrap_or(0),
                        y: sub.and_then(|s| s.int("y_internal")).unwrap_or(0),
                        flags: sub.and_then(|s| s.int("flags")).unwrap_or(0),
                    }
                })
                .collect();
            init.items = d
                .kids("ITEM")
                .map(|b| {
                    let sub = b.kid("SUBOBJECT");
                    ItemDump {
                        o: sub.and_then(|s| s.int("o")).unwrap_or(-1),
                        x: sub.and_then(|s| s.int("x_internal")).unwrap_or(0),
                        y: sub.and_then(|s| s.int("y_internal")).unwrap_or(0),
                        flags: sub.and_then(|s| s.int("flags")).unwrap_or(0),
                        ever_seen: b.int("ever_seen").unwrap_or(0),
                    }
                })
                .collect();
        }
        init.farms = farms_of(body);
        if body.name() == "FULL DUMP" {
            init.mountains = mountains_of(body);
        }
        // **One walk of the frames, four products** — the seeds, the
        // animation lengths, the clocks the harness installs, and the
        // figures' own positions, which it compares. The two figure filters
        // are different (a dump can print a `GUY` block's position without
        // its clock), and since item 260 the walk *re-reads* the capture
        // rather than crossing an arena that is already built, so doing it
        // four times over is four parses of a 790 MB file rather than four
        // pointer chases.
        self.append_observations(&mut init, collect_bodies);
        Some(init)
    }

    /// Append owned observation products; none borrow the chunk being scanned.
    pub(crate) fn append_observations(&self, init: &mut Initial<'_>, collect_bodies: bool) {
        for r in self.roots() {
            if Some(r.node) == self.game_node() {
                continue;
            }
            anims_in(r, &mut init.anim_lengths);
        }
        self.scan_children(|b| {
            anims_in(b, &mut init.anim_lengths);
            let Some(n) = frame_number(b) else {
                return true;
            };
            if let Some(dump) = b.kid("FULL DUMP")
                && let Some(c) = checksums_in(dump.fields()).first()
            {
                init.frame_seeds.push((n - 1, c.seed));
            }
            let rows = observation_rows(b, collect_bodies);
            if !collect_bodies {
                let clocked: Vec<FrameUnit> = rows
                    .into_iter()
                    .filter(|u| u.guys.iter().any(Guy::has_clock))
                    .collect();
                if !clocked.is_empty() {
                    init.frame_guys.push((n - 1, clocked));
                }
                return true;
            }
            let clocked: Vec<FrameUnit> = rows
                .iter()
                .filter(|u| u.guys.iter().any(Guy::has_clock))
                .cloned()
                .collect();
            if !clocked.is_empty() {
                init.frame_guys.push((n - 1, clocked));
            }
            let bodied: Vec<FrameUnit> = rows
                .into_iter()
                .filter(|u| u.guys.iter().any(|g| g.pos.is_some()))
                .collect();
            if !bodied.is_empty() {
                init.frame_bodies.push((n - 1, bodied));
            }
            true
        });
        init.anim_lengths.sort_unstable();
        init.anim_lengths.dedup();
    }

    /// Every `(gpiece, cur_anim, end_time)` the dump's `GUY` blocks show,
    /// with `end_time > 0`, deduplicated and sorted — every state the dump
    /// printed, the frames included. A `DUMP_ALL` dump only; the lengths
    /// are the animation packets' frame counts (`docs/ANIM.md` §3).
    pub fn anim_lengths(&'a self) -> Vec<(i64, i64, i64)> {
        let walk = anims_in;
        let mut out = Vec::new();
        let game = self.game_node();
        for r in self.roots() {
            if Some(r.node) == game {
                continue;
            }
            walk(r, &mut out);
        }
        self.scan_children(|b| {
            walk(b, &mut out);
            true
        });
        out.sort_unstable();
        out.dedup();
        out
    }

    /// Every frame's typed state, in order.
    /// The state `GameLog::end_game` writes on the way out, as a [`Frame`]
    /// labelled with the run's last frame.
    ///
    /// **Every capture that quits has one, and nothing had ever read it.**
    /// `!quit` leaves the last `FRAME n` blocks empty and the shutdown dump
    /// lands *after* them at `FRAME`'s own indent — a run of `GAME`'s
    /// trailing children, which the frame walk cannot reach and
    /// [`Self::dumps`] catches only when it is wrapped in a `FULL DUMP`
    /// (the `DUMP_ALL` shape). On an ordinary windowed capture it is not,
    /// so the whole map's positions at the quit frame sat unparsed: run82's
    /// **6946** is seventeen frames past the last block anyone had read of
    /// East Indies, and inside the band item 241 was booked to buy.
    ///
    /// `None` when the trailing run holds no object record — which is every
    /// `DUMP_ALL` capture (theirs is a `FULL DUMP`, and [`Self::dumps`]
    /// already has it) and every log that was killed rather than quit.
    pub fn final_state(&'a self) -> Option<Frame> {
        let game = self.game()?;
        let kids = game.children();
        let last = kids
            .enumerate()
            .filter(|(_, c)| c.name().starts_with("FRAME "))
            .last()?;
        let n: i64 = last.1.name().strip_prefix("FRAME ")?.trim().parse().ok()?;
        let start = last.0 + 1;
        if start >= kids.len() {
            return None;
        }
        let (units, builds, leaders) = records_range(game, start, kids.len());
        if units.is_empty() && builds.is_empty() && leaders.is_empty() {
            return None;
        }
        let cities = kids
            .tail(start)
            .find(|c| c.name() == "CITIES")
            .map(|c| c.kids("CITY").map(city_of).collect())
            .unwrap_or_default();
        Some(Frame {
            n,
            units,
            builds,
            leaders,
            cities,
            deaths: kids
                .tail(start)
                .filter(|c| c.name() == "DEATH_OBJS")
                .map(death_of)
                .collect(),
        })
    }

    /// Decode ordinary frames in source order, retaining only the current frame
    /// unless the visitor keeps it. The limit counts records, not frame labels.
    /// A zero limit does not scan children; reaching the limit stops before the
    /// next child is decoded. This does not change `initial`'s whole-log scan.
    pub fn visit_frame_states(&self, limit: Option<usize>, mut visit: impl FnMut(Frame)) {
        let mut remaining = limit.unwrap_or(usize::MAX);
        if remaining == 0 {
            return;
        }
        self.scan_children(|b| {
            if let Some(n) = frame_number(b) {
                let (units, builds, leaders) = records(b, false);
                let cities = b
                    .find("CITIES")
                    .map(|c| c.kids("CITY").map(city_of).collect())
                    .unwrap_or_default();
                visit(Frame {
                    n,
                    units,
                    builds,
                    leaders,
                    cities,
                    deaths: deaths_of(b),
                });
                remaining -= 1;
            }
            remaining != 0
        });
    }

    /// Every frame's typed state, in order. Use `visit_frame_states` for a
    /// bounded consumer rather than retaining the entire decoded sequence.
    pub fn frame_states(&'a self) -> Vec<Frame> {
        let mut out = Vec::new();
        self.visit_frame_states(None, |frame| out.push(frame));
        out
    }
}

impl fmt::Display for Pos {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "({}, {}, {})", self.x, self.y, self.z)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_reads_keep_first_values_and_record_the_requested_names() {
        let log = Log::parse_eager(
            "BEGIN UNITDATA\n damage_frame bad\n damage_frame 12\n angle 3\n angle 9\n extra 5\n",
        );
        let block = log.roots().next().unwrap();
        reads::start();
        let expected = (
            block.int("damage_frame"),
            block.int("angle"),
            block.int("healing"),
        );
        let expected_reads = reads::stop();
        reads::start();
        let mut unit = UnitDump::default();
        read_scalar_ints!(block, unit, damage_frame, angle, healing);
        let actual_reads = reads::stop();
        assert_eq!(expected, (None, Some(3), None));
        assert_eq!((unit.damage_frame, unit.angle, unit.healing), expected);
        assert_eq!(actual_reads, expected_reads);
    }

    #[test]
    fn figure_angles_keep_the_first_valid_tag_and_require_all_four_slots() {
        let log = Log::parse_eager(concat!(
            "BEGIN GUY\n *((dword*) &bank) bad\n *((dword*) &pitch) 42\n ",
            "*((dword*) &bank) 9\n *((dword*) &bank) 12\n ",
            "turret_angles[0] 7\n turret_angles[2] 8\n",
        ));
        let block = log.roots().next().unwrap();
        reads::start();
        let guy = guy_of(block);
        let seen = reads::stop();
        assert_eq!(
            (guy.bank, guy.pitch, guy.last_pitch),
            (Some(9), Some(42), None)
        );
        assert_eq!(guy.turret_angles, None);
        let names = &seen[&block.read_key()];
        assert!(names.contains("turret_angles[1]"));
        assert!(!names.contains("turret_angles[2]"));
    }

    #[test]
    fn indexed_fields_keep_file_order_and_record_only_requested_names() {
        let log =
            Log::parse_eager("BEGIN LEADERDATA\n flags bad\n other skipped\n flags 42\n empty\n");
        let block = log.roots().next().unwrap();
        reads::start();
        let expected = (
            block.get("flags"),
            block.all("flags"),
            block.get("empty"),
            block.get("absent"),
        );
        let noted = reads::stop();
        reads::start();
        let fields = block.indexed_fields();
        let actual = (
            fields.get("flags"),
            fields.all("flags").to_vec(),
            fields.get("empty"),
            fields.get("absent"),
        );
        let indexed = reads::stop();
        assert_eq!(expected, (Some("bad"), vec!["bad", "42"], Some(""), None));
        assert_eq!(actual, expected);
        assert_eq!(indexed, noted);
        assert!(!indexed[&block.read_key()].contains("other"));
    }

    #[test]
    fn selected_clock_rows_match_complete_records() {
        let unit = |id, clock: &str| {
            format!(
                "BEGIN UNITDATA\n BEGIN SUBOBJECT\n  flags 1\n  o {id}\n  who 0\n BEGIN GUY\n  x 1\n  y 2\n  z 3\n{clock} BEGIN GUY\n  type 99\n"
            )
        };
        let indent = |text: &str| text.lines().map(|l| format!(" {l}\n")).collect::<String>();
        let valid = "  cur_time 0\n  end_time 0\n  cur_anim 0\n";
        let body = format!(
            "{}{}{}{}{}",
            indent(&unit(1, "")),
            indent(&unit(2, valid)),
            indent(&unit(3, "  cur_time bad\n  end_time 1\n  cur_anim 2\n")),
            indent(&unit(4, "  cur_time 1\n  end_time 2\n")),
            format_args!(" BEGIN ANIMALDATA\n{}", indent(&indent(&unit(5, valid))))
        );
        for nested in [false, true] {
            let text = if nested {
                format!("BEGIN FRAME 7\n BEGIN FULL DUMP\n{}", indent(&body))
            } else {
                format!("BEGIN FRAME 7\n{body}")
            };
            let log = Log::parse(&text);
            let frame = log.roots().next().unwrap();
            let expected: Vec<_> = records(frame, false)
                .0
                .into_iter()
                .filter(|u| u.guys.iter().any(Guy::has_clock))
                .map(|u| FrameUnit {
                    who: u.who,
                    o: u.o,
                    orderless: true,
                    pos: u.pos,
                    goal: None,
                    guys: u.guys,
                })
                .collect();
            let actual = observation_rows(frame, false);
            assert_eq!(actual, expected);
            assert_eq!(actual.iter().map(|u| u.o).collect::<Vec<_>>(), [2, 5]);
            assert!(actual.iter().all(|u| u.guys.len() == 2));
            assert_eq!(observation_rows(frame, true).len(), 5);
        }
    }

    #[test]
    fn replay_initial_preserves_every_correction_input() {
        let Some(path) = crate::testenv::dump("gamelog-run13-window-95-105.txt") else {
            return;
        };
        let text = crate::capture::read_string(path).unwrap();
        let log = Log::parse(&text);
        let mut full = log.initial().unwrap();
        assert!(!full.frame_seeds.is_empty());
        assert!(!full.frame_guys.is_empty());
        assert!(!full.frame_bodies.is_empty());
        full.frame_bodies.clear();
        assert_eq!(log.replay_initial().unwrap(), full);
    }

    #[test]
    fn frame_visitor_matches_direct_blocks_and_limits_by_record() {
        let text = "BEGIN GAME\n BEGIN FRAME 9\n  BEGIN FULL DUMP\n   BEGIN CITIES\n    BEGIN CITY\n     who 1\n     o 2000\n BEGIN FRAME 9\n BEGIN FRAME 12\n  BEGIN CITIES\n   BEGIN CITY\n    who 0\n    o 2001\n";
        let reference = Log::parse(text);
        let expected: Vec<_> = reference
            .frames()
            .into_iter()
            .map(|(n, b)| {
                let (units, builds, leaders) = records(b, false);
                let cities = b
                    .find("CITIES")
                    .map(|c| c.kids("CITY").map(city_of).collect())
                    .unwrap_or_default();
                Frame {
                    n,
                    units,
                    builds,
                    leaders,
                    cities,
                    deaths: deaths_of(b),
                }
            })
            .collect();
        assert_eq!(
            expected.iter().map(|f| f.n).collect::<Vec<_>>(),
            vec![9, 9, 12]
        );
        for limit in [0, 1, 2, 3, 8] {
            let log = Log::parse(text);
            let mut actual = Vec::new();
            log.visit_frame_states(Some(limit), |f| actual.push(f));
            assert_eq!(actual, expected[..limit.min(expected.len())]);
        }
        let log = Log::parse(text);
        assert_eq!(log.frame_states(), expected);
        Log::parse("BEGIN GAME\n").visit_frame_states(None, |_| panic!("invented a frame"));
    }

    // Every snippet below is the shape of real lines from this install's
    // logs, trimmed; see the module note for where they come from.
    const SAMPLE: &str = "\
play2, team 0 8
init_teams: on_team 0
BEGIN GAME INFO
 RUN COUNT 0
 Player
 WHO =  0
 BEGIN GAMEINFO
  (int) version 111935788
  MAP_SIZE 2
  (int)seed 12345
  BEGIN PLAYER
   flags 7
   tribe 11
   who 0
   Player
  BEGIN PLAYER
   flags 1
   tribe 2
   who 1
   Emperor Huayna Capac
BEGIN GAME
 BEGIN COMMANDMANAGER
 BEGIN WORLD
  seed 7236
  xs 60
  ys 60
  player_territory_limit 44
 BEGIN CITIES
  length 20
  BEGIN CITY
   x 3168
   y 30816
   pop 1
   who 0
 BEGIN BUILDDATA
  BEGIN WALLDATA
   BEGIN OBJECT
    BEGIN SUBOBJECT
     flags 39
     o 2000
     who 0
     x_internal 3168
     y_internal 30816
     z_internal 536
  city 0
  orig_type 418
  BEGIN BUILDQUEUE
   queue_size 2
   queue[scan].type -1
  mtn -1
  cliff -1
  length 3
  size 160
  increment -1
  flags 0
  tx 20
  ty 146
  tx 21
  ty 147
  tx 22
  ty 148
  length 0
 BEGIN CONSTANTS
  unit_move_speed 1
  rocky_modifier 170
  fort_upgrade_terr[scan] 2
  fort_upgrade_terr[scan] 4
  fort_upgrade_terr[scan] 6
  fort_upgrade_terr[scan] 9
  units_killed[scan2] 0
  units_killed[scan2] 3
  one_age_down 15
 BEGIN UNITDATA
  BEGIN OBJECT
   BEGIN SUBOBJECT
    flags 65
    o 0
    who 0
    x_internal 4248
    y_internal 32664
    z_internal 528
  BEGIN GUY
   type 69
   x 4248
   y 32664
   z 539
   angle 1431655765
  BEGIN GUY
   type 69
   x 4254
   y 32555
   z 548
   angle 1431655765
 leader_flags 176160775
 leader_flags2 0
 BEGIN LEADERDATA
  who 0
  tribe 11
  defeated_by -1
  gov -1
  score 0
 leader_flags 176160787
 leader_flags2 0
 BEGIN LEADERDATA
  who 1
  tribe 2
  defeated_by -1
  gov -1
  score 0
 BEGIN GUY
  type 69
  x 4248
  y 32664
  z 539
  angle 1431655765
 BEGIN FRAME 1
  BEGIN UNITDATA
   BEGIN OBJECT
    BEGIN SUBOBJECT
     flags 73
     o 0
     who 0
     x_internal 4248
     y_internal 32664
     z_internal 528
   BEGIN GUY
   BEGIN GUY
  leader_flags 33554451
  leader_flags2 0
  BEGIN LEADERDATA
   who 0
   tribe 11
   defeated_by -1
   gov -1
   score 181
 BEGIN FRAME 2
  BEGIN UNITDATA
   BEGIN OBJECT
    BEGIN SUBOBJECT
     flags 73
     o 0
     who 0
     x_internal 4250
     y_internal 32664
     z_internal 528
   BEGIN GUY
   BEGIN GUY
 BEGIN BUILDDATA
  BEGIN WALLDATA
   BEGIN OBJECT
    BEGIN SUBOBJECT
     flags 39
     o 2007
     who 0
     x_internal 100
     y_internal 200
     z_internal 0
 BEGIN UNITDATA
  BEGIN OBJECT
   BEGIN SUBOBJECT
    flags 65
    o 9
    who 0
    x_internal 1
    y_internal 2
    z_internal 3
";

    /// **The shutdown dump is a sibling, and the frame walk cannot see
    /// it.** `!quit` closes the last `FRAME n` block empty and
    /// `GameLog::end_game` then writes the whole map at `FRAME`'s own
    /// indent, so on every windowed capture the last state on disk is a
    /// run of `GAME`'s trailing children. `SAMPLE`'s tail is that shape —
    /// a `BUILDDATA` and a `UNITDATA` after `FRAME 2` — and
    /// [`Log::final_state`] is the only reader of it.
    #[test]
    fn the_shutdown_dump_is_a_frame_the_frame_walk_cannot_reach() {
        let log = Log::parse(SAMPLE);
        // The frame walk itself sees nothing of it.
        let states = log.frame_states();
        assert_eq!(
            states.iter().map(|f| f.n).collect::<Vec<_>>(),
            vec![1, 2],
            "SAMPLE's frames"
        );
        assert!(
            states.iter().all(|f| !f.units.iter().any(|u| u.o == 9)),
            "the trailing unit is nobody's frame child"
        );
        // `final_state` reads it, labelled with the run's last frame.
        let fin = log.final_state().expect("SAMPLE quits after FRAME 2");
        assert_eq!(fin.n, 2, "the shutdown dump takes the last frame's label");
        assert_eq!(
            fin.units.iter().map(|u| (u.who, u.o)).collect::<Vec<_>>(),
            vec![(0, 9)],
            "the trailing UNITDATA, and only it"
        );
        assert_eq!(
            fin.builds.iter().map(|b| (b.who, b.o)).collect::<Vec<_>>(),
            vec![(0, 2007)],
            "the trailing BUILDDATA with it"
        );
        // And it is `None` rather than a duplicate when the last frame is
        // the last thing in the file — which is every capture that was
        // killed rather than quit. Cutting SAMPLE at the frame's end is
        // how this was made to fail.
        let cut = &SAMPLE[..SAMPLE.rfind(" BEGIN BUILDDATA\n").unwrap()];
        let cut = Log::parse(cut);
        assert_eq!(
            cut.frame_states().iter().map(|f| f.n).collect::<Vec<_>>(),
            vec![1, 2],
            "the cut keeps both frames — otherwise the None below is vacuous"
        );
        assert!(
            cut.final_state().is_none(),
            "no trailing run, no final state"
        );
    }

    /// Every block of one tree, as a string: the shape a lazy read has to
    /// reproduce exactly.
    #[cfg(test)]
    fn spell(b: Block<'_>, depth: usize, out: &mut String) {
        out.push_str(&format!("{:indent$}[{}]\n", "", b.name(), indent = depth));
        for (k, v) in b.fields() {
            out.push_str(&format!("{:indent$}{k}={v}\n", "", indent = depth + 1));
        }
        for c in b.children() {
            spell(c, depth + 1, out);
        }
    }

    #[cfg(test)]
    fn spelled(log: &Log<'_>) -> String {
        let mut out = String::new();
        for (k, v) in &log.preamble {
            out.push_str(&format!("!{k}={v}\n"));
        }
        for r in log.roots_here() {
            spell(r, 0, &mut out);
        }
        out
    }

    /// **The lazy read is the eager read, block for block and field for
    /// field.** Item 260 stops [`Log::parse`] at the first `FRAME` and
    /// indexes the rest; every rule the eager pass has — the trailing run
    /// at a block's own indent, the `leader_flags` written before the block
    /// they describe, a field belonging to two blocks at once — has to
    /// survive being applied to one frame's text in isolation. This is the
    /// check that says it does, and it is the reason the refactor is
    /// reversible: made to fail by indexing a span that stops at its last
    /// child rather than at the next `BEGIN`, which drops every trailing
    /// field, it reports the first block that differs.
    #[test]
    fn the_lazy_tree_is_the_eager_tree() {
        // A tail with every shape the index has to model: a field at the
        // frames' own indent (the `leader_flags` quirk, which belongs to
        // the parent *and* to the frame it follows), a frame whose last
        // line is a field rather than a block, and a sibling of `FRAME`
        // that is not one.
        let quirky = "BEGIN GAME\n BEGIN WORLD\n  xs 60\n BEGIN FRAME 1\n  BEGIN UNITDATA\n   o 0\n  who 1\n  tail 7\n BEGIN FRAME 2\n  BEGIN UNITDATA\n   o 1\n flag 9\n flag2 10\n BEGIN LEADERDATA\n  who 0\n BEGIN FRAME 3\n  BEGIN UNITDATA\n   o 2\n";
        for (what, text) in [("the sample", SAMPLE), ("the quirky tail", quirky)] {
            let lazy = Log::parse(text);
            let eager = Log::parse_eager(text);
            assert!(
                lazy.indexed() >= 3,
                "{what} indexed {} blocks — the comparison is vacuous",
                lazy.indexed()
            );
            assert_eq!(spelled(&lazy), spelled(&eager), "{what} reads differently");
        }
        // And on a real capture, where the writers' inconsistencies are.
        let Some(path) = crate::testenv::dump("gamelog-run87-greatlakes-blockedwalker.txt") else {
            eprintln!("skipping the capture half: no dumps (set RON_GAMELOG_DIR)");
            return;
        };
        let text = crate::capture::read(&path);
        // The first frames only: the whole file spells to gigabytes, and
        // the shapes this has to get right are all in the head and the
        // first frame boundary.
        let cut = text.find(" BEGIN FRAME ").expect("a capture has frames");
        let after = text[cut + 1..]
            .match_indices(" BEGIN FRAME ")
            .nth(3)
            .map_or(text.len(), |(i, _)| cut + 1 + i);
        let text = &text[..after];
        let lazy = Log::parse(text);
        let eager = Log::parse_eager(text);
        assert!(
            lazy.frames().len() >= 3 && lazy.indexed() >= 3,
            "the cut kept {} frames and indexed {} blocks — the comparison \
             would be vacuous",
            lazy.frames().len(),
            lazy.indexed()
        );
        assert_eq!(
            spelled(&lazy),
            spelled(&eager),
            "run87 reads differently lazily"
        );
    }

    /// The arena's widths are the whole of item 235, and prose does not
    /// hold them: a `Block` that grows a `Vec` back, or a `Field` that
    /// goes back to fat pointers, doubles the suite's peak in silence.
    /// 76.6 M fields on one capture is what makes each of these bytes
    /// worth 76.6 MB.
    #[test]
    fn the_arena_s_widths_are_what_item_235_bought() {
        assert_eq!(size_of::<Field>(), 16, "four u32 offsets, not two &str");
        assert_eq!(size_of::<Block<'_>>(), 16, "a cursor: a &Log and an index");
        assert!(
            size_of::<Node>() <= 32,
            "a node is ranges, not owned vectors: {}",
            size_of::<Node>()
        );
        // And the chunks are one size, which is what lets a log reuse the
        // pages the log before it gave back.
        let mut c: Chunks<u32> = Chunks::default();
        for i in 0..(CHUNK as u32 + 3) {
            c.push(i);
        }
        assert_eq!(c.len(), CHUNK + 3);
        assert_eq!(c.chunks.len(), 2, "one chunk per CHUNK entries, exactly");
        assert!(c.chunks.iter().all(|k| k.len() == CHUNK));
        assert_eq!(c.get(0), 0);
        assert_eq!(c.get(CHUNK - 1), CHUNK as u32 - 1);
        assert_eq!(c.get(CHUNK + 2), CHUNK as u32 + 2);
        c.clear();
        c.extend(&vec![7; CHUNK - 1]);
        c.extend(&[8, 9, 10]);
        assert_eq!(c.chunks.len(), 2);
        assert_eq!(c.len(), CHUNK + 2);
        assert_eq!(
            (
                c.get(CHUNK - 2),
                c.get(CHUNK - 1),
                c.get(CHUNK),
                c.get(CHUNK + 1)
            ),
            (7, 8, 9, 10)
        );
    }

    #[test]
    fn preamble_and_roots() {
        let log = Log::parse(SAMPLE);
        assert_eq!(log.preamble[0], ("play2,", "team 0 8"));
        assert_eq!(log.preamble[1], ("init_teams:", "on_team 0"));
        let names: Vec<_> = log.roots().map(|b| b.name()).collect();
        assert_eq!(names, vec!["GAME INFO", "GAME"]);
    }

    #[test]
    fn the_header_lines_two_takes_differ_on_reach_no_reader() {
        // Item 3497 (3484's raw `cmp`): two takes of one lobby differ before
        // the first block only on the two `SYNCPOINT` load timings and, on
        // some, `Sys Memory` and `CPU speed` (run1103 against run1104). They
        // land in the preamble as fields, and the preamble's one reader,
        // `checksums_in`, keys on `CHECKSUM`/`FILE`/`LINE`/`game_random`.
        let header = |sync: [u32; 2], memory: u32, cpu: u32| {
            format!(
                "Save Name:\nspeed set:  2\n\
                 SYNCPOINT:SYNC ENTER. FINISHED INITING COMMANDMANAGER AND TURN_CONTROL {}\n\
                 Sending sync signal 0\n\
                 SYNCPOINT:SYNC ENTER. CLOSE LOADING WINDOW SYNC {}\n \
                 Sys Memory {memory}\n CPU speed {cpu}\n\
                 CHECKSUM 1\n  FILE game.cpp\n  LINE 7\ngame_random seed 99\n{SAMPLE}",
                sync[0], sync[1]
            )
        };
        let (a, b) = (
            header([2620, 2628], 6094850, 999),
            header([2368, 2380], 462848002, 1000),
        );
        let (a, b) = (Log::parse(&a), Log::parse(&b));
        assert!(
            a.preamble.contains(&("Sys", "Memory 6094850")) && a.preamble.len() == b.preamble.len(),
            "the lines are read, as preamble fields: {:?}",
            a.preamble
        );
        assert_eq!(a.checksums(), b.checksums());
        assert_eq!(a.checksums().len(), 1, "the record around them still reads");
        let unheaded = |l: &Log<'_>| {
            spelled(l)
                .lines()
                .filter(|s| !s.starts_with('!'))
                .collect::<Vec<_>>()
                .join("\n")
        };
        assert_eq!(unheaded(&a), unheaded(&b));
    }

    #[test]
    fn blocks_nest_by_indent_and_close_on_dedent() {
        let log = Log::parse(SAMPLE);
        let game = log.game().unwrap();
        let names: Vec<_> = game.children().map(|b| b.name()).collect();
        assert_eq!(
            names,
            vec![
                "COMMANDMANAGER",
                "WORLD",
                "CITIES",
                "BUILDDATA",
                "CONSTANTS",
                "UNITDATA",
                "LEADERDATA",
                "LEADERDATA",
                "GUY",
                "FRAME 1",
                "FRAME 2",
                // The end-of-game `full_dump`, at the same depth as the
                // frames and after them.
                "BUILDDATA",
                "UNITDATA"
            ]
        );
        // The building's SUBOBJECT is three levels down.
        let sub = game.kid("BUILDDATA").unwrap().find("SUBOBJECT").unwrap();
        assert_eq!(sub.indent(), 4);
        assert_eq!(sub.int("o"), Some(2000));
    }

    #[test]
    fn fields_attach_to_the_innermost_open_block_whatever_their_indent() {
        // The leaders writer puts each `leader_flags` pair *before* its
        // block, so at the raw block layer the trailing-run rule hands who-0
        // its successor's value and who-1 (last, no pair after) nothing —
        // while the parent accumulates the true ordered run. `records`' zip
        // (asserted in `the_initial_state_is_extracted`) is what un-skews it.
        let log = Log::parse(SAMPLE);
        let game = log.game().unwrap();
        let leaders: Vec<_> = game.kids("LEADERDATA").collect();
        assert_eq!(leaders.len(), 2);
        assert_eq!(leaders[0].int("leader_flags"), Some(176160787));
        assert_eq!(leaders[1].int("leader_flags"), None);
        let run: Vec<_> = game
            .fields()
            .filter(|(k, _)| *k == "leader_flags")
            .map(|(_, v)| v)
            .collect();
        assert_eq!(run, ["176160775", "176160787"]);
    }

    #[test]
    fn labels_without_values_are_kept_as_empty_fields() {
        let log = Log::parse(SAMPLE);
        let gi = log.root("GAME INFO").unwrap();
        assert_eq!(gi.get("Player"), Some(""));
        assert_eq!(gi.get("WHO"), Some("=  0"));
        let players: Vec<_> = gi.kid("GAMEINFO").unwrap().kids("PLAYER").collect();
        assert_eq!(players[1].get("Emperor"), Some("Huayna Capac"));
    }

    #[test]
    fn constants_group_array_entries_under_one_name() {
        let log = Log::parse(SAMPLE);
        let init = log.initial().unwrap();
        let k = &init.constants;
        assert_eq!(k[0].name, "unit_move_speed");
        assert_eq!(k[0].values, vec![1]);
        assert!(!k[0].array);
        assert_eq!(k[1].name, "rocky_modifier");
        assert_eq!(k[1].values, vec![170]);
        assert_eq!(k[2].name, "fort_upgrade_terr");
        assert_eq!(k[2].values, vec![2, 4, 6, 9]);
        assert!(k[2].array);
        assert_eq!(k[3].name, "units_killed");
        assert_eq!(k[3].values, vec![0, 3]);
        assert_eq!(k[4].name, "one_age_down");
        assert_eq!(k.len(), 5);
    }

    /// **`build_masks` is `WallData`'s field, at the wall's own indent**
    /// (item 478).
    ///
    /// The record writes it between `ever_seen_completed` and `helpers`,
    /// one level *in* from `BUILDDATA` — and this reader took it off the
    /// outer block, so it was `None` on every capture ever taken and the
    /// diff had nothing to compare. `0x100` is the replan flag
    /// (`docs/ROADS.md` §1), and it is what held Great Lakes' word at
    /// 10234 for four items while sitting in plain sight in every block.
    ///
    /// **Made to fail on purpose**: the fixture puts a decoy `build_masks`
    /// at `BUILDDATA`'s own indent as well, so the old `b.int` reading
    /// returns `7` here and this test reddens on the value rather than on
    /// `None` — a reader that goes back to the outer block cannot pass by
    /// accident on a capture that happens not to have one.
    #[test]
    fn build_masks_is_the_wall_s_field() {
        const TEXT: &str = "\
BEGIN GAME
 BEGIN WORLD
  seed 1
 BEGIN BUILDDATA
  BEGIN WALLDATA
   BEGIN OBJECT
    BEGIN SUBOBJECT
     flags 7
     o 2006
     who 0
     x_internal 2688
     y_internal 29568
     z_internal 0
   ever_seen_completed 3
   build_masks 4352
   helpers 0
  city 0
  build_masks 7
  orig_type 436
 BEGIN FRAME 1
";
        let log = Log::parse(TEXT);
        let init = log.initial().expect("the sample has a start block");
        assert_eq!(init.builds.len(), 1);
        assert_eq!(
            init.builds[0].build_masks,
            Some(4352),
            "build_masks came off `BUILDDATA` rather than `WALLDATA`"
        );
        assert_eq!(init.builds[0].build_masks.unwrap() & 0x100, 0x100);
    }

    /// **A unit's hit points are the `OBJECT` block's, at `OBJECT`'s own
    /// indent** (item 484).
    ///
    /// `myhits`, `damage` and `damage_frac` are written between the
    /// `SUBOBJECT` that closes above them and the `UNITDATA` fields that
    /// resume below, so there are two ways to read them off the wrong
    /// block and both read as silence: `SUBOBJECT`'s indent finds
    /// nothing, and `UNITDATA`'s finds nothing here and something else on
    /// a record that happens to write a like-named field. That is how
    /// `WallData::build_masks` was `None` on every capture ever taken
    /// (item 478) — a field the dump prints on every block, never parsed
    /// and therefore never compared.
    ///
    /// **Made to fail on purpose**: the fixture puts a decoy `damage`,
    /// `myhits` and `damage_frac` at `UNITDATA`'s own indent *and* inside
    /// `SUBOBJECT`, so a reader that goes out one level reads `7/700/70`
    /// and one that goes in reads `9/900/90`. Both redden on the value
    /// rather than on `None`, which a capture without a decoy could not
    /// do.
    #[test]
    fn the_unit_s_hit_points_are_the_object_block_s() {
        const TEXT: &str = "\
BEGIN GAME
 BEGIN WORLD
  seed 1
 BEGIN UNITDATA
  BEGIN OBJECT
   BEGIN SUBOBJECT
    flags 65
    o 3
    who 1
    x_internal 2424
    y_internal 7800
    z_internal 0
    damage 9
    myhits 900
    damage_frac 90
   damage 34
   uid 18
   myhits 120
   damage_frac 8
   mylos 4
  damage 7
  myhits 700
  damage_frac 70
  stance 1
  BEGIN GUY
   type 69
   x 2424
   y 7800
 BEGIN FRAME 1
";
        let log = Log::parse(TEXT);
        let init = log.initial().expect("the sample has a start block");
        assert_eq!(init.units.len(), 1);
        let u = &init.units[0];
        assert_eq!(
            (u.myhits, u.damage, u.damage_frac),
            (Some(120), Some(34), Some(8)),
            "a unit's hit points came off `UNITDATA` (7/700/70) or \
             `SUBOBJECT` (9/900/90) rather than `OBJECT`"
        );
        // The neighbours on the same block, so a reader that finds the
        // right block by accident on this fixture alone cannot pass.
        assert_eq!((u.uid, u.mylos), (Some(18), Some(4)));
        // And `UNITDATA`'s own field is still `UNITDATA`'s: the decoys
        // above it do not move the outer read.
        assert_eq!(u.stance, Some(1));
    }

    #[test]
    fn initial_state_is_typed() {
        let log = Log::parse(SAMPLE);
        let init = log.initial().unwrap();
        assert_eq!(
            init.game_info.iter().find(|(k, _)| *k == "(int)seed"),
            Some(&("(int)seed", "12345"))
        );
        assert_eq!(init.players.len(), 2);
        assert_eq!(
            init.world.iter().find(|(k, _)| *k == "xs"),
            Some(&("xs", "60"))
        );
        assert_eq!(
            init.cities,
            vec![CityDump {
                x: 3168,
                y: 30816,
                pop: 1,
                who: 0,
                // The sample's block carries the four fields the parser
                // used to read and nothing else, so every widened field is
                // its own default — `race` and the two identities at their
                // "no record" sentinel, the rest at zero.
                race: -1,
                o: -1,
                reg: -1,
                ..CityDump::default()
            }]
        );
        // One building, not two: the end-of-game dump's `2007` sits at the
        // same depth as the frames, after them, and is not the start state.
        assert_eq!(init.builds.len(), 1);
        assert_eq!(init.builds[0].o, 2000);
        assert_eq!(init.builds[0].flags, 39);
        assert!(init.units.iter().all(|u| u.o != 9));
        // `BUILDS=6`'s `orig_type` and `BUILDS=7`'s flat mining list.
        assert_eq!(init.builds[0].orig_type, Some(418));
        assert_eq!(
            init.builds[0].gather_from,
            vec![(20, 146), (21, 147), (22, 148)]
        );
        assert_eq!(
            init.builds[0].pos,
            Pos {
                x: 3168,
                y: 30816,
                z: 536
            }
        );
        assert_eq!(init.units.len(), 1);
        let u = &init.units[0];
        assert_eq!((u.flags, u.o, u.who), (65, 0, 0));
        assert_eq!(u.guys.len(), 2);
        assert_eq!(u.guys[0].kind, Some(69));
        assert_eq!(
            u.guys[1].pos,
            Some(Pos {
                x: 4254,
                y: 32555,
                z: 548
            })
        );
        assert_eq!(init.leaders.len(), 2);
        assert_eq!(init.leaders[0].tribe, 11);
        // The pair written *before* who-0's block, via `records`' zip — not
        // the 176160787 the raw block carries. Bit 2 is `is_human`.
        assert_eq!(init.leaders[0].leader_flags, 176160775);
        assert_eq!(init.leaders[1].leader_flags, 176160787);
    }

    #[test]
    fn frames_are_typed_and_per_frame_guys_are_empty() {
        let log = Log::parse(SAMPLE);
        let frames = log.frame_states();
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0].n, 1);
        assert_eq!(frames[1].n, 2);
        let u = &frames[0].units[0];
        assert_eq!(u.flags, 73);
        assert_eq!(u.guys.len(), 2);
        assert_eq!(u.guys[0], Guy::default());
        assert_eq!(frames[0].leaders[0].score, 181);
        assert_eq!(frames[0].leaders[0].leader_flags, 33554451);
        assert_eq!(frames[1].units[0].pos.x, 4250);
    }

    #[test]
    fn world_cells_split_the_flat_run_at_each_flags_line() {
        let text = "BEGIN GAME\n BEGIN WORLD\n  xs 2\n  ys 1\n  seed 5\n  GRASS\n  flags 256\n  goods 3\n  COAST\n  who -1\n  who2 -1\n  region 1\n  region2 63\n  val 40\n  land_sub 2\n  light 0\n  blocked 0\n  bad 0\n  solid 0\n  down -1\n  down_who -1\n  was_seen 0\n  WATER\n  flags 0\n  goods 0\n  none\n  who -1\n  who2 -1\n  region 63\n  region2 -1\n  val 0\n  land_sub 0\n";
        let log = Log::parse(text);
        let init = log.initial().unwrap();
        let cells = world_cells(&init.world);
        assert_eq!(cells.len(), 2);
        assert_eq!(cells[0].land, "GRASS");
        assert_eq!(cells[0].flags, 256);
        assert_eq!(cells[0].goods, 3);
        assert_eq!(cells[0].flag_words, "COAST");
        assert_eq!(cells[0].region, 1);
        assert_eq!(cells[0].region2, 63);
        assert_eq!(cells[0].val, 40);
        assert_eq!(cells[0].down, -1);
        assert_eq!(cells[1].land, "WATER");
        assert_eq!(cells[1].flag_words, "none");
        assert_eq!(cells[1].region, 63);
        assert_eq!(cells[1].region2, -1);
    }

    #[test]
    fn an_empty_text_is_an_empty_log() {
        let log = Log::parse("");
        assert!(log.roots().is_empty());
        assert!(log.initial().is_none());
        assert!(log.frame_states().is_empty());
    }

    #[test]
    fn micro_reads_printed_floats_exactly() {
        assert_eq!(micro("369.375000"), Some(369_375_000));
        assert_eq!(micro("0.000000"), Some(0));
        assert_eq!(micro("-2.5"), Some(-2_500_000));
        assert_eq!(micro("12"), Some(12_000_000));
        assert_eq!(micro("1.2345678"), Some(1_234_567));
        assert_eq!(micro("x"), None);
        assert_eq!(micro(""), None);
    }

    /// The height grid as `dump_all` prints it: no block of its own, so it
    /// rides on the `UnbuiltForts` block that precedes it (whose own list
    /// is `length 0`).
    #[test]
    fn terrain_heights_ride_on_the_unbuilt_forts_block() {
        let text = "BEGIN DUMP\n BEGIN UnbuiltForts\n  length 0\n  size 4\n  increment -1\n  flags 0\n\
                    \n  length 1001\n  size 1001\n  increment -1\n  flags 0\n";
        let mut t = text.to_string();
        for i in 0..1001 {
            t.push_str(&format!("  list[scan] {}.375000\n", i));
        }
        // The waterline arrays follow at the same indent — more `list[scan]`
        // on the same block, which must not be taken for heights.
        t.push_str("  length 3\n  size 4\n  increment -1\n  flags 0\n");
        t.push_str("  list[scan] 36795\n  list[scan] 36554\n  list[scan] 36314\n");
        t.push_str(" BEGIN REGIONS\n  sea 70\n");
        let log = Log::parse(&t);
        let h = log.terrain_heights();
        assert_eq!(h.len(), 1001);
        assert_eq!(h[0], 375_000);
        assert_eq!(h[1000], 1_000_375_000);
        assert!(
            Log::parse("BEGIN GAME\n x 1\n")
                .terrain_heights()
                .is_empty()
        );
    }

    /// The trace's shape as run11 writes it (CRLF, the subsystem checksums
    /// between `LINE` and the seed, the seed printed signed) and the two
    /// ways a record can be incomplete.
    #[test]
    fn checksum_records_are_read_from_the_preamble() {
        let text = "CHECKSUM 0\r\n    FILE game.cpp\r\n    LINE 6136\r\nAmmo 1\r\nWorld 1\r\n\
                    Rules 2650943563\r\ngame_random seed 12345\r\n\
                    CHECKSUM 1\r\n    FILE leaders.cpp\r\n    LINE 13457\r\n\
                    game_random seed -232153382\r\n\
                    CHECKSUM 2\r\n    FILE setup.cpp\r\n    LINE 1244\r\nAmmo 1\r\n\
                    BEGIN GAME INFO\r\n WHO = 0\r\n";
        let log = Log::parse(text);
        let c = log.checksums();
        assert_eq!(
            c,
            vec![
                Checksum {
                    n: 0,
                    file: "game.cpp",
                    line: 6136,
                    seed: 12345
                },
                Checksum {
                    n: 1,
                    file: "leaders.cpp",
                    line: 13457,
                    seed: 0xf2299eda
                },
            ],
            "the third record has no seed line and is dropped"
        );
    }

    #[test]
    fn initial_dump_seed_fills_only_an_absent_preamble() {
        let full = " BEGIN FULL DUMP\n  CHECKSUM 9\n   FILE gamelog.cpp\n   LINE 135\n  game_random seed -1\n";
        let text = format!("BEGIN GAME\n{full} BEGIN FRAME 1\n");
        let log = Log::parse(&text);
        assert!(
            log.checksums().is_empty(),
            "the preamble reader stays literal"
        );
        assert_eq!(log.initial().unwrap().checksums[0].seed, u32::MAX);
        let text = format!("CHECKSUM 2\n FILE game.cpp\n LINE 5024\ngame_random seed 123\n{text}");
        let log = Log::parse(&text);
        assert_eq!(
            log.initial().unwrap().checksums[0].seed,
            123,
            "preamble wins"
        );
        let text = format!("BEGIN GAME\n BEGIN FRAME 1\n{full}");
        let log = Log::parse(&text);
        assert!(
            log.initial().unwrap().checksums.is_empty(),
            "no borrowing from a later dump"
        );
    }

    /// A whole `UNITS=3` unit, copied from run29's block 15100 — the AI's
    /// Cataphract `who 1 o 25`, three orders deep with a six-entry path
    /// stack. Trimmed only of the guy's animation fields.
    ///
    /// Everything the widening added is asserted here, and three traps of
    /// `docs/ORDERS.md` §11.1 with it: the class chain is the block
    /// *nesting*, so `ATTACKTOORDER`'s geometry sits on its `MOVEORDER`
    /// child and a bare `MOVEORDER` carries its own; the list is written
    /// **newest first**; and `ox/whom/uid` sit one level shallower than
    /// `flags`, which is what keeps them on `TARGETORDER`.
    #[test]
    fn a_units_3_record_is_read_whole_orders_included() {
        let text = "\
BEGIN GAME
 BEGIN FRAME 15100
  BEGIN UNITDATA
   BEGIN OBJECT
    BEGIN SUBOBJECT
     flags 1
     o 25
     who 1
     x_internal 36156
     y_internal 35196
     z_internal 102
    damage 7
    uid 86
    myhits 85
   angle -2147483648
   dest_angle -2147483648
   tolerance 0
   orders_x 34968
   orders_y 36696
   group 69
   myspeed 30
   unit_masks 0
   unit_masks2 0
   inside_up -1
   form 0
   form_mod 50
   path_recursion 0
   idle 0
   stance 0
   o_up -1
   BEGIN STACK<TYPE>
    size 20
    length 6
    increment 10
    BEGIN PATHDATA
     to_x 35592
     to_y 33480
     tolerance 0
     flags 1
    BEGIN PATHDATA
     to_x 36287
     to_y 35327
     tolerance 0
     flags 8
   length 3
   type 2
   metric 0
   BEGIN ATTACKTOORDER
    BEGIN MOVEORDER
     BEGIN UNITORDER
      flags 1
     x 35592
     y 33480
     angle 974716928
     dest 1
     tolerance 0
     pause 0
     retry 0
     attempts 0
     timer 0
     facing 1
     dest_x 35592
     dest_y 33288
     last_x -1
     last_y -1
     coll_x 0
     coll_y 0
     orig_x 35592
     orig_y 33480
     off_x 264
     off_y 456
   type 10
   metric 0
   BEGIN ATTACKORDER
    BEGIN TARGETORDER
     BEGIN UNITORDER
      flags 16
     ox 16
     whom 0
     uid 33
    mandatory 0
    defensive 0
    in_range 0
    ever_in_range 0
    new_ord 1
    def_x -1
    def_y -1
   type 1
   metric 0
   BEGIN MOVEORDER
    BEGIN UNITORDER
     flags 1
    x 34968
    y 36696
    angle -1966669824
    dest 0
    tolerance 0
    pause 0
    retry 0
    attempts 0
    timer 0
    facing -1
    dest_x 36156
    dest_y 35196
    last_x 36156
    last_y 34812
    coll_x 0
    coll_y 0
    orig_x -1
    orig_y -1
    off_x 408
    off_y 600
   BEGIN GUY
    type 227
    x 36156
    y 35196
    z 99
    angle -2147483648
";
        let log = Log::parse(text);
        let frames = log.frame_states();
        let u = &frames[0].units[0];
        assert_eq!((u.who, u.o, u.flags), (1, 25, 1));
        assert_eq!(u.guys[0].kind, Some(227), "the TypeIndex of a Cataphract");

        // The order layer's own `UNITDATA` fields.
        assert_eq!(u.group, Some(69));
        assert_eq!((u.form, u.form_mod), (Some(0), Some(50)));
        assert_eq!((u.orders_x, u.orders_y), (Some(34968), Some(36696)));
        assert_eq!(u.angle, Some(-2147483648));
        assert_eq!(u.dest_angle, Some(-2147483648));
        assert_eq!(u.stance, Some(0));
        assert_eq!(u.myspeed, Some(30));
        assert_eq!(u.o_up, Some(-1), "a captain");
        assert_eq!(u.inside_up, Some(-1));
        assert_eq!((u.myhits, u.damage), (Some(85), Some(7)));
        assert_eq!(
            (u.tolerance, u.path_recursion, u.idle),
            (Some(0), Some(0), Some(0))
        );

        // Three orders, newest first as the log writes them.
        let kinds: Vec<&str> = u.orders.iter().map(|o| o.kind.as_str()).collect();
        assert_eq!(kinds, ["ATTACKTOORDER", "ATTACKORDER", "MOVEORDER"]);
        assert_eq!(
            u.orders.iter().map(|o| o.index).collect::<Vec<_>>(),
            [2, 10, 1],
            "the `type` lines pair with the blocks by position"
        );
        let cur = u.current_order().expect("the order being executed");
        assert_eq!(cur.kind, "MOVEORDER");
        assert_eq!(
            u.orders_front_first().next().unwrap().kind,
            "MOVEORDER",
            "front-first is the log's list reversed"
        );

        // The whole `MOVEORDER` row of the order being executed.
        assert_eq!((cur.x, cur.y), (Some(34968), Some(36696)));
        assert_eq!(cur.angle, Some(-1966669824));
        assert_eq!(cur.dest, Some(0));
        assert_eq!(cur.facing, Some(-1));
        assert_eq!((cur.dest_x, cur.dest_y), (Some(36156), Some(35196)));
        assert_eq!((cur.last_x, cur.last_y), (Some(36156), Some(34812)));
        assert_eq!((cur.coll_x, cur.coll_y), (Some(0), Some(0)));
        assert_eq!((cur.orig_x, cur.orig_y), (Some(-1), Some(-1)));
        assert_eq!((cur.off_x, cur.off_y), (Some(408), Some(600)));
        assert_eq!(
            (cur.tolerance, cur.pause, cur.retry, cur.attempts, cur.timer),
            (Some(0), Some(0), Some(0), Some(0), Some(0))
        );

        // The `ATTACKTOORDER`'s geometry is on its `MOVEORDER` child, and
        // it is a different row from the bare move's.
        let to = &u.orders[0];
        assert_eq!((to.x, to.y), (Some(35592), Some(33480)));
        assert_eq!(to.facing, Some(1));
        assert_eq!((to.off_x, to.off_y), (Some(264), Some(456)));
        assert_eq!(to.flags, 1);

        // `ATTACKORDER`, which no dump had shown before run29: the
        // `TARGETORDER` base and the seven fields read back from the PE.
        let atk = &u.orders[1];
        assert_eq!((atk.ox, atk.whom, atk.uid), (Some(16), Some(0), Some(33)));
        assert_eq!(
            atk.flags, 0x10,
            "§1.3's bit 0x10 — `fight`'s re-target request — and not the \
             action bit"
        );
        assert!(!atk.is_action());
        assert_eq!(atk.mandatory, Some(0));
        assert_eq!(atk.defensive, Some(0));
        assert_eq!(atk.in_range, Some(0));
        assert_eq!(atk.ever_in_range, Some(0));
        assert_eq!(atk.new_ord, Some(1));
        assert_eq!((atk.def_x, atk.def_y), (Some(-1), Some(-1)));
        // And no move geometry leaks onto it from the neighbours.
        assert_eq!((atk.x, atk.y, atk.off_x), (None, None, None));

        // The path stack, bottom (the goal) first.
        assert_eq!(u.path.len(), 2);
        assert_eq!(u.path[0].to, (35592, 33480));
        assert_eq!(u.path[0].flags, 1, "the goal");
        assert_eq!(u.path[1].flags, 8);
    }

    /// `ATTACKGROUNDORDER`, whole (item 621) — run146's block 781, the
    /// restage's catapult `0/6`, trimmed to its orders. The siege arm's
    /// insert sits over the attack it came from, so it is the **last**
    /// block and the current order, and its `flags` is the `0x80` fired
    /// bit printed as a signed byte.
    #[test]
    fn an_attack_ground_order_is_read_whole() {
        let text = "\
BEGIN GAME
 BEGIN FRAME 781
  BEGIN UNITDATA
   BEGIN OBJECT
    BEGIN SUBOBJECT
     flags 1
     o 6
     who 0
     x_internal 888
     y_internal 7992
     z_internal 253
    damage 0
    uid 13
    myhits 80
   recharging 83
   idle 0
   BEGIN STACK<TYPE>
   length 2
   type 10
   metric 0
   BEGIN ATTACKORDER
    BEGIN TARGETORDER
     BEGIN UNITORDER
      flags 0
     ox 11
     whom 1
     uid 17
    mandatory 0
    defensive 0
    in_range 1
    ever_in_range 1
    new_ord 1
    def_x -1
    def_y -1
   type 23
   metric 0
   BEGIN ATTACKGROUNDORDER
    BEGIN UNITORDER
     flags -128
    att_x 2472
    att_y 8136
    accuracy 0
    attack_unit 1
";
        let log = Log::parse_eager(text);
        let frames = log.frame_states();
        let u = &frames[0].units[0];
        assert_eq!(u.orders.len(), 2);
        let ag = u.current_order().unwrap();
        assert_eq!(ag.kind, "ATTACKGROUNDORDER");
        assert_eq!((ag.index, ag.named_index()), (23, Some(23)));
        assert_eq!(ag.flags, -128, "the fired bit, 0x80, as a signed byte");
        assert!(!ag.is_action());
        assert_eq!((ag.ag_att_x, ag.ag_att_y), (Some(2472), Some(8136)));
        assert_eq!(ag.ag_accuracy, Some(0));
        assert_eq!(ag.ag_attack_unit, Some(1));
        // No target base: the order holds a point, not an object.
        assert_eq!((ag.ox, ag.whom, ag.uid), (None, None, None));
        // And nothing of it leaks onto the attack beneath.
        let atk = &u.orders[0];
        assert_eq!((atk.ag_att_x, atk.ag_attack_unit), (None, None));
        assert_eq!(atk.in_range, Some(1));
    }

    /// `GroupMoveOrder`, the order a **human's** group move gives each
    /// member — run31's own text, and the record no dump had held.
    ///
    /// Two things about it are traps. Its block name is the only one in the
    /// family that is **not** upper case, so the order walk's
    /// `ends_with("ORDER")` dropped it *and* slid every later `type` onto
    /// the wrong body. And it carries **two** bases: `MOVEORDER` holds the
    /// member's own slot destination in `x`/`y` with the click in
    /// `orig_x`/`orig_y`, while `GROUPORDER` holds `oxx` — the object
    /// `GroupData::find_leader` chose — and `form_id`, the member's index
    /// into the group's parallel arrays.
    #[test]
    fn a_group_move_order_carries_both_bases_and_names_its_leader() {
        let text = "\
BEGIN GAME
 BEGIN FRAME 204
  BEGIN UNITDATA
   BEGIN OBJECT
    BEGIN SUBOBJECT
     flags 9
     o 9
     who 0
     x_internal 5928
     y_internal 6072
   group 1
   BEGIN STACK<TYPE>
    size 10
    length 1
    increment 10
    BEGIN PATHDATA
     to_x 9077
     to_y 5629
     tolerance 0
     flags 1
   length 1
   type 19
   metric 0
   BEGIN GroupMoveOrder
    BEGIN MOVEORDER
     BEGIN UNITORDER
      flags 5
     x 9096
     y 5640
     angle 927662080
     dest 0
     tolerance 0
     pause 0
     retry 0
     attempts 0
     timer 0
     facing 0
     dest_x 9096
     dest_y 5640
     last_x -1
     last_y -1
     coll_x 0
     coll_y 0
     orig_x 9123
     orig_y 5841
     off_x 648
     off_y 264
    BEGIN GROUPORDER
     BEGIN UNITORDER
      flags 5
     oxx 9
     whose 0
     group_angle 927662080
     id 203100
     form_id 15
    in_group 0
   length 1
   size 1
   increment 1
   BEGIN GUY
    type 132
";
        let log = Log::parse(text);
        let frames = log.frame_states();
        let u = &frames[0].units[0];
        assert_eq!((u.who, u.o, u.group), (0, 9, Some(1)));
        assert_eq!(u.orders.len(), 1, "the mixed-case block is not dropped");
        let o = &u.orders[0];
        assert_eq!(o.kind, "GroupMoveOrder");
        assert_eq!(o.index, 19, "and the positional type still pairs with it");
        // The `MoveOrder` base: this member's slot, and the click it came from.
        assert_eq!((o.x, o.y), (Some(9096), Some(5640)));
        assert_eq!((o.orig_x, o.orig_y), (Some(9123), Some(5841)));
        assert_eq!(o.angle, Some(927_662_080));
        assert_eq!(
            (o.off_x, o.off_y),
            (Some(648), Some(264)),
            "the cell offset"
        );
        assert_eq!(o.flags, 5);
        // The `GroupOrder` base, and `GroupMoveOrder`'s own last field.
        assert_eq!(o.oxx, Some(9), "the leader find_leader chose");
        assert_eq!(o.whose, Some(0));
        assert_eq!(o.group_angle, Some(927_662_080));
        assert_eq!(o.group_id, Some(203_100));
        assert_eq!(o.form_id, Some(15), "this member's slot in the group");
        assert_eq!(o.in_group, Some(0));
        // And nothing from the attack row leaks onto it.
        assert_eq!((o.mandatory, o.ox, o.whom), (None, None, None));
    }

    /// Where a slice sits and how long it is: two cuts agree when they are
    /// the same bytes of the same text, not when they spell alike — a span
    /// in the arena is an offset.
    fn span(s: &str) -> (usize, usize) {
        (s.as_ptr() as usize, s.len())
    }

    /// `(lines compared, the first that differs)` for one text.
    fn cut_against_the_reference(text: &str) -> (usize, Option<String>) {
        let old = reference_lines(text);
        let new: Vec<Line<'_>> = Lines { rest: text }.collect();
        if old.len() != new.len() {
            return (
                old.len().min(new.len()),
                Some(format!(
                    "{} lines by the old cut, {} by the new",
                    old.len(),
                    new.len()
                )),
            );
        }
        for (i, ((was, (key, value)), now)) in old.iter().zip(&new).enumerate() {
            let (k, v) = now.key_value();
            let same = span(was.line) == span(now.line)
                && was.indent == now.indent
                && span(was.text) == span(now.text)
                && was.ascii == now.ascii
                && span(key) == span(k)
                && span(value) == span(v);
            if !same {
                return (
                    i,
                    Some(format!(
                        "line {i} {:?}: was indent {} text {:?} key {key:?} value {value:?}, \
                         is indent {} text {:?} key {k:?} value {v:?}",
                        was.line, was.indent, was.text, now.indent, now.text
                    )),
                );
            }
        }
        // Also hold the byte-native `next_byte_line` + `field_spans` scanner
        // used by `fill` and `index_tail` to exact byte-offset identity.
        let bytes = text.as_bytes();
        let base_ptr = text.as_ptr() as usize;
        let mut pos = 0usize;
        let mut bl_count = 0usize;
        while let Some(bl) = next_byte_line(text, bytes, &mut pos) {
            let Some((was, (key, value))) = old.get(bl_count) else {
                return (
                    bl_count,
                    Some(format!("next_byte_line yielded extra line at {bl_count}")),
                );
            };
            let (_, ks, ke, vs, ve) =
                field_spans(text, bytes, 0, bl.text_start, bl.text_end, bl.ascii);
            let same = (was.line.as_ptr() as usize - base_ptr) == bl.line_start
                && was.indent == bl.indent
                && (was.text.as_ptr() as usize - base_ptr, was.text.len())
                    == (bl.text_start, bl.text_end - bl.text_start)
                && was.ascii == bl.ascii
                && (key.as_ptr() as usize - base_ptr, key.len()) == (ks, ke - ks)
                && (value.as_ptr() as usize - base_ptr, value.len()) == (vs, ve - vs);
            if !same {
                return (
                    bl_count,
                    Some(format!(
                        "byte line {bl_count} {:?}: mismatch against reference",
                        was.line
                    )),
                );
            }
            bl_count += 1;
        }
        if bl_count != old.len() {
            return (
                bl_count,
                Some(format!(
                    "{} lines by reference, {} by next_byte_line",
                    old.len(),
                    bl_count
                )),
            );
        }
        (new.len(), None)
    }

    /// The byte-wise cut is the old cut (parked 1138, the twentieth pass):
    /// every shape a trim can disagree on, authored, and then every line
    /// of a capture's head and of a window of its frames.
    #[test]
    fn the_lines_are_cut_as_they_always_were() {
        let authored = [
            "BEGIN GAME\n BEGIN WORLD\n  seed 7236\n  xs 60\n",
            // A value kept whole, spaces inside it and a run before it.
            "name   The  Art of War  \n key\n key \n  k v\n",
            // Carriage returns: before the line's end, alone on a line,
            // and ending a text that has no line end after it.
            " who 0\r\n\r\n  \r\n tribe 3\r\n last 1\r",
            " \r",
            "\r",
            // Whitespace that is not a space: a tab is no indent, and a
            // line of one is a field with an empty key.
            "\tkey\tvalue\n \t\n  \x0b\n key \x0c value\x0c\x0b\t\n",
            // Blank lines, a line of spaces, no line end at the end.
            "\n\n   \n a 1\n\n b 2",
            // Beyond ASCII: a no-break space and an em space are
            // whitespace to a trim and not to a byte.
            " nom Bo\u{e4}dicea \n key \u{a0}value\u{a0}\n k\u{2003} v\u{2003}\n \u{a0}\n clé  é\n",
            " key \u{a0}",
            // A line read eight bytes at a time: what is past its end in
            // the same eight is the next line's, and the line is ASCII
            // or not by its own bytes alone.
            "abcdefgh 12\n\u{e9}t\u{e9} 3\nabc 1\n\u{e9} 2\nabcdefghij\u{e9}\nxy 1\n",
            "   key 0123456789abcdef0123456789\n\u{2003}\n  k 1\r\n\u{e9}\r\n",
            "",
            " ",
            "x",
        ];
        let mut lines = 0;
        for text in authored {
            let (n, differs) = cut_against_the_reference(text);
            assert_eq!(differs, None, "in {text:?}");
            lines += n;
        }
        assert_eq!(lines, 36, "the authored half's lines that are not blank");
        // The cut that is a field with an empty key, spelled out: the old
        // reader made one of a line of whitespace past its indent.
        let odd: Vec<_> = Lines { rest: " \t\n" }.collect();
        assert_eq!(odd.len(), 1);
        assert_eq!(
            (odd[0].indent, odd[0].text, odd[0].key_value()),
            (1, "", ("", ""))
        );

        let Some(path) = crate::testenv::dump("gamelog-run87-greatlakes-blockedwalker.txt") else {
            eprintln!("skipping the capture half: no dumps (set RON_GAMELOG_DIR)");
            return;
        };
        let text = crate::capture::read(&path);
        let head = text.len().min(64_000_000);
        let head = text[..head].rfind('\n').map_or(head, |i| i + 1);
        let (n, differs) = cut_against_the_reference(&text[..head]);
        assert_eq!(differs, None, "in the capture's head");
        assert!(n > 1_000_000, "the capture's head cut {n} lines");
        // And its last frames, where a shutdown's lines are.
        let tail = text.len().saturating_sub(16_000_000);
        let tail = text[tail..].find('\n').map_or(tail, |i| tail + i + 1);
        let (n, differs) = cut_against_the_reference(&text[tail..]);
        assert_eq!(differs, None, "in the capture's tail");
        assert!(n > 100_000, "the capture's tail cut {n} lines");
    }

    /// A key is found by its bytes, and the first of a repeat is the one
    /// `get` answers with (parked 1138).
    #[test]
    fn a_key_is_found_by_its_bytes() {
        let log = Log::parse_eager(
            "BEGIN GAME\n BEGIN UNITDATA\n  who 1\n  whom 7\n  wh 3\n  tx 1\n  ty 2\n  tx 3\n  \
             who 9\n  empty\n",
        );
        let unit = log.game().and_then(|g| g.kid("UNITDATA")).expect("a unit");
        assert_eq!(unit.get("who"), Some("1"), "the first of two");
        assert_eq!(unit.get("whom"), Some("7"), "a key that another begins");
        assert_eq!(unit.get("wh"), Some("3"), "a key that begins another");
        assert_eq!(unit.get("w"), None);
        assert_eq!(unit.get("whos"), None, "the same length, another byte");
        assert_eq!(unit.get("empty"), Some(""));
        assert_eq!(unit.get(""), None);
        assert_eq!(unit.all("tx"), ["1", "3"]);
        assert_eq!(unit.all("who"), ["1", "9"]);
        assert_eq!(unit.all("none"), Vec::<&str>::new());
        assert_eq!(unit.int("ty"), Some(2));
    }

    /// The reader's own price, for the pass that changes it (parked 1138):
    /// `cargo test --release -p rondata the_reader_is_timed -- --ignored
    /// --nocapture`. It asserts nothing; it prints the three costs the
    /// suite's profile is made of — the index of a whole capture, the eager
    /// read of its head, and a field found by key on every block.
    #[test]
    #[ignore = "a measurement, not a check"]
    fn the_reader_is_timed() {
        let name = std::env::var("RON_BENCH_LOG")
            .unwrap_or_else(|_| "gamelog-run445-islands-toughest-8820.txt".to_string());
        let Some(path) = crate::testenv::dump(&name) else {
            eprintln!("skipping: no dumps (set RON_GAMELOG_DIR)");
            return;
        };
        let text = crate::capture::read(&path);
        let mb = text.len() as f64 / 1e6;
        let t = std::time::Instant::now();
        let lazy = Log::parse(&text);
        let indexed = t.elapsed();
        eprintln!(
            "reader: {name} {mb:.0} MB; parse (head read, tail indexed, {} blocks): {:.0} ms, {:.0} MB/s",
            lazy.indexed(),
            indexed.as_secs_f64() * 1e3,
            mb / indexed.as_secs_f64()
        );
        let cut = text.len().min(200_000_000);
        let cut = text[..cut].rfind('\n').map_or(cut, |i| i + 1);
        let t = std::time::Instant::now();
        let eager = Log::parse_eager(&text[..cut]);
        let read = t.elapsed();
        let fields = eager.arena.borrow().fields.len();
        let nodes = eager.arena.borrow().nodes.len();
        eprintln!(
            "reader: eager read of {:.0} MB: {:.0} ms, {:.0} MB/s, {nodes} blocks, {fields} fields",
            cut as f64 / 1e6,
            read.as_secs_f64() * 1e3,
            cut as f64 / 1e6 / read.as_secs_f64()
        );
        let t = std::time::Instant::now();
        let mut found = 0usize;
        let mut asked = 0usize;
        for id in 0..nodes as u32 {
            let b = Block {
                log: &eager,
                node: id,
            };
            for key in ["who", "z_internal", "flags", "no_such_key"] {
                asked += 1;
                found += usize::from(b.get(key).is_some());
            }
        }
        let got = t.elapsed();
        eprintln!(
            "reader: {asked} gets, {found} found: {:.0} ms, {:.0} ns a get",
            got.as_secs_f64() * 1e3,
            got.as_secs_f64() * 1e9 / asked as f64
        );
    }
}
