//! **The held-out battery** (DECISIONS 61 §6, item 1465): lobbies no scored
//! word shares a nation, a map and a difficulty with, each walked once from
//! the first try and scored by the frame its draw stream first parts on.
//!
//! **A measure, a floor since the thirty-ninth steer, and never debugged
//! against.** The numbers in [`BATTERY`] are not in `FLOORS`, `AI_WORDS` or
//! the handoff's scoreboard; no item names a battery word, and a parting
//! here that tempts a fix is parked, not built. The pass reads them with
//! `cargo test --release -p rondata battery_measure -- --ignored --nocapture`
//! and re-pins what moved. Two tests run in every gate: the identity test,
//! so a lobby that stopped being held out (a scored word moved onto its
//! nation, map and difficulty) fails it; and [`battery_floors_hold`]
//! (DECISIONS 77, Ramon's steer of 2026-10-17), so a landing that lowers an
//! unseen lobby's first-try frame — a regression on a game nobody tuned
//! for — is red in its own gate instead of found at the next pass. Nobody
//! reads the lobby's dump for it: the lane finds a fix that does not lower
//! it, or re-pins the lobby down in the same landing with the item in the
//! comment and a `FABLE:` row, and the pass rules.
//!
//! The start sibling is the map's existing `DUMP_ALL` start — heights,
//! herds and goods do not depend on the AI's nation or difficulty — and the
//! long trace is the lobby's own, in run600's shape (`cover=0`, the setup
//! and closing records explicit). `docs/AI.md` §125 has the lobbies, the
//! census rows each should enter, and the first numbers.

use super::testkit::*;
use super::*;
use crate::testenv::dump;

/// One held-out lobby: human Nubians (tribe 4) against `ai_tribe` at
/// `difficulty`, seed 12345.
pub(crate) struct Lobby {
    pub name: &'static str,
    pub map_style: i32,
    pub ai_tribe: i32,
    pub difficulty: i32,
    /// The sibling that supplies heights, herds and goods: a scored lobby's
    /// start dump on the same map.
    pub start: &'static str,
    pub long: (&'static str, &'static str),
    /// The trace's last frame: the frame the game ended on.
    pub length: i64,
    /// The measure, first try: the frame the draw count first parts on,
    /// and the frame the draw sequence first parts on.
    pub count: i64,
    pub sequence: i64,
}

