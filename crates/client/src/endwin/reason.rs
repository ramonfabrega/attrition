//! **The end window's reason line** (item 5679, `docs/CLIENT_INPUT.md`
//! §161; F43): why the game ended, under the headline.
//!
//! `EndGameWin::exec@0083bcc0` sets six fields off the leaders' records as
//! the window opens ([`Reason::of`]); `EndGameWin::get_type_string@0083a420`
//! turns them into an entry of `loc_str_array` ([`Reason::entry`]), which is
//! `translated_strings.xml`'s STRING of that index; and
//! `EndGameWin::on_redraw@0083b160` writes it centred in `message_victory`'s
//! or `message_defeat`'s rectangle ([`paint`]). The first two were run over
//! 109 rows on each of three packets (`pass-1240/runner-6/end_reason.py`).
//!
//! The sentences are the install's and are read at run time ([`words`]).
//! Not ours: a scenario's own message and Conquer the World's.
use super::SIZE;
use crate::frame::{left, selected};
use crate::overlay::{self, Painter};
use crate::selection::{PlateFace, Texels};

/// `loc_str_array`'s entries `get_type_string` answers from, first to last.
pub const ENTRIES: std::ops::RangeInclusive<usize> = 1116..=1186;

/// `message_victory` and `message_defeat`, both `left` 4, `top` 32,
/// `width` 174 and `height` 63 in the window: `(x0, y0, x1, y1)`.
pub const RECT: (i32, i32, i32, i32) = (4, 32, 178, 95);

/// `EndGameWin::mode`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// 0: the seat's leader is not fallen.
    Victory,
    /// 1: it is.
    Defeat,
    /// 2: the armageddon reached, ahead of both.
    Armageddon,
}

/// `EndGameWin`'s six fields, as `exec` leaves them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reason {
    pub mode: Mode,
    pub victory_type: i32,
    /// −1 where no leader has fallen.
    pub defeat_type: i32,
    pub instant_victory: bool,
    pub instant_defeat: bool,
    pub team_game: bool,
}

/// What `get_type_string` reads of the game besides: `Game::num_players`,
/// `Game::num_teams` and `GameInfo::team_style`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Table {
    pub players: usize,
    pub teams: usize,
    pub team_style: i32,
}

impl Table {
    /// `sim`'s: its seats, and the lobby teams (0 to 3) with a seat on them.
    pub fn of(sim: &sim::Sim) -> Table {
        let players = seats(sim);
        let on = |t: i32| (0..players).any(|l| sim.leaders.team.get(l) == Some(&t));
        Table {
            players,
            teams: (0..4).filter(|&t| on(t)).count(),
            team_style: sim.ai.lobby.team_style,
        }
    }
}

fn seats(sim: &sim::Sim) -> usize {
    sim.leaders.endgame.len().min(8)
}

impl Reason {
    /// The fields `exec` sets for the console on `seat` (listing
    /// `83be6b` to `83c090`).
    ///
    /// **A loser's** are its own `defeat_type` and mark; each won slot, 0 to
    /// 7, then writes `victory_type` and `team_game`, so the last stands,
    /// and any one's mark raises `instant_victory`.
    ///
    /// **A winner's** are its own `victory_type` and mark, and the walk over
    /// the fallen: a resigned or dropped leader (6, 7) counts only while
    /// none is held, and any later one replaces it; a second after one that
    /// is neither makes the type 0 and ends the walk. Each one counted
    /// raises `instant_defeat` by its mark, the one the walk ends on too.
    pub fn of(sim: &sim::Sim, seat: sim::Player) -> Reason {
        let fallen = |l: usize| sim.leaders.defeated.get(l).copied().unwrap_or(false);
        let record = |l: usize| sim.leader_endgame(l as sim::Player);
        // `semaphore[0] & 0x80`, or `num_team_members(l, 0) > 1`.
        let team = |l: usize| {
            sim.is_team_game() || (0..seats(sim)).any(|m| m != l && sim.is_team(l, m, false))
        };
        let me = usize::from(seat);
        let own = record(me);
        let mut r = Reason {
            mode: Mode::Victory,
            victory_type: 0,
            defeat_type: 0,
            instant_victory: false,
            instant_defeat: false,
            team_game: false,
        };
        if sim.armageddon_reached() {
            r.mode = Mode::Armageddon;
        } else if fallen(me) {
            r.mode = Mode::Defeat;
            r.defeat_type = own.defeat_type;
            r.instant_defeat = own.defeated_at_once;
            for l in 0..seats(sim) {
                let e = record(l);
                if e.won {
                    r.victory_type = e.victory_type;
                    r.instant_victory |= e.won_at_once;
                    r.team_game = team(l);
                }
            }
        } else {
            r.victory_type = own.victory_type;
            r.instant_victory = own.won_at_once;
            r.team_game = team(me);
            r.defeat_type = -1;
            for l in (0..seats(sim)).filter(|&l| fallen(l)) {
                let e = record(l);
                if matches!(e.defeat_type, 6 | 7) && r.defeat_type != -1 {
                    continue;
                }
                r.instant_defeat |= e.defeated_at_once;
                if !matches!(r.defeat_type, -1 | 6 | 7) {
                    r.defeat_type = 0;
                    break;
                }
                r.defeat_type = e.defeat_type;
            }
        }
        r
    }

