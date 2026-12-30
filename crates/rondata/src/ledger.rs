//! **The widening ledger** — which of the dump's own fields nothing in
//! `crate::diff` compares, and which rest on a single capture (queue item
//! 87).
//!
//! The project's most productive rule is "when the original dumps a record,
//! diff the whole record". It has closed or sharpened eleven queue items on
//! its own — 74, 83, 69, 113, 123, 144, 154, 169, 168/165, 179, 180 — and
//! item 186 is the twelfth: `UnitDump::orders_x` had been parsed since the
//! `UNITDATA` reader was written, and the merchant window that needed it
//! compared positions and clocks instead, so a merchant walking at the
//! wrong rare read as a merchant one frame late. A field the parser fills
//! and nothing reads is a finding waiting for somebody to notice. A *count*
//! of them is the queue of cheap widenings, and this is that count.
//!
//! Two lists, because item 87 asks for two:
//!
//! - **Uncompared** — the field's identifier appears nowhere in `diff.rs`.
//! - **Single-capture** — exactly one test function names it. That is the
//!   per-capture half, and it is the sharper of the two: a field pinned by
//!   one window and absent from the next is one capture away from an
//!   unnoticed divergence, which is precisely what happened here.
//!
//! **What "names" means, and what it does not.** A field counts as named if
//! its identifier appears as `.field` or as the string a comparison row
//! labels itself with (`row("orders_x", …)`). That is deliberately
//! generous: an appearance is not proof of a comparison, only that somebody
//! has touched the field. So the uncompared list is a **lower bound with no
//! false alarms** — everything on it is certainly uncompared, and some
//! fields off it may be too. For a queue that is the useful direction: it
//! never sends anyone chasing a field that is already pinned.

/// The parser's own source, and the differ's. Read at compile time so the
/// ledger cannot go stale against a moved file or a changed working
/// directory.
#[cfg(test)]
const GAMELOG: &str = include_str!("gamelog.rs");
/// The differ is a spine and one module per dumped record family
/// (item 228), so this is every one of them; the test concatenates them.
///
/// **`diff/golden.rs` was missing until item 510**, and it is the rules
/// track's whole walk — `chapter_two_s_word_frame_is_widened_whole` and
/// the five per-field checks beside it. Every field those compare read as
/// *uncompared* here, and every field they were the second reader of read
/// as single-capture, which is exactly the blindness this module exists
/// to count. It was found by widening chapter two's `GUY` record: the two
/// fields that landing added were compared on both headline windows and
/// the ledger still called them unread.
///
/// **And the list is checked against the directory** (parked 517, the
/// eleventh pass): `diff/leader.rs`, the leader record's whole reader since
/// item 520, was absent from it the day this was written, which is the
/// `golden.rs` defect a second time. [`DIFF_FILES`] names each entry's
/// path in the same order, `every_differ_module_is_on_the_ledger` reads
/// `src/diff/` and fails on a file in neither it nor [`NOT_A_DIFFER`].
#[cfg(test)]
const DIFF: [&str; 19] = [
    include_str!("diff.rs"),
    include_str!("diff/ammo.rs"),
    include_str!("diff/army.rs"),
    include_str!("diff/build.rs"),
    include_str!("diff/city.rs"),
    include_str!("diff/corrections.rs"),
    include_str!("diff/endpoint.rs"),
    include_str!("diff/floors.rs"),
    "", // Expanded from the live frozen tree by diff_sources; bodies are in child modules.
    "", // Expanded from the live frozen tree; nested case bodies retain their checks.
    include_str!("diff/harness/checkpoint.rs"),
    include_str!("diff/leader.rs"),
    include_str!("diff/order.rs"),
    include_str!("diff/report.rs"),
    include_str!("diff/setup.rs"),
    include_str!("diff/shutdown.rs"),
    include_str!("diff/testkit.rs"),
    include_str!("diff/unit.rs"),
    include_str!("diff/world.rs"),
];

/// [`DIFF`]'s entries by path, relative to `src/`, in the same order.
#[cfg(test)]
const DIFF_FILES: [&str; 19] = [
    "diff.rs",
    "diff/ammo.rs",
    "diff/army.rs",
    "diff/build.rs",
    "diff/city.rs",
    "diff/corrections.rs",
    "diff/endpoint.rs",
    "diff/floors.rs",
    "diff/golden.rs",
    "diff/harness.rs",
    "diff/harness/checkpoint.rs",
    "diff/leader.rs",
    "diff/order.rs",
    "diff/report.rs",
    "diff/setup.rs",
    "diff/shutdown.rs",
    "diff/testkit.rs",
    "diff/unit.rs",
    "diff/world.rs",
];

// Reconstruct each golden wrapper's original logical body. Keeping the case
// source in an include_str! here would invalidate this entire ledger module on
// every case edit; these source guards instead read the frozen validation tree.
#[cfg(test)]
fn diff_sources() -> Vec<String> {
    let golden = crate::testenv::source::golden().0;
    let harness = crate::testenv::source::harness().0;
    DIFF_FILES
        .iter()
        .zip(DIFF)
        .map(|(path, source)| {
            if *path == "diff/golden.rs" {
                golden.clone()
            } else if *path == "diff/harness.rs" {
                harness.clone()
            } else {
                source.to_string()
            }
        })
        .collect()
}