/// The lobbies the scored words use, `(map_style, ai_tribe, difficulty)`,
/// read off every gamelog on the disk's `GAME INFO` (item 1465's survey):
/// the first pair's British at Easiest, the second's at Toughest, the third's
/// French at Toughest, and the old held-out map's.
pub(crate) const SCORED_LOBBIES: &[(i32, i32, i32)] = &[
    (14, 11, 0),
    (18, 11, 0),
    (7, 11, 0),
    // Also the British at a held Modern age, Great Lakes at Toughest
    // (item 3752, `diff::british_modern_pair`): entered here, not minted,
    // as the Enlightenment pair shares the second pair's `(18, 11, 5)`;
    // no held-age British pair holds it, and the battery fields no
    // British.
    (14, 11, 5),
    (18, 11, 5),
    (7, 11, 5),
    (14, 10, 5),
    (18, 10, 5),
    (9, 11, 0),
    // The coverage pair's (item 1466): Persians at Toughest, East Indies.
    (18, 23, 5),
    // The same lobby on Great Sahara (item 1538).
    (7, 23, 5),
    // Great Sahara in the successor pair's lobby (item 2107).
    (7, 17, 3),
    // The peace pair's (item 2320): the Lakota at Difficulty 3, East Indies.
    (18, 19, 3),
    // The battery's first lobby, promoted to the AI word (item 2904,
    // DECISIONS 72): the Germans at Difficulty 3, East Indies.
    (18, 12, 3),
    // The battery's lowest lobby after the Germans closed, promoted to the
    // AI word (item 3107, DECISIONS 72): the Iroquois at Difficulty 3,
    // Great Lakes.
    (14, 18, 3),
    // The battery's lowest lobby after item 3306 closed the Iroquois,
    // promoted to the AI word (item 3318, DECISIONS 72, 83): the Spanish at
    // Difficulty 3, Great Sahara.
    (7, 9, 3),
    // The battery's lowest lobby after item 3306's booking, promoted to the
    // AI word (item 3314, DECISIONS 72, 83): the Romans at Difficulty 2,
    // East Indies.
    (18, 6, 2),
    // The battery's lowest lobby after item 3322's booking beside the
    // Greeks, promoted to the AI word (item 3329, DECISIONS 72, 83): the
    // Dutch at Difficulty 4, East Indies.
    (18, 22, 4),
    // The battery's lowest lobby after item 3318 closed the Spanish,
    // promoted to the AI word (item 3326, DECISIONS 72, 83): the Greeks at
    // Difficulty 1, Great Sahara.
    (7, 5, 1),
    // The battery's lowest lobby after item 3326 closed the Greeks,
    // promoted to the AI word (item 3331, DECISIONS 72, 83): the Japanese
    // at Difficulty 1, Great Sahara.
    (7, 15, 1),
    // The battery's lowest open lobby on the measure of `987c4c33`,
    // promoted to the AI word (item 3332, DECISIONS 72, 83): the Egyptians
    // at Difficulty 4, Great Sahara.
    (7, 7, 4),
    // The battery's lowest open lobby once item 3336 closed the Egyptians,
    // promoted to the AI word (item 3338, DECISIONS 72, 83): the Maya at
    // Difficulty 4, Great Sahara.
    (7, 1, 4),
    // The battery's lowest lobby after item 3333 closed the Dutch, promoted
    // to the AI word (item 3335, DECISIONS 72, 83): the Indians at
    // Difficulty 2, East Indies.
    (18, 21, 2),
    // The battery's lowest open lobby once item 3338 closed the Maya,
    // promoted to the AI word (item 3343, DECISIONS 72, 83): the Bantu at
    // Difficulty 4, Great Sahara.
    (7, 3, 4),
    // The battery's lowest open lobby after item 3340 closed the Indians,
    // the Maya being item 3338's, promoted to the AI word (item 3342,
    // DECISIONS 72, 83): the Russians at Difficulty 2, Great Lakes.
    (14, 13, 2),
    // The battery's second open lobby once item 3343 closed the Bantu,
    // promoted to the AI word (item 3347, DECISIONS 72, 83, 84): the French
    // at Difficulty 4, Great Sahara.
    (7, 10, 4),
    // The battery's lowest open lobby once item 3343 closed the Bantu,
    // promoted to the AI word (item 3345, DECISIONS 72, 83, 84): the Lakota
    // at Difficulty 2, Great Lakes.
    (14, 19, 2),
    // The battery's lowest open lobby once item 3345 closed the Lakota,
    // promoted to the AI word (item 3355, DECISIONS 72, 83, 84): the
    // Persians at Difficulty 2, Great Lakes.
    (14, 23, 2),
    // The battery's lowest open lobby on the measure of `3eb2c76c`,
    // promoted to the AI word (item 3360, DECISIONS 72, 83, 84): the Inca
    // at Difficulty 3, East Indies.
    (18, 2, 3),
    // The battery's lowest open lobby once item 3359 closed the French, the
    // Inca being item 3360's, promoted to the AI word (item 3361, DECISIONS
    // 72, 83, 84): the Aztecs at Difficulty 2, Great Sahara.
    (7, 0, 2),
    // The battery's lowest open lobby on the measure of `9e63ec11`,
    // promoted to the AI word (item 3367, DECISIONS 72, 83, 84): the
    // Spanish at Difficulty 3, East Indies.
    (18, 9, 3),
    // The battery's next open lobby once item 3361 closed the Aztecs, the
    // Inca being item 3360's, promoted to the AI word (item 3365, DECISIONS
    // 72, 83, 84): the Koreans at Difficulty 3, Great Sahara.
    (7, 16, 3),
    // The battery's lowest open lobby on the measure of `efc5d4c1`, the
    // Spanish being item 3367's, promoted to the AI word (item 3369,
    // DECISIONS 72, 83, 84): the Dutch at Difficulty 3, Great Sahara.
    (7, 22, 3),
    // The battery's lowest open lobby on the measure of `ac79accd`, the
    // Americans being item 3374's, promoted to the AI word (item 3375,
    // DECISIONS 72, 83, 84): the Iroquois at Difficulty 3, Great Sahara.
    (7, 18, 3),
    // The battery's lowest open lobby on the measure of `13bebf18`, the
    // Dutch being item 3369's, promoted to the AI word (item 3374,
    // DECISIONS 72, 83, 84): the Americans at Difficulty 1, East Indies.
    (18, 20, 1),
    // The battery's lowest open lobby on the measure of `56f23ba5`, the
    // Iroquois being item 3375's, promoted to the AI word (item 3378,
    // DECISIONS 72, 83, 84): the Germans at Difficulty 3, Great Sahara.
    (7, 12, 3),
    // The battery's lowest open lobby on the measure of `bb82188d`, the
    // Turks being item 3380's, promoted to the AI word (item 3383,
    // DECISIONS 72, 83, 84): the Indians at Difficulty 3, Great Sahara.
    (7, 21, 3),
    // The battery's lowest open lobby on the measure of `60438302`, the
    // Americans at Great Lakes being item 3384's, promoted to the AI word
    // (item 3385, DECISIONS 72, 83, 84): the Inca at Difficulty 3, Great
    // Sahara.
    (7, 2, 3),
    // The battery's second open lobby on the measure of `56f23ba5`, the
    // Germans being item 3378's, promoted to the AI word (item 3380,
    // DECISIONS 72, 83, 84): the Turks at Difficulty 4, Great Lakes.
    (14, 8, 4),
    // The battery's lowest open lobby on the measure of `689ddb67`, the
    // Indians being item 3383's, promoted to the AI word (item 3384,
    // DECISIONS 72, 83, 84): the Americans at Difficulty 4, Great Lakes.
    (14, 20, 4),
    // The battery's lowest open lobby on the measure of `02005991`, the Inca
    // at Great Sahara being item 3385's, promoted to the AI word (item 3390,
    // DECISIONS 72, 83, 84): the Spanish at Difficulty 4, Great Lakes.
    (14, 9, 4),
    // The first late-age pair (item 3506, DECISIONS 90): the Germans at
    // Toughest and All Technologies, East Indies.
    (18, 12, 5),
    // The Russians at a held Modern age, East Indies (item 3508, DECISIONS
    // 90): the first pair to hold one age.
    (18, 13, 5),
    // The Americans at a held Modern age, Great Sahara (item 3509,
    // DECISIONS 90): the land map's held-age pair.
    (7, 20, 3),
    // The Japanese at a held Industrial age, East Indies (item 3510,
    // DECISIONS 90).
    (18, 15, 5),
    // The Chinese at a held Industrial age, Great Sahara (item 3511).
    (7, 14, 3),
    // The British at a held Enlightenment age, East Indies (item 3512).
    (18, 11, 5),
    // The Greeks at a held Classical age, East Indies (item 3557): the
    // first pair below age 2.
    (18, 5, 5),
    // The Romans at a held Classical age, Great Sahara (item 3556): no
    // held-out game's triple (the battery's Romans are
    // `GreatLakesRomanTier2`, `(14, 6, 2)`).
    (7, 6, 5),
    // The Koreans from an Ancient start, East Indies (item 3559): the
    // held-out Koreans are `GreatSaharaKoreanTier3`, `(7, 16, 3)`.
    (18, 16, 5),
    // The Mongols at a held Classical age, Great Sahara (item 3558): no
    // held-out game's triple (the battery fields no Mongols), and not the
    // Mongols' Difficulty 3 pairs, `(18, 17, 3)` and `(7, 17, 3)`.
    (7, 17, 5),
    // The Chinese at a held Medieval age, Great Sahara (item 3560): no
    // held-out game's triple (the battery's Chinese are
    // `GreatLakesChineseTier1`, `(14, 14, 1)`), and not the Chinese
    // Industrial pair, `(7, 14, 3)`.
    (7, 14, 5),
    // The Lakota at a held Medieval age, East Indies (item 3561): no
    // held-out game's triple (the battery's Lakota are
    // `GreatSaharaLakotaTier2`, `(7, 19, 2)`; `GreatLakesLakotaTier2`'s
    // `(14, 19, 2)` is scored above), and not the peace pair, `(18, 19, 3)`.
    (18, 19, 5),
    // The Bantu from an Ancient start, East Indies (item 3562): no
    // held-out game's triple (the battery fields no Bantu), and not the
    // Bantu word's `GreatSaharaBantuTier4`, `(7, 3, 4)`, scored above.
    (18, 3, 5),
    // The Japanese at a held Gunpowder age, Great Sahara (item 3563): no
    // held-out game's triple (the battery fields no Japanese), not the AI
    // word `GreatSaharaJapaneseTier1`, `(7, 15, 1)`, and not the Japanese
    // Industrial pair, `(18, 15, 5)`.
    (7, 15, 5),
    // The Iroquois from an Ancient start, Great Sahara (item 3584): not the
    // held-out `GreatSaharaIroquoisTier3`, `(7, 18, 3)`, nor
    // `GreatLakesIroquoisTier3`'s `(14, 18, 3)` scored above — another
    // difficulty — and no other battery game's triple.
    (7, 18, 5),
    // The Egyptians at a held Classical age, East Indies (item 3585): not
    // the held-out `EastIndiesEgyptianTier3`, `(18, 7, 3)` — another
    // difficulty — nor `GreatSaharaEgyptianTier4`'s `(7, 7, 4)` scored above
    // — another map — and no other battery game's triple.
    (18, 7, 5),
    // The Spanish Classical pair's (item 3586): the Spanish at a held
    // Classical age, Difficulty 5, Great Sahara.
    (7, 9, 5),
    // The Maya Ancient pair's (item 3587): the Maya from an Ancient start,
    // Difficulty 5, East Indies.
    (18, 1, 5),
    // The German Ancient pair's (item 3596): the Germans from an Ancient
    // start, Difficulty 5, Great Sahara.
    (7, 12, 5),
    // The Korean Classical pair's (item 3601): the Koreans at a held
    // Classical age, Difficulty 5, Great Sahara — not the held-out
    // `GreatSaharaKoreanTier3`, `(7, 16, 3)`, another difficulty, nor the
    // Ancient-start pair's `(18, 16, 5)`, another map.
    (7, 16, 5),
    // The Aztec Ancient pair's (item 3604): the Aztecs from an Ancient
    // start, Difficulty 5, East Indies — not the held-out
    // `EastIndiesAztecTier1`, `(18, 0, 1)`, another difficulty, nor the
    // Great Sahara lobbies `(7, 0, 3)` (AllTech) and `(7, 0, 2)`.
    (18, 0, 5),
    // The Chinese Gunpowder pair's (item 3625): the Chinese at a held
    // Gunpowder age, Difficulty 5, East Indies — not the held-out
    // `GreatLakesChineseTier1`, `(14, 14, 1)`, nor the Great Sahara pairs
    // `(7, 14, 3)` and `(7, 14, 5)`, another map.
    (18, 14, 5),
    // The Egyptian Gunpowder pair's (item 3603): the Egyptians at a held
    // Gunpowder age, Difficulty 5, Great Sahara — not the scored
    // `GreatSaharaEgyptianTier4`, `(7, 7, 4)`, another difficulty, nor the
    // held-out `EastIndiesEgyptianTier3` `(18, 7, 3)` or the Classical
    // pair's `(18, 7, 5)`, another map.
    (7, 7, 5),
    // The Russians at a held Medieval age, Great Sahara (item 3605): the
    // held-out `GreatSaharaRussianTier4` is Difficulty 4.
    (7, 13, 5),
    // The Inca Classical pair's (item 3606): the Inca at a held Classical
    // age, Difficulty 5, East Indies — not the AI words
    // `EastIndiesIncaTier3`, `(18, 2, 3)`, another difficulty, nor
    // `GreatSaharaIncaTier3`, `(7, 2, 3)`; no battery game fields the Inca.
    (18, 2, 5),
    // The Inca Enlightenment pair's (item 3648): the Inca at a held
    // Enlightenment age, Difficulty 5, Great Sahara — not the AI word
    // `GreatSaharaIncaTier3`, `(7, 2, 3)`, another difficulty, nor
    // `EastIndiesIncaTier3` `(18, 2, 3)` or the Classical pair's
    // `(18, 2, 5)`, another map; no battery game fields the Inca.
    (7, 2, 5),
    // The Indian Enlightenment pair's (item 3649): the Indians at a held
    // Enlightenment age, Difficulty 5, East Indies — not the AI word
    // `EastIndiesIndianTier2`, `(18, 21, 2)`, another difficulty, nor
    // `GreatSaharaIndianTier3`, `(7, 21, 3)`, another map; no battery game
    // fields the Indians.
    (18, 21, 5),
    // The American Enlightenment pair's (item 3650): the Americans at a
    // held Enlightenment age, Difficulty 5, East Indies — not the AI word
    // `EastIndiesAmericanTier1`, `(18, 20, 1)`, another difficulty, nor
    // `GreatLakesAmericanTier4` `(14, 20, 4)` or the Modern pair's
    // `(7, 20, 3)`, another map; no battery game fields the Americans.
    (18, 20, 5),
    // The French Classical pair's (item 3607): the French at a held
    // Classical age, Difficulty 5, Great Sahara — not the AI word
    // `GreatSaharaFrenchTier4`, `(7, 10, 4)`, another difficulty, nor the
    // third pair's `(14, 10, 5)` and `(18, 10, 5)`, other maps; no battery
    // game fields the French.
    (7, 10, 5),
    // The Dutch Medieval pair's (item 3619): the Dutch at a held Medieval
    // age, Difficulty 5, East Indies — not the AI words
    // `EastIndiesDutchTier4`, `(18, 22, 4)`, another difficulty, nor
    // `GreatSaharaDutchTier3`, `(7, 22, 3)`; the held-out
    // `GreatLakesDutchTier4` is `(14, 22, 4)`, another map.
    (18, 22, 5),
    // The Roman Medieval pair's (item 3620): the Romans at a held Medieval
    // age, Difficulty 5, East Indies — not the AI word
    // `EastIndiesRomanTier2`, `(18, 6, 2)`, another difficulty, nor the
    // held-out `GreatLakesRomanTier2`, `(14, 6, 2)`, nor the Classical
    // pair's `(7, 6, 5)`, another map.
    (18, 6, 5),
    // The Mongol Gunpowder pair's (item 3623): the Mongols at a held
    // Gunpowder age, Difficulty 5, East Indies — not the successor pair's
    // `(18, 17, 3)`, another difficulty, nor `(7, 17, 3)` or the Classical
    // pair's `(7, 17, 5)`, another map; the battery fields no Mongols.
    (18, 17, 5),
    // The Bantu Medieval pair's (item 3624): the Bantu at a held Medieval
    // age, Difficulty 5, Great Sahara — not the AI word
    // `GreatSaharaBantuTier4`, `(7, 3, 4)`, another difficulty, nor the
    // Ancient-start pair's `(18, 3, 5)`, another map; the battery fields no
    // Bantu.
    (7, 3, 5),
    // The Greek Gunpowder pair's (item 3626): the Greeks at a held
    // Gunpowder age, Difficulty 5, Great Sahara — not the AI word
    // `GreatSaharaGreekTier1`, `(7, 5, 1)`, another difficulty, nor the
    // Classical pair's `(18, 5, 5)`, another map; the battery fields no
    // Greeks.
    (7, 5, 5),
    // The Spanish Gunpowder pair's (item 3627): the Spanish at a held
    // Gunpowder age, Difficulty 5, East Indies — not the AI word
    // `EastIndiesSpanishTier3`, `(18, 9, 3)`, another difficulty, nor the
    // Classical pair's `(7, 9, 5)`, another map; the battery fields no
    // Spanish.
    (18, 9, 5),
    // The Lakota Gunpowder pair's (item 3628): the Lakota at a held
    // Gunpowder age, Difficulty 5, Great Sahara — not the battery's
    // `GreatSaharaLakotaTier2`, `(7, 19, 2)`, another difficulty, nor the
    // AI word `GreatLakesLakotaTier2`, `(14, 19, 2)`, nor the Peace and
    // Medieval pairs' `(18, 19, 3)` and `(18, 19, 5)`, another map.
    (7, 19, 5),
    // The Iroquois Enlightenment pair's (item 3629): the Iroquois at a held
    // Enlightenment age, Difficulty 5, East Indies — not the AI words
    // `GreatLakesIroquoisTier3`, `(14, 18, 3)`, and
    // `GreatSaharaIroquoisTier3`, `(7, 18, 3)`, nor the Ancient-start
    // pair's `(7, 18, 5)`, another map; the battery fields no Iroquois.
    (18, 18, 5),
    // The Aztec Medieval pair's (item 3647): the Aztecs at a held Medieval
    // age, Difficulty 5, Great Sahara — not the AI word
    // `GreatSaharaAztecTier2`, `(7, 0, 2)`, nor the AllTech pair's
    // `(7, 0, 3)`, another difficulty, nor the Ancient-start pair's
    // `(18, 0, 5)`, another map; the battery's one Aztec game is the
    // held-out `EastIndiesAztecTier1`, `(18, 0, 1)`.
    (7, 0, 5),
    // The British at a held Classical age, East Indies, at difficulty 4
    // (item 3651): the first held-age pair below difficulty 5 on this map;
    // every other British triple is at 0 or 5, and the battery fields no
    // British.
    (18, 11, 4),
    // The Persians at a held Classical age, Great Lakes (item 3652): the
    // first held-age pair on Great Lakes — not the coverage and Medieval
    // pairs' `(18, 23, 5)` nor `(7, 23, 5)`, another map, nor the AI word
    // `GreatLakesPersianTier2`, `(14, 23, 2)`, another difficulty; the
    // battery fields no Persians.
    (14, 23, 5),
    // The Japanese at a held Medieval age, Great Lakes (item 3664): not the
    // Industrial and Ancient pairs' `(18, 15, 5)` nor the Gunpowder pair's
    // `(7, 15, 5)` nor the AI word `GreatSaharaJapaneseTier1`'s
    // `(7, 15, 1)`, each another map; the battery fields no Japanese.
    (14, 15, 5),
    // The Koreans at a held Medieval age, Great Lakes (item 3665): not the
    // Ancient-start pair's `(18, 16, 5)` nor the Classical pair's
    // `(7, 16, 5)`, another map, nor the held-out `GreatSaharaKoreanTier3`,
    // `(7, 16, 3)`; the battery fields no Koreans.
    (14, 16, 5),
    // The Germans at a held Industrial age, Great Lakes (item 3667): not
    // the All Technologies pair's `(18, 12, 5)` nor the Ancient-start
    // pair's `(7, 12, 5)`, another map, nor the held-out `(18, 12, 3)` and
    // `(7, 12, 3)`; the battery fields no Germans.
    (14, 12, 5),
    // The British at a held Industrial age, Great Sahara, at difficulty 4
    // (item 3668): not the Classical pair's `(18, 11, 4)`, another map;
    // every other British triple is at 0 or 5, and the battery fields no
    // British.
    (7, 11, 4),
    // The Americans at a held Industrial age, Great Sahara (item 3669):
    // not the Modern pair's `(7, 20, 3)`, another difficulty, nor the
    // Enlightenment pair's `(18, 20, 5)`, `(18, 20, 1)` or `(14, 20, 4)`,
    // other maps; the battery fields no Americans.
    (7, 20, 5),
    // The Russians at a held Gunpowder age, Great Lakes (item 3670): not
    // the AI word's `(14, 13, 2)`, another difficulty, nor the Modern and
    // Medieval pairs' `(18, 13, 5)` and `(7, 13, 5)`, other maps, nor the
    // held-out `GreatSaharaRussianTier4`'s `(7, 13, 4)`.
    (14, 13, 5),
    // The Romans at a held Gunpowder age, Great Lakes (item 3671): not the
    // held-out `GreatLakesRomanTier2`'s `(14, 6, 2)`, another difficulty,
    // nor the AI word's `(18, 6, 2)`, the Classical pair's `(7, 6, 5)` or
    // the Medieval pair's `(18, 6, 5)`, other maps.
    (14, 6, 5),
    // The French at a held Enlightenment age, East Indies, at difficulty 4
    // (item 3672): not the third pair's `(18, 10, 5)`, another difficulty,
    // nor its `(14, 10, 5)`, the Classical pair's `(7, 10, 5)` or the AI
    // word `GreatSaharaFrenchTier4`'s `(7, 10, 4)`, other maps; no battery
    // game fields the French.
    (18, 10, 4),
    // The Mongol Enlightenment pair's (item 3673): the Mongols at a held
    // Enlightenment age, Difficulty 5, Great Lakes — not the successor
    // pair's `(18, 17, 3)` or `(7, 17, 3)`, another difficulty, nor the
    // Classical pair's `(7, 17, 5)` or the Gunpowder pair's `(18, 17, 5)`,
    // another map; the battery fields no Mongols.
    (14, 17, 5),
    // The Greeks at a held Enlightenment age, Great Lakes (item 3674): not
    // the AI word `GreatSaharaGreekTier1`'s `(7, 5, 1)`, the Classical
    // pair's `(18, 5, 5)` or the Gunpowder pair's `(7, 5, 5)`, other maps;
    // no battery game fields the Greeks.
    (14, 5, 5),
    // The Lakota at a held Enlightenment age, Great Lakes (item 3695): not
    // the AI word `GreatLakesLakotaTier2`'s `(14, 19, 2)`, another
    // difficulty, nor the battery's `GreatSaharaLakotaTier2`, `(7, 19, 2)`,
    // the peace pair's `(18, 19, 3)`, the Medieval pair's `(18, 19, 5)` or
    // the Gunpowder pair's `(7, 19, 5)`, other maps.
    (14, 19, 5),
    // The Chinese at a held Enlightenment age, Great Lakes (item 3675): not
    // the held-out `GreatLakesChineseTier1`'s `(14, 14, 1)`, another
    // difficulty, nor the Medieval pair's `(7, 14, 5)`, the Industrial
    // pair's `(7, 14, 3)` or the Gunpowder pair's `(18, 14, 5)`, other maps.
    (14, 14, 5),
    // Item 3696: the Japanese at a held Enlightenment age on East Indies at
    // Hard (`diff::japanese_enlightenment_pair`), minted under rule (3) —
    // not the Ancient and Industrial pairs' `(18, 15, 5)`, this map at
    // another difficulty, nor the Medieval pair's `(14, 15, 5)`, the
    // Gunpowder pair's `(7, 15, 5)` or the AI word
    // `GreatSaharaJapaneseTier1`'s `(7, 15, 1)`, other maps; the battery
    // fields no Japanese.
    (18, 15, 4),
    // Item 3697: the Spanish at a held Industrial age on Great Lakes at
    // Toughest (`diff::spanish_industrial_pair`), minted under rule (3) —
    // not the held-out `GreatLakesSpanishTier4`'s `(14, 9, 4)`, this map
    // at another difficulty, nor `(7, 9, 3)`, `(7, 9, 5)`, `(18, 9, 3)` or
    // `(18, 9, 5)`, other maps; the battery fields no Spanish.
    (14, 9, 5),
    // Item 3698: the Persians at a held Gunpowder age on East Indies at
    // Hard (`diff::persian_gunpowder_pair`), minted under rule (3) — not
    // the coverage pair's and the Medieval pair's `(18, 23, 5)`, this map
    // at another difficulty, nor the Sahara coverage pair's `(7, 23, 5)`,
    // the Classical pair's `(14, 23, 5)` or the AI word
    // `GreatLakesPersianTier2`'s `(14, 23, 2)`, other maps; the battery
    // fields no Persians.
    (18, 23, 4),
    // Item 3699: the Inca at a held Industrial age on Great Lakes at
    // Toughest (`diff::inca_industrial_pair`), minted under rule (3) —
    // not `(18, 2, 3)`, `(7, 2, 3)`, `(18, 2, 5)` or `(7, 2, 5)`, other
    // maps; the battery fields no Inca.
    (14, 2, 5),
    // Item 3700: the Egyptians at a held Industrial age on East Indies at
    // Hard (`diff::egyptian_industrial_pair`), minted under rule (3) — not
    // the held-out `(18, 7, 3)` or the Classical pair's `(18, 7, 5)`,
    // other difficulties, nor `(7, 7, 4)` or `(7, 7, 5)`, another map.
    (18, 7, 4),
    // Item 3701: the British at a held Medieval age on Great Lakes at
    // Hard (`diff::british_medieval_pair`), minted under rule (3) — not the
    // first pair's `(14, 11, 0)` or the second's `(14, 11, 5)`, this map
    // at other difficulties, nor the Classical pair's `(18, 11, 4)` or the
    // Industrial pair's `(7, 11, 4)`, other maps; the battery fields no
    // British.
    (14, 11, 4),
    // Item 3702: the Mongols at a held Medieval age on East Indies at
    // Hard (`diff::mongol_medieval_pair`), minted under rule (3) — not the
    // successor pair's `(18, 17, 3)` or the Gunpowder pair's `(18, 17, 5)`,
    // this map at other difficulties, nor `(7, 17, 3)`, `(7, 17, 5)` or
    // `(14, 17, 5)`, other maps; the battery fields no Mongols.
    (18, 17, 4),
    // Item 3703: the Greeks at a held Medieval age on East Indies at Hard
    // (`diff::greek_medieval_pair`), minted under rule (3) — not the
    // Classical pair's `(18, 5, 5)`, this map at another difficulty, nor
    // `(7, 5, 1)`, `(7, 5, 5)` or `(14, 5, 5)`, other maps; the battery
    // fields no Greeks.
    (18, 5, 4),
    // Item 3717: the French at a held Medieval age on Great Lakes at Hard
    // (`diff::french_medieval_pair`), minted under rule (3) — not the third
    // pair's `(14, 10, 5)`, this map at another difficulty, nor
    // `(18, 10, 4)`, `(18, 10, 5)`, `(7, 10, 4)` or `(7, 10, 5)`, other
    // maps; the battery fields no French.
    (14, 10, 4),
    // The Spanish at a held Modern age, East Indies at Hard (item 3718,
    // `diff::spanish_modern_pair`), minted under rule (3) — not
    // `EastIndiesSpanishTier3`'s `(18, 9, 3)` nor the Gunpowder pair's
    // `(18, 9, 5)`, this map at other difficulties, nor `(14, 9, 4)`,
    // `(14, 9, 5)`, `(7, 9, 3)` or `(7, 9, 5)`, other maps; the battery
    // fields no Spanish.
    (18, 9, 4),
    // The Germans at a held Modern age, Great Lakes at Hard (item 3719,
    // `diff::german_modern_pair`), minted under rule (3) — not the
    // Industrial pair's `(14, 12, 5)`, this map at another difficulty, nor
    // `(18, 12, 3)`, `(18, 12, 5)`, `(7, 12, 3)` or `(7, 12, 5)`, other
    // maps; the battery fields no Germans.
    (14, 12, 4),
    // The Egyptians at a held Information age, Great Lakes (item 3720,
    // `diff::egyptian_information_pair`), minted under rule (3) — not
    // `(18, 7, 4)` or `(18, 7, 5)`, nor `(7, 7, 4)` or `(7, 7, 5)`, nor the
    // held-out `EastIndiesEgyptianTier3`'s `(18, 7, 3)`, all other maps: no
    // Egyptian lobby held Great Lakes.
    (14, 7, 5),
    // The Russians at a held Information age, East Indies (item 3721,
    // `diff::russian_information_pair`), minted under rule (3) — not the
    // Modern pair's `(18, 13, 5)`, this map at another difficulty, nor
    // `(14, 13, 2)`, `(14, 13, 5)` or `(7, 13, 5)`, nor the held-out
    // `GreatSaharaRussianTier4`'s `(7, 13, 4)`, all other maps.
    (18, 13, 4),
    // The Japanese at a held Modern age, Great Lakes at Hard (item 3722,
    // `diff::japanese_modern_pair`), minted under rule (3) — not the
    // Medieval pair's `(14, 15, 5)`, this map at another difficulty, nor
    // `(18, 15, 4)`, `(18, 15, 5)`, `(7, 15, 1)` or `(7, 15, 5)`, other
    // maps; the battery fields no Japanese.
    (14, 15, 4),
    // The Bantu at a held Modern age, Great Lakes at Toughest (item 3723,
    // `diff::bantu_modern_pair`), minted under rule (3) — not the Bantu
    // word's `(7, 3, 4)` or the Medieval pair's `(7, 3, 5)`, Great Sahara,
    // nor the Ancient pair's `(18, 3, 5)`, East Indies; the battery fields
    // no Bantu.
    (14, 3, 5),
    // The Egyptians at a held Modern age, Great Lakes at Hard (item 3724,
    // `diff::egyptian_modern_pair`), minted under rule (3) — not the
    // Information pair's `(14, 7, 5)`, this map at another difficulty, nor
    // `(18, 7, 4)`, `(18, 7, 5)`, `(7, 7, 4)` or `(7, 7, 5)`, nor the
    // held-out `EastIndiesEgyptianTier3`'s `(18, 7, 3)`, all other maps.
    (14, 7, 4),
    // The Americans at a held Information age, Great Lakes at 5 (item
    // 3725, `diff::american_information_pair`), minted under rule (3) —
    // not `american_lakes_word`'s `(14, 20, 4)`, this map at another
    // difficulty, nor `(18, 20, 1)`, `(18, 20, 5)`, `(7, 20, 3)` or
    // `(7, 20, 5)`, other maps; the battery fields no Americans.
    (14, 20, 5),
    // The Maya at a held Information age, Great Lakes (item 3726,
    // `diff::maya_information_pair`), minted under rule (3) — not
    // `maya_word`'s `(7, 1, 4)` (once the battery's `GreatSaharaMayaTier4`)
    // nor `maya_ancient_pair`'s `(18, 1, 5)`, other maps: no Maya lobby held
    // Great Lakes, and the battery fields no Maya.
    (14, 1, 5),
    // The Aztecs at a held Modern age, Great Lakes at Toughest (item 3750,
    // `diff::aztec_modern_pair`), minted under rule (3) — not the Aztec
    // word's `(7, 0, 2)`, the AllTech pair's `(7, 0, 3)` or the Medieval
    // pair's `(7, 0, 5)`, Great Sahara, nor the Ancient-start pair's
    // `(18, 0, 5)`, East Indies; the battery's one Aztec game is the
    // held-out `EastIndiesAztecTier1`, `(18, 0, 1)`.
    (14, 0, 5),
    // The Chinese at a held Modern age, East Indies at Hard (item 3751,
    // `diff::chinese_modern_pair`), minted under rule (3) — not the
    // Gunpowder pair's `(18, 14, 5)`, another difficulty, nor the
    // Industrial pair's `(7, 14, 3)` or the Medieval pair's `(7, 14, 5)`,
    // Great Sahara, or the Enlightenment pair's `(14, 14, 5)`, Great Lakes;
    // the battery's one Chinese game is the held-out
    // `GreatLakesChineseTier1`, `(14, 14, 1)`.
    (18, 14, 4),
    // The Romans at a held Modern age, East Indies at Hard (item 3771,
    // `diff::roman_modern_pair`), minted under rule (3) — not the AI
    // word's `(18, 6, 2)` or the Medieval pair's `(18, 6, 5)`, other
    // difficulties, nor the Gunpowder pair's `(14, 6, 5)`, Great Lakes, or
    // the Classical pair's `(7, 6, 5)`, Great Sahara; the battery's one
    // Roman game is the held-out `GreatLakesRomanTier2`, `(14, 6, 2)`.
    (18, 6, 4),
    // The Turks at a held Information age, East Indies at Hard (item 3772,
    // `diff::turkish_information_pair`), minted under rule (3) — not the AI
    // word's `(14, 8, 4)`, Great Lakes, nor the Enlightenment pair's
    // `(7, 8, 3)`, Great Sahara; the battery's one Turkish game is the
    // held-out `GreatSaharaTurkishTier3`, `(7, 8, 3)`.
    (18, 8, 4),
    // The French at a held Information age, Great Sahara at Moderate (item
    // 3773, `diff::french_information_pair`), minted under rule (3) — not
    // the AI word's `(7, 10, 4)` nor the Classical pair's `(7, 10, 5)`, this
    // map at other difficulties; no battery game fields the French.
    (7, 10, 3),
    // The Spanish at a held Information age, Great Lakes at Moderate (item
    // 3866, `diff::spanish_information_pair`), minted under rule (3) — not
    // the Lakes word's `(14, 9, 4)` nor the Industrial pair's `(14, 9, 5)`,
    // this map at other difficulties; no battery game fields the Spanish.
    (14, 9, 3),
    // The Germans at a held Industrial age, Great Lakes at Moderate (item
    // 3867, `diff::german_industrial_moderate_pair`), minted under rule (3)
    // — not the Modern pair's `(14, 12, 4)` nor the Industrial pair's
    // `(14, 12, 5)`, this map at other difficulties; no battery game fields
    // the Germans.
    (14, 12, 3),
];