    /// **`get_type_string`**: the entry the fields choose, `None` for its
    /// `EMPTY`.
    pub fn entry(&self, t: Table) -> Option<usize> {
        // An entry of a World Government's victory stands ahead of the
        // plain one's.
        let plain = |at_once: bool| usize::from(!at_once);
        let held_out = t.team_style == 3;
        let two = t.teams < 3;
        Some(match (self.mode, self.team_game) {
            (Mode::Armageddon, _) => 1159,
            (Mode::Victory, team) => match (self.victory_type, team) {
                (0, false) => match self.defeat_type {
                    0 => 1160,
                    1 | 2 => 1161 + plain(self.instant_defeat),
                    3 => 1163,
                    4 => 1164,
                    6 if t.players == 2 => 1165,
                    6 => 1121,
                    7 if t.players == 2 => 1166,
                    7 => 1167,
                    _ => 1168,
                },
                (0, true) => match self.defeat_type {
                    0 => 1116,
                    1 | 2 => 1117 + plain(self.instant_defeat),
                    3 => 1119,
                    4 => 1120,
                    6 => 1121,
                    7 => 1122,
                    _ => 1123,
                },
                (1, false) => 1169 + plain(self.instant_victory),
                (1, true) => 1124 + plain(self.instant_victory),
                (2, false) => 1171 + plain(self.instant_victory),
                (2, true) => 1126 + plain(self.instant_victory),
                (3, false) => 1173,
                (3, true) => 1128,
                (4, false) => 1174,
                (4, true) => 1129,
                (5, false) => 1175,
                (5, true) => 1130,
                (6, _) if held_out => 1131,
                (6, false) => 1176,
                (6, true) => 1132,
                _ => return None,
            },
            // The winner's victory first; the loser's own end only where no
            // victory of 1 to 6 stands (item 5693).
            (Mode::Defeat, team) => match (self.victory_type, team) {
                (0, _) => match (self.defeat_type, team) {
                    (0, _) => 1134,
                    (1 | 2, _) => 1135 + plain(self.instant_defeat),
                    (3, _) => 1137,
                    (4, false) => 1177,
                    (4, true) => 1138,
                    (6, _) | (7, true) => 1139,
                    (9, false) => 1178,
                    (9, true) => 1140,
                    (10, true) => 1141,
                    _ => 1142,
                },
                (1, false) => 1179 + plain(self.instant_victory),
                (2, false) => 1181 + plain(self.instant_victory),
                (3, false) => 1183,
                (4, false) => 1184,
                (5, false) => 1185,
                (6, _) if held_out => 1157,
                (6, false) => 1186,
                // "The other team" of two, "another team" of three or more.
                (1, true) if two => 1145 + plain(self.instant_victory),
                (1, true) => 1143 + plain(self.instant_victory),
                (2, true) if two => 1149 + plain(self.instant_victory),
                (2, true) => 1147 + plain(self.instant_victory),
                (3, true) => 1151 + usize::from(two),
                (4, true) => 1153 + usize::from(two),
                (5, true) => 1155 + usize::from(two),
                (6, true) => 1158,
                _ => return None,
            },
        })
    }

