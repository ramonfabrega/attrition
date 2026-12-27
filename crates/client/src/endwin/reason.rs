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
use super::frame;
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
    /// The fields `exec` sets for the console on `seat`.
    pub fn of(_sim: &sim::Sim, _seat: sim::Player) -> Reason {
        Reason {
            mode: Mode::Armageddon,
            victory_type: 0,
            defeat_type: 0,
            instant_victory: false,
            instant_defeat: false,
            team_game: false,
        }
    }

    /// **`get_type_string`**: the entry the fields choose, `None` for its
    /// `EMPTY`.
    pub fn entry(&self, _t: Table) -> Option<usize> {
        None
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
}