pub(crate) const BATTERY: &[Lobby] = &[
    // `EastIndiesGermanTier3` (Germans 12, Difficulty 3, map 18; run646 and
    // run643, 576 of 13519) left the battery on item 2904 for the AI word
    // (`diff::german_word`, DECISIONS 72).
    // `GreatLakesRussianTier2` (Russians 13, Difficulty 2, map 14; run647
    // and run644, 6563 of 7303), one of item 1465's three, left the battery
    // on item 3342 for the AI word (`diff::russian_word`, DECISIONS 72, 83).
    // `GreatSaharaEgyptianTier4` (Egyptians 7, Difficulty 4, map 7; run648
    // and run645, 2974 of 20380), one of item 1465's three, left the battery
    // on item 3332 for the AI word (`diff::egyptian_word`, DECISIONS 72, 83).
    // `GreatSaharaMayaTier4` (Maya 1, Difficulty 4, map 7; run966 and
    // run966b, 776 of 13086), minted by item 3332, left the battery on item
    // 3338 for the AI word (`diff::maya_word`, DECISIONS 72, 83).
    // `GreatSaharaBantuTier4` (Bantu 3, Difficulty 4, map 7; run972 and
    // run972b, 4 of 23627), minted by item 3338, left the battery on item
    // 3343 for the AI word (`diff::bantu_word`, DECISIONS 72, 83).
    // `GreatSaharaFrenchTier4` (French 10, Difficulty 4, map 7; run977 and
    // run977b, 13422 of 16764), minted by item 3343, left the battery on
    // item 3347 for the AI word (`diff::french_word`, DECISIONS 72, 83, 84).
    // The lobby minted by item 3347 (DECISIONS 72, 83, 84, `docs/AI.md`
    // §125, §278; runs 981 and 981b) when the French left for the AI word,
    // so the held-out set stays eight: Great Sahara, the Russians at
    // Difficulty 4, by entry 72's rule (2) — a nation held only by closed
    // games on another map, never on Great Sahara. The Romans and the
    // Russians tie on reach (10 census functions each, `docs/NATIONS.md`);
    // the Russians' only game (Great Lakes, closed) ended at 7303 against
    // the Romans' 18620, so theirs is the nation whose later arms no trace
    // has run. Tier 4 is the tier the French leave; the Persians are item
    // 3345's. The game ends itself on 18883.
    Lobby {
        name: "GreatSaharaRussianTier4",
        map_style: 7,
        ai_tribe: 13,
        difficulty: 4,
        start: "gamelog-run981-greatsahara-russian-diff4-start.txt",
        long: (
            "gamelog-run981b-greatsahara-russian-diff4-24k-trace.txt",
            "rontrace-run981b.log",
        ),
        length: 18883,
        // Item 3347, the first try: the draw stream agrees to the game's
        // end, count and sequence both at 18883.
        count: 18883,
        sequence: 18883,
    },
    // `GreatLakesLakotaTier2` (Lakota 19, Difficulty 2, map 14; run975
    // and run975b, 6071 of 7902), minted by item 3342, left the battery on
    // item 3345 for the AI word (`diff::lakota_word`, DECISIONS 72, 83, 84).
    // `GreatLakesPersianTier2` (Persians 23, Difficulty 2, map 14; run979
    // and run979b, 6046 of 7105), minted by item 3345, left the battery on
    // item 3355 for the AI word (`diff::persian_word`, DECISIONS 72, 83, 84).
    // The lobby minted by item 3355 (DECISIONS 72 as amended by 84,
    // `docs/AI.md` §125, §279; runs 983 and 983b) when the Persians left
    // for the AI word, so the held-out set stays eight: Great Lakes, the
    // Romans at Difficulty 2 — **rule (2)**: rule (1) has no answer (a
    // header survey of every gamelog on disk holds every nation), and of
    // the nations no Great Lakes dump holds and only closed games hold (the
    // open battery's Aztecs, Koreans and Americans out), the Romans reach
    // the most census functions (10, `docs/NATIONS.md`; the Spanish and the
    // Dutch 9), held only by `EastIndiesRomanTier2`; tier 2 is the tier the
    // Persians left (Chinese 1 and Turks 4 remain). The game ends itself on
    // 7799.
    Lobby {
        name: "GreatLakesRomanTier2",
        map_style: 14,
        ai_tribe: 6,
        difficulty: 2,
        start: "gamelog-run983-greatlakes-roman-diff2-start.txt",
        long: (
            "gamelog-run983b-greatlakes-roman-diff2-24k-trace.txt",
            "rontrace-run983b.log",
        ),
        length: 7799,
        // Item 3355, the first try: count 7799, sequence 7799 — the draw
        // stream agrees to the game's end.
        count: 7799,
        sequence: 7799,
    },
    // The fourth lobby (item 2904, DECISIONS 72), minted when the first
    // left for the AI word so three stay held out: Great Lakes, the Chinese
    // at Difficulty 1 — a nation and a difficulty no scored or battery
    // lobby has. The game does not end itself: the long runs to 24000.
    Lobby {
        name: "GreatLakesChineseTier1",
        map_style: 14,
        ai_tribe: 14,
        difficulty: 1,
        start: "gamelog-run887-greatlakes-chinese-diff1-start.txt",
        long: (
            "gamelog-run888-greatlakes-chinese-diff1-24k-trace.txt",
            "rontrace-run888.log",
        ),
        length: 24000,
        // Item 2904, the first try: ours 12 draws, theirs 14, at 6 ours
        // `Farms::inc_time+0x1ae`, theirs `Guy::init_real+0x52`. Item 3092,
        // the Chinese citizen arm of `train_time` (NATIONS §7, first candidate): 176 →
        // 5663, ours 6 draws, theirs 8, at 0 ours `Guy::set_anim+0x97a <
        // Guy::inc_time+0x271`, theirs `Guy::init_real+0x52`. Item 3113, the
        // Chinese herbal-lore free-tech block (`gain_tech@006dcb60`, NATIONS
        // §7.4): 5663 → 12712, ours 34 draws, theirs 40, at 30 ours
        // `Guy::set_anim+0x97a < Guy::inc_time+0x271`, theirs
        // `Guy::init_real+0x52`. Measured whole, 24000 of 24000, on the
        // forty-fifth tranche's fixes made for other words (3326's measure
        // first); re-pinned by the forty-sixth pass, a kept lobby that
        // moved on nobody's item.
        count: 24000,
        sequence: 24000,
    },
    // The five lobbies minted by item 2975 (DECISIONS 77 (ii), `docs/AI.md`
    // §125, §243; runs 895–899): a nation no dump holds, a tier of 2, 3 or 4,
    // no two sharing a nation or a tier on a map. Each game ended itself.
    // `GreatSaharaAztecTier2` (Aztecs 0, Difficulty 2, map 7; run895 and
    // run895b, 9130 of 17554) left the battery on item 3361 for the AI
    // word (`diff::aztec_word`, DECISIONS 72, 83, 84).
    // The lobby minted by item 3361 (DECISIONS 72 as amended by 84,
    // `docs/AI.md` §125, §282; runs 988 and 988b) when the Aztecs left for
    // the AI word, so the held-out set stays eight: Great Sahara, the
    // Lakota at Difficulty 2 — **rule (2)**: rule (1) has no answer (a
    // header survey of the 529 gamelogs on disk holds every nation); of
    // the nations no Great Sahara dump holds and only closed games hold
    // (`GreatLakesLakotaTier2` and the peace pair; the open battery's
    // Inca, Turks, Chinese, Americans and Romans out), the Lakota reach the
    // most census functions (17, `docs/NATIONS.md`; the Dutch 9); tier 2
    // is the tier the Aztecs left (the Russians hold 4 and the Koreans 3).
    // The game does not end itself: the long runs to 24000.
    Lobby {
        name: "GreatSaharaLakotaTier2",
        map_style: 7,
        ai_tribe: 19,
        difficulty: 2,
        start: "gamelog-run988-greatsahara-lakota-diff2-start.txt",
        long: (
            "gamelog-run988b-greatsahara-lakota-diff2-24k-trace.txt",
            "rontrace-run988b.log",
        ),
        length: 24000,
        count: 24000,
        sequence: 24000,
    },
    // `GreatSaharaSpanishTier3` (Spanish 9, Difficulty 3, map 7; run896
    // and run896b, 576 of 22700) left the battery on item 3318 for the AI
    // word (`diff::spanish_word`, DECISIONS 72, 83).
    // `GreatLakesIroquoisTier3` (Iroquois 18, Difficulty 3, map 14; run897
    // and run897b, 0 of 12658) left the battery on item 3107 for the AI
    // word (`diff::iroquois_word`, DECISIONS 72).
    // `GreatLakesTurkishTier4` (Turks 8, Difficulty 4, map 14; run898 and
    // run898b, 14991 of 15503), minted by item 2975, left the battery on
    // item 3380 for the AI word (`diff::turkish_word`, DECISIONS 72, 83,
    // 84).
    // `GreatLakesAmericanTier4` (Americans 20, Difficulty 4, map 14; run1004
    // and run1004b, 3176 of 6152), minted by item 3380 under rule (2), left
    // the battery on item 3384 for the AI word
    // (`diff::american_lakes_word`, DECISIONS 72, 83, 84).
    // `GreatLakesSpanishTier4` (Spanish 9, Difficulty 4, map 14; run1008
    // and run1008b, 8384 of 14068), minted by item 3384 under rule (2), left
    // the battery on item 3390 for the AI word (`diff::spanish_lakes_word`,
    // DECISIONS 72, 83, 84).
    // The lobby minted by item 3390 (DECISIONS 72 rule (2) as amended by
    // 84, `docs/AI.md` §294; runs 1012 and 1012b) when the Spanish left for
    // the AI word, so the held-out set stays eight: Great Lakes, the Dutch
    // at Difficulty 4 — no map-14 dump holds them (a header survey of 588
    // gamelogs); their games, `EastIndiesDutchTier4` and
    // `GreatSaharaDutchTier3`, are both closed, and of the nations held only
    // by closed games off Great Lakes they reach the most census functions
    // (9, the Germans 8). Tier 4 is the tier the Spanish leave. The game
    // ends itself on 6147.
    Lobby {
        name: "GreatLakesDutchTier4",
        map_style: 14,
        ai_tribe: 22,
        difficulty: 4,
        start: "gamelog-run1012-greatlakes-dutch-diff4-start.txt",
        long: (
            "gamelog-run1012b-greatlakes-dutch-diff4-24k-trace.txt",
            "rontrace-run1012b.log",
        ),
        length: 6147,
        // Item 3390, the first try: the draw stream runs whole to the
        // game's own end, 6147 of 6147.
        count: 6147,
        sequence: 6147,
    },
    // `EastIndiesRomanTier2` (Romans 6, Difficulty 2, map 18; run899 and
    // run899b, 576 of 18620) left the battery on item 3314 for the AI word
    // (`diff::roman_word`, DECISIONS 72, 83).
    // `EastIndiesDutchTier4` (Dutch 22, Difficulty 4, map 18; run915 and
    // run917, 1567 of 24000) left the battery on item 3329 for the AI word
    // (`diff::dutch_word`, DECISIONS 72, 83).
    // `GreatSaharaGreekTier1` (Greeks 5, Difficulty 1, map 7; run957 and
    // run957b, 176 of 24000), minted by item 3318, left the battery on item
    // 3326 for the AI word (`diff::greek_word`, DECISIONS 72, 83).
    // `GreatSaharaJapaneseTier1` (Japanese 15, Difficulty 1, map 7; run960
    // and run960b, 576 of 24000), minted by item 3326, left the battery on
    // item 3331 for the AI word (`diff::japanese_word`, DECISIONS 72, 83).
    // `GreatSaharaKoreanTier3` (Koreans 16, Difficulty 3, map 7; run964
    // and run964b, 9185 of 15944), minted by item 3331, left the battery on
    // item 3365 for the AI word (`diff::korean_word`, DECISIONS 72, 83, 84).
    // `GreatSaharaDutchTier3` (Dutch 22, Difficulty 3, map 7; run990 and
    // run990b, 311 of 16109), minted by item 3365 under rule (2), left the
    // battery on item 3369 for the AI word (`diff::dutch_sahara_word`,
    // DECISIONS 72, 83, 84).
    // `GreatSaharaIroquoisTier3` (Iroquois 18, Difficulty 3, map 7; run994
    // and run994b, 13757 of 16371), minted by item 3369 under rule (2), left
    // the battery on item 3375 for the AI word
    // (`diff::iroquois_sahara_word`, DECISIONS 72, 83, 84).
    // `GreatSaharaGermanTier3` (Germans 12, Difficulty 3, map 7; run1000
    // and run1000b, 13582 of 19483), minted by item 3375 under rule (2),
    // left the battery on item 3378 for the AI word
    // (`diff::german_sahara_word`, DECISIONS 72, 83, 84).
    // `GreatSaharaIndianTier3` (Indians 21, Difficulty 3, map 7; run1002
    // and run1002b, 15922 of 16564), minted by item 3378 under rule (2),
    // left the battery on item 3383 for the AI word
    // (`diff::indian_sahara_word`, DECISIONS 72, 83, 84).
    // `GreatSaharaIncaTier3` (Inca 2, Difficulty 3, map 7; run1006 and
    // run1006b, 13126 of 15632), minted by item 3383 under rule (2), left
    // the battery on item 3385 for the AI word (`diff::inca_sahara_word`,
    // DECISIONS 72, 83, 84).
    // The lobby minted by item 3385 (DECISIONS 72 as amended by 84, rule
    // (2); `docs/AI.md` §293; runs 1010 and 1010b) when the Inca left for
    // the AI word, so the held-out set stays eight: Great Sahara, the Turks
    // at Difficulty 3 — a header survey of 577 gamelogs puts no map-7 dump
    // on the Romans, Turks, Chinese or Americans; the Romans, Chinese and
    // Americans are held by open battery lobbies, so the Turks, held only
    // by the closed `GreatLakesTurkishTier4`, are the one nation rule (2)
    // leaves, at the tier the Inca leave. The game ends itself on 15853.
    Lobby {
        name: "GreatSaharaTurkishTier3",
        map_style: 7,
        ai_tribe: 8,
        difficulty: 3,
        start: "gamelog-run1010-greatsahara-turkish-diff3-start.txt",
        long: (
            "gamelog-run1010b-greatsahara-turkish-diff3-24k-trace.txt",
            "rontrace-run1010b.log",
        ),
        length: 15853,
        // Item 3385, the first try (on the tree that carries piece 841's
        // pivot releases): the draw stream runs whole to the game's end,
        // 15853 of 15853.
        count: 15853,
        sequence: 15853,
    },
    // `EastIndiesIndianTier2` (Indians 21, Difficulty 2, map 18; run962
    // and run962b, 221 of 24000), minted by item 3329, left the battery on
    // item 3335 for the AI word (`diff::indian_word`, DECISIONS 72, 83).
    // `EastIndiesIncaTier3` (Inca 2, Difficulty 3, map 18; run969 and
    // run969b, 7782 of 24000), minted by item 3335, left the battery on
    // item 3360 for the AI word (`diff::inca_word`, DECISIONS 72, 83, 84).
    // `EastIndiesSpanishTier3` (Spanish 9, Difficulty 3, map 18; run986
    // and run986b, 9028 of 24000), minted by item 3360 under rule (2), left
    // the battery on item 3367 for the AI word (`diff::spanish_east_word`,
    // DECISIONS 72, 83, 84).
    // The lobby minted by item 3367 (DECISIONS 72 as amended by 84,
    // `docs/AI.md` §125, §284; runs 992 and 992b) when the Spanish left for
    // the AI word, so the held-out set stays eight: East Indies, the
    // Egyptians at Difficulty 3 — **rule (2)**: rule (1) has no answer
    // (every nation is in some dump); a header survey of every dump puts
    // the Egyptians only at Great Sahara 4 and the Iroquois only at Great
    // Lakes 3, both closed games, both 8 census functions (`docs/NATIONS.md`)
    // and the widest reach left among nations no East Indies dump holds;
    // the tie goes to the Egyptians, whose lobby moves both map and tier
    // off their only game. Tier 3 is the tier the Spanish left; East
    // Indies' battery then holds tier 1 alone. The game ends itself on
    // 14540 (closing block 14541).
    Lobby {
        name: "EastIndiesEgyptianTier3",
        map_style: 18,
        ai_tribe: 7,
        difficulty: 3,
        start: "gamelog-run992-eastindies-egyptian-diff3-start.txt",
        long: (
            "gamelog-run992b-eastindies-egyptian-diff3-24k-trace.txt",
            "rontrace-run992b.log",
        ),
        length: 14540,
        // Item 3367, the first try: the draw stream runs whole to the
        // game's own end, 14540 of 14540.
        count: 14540,
        sequence: 14540,
    },
    // `EastIndiesAmericanTier1` (Americans 20, Difficulty 1, map 18; run955
    // and run955b, 9382 of 24000), minted by item 3314, left the battery on
    // item 3374 for the AI word (`diff::american_word`, DECISIONS 72, 83,
    // 84).
    // The lobby minted by item 3374 (DECISIONS 72 rule (2) as amended by
    // 84, `docs/AI.md` §287; runs 998 and 998b) when the Americans left for
    // the AI word, so the held-out set stays eight: East Indies, the Aztecs
    // at Difficulty 1 — no map-18 dump holds them; of the nations held only
    // by closed games off East Indies the Aztecs and Greeks tie on the
    // census's reach (7), and the Aztecs' lobby moves both map and tier off
    // their only games (Great Sahara 2 and 5). The game does not end
    // itself: the long runs to 24000.
    Lobby {
        name: "EastIndiesAztecTier1",
        map_style: 18,
        ai_tribe: 0,
        difficulty: 1,
        start: "gamelog-run998-eastindies-aztec-diff1-start.txt",
        long: (
            "gamelog-run998b-eastindies-aztec-diff1-24k-trace.txt",
            "rontrace-run998b.log",
        ),
        length: 24000,
        // Item 3374, the first try: the draw stream runs whole to the
        // long's last frame, 24000 of 24000.
        count: 24000,
        sequence: 24000,
    },
    // The held-out game on Southwest Mesa (item 3943; DECISIONS 54, 61,
    // 111 §1; `docs/AI.md` §401; runs 1525b and 1526b): the only style
    // that lays cliffs (MAPGEN §18.3), so the number that scores the cliff
    // arm of a Mine (AI §400), its cliffs laid by the generator's chain at
    // the start's 7805 seed (`crate::mapgen::mesa`, committed `623b604ce`
    // before any take). No lobby held map 10, and the rubric's braces named
    // no nation (its six never-seen lines are Boadicea and the gaia
    // animals). A battery game fields only the battery's own nations (the
    // pairs' `*_is_no_other_lobby`), so the nation is one of them: the
    // Lakota, the widest census reach among them (17, the rule (2) reading
    // of item 3361). The first lobby, the Inca (runs 1525 and 1526, 7250 of
    // 8438), was refused by that fence and is parked 3943c. Scored once and
    // never debugged against. The game does not end itself: the long runs
    // to 24000.
    Lobby {
        name: "SouthwestMesaLakotaTier2",
        map_style: 10,
        ai_tribe: 19,
        difficulty: 2,
        start: "gamelog-run1525b-southwestmesa-lakota-diff2-start.txt",
        long: (
            "gamelog-run1526b-southwestmesa-lakota-diff2-24k-trace.txt",
            "rontrace-run1526b.log",
        ),
        length: 24000,
        // Item 3943, the first try: count 15754, sequence 15754 of 24000 —
        // ours 6 draws, theirs 7, at index 0 ours `Guy::set_anim+0x97a <
        // Guy::inc_time+0x271`, theirs `Guy::set_anim+0x97a <
        // Unit::move_step+0x823`. Parked (3943a), never fixed.
        // The pass of 2026-12-01 (DECISIONS 168 §3): 15754 -> 24000 on
        // both, the game's length. Not generalisation: items 4912 and 4916
        // read their two leaves off this lobby's own take on state
        // (run1915, `diff::mesa_game`), a cliff-fed Mine's tile pick and a
        // decoy's close, and the draws came whole with the twelve lines.
        // The game is spent as a held-out one from item 4905.
        count: 24000,
        sequence: 24000,
    },
];

