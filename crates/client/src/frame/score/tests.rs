//! The score list's page against the original's own run of it.

use super::*;
use std::collections::BTreeMap;

/// What a line writes, in the original's order: a string's corner, a
/// letter's, the gradient's width, and the rectangle.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Row {
    Text(i32, i32, String),
    Letter(i32, i32, i32, String),
    Glow(i32),
    Spot(i32, i32, i32, i32, i32),
    Strike(i32, i32),
}

/// `tools/recomp/score_list.py`'s window is 16 by 16.
const AT: (i32, i32) = (WIDTH - 16, 884 - 16);

fn int(s: &str) -> i32 {
    s.parse().unwrap_or_else(|_| panic!("a number: {s}"))
}

/// A table's packets, each its rows.
type Rows<'a> = Vec<Vec<&'a str>>;
fn packets(table: &str) -> BTreeMap<&str, Rows<'_>> {
    let mut packets: BTreeMap<&str, Rows> = BTreeMap::new();
    for l in table.lines() {
        let (run, rest) = l.split_once('\t').expect("a run");
        let row = rest.split('\t').collect();
        packets.entry(run).or_default().push(row);
    }
    packets
}

fn of<'a, 'b>(rows: &'b Rows<'a>, kind: &'static str) -> impl Iterator<Item = &'b Vec<&'a str>> {
    rows.iter().filter(move |r| r[0] == kind)
}

/// What a packet's page is written from. `page0.tsv`'s rows end at the
/// stands; the `--rules` table's carry the land and the income behind them.
fn inputs(rows: &Rows) -> (Rules, Vec<Leader>) {
    let g = of(rows, "game").next().expect("the game's row");
    let word = int(g[1]);
    let rules = Rules {
        seat: int(g[6]) as usize,
        team_game: word & 0x80 != 0,
        team_style: int(g[2]),
        starting: int(g[3]),
        ending: int(g[4]),
        victory: int(g[5]),
    };
    let leader = |l: &Vec<&str>| {
        let flags = int(l[2]);
        let pair = |p: &str| (int(&p[..1]), int(&p[1..]));
        let more = |k: usize| l.get(17 + k).map_or(0, |v| int(v));
        Leader {
            who: int(l[1]) as usize,
            name: l[15].to_string(),
            rolled: flags & 0x10 != 0,
            person: flags & 4 != 0,
            defeated: flags & 0x40 != 0,
            left: matches!(int(l[10]), 6 | 7),
            met: l[13] == "1",
            score: int(l[3]),
            team_score: int(l[4]),
            team: int(l[5]),
            share: int(l[6]),
            land: (more(0), more(1)),
            income: (more(2), more(3)),
            wonders: int(l[7]),
            age: int(l[8]) as usize,
            advancing: l[9] != "0",
            techs: (word & 0x12 == 0x12).then(|| l[14].to_string()),
            stands: l[16].split(',').map(pair).collect(),
            tribe: String::new(),
        }
    };
    (rules, of(rows, "leader").map(leader).collect())
}

/// Ours, of the same: the entries, and what their lines write.
fn ours(rules: Rules, seated: &[Leader]) -> (Vec<Entry>, Vec<Row>) {
    let teamed = |a: usize, b: usize| seated.iter().any(|l| l.who == a && l.allied(b));
    let page = entries(rules, seated);
    let width = |s: &str| 8 * s.chars().count() as i32;
    let mut ours = Vec::new();
    for line in lay(&page, 884, &width, 16, (8, 12), rules.team_game, &teamed) {
        for item in &line.items {
            ours.push(match item {
                Item::Text(x, y, s) => Row::Text(*x, *y, s.clone()),
                Item::Letter(x, y, w, c, _) => Row::Letter(*x, *y, *w, c.to_string()),
                Item::Glow(x, ..) => Row::Glow(WIDTH - x),
                Item::Strike(x, y) => Row::Strike(*x, *y),
                Item::Pointer(..) | Item::Picture(..) => continue,
            });
        }
        let Some((Spot::Leader(who), (x0, y0, x1, y1))) = line.spot else {
            panic!("a leader's line: {line:?}");
        };
        // The original adds the spot ahead of the line through it.
        let at = ours.len() - usize::from(matches!(ours.last(), Some(Row::Strike(..))));
        ours.insert(at, Row::Spot(who as i32, x0, y0, x1, y1));
    }
    (page, ours)
}

