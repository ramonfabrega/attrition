//! The gamelog diff: the original's per-frame dump against the simulation.
//!
//! Phase 3's score is ticks before divergence. This is the harness that
//! produces it: [`build_sim`] stands a `sim::Sim` up from a start-of-game
//! dump ([`crate::gamelog::Initial`]) with the loaded types
//! ([`crate::load::Loaded`]), and [`run`] steps it frame by frame against the
//! dump's `FRAME n` blocks, comparing what both sides hold.
//!
//! # What it can see today, and what it cannot
//!
//! At detail level 0 the original writes, per unit per frame, the object base
//! — owner, object number, `x_internal`/`y_internal`/`z_internal` — and per
//! leader its `score` and flags. So the comparison is **positions of units
//! keyed by `(who, o)`**, and the score is reported but not matched (the
//! simulation has no score yet). The per-frame `GUY` blocks are empty, the
//! leaders carry no goods, and buildings are not written per frame under the
//! categories the logged runs enabled; `DUMP_ALL=1` is the untried lever for
//! more (`docs/ORACLE.md`).
//!
//! And the simulation has no AI and sees no orders: in the logged runs the
//! human's units stand still and the AI's move as soon as it decides to, so
//! the honest expectation is that player 0 matches for as long as the human
//! did nothing and the AI player diverges the frame its first order lands.
//! That is still worth running — it proves the ids, the types, the world
//! scale and the step cadence agree end to end — and it is the scaffold the
//! order stream plugs into when the recorded-game container is read.

use crate::gamelog::{Frame, Initial, Log, Pos as LogPos, UnitDump};
use crate::load::Loaded;
use sim::{Pos, Sim, Tuning, Unit, World};

