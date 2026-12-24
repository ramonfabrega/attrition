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
}

/// `tools/recomp/score_list.py`'s window is 16 by 16.
const AT: (i32, i32) = (WIDTH - 16, 884 - 16);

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
    let mut packets: BTreeMap<&str, Vec<Vec<&str>>> = BTreeMap::new();
    for l in table.lines() {
        let (run, rest) = l.split_once('\t').expect("a run");
        packets
            .entry(run)
            .or_default()
            .push(rest.split('\t').collect());
    }
    let int = |s: &str| s.parse::<i32>().unwrap_or_else(|_| panic!("a number: {s}"));
    let (mut lines, mut shapes) = (0, [0; 5]);
    for (run, rows) in &packets {
        let of = |kind: &'static str| rows.iter().filter(move |r| r[0] == kind);
        let g = of("game").next().expect("the game's row");
        let word = int(g[1]);
        let rules = Rules {
            seat: int(g[6]) as usize,
            team_game: word & 0x80 != 0,
            team_style: int(g[2]),
            starting: int(g[3]),
            ending: int(g[4]),
            victory: int(g[5]),
        };
        let seated: Vec<Leader> = of("leader")
            .map(|l| {
                let flags = int(l[2]);
                let pair = |p: &str| (int(&p[..1]), int(&p[1..]));
                Leader {
                    who: int(l[1]) as usize,
                    name: l[15].to_string(),
                    rolled: flags & 0x10 != 0,
                    person: flags & 4 != 0,
                    defeated: flags & 0x40 != 0,
                    met: l[13] == "1",
                    score: int(l[3]),
                    team_score: int(l[4]),
                    team: int(l[5]),
                    share: int(l[6]),
                    wonders: int(l[7]),
                    age: int(l[8]) as usize,
                    advancing: l[9] != "0",
                    techs: (word & 0x12 == 0x12).then(|| l[14].to_string()),
                    stands: l[16].split(',').map(pair).collect(),
                    tribe: String::new(),
                }
            })
            .collect();
        let teamed = |a: usize, b: usize| seated.iter().any(|l| l.who == a && l.allied(b));
        let page = entries(rules, &seated);
        let laid = lay(
            &page,
            884,
            &|s| 8 * s.chars().count() as i32,
            16,
            (8, 12),
            &teamed,
        );
        let mut ours = Vec::new();
        for line in &laid {
            for item in &line.items {
                ours.push(match item {
                    Item::Text(x, y, s) => Row::Text(*x, *y, s.clone()),
                    Item::Letter(x, y, w, c, _) => Row::Letter(*x, *y, *w, c.to_string()),
                    Item::Glow(x, ..) => Row::Glow(WIDTH - x),
                    Item::Pointer(..) | Item::Strike(..) | Item::Picture(..) => continue,
                });
            }
            let Some((Spot::Leader(who), (x0, y0, x1, y1))) = line.spot else {
                panic!("a leader's line: {line:?}");
            };
            ours.push(Row::Spot(who as i32, x0, y0, x1, y1));
        }
        let theirs: Vec<Row> = rows
            .iter()
            .filter_map(|r| {
                Some(match r[0] {
                    "text" => Row::Text(int(r[1]) + AT.0, int(r[2]) + AT.1, r[4].to_string()),
                    "cent" => {
                        let (x, y) = (int(r[1]) + AT.0, int(r[2]) + AT.1);
                        Row::Letter(x, y, int(r[3]), r[4].to_string())
                    }
                    "art" if r[1] == "007ec974" => {
                        // The surface answered 0 for its right edge.
                        let wide: f32 = r[2].parse().expect("a width");
                        Row::Glow(wide as i32 + 16)
                    }
                    "spot" => {
                        let x = int(r[3]) + AT.0;
                        Row::Spot(int(r[1]), x, int(r[4]) + AT.1, WIDTH, int(r[6]) + AT.1)
                    }
                    _ => return None,
                })
            })
            .collect();
        assert_eq!(ours, theirs, "{run}: {rules:?}");
        lines += laid.len();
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
