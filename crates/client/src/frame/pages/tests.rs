//! The pages of plain lines against the original's own run of them.

use super::*;
use std::collections::BTreeMap;

/// `tools/recomp/stat_pages.py`'s table: a run's rows, each its fields.
pub(crate) type Rows<'a> = Vec<Vec<&'a str>>;

/// Where the tool's window, 16 by 16, stands in ours.
const AT: (i32, i32) = (WIDTH - 16, 884 - 16);

/// What a line writes, in the original's order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Wrote {
    Text(i32, i32, String),
    Spot(i32, i32, [i32; 4]),
    Pointer(i32, i32),
    Picture(i32, i32, i32),
}

pub(crate) fn table() -> Result<String, String> {
    table_of("pages.tsv")
}

/// Item 5602's, of `--pages 2,3,4`.
pub(crate) fn plain_table() -> Result<String, String> {
    table_of("plain.tsv")
}

/// Item 5624's, of `--pages 8`.
pub(crate) fn wonders_table() -> Result<String, String> {
    table_of("wonders.tsv")
}

pub(crate) fn table_of(name: &str) -> Result<String, String> {
    let home = std::env::var_os("HOME").unwrap_or_default();
    let path = std::path::Path::new(&home)
        .join("ron-data/stat-pages")
        .join(name);
    let tool = "tools/recomp/stat_pages.py";
    std::fs::read_to_string(&path)
        .map_err(|e| format!("{}: {e}; `{tool}` writes it", path.display()))
}

pub(crate) fn packets(table: &str) -> BTreeMap<&str, Rows<'_>> {
    let mut packets: BTreeMap<&str, Rows> = BTreeMap::new();
    for l in table.lines() {
        let (run, rest) = l.split_once('\t').expect("a run");
        let row = rest.split('\t').collect();
        packets.entry(run).or_default().push(row);
    }
    packets
}

fn int(s: &str) -> i32 {
    s.parse().unwrap_or_else(|_| panic!("a number: {s}"))
}

/// The page's entries as the original left them, `(flags, who, picture, text)`.
pub(crate) fn entries<'a>(rows: &Rows<'a>, page: u32) -> Vec<(i32, i32, i32, &'a str)> {
    let page = page.to_string();
    rows.iter()
        .filter(|r| r[0] == page && r[1] == "line")
        .map(|r| (int(r[2]), int(r[3]), int(r[4]), r[5]))
        .collect()
}

/// What `on_redraw` handed on for the page.
pub(crate) fn wrote(rows: &Rows, page: u32) -> Vec<Wrote> {
    let page = page.to_string();
    let mut out = Vec::new();
    let at = |x: &str, y: &str| (int(x) + AT.0, int(y) + AT.1);
    for r in rows.iter().filter(|r| r[0] == page) {
        match r[1] {
            "text" => {
                let (x, y) = at(r[2], r[3]);
                out.push(Wrote::Text(x, y, r[4].to_string()));
            }
            "spot" => {
                let ((l, t), (r_, b)) = (at(r[4], r[5]), at(r[6], r[7]));
                out.push(Wrote::Spot(int(r[2]), int(r[3]), [l, t, r_, b]));
            }
            // Its crop's top counts the pictures over it, 21 px each.
            "icon" => {
                let (x, y) = at(r[6], r[7]);
                assert_eq!([r[2], r[4]].map(int), [491, 511]);
                out.push(Wrote::Picture(x, y, (int(r[3]) - 1) / 21));
            }
            // The pointer's first half; the second is laid at the same corner.
            "art" if r[4] == "8" && r[6] == "ffffffff" => {
                let (x, y) = at(r[2], r[3]);
                // A white leader's second half is white too.
                let pointer = Wrote::Pointer(x, y);
                if out.last() != Some(&pointer) {
                    out.push(pointer);
                }
            }
            _ => {}
        }
    }
    out
}

