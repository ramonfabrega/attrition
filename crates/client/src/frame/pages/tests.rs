//! The pages of plain lines against the original's own run of them.

use super::*;
use std::collections::BTreeMap;

/// `tools/recomp/stat_pages.py`'s table: a run's rows, each its fields.
pub(crate) type Rows<'a> = Vec<Vec<&'a str>>;

/// Where the tool's window, 16 by 16, stands in ours.
const AT: (i32, i32) = (WIDTH - 16, 884 - 16);

/// What a line writes, in the original's order.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Wrote {
    Text(i32, i32, String),
    Spot(i32, i32, [i32; 4]),
    Pointer(i32, i32),
}

pub(crate) fn table() -> Result<String, String> {
    let home = std::env::var_os("HOME").unwrap_or_default();
    let path = std::path::Path::new(&home).join("ron-data/stat-pages/pages.tsv");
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
fn wrote(rows: &Rows, page: u32) -> Vec<Wrote> {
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
fn ours(rows: &[Row]) -> Vec<Wrote> {
    let laid = lay(rows, 884, &|s| 8 * s.chars().count() as i32, 16, 8);
    let mut out = Vec::new();
    for line in laid {
        let (mut texts, mut pointer) = (Vec::new(), None);
        for item in line.items {
            match item {
                Item::Text(x, y, s) => texts.push(Wrote::Text(x, y, s)),
                Item::Letter(x, y, _, c, _) => texts.push(Wrote::Text(x, y, c.to_string())),
                Item::Pointer(x, y, _) => pointer = Some(Wrote::Pointer(x, y)),
                item => panic!("not a page's: {item:?}"),
            }
        }
        out.append(&mut texts);
        if let Some((of, (l, t, r, b))) = line.spot {
            let (who, kind) = match of {
                Spot::Leader(who) => (who as i32, 0),
                Spot::Upgrades(ty) => (
                    ty.map_or(-1, |t| t as i32 + rondata::load::BASE_BUILDTYPES),
                    2,
                ),
            };
            out.push(Wrote::Spot(who, kind, [l, t, r, b]));
        }
        out.extend(pointer);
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