/// **The measure, read at every pass** (`--ignored`): each lobby walked
/// from its own start sibling, the frames its draw stream first parts on,
/// and the lobby read back from the dump. A moved number is a landing that
/// reached the battery: the pass reads it as generalisation (up) or
/// regression (down), re-pins it with the move's delta in the comment, and
/// builds nothing against it.
#[test]
#[ignore = "a measure, read at every pass (DECISIONS 61 §6)"]
fn battery_measure() {
    let _pins = Pins::hold();
    for lobby in BATTERY {
        let Some(w) = third::walk_from(lobby.start, lobby.long) else {
            continue;
        };
        eprintln!(
            "BATTERY {}: count {} sequence {} of {}; {}",
            lobby.name, w.count, w.sequence, w.last, w.row
        );
        pin_eq!(
            w.difficulty,
            lobby.difficulty,
            "{}: the lobby read back",
            lobby.name
        );
        pin_eq!(
            w.last,
            lobby.length,
            "{}: the game's last frame",
            lobby.name
        );
        pin_eq!(
            w.count,
            lobby.count,
            "{}: the draw count's first parting",
            lobby.name
        );
        pin_eq!(
            w.sequence,
            lobby.sequence,
            "{}: the draw sequence's first parting",
            lobby.name
        );
    }
}