#[cfg(test)]
mod adler_solve;
#[cfg(test)]
mod airbase_melee;
#[cfg(test)]
mod american_enlightenment_pair;
#[cfg(test)]
mod american_industrial_pair;
#[cfg(test)]
mod american_information_pair;
#[cfg(test)]
mod american_lakes_word;
#[cfg(test)]
mod american_modern_pair;
#[cfg(test)]
mod american_word;
#[cfg(test)]
mod audit;
#[cfg(test)]
mod aztec_alltech_pair;
#[cfg(test)]
mod aztec_ancient_pair;
#[cfg(test)]
mod aztec_medieval_pair;
#[cfg(test)]
pub(crate) mod aztec_modern_pair;
#[cfg(test)]
mod aztec_word;
#[cfg(test)]
mod bantu_ancient_pair;
#[cfg(test)]
mod bantu_medieval_pair;
#[cfg(test)]
mod bantu_modern_pair;
#[cfg(test)]
mod bantu_word;
#[cfg(test)]
mod battery;
#[cfg(test)]
mod british_classical_pair;
#[cfg(test)]
mod british_enlightenment_pair;
#[cfg(test)]
mod british_industrial_pair;
#[cfg(test)]
mod british_medieval_pair;
#[cfg(test)]
mod british_modern_pair;
mod build;
#[cfg(test)]
mod checksum_frames;
#[cfg(test)]
mod checksum_lines;
#[cfg(test)]
mod chinese_enlightenment_pair;
#[cfg(test)]
mod chinese_gunpowder_pair;
#[cfg(test)]
mod chinese_industrial_pair;
#[cfg(test)]
mod chinese_medieval_pair;
#[cfg(test)]
mod chinese_modern_pair;
mod city;
#[cfg(test)]
mod classical_melee;
#[cfg(test)]
mod corpse_melee;
mod corrections;
#[cfg(test)]
mod coverage_pair;
#[cfg(test)]
mod diplomacy_take;
#[cfg(test)]
mod dutch_medieval_pair;
#[cfg(test)]
mod dutch_sahara_word;
#[cfg(test)]
mod dutch_word;
#[cfg(test)]
mod egyptian_classical_pair;
#[cfg(test)]
mod egyptian_gunpowder_pair;
#[cfg(test)]
mod egyptian_industrial_pair;
#[cfg(test)]
mod egyptian_information_pair;
#[cfg(test)]
mod egyptian_modern_pair;
#[cfg(test)]
mod egyptian_word;
mod endpoint;
mod floors;
#[cfg(test)]
mod french_classical_pair;
#[cfg(test)]
mod french_enlightenment_pair;
#[cfg(test)]
mod french_information_pair;
#[cfg(test)]
mod french_medieval_pair;
#[cfg(test)]
mod french_word;
mod game_end;
#[cfg(test)]
mod german_alltech_pair;
#[cfg(test)]
mod german_ancient_pair;
#[cfg(test)]
mod german_industrial_moderate_pair;
#[cfg(test)]
mod german_industrial_pair;
#[cfg(test)]
mod german_modern_pair;
#[cfg(test)]
mod german_sahara_word;
#[cfg(test)]
mod german_word;
#[cfg(test)]
mod golden;
#[cfg(test)]
mod greek_classical_pair;
#[cfg(test)]
mod greek_enlightenment_pair;
#[cfg(test)]
mod greek_gunpowder_pair;
#[cfg(test)]
mod greek_medieval_pair;
#[cfg(test)]
mod greek_word;
#[cfg(test)]
mod gunpowder_melee;
/// The order arms a scored game enters (item 5513).
#[cfg(test)]
mod handlers;
mod harness;
#[cfg(test)]
mod held_all;
#[cfg(test)]
mod held_eighteenth;
#[cfg(test)]
mod held_fortieth;
#[cfg(test)]
mod held_forty_fifth;
#[cfg(test)]
mod held_forty_first;
#[cfg(test)]
mod held_forty_fourth;
#[cfg(test)]
mod held_forty_second;
#[cfg(test)]
mod held_forty_sixth;
#[cfg(test)]
mod held_forty_third;
#[cfg(test)]
mod held_fought;
/// The terms of the forty-third to the forty-sixth, with their gates (items 5671,
/// 5691, 5709 and 5726).
#[cfg(test)]
mod held_gates;
/// Every leaf read off a held-out row, by its row (item 5784).
#[cfg(test)]
mod held_leaves;
#[cfg(test)]
mod held_nineteenth;
/// The human who gives every order (item 5522).
#[cfg(test)]
pub(crate) mod held_orders;
#[cfg(test)]
pub(crate) mod held_out;
#[cfg(test)]
mod held_probe;
#[cfg(test)]
mod held_rows;
#[cfg(all(test, feature = "seam-count"))]
mod held_seams;
#[cfg(test)]
mod held_seventeenth;
#[cfg(test)]
mod held_sixteenth;
#[cfg(test)]
mod held_thirtieth;
#[cfg(test)]
mod held_thirty_eighth;
#[cfg(test)]
mod held_thirty_fifth;
#[cfg(test)]
mod held_thirty_first;
#[cfg(test)]
mod held_thirty_fourth;
#[cfg(test)]
mod held_thirty_ninth;
#[cfg(test)]
mod held_thirty_second;
#[cfg(test)]
mod held_thirty_seventh;
#[cfg(test)]
mod held_thirty_sixth;
#[cfg(test)]
mod held_thirty_third;
#[cfg(test)]
mod held_twentieth;
#[cfg(test)]
mod held_twenty_eighth;
#[cfg(test)]
mod held_twenty_fifth;
#[cfg(test)]
mod held_twenty_first;
#[cfg(test)]
mod held_twenty_fourth;
#[cfg(test)]
mod held_twenty_ninth;
#[cfg(test)]
mod held_twenty_second;
#[cfg(test)]
mod held_twenty_seventh;
#[cfg(test)]
mod held_twenty_sixth;
#[cfg(test)]
mod held_twenty_third;
#[cfg(test)]
mod inca_classical_pair;
#[cfg(test)]
mod inca_enlightenment_pair;
#[cfg(test)]
mod inca_industrial_pair;
#[cfg(test)]
mod inca_sahara_word;
#[cfg(test)]
mod inca_word;
#[cfg(test)]
mod indian_enlightenment_pair;
#[cfg(test)]
mod indian_sahara_word;
#[cfg(test)]
mod indian_word;
#[cfg(test)]
mod information_melee;
#[cfg(test)]
mod iroquois_ancient_pair;
#[cfg(test)]
mod iroquois_enlightenment_pair;
#[cfg(test)]
mod iroquois_sahara_word;
#[cfg(test)]
mod iroquois_word;
#[cfg(test)]
mod japanese_ancient_pair;
#[cfg(test)]
mod japanese_enlightenment_pair;
#[cfg(test)]
mod japanese_gunpowder_pair;
#[cfg(test)]
mod japanese_industrial_pair;
#[cfg(test)]
mod japanese_medieval_pair;
#[cfg(test)]
mod japanese_modern_pair;
#[cfg(test)]
mod japanese_word;
#[cfg(test)]
mod korean_ancient_pair;
#[cfg(test)]
mod korean_classical_pair;
#[cfg(test)]
mod korean_medieval_pair;
#[cfg(test)]
mod korean_word;
#[cfg(test)]
mod lakota_enlightenment_pair;
#[cfg(test)]
mod lakota_gunpowder_pair;
#[cfg(test)]
mod lakota_medieval_pair;
#[cfg(test)]
mod lakota_pair;
#[cfg(test)]
mod lakota_word;
#[cfg(test)]
mod leader;
#[cfg(test)]
mod maya_ancient_pair;
#[cfg(test)]
mod maya_information_pair;
#[cfg(test)]
mod maya_word;
#[cfg(test)]
mod mesa_game;
#[cfg(test)]
mod minted;
#[cfg(test)]
mod mongol_classical_pair;
#[cfg(test)]
mod mongol_enlightenment_pair;
#[cfg(test)]
mod mongol_gunpowder_pair;
#[cfg(test)]
mod mongol_medieval_pair;
#[cfg(test)]
mod mongol_pair;
#[cfg(test)]
mod negotiated;
pub mod oracle;
mod order;
#[cfg(test)]
mod persian_classical_pair;
#[cfg(test)]
mod persian_gunpowder_pair;
#[cfg(test)]
mod persian_medieval_pair;
#[cfg(test)]
mod persian_word;
#[cfg(test)]
mod pivot_tables;
#[cfg(test)]
mod recording_orders;
mod report;
#[cfg(test)]
mod roman_classical_pair;
#[cfg(test)]
mod roman_gunpowder_pair;
#[cfg(test)]
mod roman_medieval_pair;
#[cfg(test)]
mod roman_modern_pair;
#[cfg(test)]
mod roman_word;
#[cfg(test)]
mod russian_gunpowder_pair;
#[cfg(test)]
mod russian_information_pair;
#[cfg(test)]
mod russian_medieval_pair;
#[cfg(test)]
mod russian_modern_pair;
#[cfg(test)]
mod russian_word;
#[cfg(test)]
mod sahara_coverage;
#[cfg(test)]
mod sahara_mongol;
#[cfg(test)]
mod sahara_toughest;
pub mod sample;
#[cfg(test)]
mod sea_melee;
#[cfg(test)]
mod second;
mod setup;
mod shutdown;
#[cfg(test)]
mod slots;
#[cfg(test)]
mod spanish_classical_pair;
#[cfg(test)]
mod spanish_east_word;
#[cfg(test)]
mod spanish_gunpowder_pair;
#[cfg(test)]
mod spanish_industrial_pair;
#[cfg(test)]
mod spanish_information_pair;
#[cfg(test)]
mod spanish_lakes_word;
#[cfg(test)]
mod spanish_modern_pair;
#[cfg(test)]
mod spanish_word;
mod start;
#[cfg(test)]
mod start_walk;
#[cfg(test)]
mod survey_mint;
#[cfg(test)]
mod third;
#[cfg(test)]
mod third_pair;
#[cfg(test)]
mod transfer;
#[cfg(test)]
mod turkish_enlightenment_pair;
#[cfg(test)]
mod turkish_information_pair;
#[cfg(test)]
mod turkish_word;
/// The declared games whose takes are one (item 5473).
#[cfg(test)]
mod twins;
mod unit;
#[cfg(test)]
mod walk_coverage;