/// A file under `src/diff/` that is deliberately not on the ledger, with
/// the reason. `coverage.rs` *lists* the keys nothing reads in its
/// `UNREAD` pin; scanning it would call every one of them compared.
#[cfg(test)]
const NOT_A_DIFFER: &[(&str, &str)] = &[
    (
        "diff/coverage_rows.rs",
        "the windows' rows (item 5780): what each widening's own replay registered, written down and judged by coverage.rs's judge; it compares no field itself",
    ),
    (
        "diff/twins.rs",
        "the twins (item 5473): every declared take digested off its sums file and the equal ones held to a constant; it compares the original's takes with each other, never a field of ours with theirs",
    ),
    (
        "diff/survey_mint.rs",
        "the night survey's mint (tools/survey.py, 2026-12-18): drafts minted idle or with a fighting human for a sample taken outside the gate; it reads no dumped record's fields",
    ),
    (
        "diff/start/random_style.rs",
        "a random lobby style, built (item 5386): from_lobby on four hand-set pages, a random style's start against the same page's with the made style chosen; it reads no dumped record's fields",
    ),
    (
        "diff/start/by_size.rs",
        "the start by size (item 5095): a census of from_lobby's steps at the six sizes and state 0's twelve checksums of the Standard takes; it reads no dumped record's fields",
    ),
    (
        "diff/handlers.rs",
        "the order handlers a scored game enters (item 5513): coverage records off a kept digest; it reads no dumped record's fields",
    ),
    (
        "diff/game_end.rs",
        "the end of a game the original closes (item 5035): our walk's first game_over against the take's receipt, one tick past its last set; it reads no dumped record's fields",
    ),
    (
        "diff/checksum_lines/candidates.rs",
        "produce_building's candidates on the packets (item 5008): each call's spiral compare list, ours on a clone of the walk's state against candidates.py's on the packet; it reads no dumped record's fields",
    ),
    (
        "diff/adler_solve.rs",
        "the Adler solve (item 4899): a reading tool that names which bytes would turn ours' line into the hook's sum; it pins no record and compares no field",
    ),
    (
        "diff/sample.rs",
        "the 2017 sample's two rows (item 4336): the start's records are start.rs's start_block and compare_start, the walk's draws start_walk's walk_with; it adds only the header's GAMEINFO keys against the playback's print, no field of the simulation",
    ),
    (
        "diff/recording_orders.rs",
        "the orders' files scored on state (item 4884): step 4's twenty-seven minted files declared with their windows and sums takes, each scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_out.rs",
        "parity held out's eight lobbies (item 4413): the pinned table of rows the rule names, and each client-recorded game scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_eighteenth.rs",
        "parity held out's eighteenth (item 5103): eight rows of residue 12 declared on the Huge map with eight seats, a battery of held_out's, each client-recorded game scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_nineteenth.rs",
        "parity held out's nineteenth (item 5126): eight rows of residue 0 declared again on the Huge map with eight seats, a battery of held_out's, each client-recorded game scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_twentieth.rs",
        "parity held out's twentieth (item 5145): eight rows of residue 10 declared again on the Huge map with eight seats, a battery of held_out's, each client-recorded game scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_twenty_first.rs",
        "parity held out's twenty-first (item 5178): eight rows of residue 5 declared again on the Huge map with eight seats, a battery of held_out's, each client-recorded game scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_twenty_second.rs",
        "parity held out's twenty-second (item 5198): eight rows of residue 15 declared again on the Huge map with eight seats, a battery of held_out's, each client-recorded game scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_twenty_third.rs",
        "parity held out's twenty-third (item 5212): eight rows of residue 3 declared again on the Huge map with eight seats, a battery of held_out's, each client-recorded game scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_twenty_fourth.rs",
        "parity held out's twenty-fourth (item 5218): eight rows of residue 13 declared again on the Huge map with eight seats, a battery of held_out's, each client-recorded game scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_twenty_fifth.rs",
        "parity held out's twenty-fifth (item 5230): eight rows of residue 8 declared again on the Huge map with eight seats, a battery of held_out's, each client-recorded game scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_twenty_sixth.rs",
        "parity held out's twenty-sixth (item 5241): eight rows of residue 18 declared again on the Huge map with eight seats, a battery of held_out's, each client-recorded game scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_twenty_seventh.rs",
        "parity held out's twenty-seventh (item 5245): eight rows of residue 6 declared again on the Huge map with eight seats, a battery of held_out's, each client-recorded game scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_fought.rs",
        "the batteries' human who fights (item 5266): a war rule walked on the twenty-seventh's row 6 and that one game scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_orders.rs",
        "the human who gives every order (item 5522): eighteen order kinds minted on our own walk and each played against a twin without it, ours on both sides; it reads no dumped record's fields",
    ),
    (
        "diff/held_twenty_eighth.rs",
        "parity held out's twenty-eighth (item 5256): eight rows of residue 16 declared again on the Huge map with eight seats, its human fighting by held_fought's war rule, a battery of held_out's, each client-recorded game scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_thirtieth.rs",
        "parity held out's thirtieth (item 5288): eight rows of residue 11 declared again on the Huge map with eight seats, its human fighting from round 1 by held_fought's war rule with the AI toggle a pair, a battery of held_out's, each client-recorded game scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_thirty_first.rs",
        "parity held out's thirty-first (item 5300): eight rows of residue 17 declared again on the Huge map with eight seats, its human fighting from round 1 by held_fought's war rule with the AI toggle a pair, a battery of held_out's, each client-recorded game scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_thirty_second.rs",
        "parity held out's thirty-second (items 5317 and 5350): the lister of what the 248 declared games' lobbies cover, by map, the ages, the difficulty, the rules and the nations, and the eight rule lobbies least covered at the Huge size, declared on the Huge map with eight seats, its human fighting from round 1 by held_fought's war rule with the AI toggle a pair, a battery of held_out's, each client-recorded game scored by checksum::playback's twelve state checksums; it reads the rule lobbies' GAMEINFO blocks and no dumped record's fields",
    ),
    (
        "diff/held_forty_second.rs",
        "parity held out's forty-second (item 5649): the fortieth's human (`diff::held_orders`) with a setting beside it, on eight lobbies of the Huge map: two whose inserts at the head of a queue go over an order whose copy ours loses, two over the orders ours gives again, two with the purse's two cheats, and two with the window's five and the shift click's orders at a queue's end, each declared as a sweep page with only the named settings and the teams moved, its mint walked by the rule, and each file played back in ours to its predicted end, its kinds held by the arm each enters, a battery of held_out's scored by checksum::playback's twelve state checksums; it reads the rule lobbies' GAMEINFO blocks and no dumped record's fields",
    ),
    (
        "diff/held_forty_third.rs",
        "parity held out's forty-third (item 5671): the fortieth's human (`diff::held_orders`) with one of four terms beside it (`diff::held_gates`), on eight lobbies of the Huge map: two where the person leads the score, two with captains in an ally's capital when the alliance is ended, two with a General's Entrench abroad and two with a city razed over a site, each declared as a sweep page with only the named settings, the seed and the teams moved, minted, and scored by `held_out`'s pinned test",
    ),
    (
        "diff/held_forty_fourth.rs",
        "parity held out's forty-fourth (item 5691): the fortieth's human (`diff::held_orders`) with one of four terms beside it (`diff::held_gates`), on eight lobbies of the Huge map: two where a city closes over a Barracks' site, two where the person leads the score at peace with a computer, two with Science typed down and two where a leader falls to a captor an age ahead, each declared as a sweep page with only the named settings, the seed and the teams moved, minted, and scored by `held_out`'s pinned test",
    ),
    (
        "diff/held_forty_fifth.rs",
        "parity held out's forty-fifth (item 5709): the fortieth's human (`diff::held_orders`) with one of five terms beside it (`diff::held_gates`), on eight lobbies of the Huge map: one where a soldiers' patrol is given a ninth point and one where a plane's is, two where an `attack` spares a Spy, one with Military and one with Science typed to its floor, one where a Library ends its own Disband and one where a Farm of a city just taken is pressed, each declared as a sweep page with only the named settings and the teams moved, minted, and scored by `held_out`'s pinned test",
    ),
    (
        "diff/held_forty_sixth.rs",
        "parity held out's forty-sixth (item 5726): the fortieth's human (`diff::held_orders`) with one of four terms beside it (`diff::held_gates`), on eight lobbies of the Huge map, two a term: a Recall at a razed Airbase's number once a building stands on it, a `move_to` whose `disembark` byte is 1, a `come_out` at a unit already ashore, and a Spanish computer's level typed down, each declared as a sweep page with only the named settings, the teams and that seat's nation moved, minted, and scored by `held_out`'s pinned test",
    ),
    (
        "diff/held_gates.rs",
        "the terms of the forty-third to the forty-sixth (items 5671, 5691, 5709 and 5726) and the forty-seventh's four, drafted (item 5746): the orders each adds to `diff::held_orders`' rule and the state each asks of our walk, every term's watched on every file; its files are scored by the four batteries' pins",
    ),
    (
        "diff/held_forty_first.rs",
        "parity held out's forty-first (item 5622): the fortieth's human (`diff::held_orders`) on eight lobbies of the Huge map, two at `REVEAL_MAP` 0, two at `TEAM_STYLE` 7, three at `DIFFICULTY` 3 to 5 and three where a World Government is gained, each declared as a sweep page with only the named settings and the teams moved, its mint walked by the rule, and each file played back in ours to its predicted end, its kinds held by the arm each enters, a battery of held_out's scored by checksum::playback's twelve state checksums; it reads the rule lobbies' GAMEINFO blocks and no dumped record's fields",
    ),
    (
        "diff/held_fortieth.rs",
        "parity held out's fortieth (item 5594): the human who gives every order and breaks with their ally (`diff::held_orders`) on eight lobbies of the Huge map, two of them at `TEAM_STYLE` 2, the assassin's rule, each declared as a sweep page with only the named settings and the teams moved, its mint walked by the rule, and each file played back in ours to its predicted end, its kinds held by the arm each enters, a battery of held_out's scored by checksum::playback's twelve state checksums; it reads the rule lobbies' GAMEINFO blocks and no dumped record's fields",
    ),
    (
        "diff/held_thirty_ninth.rs",
        "parity held out's thirty-ninth (item 5531): the human who gives every order (`diff::held_orders`) on eight lobbies of the Huge map at `TEAM_STYLE` 0, 8 and 11, each declared as a sweep page with only the named settings and the teams moved, its mint walked by the rule, and each file played back in ours to its predicted end, its kinds held by the arm each enters and the handlers they enter counted, a battery of held_out's scored by checksum::playback's twelve state checksums; it reads the rule lobbies' GAMEINFO blocks and no dumped record's fields",
    ),
    (
        "diff/held_thirty_eighth.rs",
        "parity held out's thirty-eighth (items 5518 and 5521): the pages of eight ways a game ends that item 5510 built an arm for and no closed game fired, each walked in ours to its close, where it fires its own way, and compared by a digest a round with the other pages and the thirty-seventh's; each page declared as a sweep page with only the named settings and the teams moved, and its mint, two of its humans new (a Nomad start disbanded, a resignation), played back in ours to its predicted end, a battery of held_out's scored by checksum::playback's twelve state checksums; it reads the rule lobbies' GAMEINFO blocks and no dumped record's fields",
    ),
    (
        "diff/held_thirty_seventh.rs",
        "parity held out's thirty-seventh (items 5487 and 5504): the lister of every way of process_victory's end arms at the decompile export's lines, asked of each closed game's end, and the eight pages that fire the unfired ones, each walked in ours to its close; each page declared on the Huge map with eight seats as its VICTORY value's sweep page with only the named settings and the teams moved, and its mint, its human fighting from round 1, played back in ours to its predicted end, a battery of held_out's scored by checksum::playback's twelve state checksums; it reads the rule lobbies' GAMEINFO blocks, the export's one function and no dumped record's fields",
    ),
    (
        "diff/held_thirty_sixth.rs",
        "parity held out's thirty-sixth (items 5461 and 5476): the lister of process_victory's end arms, held against the decompile export's lines, and the eight games derived from them, each VICTORY value no declared game holds with its arm's setting at entry 0; each game's page declared on the Huge map with eight seats as its VICTORY value's sweep page with only the named settings moved, and its mint, its human fighting from round 1, a battery of held_out's scored by checksum::playback's twelve state checksums; it reads the rule lobbies' GAMEINFO blocks, the export's one function and no dumped record's fields",
    ),
    (
        "diff/held_thirty_fifth.rs",
        "parity held out's thirty-fifth (item 5425): the lister of eight of the value sweep's values, the dimensions with the most values none of the 272 declared games holds and from each the value farthest from every held one, each value's page declared on the Huge map with eight seats and its mint, its human fighting from round 1, a battery of held_out's scored by checksum::playback's twelve state checksums; it reads the rule lobbies' GAMEINFO blocks and no dumped record's fields",
    ),
    (
        "diff/held_thirty_fourth.rs",
        "parity held out's thirty-fourth (items 5383 and 5402): the lister of every value the page offers that none of the 264 declared games holds, and the sweep of one lobby a value, the start sweep's row 9 on the Huge map with eight seats and that value set, each client-recorded start scored by checksum::playback's twelve state checksums to state 254, then the lister's eight declared on the Huge map with their mint; it reads the rule lobbies' GAMEINFO blocks and no dumped record's fields",
    ),
    (
        "diff/held_thirty_third.rs",
        "parity held out's thirty-third (items 5362 and 5377): the lister of what the 256 declared games' lobbies cover, with each setting's parting rate, and the start sweep of every rule lobby no battery has declared at the Huge size, each seated there with eight seats and asked of the recipe, each client-recorded start scored by checksum::playback's twelve state checksums to state 254; then eight rows of residue 9 declared again on the Huge map with eight seats, its human fighting from round 1 by held_fought's war rule with the AI toggle a pair, a battery of held_out's, each client-recorded game scored by checksum::playback's twelve state checksums; it reads the rule lobbies' GAMEINFO blocks and no dumped record's fields",
    ),
    (
        "diff/held_twenty_ninth.rs",
        "parity held out's twenty-ninth (item 5272): eight rows of residue 1 declared again on the Huge map with eight seats, its human fighting from round 1 by held_fought's war rule with the AI toggle a pair, a battery of held_out's, each client-recorded game scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_all.rs",
        "the readers of every held-out game's row (item 5768): the batteries' score pins and game_end's ends, each judged against the row rondata::walk leaves of a game; it plays no game and reads no dumped record's fields",
    ),
    (
        "diff/held_leaves.rs",
        "the table of every leaf read off a held-out row, by its row, and what holds it to the sources of diff/ (item 5784); its tests are the late batteries' leaves, each a window_agrees or a walk of a ranges take; it compares no dumped field itself",
    ),
    (
        "diff/held_rows.rs",
        "the readers of a battery's games' rows (item 5773): a battery's pins as data, each judged against the row rondata::walk leaves of a game, its end, its arms, its gates, its orders held and its twelve sums; it plays no game and reads no dumped record's fields",
    ),
    (
        "diff/held_seventeenth.rs",
        "parity held out's seventeenth (item 5094): eight rows of residue 9 declared on the Standard map with four seats, a battery of held_out's, each client-recorded game scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_sixteenth.rs",
        "parity held out's sixteenth (items 5080, 5093): eight rows declared on the Standard map with four seats, a battery of held_out's, each client-recorded game scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/mesa_game.rs",
        "the Mesa game on state (item 4905): the draws battery's ninth lobby declared, its file row 115's re-closed on 24,000, scored by checksum::playback's twelve state checksums; it reads no dumped record's fields",
    ),
    (
        "diff/held_probe.rs",
        "the held-leaf probe (item 4159's eighteenth residue): off unless switched on by name, it reports the cells the leader-record sites already compare; it compares no field itself",
    ),
    (
        "diff/held_seams.rs",
        "the held-out walks' seam counter (item 4580): compiled only under the seam-count feature, it lists the sim's seam! hooks each walk enters and pins launch_point's fallback rounds and the turrets borne from no node; it compares no field",
    ),
    (
        "diff/transfer.rs",
        "the transfer harness (item 4159's step T): the crate's steps run on the original's printed record against its next printed record; no simulation runs, so no field of ours is compared",
    ),
    (
        "diff/drawn_games.rs",
        "the renderer census's list of games (item 4166): each late-age pair's and battery word's captures and length, read from their own modules; it compares nothing",
    ),
    (
        "diff/pivot_tables.rs",
        "the pivot tables (items 5568, 5570): the original's `get_position` under the emulator, cell by cell, against sim::data::pivot's nodes and releases; it reads no dumped record's fields",
    ),
    (
        "diff/pivot_tables/launch.rs",
        "the launch bays' sweeps (item 5721): the original's `get_position` under the emulator, heading by heading, against sim::data::launch's bays; it reads no dumped record's fields",
    ),
    (
        "diff/pivot_tables/release.rs",
        "the pivot releases' and nodes' sweeps (item 5721): the original's `get_position` under the emulator, cell by cell, against sim::data::pivot; it reads no dumped record's fields",
    ),
    (
        "diff/pivot_tables/turn.rs",
        "the turn table (item 5721): the original's `turn_speed` on one real frame's figures against sim::movement's; it reads no dumped record's fields",
    ),
    (
        "diff/checksum_lines.rs",
        "a checksum line's byte image against the instrument's stream of a packet, range by range; of the dump it reads one printed checksum value, no record's fields",
    ),
    (
        "diff/checksum_frames.rs",
        "the original's fifteen checksum values every frame (the hook, item 4214) against printed records' sums and our lines' Adler, and the minted packets' streams range by range; it reads no dump record's fields",
    ),
    (
        "diff/checksum_frames/record.rs",
        "step R's record (item 4248): the original's fold ranges on lines 0 to 7, every frame, against the hook's sets, the packets' streams and our lines' byte images, range by range; it reads no dump record",
    ),
    (
        "diff/checksum_lines/packets.rs",
        "the twelve state lines' byte images against the instrument's stream of every packet on disk, range by range (item 4188); it reads no dump record",
    ),
    (
        "diff/checksum_lines/packets/building_slots.rs",
        "compares 22-byte building ranges with packet streams by owner and object across four games (item 4372)",
    ),
    (
        "diff/checksum_lines/packets/city_names.rs",
        "each live city's CityData +0x90 name, read off the packet itself (tools/recomp/city_names.py), against ours at the same (who, o) (item 4416); it reads no dump record",
    ),
    (
        "diff/checksum_lines/deaths.rs",
        "compares the death pool with original packet bytes at a scout disband and a combat boundary (item 4363)",
    ),
    (
        "diff/checksum_lines/world.rs",
        "the world line's byte image against the instrument's stream of a packet, section by section; of the dump it reads the record's printed World sums, no record's fields",
    ),
    (
        "diff/start.rs",
        "the lobby-built frame 0 against build_sim's install of the same start, Sim with Sim; no dump record is read",
    ),
    (
        "diff/start_walk.rs",
        "the built start against the installed one, Sim with Sim, and the lobby's walk through the harness's own differs; no dump record is read here",
    ),
    (
        "diff/minted.rs",
        "a script's packages into our file and through the order door, walked by start_walk's walk; it reads named fields of the orders' objects on both sides and its whole-record comparison is harness.rs's",
    ),
    (
        "diff/negotiated.rs",
        "the window's treaty and tribute minted and played back (item 5336): walked by minted.rs's walk, it reads named fields of two leaders' DIPLOMACY records and buckets on both sides; its whole-record comparison is harness.rs's",
    ),
    (
        "diff/cant_reach.rs",
        "the cant_reach tally and its pins; the row is compared in harness.rs's widen_block",
    ),
    (
        "diff/testkit/whole_capture.rs",
        "bounded observation readers; original comparisons stay in city/unit/order",
    ),
    (
        "diff/golden/observations.rs",
        "owned source observations and codec; comparisons remain in golden.rs",
    ),
    (
        "diff/third_pair/replay.rs",
        "window replay setup/reuse and fresh-state audit; original-record comparisons remain in third_pair.rs",
    ),
    (
        "diff/oracle.rs",
        "decoded original observations; all simulation comparisons remain in harness.rs",
    ),
    (
        "diff/oracle/codec.rs",
        "exhaustive owned-observation codec and corruption checks, not simulation comparison",
    ),
    (
        "diff/oracle/gc.rs",
        "the decoded cache's collector (which generations a sweep keeps), not simulation comparison",
    ),
    (
        "diff/harness/prefix.rs",
        "scoped replay state and installation reuse; all oracle comparisons remain in harness.rs",
    ),
    (
        "diff/harness/trunk.rs",
        "checkpoints along a silent run-up, keyed by the state's own print; a run-up compares nothing against the oracle",
    ),
    (
        "diff/audit.rs",
        "the correction audit pinned at zero on every whole pair (Loop 3728): it reads the harness's own install counters and compares no field of the original's records",
    ),
    (
        "diff/bantu_ancient_pair.rs",
        "the Ancient-start Bantu pair's walks: it compares no field itself (item 3562)",
    ),
    (
        "diff/battery.rs",
        "the held-out battery's walks: it compares no field itself, and its measure is the draw stream's first parting (DECISIONS 61 §6)",
    ),
    (
        "diff/coverage.rs",
        "its UNREAD pin names the keys nothing reads",
    ),
    (
        "diff/corpus_floor.rs",
        "every scored word walked once in one process by the floor tests' own stand-up and walk (item 4216): it compares no field itself, and its measure is the draw stream's length, third.rs's and second.rs's",
    ),
    (
        "diff/coverage_pair.rs",
        "the coverage pair's walks and fixture checks: per-record comparisons live in harness.rs (item 1466)",
    ),
    (
        "diff/french_word.rs",
        "the battery's French word's walks: it compares no field itself, and its widening is harness.rs's (item 3347)",
    ),
    (
        "diff/german_sahara_word.rs",
        "the battery's German word at Great Sahara's walks: it compares no field itself, and its widening is harness.rs's (item 3378)",
    ),
    (
        "diff/german_word.rs",
        "the battery word's walks: it compares no field itself, and its widening is harness.rs's (item 2904)",
    ),
    (
        "diff/iroquois_word.rs",
        "the battery's second word's walks: it compares no field itself, and its widening is harness.rs's (item 3107)",
    ),
    (
        "diff/spanish_east_word.rs",
        "the battery's East Indies Spanish word's walks: it compares no field itself, and its widening is harness.rs's (item 3367)",
    ),
    (
        "diff/inca_word.rs",
        "the battery's Inca word's walks: it compares no field itself, and its widening is harness.rs's (item 3360)",
    ),
    (
        "diff/turkish_word.rs",
        "the battery's Turkish word's walks: it compares no field itself, and its widening is harness.rs's (item 3380)",
    ),
    (
        "diff/spanish_lakes_word.rs",
        "the battery's Spanish word at Great Lakes' walks: it compares no field itself, and its widening is harness.rs's (item 3390)",
    ),
    (
        "diff/american_lakes_word.rs",
        "the battery's American word at Great Lakes' walks: it compares no field itself, and its widening is harness.rs's (item 3384)",
    ),
    (
        "diff/american_word.rs",
        "the battery's American word's walks: it compares no field itself, and its widening is harness.rs's (item 3374)",
    ),
    (
        "diff/aztec_word.rs",
        "the battery's Aztec word's walks: it compares no field itself, and its widening is harness.rs's (item 3361)",
    ),
    (
        "diff/dutch_sahara_word.rs",
        "the battery's Dutch word at Great Sahara's walks: it compares no field itself, and its widening is harness.rs's (item 3369)",
    ),
    (
        "diff/egyptian_classical_pair.rs",
        "the Egyptian Classical pair's walks: it compares no field itself (item 3585)",
    ),
    (
        "diff/german_ancient_pair.rs",
        "the Ancient-start German pair's walks: it compares no field itself (item 3596)",
    ),
    (
        "diff/aztec_ancient_pair.rs",
        "the Ancient-start Aztec pair's walks: it compares no field itself (item 3604)",
    ),
    (
        "diff/russian_medieval_pair.rs",
        "the held-Medieval Russian pair's walks: it compares no field itself (item 3605)",
    ),
    (
        "diff/japanese_ancient_pair.rs",
        "the Ancient-start Japanese pair's walks: it compares no field itself (item 3602)",
    ),
    (
        "diff/maya_ancient_pair.rs",
        "the Ancient-start Maya pair's walks: it compares no field itself (item 3587)",
    ),
    (
        "diff/egyptian_gunpowder_pair.rs",
        "the Egyptian Gunpowder pair's walks: it compares no field itself (item 3603)",
    ),
    (
        "diff/french_classical_pair.rs",
        "the French Classical pair's walks: it compares no field itself (item 3607)",
    ),
    (
        "diff/roman_medieval_pair.rs",
        "the Roman Medieval pair's walks: it compares no field itself (item 3620)",
    ),
    (
        "diff/inca_classical_pair.rs",
        "the Inca Classical pair's walks: it compares no field itself (item 3606)",
    ),
    (
        "diff/dutch_medieval_pair.rs",
        "the Dutch Medieval pair's walks: it compares no field itself (item 3619)",
    ),
    (
        "diff/mongol_gunpowder_pair.rs",
        "the Mongol Gunpowder pair's walks: it compares no field itself (item 3623)",
    ),
    (
        "diff/bantu_medieval_pair.rs",
        "the Bantu Medieval pair's walks: it compares no field itself (item 3624)",
    ),
    (
        "diff/chinese_gunpowder_pair.rs",
        "the Chinese Gunpowder pair's walks: it compares no field itself (item 3625)",
    ),
    (
        "diff/greek_gunpowder_pair.rs",
        "the Greek Gunpowder pair's walks: it compares no field itself (item 3626)",
    ),
    (
        "diff/spanish_gunpowder_pair.rs",
        "the Spanish Gunpowder pair's walks: it compares no field itself (item 3627)",
    ),
    (
        "diff/lakota_gunpowder_pair.rs",
        "the Lakota Gunpowder pair's walks: it compares no field itself (item 3628)",
    ),
    (
        "diff/iroquois_enlightenment_pair.rs",
        "the Iroquois Enlightenment pair's walks: it compares no field itself (item 3629)",
    ),
    (
        "diff/aztec_medieval_pair.rs",
        "the Aztec Medieval pair's walks: it compares no field itself (item 3647)",
    ),
    (
        "diff/indian_enlightenment_pair.rs",
        "the Indian Enlightenment pair's walks: it compares no field itself (item 3649)",
    ),
    (
        "diff/american_enlightenment_pair.rs",
        "the American Enlightenment pair's walks: it compares no field itself (item 3650)",
    ),
    (
        "diff/british_classical_pair.rs",
        "the British Classical pair's walks: it compares no field itself (item 3651)",
    ),
    (
        "diff/british_industrial_pair.rs",
        "the British Industrial pair's walks: it compares no field itself (item 3668)",
    ),
    (
        "diff/american_industrial_pair.rs",
        "the American Industrial pair's walks: it compares no field itself (item 3669)",
    ),
    (
        "diff/russian_gunpowder_pair.rs",
        "the Russian Gunpowder pair's walks: it compares no field itself (item 3670)",
    ),
    (
        "diff/persian_classical_pair.rs",
        "the Persian Classical pair's walks: it compares no field itself (item 3652)",
    ),
    (
        "diff/japanese_medieval_pair.rs",
        "the Japanese Medieval pair's walks: it compares no field itself (item 3664)",
    ),
    (
        "diff/korean_medieval_pair.rs",
        "the Korean Medieval pair's walks: it compares no field itself (item 3665)",
    ),
    (
        "diff/german_industrial_pair.rs",
        "the German Industrial pair's walks: it compares no field itself (item 3667)",
    ),
    (
        "diff/roman_gunpowder_pair.rs",
        "the Roman Gunpowder pair's walks: it compares no field itself (item 3671)",
    ),
    (
        "diff/french_enlightenment_pair.rs",
        "the French Enlightenment pair's walks: it compares no field itself (item 3672)",
    ),
    (
        "diff/mongol_enlightenment_pair.rs",
        "the Mongol Enlightenment pair's walks: it compares no field itself (item 3673)",
    ),
    (
        "diff/greek_enlightenment_pair.rs",
        "the Greek Enlightenment pair's walks: it compares no field itself (item 3674)",
    ),
    (
        "diff/lakota_enlightenment_pair.rs",
        "the Lakota Enlightenment pair's walks: it compares no field itself (item 3695)",
    ),
    (
        "diff/chinese_enlightenment_pair.rs",
        "the Chinese Enlightenment pair's walks: it compares no field itself (item 3675)",
    ),
    (
        "diff/japanese_enlightenment_pair.rs",
        "the Japanese Enlightenment pair's walks: it compares no field itself (item 3696)",
    ),
    (
        "diff/egyptian_industrial_pair.rs",
        "the Egyptian Industrial pair's walks: it compares no field itself (item 3700)",
    ),
    (
        "diff/spanish_industrial_pair.rs",
        "the Spanish Industrial pair's walks: it compares no field itself (item 3697)",
    ),
    (
        "diff/persian_gunpowder_pair.rs",
        "the Persian Gunpowder pair's walks: it compares no field itself (item 3698)",
    ),
    (
        "diff/inca_industrial_pair.rs",
        "the Inca Industrial pair's walks: it compares no field itself (item 3699)",
    ),
    (
        "diff/french_medieval_pair.rs",
        "the French Medieval pair's walks: it compares no field itself (item 3717)",
    ),
    (
        "diff/classical_melee.rs",
        "the second melee's walks: it compares no field itself (item 3774)",
    ),
    (
        "diff/information_melee.rs",
        "the third melee's walks: it compares no field itself (item 3797)",
    ),
    (
        "diff/corpse_melee.rs",
        "the sixth melee's walks and its death-pool census (item 3971)",
    ),
    (
        "diff/sea_melee.rs",
        "the fourth melee's walks: it compares no field itself (item 3847)",
    ),
    (
        "diff/diplomacy_take.rs",
        "step VII-a's walks of the diplomacy take (item 4206): its record comparison is leader.rs's rows against theirs, and its own reads are the take's movers on the original's record alone",
    ),
    (
        "diff/airbase_melee.rs",
        "the fifth melee's walks: it compares no field itself (item 3868)",
    ),
    (
        "diff/gunpowder_melee.rs",
        "the first melee's walks: it compares no field itself (item 3733)",
    ),
    (
        "diff/maya_information_pair.rs",
        "the Maya Information pair's walks: it compares no field itself (item 3726)",
    ),
    (
        "diff/egyptian_information_pair.rs",
        "the Egyptian Information pair's walks: it compares no field itself (item 3720)",
    ),
    (
        "diff/russian_information_pair.rs",
        "the Russian Information pair's walks: it compares no field itself (item 3721)",
    ),
    (
        "diff/german_modern_pair.rs",
        "the German Modern pair's walks: it compares no field itself (item 3719)",
    ),
    (
        "diff/japanese_modern_pair.rs",
        "the Japanese Modern pair's walks: it compares no field itself (item 3722)",
    ),
    (
        "diff/bantu_modern_pair.rs",
        "the Bantu Modern pair's walks: it compares no field itself (item 3723)",
    ),
    (
        "diff/chinese_modern_pair.rs",
        "the Chinese Modern pair's walks: it compares no field itself (item 3751)",
    ),
    (
        "diff/british_modern_pair.rs",
        "the British Modern pair's walks: it compares no field itself (item 3752)",
    ),
    (
        "diff/roman_modern_pair.rs",
        "the Roman Modern pair's walks: it compares no field itself (item 3771)",
    ),
    (
        "diff/french_information_pair.rs",
        "the French Information pair's walks: it compares no field itself (item 3773)",
    ),
    (
        "diff/spanish_information_pair.rs",
        "the Spanish Information pair's walks: it compares no field itself (item 3866)",
    ),
    (
        "diff/german_industrial_moderate_pair.rs",
        "the German Industrial Moderate pair's walks: it compares no field itself (item 3867)",
    ),
    (
        "diff/turkish_information_pair.rs",
        "the Turkish Information pair's walks: it compares no field itself (item 3772)",
    ),
    (
        "diff/aztec_modern_pair.rs",
        "the Aztec Modern pair's walks: it compares no field itself (item 3750)",
    ),
    (
        "diff/egyptian_modern_pair.rs",
        "the Egyptian Modern pair's walks: it compares no field itself (item 3724)",
    ),
    (
        "diff/american_information_pair.rs",
        "the American Information pair's walks: it compares no field itself (item 3725)",
    ),
    (
        "diff/spanish_modern_pair.rs",
        "the Spanish Modern pair's walks: it compares no field itself (item 3718)",
    ),
    (
        "diff/greek_medieval_pair.rs",
        "the Greek Medieval pair's walks: it compares no field itself (item 3703)",
    ),
    (
        "diff/mongol_medieval_pair.rs",
        "the Mongol Medieval pair's walks: it compares no field itself (item 3702)",
    ),
    (
        "diff/british_medieval_pair.rs",
        "the British Medieval pair's walks: it compares no field itself (item 3701)",
    ),
    (
        "diff/inca_enlightenment_pair.rs",
        "the Inca Enlightenment pair's walks: it compares no field itself (item 3648)",
    ),
    (
        "diff/korean_classical_pair.rs",
        "the Korean Classical pair's walks: it compares no field itself (item 3601)",
    ),
    (
        "diff/spanish_classical_pair.rs",
        "the Spanish Classical pair's walks: it compares no field itself (item 3586)",
    ),
    (
        "diff/iroquois_ancient_pair.rs",
        "the Ancient-start Iroquois pair's walks: it compares no field itself (item 3584)",
    ),
    (
        "diff/iroquois_sahara_word.rs",
        "the battery's Iroquois word at Great Sahara's walks: it compares no field itself, and its widening is harness.rs's (item 3375)",
    ),
    (
        "diff/korean_word.rs",
        "the battery's Korean word's walks: it compares no field itself, and its widening is harness.rs's (item 3365)",
    ),
    (
        "diff/persian_word.rs",
        "the battery's Persian word's walks: it compares no field itself, and its widening is harness.rs's (item 3355)",
    ),
    (
        "diff/lakota_word.rs",
        "the battery's Lakota word's walks: it compares no field itself, and its widening is harness.rs's (item 3345)",
    ),
    (
        "diff/bantu_word.rs",
        "the battery's Bantu word's walks: it compares no field itself, and its widening is harness.rs's (item 3343)",
    ),
    (
        "diff/maya_word.rs",
        "the battery's Maya word's walks: it compares no field itself, and its widening is harness.rs's (item 3338)",
    ),
    (
        "diff/egyptian_word.rs",
        "the battery's Egyptian word's walks: it compares no field itself, and its widening is harness.rs's (item 3332)",
    ),
    (
        "diff/greek_word.rs",
        "the battery's Greek word's walks: it compares no field itself, and its widening is harness.rs's (item 3326)",
    ),
    (
        "diff/inca_sahara_word.rs",
        "the battery's Inca word at Great Sahara's walks: it compares no field itself, and its widening is harness.rs's (item 3385)",
    ),
    (
        "diff/indian_sahara_word.rs",
        "the battery's Indian word at Great Sahara's walks: it compares no field itself, and its widening is harness.rs's (item 3383)",
    ),
    (
        "diff/indian_word.rs",
        "the battery's Indian word's walks: it compares no field itself, and its widening is harness.rs's (item 3335)",
    ),
    (
        "diff/russian_word.rs",
        "the battery's Russian word's walks: it compares no field itself, and its widening is harness.rs's (item 3342)",
    ),
    (
        "diff/japanese_word.rs",
        "the battery's Japanese word's walks: it compares no field itself, and its widening is harness.rs's (item 3331)",
    ),
    (
        "diff/spanish_word.rs",
        "the battery's Great Sahara word's walks: it compares no field itself, and its widening is harness.rs's (item 3318)",
    ),
    (
        "diff/dutch_word.rs",
        "the battery's fifth word's walks: it compares no field itself, and its widening is harness.rs's (item 3329)",
    ),
    (
        "diff/roman_word.rs",
        "the battery's third word's walks: it compares no field itself, and its widening is harness.rs's (item 3314)",
    ),
    (
        "diff/lakota_pair.rs",
        "the peace pair's walks: it compares no field itself, and its widening is harness.rs's (item 2320)",
    ),
    (
        "diff/aztec_alltech_pair.rs",
        "the late-age Aztec pair's walks: it compares no field itself, and its widening is harness.rs's (item 3507)",
    ),
    (
        "diff/german_alltech_pair.rs",
        "the first late-age pair's walks: it compares no field itself, and its widening is harness.rs's (item 3506)",
    ),
    (
        "diff/greek_classical_pair.rs",
        "the held Classical pair's walks: it compares no field itself (item 3557)",
    ),
    (
        "diff/japanese_gunpowder_pair.rs",
        "the held Gunpowder Japanese pair's walks: it compares no field itself (item 3563)",
    ),
    (
        "diff/chinese_medieval_pair.rs",
        "the held Medieval Chinese pair's walks: it compares no field itself (item 3560)",
    ),
    (
        "diff/korean_ancient_pair.rs",
        "the Ancient-start pair's walks: it compares no field itself (item 3559)",
    ),
    (
        "diff/lakota_medieval_pair.rs",
        "the held Medieval Lakota pair's walks: it compares no field itself (item 3561)",
    ),
    (
        "diff/mongol_classical_pair.rs",
        "the held Classical Mongol pair's walks: it compares no field itself (item 3558)",
    ),
    (
        "diff/persian_medieval_pair.rs",
        "the held Medieval pair's walks: it compares no field itself (item 3535)",
    ),
    (
        "diff/roman_classical_pair.rs",
        "the held Classical pair's walks: it compares no field itself (item 3556)",
    ),
    (
        "diff/russian_modern_pair.rs",
        "the held Modern pair's walks: it compares no field itself, and its widening is harness.rs's (item 3508)",
    ),
    (
        "diff/american_modern_pair.rs",
        "the land map's held Modern pair's walks: it compares no field itself, and its widenings are harness.rs's (item 3509)",
    ),
    (
        "diff/british_enlightenment_pair.rs",
        "the held Enlightenment pair's walks: it compares no field itself, and its widening is harness.rs's (item 3512)",
    ),
    (
        "diff/chinese_industrial_pair.rs",
        "the land map's held Industrial pair's walks: it compares no field itself, and its widenings are harness.rs's (item 3511)",
    ),
    (
        "diff/turkish_enlightenment_pair.rs",
        "the land map's held Enlightenment pair's walks: it compares no field itself, and its widenings are harness.rs's (item 3513)",
    ),
    (
        "diff/japanese_industrial_pair.rs",
        "the held Industrial pair's walks: it compares no field itself, and its widening is harness.rs's (item 3510)",
    ),
    (
        "diff/mongol_pair.rs",
        "the successor pair's walks: it compares no field itself, and its widening is harness.rs's (item 1728)",
    ),
    (
        "diff/second.rs",
        "the second pair's walks: it compares no field itself, and its widenings are harness.rs's",
    ),
    (
        "diff/sahara_mongol.rs",
        "the third map in the successor pair's lobby: its walks and fixture checks, and its widening is harness.rs's (item 2107)",
    ),
    (
        "diff/sahara_coverage.rs",
        "the third map in the coverage pair's lobby: its walks and fixture checks, and its widening is harness.rs's (item 1538)",
    ),
    (
        "diff/sahara_toughest.rs",
        "the third map at Toughest's walks: it compares no field itself, and its widening is harness.rs's",
    ),
    (
        "diff/slots.rs",
        "a guard over the harness's own source: it reads no dump and compares no field",
    ),
    (
        "diff/third.rs",
        "the third map's walks: it compares no field itself, and its widening is harness.rs's",
    ),
    (
        "diff/third_pair.rs",
        "the third pair's fixture checks and delegated walks; per-record comparisons live in harness.rs",
    ),
    (
        "diff/walk_coverage.rs",
        "our walk's coverage (item 5009): an ignored pin on tools/walk_coverage.py's report of the sim's lines the whole games execute; it compares no field",
    ),
];