/// **The floors** (DECISIONS 77): each held-out lobby's first-try frames,
/// count and sequence, never lower than pinned on this tree. Higher passes —
/// a landing that generalised — and the pass re-pins it upward with
/// `battery_measure`. Lower is red: an unseen game regressed under this
/// landing. About two seconds for three lobbies in release.
#[test]
fn battery_floors_hold() {
    let mut fell = Vec::new();
    for lobby in BATTERY {
        let Some(w) = third::walk_from(lobby.start, lobby.long) else {
            continue;
        };
        if w.count < lobby.count || w.sequence < lobby.sequence {
            fell.push(format!(
                "{}: count {} (pinned {}), sequence {} (pinned {}); {}",
                lobby.name, w.count, lobby.count, w.sequence, lobby.sequence, w.row
            ));
        }
    }
    assert!(
        fell.is_empty(),
        "a held-out lobby fell under this tree — an unseen game regressed (DECISIONS 61 §6, 77). \
         Nobody reads its dump: find a fix that does not lower it, or re-pin `count`/`sequence` \
         down in `diff::battery::BATTERY` in this landing with the item in the comment and a \
         `FABLE:` line in the landing's own journal file, and the pass rules:\n  {}",
        fell.join("\n  ")
    );
}

/// Every battery capture says its lobby — map, difficulty, nations, seed —
/// from its own `GAME INFO` and `PLAYER` blocks, the long trace and its start
/// sibling alike, is complete, and is none of the scored lobbies. The
/// control behind the second clause is in `docs/AI.md` §125: a scored trace
/// walked with another lobby's sibling parts at frame 0, so a sibling that
/// is not the lobby's own measures the instrument.
#[test]
fn battery_captures_are_complete_and_say_their_lobby() {
    for lobby in BATTERY {
        assert!(
            !SCORED_LOBBIES.contains(&(lobby.map_style, lobby.ai_tribe, lobby.difficulty)),
            "{} is a scored lobby",
            lobby.name
        );
        for name in [lobby.long.0, lobby.start] {
            let Some(path) = dump(name) else {
                continue;
            };
            let text = crate::capture::read(&path);
            let log = Log::parse(&text);
            let init = log.initial().expect("an initial state");
            let info = |key: &str| {
                init.game_info
                    .iter()
                    .find(|(k, _)| *k == key)
                    .and_then(|(_, v)| v.parse::<i32>().ok())
            };
            assert_eq!(info("MAP_STYLE"), Some(lobby.map_style), "{name}");
            assert_eq!(info("DIFFICULTY"), Some(lobby.difficulty), "{name}");
            let tribes: Vec<_> = init
                .leaders
                .iter()
                .filter(|l| l.who < 2)
                .map(|l| (l.who, l.tribe))
                .collect();
            assert_eq!(tribes, [(0, 4), (1, i64::from(lobby.ai_tribe))], "{name}");
        }
        let Some(path) = dump(lobby.long.0) else {
            continue;
        };
        let text = crate::capture::read(&path);
        assert_eq!(
            third_pair::incomplete_long(&Log::parse(&text)),
            Vec::<&str>::new(),
            "{} is not scoreable",
            lobby.name
        );
    }
}

