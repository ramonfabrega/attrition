//! **The start, by size** (item 5095; DECISIONS 177 §7): every start on
//! disk but the sixteenth's eight is `MAP_SIZE 2`, the Small map. This is
//! the census of the other six: each of the fifteen maps `Mapgen:`
//! composes ([`crate::lobby::WHOLE_GAME_STYLES`]) at each `mapsizes` entry
//! but the Small, ninety lobbies, each built by [`crate::diff::from_lobby`]
//! from its block alone or refused by the refusal's name.
//!
//! **The lobby** is the harness's (`Choices::harness`: run53's choices,
//! seed 12345, a person's Nubians against the computer's British) with
//! `MAP_STYLE` set to the map, `MAP_SIZE` to the size, and computers added
//! to the size's seats, [`SIZE_SEATS`]: `Map::get_player_overage@0068b280`'s
//! nations for the size ([`crate::mapgen::overage_allowance`]). Each added
//! seat takes the next of [`ADDED_TRIBES`]; no seat is on a team. The
//! client mints the same lobby from the same choices
//! (`client --page-of <run53's capture> --set MAP_STYLE=<s> --set
//! MAP_SIZE=<k> --seat <t>…`), so a take of it is the original's state 0
//! of exactly the block this census builds.

use crate::lobby::{Choices, Event, Roster, SETTINGS};

/// The six `mapsizes` entries other than the Small (2), in the page's
/// order: Tiny 40, Arena 50, Standard 70, Large 80, Huge 90, Big Huge 100.
pub(crate) const SIZES: [u8; 6] = [0, 1, 3, 4, 5, 6];

/// The seats a lobby of each of [`SIZES`] holds: the size's nations by
/// `Map::get_player_overage` (Tiny and Arena 2, Standard 4, Large 6, Huge
/// and Big Huge 8).
pub(crate) const SIZE_SEATS: [usize; 6] = [2, 2, 4, 6, 8, 8];

/// The added computers' nations, in seat order after the harness's two:
/// Americans and Indians (the sixteenth's), then Germans, French, Chinese
/// and Egyptians — every one a nation the captures on disk seat.
pub(crate) const ADDED_TRIBES: [u8; 6] = [20, 21, 12, 10, 14, 7];

/// The census's lobbies: the fifteen maps at the six sizes.
pub(crate) const BY_SIZE_LOBBIES: usize = 90;

/// **Of [`BY_SIZE_LOBBIES`], those [`census`] calls built** (item 5095:
/// 90 at its first act, every `from_lobby` step carried on each).
pub(crate) const BY_SIZE_BUILT: usize = 90;

/// The lobby of map `style` at size `size`: the harness's choices, the
/// size and the map set, then the seats added.
pub(crate) fn sized(roster: &Roster, style: i32, size: u8) -> Result<Choices, String> {
    let k = SIZES
        .iter()
        .position(|&s| s == size)
        .ok_or(format!("size {size} is not one of the six"))?;
    let at = |name: &str| SETTINGS.iter().position(|s| *s == name).expect(name);
    let mut c = Choices::harness(roster)?;
    let mut events = vec![
        Event::Set {
            setting: at("MAP_STYLE"),
            value: u8::try_from(style).map_err(|e| e.to_string())?,
        },
        Event::Set {
            setting: at("MAP_SIZE"),
            value: size,
        },
    ];
    for (i, &tribe) in ADDED_TRIBES
        .iter()
        .enumerate()
        .take(SIZE_SEATS[k].saturating_sub(c.seats.len()))
    {
        events.push(Event::AddSeat);
        events.push(Event::Nation { seat: 2 + i, tribe });
    }
    for e in events {
        c.apply(&e, roster).map_err(|why| format!("{e:?}: {why}"))?;
    }
    Ok(c)
}

/// What the builder made of one lobby: built, or the first step it did
/// not carry with the walk's notes, or a panic's message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Census {
    Built,
    Refused { step: String, notes: Vec<String> },
    Panicked(String),
}

