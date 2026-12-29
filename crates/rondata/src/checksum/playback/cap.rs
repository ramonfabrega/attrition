//! The population cap a lobby opens with, on the original's own state 0 (item
//! 5727, `docs/RECGAME.md` §287): six recordings of the survey of 2026-12-18
//! (`~/ron-survey/1223`, outside both archives) whose `leaders` line parted
//! there by the cap alone. Each opens on `STARTING_TECHNOLOGY` 8, every
//! technology, so every seat's Military level is 7 and its row 200.
use crate::checksum::{CHECKSUM_LINES, state};

/// The lines of recording `id` that part from the original's first set, the
/// state the setup leaves, by name with (ours, theirs). None without the
/// survey or the install.
fn parted_at_the_start(id: &str, map: &str) -> Option<Vec<(&'static str, Option<u32>, u32)>> {
    let inst = crate::testenv::install()?;
    let survey = std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
        .join("ron-survey/1223");
    let game = crate::testenv::experiment(&survey.join("recordings"), &format!("{id}-24000.rcx"));
    // The checksum hook's records alone: the logs run to 300 MB.
    let sums = crate::testenv::experiment(
        &survey.join("takes").join(id).join(map),
        "rontrace.log.sums",
    );
    let (Some(game), Some(sums)) = (game, sums) else {
        eprintln!("skipping: {id}'s recording or its sums are missing");
        return None;
    };
    let log = crate::trace::Log::read(&sums).unwrap();
    let sets = crate::trace::checksums::sets(&log);
    let theirs = sets.first().expect("a set");
    assert_eq!(theirs.frame, -1, "{id}: the setup's set");
    let rec = crate::recgame::read(&game.to_string_lossy()).unwrap();
    let loaded = crate::load::load(&inst).unwrap();
    let look = crate::artdata::BuildLook::new(&inst).with_types(&loaded.build_types);
    let tribes = inst.tribe_defs(&inst.rules().unwrap()).unwrap();
    let built = super::recording_start(&loaded, &rec);
    let ours = state::adlers(&built.sim, &look, &tribes);
    Some(
        ours.iter()
            .zip(&theirs.lines)
            .zip(CHECKSUM_LINES)
            .filter(|((a, b), _)| **a != Some(**b))
            .map(|((a, b), (name, _, _))| (name, *a, *b))
            .collect(),
    )
}

/// **The lobby's population limit bounds the cap**: `pop_cap` is the smaller
/// of the Military level's row and `pop_limits[info.pop_limit]`
/// (`Leader::calc_pop_cap@006dc490:75`). Ours held 200 in every seat of each,
/// s168's two for 50: its `leaders` line's low half read 300 too many. All
/// twelve lines of the setup's state, by the lobby's limit.
#[test]
fn the_lobby_s_limit_bounds_the_cap() {
    let mut parted = Vec::new();
    for (id, map, limit) in [
        ("s168", "map-0", 50),
        ("s189", "map-18", 100),
        ("s174", "map-4", 125),
        ("s196", "map-20", 150),
        ("s226", "map-15", 150),
    ] {
        let Some(lines) = parted_at_the_start(id, map) else {
            continue;
        };
        if !lines.is_empty() {
            parted.push((id, limit, lines));
        }
    }
    assert!(parted.is_empty(), "{parted:?}");
}

/// **A Nomad start leaves every cap 0**, whatever technology it opens with
/// (`Leader::init@006e3930:623`, past every setup technology): s030's seven
/// seats start with every technology and no city. Ours held 200 in each.
#[test]
fn a_nomad_start_leaves_every_cap_zero() {
    let Some(lines) = parted_at_the_start("s030", "map-21") else {
        return;
    };
    assert!(lines.is_empty(), "{lines:?}");
}

/// Recording `id` against its take, every line on every state to `last`, the
/// take's end, and whether ours ends there with it.
fn whole(id: &str, map: &str, last: i32, ends: bool) {
    let Some(install) = crate::testenv::install_root() else {
        return;
    };
    let survey = std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
        .join("ron-survey/1223");
    let game = crate::testenv::experiment(&survey.join("recordings"), &format!("{id}-24000.rcx"));
    let log = crate::testenv::experiment(&survey.join("takes").join(id).join(map), "rontrace.log");
    let (Some(game), Some(log)) = (game, log) else {
        eprintln!("skipping: {id}'s recording or its take is missing");
        return;
    };
    let s = super::diagnose_capture(install.as_ref(), &game, &log, last, None).unwrap();
    assert_eq!(s.first, [None; 12], "{id}");
    assert_eq!(s.agreed, [last as u32 + 1; 12], "{id}");
    assert_eq!(s.over, ends.then_some(last + 1), "{id}");
}

/// **Four of the survey's games are whole on the cap alone** (item 5727): each
/// parted on state 0 and on most lines behind it, and with the cap built
/// agrees on all twelve lines to the state the original ends it on, where ours
/// ends too.
#[test]
fn four_games_under_a_limit_or_nomad_are_whole() {
    whole("s168", "map-0", 1631, true);
    whole("s189", "map-18", 9000, true);
    whole("s226", "map-15", 4509, true);
    whole("s030", "map-21", 4111, true);
}

/// And s196, five seats under 150, on its 24,001 states.
#[test]
fn s196_under_a_limit_of_150_is_whole() {
    whole("s196", "map-20", 24000, false);
}