/// **A Southwest Mesa game lays its cliffs** (item 3943; parked 3942b;
/// `docs/AI.md` §400, §401). run1516b — item 3924's `(10, 11, 0)` capture,
/// a Mine added beside a cliff on frame 100 — stood up through
/// [`build_sim`] with run1493's start (the same seed 7236 and lobby, and
/// the setup trace run1516b lacks) as its sibling: the generator's chain
/// runs at 7805's seed and its `Cliffs::init` mining lists are laid, so the
/// Mine `0/2007` at (10, 43) that block 101 adds takes cliff 7's 189 tiles,
/// as `mapgen`'s `run1516_s_mine_takes_cliff_7_s_tiles_on_100` reads them
/// on a hand-built `Sim`. Without the wiring the game has no cliffs and
/// the Mine's list is the base's empty one: the held-out Mesa game scores
/// the cliff arm only through this.
#[test]
fn a_southwest_mesa_game_lays_its_cliffs() {
    let Some(inst) = crate::testenv::install() else {
        eprintln!("skipped: no install on this machine");
        return;
    };
    let (Some(path), Some(sib)) = (
        dump("gamelog-run1516b-southwestmesa-cliffmine-cover0-clickfree.txt"),
        dump("gamelog-run1493-southwestmesa-mapgen-start.txt"),
    ) else {
        eprintln!("skipped: run1516b or run1493 is not on this machine");
        return;
    };
    let loaded = crate::load::load(&inst).unwrap();
    let text = crate::capture::read(&path);
    let sib_text = crate::capture::read(&sib);
    let log = Log::parse(&text);
    let sib_log = Log::parse(&sib_text);
    let sib_init = sib_log.initial().expect("run1493's start dump");
    let mut init = log.initial().expect("run1516b's start dump");
    borrow_from_siblings(&mut init, &[&sib_init]);
    assert!(
        crate::mapgen::mesa::MesaLobby::of_initial(&init).is_some(),
        "run1516b, with run1493's setup trace, is a Southwest Mesa lobby at 7805"
    );
    let built = build_sim(&loaded, &init, Tuning::RON);
    let s = &built.sim;
    let theirs = log.frame_builds(101);
    let mine = theirs
        .iter()
        .find(|b| b.who == 0 && b.o == 2007)
        .expect("block 101's Mine 0/2007");
    let ty = loaded
        .build_of_type_index(mine.orig_type.expect("orig_type") as i32)
        .expect("the Mine's build type");
    let pos = sim::Pos::new(mine.pos.x as i32, mine.pos.y as i32);
    assert_eq!(
        (pos.x, pos.y),
        (1920, 8256),
        "the Mine at cell (10, 43), 192 a cell"
    );
    let corner = s.tile_corner(ty, pos);
    let centre = s.footprint_centre(ty, corner);
    let arm = s.mine_arm(centre);
    let got: std::collections::BTreeSet<(i64, i64)> = s
        .gather_tcoords(ty, 0, corner)
        .iter()
        .map(|p| (i64::from(p.x), i64::from(p.y)))
        .collect();
    let want: std::collections::BTreeSet<(i64, i64)> = mine.gather_from.iter().copied().collect();
    eprintln!(
        "run1516b 101 through build_sim: {} cliffs laid; theirs mtn {:?} cliff {:?}, {} tiles; \
         ours {arm:?}, {} tiles ({} shared)",
        s.terrain.cliffs.len(),
        mine.mtn,
        mine.cliff,
        want.len(),
        got.len(),
        want.intersection(&got).count()
    );
    assert_eq!((mine.mtn, mine.cliff), (Some(-1), Some(7)), "theirs");
    assert_eq!(arm, sim::economy::gather::MineArm::Cliff(7), "the arm");
    assert_eq!(want.len(), 189, "the dump's list");
    assert_eq!(got, want, "the Mine's tiles");
}