/// The same of ours', under the tool's face, 8 px a character and 16 high.
pub(crate) fn ours(rows: &[Row]) -> Vec<Wrote> {
    let laid = lay(rows, 884, &|s| 8 * s.chars().count() as i32, 16, 8);
    let mut out = Vec::new();
    for line in laid {
        let (mut texts, mut pointer, mut picture) = (Vec::new(), None, None);
        for item in line.items {
            match item {
                Item::Text(x, y, s) => texts.push(Wrote::Text(x, y, s)),
                Item::Letter(x, y, _, c, _) => texts.push(Wrote::Text(x, y, c.to_string())),
                Item::Pointer(x, y, _) => pointer = Some(Wrote::Pointer(x, y)),
                Item::Picture(x, y, n) => picture = Some(Wrote::Picture(x, y, n)),
                item => panic!("not a page's: {item:?}"),
            }
        }
        out.append(&mut texts);
        if let Some((of, (l, t, r, b))) = line.spot {
            let (who, kind) = match of {
                Spot::Leader(who) => (who as i32, 0),
                Spot::Group(slot) => (slot.into(), 1),
                Spot::Upgrades(ty) => (
                    ty.map_or(-1, |t| t as i32 + rondata::load::BASE_BUILDTYPES),
                    2,
                ),
            };
            out.push(Wrote::Spot(who, kind, [l, t, r, b]));
        }
        out.extend(pointer);
        out.extend(picture);
    }
    out
}

/// **The diplomacy page is the original's on every packet** (item 5601,
/// `docs/CLIENT_INPUT.md` §137.4): each line's words, each string's corner,
/// each pointer's and each rectangle, on lobbies of teams and of none, with
/// leaders unmet, defeated and at peace.
#[test]
fn the_diplomacy_page_is_the_original_s_on_every_packet() {
    let table = match table() {
        Ok(t) => t,
        Err(e) => return println!("skipping: {e}"),
    };
    let (mut lines, mut shapes) = (0, [0; 5]);
    let packets = packets(&table);
    for (run, rows) in &packets {
        let of = |kind: &'static str| rows.iter().filter(move |r| r[0] == kind);
        let g = of("game").next().expect("the game's row");
        let rules = Rules {
            seat: int(g[3]) as usize,
            team_style: int(g[2]),
            ..Rules::default()
        };
        let mut seated: Vec<Leader> = of("leader")
            .map(|l| {
                let flags = int(l[2]);
                Leader {
                    who: int(l[1]) as usize,
                    name: l[6].to_string(),
                    rolled: flags & 0x10 != 0,
                    person: flags & 4 != 0,
                    defeated: flags & 0x40 != 0,
                    met: l[4] == "1",
                    team: int(l[3]),
                    tribe: l[7].to_string(),
                    stands: l[8]
                        .split(',')
                        .map(|p| (int(&p[..1]), int(&p[1..])))
                        .collect(),
                    ..Leader::default()
                }
            })
            .collect();
        seated.sort_by_key(|l| l.who);
        let page = diplomacy(rules, &seated);
        let theirs = entries(rows, DIPLOMACY);
        let words: Vec<&str> = theirs.iter().map(|e| e.3).collect();
        let mine: Vec<&str> = page.iter().map(|r| r.text.as_str()).collect();
        assert_eq!(mine, words, "{run}");
        assert_eq!(ours(&page), wrote(rows, DIPLOMACY), "{run}");
        lines += page.len();
        let any = |f: &dyn Fn(&Row) -> bool| i32::from(page.iter().any(f));
        shapes[0] += any(&|r| !r.letters.is_empty());
        shapes[1] += any(&|r| r.text.starts_with("Computer"));
        shapes[2] += any(&|r| r.text.ends_with(": Peace "));
        shapes[3] += any(&|r| r.text.ends_with(": Ally "));
        shapes[4] += i32::from(theirs.iter().any(|e| e.0 & 1 != 0));
    }
    println!(
        "{} packets, {lines} lines, shapes {shapes:?}",
        packets.len()
    );
    assert!(
        packets.len() >= 200 && shapes.iter().all(|n| *n > 0),
        "{shapes:?}"
    );
}

/// **The technology page is laid as the original lays it on every packet**
/// (item 5601, §137.4): the entries are the original's own, which building
/// and how many being `driven::grid`'s question; the words, the corners and
/// the rectangles, the heading's among them, are ours.
#[test]
fn the_technology_page_is_laid_as_the_original_s() {
    let table = match table() {
        Ok(t) => t,
        Err(e) => return println!("skipping: {e}"),
    };
    let (mut lines, mut most) = (0, 0);
    let packets = packets(&table);
    for (run, rows) in &packets {
        let theirs = entries(rows, TECHNOLOGY);
        let (mut open, mut builds) = (Vec::new(), vec![String::new(); 0x82]);
        for &(_, ty, _, words) in &theirs[1..] {
            let ty = (ty - rondata::load::BASE_BUILDTYPES) as usize;
            let (name, n) = words.rsplit_once(" (").expect("a count");
            builds[ty] = name.to_string();
            open.push((ty, int(n.trim_end_matches(')')) as usize));
        }
        let page = technology(&open, &builds);
        assert_eq!(ours(&page), wrote(rows, TECHNOLOGY), "{run}");
        lines += page.len();
        most = most.max(page.len());
    }
    println!("{} packets, {lines} lines, {most} at most", packets.len());
    assert!(packets.len() >= 200 && most > 5);
}

