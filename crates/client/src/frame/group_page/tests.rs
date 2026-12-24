//! The groups page against the original's own run of `update_name`
//! (`tools/recomp/group_names.py`) and of the page (`stat_pages.py`).

use super::super::pages::tests as oracle;
use super::*;

/// The install's types, or none on a machine without one.
fn loaded() -> Option<rondata::load::Loaded> {
    let root = crate::driven::install()?;
    let install = rondata::Install::new(&root);
    Some(rondata::load::load(&install).expect("the install loads"))
}

fn table(name: &str) -> Option<String> {
    let table = oracle::table_of(name);
    table.map_err(|e| println!("skipping: {e}")).ok()
}

fn int(s: &str) -> i32 {
    s.parse().unwrap_or_else(|_| panic!("a number: {s}"))
}

/// A member of a group of units, `type.captain.living[>passenger]`, as
/// [`units`] takes it.
fn member(l: &rondata::load::Loaded, said: &str) -> Option<(usize, Class)> {
    let (host, rider) = match said.split_once('>') {
        Some((h, r)) => (h, Some(int(r))),
        None => (said, None),
    };
    let mut parts = host.split('.').map(int);
    let ty = parts.next().expect("a type");
    if parts.any(|p| p == 0) {
        return None;
    }
    let tree = &l.tree;
    let of = |ti: i32| &l.unit_types[(ti - 0x32) as usize];
    let t = of(ty);
    let carrier = tree.is(ty as usize, 0x15f, false);
    let t = match rider {
        Some(r) if t.cols.carry != 0 && !carrier => of(r),
        _ => t,
    };
    Some((usize::try_from(t.cols.cat).expect("a CAT"), class(t, tree)))
}

/// **A group of units has the original's name and picture** (item 5604,
/// §137.4): the archive's five, one unit of each of the 364 types, and 900
/// groups of up to twelve on all eighteen keys, a fifth of the members a
/// transport's host or not.
#[test]
fn a_group_of_units_is_named_as_the_original_names_it() {
    let (Some(names), Some(l)) = (table("names.tsv"), loaded()) else {
        return;
    };
    let (mut n, mut parted) = ([0; 3], Vec::new());
    let mut pictures = std::collections::BTreeSet::new();
    for line in names.lines() {
        let r: Vec<&str> = line.split('\t').collect();
        let (kind, key, members, name, icon) = match r[1] {
            "held" if r[3] == "0" => (0, int(r[2]), r[4].to_string(), r[8], int(r[9])),
            "type" => (1, 1, format!("{}.1.1", r[2]), r[3], int(r[4])),
            "mix" => (2, int(r[2]), r[3].to_string(), r[4], int(r[5])),
            _ => continue,
        };
        n[kind] += 1;
        pictures.insert(icon);
        let of: Vec<_> = members.split(',').filter_map(|m| member(&l, m)).collect();
        let ours = units(key as u16, &of);
        if ours != (name.to_string(), icon) {
            parted.push((members, key, ours, name, icon));
        }
    }
    println!("{n:?} groups, pictures {pictures:?}, {} part", parted.len());
    parted.truncate(20);
    assert!(parted.is_empty(), "ours, then theirs: {parted:#?}");
    assert_eq!(n, [5, 364, 900]);
    // Every picture a group of units can have: 0 to 16, 11 excepted, which
    // the function never writes.
    assert_eq!(pictures.len(), 16);
}

/// **A group of buildings has the original's name** (item 5604, §137.4),
/// on the archive's 259.
#[test]
fn a_group_of_buildings_is_named_as_the_original_names_it() {
    let (Some(table), Some(l)) = (table("names.tsv"), loaded()) else {
        return;
    };
    let base = rondata::load::BASE_BUILDTYPES;
    let (mut n, mut shapes) = (0, [0; 3]);
    for line in table.lines() {
        let r: Vec<&str> = line.split('\t').collect();
        if r[1] != "held" || r[3] == "0" {
            continue;
        }
        let of = |m: &str| {
            let p: Vec<i32> = m.split('.').map(int).collect();
            (p[2] != 0).then(|| ((p[0] - base) as usize, usize::try_from(p[1]).ok()))
        };
        let members: Vec<_> = r[4].split(',').filter_map(of).collect();
        let village = |ty: usize| l.tree.is(ty + base as usize, 0x19e, false);
        let city = |_| (!r[5].is_empty()).then_some(r[5]);
        let ours = buildings(&members, city, village, &l.build_names);
        assert_eq!((ours.as_str(), BUILDINGS), (r[8], int(r[9])), "{line}");
        n += 1;
        shapes[0] += i32::from(r[8] == r[5]);
        shapes[1] += i32::from(r[8] != r[5] && r[8].starts_with(r[5]) && !r[5].is_empty());
        shapes[2] += i32::from(!r[8].starts_with(r[5]) || r[5].is_empty());
    }
    println!("{n} groups: a city's, a city's building, a building's: {shapes:?}");
    assert!(n == 259 && shapes.iter().all(|&s| s > 0), "{shapes:?}");
}

/// Two arms no packet enters, read (`:104`-`:122`): two types in one city,
/// and in two; and a building in no city ahead of one that is in one.
#[test]
fn buildings_of_two_types_are_buildings() {
    let builds = ["Barracks", "Stable"].map(String::from);
    let named = |m: &[(usize, Option<usize>)]| buildings(m, |_| Some("Kyoto"), |_| false, &builds);
    assert_eq!(named(&[(0, Some(3)), (1, Some(3))]), "Kyoto Buildings");
    assert_eq!(named(&[(0, Some(3)), (1, Some(4))]), "Buildings");
    assert_eq!(named(&[(0, None), (0, Some(4))]), "Kyoto Barracks");
    assert_eq!(named(&[(0, Some(4)), (0, None)]), "Barracks");
}

/// **The page is laid as the original lays it on every packet** (item
/// 5604, §137.4): the keys in their order, the ones with no line, the
/// words about the name, each corner, picture and rectangle, from the
/// slots' own words.
#[test]
fn the_groups_page_is_the_original_s_on_every_packet() {
    let Some(table) = table("pages.tsv") else {
        return;
    };
    let (mut lines, mut n) = (0, 0);
    for (run, r) in &oracle::packets(&table) {
        let of = |kind: &'static str| r.iter().filter(move |r| r[0] == kind);
        let who = int(of("game").next().expect("the game's row")[3]) as u8;
        // key, num, living, valid, buildings, who, icon, name.
        let slots: Vec<_> = of("group").collect();
        let page = rows(who, |key| {
            let s = slots.iter().find(|s| int(s[1]) == i32::from(key))?;
            match (s[3], s[4]) {
                ("0", "0") => None,
                ("0", _) => Some(("Camera".to_string(), CAMERA)),
                _ => Some((s[8].to_string(), int(s[7]))),
            }
        });
        let theirs = oracle::entries(r, GROUPS);
        let words: Vec<&str> = theirs.iter().map(|e| e.3).collect();
        let mine: Vec<&str> = page.iter().map(|r| r.text.as_str()).collect();
        assert_eq!(mine, words, "{run}");
        assert_eq!(oracle::ours(&page), oracle::wrote(r, GROUPS), "{run}");
        lines += page.len();
        n += 1;
    }
    println!("{n} packets, {lines} lines");
    assert!(n >= 200, "{n}");
}