#[cfg(test)]
mod ammo;
#[cfg(test)]
mod army;
#[cfg(test)]
pub(crate) mod cant_reach;
#[cfg(test)]
mod corpus_floor;
#[cfg(test)]
mod coverage;
#[cfg(test)]
pub(crate) mod coverage_rows;
#[cfg(test)]
pub(crate) mod drawn_games;
#[cfg(test)]
pub(crate) mod testkit;
#[cfg(test)]
mod world;

/// **The compared recorder** — parked 527, built in the fourteenth Fable
/// pass (2026-09-25). `gamelog::reads` says which keys a parse *asked a
/// block for*; the coverage pin holds that against the dump's own keys and
/// stops at "parsed". Five landings in two tranches turned on the gap
/// after it: a field parsed and never compared (`o_up`, read once at
/// stand-up, 523), units linked on `(who, o)` with their numbers never
/// compared (617), a building the dump held and the crate counted rather
/// than noted (644), a comparison against a literal (661), a widening
/// silent on the word's own block (642). A read is not a comparison, and
/// nothing measured the difference.
///
/// This records the other half: every site of the shared instrument —
/// [`harness::compare`], [`order::compare_orders`] and
/// [`harness::widen_block`] — notes the `Record.field` it compared with
/// **both sides present**, and `coverage`'s pin holds the parser's own
/// records against what arrived. A field whose comparison is gated on
/// the position, the detail level or the other side's presence registers
/// only on the frames it actually ran, which is the point.
///
/// Recording is per thread and off unless a test starts it, so the walk
/// pays one thread-local check per site.
pub(crate) mod compared {
    use std::cell::RefCell;
    use std::collections::{BTreeSet, HashMap, HashSet};
    use std::hash::{BuildHasherDefault, Hash, Hasher};