/// A line of a page as the original wrote it, taken apart: the number under
/// `label`, and the room in brackets behind it.
fn counted(words: &[&str], label: &str) -> Option<(i32, i32)> {
    let rest = words
        .iter()
        .find_map(|w| w.strip_prefix(label)?.strip_prefix(": "))?;
    let (n, room) = rest.split_once(" (").unwrap_or((rest, ""));
    let room = room.trim_end_matches(')').rsplit(": ").next();
    Some((int(n), room.filter(|r| !r.is_empty()).map_or(0, int)))
}

/// **The economy, market and library pages are written and laid as the
/// original writes them on every packet** (item 5602, §137.6): the counts
/// are the original's own, taken off its lines, ours' being
/// `driven::grid`'s question; the words, their order, which line a count
/// leaves out, and every corner are ours.
#[test]
fn the_plain_pages_are_the_original_s_on_every_packet() {
    let table = match plain_table() {
        Ok(t) => t,
        Err(e) => return println!("skipping: {e}"),
    };
    let packets = packets(&table);
    let mut shapes = std::collections::BTreeSet::new();
    let (mut lines, mut unworked_oil) = (0, 0);
    for (run, rows) in &packets {
        for page in [ECONOMY, MARKET, LIBRARY] {
            let theirs = entries(rows, page);
            let words: Vec<&str> = theirs.iter().map(|e| e.3).collect();
            let mine = match page {
                ECONOMY => {
                    let at = |label: &str| counted(&words, label).unwrap_or_default();
                    let row = rows.iter().find(|r| r[0] == "slots").expect("its slots");
                    let slots = std::array::from_fn(|g| int(row[g + 1]));
                    unworked_oil += i32::from(slots[5] > at("Oil Drillers").0);
                    let names = Names {
                        units: ["Caravan", "Scholar", "Citizen"].map(String::from).into(),
                        unit_tree: vec![0x3b, 0x34, 0x32],
                        builds: ["", "", "", "Farm", "", "", "", "Oil Well"]
                            .map(String::from)
                            .into(),
                        ..Names::default()
                    };
                    let (routes, limit) = at("Trade Routes");
                    let e = Economy {
                        routes,
                        route_limit: limit,
                        caravan: 0x3b,
                        idle_caravans: at("Idle Caravan").0,
                        fishermen: at("Fishermen").0,
                        farmers: at("Farmers").0,
                        lumberjacks: at("Lumberjacks").0,
                        scholars: at("Scholars").0,
                        miners: at("Miners").0,
                        drillers: at("Oil Drillers").0,
                        slots,
                        builders: at("Builders").0,
                        repairers: at("Repairers").0,
                        garrison: at("Garrison").0,
                        rares: at("Rare Resources").0,
                        idle_merchants: at("Idle Merchants").0,
                        scholar: 0x34,
                        idle_scholars: at("Idle Scholar").0,
                        citizen: 0x32,
                        idle_citizens: at("Idle Citizen").0,
                    };
                    economy(&e, &names)
                }
                MARKET => {
                    let asks = |s: &str| words[1].starts_with('[') && words[1].contains(s);
                    let shut = (asks("a Market"), asks("Coinage"));
                    let m = match shut {
                        (false, false) => {
                            let price = |w: &&str| {
                                let (good, rest) = w.split_once("  Buy: ")?;
                                let (buy, sell) = rest.split_once(" / Sell: ")?;
                                let g = GOODS.iter().position(|&g| g == good)?;
                                Some((g, int(buy), int(sell)))
                            };
                            let (n, _) = words.last().unwrap().split_once(' ').unwrap();
                            Market::Open {
                                prices: words.iter().filter_map(price).collect(),
                                markets: (0, int(n)),
                            }
                        }
                        (market, ability) => Market::Closed { market, ability },
                    };
                    market(&m, &["Market".to_string()], "Coinage")
                }
                _ => {
                    let mut builds = Vec::new();
                    let mut l = Library::default();
                    let mut makers = false;
                    for w in &words[1..] {
                        let (name, n) = w.split_once(": ").expect("a count");
                        if name == "Wonder Points" {
                            l.wonders = int(n);
                            makers = true;
                            continue;
                        }
                        let into = if makers { &mut l.makers } else { &mut l.cities };
                        into.push((builds.len(), int(n)));
                        builds.push(name.to_string());
                    }
                    library(&l, &builds)
                }
            };
            let text: Vec<&str> = mine.iter().map(|r| r.text.as_str()).collect();
            assert_eq!(text, words, "{run} page {page}");
            assert_eq!(ours(&mine), wrote(rows, page), "{run} page {page}");
            lines += mine.len();
            for w in &words {
                shapes.insert((page, w.replace(|c: char| c.is_ascii_digit(), "")));
            }
        }
    }
    println!(
        "{} packets, {lines} lines, {} shapes, {unworked_oil} with an oil slot free",
        packets.len(),
        shapes.len()
    );
    assert!(packets.len() >= 200 && shapes.len() >= 35, "{shapes:?}");
}