/// The parser's own containers, which carry no field the original writes:
/// `Block` and `Log` are the reader's cursor and its index, `Initial` and
/// `ConstantDump` hold parsed aggregates rather than dumped scalars. They
/// are excluded by name because nothing distinguishes them structurally,
/// and a ledger that lists `Log::preamble` as a missing widening is a
/// ledger nobody reads.
#[cfg(test)]
const NOT_THE_ORIGINAL_S: &[&str] = &["Block", "Log", "Initial", "ConstantDump"];

/// One parsed record and the field names it carries.
#[derive(Debug)]
pub struct Record {
    pub name: String,
    pub fields: Vec<String>,
}

/// Every `pub struct` of the parser, with its `pub` field names. Doc
/// comments, attributes and non-`pub` fields are skipped; a lifetime or
/// generic parameter on the name is dropped, so `CellDump<'a>` is
/// `CellDump`.
pub fn records(src: &str) -> Vec<Record> {
    let mut out: Vec<Record> = Vec::new();
    let mut open = false;
    for line in src.lines() {
        if !open {
            let Some(rest) = line.strip_prefix("pub struct ") else {
                continue;
            };
            let name: String = rest
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            // `Name<'a> {` and `Name {` have fields; `Name;` does not.
            if rest.contains('{') {
                out.push(Record {
                    name,
                    fields: Vec::new(),
                });
                open = true;
            }
            continue;
        }
        if line == "}" {
            open = false;
            continue;
        }
        let Some(rest) = line.trim_start().strip_prefix("pub ") else {
            continue;
        };
        let field: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect();
        // A field line ends its name with a colon; `pub fn` and `pub const`
        // do not.
        if field.is_empty() || !rest[field.len()..].starts_with(':') {
            continue;
        }
        out.last_mut().expect("a struct is open").fields.push(field);
    }
    out
}