    #[derive(Default)]
    struct FxHasher(u64);
    impl FxHasher {
        #[inline]
        fn mix(&mut self, word: u64) {
            self.0 = (self.0.rotate_left(5) ^ word).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
    }
    impl Hasher for FxHasher {
        #[inline]
        fn write(&mut self, bytes: &[u8]) {
            let (chunks, rem) = bytes.as_chunks::<8>();
            for &chunk in chunks {
                self.mix(u64::from_ne_bytes(chunk));
            }
            if !rem.is_empty() {
                let mut tail = 0u64;
                for (i, &b) in rem.iter().enumerate() {
                    tail |= u64::from(b) << (i * 8);
                }
                self.mix(tail);
            }
        }
        #[inline]
        fn write_usize(&mut self, i: usize) {
            self.mix(i as u64);
        }
        #[inline]
        fn write_u64(&mut self, i: u64) {
            self.mix(i);
        }
        #[inline]
        fn finish(&self) -> u64 {
            self.0
        }
    }
    type FxBuildHasher = BuildHasherDefault<FxHasher>;

    // Addresses are only internal identities of immutable, static schema strings.
    // Different allocations with equal text may occupy separate entries; labels()
    // normalizes them by value. Include lengths so shared-prefix slices stay distinct.
    #[derive(Clone, Copy)]
    struct Field(&'static str, &'static str);
    impl PartialEq for Field {
        fn eq(&self, other: &Self) -> bool {
            std::ptr::eq(self.0, other.0) && std::ptr::eq(self.1, other.1)
        }
    }
    impl Eq for Field {}
    impl Hash for Field {
        fn hash<H: Hasher>(&self, state: &mut H) {
            self.0.as_ptr().hash(state);
            self.0.len().hash(state);
            self.1.as_ptr().hash(state);
            self.1.len().hash(state);
        }
    }
    struct Fields {
        fast: HashSet<Field, FxBuildHasher>,
        tree: BTreeSet<(&'static str, &'static str)>,
        legacy: bool,
        verify: bool,
    }
    impl Default for Fields {
        fn default() -> Self {
            Self {
                fast: HashSet::default(),
                tree: BTreeSet::new(),
                legacy: std::env::var_os("RON_DISABLE_FAST_COMPARE_NOTES").is_some(),
                verify: std::env::var_os("RON_VERIFY_COMPARE_NOTES").is_some(),
            }
        }
    }
    impl Fields {
        fn insert(&mut self, pair: (&'static str, &'static str)) {
            if !self.legacy {
                self.fast.insert(Field(pair.0, pair.1));
            }
            if self.legacy || self.verify {
                self.tree.insert(pair);
            }
        }
        #[cfg(test)]
        fn iter(&self) -> impl Iterator<Item = (&'static str, &'static str)> {
            self.fast
                .iter()
                .map(|p| (p.0, p.1))
                .chain(self.tree.iter().copied())
        }
    }
    thread_local! {
        static ON: RefCell<Option<Fields>> = const { RefCell::new(None) };
    }