/// **The wonders page is written and laid as the original writes it on every
/// packet** (item 5624, §137.7): who has a block, the points and the percents
/// are taken off its own lines, ours' being `driven::grid`'s question; the
/// words, their order in a block and every corner are ours.
#[test]
fn the_wonders_page_is_the_original_s_on_every_packet() {
    let table = match wonders_table() {
        Ok(t) => t,
        Err(e) => return println!("skipping: {e}"),
    };
    let packets = packets(&table);
    let (mut blocks, mut held, mut sites, mut own) = (0, 0, 0, 0);
    for (run, rows) in &packets {
        let theirs = entries(rows, WONDERS);
        let words: Vec<&str> = theirs.iter().map(|e| e.3).collect();
        // The empty line before the first block and after each.
        let gaps = words.iter().filter(|w| w.is_empty()).count();
        let words: Vec<&str> = words.into_iter().filter(|w| !w.is_empty()).collect();
        let seat = int(rows.iter().find(|r| r[0] == "game").expect("the game")[3]);
        let names: Vec<(usize, &str)> = rows
            .iter()
            .filter(|r| r[0] == "leader")
            .map(|r| (int(r[1]) as usize, r[6]))
            .collect();
        let (mut builds, mut mine) = (Vec::new(), Vec::<Wonders>::new());
        for w in &words[1..] {
            if let Some((name, points)) = w.rsplit_once(": ") {
                let (who, _) = names.iter().find(|n| n.1 == name).expect("a leader's name");
                mine.push(Wonders {
                    who: *who,
                    points: int(points),
                    ..Wonders::default()
                });
                continue;
            }
            let (name, n) = w.trim_end_matches(')').rsplit_once(" (").expect("a number");
            let block = mine.last_mut().expect("a block over it");
            match n.strip_suffix('%') {
                Some(n) => block.sites.push((builds.len(), int(n))),
                None => block.held.push((builds.len(), int(n))),
            }
            builds.push(name.to_string());
        }
        let ring: Vec<usize> = mine.iter().map(|w| w.who).collect();
        let mut sorted = ring.clone();
        sorted.sort_by_key(|&w| (w as i32 != seat, w));
        assert_eq!(ring, sorted, "{run}: the seat, then the others by slot");
        assert_eq!(
            gaps,
            if mine.is_empty() { 0 } else { mine.len() + 1 },
            "{run}"
        );
        for w in &mine {
            let sum: i32 = w.held.iter().map(|h| h.1).sum();
            assert_eq!(w.points, sum, "{run}: the points are its wonders'");
            held += w.held.len();
            sites += w.sites.len();
            own += i32::from(w.who as i32 == seat);
        }
        blocks += mine.len();
        let named = |who: usize| names.iter().find(|n| n.0 == who).expect("it").1.to_string();
        let laid = wonders(&mine, &named, &builds);
        let text: Vec<&str> = laid.iter().map(|r| r.text.as_str()).collect();
        assert_eq!(text, words, "{run}");
        assert_eq!(ours(&laid), wrote(rows, WONDERS), "{run}");
    }
    println!(
        "{} packets, {blocks} blocks, {own} the seat's, {held} wonders, {sites} sites",
        packets.len()
    );
    assert!(packets.len() >= 200 && blocks >= 250, "{blocks}");
}