    /// The line `on_redraw` draws, out of `words`: none in the armageddon's
    /// mode, whose title stands alone.
    pub fn line<'a>(&self, t: Table, words: &'a [String]) -> Option<&'a str> {
        if self.mode == Mode::Armageddon {
            return None;
        }
        let at = self.entry(t)?.checked_sub(*ENTRIES.start())?;
        words.get(at).map(String::as_str).filter(|w| !w.is_empty())
    }
}

/// The sentences of [`ENTRIES`], read from an install; none without one.
pub fn words(install: &std::path::Path) -> Vec<String> {
    let all = rondata::help::translated_strings(install).unwrap_or_default();
    all.get(ENTRIES).map(<[_]>::to_vec).unwrap_or_default()
}

/// Where a line's block of `height` begins: the rectangle's top, down by
/// half of what the block leaves of its height (`on_redraw`).
pub fn top(height: i32) -> i32 {
    RECT.1 + (RECT.3 - RECT.1 - height) / 2
}

/// **The line written** over the window's panel at `(x, y)`, its corner:
/// `Buffer::wrap_height` and `wrap_cent` in `FontFamily::get(0xe, 1)`, the
/// caption's face, white over a black shade.
pub fn paint(p: &mut Painter, (x, y): (i32, i32), face: &PlateFace, line: &str) {
    let (x0, _, x1, _) = RECT;
    let lines = selected::wrap(face, line, x1 - x0);
    let h = face.height();
    let y0 = top(h * lines.len() as i32);
    let back = overlay::PANEL.map(|c| (c * 255.0).round() as u8);
    let back = [back[0], back[1], back[2], 255];
    let (w, all) = (SIZE.0 as usize, SIZE.1 as usize);
    let mut t = Texels {
        w,
        h: all,
        rgba: back.repeat(w * all),
    };
    for (i, l) in lines.iter().enumerate() {
        let at = y0 + h * i as i32;
        left::write_cent_ink(&mut t, face, (x0, at, x1, at + h), l, [255; 3], true);
    }
    // The panel is opaque, so the glyphs are laid already blended with it.
    for (row, texels) in t.rgba.chunks_exact(4 * w).enumerate() {
        for (col, c) in texels.as_chunks::<4>().0.iter().enumerate() {
            if *c != back {
                let c = [c[0], c[1], c[2]].map(|v| f32::from(v) / 255.0);
                p.rect(x + col as i32, y + row as i32, 1, 1, c);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A leader as the run poked it: in play, won or fallen; `leader_flags2`
    /// (`0x100` won at once, `0x200` lost at once); `victory_type`;
    /// `defeat_type`.
    type Poked = (char, u32, i32, i32);
    const PLAY: Poked = ('L', 0, 0, 0);
    const WON: Poked = ('W', 0, 0, 0);
    const fn won(v: i32, at_once: u32) -> Poked {
        ('W', at_once, v, 0)
    }
    const fn fell(d: i32, at_once: u32) -> Poked {
        ('F', at_once, 0, d)
    }

    /// **The run's stages** (`a-run1164.tsv`, `exec` whole and then
    /// `get_type_string` on what it left): the seat's leader and the slots
    /// after it, then the entry with `semaphore[0] & 0x80` clear and set.
    /// Each stage is two of the 109 rows.
    const STAGES: &[(&[Poked], [usize; 2])] = &[
        (&[fell(0, 0), WON], [1134, 1134]),
        (&[fell(0, 0x200), WON], [1134, 1134]),
        (&[fell(1, 0), WON], [1136, 1136]),
        (&[fell(1, 0x200), WON], [1135, 1135]),
        (&[fell(2, 0), WON], [1136, 1136]),
        (&[fell(3, 0), WON], [1137, 1137]),
        (&[fell(4, 0), WON], [1177, 1138]),
        (&[fell(6, 0), WON], [1139, 1139]),
        (&[fell(7, 0), WON], [1142, 1139]),
        (&[fell(8, 0), PLAY], [1142, 1142]),
        (&[fell(9, 0), WON], [1178, 1140]),
        (&[fell(5, 0), won(1, 0)], [1180, 1146]),
        (&[fell(5, 0), won(1, 0x100)], [1179, 1145]),
        (&[fell(5, 0), won(2, 0)], [1182, 1150]),
        (&[fell(5, 0), won(2, 0x100)], [1181, 1149]),
        (&[fell(5, 0), won(3, 0)], [1183, 1152]),
        (&[fell(5, 0), won(4, 0)], [1184, 1154]),
        (&[fell(5, 0), won(5, 0)], [1185, 1156]),
        (&[fell(5, 0), won(6, 0)], [1186, 1158]),
        (&[fell(5, 0), PLAY], [1142, 1142]),
        (&[WON, fell(0, 0)], [1160, 1116]),
        (&[WON, fell(1, 0)], [1162, 1118]),
        (&[WON, fell(1, 0x200)], [1161, 1117]),
        (&[WON, fell(2, 0)], [1162, 1118]),
        (&[WON, fell(3, 0)], [1163, 1119]),
        (&[WON, fell(4, 0)], [1164, 1120]),
        (&[WON, fell(6, 0)], [1165, 1121]),
        (&[WON, fell(7, 0)], [1166, 1122]),
        (&[WON, fell(9, 0)], [1168, 1123]),
        (&[won(1, 0), fell(5, 0)], [1170, 1125]),
        (&[won(1, 0x100), fell(5, 0)], [1169, 1124]),
        (&[won(2, 0), fell(5, 0)], [1172, 1127]),
        (&[won(2, 0x100), fell(5, 0)], [1171, 1126]),
        (&[won(3, 0), fell(5, 0)], [1173, 1128]),
        (&[won(4, 0), fell(5, 0)], [1174, 1129]),
        (&[won(5, 0), fell(5, 0)], [1175, 1130]),
        (&[won(6, 0), fell(5, 0)], [1176, 1132]),
        (&[PLAY, PLAY], [1168, 1123]),
        (&[WON, fell(0, 0), fell(1, 0x200)], [1160, 1116]),
        (&[WON, fell(6, 0), fell(1, 0x200)], [1161, 1117]),
        (&[WON, fell(1, 0), fell(6, 0)], [1162, 1118]),
        (&[WON, fell(1, 0), fell(1, 0)], [1160, 1116]),
    ];

    /// **The run's fields poked** (`get_type_string` alone): mode,
    /// `victory_type`, `defeat_type`, `instant_victory`, `team_game`, then
    /// `num_players`, `num_teams` and `team_style`, and the entry, 0 for
    /// `EMPTY`. The last is a scenario's with no message of its own.
    #[allow(clippy::type_complexity)]
    const FIELDS: &[((i32, i32, i32, bool, bool), (usize, usize, i32), usize)] = &[
        ((0, 0, 6, false, false), (3, 0, 0), 1121),
        ((0, 0, 7, false, false), (3, 0, 0), 1167),
        ((0, 6, -1, false, false), (2, 0, 3), 1131),
        ((1, 6, 5, false, false), (2, 0, 3), 1157),
        ((1, 1, 5, false, true), (2, 3, 0), 1144),
        ((1, 1, 5, false, true), (2, 2, 0), 1146),
        ((1, 1, 5, true, true), (2, 3, 0), 1143),
        ((1, 1, 5, true, true), (2, 2, 0), 1145),
        ((1, 2, 5, false, true), (2, 3, 0), 1148),
        ((1, 2, 5, true, true), (2, 3, 0), 1147),
        ((1, 2, 5, false, true), (2, 2, 0), 1150),
        ((1, 2, 5, true, true), (2, 2, 0), 1149),
        ((1, 3, 5, false, true), (2, 3, 0), 1151),
        ((1, 3, 5, false, true), (2, 2, 0), 1152),
        ((1, 4, 5, false, true), (2, 3, 0), 1153),
        ((1, 4, 5, false, true), (2, 2, 0), 1154),
        ((1, 5, 5, false, true), (2, 3, 0), 1155),
        ((1, 5, 5, false, true), (2, 2, 0), 1156),
        ((1, 0, 10, false, false), (2, 0, 0), 1142),
        ((1, 0, 10, false, true), (2, 0, 0), 1141),
        ((2, 0, 0, false, false), (2, 0, 0), 1159),
        ((0, 7, 0, false, false), (2, 0, 0), 0),
        ((0, 0, 0, false, false), (2, 0, 0), 1160),
    ];

    /// The run's rows, and the one of them ours does not answer: Conquer
    /// the World's loss, 1133, a mode v1 cuts.
    const ROWS: usize = 109;
    const CONQUER_THE_WORLD: usize = 1;

    /// A game whose leaders stand as `poked`, all on one lobby team or none.
    fn staged(poked: &[Poked], team: bool) -> sim::Sim {
        let mut sim = sim::Sim::new(sim::Tuning::RON, sim::World::new(8, 8), poked.len());
        sim.ai.lobby.team_style = 0;
        sim.leaders.team = vec![if team { 0 } else { 8 }; poked.len()];
        for (l, &(stand, flags2, v, d)) in poked.iter().enumerate() {
            sim.leaders.defeated[l] = stand == 'F';
            let e = &mut sim.leaders.endgame[l];
            e.won = stand == 'W';
            e.won_at_once = flags2 & 0x100 != 0;
            e.defeated_at_once = flags2 & 0x200 != 0;
            (e.victory_type, e.defeat_type) = (v, d);
        }
        sim
    }

    /// **Red first**: every row of the run but Conquer the World's, the
    /// entry ours chooses against the entry the original handed back.
    #[test]
    fn the_end_window_says_why() {
        // The packet's own leaders: two, both in play.
        let mut rows = vec![("own".to_string(), 1168, {
            let sim = staged(&[PLAY, PLAY], false);
            Reason::of(&sim, 0).entry(Table::of(&sim))
        })];
        for (poked, want) in STAGES {
            for team in [false, true] {
                let sim = staged(poked, team);
                // `num_players` is poked 2 in every stage of the run.
                let table = Table {
                    players: 2,
                    ..Table::of(&sim)
                };
                let got = Reason::of(&sim, 0).entry(table);
                rows.push((
                    format!("{poked:?} team {team}"),
                    want[usize::from(team)],
                    got,
                ));
            }
        }
        for &((mode, v, d, at_once, team), (players, teams, team_style), want) in FIELDS {
            let r = Reason {
                mode: [Mode::Victory, Mode::Defeat, Mode::Armageddon][mode as usize],
                victory_type: v,
                defeat_type: d,
                instant_victory: at_once,
                instant_defeat: false,
                team_game: team,
            };
            let table = Table {
                players,
                teams,
                team_style,
            };
            rows.push((format!("{r:?} {table:?}"), want, r.entry(table)));
        }
        assert_eq!(rows.len(), ROWS - CONQUER_THE_WORLD, "the run's rows");
        let parted: Vec<String> = rows
            .iter()
            .filter(|(_, want, got)| got.unwrap_or(0) != *want)
            .map(|(name, want, got)| format!("{name}: ours {got:?}, the original's {want}"))
            .collect();
        assert!(
            parted.is_empty(),
            "{} of {} rows part: {parted:#?}",
            parted.len(),
            rows.len()
        );
    }

    /// One row of the run's table: the axis' value, then the entry by
    /// `team_game`, the mark at once, and the setting ([`SETTINGS`]).
    type Row = (i32, [[[usize; 3]; 2]; 2]);

    /// `num_players`, `num_teams` and `team_style`, as the run poked them.
    const SETTINGS: [(usize, usize, i32); 3] = [(2, 2, 0), (3, 3, 0), (2, 2, 3)];

    /// **The original's whole table, by id** (`pass-1241/reader-e/
    /// e-run1164.tsv`: `get_type_string` alone on every cell of
    /// `victory_type` 0 to 7, `defeat_type` -1 to 11, both marks, the team
    /// and [`SETTINGS`]). Its 4,992 cells are single-valued on these two
    /// axes: a victory of 1 to 6 by itself and `instant_victory`, and only
    /// under 0 the defeat by itself and `instant_defeat`. A winner's half,
    /// then a loser's. Under 7 every cell is `EMPTY`.
    #[rustfmt::skip]
    const BY_VICTORY: [[Row; 6]; 2] = [
        [
            (1, [[[1170, 1170, 1170], [1169, 1169, 1169]], [[1125, 1125, 1125], [1124, 1124, 1124]]]),
            (2, [[[1172, 1172, 1172], [1171, 1171, 1171]], [[1127, 1127, 1127], [1126, 1126, 1126]]]),
            (3, [[[1173, 1173, 1173], [1173, 1173, 1173]], [[1128, 1128, 1128], [1128, 1128, 1128]]]),
            (4, [[[1174, 1174, 1174], [1174, 1174, 1174]], [[1129, 1129, 1129], [1129, 1129, 1129]]]),
            (5, [[[1175, 1175, 1175], [1175, 1175, 1175]], [[1130, 1130, 1130], [1130, 1130, 1130]]]),
            (6, [[[1176, 1176, 1131], [1176, 1176, 1131]], [[1132, 1132, 1131], [1132, 1132, 1131]]]),
        ],
        [
            (1, [[[1180, 1180, 1180], [1179, 1179, 1179]], [[1146, 1144, 1146], [1145, 1143, 1145]]]),
            (2, [[[1182, 1182, 1182], [1181, 1181, 1181]], [[1150, 1148, 1150], [1149, 1147, 1149]]]),
            (3, [[[1183, 1183, 1183], [1183, 1183, 1183]], [[1152, 1151, 1152], [1152, 1151, 1152]]]),
            (4, [[[1184, 1184, 1184], [1184, 1184, 1184]], [[1154, 1153, 1154], [1154, 1153, 1154]]]),
            (5, [[[1185, 1185, 1185], [1185, 1185, 1185]], [[1156, 1155, 1156], [1156, 1155, 1156]]]),
            (6, [[[1186, 1186, 1157], [1186, 1186, 1157]], [[1158, 1158, 1157], [1158, 1158, 1157]]]),
        ],
    ];

    /// [`BY_VICTORY`]'s other half, `victory_type` 0.
    #[rustfmt::skip]
    const BY_DEFEAT: [[Row; 13]; 2] = [
        [
            (-1, [[[1168, 1168, 1168], [1168, 1168, 1168]], [[1123, 1123, 1123], [1123, 1123, 1123]]]),
            (0, [[[1160, 1160, 1160], [1160, 1160, 1160]], [[1116, 1116, 1116], [1116, 1116, 1116]]]),
            (1, [[[1162, 1162, 1162], [1161, 1161, 1161]], [[1118, 1118, 1118], [1117, 1117, 1117]]]),
            (2, [[[1162, 1162, 1162], [1161, 1161, 1161]], [[1118, 1118, 1118], [1117, 1117, 1117]]]),
            (3, [[[1163, 1163, 1163], [1163, 1163, 1163]], [[1119, 1119, 1119], [1119, 1119, 1119]]]),
            (4, [[[1164, 1164, 1164], [1164, 1164, 1164]], [[1120, 1120, 1120], [1120, 1120, 1120]]]),
            (5, [[[1168, 1168, 1168], [1168, 1168, 1168]], [[1123, 1123, 1123], [1123, 1123, 1123]]]),
            (6, [[[1165, 1121, 1165], [1165, 1121, 1165]], [[1121, 1121, 1121], [1121, 1121, 1121]]]),
            (7, [[[1166, 1167, 1166], [1166, 1167, 1166]], [[1122, 1122, 1122], [1122, 1122, 1122]]]),
            (8, [[[1168, 1168, 1168], [1168, 1168, 1168]], [[1123, 1123, 1123], [1123, 1123, 1123]]]),
            (9, [[[1168, 1168, 1168], [1168, 1168, 1168]], [[1123, 1123, 1123], [1123, 1123, 1123]]]),
            (10, [[[1168, 1168, 1168], [1168, 1168, 1168]], [[1123, 1123, 1123], [1123, 1123, 1123]]]),
            (11, [[[1168, 1168, 1168], [1168, 1168, 1168]], [[1123, 1123, 1123], [1123, 1123, 1123]]]),
        ],
        [
            (-1, [[[1142, 1142, 1142], [1142, 1142, 1142]], [[1142, 1142, 1142], [1142, 1142, 1142]]]),
            (0, [[[1134, 1134, 1134], [1134, 1134, 1134]], [[1134, 1134, 1134], [1134, 1134, 1134]]]),
            (1, [[[1136, 1136, 1136], [1135, 1135, 1135]], [[1136, 1136, 1136], [1135, 1135, 1135]]]),
            (2, [[[1136, 1136, 1136], [1135, 1135, 1135]], [[1136, 1136, 1136], [1135, 1135, 1135]]]),
            (3, [[[1137, 1137, 1137], [1137, 1137, 1137]], [[1137, 1137, 1137], [1137, 1137, 1137]]]),
            (4, [[[1177, 1177, 1177], [1177, 1177, 1177]], [[1138, 1138, 1138], [1138, 1138, 1138]]]),
            (5, [[[1142, 1142, 1142], [1142, 1142, 1142]], [[1142, 1142, 1142], [1142, 1142, 1142]]]),
            (6, [[[1139, 1139, 1139], [1139, 1139, 1139]], [[1139, 1139, 1139], [1139, 1139, 1139]]]),
            (7, [[[1142, 1142, 1142], [1142, 1142, 1142]], [[1139, 1139, 1139], [1139, 1139, 1139]]]),
            (8, [[[1142, 1142, 1142], [1142, 1142, 1142]], [[1142, 1142, 1142], [1142, 1142, 1142]]]),
            (9, [[[1178, 1178, 1178], [1178, 1178, 1178]], [[1140, 1140, 1140], [1140, 1140, 1140]]]),
            (10, [[[1142, 1142, 1142], [1142, 1142, 1142]], [[1141, 1141, 1141], [1141, 1141, 1141]]]),
            (11, [[[1142, 1142, 1142], [1142, 1142, 1142]], [[1142, 1142, 1142], [1142, 1142, 1142]]]),
        ],
    ];

    /// **Red first** (item 5693): a loser's line is chosen by the winner's
    /// victory, and by the loser's own defeat only where that is 0. 1,728
    /// of the 2,184 cells of a loser under a victory of 0 to 6 parted, all
    /// of them a victory of 1 to 6 over a defeat not of type 5.
    #[test]
    fn a_loser_s_line_is_the_winner_s_victory() {
        let row = |rows: &[Row], at: i32| rows.iter().find(|r| r.0 == at).expect("a row").1;
        // Cells and parted cells: a winner's; a loser's under no victory or
        // the cascade's defeat; a loser's else; and either's under 7.
        let mut count = [(0, 0); 4];
        let mut first = [const { None }; 4];
        for cell in 0..2 * 8 * 13 * 2 * 2 * 2 * 3 {
            let mut left = cell;
            let mut axis = |n: usize| {
                let at = left % n;
                left /= n;
                at
            };
            let (setting, team, lost, won, mode) = (axis(3), axis(2), axis(2), axis(2), axis(2));
            let (d, v) = (axis(13) as i32 - 1, axis(8) as i32);
            let want = match v {
                0 => row(&BY_DEFEAT[mode], d)[team][lost][setting],
                7 => 0,
                _ => row(&BY_VICTORY[mode], v)[team][won][setting],
            };
            let r = Reason {
                mode: [Mode::Victory, Mode::Defeat][mode],
                victory_type: v,
                defeat_type: d,
                instant_victory: won == 1,
                instant_defeat: lost == 1,
                team_game: team == 1,
            };
            let (players, teams, team_style) = SETTINGS[setting];
            let got = r.entry(Table {
                players,
                teams,
                team_style,
            });
            let kind = match (mode, v) {
                (_, 7) => 3,
                (0, _) => 0,
                (_, 0) => 1,
                _ if d == 5 => 1,
                _ => 2,
            };
            count[kind].0 += 1;
            if got.unwrap_or(0) != want {
                count[kind].1 += 1;
                first[kind].get_or_insert(format!("{r:?}: ours {got:?}, the original's {want}"));
            }
        }
        assert_eq!(
            count,
            [(2184, 0), (456, 0), (1728, 0), (624, 0)],
            "cells and parted cells; the first of each kind: {first:#?}"
        );
    }

    /// **The same run's eight endings** of three seats and four (its `exec`
    /// rows): the last won slot's type under any one's mark, a skipped
    /// leader's `0x200` unread, and the walk over the fallen past two.
    #[test]
    fn the_run_s_endings_of_three_seats_and_four() {
        let rows: [(&[Poked], usize); 8] = [
            (&[fell(6, 0), PLAY, won(1, 0)], 1180),
            (&[fell(0, 0), fell(5, 0), won(2, 0)], 1182),
            (&[fell(1, 0), fell(5, 0), won(6, 0)], 1186),
            (&[fell(5, 0), won(1, 0x100), won(2, 0)], 1181),
            (&[WON, fell(1, 0), fell(6, 0x200)], 1162),
            (&[WON, fell(1, 0), fell(1, 0), fell(1, 0x200)], 1160),
            (&[WON, fell(6, 0), fell(6, 0x200)], 1121),
            (&[WON, fell(6, 0), fell(0, 0), fell(1, 0)], 1160),
        ];
        for (poked, want) in rows {
            let sim = staged(poked, false);
            // `num_players` is poked 3 in every one.
            let table = Table {
                players: 3,
                ..Table::of(&sim)
            };
            assert_eq!(Reason::of(&sim, 0).entry(table), Some(want), "{poked:?}");
        }
    }

    /// **A team by alliance alone** (run2906's own leaders, `semaphore[0] &
    /// 0x80` clear and `team_game` 1): `num_team_members` past frame 0 asks
    /// the treaty, a winner's of itself and a loser's of the winner.
    #[test]
    fn an_ally_s_win_reads_the_team_s_column() {
        let mut sim = staged(&[WON, WON, fell(0, 0)], false);
        sim.frame = 1;
        let told = |sim: &sim::Sim, seat| Reason::of(sim, seat).entry(Table::of(sim));
        assert_eq!(told(&sim, 0), Some(1160));
        sim.make_allies(0, 1);
        assert!(!sim.is_team_game());
        assert_eq!(told(&sim, 0), Some(1116));
        assert!(Reason::of(&sim, 2).team_game, "the winner's team");
    }

    /// The armageddon's mode, off the game's own count: a title and no line.
    #[test]
    fn the_armageddon_draws_no_line() {
        let mut sim = staged(&[WON, fell(0, 0)], false);
        let words = vec!["a line".to_string(); ENTRIES.count()];
        let line = |sim: &sim::Sim| Reason::of(sim, 0).line(Table::of(sim), &words).is_some();
        assert!(line(&sim));
        sim.combat.nukes.armageddon = sim.get_armageddon();
        assert_eq!(Reason::of(&sim, 0).mode, Mode::Armageddon);
        assert!(!line(&sim));
    }

    /// `num_teams`: the lobby teams with a seat on them.
    #[test]
    fn the_teams_are_the_lobby_s() {
        let mut sim = staged(&[PLAY; 6], false);
        assert_eq!((Table::of(&sim).players, Table::of(&sim).teams), (6, 0));
        sim.leaders.team = vec![0, 0, 1, 1, 3, 8];
        assert_eq!(Table::of(&sim).teams, 3);
    }

    /// The run's `wrap_cent` rectangles: y 55 at a wrapped height of 16,
    /// 47 at 32.
    #[test]
    fn the_block_is_centred_in_its_height() {
        assert_eq!((top(16), top(32)), (55, 47));
    }

    /// Every sentence of the install's that a game of ours can end on lies
    /// in the rectangle, in white on the panel, centred to the pixel.
    #[test]
    fn every_line_lies_in_its_rectangle() {
        let Some(install) = crate::driven::install() else {
            return;
        };
        let (file, ppem, ascent, height) = crate::frame::banner::CAPTION_FACE;
        let face = PlateFace::load_face(&install, file, ppem, ascent, height).expect("the face");
        let words = words(&install);
        assert_eq!(words.len(), ENTRIES.count());
        for (k, line) in words.iter().enumerate() {
            let id = ENTRIES.start() + k;
            let laid = selected::wrap(&face, line, RECT.2 - RECT.0);
            assert!((1..=3).contains(&laid.len()), "{id}: {} lines", laid.len());
            // A line's pen ends inside the rectangle; its last glyph's cell
            // may be wider than its advance, by what the face says.
            let mut over = 0;
            for l in &laid {
                let wide = face.text_width(l).expect("every glyph");
                assert!(wide <= RECT.2 - RECT.0, "{id}: {wide} wide");
                let last = l.chars().last().expect("a character");
                let cell = face.cell(last).expect("a cell").w as i32;
                over = over.max(cell - face.advance(last).expect("an advance"));
            }
            let mut p = Painter::new((1000, 1000));
            paint(&mut p, (100, 200), &face, line);
            assert!(!p.pos.is_empty(), "{id} drew nothing");
            let px = |v: f32| ((v + 1.0) * 500.0).round() as i32 - 100;
            let py = |v: f32| ((1.0 - v) * 500.0).round() as i32 - 200;
            for q in &p.pos {
                let (x, y) = (px(q[0]), py(q[1]));
                // The shade is a pixel right and a pixel down of the glyph.
                assert!(
                    (RECT.0..=RECT.2 + over + 1).contains(&x) && (RECT.1..=RECT.3 + 1).contains(&y),
                    "{id}: ({x}, {y}) is off the rectangle"
                );
            }
        }
    }
}