    #[cfg(test)]
    pub(crate) fn start() {
        ON.with(|r| *r.borrow_mut() = Some(Fields::default()));
        MASKS.with(|r| *r.borrow_mut() = Some(Masks::default()));
    }

    /// Allocate the public field labels once per unique field, at the boundary.
    #[cfg(test)]
    fn labels(fields: &Fields) -> BTreeSet<String> {
        if fields.verify && !fields.legacy {
            let fast: BTreeSet<_> = fields
                .fast
                .iter()
                .map(|p| format!("{}.{}", p.0, p.1))
                .collect();
            let tree: BTreeSet<_> = fields
                .tree
                .iter()
                .map(|(r, f)| format!("{r}.{f}"))
                .collect();
            assert_eq!(fast, tree, "complete comparison registration sets differ");
        }
        fields
            .iter()
            .map(|(record, field)| format!("{record}.{field}"))
            .collect()
    }

    #[cfg(test)]
    pub(crate) fn stop() -> BTreeSet<String> {
        MASKS.with(|r| r.borrow_mut().take());
        ON.with(|r| labels(&r.borrow_mut().take().unwrap_or_default()))
    }

    /// Audit a walk independently, then merge its notes into the outer recorder.
    #[cfg(test)]
    pub(crate) fn recorded<R>(walk: impl FnOnce() -> R) -> (R, BTreeSet<String>) {
        let outer = ON.with(|r| r.replace(Some(Fields::default())));
        let result = walk();
        let notes = ON.with(|r| r.borrow_mut().take().unwrap_or_default());
        ON.with(|r| {
            *r.borrow_mut() = outer.map(|mut seen| {
                for pair in notes.iter() {
                    seen.insert(pair);
                }
                seen
            });
        });
        (result, labels(&notes))
    }

    /// Records are static schema names; no fixture text is retained.
    /// Both sides must still be present before callers note a comparison.
    pub(crate) fn note(record: &'static str, fields: &[&'static str]) {
        ON.with(|r| {
            if let Some(s) = r.borrow_mut().as_mut() {
                for &field in fields {
                    s.insert((record, field));
                }
            }
        });
    }

    /// **The bits of a mask word, and the dump keys no row reads** (Loop
    /// 3956, 3957). A key leaves `coverage::UNREAD` when any parser reads
    /// it and leaves the compared pin when any site compares it, so a mask
    /// word compared on one bit reads compared on all of them, and a
    /// leader key emitted for one index range reads compared for every
    /// index. Beside the field registry this keeps, per `(record, field)`
    /// mask word, the union of the dump's values on the records the
    /// comparator walks and the union of the bits its sites compare; and
    /// per `(record, key)` the dump keys the leader comparator skipped
    /// because the crate emits no row for them. Off unless [`start`] ran,
    /// like the registry; [`recorded`] leaves it alone, so a nested audit
    /// adds to the outer walk's union.
    #[derive(Default)]
    struct Masks {
        words: HashMap<Field, (u64, u64), FxBuildHasher>,
        #[cfg(test)]
        skipped: HashMap<&'static str, HashSet<String, FxBuildHasher>, FxBuildHasher>,
    }
    thread_local! {
        static MASKS: RefCell<Option<Masks>> = const { RefCell::new(None) };
    }

    /// Whether a walk is being recorded — a site that must loop to
    /// register asks first.
    pub(crate) fn on() -> bool {
        MASKS.with(|r| r.borrow().is_some())
    }

    /// The dump's own value of a mask word, on a record the comparator
    /// walks: every bit it holds is a bit some row must read. The words
    /// are the original's 32-bit fields, and one printed signed (a city's
    /// `city_flags` with its top bit set) would otherwise sign-extend into
    /// thirty-two bits no field has.
    pub(crate) fn word(record: &'static str, field: &'static str, theirs: i64) {
        MASKS.with(|r| {
            if let Some(m) = r.borrow_mut().as_mut() {
                m.words.entry(Field(record, field)).or_default().0 |= u64::from(theirs as u32);
            }
        });
    }

    /// The bits of a mask word a comparison read, with both sides present.
    pub(crate) fn bits(record: &'static str, field: &'static str, mask: i64) {
        MASKS.with(|r| {
            if let Some(m) = r.borrow_mut().as_mut() {
                m.words.entry(Field(record, field)).or_default().1 |= mask as u64;
            }
        });
    }