/// The census of one lobby, a panic caught and named.
pub(crate) fn census(loaded: &crate::load::Loaded, c: &Choices) -> Census {
    let page = c.lobby();
    let (info, players) = page.borrowed();
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        crate::diff::from_lobby(loaded, &info, &players, sim::Tuning::RON)
    }));
    match got {
        Err(p) => Census::Panicked(
            p.downcast_ref::<String>()
                .cloned()
                .or_else(|| p.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_else(|| "a panic with no message".into()),
        ),
        Ok(built) => match built.steps.iter().find(|(_, ok)| !ok) {
            None => Census::Built,
            Some((step, _)) => Census::Refused {
                step: step.to_string(),
                notes: built.notes,
            },
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **The census, with no game** (item 5095's first act): each of the
    /// fifteen maps at each of the six sizes, built or refused by name.
    /// `RON_BY_SIZE_PRINT=1` prints every lobby's verdict.
    #[test]
    fn the_census_of_the_fifteen_maps_at_the_six_sizes() {
        let Some(inst) = crate::testenv::install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let roster = Roster::read(inst.root()).expect("the roster");
        let loaded = crate::load::load(&inst).unwrap();
        let print = std::env::var_os("RON_BY_SIZE_PRINT").is_some();
        let mut built = 0;
        let mut refused = Vec::new();
        for &style in &crate::lobby::WHOLE_GAME_STYLES {
            for (k, &size) in SIZES.iter().enumerate() {
                let c = sized(&roster, style, size).expect("the page holds the lobby");
                assert_eq!(c.seats.len(), SIZE_SEATS[k], "style {style} size {size}");
                let v = census(&loaded, &c);
                if print {
                    println!("style {style:2} size {size}: {v:?}");
                }
                if v == Census::Built {
                    built += 1;
                } else {
                    refused.push(format!("style {style} size {size}: {v:?}"));
                }
            }
        }
        println!("by size: {built} of {} built", BY_SIZE_LOBBIES);
        assert_eq!(
            (built, refused.len()),
            (BY_SIZE_BUILT, BY_SIZE_LOBBIES - BY_SIZE_BUILT),
            "the census moved: {refused:#?}"
        );
    }

    /// **A built lobby is the size's, seated** (item 5095): the start
    /// [`census`] calls built for each of the fifteen maps at each size is
    /// the `mapsizes` row's extent a side (Old World, style 16, a tenth
    /// more, even, and capped at 100), carries [`SIZE_SEATS`] nations, and its map chain
    /// laid the start cells of every one.
    #[test]
    fn a_built_lobby_is_the_size_s_extent_and_seats() {
        let Some(inst) = crate::testenv::install() else {
            eprintln!("skipping: no install (set RON_INSTALL)");
            return;
        };
        let roster = Roster::read(inst.root()).expect("the roster");
        let loaded = crate::load::load(&inst).unwrap();
        for &style in &crate::lobby::WHOLE_GAME_STYLES {
            for (k, &size) in SIZES.iter().enumerate() {
                let c = sized(&roster, style, size).unwrap();
                let page = c.lobby();
                let (info, players) = page.borrowed();
                let b = crate::diff::from_lobby(&loaded, &info, &players, sim::Tuning::RON);
                // `rules.xml`'s `mapsizes` sides, and Old World's
                // `× 11 / 10`, even, at most 100, written out: not
                // `world_extent` again, which the walk itself calls.
                let n = if style == 16 {
                    [44, 56, 78, 88, 100, 100][k]
                } else {
                    [40, 50, 70, 80, 90, 100][k]
                };
                assert_eq!(
                    (b.sim.world.width(), b.sim.world.height()),
                    (n, n),
                    "style {style} size {size}: the extent"
                );
                let starts = b
                    .sim
                    .world
                    .record()
                    .starts
                    .as_ref()
                    .map_or(0, |s| s[0].list.len());
                assert!(
                    starts >= SIZE_SEATS[k],
                    "style {style} size {size}: {starts} start cells for {} seats",
                    SIZE_SEATS[k]
                );
            }
        }
    }
}