/// **The held-out Mesa game's Mines take our cliffs** (item 3943,
/// `docs/AI.md` §401.4): run1526b's closing block (24001) holds the AI's
/// four Mines, each on a cliff's list (`mtn -1`, cliffs 0, 2, 6 and 10).
/// Each one's arm, from the cliffs [`build_sim`] lays on run1525b's start
/// at the Mine's dumped position, is that cliff. The arm reads only the
/// laid cliffs and the region map, which the game does not move, so this
/// measures the setup, not the game. The list's tiles are not compared:
/// they depend on the owners when each Mine was placed, which no dump of
/// this game prints.
#[test]
fn the_mesa_game_s_closing_mines_take_our_cliffs() {
    let Some(inst) = crate::testenv::install() else {
        eprintln!("skipped: no install on this machine");
        return;
    };
    let (Some(path), Some(sib)) = (
        dump("gamelog-run1526b-southwestmesa-lakota-diff2-24k-trace.txt"),
        dump("gamelog-run1525b-southwestmesa-lakota-diff2-start.txt"),
    ) else {
        eprintln!("skipped: run1526b or run1525b is not on this machine");
        return;
    };
    let loaded = crate::load::load(&inst).unwrap();
    let text = crate::capture::read(&path);
    let sib_text = crate::capture::read(&sib);
    let log = Log::parse(&text);
    let sib_log = Log::parse(&sib_text);
    let sib_init = sib_log.initial().expect("run1525b's start dump");
    let mut init = log.initial().expect("run1526b's start");
    borrow_from_siblings(&mut init, &[&sib_init]);
    let built = build_sim(&loaded, &init, Tuning::RON);
    let s = &built.sim;
    let mines: Vec<_> = log
        .frame_builds(24001)
        .into_iter()
        .filter(|b| b.cliff.is_some_and(|c| c >= 0))
        .collect();
    let mut rows = Vec::new();
    for b in &mines {
        let ty = loaded
            .build_of_type_index(b.orig_type.expect("orig_type") as i32)
            .expect("the Mine's build type");
        let pos = sim::Pos::new(b.pos.x as i32, b.pos.y as i32);
        let corner = s.tile_corner(ty, pos);
        let arm = s.mine_arm(s.footprint_centre(ty, corner));
        let ours = match arm {
            sim::economy::gather::MineArm::Cliff(k) => k as i64,
            _ => -1,
        };
        eprintln!(
            "run1526b 24001: mine {}/{} at {:?}: theirs cliff {:?} ({} tiles); ours {arm:?}",
            b.who,
            b.o,
            b.pos,
            b.cliff,
            b.gather_from.len()
        );
        rows.push((b.o, b.cliff.unwrap(), ours));
    }
    assert_eq!(mines.len(), 4, "the closing block's Mines on a cliff");
    let parted: Vec<_> = rows.iter().filter(|(_, t, o)| t != o).collect();
    assert!(parted.is_empty(), "(o, theirs, ours): {parted:?}");
}