    /// A dump key of `record` the comparator skipped: the crate emits no
    /// row under that name.
    #[cfg(test)]
    pub(crate) fn skipped(record: &'static str, key: &str) {
        MASKS.with(|r| {
            if let Some(m) = r.borrow_mut().as_mut() {
                let set = m.skipped.entry(record).or_default();
                if !set.contains(key) {
                    set.insert(key.to_string());
                }
            }
        });
    }

    /// `(record.field → (bits the dump set, bits a comparison read))` and
    /// the skipped `(record, key)` pairs, sorted; stops the mask recorder.
    #[cfg(test)]
    #[allow(clippy::type_complexity)]
    pub(crate) fn stop_masks() -> (
        std::collections::BTreeMap<String, (u64, u64)>,
        BTreeSet<(String, String)>,
    ) {
        let m = MASKS.with(|r| r.borrow_mut().take().unwrap_or_default());
        let mut words: std::collections::BTreeMap<String, (u64, u64)> =
            std::collections::BTreeMap::new();
        for (Field(r, f), (dump, read)) in m.words {
            let entry = words.entry(format!("{r}.{f}")).or_default();
            entry.0 |= dump;
            entry.1 |= read;
        }
        let mut skipped = BTreeSet::new();
        for (r, keys) in m.skipped {
            for k in keys {
                skipped.insert((r.to_string(), k));
            }
        }
        (words, skipped)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn static_identity_preserves_equal_text_and_distinct_prefix_slices() {
            static A: [u8; 8] = *b"UnitDump";
            static B: [u8; 8] = *b"UnitDump";
            let a = std::str::from_utf8(&A).unwrap();
            let b = std::str::from_utf8(&B).unwrap();
            let mut fields = Fields {
                verify: true,
                legacy: false,
                ..Fields::default()
            };
            for record in [a, b, "UnitDump", &"UnitDumpExtra"[..8]] {
                for field in ["angle", &"angle"[..1], "pos", "angle"] {
                    fields.insert((record, field));
                }
            }
            assert_eq!(
                labels(&fields),
                BTreeSet::from([
                    "UnitDump.angle".into(),
                    "UnitDump.a".into(),
                    "UnitDump.pos".into()
                ])
            );
            let mut legacy = Fields {
                legacy: true,
                verify: false,
                ..Fields::default()
            };
            for pair in fields.iter() {
                legacy.insert(pair);
            }
            assert_eq!(labels(&fields), labels(&legacy));
        }
        #[test]
        #[should_panic(expected = "complete comparison registration sets differ")]
        fn recorder_audit_rejects_a_missing_registration() {
            let mut fields = Fields {
                verify: true,
                legacy: false,
                ..Fields::default()
            };
            fields.insert(("Guy", "pos"));
            fields.fast.clear();
            let _ = labels(&fields);
        }
        #[test]
        fn interned_pairs_match_the_original_string_set_and_nested_recording() {
            let rows = [
                ("Guy", &["angle", "pos", "angle"][..]),
                ("UnitDump", &["pos", "who"][..]),
                ("Guy", &[][..]),
            ];
            let mut legacy = BTreeSet::new();
            start();
            for _ in 0..10 {
                for (record, fields) in rows {
                    note(record, fields);
                    for field in fields {
                        legacy.insert(format!("{record}.{field}"));
                    }
                }
            }
            assert_eq!(stop(), legacy);
            note("Ignored", &["off"]);
            assert!(stop().is_empty());
            start();
            note("Outer", &["field"]);
            let (value, inner) = recorded(|| {
                note("Inner", &["field"]);
                42
            });
            assert_eq!(value, 42);
            assert_eq!(inner, BTreeSet::from(["Inner.field".into()]));
            assert_eq!(
                stop(),
                BTreeSet::from(["Outer.field".into(), "Inner.field".into()])
            );
        }
    }
}

pub use build::*;
pub use city::*;
pub use corrections::*;
pub use endpoint::*;
pub use floors::*;
pub use harness::*;
pub use order::*;
pub use report::*;
pub use setup::*;
pub use shutdown::*;
pub use start::*;
pub use unit::*;