/// Every identifier `src` names, as `.ident` or as the string `"ident"`.
/// Both forms count because a comparison row labels the field with the
/// original's own name as often as it reads it.
pub fn named(src: &str) -> std::collections::HashSet<String> {
    let b = src.as_bytes();
    let mut out = std::collections::HashSet::new();
    for (i, c) in b.iter().enumerate() {
        if *c != b'.' && *c != b'"' {
            continue;
        }
        // `1.5` and `0.` are not field accesses.
        if b.get(i + 1).is_some_and(u8::is_ascii_digit) {
            continue;
        }
        let s: String = b[i + 1..]
            .iter()
            .take_while(|c| c.is_ascii_alphanumeric() || **c == b'_')
            .map(|c| *c as char)
            .collect();
        if !s.is_empty() {
            out.insert(s);
        }
    }
    out
}

/// `diff.rs` split into its functions: `(name, body)`. A function runs from
/// its `fn name(` line to the next one, so a helper between two tests is
/// attributed to the one above it. That is coarse in the safe direction —
/// it can only make a field look *better* covered than it is, never worse.
pub fn test_bodies(src: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for line in src.lines() {
        if let Some(at) = line.find("fn ") {
            let after = &line[at + 3..];
            let name: String = after
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !name.is_empty() && after[name.len()..].starts_with('(') {
                out.push((name, String::new()));
            }
        }
        if let Some(last) = out.last_mut() {
            last.1.push_str(line);
            last.1.push('\n');
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fields of the original's own records that `diff.rs` never names.
    /// **23 on 2026-09-03.** The pin may only fall: a widening deletes
    /// rows, and a field the parser gains arrives here until somebody
    /// compares it, which is the point.
    /// **19 on 2026-09-06**, when item 237 gave the `GROUPORDER` row a
    /// comparison — `group_angle`, `group_id` and `in_group` left this
    /// half for the one below.
    /// **18 on 2026-09-17**, item 308: `UnitData::start_dist` is compared
    /// now (`FrameResult::search_compared`, `docs/PATHFINDER.md` §19). It
    /// had been parsed since item 301 and read only off the original's own
    /// dump, which is exactly the shape this half exists to catch.
    /// **14 on 2026-09-21**, item 478: `BuildDump::build_masks`. It was
    /// the sharpest instance this ledger has produced — the field is
    /// written at every detail level, the reader has carried it since the
    /// `BUILDDATA` block existed, and it was not merely uncompared but
    /// **unparsed**, because `build_of` took it off `BUILDDATA` where the
    /// record writes it at `WALLDATA`'s indent. Its `0x100` is the road
    /// replan flag, and it held Great Lakes' word at 10234 for four items
    /// while sitting in every block of every capture on the disk
    /// (`docs/ROADS.md` §1.2).
    /// Lowered 10 → 9 by item 4162, whose six leader keys left the uncompared list.
    const UNCOMPARED: usize = 9;

    /// Fields exactly one test function names — the per-capture half.
    /// **41 on 2026-09-04**, down from 51 when run68's window widened
    /// `idle`, `path_recursion`, `safe`, the collision block and the crew
    /// track onto a second capture, one more when item 190 gave `stance` a
    /// second reader — this ledger had named it as a single-capture field
    /// the day before run68 found it wrong — and one more when item 210
    /// gave `des_angle` a third. This one is a *ceiling on fragility*, not
    /// a target of zero: a field a single window can see is not a defect,
    /// it is a field whose next capture should be asked to carry it too.
    /// **44 on 2026-09-06**, and this is the one direction in which a
    /// rise is progress: item 237's three `GROUPORDER` fields arrived
    /// here *from* the uncompared half, which fell by three at the same
    /// time. Only run76 marches a formation, so they are single-capture
    /// until run79's squad is windowed too.
    /// **45 on 2026-09-07**, item 271: `GuyData::last_x`/`last_y` arrive as
    /// `Guy::last_pos` and only run86's window reads them. They are what
    /// tells a figure that was *placed* from one that walked, which is how
    /// `Leader::gain_tech`'s age snap is read off a dump at all
    /// (`docs/TECH.md`, "An age snaps every figure"); the same item's
    /// `BuildDump::max_age` lands with more than one reader and so does not
    /// count here.
    /// **46 on 2026-09-17**, item 308: `UnitDump::uid` arrives, named by
    /// the corpus sweep alone. It is the identity behind the per-player
    /// `o`, and it is parsed because a claim about a field nothing clears
    /// cannot be carried by a slot number — run16's `1/9` reads
    /// `start_dist` 768 under `uid 17` and 0 under `uid 25`. It stays
    /// single-capture until a window test has a reason to link on it.
    /// **41 on 2026-09-21**, item 478 — and this half did **not** move on
    /// that item. It had been 41 since some earlier landing and the
    /// ceiling stayed at 46, which the "it fell" guard could not see
    /// while the other half sat exactly on its own tolerance. Lowered to
    /// what the tree prints, so the next field that comes to rest on one
    /// capture fails this.
    /// **40 on 2026-09-22, item 484.** `UnitDump` gained `damage_frac`
    /// and the hit-point record went into [`crate::diff::compare`], so
    /// `myhits` and `damage` are named by more than one window now.
    /// Lowered to what the tree prints for item 478's reason.
    /// **39 on 2026-09-22, item 485.** `UnitDump` gained the overkill
    /// window — `damage_frame`, `damage_o`, `damage_who` — and all three
    /// went into [`crate::diff::compare`] *and* run100's own word-block
    /// walk in the same landing, so a record family that arrived with
    /// three new fields cost the ledger nothing and gave back one.
    /// Lowered again for item 478's reason.
    /// Lowered 14 → 10 and 39 → 36 by the eleventh pass, when the ledger's
    /// list was checked against the directory and six differs joined it
    /// (`leader.rs` among them): four fields called uncompared and three
    /// called single-capture had been compared all along.
    /// Lowered 36 → 29 by item 4162: its leader keys are compared on every dump.
    /// Raised 29 → 30 by item 4229, deliberately: `HerdDump::good_o` is
    /// parsed to seat a dump's herd on its good (`Animal::work`'s herd arm),
    /// and only the herd block's existing reader names it; no differ
    /// compares the `HERD` record.
    const SINGLE_CAPTURE: usize = 30;

    /// **Every file under `src/diff/` is on the ledger or named as not a
    /// differ** (parked 517). The ledger's scope was a hand-kept list and
    /// nothing checked the list: `golden.rs` was missing until item 510
    /// and `leader.rs` until the eleventh pass, and each absence read as
    /// health — every field those two compared counted as uncompared or
    /// as single-capture. Made to fail first on the tip of 2026-09-23,
    /// where six files were in neither list.
    #[test]
    fn every_differ_module_is_on_the_ledger() {
        assert_eq!(DIFF.len(), DIFF_FILES.len());
        let root = std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/src"));
        let mut on_disk = vec!["diff.rs".to_string()];
        let mut dirs = vec![root.join("diff")];
        while let Some(d) = dirs.pop() {
            for e in std::fs::read_dir(&d).expect("src/diff") {
                let p = e.unwrap().path();
                if p.is_dir() {
                    dirs.push(p);
                } else if p.extension().is_some_and(|x| x == "rs") {
                    let rel = p.strip_prefix(root).unwrap().to_str().unwrap().to_string();
                    on_disk.push(rel);
                }
            }
        }
        on_disk.sort();
        let (_, golden_cases) = crate::testenv::source::golden();
        let (_, harness_cases) = crate::testenv::source::harness();
        let listed: std::collections::BTreeSet<&str> = DIFF_FILES
            .iter()
            .copied()
            .chain(NOT_A_DIFFER.iter().map(|(p, _)| *p))
            .chain(golden_cases.iter().map(String::as_str))
            .chain(harness_cases.iter().map(String::as_str))
            .collect();
        let missing: Vec<&str> = on_disk
            .iter()
            .map(String::as_str)
            .filter(|p| !listed.contains(p))
            .collect();
        assert!(
            missing.is_empty(),
            "under src/diff/ and on neither DIFF_FILES nor NOT_A_DIFFER: {missing:?}. A \
             differ's fields count as uncompared until its file is on the ledger; a file \
             that is not a differ is named with the reason"
        );
        let gone: Vec<&str> = listed
            .iter()
            .copied()
            .filter(|p| !on_disk.iter().any(|d| d == p))
            .collect();
        assert!(gone.is_empty(), "on the ledger and not on disk: {gone:?}");
    }

    /// **A comparison gated on both sides says which empty side is quiet**
    /// (parked 503). `compare_orders` reported an order's target only when
    /// *both* sides named one, so this crate's empty target read as agreeing
    /// with the dump's — under the word, green, three times in one function
    /// (items 462, 496, 502; `docs/COMBAT.md` §43.3.1). Every guard before
    /// this one was aimed at an instrument that says nothing; this is aimed
    /// at one that says *yes*. The grep is mechanical: each `if let (Some(`
    /// in a differ carries, within the six lines above it, a `both
    /// sides:` comment naming what an absent side means on each side — a
    /// field this crate does not model, a detail level that does not print
    /// it, or a real disagreement, which must not be quiet. Made to fail
    /// first on eight unannotated sites.
    #[test]
    fn a_comparison_gated_on_both_sides_says_which_side_is_quiet() {
        let mut bare = Vec::new();
        for (file, src) in DIFF_FILES.iter().zip(diff_sources().iter()) {
            let lines: Vec<&str> = src.lines().collect();
            for (i, l) in lines.iter().enumerate() {
                if !l.contains("if let (Some(") {
                    continue;
                }
                let above = &lines[i.saturating_sub(6)..i];
                if !above.iter().any(|a| a.contains("both sides:")) {
                    bare.push(format!("{file}:{}", i + 1));
                }
            }
        }
        assert!(
            bare.is_empty(),
            "a comparison gated on both sides being present, with no `// both sides:` \
             line above it saying what an absent side means: {bare:?}. A comparison \
             written as *compare when both carry it* reads an empty side as agreement"
        );
    }

    #[test]
    fn the_widening_ledger_counts_what_nothing_compares() {
        let recs: Vec<Record> = records(GAMELOG)
            .into_iter()
            .filter(|r| !NOT_THE_ORIGINAL_S.contains(&r.name.as_str()))
            .collect();
        assert!(
            recs.len() >= 18 && recs.iter().any(|r| r.name == "UnitDump"),
            "the parser's records did not parse: {} found",
            recs.len()
        );
        let diff = diff_sources().concat();
        let seen = named(&diff);
        // One pass over the file, not one per record: `named` is a byte
        // scan and the differ is 800 KB.
        let per_test: Vec<std::collections::HashSet<String>> = test_bodies(&diff)
            .iter()
            .map(|(_, body)| named(body))
            .collect();
        let readers = |f: &str| per_test.iter().filter(|n| n.contains(f)).count();

        let mut uncompared = 0usize;
        let mut single = 0usize;
        let mut rows: Vec<String> = Vec::new();
        for r in &recs {
            let missing: Vec<&str> = r
                .fields
                .iter()
                .filter(|f| !seen.contains(*f))
                .map(String::as_str)
                .collect();
            let thin: Vec<&str> = r
                .fields
                .iter()
                .filter(|f| seen.contains(*f) && readers(f) == 1)
                .map(String::as_str)
                .collect();
            uncompared += missing.len();
            single += thin.len();
            if missing.is_empty() && thin.is_empty() {
                continue;
            }
            rows.push(format!(
                "  {:<16} {:>2}/{:<2} uncompared{}{}",
                r.name,
                missing.len(),
                r.fields.len(),
                if missing.is_empty() {
                    String::new()
                } else {
                    format!(": {}", missing.join(", "))
                },
                if thin.is_empty() {
                    String::new()
                } else {
                    format!("\n{:<18} one capture only: {}", "", thin.join(", "))
                }
            ));
        }
        let total: usize = recs.iter().map(|r| r.fields.len()).sum();
        eprintln!(
            "the widening ledger, over {} of the original's records and {total} fields: \
             {uncompared} that nothing names, {single} that one capture names",
            recs.len()
        );
        for r in &rows {
            eprintln!("{r}");
        }
        assert!(
            uncompared <= UNCOMPARED && single <= SINGLE_CAPTURE,
            "the ledger grew: {uncompared} uncompared (pin {UNCOMPARED}) and {single} \
             single-capture (pin {SINGLE_CAPTURE}). A parsed field arrives here until \
             it is compared — widen the record that gained it, or move the pin \
             deliberately and say so in docs/QUEUE.md"
        );
        assert!(
            uncompared + 3 >= UNCOMPARED && single + 6 >= SINGLE_CAPTURE,
            "the ledger fell to {uncompared} uncompared and {single} single-capture, \
             against pins of {UNCOMPARED} and {SINGLE_CAPTURE} — lower them, so the \
             next field that goes uncompared still fails this"
        );
    }
}