/// The original's own.
fn theirs(rows: &Rows) -> Vec<Row> {
    let row = |r: &Vec<&str>| {
        let at = |x: &str, y: &str| (int(x) + AT.0, int(y) + AT.1);
        Some(match r[0] {
            "text" => {
                let (x, y) = at(r[1], r[2]);
                Row::Text(x, y, r[4].to_string())
            }
            "cent" => {
                let (x, y) = at(r[1], r[2]);
                Row::Letter(x, y, int(r[3]), r[4].to_string())
            }
            "art" if r[1] == "007ec974" => {
                // The surface answered 0 for its right edge.
                let wide: f32 = r[2].parse().expect("a width");
                Row::Glow(wide as i32 + 16)
            }
            "spot" => {
                let (x, y) = at(r[3], r[4]);
                Row::Spot(int(r[1]), x, y, WIDTH, int(r[6]) + AT.1)
            }
            "strike" => {
                let (x, y) = at(r[1], r[2]);
                Row::Strike(x, y)
            }
            _ => return None,
        })
    };
    rows.iter().filter_map(row).collect()
}

/// **The page is the original's on every packet** (item 5566,
/// `docs/CLIENT_INPUT.md` §136): `StatWin::on_redraw` run whole, a
/// character 8 px wide on both sides. Teams, relation letters, a playback's
/// technologies, eight seats and a lead over a person are all among them.
#[test]
fn the_page_is_the_original_s_on_every_packet() {
    let table = match crate::driven::grid::score_table() {
        Ok(t) => t,
        Err(e) => return println!("skipping: {e}"),
    };
    let packets = packets(&table);
    let (mut lines, mut shapes) = (0, [0; 5]);
    for (run, rows) in &packets {
        let (rules, seated) = inputs(rows);
        let (page, mut ours) = ours(rules, &seated);
        // This table holds no line drawn through a leader's.
        ours.retain(|r| !matches!(r, Row::Strike(..)));
        assert_eq!(ours, theirs(rows), "{run}: {rules:?}");
        lines += page.len();
        let any = |f: fn(&Entry) -> bool| i32::from(page.iter().any(f));
        shapes[0] += any(|e| !e.team_score.is_empty());
        shapes[1] += any(|e| !e.letters.is_empty());
        shapes[2] += any(|e| !e.techs.is_empty());
        shapes[3] += any(|e| !e.wonder.is_empty());
        shapes[4] += any(|e| e.defeated);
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

/// **The page under each rule no packet holds** (item 5648,
/// `docs/CLIENT_INPUT.md` §149): the same run with the lobby's `victory`, a
/// leader's land or a leader's end poked, 25 cases on each of three packets,
/// one of them a game with teams. The diplomacy page's letters stand beside
/// it, whose loop asks the same of a beaten leader.
#[test]
fn the_page_is_the_original_s_under_every_rule() {
    let table = match crate::driven::grid::score_table_of("rules.tsv") {
        Ok(t) => t,
        Err(e) => return println!("skipping: {e}"),
    };
    let packets = packets(&table);
    let mut parted = Vec::new();
    for (case, rows) in &packets {
        let (rules, seated) = inputs(rows);
        if ours(rules, &seated).1 != theirs(rows) {
            parted.push(format!("{case}: the list"));
        }
        let letters = |rows: Vec<(i32, i32, String)>| -> Vec<_> {
            let one = |r: &(i32, i32, String)| r.2.chars().count() == 1;
            rows.into_iter().filter(one).collect()
        };
        let text = |r: &Vec<&str>| (int(r[2]) + AT.0, int(r[3]) + AT.1, r[5].to_string());
        let theirs = letters(of(rows, "diplomacy").map(text).collect());
        let page = super::super::pages::diplomacy(rules, &seated);
        let laid = super::super::pages::lay(&page, 884, &|s| 8 * s.chars().count() as i32, 16, 8);
        let ours = laid.iter().flat_map(|l| &l.items).filter_map(|i| match i {
            Item::Letter(x, y, _, c, _) => Some((*x, *y, c.to_string())),
            _ => None,
        });
        if ours.collect::<Vec<_>>() != theirs {
            parted.push(format!("{case}: the diplomacy page"));
        }
    }
    assert_eq!(packets.len(), 75);
    assert!(
        parted.is_empty(),
        "{} part:\n{}",
        parted.len(),
        parted.join("\n")
    );
}

/// White over a thin colour stays white: no channel wraps, whatever the two
/// alphas.
#[test]
fn white_over_any_alpha_stays_white() {
    for under in 0..=255u8 {
        for alpha in 1..=255u8 {
            let mut dst = [255, 255, 255, under];
            over(&mut dst, [255, 255, 255, alpha]);
            assert_eq!(dst[..3], [255; 3], "{alpha} over {under}");
        }
    }
}
