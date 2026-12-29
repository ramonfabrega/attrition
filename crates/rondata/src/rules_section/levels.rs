//! **The original's own unit levels and ages, by lobby** (item 5728,
//! `docs/RECGAME.md` §285.5): `Types::finalize_grafting@00669840` run whole on
//! a packet with the lobby's bytes poked (`tools/recomp/unit_levels.py`), its
//! table kept outside git. Ours' writer, ours' price and every test that
//! builds its expected side with [`units`] share one function
//! (`TechTree::military_level_in`), so none of them can say it is wrong. This
//! table can.
use super::*;
use std::collections::BTreeMap;

/// The kept table, under the experiments' directory.
const TABLE: &str = "2026-12-29-item-5728/unit-levels.tsv";
/// The unit types the original writes: `0x32..0x192`. The twelve behind them
/// keep what the loader left.
const WRITTEN: std::ops::Range<usize> = 0x32..0x192;

/// A lobby as the table keys it: `GAME_RULES`, `STARTING_TECHNOLOGY`,
/// `STARTING_TECHNOLOGY2`, `ENDING_TECHNOLOGY`.
pub(crate) type Lobby = [u8; 4];
/// Each written type's `(military_level, age)`, `0x32` first.
pub(crate) type Words = Vec<(i32, i32)>;

/// The lobby `options` holds.
pub(crate) fn lobby_of(options: &[u8; 30]) -> Lobby {
    [options[6], options[16], options[17], options[18]]
}

/// The original's table, or `None` on a machine without it, which the
/// fixture audit records.
pub(crate) fn original() -> Option<BTreeMap<Lobby, Words>> {
    let lab = std::path::PathBuf::from(std::env::var_os("HOME").unwrap_or_default())
        .join("ron-data/lab-experiments");
    let Some(path) = crate::testenv::experiment(&lab, TABLE) else {
        eprintln!("skipping: no {TABLE}");
        return None;
    };
    let mut out: BTreeMap<Lobby, Words> = BTreeMap::new();
    for line in std::fs::read_to_string(path).expect("the table").lines() {
        if line.starts_with('#') {
            continue;
        }
        let f: Vec<i32> = line.split('\t').map(|x| x.parse().expect(line)).collect();
        let [rules, start, second, end, t, level, age] = f[..] else {
            panic!("{line}: seven fields");
        };
        let words = out
            .entry([rules, start, second, end].map(|x| u8::try_from(x).expect(line)))
            .or_default();
        assert_eq!(t as usize, WRITTEN.start + words.len(), "{line}: in order");
        words.push((level, age));
    }
    assert!(out.values().all(|w| w.len() == WRITTEN.len()), "whole rows");
    Some(out)
}

/// The words the units' wire bytes hold ([`lent`]'s `rules.types.units`), by
/// §16.2's layout alone: 90 raw, the name, the 152 of `ObjectType` whose last
/// word is `age`, two lists, and the 792 of `UnitTypeData` whose ninth word is
/// `military_level`.
pub(crate) fn words(units: &[u8]) -> Words {
    let word = |at: usize| i32::from_le_bytes(units[at..at + 4].try_into().unwrap());
    let mut at = 0;
    let mut out = Vec::new();
    while at < units.len() {
        at += 90;
        at += 4 + 2 * word(at) as usize + 152;
        let age = word(at - 4);
        for _ in 0..2 {
            let n = word(at) as usize;
            at += 4 + if n == 0 { 0 } else { 7 + 2 * n };
        }
        out.push((word(at + 32), age));
        at += 792;
    }
    assert_eq!((at, out.len()), (units.len(), 364), "the units' records");
    out.truncate(WRITTEN.len());
    out
}

/// Where `got` parts from the original's `want`: `None` where nothing does,
/// else the counts and the first type.
pub(crate) fn parts(want: &Words, got: &Words) -> Option<String> {
    let off: Vec<usize> = (0..want.len()).filter(|&i| want[i] != got[i]).collect();
    let &first = off.first()?;
    let levels = off.iter().filter(|&&i| want[i].0 != got[i].0).count();
    let ages = off.iter().filter(|&&i| want[i].1 != got[i].1).count();
    Some(format!(
        "{levels} levels and {ages} ages off the original's, {:#x} first: (level, age) {:?} for {:?}",
        WRITTEN.start + first,
        got[first],
        want[first]
    ))
}

/// The option bytes of a lobby the table keys.
fn options_of([rules, start, second, end]: Lobby) -> [u8; 30] {
    let mut options = [0; 30];
    (options[6], options[16]) = (rules, start);
    (options[17], options[18]) = (second, end);
    options
}

/// The words ours holds in `lobby`, by the two functions the writer, the
/// price and the start ask.
fn held(loaded: &Loaded, lobby: Lobby) -> Words {
    let setup = setup_from(&options_of(lobby), 0);
    let of = |i: usize| {
        let t = loaded.unit_types[i].tree.expect("a type of the tree");
        let level = loaded.tree.military_level_in(&setup, t);
        (level, loaded.tree.age_in(&setup, t))
    };
    (0..WRITTEN.len()).map(of).collect()
}

/// **Ours' levels and ages are what the original caches, in every lobby of
/// the table**, all 352 types.
#[test]
fn a_lobby_s_unit_levels_and_ages_are_the_original_s() {
    let (Some(table), Some(inst)) = (original(), crate::testenv::install()) else {
        return;
    };
    let loaded = crate::load::load(&inst).unwrap();
    let off: Vec<String> = table
        .iter()
        .filter_map(|(l, want)| Some(format!("{l:?}: {}", parts(want, &held(&loaded, *l))?)))
        .collect();
    println!("LEVELS {} lobbies, {} part", table.len(), off.len());
    assert!(off.is_empty(), "{}", off.join("\n"));
    assert_eq!(table.len(), 288, "the lobbies the tool runs");
}

/// **A file of Barbarians at the Gates takes the smaller of its two starts**
/// (`TypeData::get_preq@00668700`'s `GAME_RULES` 8 arm): at starts of 3 and 1
/// the original's levels are a start of 1's, 244 of them off the standard
/// rules', Riflemen 4 for 3; and the bytes ours writes such a file hold them.
#[test]
fn a_file_of_barbarians_takes_the_smaller_start() {
    const RIFLEMEN: usize = 0x64;
    let (Some(table), Some(inst)) = (original(), crate::testenv::install()) else {
        return;
    };
    let (barbarians, standard) = (&table[&[8, 3, 1, 7]], &table[&[1, 3, 1, 7]]);
    let apart = barbarians.iter().zip(standard);
    assert_eq!(apart.filter(|(a, b)| a.0 != b.0).count(), 244);
    assert_eq!(barbarians, &table[&[1, 1, 1, 7]], "a start of 1's");
    let rifles = RIFLEMEN - WRITTEN.start;
    assert_eq!((barbarians[rifles].0, standard[rifles].0), (4, 3));
    let loaded = crate::load::load(&inst).unwrap();
    let setup = setup_from(&options_of([8, 3, 1, 7]), 0);
    let lent = lent_from_install(&inst, &loaded, &setup).expect("the lent sections");
    let file = crate::recgame::RecGame {
        rules: Some(lent.rules),
        ..Default::default()
    };
    let got = words(&super::lent(&file, "rules.types.units"));
    assert_eq!(parts(barbarians, &got), None, "the file ours writes");
    let off = parts(standard, &got).expect("the standard rules' levels part");
    assert!(off.starts_with("244 levels and 0 ages"), "{off}");
}
